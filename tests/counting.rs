//! The counts of visits, signups, free-app clicks and email copies (static/js/count.js): where a
//! visitor came from, what is sent, and that nothing is sent or stored without an address to send to.

use std::process::Command;
use std::sync::OnceLock;

use site_checks::Site;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");
const COUNTER: &str = "https://fixture.goatcounter.com/count";

fn site() -> &'static Site {
    static SITE: OnceLock<Site> = OnceLock::new();
    SITE.get_or_init(Site::build)
}

/// Runs an expression in Node with the functions of static/js/count.js in scope.
fn node(expression: &str) -> String {
    let script = format!(
        "const {{sourceOf, countUrl}} = require('{ROOT}/static/js/count.js'); \
         process.stdout.write(String({expression}))"
    );
    let output = Command::new("node")
        .args(["-e", &script])
        .output()
        .expect("run node (it must be on the PATH)");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn the_source_is_the_address_then_the_app_then_the_page_before() {
    let phone = "Mozilla/5.0 (iPhone; CPU iPhone OS 27_2 like Mac OS X)";
    for (search, referrer, agent, source) in [
        ("?ref=hellofork-reel", "", phone, "hellofork-reel"),
        // The address wins over the app.
        ("?ref=bio", "", "Instagram 400.0", "bio"),
        (
            "",
            "",
            "Mozilla/5.0 Instagram 400.0.0 (iPhone)",
            "instagram",
        ),
        (
            "",
            "",
            "Mozilla/5.0 musical_ly_40 BytedanceWebview",
            "tiktok",
        ),
        ("", "https://l.instagram.com/?u=1", phone, "instagram"),
        ("", "https://www.google.fr/", phone, "google"),
        ("", "https://t.co/abc", phone, "x"),
        (
            "",
            "https://www.some-blog.example/post",
            phone,
            "some-blog-example",
        ),
        ("", "https://edtheginger.com/daily/", phone, "direct"),
        ("", "", phone, "direct"),
        ("", "not an address", phone, "direct"),
        ("?ref=", "", phone, "direct"),
    ] {
        assert_eq!(
            node(&format!(
                "sourceOf('{search}', '{referrer}', 'edtheginger.com', '{agent}')"
            )),
            source,
            "{search:?} {referrer:?} {agent:?}"
        );
    }
}

/// Whatever is in the address, the signup endpoint takes the source: [a-z0-9-], 32 at most.
#[test]
fn any_source_fits_the_signup_endpoint() {
    for text in [
        "Instagram Bio!",
        "<script>",
        "a-very-long-source-name-that-goes-on-and-on",
        "%C3%A9t%C3%A9",
        "--x--",
    ] {
        let source = node(&format!("sourceOf('?ref={text}', '', 'h', '')"));
        assert!(
            (1..=32).contains(&source.len())
                && !source.starts_with('-')
                && !source.ends_with('-')
                && source
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-'),
            "{text:?} gives {source:?}"
        );
    }
}

#[test]
fn a_count_is_the_page_or_the_event_and_the_source() {
    assert_eq!(
        node(&format!(
            "countUrl('{COUNTER}', '/playbooks/', 'instagram', false)"
        )),
        format!("{COUNTER}?p=%2Fplaybooks%2F&r=instagram")
    );
    assert_eq!(
        node(&format!("countUrl('{COUNTER}', 'signup', 'direct', true)")),
        format!("{COUNTER}?p=signup&r=direct&e=true")
    );
}

/// The pages carry the counter's address only when config.toml has one.
#[test]
fn nothing_is_counted_without_a_counter() {
    let config = std::fs::read_to_string(format!("{ROOT}/config.toml")).unwrap();
    let set = |address: &str| -> String {
        config
            .lines()
            .map(|line| match line.starts_with("goatcounter =") {
                true => format!("goatcounter = \"{address}\"\n"),
                false => format!("{line}\n"),
            })
            .collect()
    };
    let build = |address: &str| {
        Site::try_build_with(&[("config.toml", set(address).as_bytes())])
            .unwrap_or_else(|message| panic!("{message}"))
    };
    let counts = |site: &Site| {
        site.page("")
            .attributes("script[src*='/js/count.js']", "data-count")
    };
    assert!(counts(&build("")).is_empty());
    assert_eq!(counts(&build(COUNTER)), [COUNTER]);
}

/// What is counted besides the visits: each is on the page where it happens.
#[test]
fn the_clicks_that_matter_are_counted() {
    let home = site().page("");
    assert_eq!(home.count("[data-counts=email-copy]"), 1);
    assert!(home.count("a[href^='mailto:'][data-event=email-open]") >= 1);
    let tool = site().page("alternatives/quick-notes/");
    assert_eq!(tool.count("a[data-event=free-app]"), 2);
}

/// No cookie, and nothing about a visitor kept on their device.
#[test]
fn the_counter_stores_nothing() {
    let script = site().file("js/count.js");
    for storage in [
        "document.cookie",
        "localStorage",
        "sessionStorage",
        "indexedDB",
    ] {
        assert!(!script.contains(storage), "{storage}");
    }
}
