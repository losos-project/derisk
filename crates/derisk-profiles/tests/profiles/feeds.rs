//! Feeds as the services give them.

use derisk_profiles::{Address, Feed, Post};

/// A post on Mastodon with a picture, and one whose picture is not for
/// everybody.
const fn mastodon() -> &'static str {
    r#"<?xml version="1.0" encoding="UTF-8"?>
<rss version="2.0" xmlns:media="http://search.yahoo.com/mrss/"><channel>
<title>Sam</title><description>Public posts from @sam@fosstodon.org</description>
<image><url>https://cdn.fosstodon.org/face.png</url><title>Sam</title></image>
<item><guid isPermaLink="true">https://fosstodon.org/@sam/1</guid>
<link>https://fosstodon.org/@sam/1</link><pubDate>Thu, 31 Dec 2026 19:24:13 +0000</pubDate>
<description>&lt;p&gt;Chess 2 is &lt;a href="x"&gt;out&lt;/a&gt;&lt;br&gt;Get it&lt;/p&gt;</description>
<media:content url="https://cdn.fosstodon.org/big.png" type="image/png" medium="image">
<media:rating scheme="urn:simple">nonadult</media:rating></media:content></item>
<item><link>https://fosstodon.org/@sam/2</link><pubDate>Wed, 30 Dec 2026 09:00:00 +0100</pubDate>
<description>&lt;p&gt;Hm&lt;/p&gt;</description>
<media:content url="https://cdn.fosstodon.org/no.png" type="image/png" medium="image">
<media:rating scheme="urn:simple">adult</media:rating></media:content></item>
</channel></rss>"#
}

/// What someone did on GitLab, and a release.
const fn gitlab() -> &'static str {
    r#"<?xml version="1.0" encoding="UTF-8"?>
<feed xmlns="http://www.w3.org/2005/Atom" xmlns:media="http://search.yahoo.com/mrss/">
<title>Sam activity</title><entry><id>tag:gitlab.com,2026-12-31:1</id>
<link href="https://gitlab.com/sam/chess/-/commits/main"/>
<title>Sam pushed to project branch main at Sam / chess</title>
<updated>2026-12-31T19:24:13Z</updated>
<media:thumbnail width="40" height="40" url="https://gitlab.com/uploads/face.png"/>
<author><username>sam</username><name>Sam</name></author>
<summary type="html"><div xmlns="http://www.w3.org/1999/xhtml"><p>Fix a &amp; b</p></div></summary>
</entry></feed>"#
}

fn read(xml: &str) -> Vec<Post> {
    let at = Address::new("https://example.org/feed").unwrap();
    Feed::read(&at, xml.as_bytes()).unwrap().posts().to_vec()
}

fn at(address: Option<&Address>) -> String {
    address.map_or_default(ToString::to_string)
}

#[test]
fn reads_what_mastodon_gives() {
    let posts = read(mastodon());
    assert_eq!(posts.len(), 2);
    assert_eq!(posts[0].title(), "");
    assert_eq!(posts[0].text(), "Chess 2 is out\nGet it");
    assert_eq!(posts[0].time(), Some(1_798_745_053));
    assert_eq!(at(posts[0].link()), "https://fosstodon.org/@sam/1");
    assert_eq!(at(posts[0].picture()), "https://cdn.fosstodon.org/big.png");
    assert_eq!(posts[1].time(), Some(1_798_617_600));
    assert_eq!(posts[1].picture(), None, "not for everybody");
}

#[test]
fn reads_what_gitlab_gives() {
    let posts = read(gitlab());
    assert_eq!(posts.len(), 1);
    assert_eq!(
        posts[0].title(),
        "Sam pushed to project branch main at Sam / chess"
    );
    assert_eq!(posts[0].text(), "Fix a & b");
    assert_eq!(posts[0].time(), Some(1_798_745_053));
    assert_eq!(posts[0].picture(), None, "a face is no picture of the post");
}

#[test]
fn a_website_may_have_both_a_summary_and_everything() {
    let posts = read(
        r"<rss><channel><item><title>A &amp;amp; B&#8230;</title><link>/a</link>
        <description>Short</description>
        <content:encoded><![CDATA[<p>All of it</p>]]></content:encoded></item>
        <item><title></title></item>
        <item><content:encoded><![CDATA[<p>All <i>of</i> it</p>]]></content:encoded></item>
        </channel></rss>",
    );
    assert_eq!(posts.len(), 2, "one is empty");
    assert_eq!((posts[0].title(), posts[0].text()), ("A & B…", "Short"));
    assert_eq!(at(posts[0].link()), "https://example.org/a");
    assert_eq!(posts[1].text(), "All of it");
}

#[test]
fn a_feed_cannot_do_harm() {
    let at = Address::new("https://example.org/feed").unwrap();
    let is_no_feed = |xml: &str| Feed::read(&at, xml.as_bytes()).is_err();
    assert!(is_no_feed("<html><body>Sign in</body></html>"));
    assert!(is_no_feed(""));
    assert!(is_no_feed("\u{0}\u{1}"));
    // Nothing that a feed defines itself is put in.
    let posts = read(
        r#"<!DOCTYPE rss [<!ENTITY a SYSTEM "file:///etc/passwd"><!ENTITY b "&a;&a;">]>
        <rss><channel><item><title>x &b; y</title><link>javascript:alert(1)</link>
        <enclosure type="image/png" url="http://192.168.0.1/"/></item></channel></rss>"#,
    );
    assert_eq!(posts[0].title(), "x &b; y");
    assert_eq!((posts[0].link(), posts[0].picture()), (None, None));
    // What breaks off has the posts before that, and no feed has too many.
    let item = "<item><title>Post</title></item>";
    assert_eq!(read(&format!("<rss>{item}<item><title>Br")).len(), 1);
    assert_eq!(read(&format!("<rss>{}</rss>", item.repeat(500))).len(), 30);
}
