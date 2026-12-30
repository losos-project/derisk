//! Goes through the XML element by element, a component at a time.

use std::io::BufRead;

use quick_xml::{
    Reader,
    events::{BytesEnd, BytesRef, BytesStart, Event},
};

use super::{
    Component, Error, Kind, Language,
    draft::Draft,
    element::{attribute, end, start},
};

pub(super) fn parse_xml(input: impl BufRead, language: &Language) -> Result<Vec<Component>, Error> {
    let mut reader = Reader::from_reader(input);
    let mut catalogue = Catalogue {
        language,
        components: Vec::new(),
        path: Vec::new(),
        draft: None,
    };
    let mut buf = Vec::new();
    loop {
        let event = reader
            .read_event_into(&mut buf)
            .map_err(|e| Error(format!("at byte {}: {e}", reader.buffer_position())))?;
        match event {
            Event::Start(element) => catalogue.opened(&element),
            Event::Empty(element) => catalogue.empty(&element),
            Event::Text(text) => catalogue.text(text.as_ref()),
            Event::CData(text) => catalogue.text(text.as_ref()),
            Event::GeneralRef(reference) => catalogue.reference(&reference),
            Event::End(element) => catalogue.closed(&element),
            Event::Eof if catalogue.draft.is_some() => {
                return Err(Error("it ends in the middle of an app".into()));
            }
            Event::Eof => return Ok(catalogue.components),
            _ => {}
        }
        buf.clear();
    }
}

/// The catalogue as far as it has been read.
struct Catalogue<'a> {
    language: &'a Language,
    components: Vec<Component>,
    /// Element names from the component down, with each one's language fit;
    /// `None` for an element in a language that is not kept, whose children
    /// are skipped with it.
    path: Vec<(Vec<u8>, Option<u8>)>,
    /// The component being read.
    draft: Option<Draft>,
}

impl Catalogue<'_> {
    /// How the text of the innermost element's language fits.
    fn inherited_fit(&self) -> Option<u8> {
        self.path.last().map_or(Some(0), |(_, fit)| *fit)
    }

    fn opened(&mut self, element: &BytesStart<'_>) {
        let name = element.local_name();
        let inherited = self.inherited_fit();
        let Some(component) = self.draft.as_mut() else {
            if name.as_ref() == "component" {
                self.begin(element);
            }
            return;
        };
        let fit = match attribute(element, b"xml:lang") {
            Some(lang) => inherited.and(self.language.fit(Some(&lang))),
            None => inherited,
        };
        self.path.push((name.as_ref().as_bytes().to_vec(), fit));
        if let Some(fit) = fit {
            start(component, &self.path, element, fit);
        }
    }

    /// Starts on a component.
    fn begin(&mut self, element: &BytesStart<'_>) {
        let kind = match attribute(element, b"type").as_deref() {
            Some("desktop-application" | "desktop") => Kind::Desktop,
            Some("console-application") => Kind::Console,
            _ => Kind::Other,
        };
        self.draft = Some(Draft {
            kind: Some(kind),
            ..Draft::default()
        });
        self.path.clear();
    }

    /// `<release version="1" date="…"/>` and the like: no text, but a
    /// release all the same.
    fn empty(&mut self, element: &BytesStart<'_>) {
        let fit = self.inherited_fit();
        let Some(component) = self.draft.as_mut() else {
            return;
        };
        let name = element.local_name();
        self.path.push((name.as_ref().as_bytes().to_vec(), fit));
        if let Some(fit) = fit {
            start(component, &self.path, element, fit);
        }
        end(component, &self.path);
        self.path.pop();
    }

    /// The component being read, while the text of an element is wanted.
    fn wanting_text(&mut self) -> Option<&mut Draft> {
        self.draft.as_mut().filter(|draft| draft.field.is_some())
    }

    fn text(&mut self, text: &str) {
        if let Some(component) = self.wanting_text() {
            component.text.push_str(text);
        }
    }

    /// A character written as `&#8230;` or `&amp;`.
    fn reference(&mut self, reference: &BytesRef<'_>) {
        let Some(component) = self.wanting_text() else {
            return;
        };
        if let Ok(Some(c)) = reference.resolve_char_ref() {
            component.text.push(c);
        } else if let Some(value) = quick_xml::escape::resolve_predefined_entity(reference.as_ref())
        {
            component.text.push_str(value);
        }
    }

    fn closed(&mut self, element: &BytesEnd<'_>) {
        if self.path.is_empty() && element.local_name().as_ref() == "component" {
            let done = self.draft.take().and_then(Draft::finish);
            self.components.extend(done);
        } else if let Some(component) = self.draft.as_mut() {
            end(component, &self.path);
            self.path.pop();
        }
    }
}
