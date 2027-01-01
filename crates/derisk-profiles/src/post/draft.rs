//! A post while it is being read.

use chrono::DateTime;

use super::Post;
use crate::{Address, Plain};

#[derive(Default)]
pub(crate) struct Draft {
    post: Post,
    /// Its text when nothing shorter is there.
    whole: String,
    /// When it last changed, for one that does not say when it came out.
    changed: Option<i64>,
    /// Whether it says that it is not for everybody's eyes.
    is_adult: bool,
}

impl Draft {
    /// How many letters of a post are shown.
    const fn most() -> usize {
        600
    }

    /// An element starts, of which `said` tells the attributes.
    pub(crate) fn open(
        &mut self,
        address: &Address,
        name: &str,
        said: &dyn Fn(&str) -> Option<String>,
    ) {
        let to = |said: Option<String>| address.join(&said?);
        match name {
            "link" if said("rel").is_none_or(|rel| rel == "alternate") => {
                let link = to(said("href"));
                self.post.link = self.post.link.take().or(link);
            }
            "media:content" | "enclosure" if self.post.picture.is_none() => {
                let is_picture = said("medium").is_some_and(|medium| medium == "image")
                    || said("type").is_some_and(|kind| kind.starts_with("image/"));
                self.post.picture = to(said("url")).filter(|_| is_picture);
            }
            _ => {}
        }
        // The smaller of two is enough here, where there is one. One that
        // stands alone is the face of whoever did something on a forge.
        if name == "media:thumbnail" && self.post.picture.is_some() {
            let small = to(said("url"));
            self.post.picture = small.or_else(|| self.post.picture.take());
        }
    }

    /// The element `name` ends, which was in `within` and held `text`.
    pub(crate) fn close(&mut self, address: &Address, (within, name): (&str, &str), text: &str) {
        let post = &mut self.post;
        match name {
            "title" => post.title = Plain::of(text, 200).replace('\n', " "),
            "link" if !text.trim().is_empty() => post.link = address.join(text),
            "guid" if post.link.is_none() => post.link = Address::new(text),
            "description" | "summary" => post.text = Plain::of(text, Self::most()),
            "content" | "content:encoded" => self.whole = Plain::of(text, Self::most()),
            "pubDate" | "published" | "dc:date" => post.time = Self::time(text),
            "updated" => self.changed = Self::time(text),
            "name" | "username" if within == "author" => post.authors.push(text.to_owned()),
            "media:rating" => self.is_adult |= text.trim() == "adult",
            _ => {}
        }
    }

    /// The post, unless there is nothing in it.
    pub(crate) fn finish(self) -> Option<Post> {
        let mut post = self.post;
        if post.text.is_empty() {
            post.text = self.whole;
        }
        post.time = post.time.or(self.changed);
        post.picture = post.picture.filter(|_| !self.is_adult);
        let is_empty = post.title.is_empty() && post.text.is_empty() && post.picture.is_none();
        (!is_empty).then_some(post)
    }

    /// Atom's dates and RSS's.
    fn time(text: &str) -> Option<i64> {
        let text = text.trim();
        let time = DateTime::parse_from_rfc3339(text);
        let time = time.or_else(|_| DateTime::parse_from_rfc2822(text));
        time.ok().map(|time| time.timestamp())
    }
}
