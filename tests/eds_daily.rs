//! Ed's Daily on the site: its section on the home page, `/daily/` (the signup and the Archive), an
//! Edition, and the pages the signup endpoint and the confirmation email send people to. The email's
//! Install page is in `daily.rs`. The fixtures hold two Editions: 5 January 2026 (one story) and
//! 6 January 2026 (News, Repos and Papers, no Deals).

use std::process::Command;
use std::sync::OnceLock;

use site_checks::{Page, Site, SUB_PATH_BASE_URL};

const ROOT: &str = env!("CARGO_MANIFEST_DIR");
const ENDPOINT: &str = "https://daily.edtheginger.com/subscribe";
const EDITIONS: [&str; 2] = [
    "content/daily/editions/2026-01-05.md",
    "content/daily/editions/2026-01-06.md",
];

/// The site as it is set today.
fn site() -> &'static Site {
    static SITE: OnceLock<Site> = OnceLock::new();
    SITE.get_or_init(Site::build)
}

/// The site once the signup service answers: its address in config.toml.
fn open_site() -> &'static Site {
    static SITE: OnceLock<Site> = OnceLock::new();
    SITE.get_or_init(|| {
        let config = std::fs::read_to_string(format!("{ROOT}/config.toml")).unwrap();
        let open: String = config
            .lines()
            .map(|line| match line.starts_with("eds_daily_subscribe =") {
                true => format!("eds_daily_subscribe = \"{ENDPOINT}\"\n"),
                false => format!("{line}\n"),
            })
            .collect();
        Site::try_build_with(&[("config.toml", open.as_bytes())])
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
    for (path, source) in [
        ("", "home"),
        ("daily/", "daily-archive"),
        ("daily/link-expired/", "daily-archive"),
        ("daily/2026-01-06/", "daily-archive"),
    ] {
        let page = open_site().page(path);
        assert_eq!(page.attributes("form.ask", "action"), [ENDPOINT], "{path}");
        assert_eq!(page.attributes("form.ask", "method"), ["post"], "{path}");
        assert_eq!(
            page.attributes("form.ask input", "name"),
            ["email", "company", "source"],
            "the fields on {path}, and nothing else"
        );
        let email =
            "form.ask input[name=email][type=email][autocomplete=email][maxlength='254'][required]";
        let id = page.attributes(email, "id").pop().expect("the email field");
        assert_eq!(
            page.texts(&format!("label[for='{id}']")),
            ["Your email"],
            "{path}"
        );
        assert_eq!(
            page.count(
                "form.ask [aria-hidden=true] input[name=company][tabindex='-1'][autocomplete=off]"
            ),
            1,
            "the honeypot on {path}: people never reach it"
        );
        assert_eq!(
            page.attributes("form.ask input[name=source]", "value"),
            [source],
            "{path}"
        );
        assert_eq!(
            page.texts("form.ask [aria-live=polite]"),
            [""],
            "an empty line for the answer on {path}"
        );
    }
}

#[test]
fn until_the_endpoint_answers_the_pages_say_the_signup_opens_soon() {
    let config = std::fs::read_to_string(format!("{ROOT}/config.toml")).unwrap();
    if !config.contains("eds_daily_subscribe = \"\"") {
        return;
    }
    for path in ["", "daily/", "daily/link-expired/", "daily/2026-01-06/"] {
        let page = site().page(path);
        assert_eq!(page.count("form"), 0, "no form to nowhere on {path}");
        assert_eq!(
            page.texts(".ask__soon"),
            ["The signup opens here soon."],
            "{path}"
        );
    }
}

/// The script turns every answer of the endpoint into one of the form's messages.
#[test]
fn each_answer_of_the_endpoint_has_a_message() {
    let page = open_site().page("daily/");
    for (status, answer) in [
        (202, "pending"),
        (400, "invalid_email"),
        (429, "rate_limited"),
        (500, "unavailable"),
        (200, "unavailable"),
    ] {
        assert_eq!(answer_for(status), answer, "{status}");
        let message = page.attributes("form.ask", &format!("data-message-{answer}"));
        assert!(message.len() == 1 && !message[0].is_empty(), "{answer}");
    }
}

/// What eds-daily.js makes of the endpoint's status, run in Node.
fn answer_for(status: u16) -> String {
    let script = format!(
        "process.stdout.write(require('{ROOT}/static/js/eds-daily.js').answerFor({{status: {status}}}))"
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

/// Without JavaScript a refused signup comes back to /daily/ with no message of its own.
#[test]
fn without_javascript_daily_says_a_signup_that_came_back_failed() {
    let on = |path: &str| open_site().page(path).count("form.ask noscript");
    assert_eq!(on("daily/"), 1);
    assert_eq!(on("daily/link-expired/") + on("daily/2026-01-06/"), 0);
}

// --- The screen and its channels -----------------------------------------------------------------

fn assert_the_set(page: &Page, heading: &str) {
    assert_eq!(
        page.texts(&format!("section.set {heading}#set-title")),
        ["Ed\u{2019}s Daily"]
    );
    assert_eq!(
        page.attributes("section.set", "aria-labelledby"),
        ["set-title"]
    );
    assert_eq!(
        page.count("section.set [data-crt] > img[alt='']"),
        1,
        "one picture on the glass"
    );
    assert_eq!(
        page.texts(".set .channels__name"),
        ["News", "Repos", "Deals", "Papers"]
    );
    let panels = page.attributes(".set [data-channel]", "aria-controls");
    assert_eq!(
        page.attributes(".set .lead", "id"),
        panels,
        "each key has its panel"
    );
    assert_eq!(
        page.attributes(".set [data-channel]", "aria-pressed"),
        ["true", "false", "false", "false"]
    );
    assert_eq!(page.attributes(".set .lead[hidden]", "id"), panels[1..]);
}

#[test]
fn the_home_page_and_daily_open_with_the_same_screen() {
    let home = site().page("");
    assert_the_set(&home, "h2");
    let daily = site().page("daily/");
    assert_the_set(&daily, "h1");
    assert_eq!(
        home.texts(".set__about"),
        daily.texts(".set__about"),
        "one line says what it is"
    );
}

/// The pictures on the glass are published, and light: the screen's own budget is 300 KB in all.
#[test]
fn the_pictures_of_the_screen_are_published_and_light() {
    let home = site().page("");
    let mut pictures = home.attributes(".set [data-channel]", "data-picture");
    assert_eq!(
        home.attributes(".set .crt img", "src"),
        pictures[..1],
        "News is on first"
    );
    pictures.extend(
        site()
            .page("daily/confirmed/")
            .attributes(".crt img", "src"),
    );
    let mut total = 0;
    for picture in &pictures {
        let file = picture
            .strip_prefix(&url(""))
            .expect("self-hosted")
            .split('?')
            .next()
            .unwrap();
        total += std::fs::metadata(site().output().join(file))
            .unwrap_or_else(|e| panic!("{file}: {e}"))
            .len();
    }
    assert!(total < 300_000, "{total} bytes");
}

#[test]
fn each_channel_shows_the_first_story_of_the_newest_edition() {
    let daily = site().page("daily/");
    assert_eq!(
        daily.texts(".set .lead__what"),
        [
            "The news, 6 January",
            "Trending repos, 6 January",
            "Deals",
            "Papers, 6 January"
        ]
    );
    assert_eq!(
        daily.texts("#lead-news .lead__title"),
        ["A small model that reads <canvas> & charts"]
    );
    assert_eq!(
        daily.attributes("#lead-news .lead__title a", "href"),
        ["https://news.example/small-model?a=1&b=2"]
    );
    assert_eq!(
        daily.count("#lead-deals a"),
        0,
        "no deal that day, so no link"
    );
    assert_eq!(
        daily.texts(".set .channels__count"),
        ["2 stories", "1 repo", "1 paper"]
    );
    assert_eq!(
        daily.attributes(".set .lead__more a", "href"),
        ["news", "repos", "papers"].map(|part| url(&format!("daily/2026-01-06/#{part}")))
    );
}

#[test]
fn before_the_first_edition_each_channel_says_what_it_holds() {
    for path in ["", "daily/"] {
        let page = site_without_editions().page(path);
        assert_the_set(&page, if path.is_empty() { "h2" } else { "h1" });
        assert_eq!(
            page.count(".lead a, .channels__count, .archive"),
            0,
            "nothing invented on {path}"
        );
        assert!(page
            .texts(".lead__title")
            .iter()
            .all(|line| !line.is_empty()));
    }
    assert_eq!(
        site_without_editions()
            .page("daily/confirmed/")
            .attributes(".answer .button", "href"),
        [url("")],
        "with no Edition to read, the way on is the home page"
    );
}

/// Without JavaScript the keys do nothing: they go, and every channel shows.
#[test]
fn without_javascript_every_channel_shows() {
    let css = site().file("main.css");
    let rules = css
        .split("@media (scripting: none){")
        .nth(1)
        .expect("the no-script rules");
    assert!(
        rules.starts_with(".set .channels{display:none}.lead[hidden]{display:block}"),
        "{}",
        &rules[..90]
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
        page.texts("h1"),
        ["Ed\u{2019}s Daily Tuesday 6 January 2026"]
    );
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
        ("daily/check-your-inbox/", "Check your inbox"),
        ("daily/confirmed/", "You\u{2019}re in."),
        ("daily/link-expired/", "This link has expired"),
    ] {
        let page = site().page(path);
        assert_eq!(page.texts("h1"), [title]);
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
            .attributes(".answer .button", "href"),
        [url("daily/2026-01-06/")],
        "someone who just signed up can read the newest Edition"
    );
}

#[test]
fn every_page_links_to_eds_daily() {
    for path in ["videos/", "playbooks/", "daily/2026-01-06/"] {
        let page = site().page(path);
        assert_eq!(
            page.count(&format!("header a[href='{}']", url("daily/"))),
            1,
            "{path}"
        );
        assert_eq!(
            page.count(&format!("footer a[href='{}']", url("daily/"))),
            1,
            "{path}"
        );
    }
}
