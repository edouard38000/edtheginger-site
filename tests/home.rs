//! The home page, in the order of what it is for: the signup in the first screen, what the free
//! tools save, the newest Playbooks, where to follow, the partnerships, and the signup again.
//! Built from the fixtures: five Videos, two Playbooks, "Prompt Pack" (2026-01-20) and "Inbox Zero"
//! (2026-01-12), and the fixture tools and paid apps.

use std::sync::OnceLock;

use site_checks::{Page, Site, SUB_PATH_BASE_URL};

const ROOT: &str = env!("CARGO_MANIFEST_DIR");
const EMAIL: &str = "edouardginger@gmail.com";

fn site() -> &'static Site {
    static SITE: OnceLock<Site> = OnceLock::new();
    SITE.get_or_init(Site::build)
}

fn home() -> Page {
    site().page("")
}

fn url(path: &str) -> String {
    format!("{SUB_PATH_BASE_URL}/{path}")
}

/// Text with every run of spaces and line breaks as one space.
fn flat(texts: Vec<String>) -> Vec<String> {
    texts
        .iter()
        .map(|text| text.split_whitespace().collect::<Vec<_>>().join(" "))
        .collect()
}

/// The fixture site with content/_index.md changed: `from` replaced by `to`.
fn home_with(from: &str, to: &str) -> Page {
    let file = "content/_index.md";
    let text = std::fs::read_to_string(format!("{ROOT}/{file}")).unwrap();
    assert!(text.contains(from), "{from} is in {file}");
    let changed = text.replace(from, to);
    Site::try_build_with(&[(file, changed.as_bytes())])
        .unwrap_or_else(|message| panic!("{message}"))
        .page("")
}

#[test]
fn the_sections_follow_the_order_of_the_sites_aims() {
    assert_eq!(
        home().count(
            "main > section.hero + .edge + section.save + .edge + section.fresh + .edge \
             + section.follow + .edge + section#partnerships + .edge + section.close:last-child"
        ),
        1,
        "the signup, the savings, what is new, where to follow, the partnerships, the signup again"
    );
}

/// The first screen of a phone: who, what, and the form. The links come after it.
#[test]
fn the_hero_says_who_it_is_what_it_is_and_asks_for_the_email() {
    let home = home();
    assert_eq!(home.attributes("h1", "aria-label"), ["Edouard the Ginger"]);
    assert_eq!(
        home.texts(".hero__tag"),
        ["Learn AI without the hype, only the facts"]
    );
    assert!(home.texts(".hero__about")[0].starts_with("Ed's Daily is my free email:"));
    assert_eq!(
        home.count(".hero .hero__join form.ask"),
        1,
        "the form is in the hero"
    );
    assert_eq!(
        home.count(".hero__join + .hero__start"),
        1,
        "the links come after the form"
    );
    assert_eq!(
        home.attributes("form.ask input[name=source]", "value"),
        ["home", "page-end"],
        "the two forms say which one was used"
    );
}

#[test]
fn where_to_start_leads_to_the_four_things_to_do() {
    let home = home();
    assert_eq!(
        home.attributes(".start a", "href"),
        [
            url("alternatives/"),
            url("playbooks/"),
            url("real-or-bs/"),
            url("#partnerships"),
        ]
    );
    let lines = home.texts(".start a span");
    assert_eq!(lines[0], "5 free tools and the apps they replace");
    assert_eq!(lines[1], "2 step-by-step playbooks");
}

/// The one orange button of the first screen is the signup.
#[test]
fn the_signup_is_the_only_main_action() {
    assert_eq!(
        home().texts(".btn:not(.btn--ink)"),
        ["Get Ed's Daily", "Get Ed's Daily"]
    );
}

/// The bill holds the first three paid apps of the library with a checked price. The fixture apps
/// are named here, because the real ones are not in the fixture data.
#[test]
fn the_bill_shows_what_three_paid_apps_cost_a_year_and_what_replaces_them() {
    let file = "content/alternatives/_index.md";
    let text = std::fs::read_to_string(format!("{ROOT}/{file}")).unwrap();
    let line = text.lines().find(|l| l.starts_with("first = ")).unwrap();
    let changed = text.replace(
        line,
        r#"first = ["Paper Notes", "Slow Mail", "Box & Co", "Mystery Suite"]"#,
    );
    let site = Site::try_build_with(&[(file, changed.as_bytes())])
        .unwrap_or_else(|message| panic!("{message}"));
    let home = site.page("");
    let bill = flat(home.texts(".bill li"));
    assert_eq!(bill.len(), 3, "{bill:?}");
    // 12 x $12.50, the yearly price as it is, 12 x $8: worked out by hand.
    assert!(bill[0].starts_with("Paper Notes$150 a year"), "{bill:?}");
    assert!(bill[1].starts_with("Slow Mail€79.90 a year"), "{bill:?}");
    assert!(bill[2].starts_with("Box & Co$96 a year"), "{bill:?}");
    assert!(bill.iter().all(|l| l.ends_with(", free")), "{bill:?}");
    assert_eq!(
        home.attributes(".save a.btn", "href"),
        [url("alternatives/")]
    );
}

#[test]
fn what_is_new_shows_the_newest_playbooks_first_and_a_link_to_all() {
    let home = home();
    assert_eq!(
        flat(home.texts(".fresh .shelf li")),
        ["Prompt Pack (PDF)", "Inbox Zero (PDF)"]
    );
    assert_eq!(
        home.attributes(".fresh .more a", "href"),
        [url("playbooks/")]
    );
}

#[test]
fn with_no_playbook_the_section_is_left_out() {
    let site = Site::try_build_changed(
        &[
            "content/playbooks/prompt-pack.md",
            "content/playbooks/inbox-zero.md",
            "content/videos/real-or-bs-02-inbox-zero.md",
            "content/alternatives/eds-planner.md",
        ],
        &[],
    )
    .unwrap_or_else(|message| panic!("{message}"));
    let home = site.page("");
    assert_eq!(home.count(".fresh"), 0);
    assert_eq!(home.count(".edge + .edge"), 0, "no two edges in a row");
}

/// The Videos that have an object and an Instagram link stand on the shore, newest first.
#[test]
fn follow_leads_to_the_accounts_and_the_newest_videos() {
    let home = home();
    assert_eq!(
        home.texts(".follow__links a"),
        ["Instagram", "TikTok"],
        "both accounts"
    );
    assert_eq!(
        home.attributes(".wall a", "href"),
        [
            "https://www.instagram.com/reel/FIXTURE0003/",
            "https://www.instagram.com/reel/FIXTURE0004/",
        ]
    );
    assert_eq!(
        home.attributes(".wall a", "aria-label"),
        ["Voice Clone, on Instagram", "Repo Radar, on Instagram"]
    );
}

// --- Partnerships --------------------------------------------------------------------------------

#[test]
fn a_brand_finds_the_email_as_a_link_and_a_copy_button() {
    let home = home();
    assert_eq!(home.count("section#partnerships"), 1, "one section only");
    let mailto = format!("mailto:{EMAIL}");
    assert_eq!(
        home.attributes("#partnerships a[data-event=email-open]", "href"),
        [mailto]
    );
    assert_eq!(home.texts("#partnerships a[href^='mailto:']"), [EMAIL]);
    let copy = "#partnerships button[data-event=email-copy]";
    assert_eq!(home.attributes(copy, "data-copy-text"), [EMAIL]);
    // Copying needs the script, so the button waits for it; the link does not.
    assert_eq!(home.count(&format!("{copy}[hidden]")), 1);
}

/// Audience figures are private until Edouard approves them: none is written by default.
#[test]
fn audience_numbers_show_only_once_they_are_set() {
    assert_eq!(home().count(".numbers"), 0);
    let approved = home_with(
        "numbers = []",
        r#"numbers = [{ value = "12K", label = "Fixture followers", date = "1 January 2026" }]"#,
    );
    assert_eq!(
        flat(approved.texts(".numbers div")),
        ["Fixture followers12K1 January 2026"]
    );
}

#[test]
fn the_page_is_complete_without_javascript() {
    let home = home();
    assert_eq!(
        home.count("main [hidden]"),
        home.count("main button[data-copy-text][hidden]"),
        "only the copy button waits for the script"
    );
    assert_eq!(
        home.count("main a[href='']") + home.count("main a:not([href])"),
        0
    );
}
