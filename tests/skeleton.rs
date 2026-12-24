//! What every page shares: the panel, the signup at its end, the footer, the paper look's tokens
//! and their contrast, the size of its text, the title font, the drawings and the base URL.
//! What one page holds is checked in its own file (`home.rs`, `alternatives.rs`, `eds_daily.rs`...).

use std::collections::HashSet;
use std::sync::OnceLock;

use site_checks::{Page, Site, PAGES, SUB_PATH_BASE_URL};

const ROOT: &str = env!("CARGO_MANIFEST_DIR");

fn site() -> &'static Site {
    static SITE: OnceLock<Site> = OnceLock::new();
    SITE.get_or_init(Site::build)
}

fn every_html_page(site: &Site) -> Vec<Page> {
    site.html_files()
        .iter()
        .map(|file| Page::from_file(site, file))
        .collect()
}

/// Every page a visitor reads: not the addresses that only send them on.
fn every_page_read(site: &Site) -> Vec<Page> {
    let mut pages = every_html_page(site);
    pages.retain(|page| page.count("meta[http-equiv=refresh]") == 0);
    pages
}

fn url(path: &str) -> String {
    format!("{SUB_PATH_BASE_URL}/{path}")
}

/// The one line of config.toml that starts with `key =`, its value without the quotes.
fn setting(key: &str) -> String {
    let config = std::fs::read_to_string(format!("{ROOT}/config.toml")).unwrap();
    let start = format!("{key} = ");
    let lines: Vec<&str> = config.lines().filter(|l| l.starts_with(&start)).collect();
    assert_eq!(lines.len(), 1, "config.toml sets {key} once");
    lines[0][start.len()..].trim_matches('"').to_owned()
}

#[test]
fn every_page_of_the_panel_exists_and_so_do_privacy_and_my_story() {
    for path in PAGES.iter().chain(&["privacy/", "story/"]) {
        assert!(
            site().has_file(&format!("{path}index.html")),
            "page {path:?} was not generated"
        );
    }
    assert!(site().has_file("404.html"));
}

/// One heading of level one says what a page is.
#[test]
fn every_page_has_one_h1_and_ids_used_once() {
    for page in every_html_page(site()) {
        assert_eq!(page.count("h1"), 1, "h1 on {:?}", page.path());
        let ids = page.attributes("[id]", "id");
        let different: HashSet<&String> = ids.iter().collect();
        assert_eq!(
            ids.len(),
            different.len(),
            "ids on {:?}: {ids:?}",
            page.path()
        );
    }
}

// --- The panel, the signup and the footer --------------------------------------------------------

#[test]
fn the_panel_is_on_every_page_and_marks_the_one_shown() {
    let pages = [
        ("Ed's Daily", url("daily/")),
        ("Free tools", url("alternatives/")),
        ("Playbooks", url("playbooks/")),
        ("Real or BS", url("real-or-bs/")),
        ("Videos", url("videos/")),
        ("Partnerships", url("#partnerships")),
    ];
    for page in every_html_page(site()) {
        let at = page.path();
        assert_eq!(
            page.attributes("nav.panel", "aria-label"),
            ["Pages"],
            "{at}"
        );
        let home = "nav.panel a[aria-label=Home]";
        assert_eq!(page.attributes(home, "href"), [url("")], "{at}");
        assert_eq!(page.texts("#pages a"), pages.clone().map(|p| p.0), "{at}");
        assert_eq!(
            page.attributes("#pages a", "href"),
            pages.clone().map(|p| p.1),
            "{at}"
        );
        // On a phone the two pages people come for stand beside the button of the menu.
        assert_eq!(
            page.texts("nav.panel > a:not([aria-label])"),
            ["Ed's Daily", "Free tools"]
        );
        assert_eq!(
            page.attributes("nav.panel button[popovertarget=pages]", "type"),
            ["button"]
        );
        assert_eq!(page.count("ul#pages[popover]"), 1, "{at}");
    }
    for path in PAGES {
        let page = site().page(path);
        let here: HashSet<String> = page
            .attributes("nav.panel a[aria-current=page]", "href")
            .into_iter()
            .collect();
        assert_eq!(
            here,
            HashSet::from([url(path)]),
            "the page marked on {path:?}"
        );
    }
}

/// The first aim of the site: wherever a visitor stops reading, the signup is there.
#[test]
fn every_page_ends_with_the_signup() {
    for page in every_page_read(site()) {
        let at = page.path();
        // Pages about the signup itself: nothing to sign up to, or a form of their own.
        let own = match at {
            "daily/confirmed/index.html" | "daily/check-your-inbox/index.html" => 0,
            "daily/link-expired/index.html" => 1,
            _ => {
                assert_eq!(
                    page.count("main > section.close:last-child form.ask"),
                    1,
                    "{at}"
                );
                continue;
            }
        };
        assert_eq!(page.count("form.ask"), own, "{at}");
    }
}

#[test]
fn the_footer_of_every_page_gives_the_email_and_the_accounts_held_once() {
    let email = setting("email");
    for page in every_html_page(site()) {
        let at = page.path();
        assert_eq!(
            page.texts("footer a[href^='mailto:']"),
            [email.as_str()],
            "{at}"
        );
        assert_eq!(
            page.attributes("footer a", "href"),
            [
                format!("mailto:{email}"),
                url("story/"),
                url("privacy/"),
                setting("instagram"),
                setting("tiktok"),
                "#main".to_owned(),
            ],
            "{at}"
        );
        assert_eq!(page.count("main#main"), 1, "{at}");
    }
}

// --- The look ------------------------------------------------------------------------------------

#[test]
fn the_stylesheet_holds_the_paper_tokens() {
    let css = site().file("main.css");
    for (name, value) in [
        ("--color-paper", "#decdb1"),
        ("--color-ink", "#120e0c"),
        ("--color-orange", "#c63b00"),
    ] {
        assert_eq!(token(&css, name), value, "{name}");
    }
    let body = rule(&css, "body");
    assert!(body.contains("var(--color-paper)") && body.contains("var(--color-ink)"));
}

#[test]
fn the_colour_pairs_meet_wcag_aa() {
    let css = site().file("main.css");
    let ratio = |a: &str, b: &str| contrast(colour(&token(&css, a)), colour(&token(&css, b)));
    for (text, ground, least) in [
        ("--color-ink", "--color-paper", 4.5),
        ("--color-orange-text", "--color-paper", 4.5),
        ("--color-cream", "--color-orange", 4.5),
        ("--color-cream", "--color-ink", 4.5),
        ("--color-cream", "--color-panel-hover", 4.5),
        // Large titles only.
        ("--color-orange", "--color-paper", 3.0),
    ] {
        let found = ratio(text, ground);
        assert!(found >= least, "{text} on {ground} is {found:.2}:1");
    }
}

/// Brand orange is too pale on paper for small text: there it is `--color-orange-text`.
#[test]
fn brand_orange_text_is_large() {
    for (selector, declarations, _) in css_rules(&site().file("main.css")) {
        if declarations.starts_with("color:var(--color-orange)")
            || declarations.contains(";color:var(--color-orange)")
        {
            assert!(
                [
                    ".hook .o",
                    ".pb-part__n",
                    ".stamp",
                    ".hero__where",
                    ".tally__real",
                    ".real-list__number"
                ]
                .contains(&selector.as_str())
                    || declarations.contains("var(--font-title)"),
                "{selector} is orange: is it 24px or more?"
            );
        }
    }
}

/// Colours live in sass/_tokens.scss alone (ADR 0006).
#[test]
fn raw_colours_are_only_in_the_tokens() {
    for folder in ["sass", "sass/pages"] {
        for file in std::fs::read_dir(format!("{ROOT}/{folder}")).unwrap() {
            let path = file.unwrap().path();
            if path.is_dir() || path.ends_with("_tokens.scss") {
                continue;
            }
            for line in std::fs::read_to_string(&path).unwrap().lines() {
                let code = line.split("//").next().unwrap();
                let raw = code
                    .split('#')
                    .skip(1)
                    .any(|after| after.chars().take_while(char::is_ascii_hexdigit).count() >= 3);
                assert!(!raw, "{}: {line}", path.display());
            }
        }
    }
}

#[test]
fn the_contrast_formula_matches_known_values() {
    assert!((contrast([0, 0, 0], [255, 255, 255]) - 21.0).abs() < 1e-9);
    assert!((contrast([119, 119, 119], [255, 255, 255]) - 4.48).abs() < 0.01);
}

/// Square buttons, and a focus ring on everything the keyboard reaches.
/// The smallest size each `font-size` or `font` of the stylesheet can have, in px. A `clamp()`
/// gives its least; a size that follows its box (`cqw`, `vw`, `em`) alone gives none.
#[test]
fn no_text_is_under_16px() {
    let mut read = 0;
    for (selector, declarations, _) in css_rules(&site().file("main.css")) {
        for declaration in declarations.split(';') {
            let Some((property, value)) = declaration.split_once(':') else {
                continue;
            };
            if !matches!(property.trim(), "font" | "font-size") {
                continue;
            }
            // In `font: 700 17px/1.2 Arial` only the size counts, not the line height.
            let size = value.split('/').next().unwrap();
            let Some(at) = size.find("px") else { continue };
            let number: String = size[..at]
                .chars()
                .rev()
                .take_while(|c| c.is_ascii_digit() || *c == '.')
                .collect();
            let px: f64 = number.chars().rev().collect::<String>().parse().unwrap();
            assert!(px >= 16.0, "{selector} has text of {px}px");
            read += 1;
        }
    }
    assert!(read > 30, "the sizes were read: {read}");
}

/// The pixel font is for large titles and the big answers of the game. Their size follows their box:
/// verify.sh measures it on a phone, 28 px or more.
#[test]
fn the_pixel_font_is_for_large_titles_only() {
    let css = site().file("main.css");
    let mut users: Vec<String> = css_rules(&css)
        .into_iter()
        .filter(|(_, declarations, _)| declarations.contains("var(--font-title)"))
        .map(|(selector, _, _)| selector)
        .collect();
    users.sort();
    assert_eq!(
        users,
        [
            ".hook",
            ".name",
            ".numbers dd",
            ".pb-part__n",
            ".stamp",
            ".tally",
            ".vote button",
        ]
    );
    assert!(
        site().has_file("paper/square-7.woff2"),
        "the font is on the site"
    );
    assert!(css.contains("url(\"paper/square-7.woff2\")"));
    assert!(
        !css.contains("http://") && !css.contains("https://") && !css.contains("url(\"//"),
        "the stylesheet loads nothing from another host"
    );
}

#[test]
fn everything_focusable_has_a_ring_seen_on_its_ground() {
    let css = site().file("main.css");
    assert!(rule(&css, ":focus-visible").contains("outline:3px solid var(--color-ink)"));
    assert!(rule(&css, ".panel :focus-visible").contains("outline-color:var(--color-cream)"));
}

// --- The drawings and the scripts ----------------------------------------------------------------

/// A drawing either says what it shows or is left out for a screen reader.
#[test]
fn every_drawing_has_a_label_or_is_decoration() {
    let mut drawings = 0;
    for page in every_html_page(site()) {
        let all = page.count(".print");
        let labels = page.attributes(".print[role=img]", "aria-label");
        assert!(
            labels.iter().all(|label| !label.is_empty()),
            "{:?}",
            page.path()
        );
        assert_eq!(
            labels.len() + page.count(".print[aria-hidden=true]"),
            all,
            "{:?}",
            page.path()
        );
        for name in page.attributes(".print", "data-i") {
            assert!(
                site().has_file(&format!("prints/{name}.webp")),
                "the drawing {name}"
            );
        }
        drawings += all;
    }
    assert!(drawings > 20);
}

/// Without the script, or with reduced motion, the page is whole and still.
#[test]
fn the_look_needs_no_script_and_no_motion() {
    let css = site().file("main.css");
    assert!(rule(&css, "html:not(.js) :is(.print,.edge)").contains("display:none"));
    let script = site().file("js/paper.js");
    assert!(script.contains("matchMedia(\"(prefers-reduced-motion:reduce)\").matches"));
    for page in every_html_page(site()) {
        for file in ["js/on.js", "js/paper.js", "js/eds-daily.js", "js/count.js"] {
            assert_eq!(
                page.count(&format!("script[src*='{file}']")),
                1,
                "{file} on {}",
                page.path()
            );
        }
        assert_eq!(
            page.count("script:not([defer])"),
            1,
            "only on.js runs before the page"
        );
    }
}

#[test]
fn pages_load_no_inline_script_and_nothing_from_other_hosts() {
    for page in every_html_page(site()) {
        // A script is allowed only as a file served by the site itself: never inline.
        let mut loaded = page.attributes("script", "src");
        assert_eq!(
            page.count("script"),
            loaded.len(),
            "no inline script on {:?}",
            page.path()
        );
        assert_eq!(page.count("iframe"), 0, "no iframe on {:?}", page.path());
        loaded.extend(page.attributes("link[rel=stylesheet], link[rel=preload]", "href"));
        loaded.extend(page.attributes("img, source, video, audio", "src"));
        for address in loaded {
            assert!(
                address.starts_with(&format!("{SUB_PATH_BASE_URL}/")),
                "{address} on {:?} is not served by the site itself",
                page.path()
            );
        }
    }
}

/// Internal links and assets follow the one base URL setting: under a sub-path and at the root.
#[test]
fn internal_links_follow_the_base_url() {
    let root_site = Site::build_at("https://example.com");
    for built in [site(), &root_site] {
        let base = format!("{}/", built.base_url());
        for page in every_html_page(built) {
            let mut addresses = page.attributes("a", "href");
            addresses.extend(page.attributes("link[href]", "href"));
            addresses.extend(page.attributes("img", "src"));
            assert!(!addresses.is_empty());
            // The site's own host: the base URL up to its path.
            let origin: String = base.splitn(4, '/').take(3).collect::<Vec<_>>().join("/");
            // A place on the same page and an email address are not addresses of the site.
            addresses.retain(|a| !a.starts_with('#') && !a.starts_with("mailto:"));
            for address in addresses {
                // Links out (Playbook PDFs, TikTok, Instagram) live on other hosts and are
                // used exactly as the Entry gives them. Everything else must follow the base URL.
                let links_out = address.starts_with("https://")
                    && address != origin
                    && !address.starts_with(&format!("{origin}/"));
                assert!(
                    address.starts_with(&base) || links_out,
                    "{address} on {:?} does not start with {base}",
                    page.path()
                );
            }
        }
    }
}

#[test]
fn every_fixture_entry_is_built_and_sends_the_visitor_to_its_page() {
    for (folder, listing) in [("videos", "videos/"), ("playbooks", "playbooks/")] {
        let fixtures = format!("{}/tests/fixtures/{folder}", env!("CARGO_MANIFEST_DIR"));
        let mut entries = 0;
        for file in std::fs::read_dir(fixtures).unwrap() {
            let name = file.unwrap().file_name().into_string().unwrap();
            let slug = name.strip_suffix(".md").expect("an Entry is a .md file");
            let page = site().page(&format!("{folder}/{slug}/"));
            let target = format!("{SUB_PATH_BASE_URL}/{listing}");
            assert_eq!(
                page.attributes("link[rel=canonical]", "href"),
                std::slice::from_ref(&target),
                "Entry {name}"
            );
            assert_eq!(
                page.attributes("meta[http-equiv=refresh]", "content"),
                [format!("0; url={target}")],
                "Entry {name}"
            );
            entries += 1;
        }
        assert!(entries >= 2, "fixture {folder} Entries");
    }
}

#[test]
fn the_real_entries_are_not_in_the_fixture_site() {
    for real in [
        "videos/real-or-bs-02-phone-use/index.html",
        "videos/real-or-bs-01-higgsfield/index.html",
        "playbooks/phone-use/index.html",
        "covers/placeholder-cover.png",
    ] {
        assert!(!site().has_file(real), "{real} is real content");
    }
}

// --- Reading the stylesheet ----------------------------------------------------------------------

/// The value a custom property is declared with in the stylesheet, `var()` references followed.
fn token(css: &str, name: &str) -> String {
    let declaration = format!("{name}:");
    let at = css
        .find(&declaration)
        .unwrap_or_else(|| panic!("{name} is declared in the stylesheet"));
    let rest = &css[at + declaration.len()..];
    let value = rest[..rest.find([';', '}']).unwrap()].trim();
    match value.strip_prefix("var(").and_then(|v| v.strip_suffix(')')) {
        Some(other) => token(css, other),
        None => value.to_lowercase(),
    }
}

/// The declarations of the first rule with exactly this selector.
fn rule<'a>(css: &'a str, selector: &str) -> &'a str {
    let start = css
        .match_indices(&format!("{selector}{{"))
        .map(|(at, _)| at)
        .find(|&at| at == 0 || matches!(css.as_bytes()[at - 1], b'}' | b','))
        .unwrap_or_else(|| panic!("{selector} has a rule"))
        + selector.len()
        + 1;
    &css[start..start + css[start..].find('}').unwrap()]
}

/// A `#rgb` or `#rrggbb` colour as its three channels.
fn colour(hex: &str) -> [u8; 3] {
    let digits = hex
        .strip_prefix('#')
        .unwrap_or_else(|| panic!("{hex} is a hex colour"));
    let digits: String = match digits.len() {
        3 => digits.chars().flat_map(|c| [c, c]).collect(),
        6 => digits.to_owned(),
        _ => panic!("{hex} is a hex colour"),
    };
    let channel = |i: usize| u8::from_str_radix(&digits[i..i + 2], 16).unwrap();
    [channel(0), channel(2), channel(4)]
}

/// WCAG 2 relative luminance.
fn luminance(rgb: [u8; 3]) -> f64 {
    let linear = |c: u8| {
        let c = f64::from(c) / 255.0;
        if c <= 0.039_28 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * linear(rgb[0]) + 0.7152 * linear(rgb[1]) + 0.0722 * linear(rgb[2])
}

/// WCAG 2 contrast ratio, from 1 to 21.
fn contrast(a: [u8; 3], b: [u8; 3]) -> f64 {
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// Every rule of the stylesheet: its selector (or at-rule), its declarations when it holds any
/// directly, and the at-rules and rules it sits inside, outermost first.
fn css_rules(css: &str) -> Vec<(String, String, Vec<String>)> {
    let mut rules: Vec<(String, String, Vec<String>)> = Vec::new();
    let mut open: Vec<usize> = Vec::new();
    let mut start = 0;
    for (at, character) in css.char_indices() {
        match character {
            '{' => {
                let inside = open.iter().map(|&rule| rules[rule].0.clone()).collect();
                open.push(rules.len());
                rules.push((css[start..at].trim().to_owned(), String::new(), inside));
                start = at + 1;
            }
            '}' => {
                let rule = open.pop().expect("a closing brace closes a rule");
                rules[rule].1.push_str(css[start..at].trim());
                start = at + 1;
            }
            ';' => {
                if let Some(&rule) = open.last() {
                    rules[rule].1.push_str(css[start..=at].trim());
                }
                start = at + 1;
            }
            _ => {}
        }
    }
    rules
}
