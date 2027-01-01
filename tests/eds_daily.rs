//! Ed's Daily on the site: the signup form, `/daily/` (the signup, the four things in the email and
//! the Archive), an Edition, and the pages the signup endpoint and the confirmation email send
//! people to. That every page ends with the form is checked in `skeleton.rs`. The email's
//! Install page is in `daily.rs`. The fixtures hold two Editions: 5 January 2026 (one story) and
//! 6 January 2026 (News, Repos and Papers, no Deals).

use std::process::Command;
use std::sync::OnceLock;

use site_checks::{Site, SUB_PATH_BASE_URL};

const ROOT: &str = env!("CARGO_MANIFEST_DIR");
const ENDPOINT: &str = "https://daily.edtheginger.com/subscribe";
const EDITIONS: [&str; 2] = [
    "content/daily/editions/2026-01-05.md",
    "content/daily/editions/2026-01-06.md",
];

fn site() -> &'static Site {
    static SITE: OnceLock<Site> = OnceLock::new();
    SITE.get_or_init(Site::build)
}

/// The site with no signup endpoint in config.toml.
fn site_without_endpoint() -> &'static Site {
    static SITE: OnceLock<Site> = OnceLock::new();
    SITE.get_or_init(|| {
        let config = std::fs::read_to_string(format!("{ROOT}/config.toml")).unwrap();
        let closed = config.replace(ENDPOINT, "");
        assert_ne!(closed, config, "config.toml holds the endpoint");
        Site::try_build_with(&[("config.toml", closed.as_bytes())])
            .unwrap_or_else(|message| panic!("{message}"))
    })
}

/// The site before the first Edition is archived.
fn site_without_editions() -> &'static Site {
    static SITE: OnceLock<Site> = OnceLock::new();
    SITE.get_or_init(|| {
        Site::try_build_changed(&EDITIONS, &[]).unwrap_or_else(|message| panic!("{message}"))
    })
}

fn url(path: &str) -> String {
    format!("{SUB_PATH_BASE_URL}/{path}")
}

// --- The signup form -----------------------------------------------------------------------------

/// The contract of the signup endpoint: the email, an empty honeypot and where the form was.
#[test]
fn the_form_posts_the_email_the_honeypot_and_its_source() {
    for (path, form, source) in [
        ("", "hero", "home"),
        ("", "close", "page-end"),
        ("daily/", "daily", "daily"),
        ("daily/", "close", "page-end"),
        ("daily/link-expired/", "daily", "daily"),
        ("daily/2026-01-06/", "close", "page-end"),
        ("playbooks/", "close", "page-end"),
    ] {
        let page = site().page(path);
        let ask = format!("form.ask:has(#{form}-email)");
        assert_eq!(page.attributes(&ask, "action"), [ENDPOINT], "{path}");
        assert_eq!(page.attributes(&ask, "method"), ["post"], "{path}");
        assert_eq!(
            page.attributes(&format!("{ask} input"), "name"),
            ["email", "company", "source"],
            "the fields on {path}, and nothing else"
        );
        let email = "input[name=email][type=email][autocomplete=email][maxlength='254'][required]";
        assert_eq!(page.count(&format!("{ask} {email}")), 1, "{path}");
        assert_eq!(
            page.texts(&format!("label[for='{form}-email']")),
            ["Your email"],
            "{path}"
        );
        assert_eq!(
            page.count(&format!(
                "{ask} [aria-hidden=true] input[name=company][tabindex='-1'][autocomplete=off]"
            )),
            1,
            "the honeypot on {path}: people never reach it"
        );
        assert_eq!(
            page.attributes(&format!("{ask} input[name=source]"), "value"),
            [source],
            "{path}"
        );
        assert_eq!(
            page.texts(&format!("{ask} [role=status]")),
            [""],
            "an empty line for the answer on {path}"
        );
        assert_eq!(
            page.attributes(&format!("{ask} .ask__note a"), "href"),
            [url("privacy/")],
            "what happens to the address, on {path}"
        );
    }
}

#[test]
fn with_no_endpoint_the_pages_say_the_signup_opens_soon() {
    for (path, places) in [("", 2), ("daily/", 2), ("daily/link-expired/", 1)] {
        let page = site_without_endpoint().page(path);
        assert_eq!(page.count("form"), 0, "no form to nowhere on {path}");
        assert_eq!(
            page.texts(".ask__soon"),
            vec!["The signup opens here soon."; places],
            "{path}"
        );
    }
}

/// The script turns every answer of the endpoint into one of the form's messages.
#[test]
fn each_answer_of_the_endpoint_has_a_message() {
    let page = site().page("daily/");
    for (status, answer) in [
        (202, "pending"),
        (400, "invalid_email"),
        (429, "rate_limited"),
        (500, "unavailable"),
        (200, "unavailable"),
    ] {
        assert_eq!(answer_for(status), answer, "{status}");
        let messages = page.attributes("form.ask", &format!("data-message-{answer}"));
        assert_eq!(messages.len(), 2, "both forms: {answer}");
        assert!(messages.iter().all(|message| !message.is_empty()));
    }
}

/// The link of the email comes back to /daily/ when the signup can't be confirmed: the message is
/// about that link, not about the empty form under it.
#[test]
fn a_failed_confirmation_says_to_open_the_link_again() {
    for (search, answer) in [
        ("?error=unavailable", "unconfirmed"),
        ("?error=invalid_email", "invalid_email"),
        ("?error=rate_limited", "rate_limited"),
        ("?error=pending", "null"),
        ("?error=<b>", "null"),
        ("", "null"),
    ] {
        assert_eq!(in_node(&format!("cameBack('{search}')")), answer);
    }
    let page = site().page("daily/");
    let messages = page.attributes("form.ask", "data-message-unconfirmed");
    assert!(messages[0].contains("link in my email again"));
}

/// What eds-daily.js makes of the endpoint's status.
fn answer_for(status: u16) -> String {
    in_node(&format!("answerFor({{status: {status}}})"))
}

/// One call to a function of eds-daily.js, run in Node.
fn in_node(call: &str) -> String {
    let script =
        format!("process.stdout.write(String(require('{ROOT}/static/js/eds-daily.js').{call}))");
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

/// Without JavaScript a refused signup comes back to /daily/ with no message of its own.
#[test]
fn without_javascript_daily_says_a_signup_that_came_back_failed() {
    let on = |path: &str| site().page(path).count("form.ask noscript");
    assert!(on("daily/") >= 1);
    assert_eq!(on("daily/link-expired/") + on("daily/2026-01-06/"), 0);
}

// --- /daily/ -------------------------------------------------------------------------------------

/// The signup comes first, then what is in the email. The line that says what it is has one source.
#[test]
fn daily_opens_with_the_signup_then_the_four_things_in_the_email() {
    let page = site().page("daily/");
    assert_eq!(
        page.attributes("h1", "aria-label"),
        ["AI news, in Ed's Daily"]
    );
    assert_eq!(page.count("main > .signup:first-child form.ask"), 1);
    assert_eq!(page.texts(".four h3"), ["News", "Repos", "Deals", "Papers"]);
    assert_eq!(page.count(".four li p"), 4);
    let about = page.texts(".signup .lead");
    assert_eq!(about, page.texts(".close .lead"));
    assert!(!about[0].is_empty());
}

#[test]
fn before_the_first_edition_there_is_no_archive() {
    let site = site_without_editions();
    let page = site.page("daily/");
    assert_eq!(page.count(".archive, .archive__link"), 0);
    assert_eq!(
        page.count(".four li"),
        4,
        "what the email holds still shows"
    );
    assert_eq!(
        site.page("daily/confirmed/")
            .attributes(".signup a.btn", "href"),
        [url("alternatives/")],
        "with no Edition to read, the way on is the free tools"
    );
}

// --- The Archive and an Edition ------------------------------------------------------------------

#[test]
fn the_archive_lists_every_edition_newest_first() {
    let daily = site().page("daily/");
    assert_eq!(
        daily.attributes(".archive__link", "href"),
        [url("daily/2026-01-06/"), url("daily/2026-01-05/")]
    );
    assert_eq!(
        daily.texts(".archive__date"),
        ["Tuesday 6 January 2026", "Monday 5 January 2026"]
    );
    assert_eq!(
        daily.attributes(".archive__date", "datetime"),
        ["2026-01-06", "2026-01-05"]
    );
}

#[test]
fn an_edition_shows_its_items_as_the_email_does() {
    let page = site().page("daily/2026-01-06/");
    assert_eq!(
        page.attributes("h1", "aria-label"),
        ["AI news, in Ed's Daily"]
    );
    assert_eq!(page.texts(".edition__date"), ["Tuesday 6 January 2026"]);
    assert_eq!(
        page.texts(".edition__intro"),
        ["A small model reads charts today, and two repos worth your evening."]
    );
    assert_eq!(
        page.texts(".part h2"),
        ["The news", "Trending repos", "Papers"]
    );
    assert_eq!(
        page.attributes(".channels--bar a", "href"),
        ["news", "repos", "papers"].map(|part| url(&format!("daily/2026-01-06/#{part}")))
    );
    assert_eq!(page.attributes(".part", "id"), ["news", "repos", "papers"]);
    assert_eq!(
        page.attributes("#repos .item a", "href"),
        [
            "https://github.com/someone/tidy",
            "https://trendshift.io/repositories/1"
        ],
        "the title opens the repo, the mention its Trendshift page"
    );
    assert_eq!(
        page.texts("#repos .item__facts li"),
        [
            "\u{2605} 1,204",
            "+310 today",
            "Rust",
            "MIT",
            "Mentioned on X, Hacker News"
        ]
    );
    assert_eq!(page.count(".get"), 1, "only a repo has a prompt");
    assert_eq!(
        page.texts(".get__text"),
        [
            "Install https://github.com/someone/tidy for me. Read the README first, check it is safe to run, then show me it works."
        ]
    );
    assert_eq!(page.texts(".get__copy"), ["Copy prompt for someone/tidy"]);
}

/// The worst Item, with nothing but its title and link, leaves no empty paragraph behind.
#[test]
fn a_bare_item_leaves_no_hole() {
    let page = site().page("daily/2026-01-06/");
    assert_eq!(page.count(".item"), 4);
    assert_eq!(page.count(".item__text"), 2);
    assert_eq!(page.count(".item__facts"), 3, "no list without facts");
    assert!(page
        .texts(".item__text, .item__facts li")
        .iter()
        .all(|text| !text.is_empty()));
    let bare = site().page("daily/2026-01-05/");
    assert_eq!(
        bare.count(".edition__intro"),
        0,
        "no opening words, no paragraph"
    );
}

// --- The pages the signup sends people to --------------------------------------------------------

#[test]
fn the_signup_pages_say_what_happens_next_and_stay_out_of_search() {
    for (path, title) in [
        ("daily/check-your-inbox/", "Check your inbox now"),
        ("daily/confirmed/", "You're in. Welcome."),
        ("daily/link-expired/", "This link is too old"),
    ] {
        let page = site().page(path);
        assert_eq!(page.attributes("h1", "aria-label"), [title]);
        assert!(!page.texts(".signup__answer")[0].is_empty(), "{path}");
        assert_eq!(
            page.attributes("meta[name=robots]", "content"),
            ["noindex"],
            "{path}"
        );
    }
    assert_eq!(site().page("daily/").count("meta[name=robots]"), 0);
    assert_eq!(
        site()
            .page("daily/confirmed/")
            .attributes(".signup a.btn", "href"),
        [url("daily/2026-01-06/")],
        "someone who just signed up can read the newest Edition"
    );
}

/// What the visitor is told about their address: who sends the email, how to leave, whom to ask.
#[test]
fn the_privacy_page_says_what_happens_to_an_address() {
    let page = site().page("privacy/");
    let text = page.texts("main").concat();
    for said in ["Resend", "cookie", "link to leave"] {
        assert!(text.to_lowercase().contains(&said.to_lowercase()), "{said}");
    }
    assert!(page.count("main a[href^='mailto:']") >= 1);
}
