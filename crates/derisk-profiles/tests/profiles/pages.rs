//! Web pages, and the text in them.

use derisk_profiles::{Address, Page, Plain};

fn read(html: &str) -> Page {
    Page::read(&Address::new("https://gitlab.com/sam").unwrap(), html)
}

#[test]
fn a_page_names_its_owners_others() {
    let page = read(
        r#"<head><meta property="og:description" content="I make &amp; break games">
        <meta content='/face.png' property='og:image'>
        <link rel="alternate" type="application/atom+xml" href="/sam.atom">
        <script>var a = '<a rel="me" href="https://evil.example.org">';</script>
        <!-- <a rel="me" href="https://old.example.org">old</a> --></head>
        <a class=x rel="nofollow me" href=https://fosstodon.org/@sam>M</a>
        <a rel="me" href="/-/external_redirect?rel=me&amp;url=https%3A%2F%2Fexample.org%2F">W</a>
        <a href="https://example.net/">friend</a>"#,
    );
    assert_eq!(page.about(), "I make & break games");
    let text = |all: &[Address]| all.iter().map(ToString::to_string).collect::<Vec<_>>();
    assert_eq!(text(page.feeds()), ["https://gitlab.com/sam.atom"]);
    let face = page.picture().map(ToString::to_string);
    assert_eq!(face.as_deref(), Some("https://gitlab.com/face.png"));
    let own = ["https://fosstodon.org/@sam", "https://example.org/"];
    assert_eq!(text(page.own()), own);
    assert_eq!(page.links().len(), 3);
}

#[test]
fn gitlabs_own_words_are_nobodys() {
    let said = |about: &str| {
        let site = r#"<meta property="og:site_name" content="GitLab">"#;
        let about = format!(r#"<meta property="og:description" content="{about}">"#);
        read(&format!("{site}{about}")).about().to_owned()
    };
    assert_eq!(said("GitLab Community Edition"), "");
    assert_eq!(said("KDE Invent (Gitlab)"), "");
    assert_eq!(said("I paint"), "I paint");
}

#[test]
fn an_app_is_named_by_its_id_or_as_a_word() {
    let id = "org.example.Chess";
    let names = |html: &str| Page::names(html, id, "Chess");
    assert!(names(
        "<a href='https://flathub.org/apps/org.example.chess'>Get it</a>"
    ));
    assert!(names("<p>I wrote <b>Chess</b>, a game.</p>"));
    assert!(!names("<p>Chessboards for sale</p>"));
    assert!(!names("<p>org.example.Chess2</p>"));
    assert!(
        !Page::names("<p>Go is a game</p>", "org.example.Go", "Go"),
        "too short"
    );
}

#[test]
fn text_has_nothing_that_acts() {
    let html = "<p>Hi &lt;b&gt;, it&#39;s <b>new</b></p><style>p{}</style>\
        <script>steal()</script><p>Second<br>third \u{202e}line</p>";
    assert_eq!(Plain::of(html, 100), "Hi <b>, it's new\nSecond\nthird line");
    assert_eq!(Plain::of("a  b\nc < d & e", 100), "a b\nc < d & e");
    assert_eq!(Plain::of("one two three", 7), "one two…");
    assert_eq!(Plain::of("<p>never closed <a href='", 100), "never closed");
    assert_eq!(
        Plain::decoded("&#x110000; &nosuch; &#55296;&"),
        "&#x110000; &nosuch; &#55296;&"
    );
}
