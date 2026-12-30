//! What each element the store reads puts in the component being read.

use quick_xml::events::BytesStart;

use super::{
    Block, RELEASES, Release,
    date::parse_date,
    draft::{Description, Draft, Field},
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
        [b"icon"] => icon(component, element),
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
            Some("flathub::verification::verified") => Some(Field::Verified),
            Some(key) => Told::named(key).map(Field::Told),
            None => None,
        },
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

/// A cached `<icon>` at the size the store draws best, 64 or 128 pixels.
fn icon(component: &mut Draft, element: &BytesStart<'_>) -> Option<Field> {
    if attribute(element, b"type").as_deref() != Some("cached") {
        return None;
    }
    // A HiDPI copy lives in `<size>x<size>@2`; the plain one is enough.
    if attribute(element, b"scale").is_some_and(|s| s != "1") {
        return None;
    }
    let size: u32 = attribute(element, b"width")
        .and_then(|w| w.parse().ok())
        .unwrap_or(64);
    let better = |kept: u32| (size == 64) || (kept != 64 && size > kept);
    if component.icon.is_some() && !better(component.icon_size) {
        return None;
    }
    component.icon_size = size;
    Some(Field::Icon)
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
        Field::Verified => component.verified = text == "true",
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
