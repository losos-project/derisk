//! What each element the store reads puts in the component being read.

use quick_xml::events::BytesStart;

use super::{
    Block, RELEASES, Release,
    age::Ages,
    date::parse_date,
    draft::{Description, Draft, Field},
    proof::Proof,
};
use crate::offer::Told;

/// Collapses runs of whitespace, as XML text in AppStream is wrapped and
/// indented however the file's writer liked.
fn collapse(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// An attribute's value, unescaped.
pub(super) fn attribute(element: &BytesStart<'_>, name: &[u8]) -> Option<String> {
    element
        .attributes()
        .flatten()
        .find(|a| a.key.as_ref().as_bytes() == name)
        .and_then(|a| {
            a.normalized_value(quick_xml::XmlVersion::Implicit1_0)
                .ok()
                .map(std::borrow::Cow::into_owned)
        })
}

/// The names in `path`, for matching where an element is.
fn names(path: &[(Vec<u8>, Option<u8>)]) -> impl DoubleEndedIterator<Item = &[u8]> {
    path.iter().map(|(name, _)| name.as_slice())
}

/// An element the store reads has opened at the end of `path`.
pub(super) fn start(
    component: &mut Draft,
    path: &[(Vec<u8>, Option<u8>)],
    element: &BytesStart<'_>,
    fit: u8,
) {
    let names: Vec<&[u8]> = names(path).collect();
    let field = match names.as_slice() {
        // Inline markup inside a paragraph (`<em>`, `<code>`) keeps adding
        // to the paragraph's text.
        [b"description", .., b"p" | b"li", _]
        | [b"releases", b"release", b"description", .., b"p" | b"li", _] => return,
        [b"id"] => Some(Field::Id),
        [b"name"] => component.name.start(fit).then_some(Field::Name(fit)),
        [b"summary"] => component.summary.start(fit).then_some(Field::Summary(fit)),
        [b"developer", b"name"] if fit == 0 => Some(Field::Developer),
        [b"developer_name"] if fit == 0 => Some(Field::DeveloperName),
        [b"project_license"] => Some(Field::License),
        [b"categories", b"category"] => Some(Field::Category),
        [b"keywords", b"keyword"] => Some(Field::Keyword(fit)),
        [b"icon"] => component.cached_icon(element),
        [b"url"] => {
            component.url_kind = attribute(element, b"type").unwrap_or_default();
            Some(Field::Url)
        }
        [b"launchable"] => (attribute(element, b"type").as_deref() == Some("desktop-id"))
            .then_some(Field::Launchable),
        [b"bundle"] => match attribute(element, b"type").as_deref() {
            Some("flatpak") => Some(Field::Bundle),
            Some("losos-catalogues") => Some(Field::Offered),
            _ => None,
        },
        [b"custom", b"value"] => match attribute(element, b"key").as_deref() {
            Some(key) => Proof::named(key)
                .map(Field::Proof)
                .or_else(|| Told::named(key).map(Field::Told)),
            None => None,
        },
        [b"screenshots", b"screenshot"] => {
            component.shots.next();
            None
        }
        [b"screenshots", b"screenshot", b"image"] => {
            component.shots.wants(element, fit).then_some(Field::Shot)
        }
        [b"content_rating"] => {
            let kind = attribute(element, b"type").unwrap_or_default();
            component.age = kind.starts_with("oars-1.").then_some(0);
            None
        }
        [b"content_rating", b"content_attribute"] => {
            component.has = attribute(element, b"id").unwrap_or_default();
            component.age.map(|_| Field::Has)
        }
        [b"description", .., b"p" | b"li"] => Some(Field::Block(fit)),
        [b"releases", b"release"] => {
            release(component, element);
            None
        }
        [b"releases", b"release", b"description", .., b"p" | b"li"] if component.in_release => {
            Some(Field::Notes(fit))
        }
        _ => None,
    };
    component.text.clear();
    component.field = field;
}

/// A `<release>` opened: the previous one's notes are done, and this one
/// is kept if there is room.
fn release(component: &mut Draft, element: &BytesStart<'_>) {
    if component.in_release
        && let Some(previous) = component.releases.last_mut()
    {
        previous.notes = std::mem::take(&mut component.notes).best();
    }
    component.notes = Description::default();
    component.in_release = component.releases.len() < RELEASES;
    if !component.in_release {
        return;
    }
    let timestamp = attribute(element, b"timestamp")
        .and_then(|t| t.parse().ok())
        .or_else(|| attribute(element, b"date").and_then(|d| parse_date(&d)));
    component.releases.push(Release {
        version: attribute(element, b"version").unwrap_or_default(),
        timestamp,
        development: attribute(element, b"type").as_deref() == Some("development"),
        notes: Vec::new(),
    });
}

/// The element at the end of `path` closed: what it held goes where it
/// belongs.
pub(super) fn end(component: &mut Draft, path: &[(Vec<u8>, Option<u8>)]) {
    let Some(field) = component.field else {
        return;
    };
    // Inline markup closing inside a paragraph leaves the paragraph open.
    let closing = names(path).next_back().unwrap_or_default();
    let block_closing = matches!(closing, b"p" | b"li");
    if matches!(field, Field::Block(_) | Field::Notes(_)) && !block_closing {
        return;
    }
    let text = collapse(&component.text);
    component.text.clear();
    component.field = None;
    let block = |text: String| {
        if closing == b"li" {
            Block::Item(text)
        } else {
            Block::Paragraph(text)
        }
    };
    match field {
        Field::Id => component.id = text,
        Field::Name(_) => component.name.value = text,
        Field::Summary(_) => component.summary.value = text,
        Field::Developer => component.developer = text,
        Field::DeveloperName => component.developer_name = text,
        Field::License => component.license = text,
        Field::Category if !text.is_empty() => component.categories.push(text),
        Field::Keyword(fit) if !text.is_empty() => {
            component.keywords[usize::from(fit)].push(text.to_lowercase());
        }
        Field::Icon => component.icon = Some((text, component.icon_size)),
        Field::Url if !text.is_empty() => {
            component
                .urls
                .push((std::mem::take(&mut component.url_kind), text));
        }
        Field::Launchable => component.launchable = Some(text),
        Field::Bundle => component.bundle = Some(text),
        Field::Proof(proof) => component.verification.tell(proof, text),
        Field::Shot if !text.is_empty() => component.shots.keep(text),
        Field::Has => component.age = component.age.max(Some(Ages::of(&component.has, &text))),
        Field::Offered => component.offer.get_or_insert_default().bundle(&text),
        Field::Told(told) => component.offer.get_or_insert_default().tell(told, text),
        Field::Block(fit) if !text.is_empty() => {
            component.description.blocks[usize::from(fit)].push(block(text));
        }
        Field::Notes(fit) if !text.is_empty() => {
            component.notes.blocks[usize::from(fit)].push(block(text));
        }
        _ => {}
    }
}
