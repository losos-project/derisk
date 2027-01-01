//! Which addresses are followed, and what account each one is.

use derisk_profiles::{Account, Address, Service};

fn address(text: &str) -> Address {
    Address::new(text).unwrap()
}

fn account(text: &str) -> Option<(Service, String)> {
    let account = Account::of(&address(text))?;
    Some((account.service(), account.name().to_owned()))
}

#[test]
fn only_servers_on_the_internet_are_asked() {
    for inner in [
        "https://localhost/",
        "https://printer/",
        "https://router.lan/",
        "https://nas.local/x",
        "https://127.0.0.1/",
        "https://[::1]/",
        "https://2130706433/",
        "https://example.org:8080/",
        "https://me:word@example.org/",
        "https://example.org\\@router.lan/",
        "https://.org/",
        "ftp://example.org/",
        "file:///etc/passwd",
        "javascript:alert(1)",
        "",
    ] {
        assert_eq!(Address::new(inner), None, "{inner}");
    }
    let plain = address("http://Example.org?a=b#part");
    assert_eq!(plain.to_string(), "https://example.org/?a=b");
    let odd = address("https://example.org/a b\"><script>");
    assert_eq!(
        odd.to_string(),
        "https://example.org/a%20b%22%3E%3Cscript%3E"
    );
}

#[test]
fn links_start_from_their_page() {
    let page = address("https://example.org/blog/one?x=1");
    let joined = |link: &str| page.join(link).map(|to| to.to_string());
    let is = |to: &str| Some(to.to_owned());
    assert_eq!(joined("two.html"), is("https://example.org/blog/two.html"));
    assert_eq!(joined("./feed"), is("https://example.org/blog/feed"));
    assert_eq!(joined("/feed"), is("https://example.org/feed"));
    assert_eq!(
        joined("//cdn.example.net/a"),
        is("https://cdn.example.net/a")
    );
    assert_eq!(joined("mailto:sam@example.org"), None);
    assert_eq!(joined("#top"), None);
}

#[test]
fn an_address_says_whose_account_it_is() {
    let is = |service, name: &str| Some((service, name.to_owned()));
    let github = is(Service::GitHub, "sam");
    assert_eq!(account("https://github.com/sam/chess/issues"), github);
    assert_eq!(account("https://github.com/sponsors/sam"), github);
    let gitlab = is(Service::GitLab, "sam");
    assert_eq!(account("https://gitlab.gnome.org/sam"), gitlab);
    assert_eq!(
        account("https://codeberg.org/sam/a"),
        is(Service::Forgejo, "sam")
    );
    assert_eq!(
        account("https://fosstodon.org/@sam"),
        is(Service::Mastodon, "sam")
    );
    let bluesky = is(Service::Bluesky, "sam.example.org");
    assert_eq!(account("https://bsky.app/profile/sam.example.org"), bluesky);
    let website = is(Service::Website, "example.org");
    assert_eq!(account("https://www.example.org/about"), website);
    assert_eq!(account("https://github.com/"), None);
    assert_eq!(account("https://x.com/intent/post?text=hi"), None);
}

#[test]
fn one_account_has_many_pages() {
    let of = |text: &str| Account::of(&address(text)).unwrap();
    let sam = of("https://github.com/Sam");
    assert!(sam.is(&of("https://github.com/sam/chess")));
    assert!(sam.has(&address("https://github.com/sam/chess/releases")));
    assert!(!sam.is(&of("https://gitlab.com/sam")));
    assert!(!of("https://gitlab.com/sam").is(&of("https://gitlab.gnome.org/sam")));
    let site = of("https://example.org/");
    assert!(site.is(&of("https://blog.example.org/")));
    assert!(!site.is(&of("https://notexample.org/")));
}
