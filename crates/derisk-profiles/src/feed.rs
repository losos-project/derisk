//! RSS and Atom, as far as the Store shows them.

use quick_xml::{
    Reader,
    events::{BytesRef, BytesStart, Event},
};

use crate::{Address, Fault, Post, post::Draft};

/// What a feed holds.
#[derive(Clone, Debug, Default)]
pub struct Feed {
    about: String,
    picture: Option<Address>,
    posts: Vec<Post>,
}

/// A feed as far as it has been read.
struct Reading {
    feed: Feed,
    /// The names of the elements that are open.
    path: Vec<String>,
    text: String,
    /// How deep in markup it is that stands in the feed as it is.
    markup: usize,
    post: Option<Draft>,
}

impl Feed {
    /// How many posts are read of one feed.
    const fn most() -> usize {
        30
    }

    /// Reads the feed `xml`, whose links start from `address`. One that
    /// breaks off has the posts before that.
    ///
    /// # Errors
    /// When it is no feed.
    pub fn read(address: &Address, xml: &[u8]) -> Result<Self, Fault> {
        let mut reader = Reader::from_reader(xml);
        reader.config_mut().expand_empty_elements = true;
        let mut reading = Reading {
            feed: Self::default(),
            path: Vec::new(),
            text: String::new(),
            markup: 0,
            post: None,
        };
        let mut is_feed = false;
        let mut buffer = Vec::new();
        while reading.feed.posts.len() < Self::most() {
            match reader.read_event_into(&mut buffer) {
                Ok(Event::Start(element)) => {
                    is_feed |= ["rss", "feed", "rdf:RDF"].contains(&element.name().as_ref());
                    if !is_feed {
                        break;
                    }
                    reading.open(address, &element);
                }
                Ok(Event::Text(text)) => reading.say(text.as_ref()),
                Ok(Event::CData(text)) => reading.say(text.as_ref()),
                Ok(Event::GeneralRef(letter)) => reading.letter(&letter),
                Ok(Event::End(element)) => reading.close(address, element.name().as_ref()),
                Ok(Event::Eof) | Err(_) => break,
                Ok(_) => {}
            }
            buffer.clear();
        }
        let unread = || Fault::Unread(address.host().to_owned());
        is_feed.then_some(reading.feed).ok_or_else(unread)
    }

    /// What it says of itself.
    #[must_use]
    pub fn about(&self) -> &str {
        &self.about
    }

    /// The picture of whoever posts there.
    #[must_use]
    pub const fn picture(&self) -> Option<&Address> {
        self.picture.as_ref()
    }

    /// Its posts, as it lists them.
    #[must_use]
    pub fn posts(&self) -> &[Post] {
        &self.posts
    }

    pub(crate) fn into_posts(self) -> Vec<Post> {
        self.posts
    }
}

impl Reading {
    fn open(&mut self, address: &Address, element: &BytesStart<'_>) {
        let name = element.name().as_ref().to_owned();
        // GitLab says `html` and gives the markup itself all the same.
        let texts = ["content", "description", "summary"];
        let within = self.path.last().map_or("", String::as_str);
        if self.post.is_some() && texts.contains(&within) {
            self.markup = self.markup.max(1);
        }
        if self.markup > 0 {
            self.markup += 1;
            self.text.extend(["<", &name, ">"]);
            return;
        }
        let said = |wanted: &str| {
            let mut said = element.attributes().flatten();
            let said = said.find(|said| said.key.as_ref() == wanted)?;
            Some(crate::Plain::decoded(said.value.as_ref()))
        };
        if name == "item" || name == "entry" {
            self.post = Some(Draft::default());
        } else if let Some(post) = &mut self.post {
            post.open(address, &name, &said);
        }
        self.text.clear();
        self.markup = usize::from(said("type").as_deref() == Some("xhtml"));
        self.path.push(name);
    }

    fn say(&mut self, text: &str) {
        if self.markup > 0 {
            self.text
                .push_str(&text.replace('&', "&amp;").replace('<', "&lt;"));
        } else {
            self.text.push_str(text);
        }
    }

    /// A letter written as `&#8230;` or `&amp;`.
    fn letter(&mut self, letter: &BytesRef<'_>) {
        let written = format!("&{};", letter.as_ref() as &str);
        let letter = crate::Plain::decoded(&written);
        self.say(&letter);
    }

    fn close(&mut self, address: &Address, name: &str) {
        if self.markup > 1 {
            self.markup -= 1;
            self.text.extend(["</", name, ">"]);
            return;
        }
        self.markup = 0;
        self.path.pop();
        let within = self.path.last().map_or("", String::as_str);
        let text = std::mem::take(&mut self.text);
        if name == "item" || name == "entry" {
            let post = self.post.take().and_then(Draft::finish);
            self.feed.posts.extend(post);
        } else if let Some(post) = &mut self.post {
            post.close(address, (within, name), &text);
        } else {
            match (within, name) {
                ("channel", "description") | ("feed", "subtitle") => {
                    self.feed.about = crate::Plain::of(&text, 400);
                }
                ("image", "url") => self.feed.picture = address.join(&text),
                _ => {}
            }
        }
    }
}
