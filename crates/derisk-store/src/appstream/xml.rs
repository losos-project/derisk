//! Goes through the XML element by element, a component at a time.

use std::io::BufRead;

use quick_xml::{Reader, events::Event};

use super::{
    Component, Error, Kind, Language,
    draft::Draft,
    element::{attribute, end, start},
};

pub(super) fn parse_xml(input: impl BufRead, language: &Language) -> Result<Vec<Component>, Error> {
    let mut reader = Reader::from_reader(input);
    let mut components = Vec::new();
    let mut buf = Vec::new();
    // Element names from the component down, with each one's language fit;
    // `None` for an element in a language that is not kept, whose children
    // are skipped with it.
    let mut path: Vec<(Vec<u8>, Option<u8>)> = Vec::new();
    let mut draft: Option<Draft> = None;
    loop {
        let event = reader
            .read_event_into(&mut buf)
            .map_err(|e| Error(format!("at byte {}: {e}", reader.buffer_position())))?;
        match event {
            Event::Start(element) => {
                let name = element.local_name();
                if name.as_ref() == "component" && draft.is_none() {
                    let kind = match attribute(&element, b"type").as_deref() {
                        Some("desktop-application") => Kind::Desktop,
                        Some("console-application") => Kind::Console,
                        _ => Kind::Other,
                    };
                    draft = Some(Draft {
                        kind: Some(kind),
                        ..Draft::default()
                    });
                    path.clear();
                    continue;
                }
                let Some(component) = draft.as_mut() else {
                    continue;
                };
                let inherited = path.last().map_or(Some(0), |(_, fit)| *fit);
                let fit = match attribute(&element, b"xml:lang") {
                    Some(lang) => inherited.and(language.fit(Some(&lang))),
                    None => inherited,
                };
                path.push((name.as_ref().as_bytes().to_vec(), fit));
                if let Some(fit) = fit {
                    start(component, &path, &element, fit);
                }
            }
            Event::Empty(element) => {
                // `<release version="1" date="…"/>` and the like: no text,
                // but a release all the same.
                let Some(component) = draft.as_mut() else {
                    continue;
                };
                let name = element.local_name();
                path.push((
                    name.as_ref().as_bytes().to_vec(),
                    path.last().map_or(Some(0), |(_, fit)| *fit),
                ));
                if let Some(fit) = path.last().and_then(|(_, fit)| *fit) {
                    start(component, &path, &element, fit);
                }
                end(component, &path);
                path.pop();
            }
            Event::Text(text) => {
                if let Some(component) = draft.as_mut()
                    && component.field.is_some()
                {
                    component.text.push_str(text.as_ref());
                }
            }
            Event::CData(text) => {
                if let Some(component) = draft.as_mut()
                    && component.field.is_some()
                {
                    component.text.push_str(text.as_ref());
                }
            }
            Event::GeneralRef(reference) => {
                if let Some(component) = draft.as_mut()
                    && component.field.is_some()
                {
                    if let Ok(Some(c)) = reference.resolve_char_ref() {
                        component.text.push(c);
                    } else if let Some(value) =
                        quick_xml::escape::resolve_predefined_entity(reference.as_ref())
                    {
                        component.text.push_str(value);
                    }
                }
            }
            Event::End(element) => {
                let name = element.local_name();
                if path.is_empty() && name.as_ref() == "component" {
                    if let Some(done) = draft.take().and_then(Draft::finish) {
                        components.push(done);
                    }
                    continue;
                }
                if let Some(component) = draft.as_mut() {
                    end(component, &path);
                    path.pop();
                }
            }
            Event::Eof if draft.is_some() => {
                return Err(Error("it ends in the middle of an app".into()));
            }
            Event::Eof => break,
            _ => {}
        }
        buf.clear();
    }
    Ok(components)
}
