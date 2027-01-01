//! Finding a developer's accounts and what they posted.

use derisk_profiles::{Fault, Lead, Profile, Proof};

use super::fake::Net;

fn atom(author: &str, title: &str, link: &str, time: &str) -> String {
    format!(
        "<feed><entry><title>{title}</title><link href=\"{link}\"/><updated>{time}</updated>\
         <author><name>{author}</name></author><content>notes</content></entry></feed>"
    )
}

fn chess() -> Lead {
    let source = ["https://github.com/sam/chess"];
    let lead = Lead::new("io.github.sam.Chess", "Chess").with(source);
    lead.by("Sam", Proof::Owner)
}

/// GitHub's answers about Sam, who is on Mastodon and has a website.
fn github() -> Net {
    let api = "https://api.github.com/users/sam";
    let pushed = "https://github.com/sam/chess/compare/1";
    let released = "https://github.com/sam/chess/releases/tag/2";
    Net::default()
        .with(
            api,
            r#"{"login": "sam", "bio": "I make games", "blog": "example.org",
            "avatar_url": "https://avatars.githubusercontent.com/u/1"}"#,
        )
        .with(
            &format!("{api}/social_accounts"),
            r#"[{"provider": "mastodon", "url": "https://fosstodon.org/@sam"}]"#,
        )
        .with(
            "https://github.com/sam.atom",
            &atom("sam", "sam pushed chess", pushed, "2026-12-30T10:00:00Z"),
        )
        .with(
            "https://github.com/sam/chess/releases.atom",
            &atom("sam", "2.0", released, "2026-12-31T10:00:00Z"),
        )
        .with(
            "https://fosstodon.org/@sam.rss",
            "<rss><channel><item><link>https://fosstodon.org/@sam/1</link>\
             <pubDate>Fri, 01 Jan 2027 08:00:00 +0000</pubDate>\
             <description>Happy new year</description></item></channel></rss>",
        )
        .with(
            "https://example.org/",
            "<a href='https://github.com/sam'>GitHub</a>\
             <link rel=alternate type='application/rss+xml' href=/feed.xml>",
        )
        .with(
            "https://example.org/feed.xml",
            "<rss><channel><item><title>On endgames</title><link>/endgames</link>\
             <pubDate>Tue, 01 Dec 2026 08:00:00 +0000</pubDate></item></channel></rss>",
        )
}

fn posts(profile: &Profile) -> Vec<String> {
    let posts = profile.posts().iter();
    let posts = posts.map(|post| format!("{}|{}|{}", post.place(), post.title(), post.text()));
    posts.collect()
}

#[test]
fn a_github_account_leads_to_all_the_others() {
    let profile = github().find(&chess()).unwrap();
    assert_eq!(profile.about(), "I make games");
    let face = profile.picture().map(ToString::to_string);
    let avatar = "https://avatars.githubusercontent.com/u/1";
    assert_eq!(face.as_deref(), Some(avatar));
    let accounts = [
        "https://github.com/sam",
        "https://fosstodon.org/@sam",
        "https://example.org/",
    ];
    assert_eq!(Net::accounts(&profile), accounts);
    let newest_first = [
        "Mastodon||Happy new year",
        "GitHub|chess 2.0|notes",
        "GitHub|sam pushed chess|",
        "example.org|On endgames|",
    ];
    assert_eq!(posts(&profile), newest_first);
    assert!(profile.silent().is_empty());
}

#[test]
fn an_account_that_refuses_is_named() {
    let refused = Fault::Refused("fosstodon.org".into(), 403);
    let net = github().failing("https://fosstodon.org/@sam.rss", refused.clone());
    let profile = net.find(&chess()).unwrap();
    assert_eq!(profile.accounts().len(), 3);
    assert_eq!(profile.posts().len(), 3);
    let [(account, fault)] = profile.silent() else {
        panic!("not one: {:?}", profile.silent());
    };
    assert_eq!((account.label(), fault), ("Mastodon", &refused));
}

#[test]
fn githubs_feed_is_enough_when_its_program_interface_has_had_enough() {
    let busy = Fault::Refused("api.github.com".into(), 403);
    let net = github().failing("https://api.github.com/users/sam", busy);
    let profile = net.find(&chess()).unwrap();
    assert_eq!(Net::accounts(&profile), ["https://github.com/sam"]);
    assert_eq!(profile.posts().len(), 2);
}

#[test]
fn what_strangers_do_in_a_group_is_left_out() {
    let feed = atom(
        "eve",
        "eve wrote",
        "https://github.com/sam/c",
        "2026-12-30T10:00:00Z",
    );
    let net = github().with("https://github.com/sam.atom", &feed);
    let profile = net.find(&chess()).unwrap();
    assert!(posts(&profile).iter().all(|post| !post.contains("eve")));
}

#[test]
fn nobody_and_no_way_are_different_answers() {
    assert!(Net::default().find(&chess()).is_none());
    let cut = Fault::Unreachable("api.github.com".into(), "no route".into());
    let net = Net::default().failing("https://api.github.com/users/sam", cut.clone());
    let answer = derisk_profiles::Finder::new(&net).find(&chess());
    assert_eq!(answer.unwrap_err(), cut);
}
