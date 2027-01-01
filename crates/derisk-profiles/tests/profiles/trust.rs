//! Showing nobody rather than somebody else.

use derisk_profiles::{Address, Lead, Proof};

use super::fake::Net;

const fn site() -> &'static str {
    "https://example.org/"
}

/// An app whose developer nobody has proven.
fn unproven() -> Lead {
    let source = ["https://gitlab.com/sam/chess"];
    Lead::new("org.example.Chess", "Chess")
        .by("Sam", Proof::None)
        .with(source)
}

#[test]
fn without_proof_an_account_has_to_name_the_app() {
    let html = "<a rel=me href='https://fosstodon.org/@sam'>me</a>";
    let silent = Net::default().with(site(), html);
    assert!(silent.find(&unproven()).is_none());
    let naming = Net::default().with(site(), &format!("{html}<p>Play Chess!</p>"));
    let profile = naming.find(&unproven()).unwrap();
    assert_eq!(
        Net::accounts(&profile),
        [site(), "https://fosstodon.org/@sam"]
    );
}

#[test]
fn one_that_names_the_app_vouches_for_those_it_links_to() {
    let repository = "https://gitlab.com/sam/chess";
    let net = Net::default()
        .with(site(), &format!("Chess: <a href='{repository}'>source</a>"))
        .with("https://gitlab.com/sam", "");
    let profile = net.find(&unproven()).unwrap();
    assert_eq!(Net::accounts(&profile), [site(), "https://gitlab.com/sam"]);
}

#[test]
fn a_website_may_name_the_app_by_its_source() {
    let to = |repository: &str| {
        let html = format!("<a href='https://gitlab.com/{repository}'>source</a>");
        Net::default().with(site(), &html).find(&unproven())
    };
    assert!(to("sam/chess/-/releases").is_some());
    assert!(to("sam/poker").is_none());
    let named = Lead::new("org.example.Chess", "Chess (Beta)");
    let net = Net::default().with(site(), "<h1>Chess</h1>");
    assert!(net.find(&named).is_some());
}

#[test]
fn a_domain_with_a_new_owner_is_not_the_developers() {
    let account = Address::new("https://gitlab.gnome.org/sam").unwrap();
    let lead = Lead::new("org.example.Chess", "Chess").by("Sam", Proof::Account(account));
    let page = "https://gitlab.gnome.org/sam";
    let net = Net::default().with(page, "").with(site(), "Casino, casino");
    assert_eq!(Net::accounts(&net.find(&lead).unwrap()), [page]);
    let linked = format!("<a href='{page}'>code</a>");
    let net = Net::default().with(page, "").with(site(), &linked);
    assert_eq!(Net::accounts(&net.find(&lead).unwrap()), [site(), page]);
}

#[test]
fn a_link_alone_proves_nothing_of_who_is_linked() {
    // Sam links to Ann's page, which says more of Ann, and nothing of Sam.
    let sam = "https://gitlab.com/sam";
    let ann = "https://gitlab.com/ann";
    let me = |to: &str| format!("<a rel=me href='{to}'>me</a>");
    let lead = Lead::new("io.gitlab.sam.Chess", "Chess").by("Sam", Proof::Owner);
    let net = Net::default()
        .with(sam, &me(ann))
        .with(ann, &me("https://fosstodon.org/@ann"));
    assert_eq!(Net::accounts(&net.find(&lead).unwrap()), [sam, ann]);
    let asked = net.asked();
    assert!(
        !asked.iter().any(|to| to.contains("fosstodon")),
        "{asked:?}"
    );
}

#[test]
fn gitlab_asking_for_a_password_means_nobody() {
    let sam = "https://gitlab.com/sam";
    let lead = Lead::new("io.gitlab.sam.Chess", "Chess").by("Sam", Proof::Owner);
    let net = Net::default().sent(sam, "https://gitlab.com/users/sign_in", "Sign in");
    assert!(net.find(&lead).is_none());
}

#[test]
fn two_addresses_of_one_website_are_one() {
    let lead = Lead::new("org.example.Chess", "Chess")
        .by("Sam", Proof::Owner)
        .with(["https://chess.example.net/"]);
    let new = "https://chess.example.net/";
    let net = Net::default().sent(site(), new, "Chess").with(new, "Chess");
    assert_eq!(Net::accounts(&net.find(&lead).unwrap()), [new]);
}

#[test]
fn whoever_proved_the_domain_need_not_name_the_app() {
    let lead = Lead::new("org.example.Chess", "Chess").by("Sam", Proof::Owner);
    let login = "https://login.example.org/?from=42";
    let net = Net::default().sent(site(), login, "Sign in");
    assert_eq!(Net::accounts(&net.find(&lead).unwrap()), [site()]);
}

#[test]
fn an_account_that_moved_to_a_known_one_is_not_shown_twice() {
    let new = "https://example.net/";
    let html = "<a rel=me href='https://old.example/'>me</a> Chess";
    let net = Net::default()
        .sent(site(), new, html)
        .sent("https://old.example/", new, html);
    assert_eq!(Net::accounts(&net.find(&unproven()).unwrap()), [new]);
}

#[test]
fn a_site_that_sends_people_to_its_host_is_gone() {
    let host = "https://sourceforge.net/projects/chess";
    let net = Net::default().sent(site(), host, "Chess");
    assert!(net.find(&unproven()).is_none());
}

#[test]
fn a_loop_of_links_ends() {
    let me = |to: &str| format!("Chess <a rel=me href='{to}'>me</a>");
    let many: String = (0..50)
        .map(|n| me(&format!("https://fosstodon.org/@sam{n}")))
        .collect();
    let sam = "https://gitlab.com/sam";
    let lead = Lead::new("io.gitlab.sam.Chess", "Chess").by("Sam", Proof::Owner);
    let net = Net::default()
        .with(sam, &me(site()))
        .with(site(), &format!("{}{many}", me(sam)));
    assert_eq!(net.find(&lead).unwrap().accounts().len(), 12);
}
