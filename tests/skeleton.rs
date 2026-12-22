//! What every page shares: the four pages, the Dock, the footer, the cinema dark tokens and their
//! contrast, the fonts and the base URL.
//! Page tickets add their checks to their own file (`home.rs`, `real_or_bs.rs`, `playbooks.rs`,
//! `videos.rs`), not here.

use std::sync::OnceLock;

use site_checks::{Page, Site, PAGES, SUB_PATH_BASE_URL};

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

#[test]
fn the_four_pages_exist() {
    for path in PAGES {
        assert!(
            site().has_file(&format!("{path}index.html")),
            "page {path:?} was not generated"
        );
    }
}

#[test]
fn the_dock_is_on_every_page_with_labelled_links() {
    let pages = every_html_page(site());
    assert!(pages.len() >= PAGES.len());
    for page in pages {
        let dock = page.dock_links();
        let expected = [
            (
                "https://www.instagram.com/edouardtheginger/",
                "Edouard the Ginger on Instagram",
            ),
            (
                "https://www.tiktok.com/@edouardtheginger",
                "Edouard the Ginger on TikTok",
            ),
            (
                "mailto:edouardginger@gmail.com",
                "Email Edouard at edouardginger@gmail.com",
            ),
        ];
        let found: Vec<(&str, &str)> = dock
            .iter()
            .map(|(href, label)| (href.as_str(), label.as_str()))
            .collect();
        assert_eq!(found, expected, "the Dock on {:?}", page.path());
        assert_eq!(
            page.count("nav.dock[aria-label]"),
            1,
            "one labelled Dock on {:?}",
            page.path()
        );
    }
}

#[test]
fn the_dock_values_are_held_once_in_the_site_config() {
    let root = env!("CARGO_MANIFEST_DIR");
    let config = std::fs::read_to_string(format!("{root}/config.toml")).unwrap();
    for value in [
        "https://www.instagram.com/edouardtheginger/",
        "https://www.tiktok.com/@edouardtheginger",
        "edouardginger@gmail.com",
    ] {
        assert_eq!(config.matches(value).count(), 1, "{value} in config.toml");
    }
    let dock = std::fs::read_to_string(format!("{root}/templates/partials/dock.html")).unwrap();
    assert!(!dock.contains("instagram.com") && !dock.contains("tiktok.com"));
    assert!(!dock.contains("gmail.com"));
}

#[test]
fn the_home_page_links_to_the_three_other_pages() {
    let hrefs = site().page("").attributes("main a", "href");
    for path in &PAGES[1..] {
        let expected = format!("{SUB_PATH_BASE_URL}/{path}");
        assert!(hrefs.contains(&expected), "home links to {expected}");
    }
}

#[test]
fn the_stylesheet_holds_the_cinema_dark_tokens() {
    let css = site().file("main.css");
    for (name, value) in [
        ("--color-canvas", "#161514"),
        ("--color-hairline", "#33302d"),
        ("--color-text", "#c9c4bd"),
        ("--color-muted", "#969089"),
        ("--color-display", "#fff"),
        ("--color-orange", "#c63b00"),
        ("--color-yellow", "#ffb926"),
        ("--corner-radius", "0"),
        ("--button-height", "50px"),
    ] {
        assert_eq!(token(&css, name), value, "{name}");
    }
    for (step, px) in [4, 8, 16, 24, 32, 48, 64, 96, 128].iter().enumerate() {
        let name = format!("--space-{}", step + 1);
        assert_eq!(token(&css, &name), format!("{px}px"), "{name}");
    }
}

/// Nothing of the cream look is left: none of its colours is in the stylesheet.
#[test]
fn no_cream_colour_is_left() {
    let css = site().file("main.css").to_lowercase();
    for cream in [
        "#faf8f5",
        "#f3f0eb",
        "#d6cdc3",
        "#665f58",
        "#191919",
        "250,248,245",
    ] {
        assert!(!css.contains(cream), "{cream} is still in the stylesheet");
    }
}

/// WCAG AA, computed from the token values the visitor's browser gets: 4.5:1 for text, 3:1 for
/// large display text and for the outlines of controls (the secondary button, the focus ring).
#[test]
fn the_colour_pairs_meet_wcag_aa() {
    let css = site().file("main.css");
    for (foreground, background, minimum, what) in [
        ("--color-text", "--color-canvas", 4.5, "body text"),
        (
            "--color-text",
            "--color-surface",
            4.5,
            "body text on a panel",
        ),
        ("--color-muted", "--color-canvas", 4.5, "muted text"),
        (
            "--color-muted",
            "--color-surface",
            4.5,
            "muted text on a panel",
        ),
        (
            "--color-display",
            "--color-canvas",
            4.5,
            "display text, secondary button label and outline",
        ),
        ("--color-orange-text", "--color-canvas", 4.5, "links"),
        (
            "--color-orange-text",
            "--color-surface",
            4.5,
            "links on a panel",
        ),
        (
            "--color-on-orange",
            "--color-orange",
            4.5,
            "primary button (13px bold)",
        ),
        (
            "--color-orange",
            "--color-canvas",
            3.0,
            "orange display type",
        ),
        (
            "--color-on-yellow",
            "--color-yellow",
            4.5,
            "text on a Verdict or the Tally",
        ),
        (
            "--color-yellow",
            "--color-orange",
            3.0,
            "the Tally and the Real or BS title (large text)",
        ),
        (
            "--color-muted",
            "--color-hairline",
            3.0,
            "the teaser number on Real or BS (large text)",
        ),
        (
            "--color-focus",
            "--color-canvas",
            3.0,
            "focus ring on the canvas",
        ),
        (
            "--color-focus",
            "--color-orange",
            3.0,
            "focus ring on a primary button",
        ),
    ] {
        let ratio = contrast(
            colour(&token(&css, foreground)),
            colour(&token(&css, background)),
        );
        assert!(
            ratio >= minimum,
            "{what}: {foreground} on {background} is {ratio:.2}:1, under {minimum}:1"
        );
    }
}

/// The library look (docs/adr/0003) is on the pages of the Alternatives library and nowhere else, and
/// its own colours meet WCAG AA too.
#[test]
fn the_library_look_stays_on_the_library() {
    for page in every_html_page(site()) {
        let library = page.path().contains("alternatives");
        assert_eq!(
            page.count("body.library"),
            usize::from(library),
            "{:?}",
            page.path()
        );
    }
    let css = site().file("main.css");
    assert!(site().has_file("fonts/Outfit.woff2"));
    let look = rule(&css, ".library");
    for (foreground, background, minimum) in [
        ("--color-text", "--color-canvas", 4.5),
        ("--color-text", "--color-surface", 4.5),
        ("--color-muted", "--color-canvas", 4.5),
        ("--color-muted", "--color-surface", 4.5),
        ("--color-muted", "--color-raised", 4.5),
        ("--color-orange-text", "--color-canvas", 4.5),
        ("--color-orange-text", "--color-surface", 4.5),
        ("--color-on-cream", "--color-cream", 4.5),
        ("--color-on-cream-muted", "--color-cream", 4.5),
    ] {
        let ratio = contrast(
            colour(&token(look, foreground)),
            colour(&token(look, background)),
        );
        assert!(
            ratio >= minimum,
            "{foreground} on {background} is {ratio:.2}:1, under {minimum}:1"
        );
    }
}

#[test]
fn the_contrast_formula_matches_known_values() {
    assert!((contrast([0, 0, 0], [255, 255, 255]) - 21.0).abs() < 1e-9);
    assert!((contrast([119, 119, 119], [255, 255, 255]) - 4.48).abs() < 0.01);
}

/// Square buttons, and a focus ring on everything the keyboard reaches.
#[test]
fn buttons_are_square_and_everything_focusable_has_a_ring() {
    let css = site().file("main.css");
    assert!(
        css.contains(":focus-visible{outline:var(--focus-width) solid var(--color-focus)"),
        "a focus ring for everything the keyboard reaches"
    );
    let button = rule(&css, ".button");
    for part in [
        "min-height:var(--button-height)",
        "border-radius:var(--corner-radius)",
        "background:var(--color-orange)",
        "font-size:var(--text-button)",
        "font-weight:var(--weight-head)",
        "letter-spacing:var(--tracking-button)",
        "text-transform:uppercase",
    ] {
        assert!(button.contains(part), "{part} in .button: {button}");
    }
    assert_eq!(token(&css, "--text-button"), "13px");
    assert_eq!(token(&css, "--weight-head"), "700");
    assert_eq!(token(&css, "--tracking-button"), "0.1em");
    // Only the round things stay round: the Wheel's hub, the tool tiles, a crayon number. The
    // library look's own corners exist only under `.library` (the_library_look_stays_on_the_library).
    for found in css.split("border-radius:").skip(1) {
        let value: String = found
            .chars()
            .take_while(|c| *c != ';' && *c != '}')
            .collect();
        assert!(
            [
                "var(--corner-radius)",
                "50%",
                "27%",
                "inherit",
                "var(--corner-card)",
                "var(--corner-control)",
                "var(--corner-check)",
                // An open category on a phone: its title and its list are one card.
                "var(--corner-card) var(--corner-card) 0 0",
                "0 0 var(--corner-card) var(--corner-card)"
            ]
            .contains(&value.as_str())
                || value.starts_with("46% "),
            "a rounded corner: border-radius:{value}"
        );
    }
}

#[test]
fn the_footer_is_on_every_page() {
    for page in every_html_page(site()) {
        assert_eq!(page.count("footer.site-footer"), 1, "{:?}", page.path());
        assert_eq!(
            page.attributes(".site-footer__mail", "href"),
            ["mailto:edouardginger@gmail.com"],
            "{:?}",
            page.path()
        );
    }
}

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

#[test]
fn montserrat_is_self_hosted() {
    let css = site().file("main.css");
    for font in ["fonts/Montserrat-Bold.ttf", "fonts/Montserrat-Black.ttf"] {
        assert!(site().has_file(font), "{font} is in the built site");
        assert!(
            css.contains(&format!("url(\"{font}\")")),
            "{font} is loaded relative to main.css"
        );
    }
    assert!(
        !css.contains("http://") && !css.contains("https://") && !css.contains("url(\"//"),
        "the stylesheet loads nothing from another host"
    );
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

/// The motion layer's script is on every page: one file served by the site, deferred.
#[test]
fn every_page_loads_the_motion_script() {
    for page in every_html_page(site()) {
        let scripts: Vec<String> = page
            .attributes("head script[defer]", "src")
            .into_iter()
            .filter(|src| src.contains("/js/motion.js"))
            .collect();
        assert_eq!(scripts.len(), 1, "motion.js on {:?}", page.path());
        assert!(
            scripts[0].starts_with(&format!("{SUB_PATH_BASE_URL}/js/motion.js")),
            "{} on {:?} is not served by the site itself",
            scripts[0],
            page.path()
        );
    }
}

/// With JavaScript off, or with "reduce motion", the motion layer hides and moves nothing: every
/// one of its rules needs the class the script puts on `<html>` and sits inside the "no reduce
/// motion" query, on a screen (never on paper).
#[test]
fn the_motion_styles_need_the_script_and_no_reduce_motion() {
    let css = site().file("main.css");
    let mut hiding = 0;
    let mut moving = 0;
    for (selector, declarations, inside) in css_rules(&css) {
        let keyframes = selector.starts_with("@keyframes motion-");
        if !keyframes && !selector.contains(".motion-") && !selector.contains(".js-motion") {
            continue;
        }
        assert!(
            inside
                .iter()
                .any(|at| at.starts_with("@media screen and ") && at.contains(MOTION_ALLOWED)),
            "{selector} is outside the \"no reduce motion\" query"
        );
        if keyframes {
            continue;
        }
        for part in selector.split(',') {
            assert!(
                part.trim().starts_with(".js-motion "),
                "{part} applies without the motion script"
            );
        }
        hiding += usize::from(declarations.contains("opacity:0"));
        moving += usize::from(
            declarations.contains("animation:") || declarations.contains("transition:"),
        );
    }
    assert!(
        hiding > 0,
        "the reveal's hidden start state is in the stylesheet"
    );
    assert!(moving >= 2, "the letters and the reveals move");
    // The hidden start state of a letter is the first frame of its animation, declared with it.
    let (_, _, inside) = css_rules(&css)
        .into_iter()
        .find(|(selector, _, inside)| {
            selector == "from" && inside.iter().any(|at| at == "@keyframes motion-letter-in")
        })
        .expect("the letters' animation");
    assert!(inside.iter().any(|at| at.contains(MOTION_ALLOWED)));
    // Durations and easings are custom properties, declared once.
    for name in [
        "--motion-ease-out",
        "--motion-spring",
        "--motion-tap",
        "--motion-move",
        "--motion-letter-duration",
        "--motion-letter-stagger",
        "--motion-reveal-duration",
        "--motion-reveal-stagger",
    ] {
        assert_eq!(css.matches(&format!("{name}:")).count(), 1, "{name}");
    }
}

/// The script stands down with "reduce motion" before it changes anything, stays small and
/// loads nothing.
#[test]
fn the_motion_script_is_small_and_does_nothing_with_reduce_motion() {
    let script = site().file("js/motion.js");
    let stands_down = script
        .find("(prefers-reduced-motion: reduce)\").matches) return;")
        .expect("the script returns at once with \"reduce motion\"");
    for change in ["classList", "setAttribute", "createElement", "style."] {
        let first = script.find(change).unwrap_or(usize::MAX);
        assert!(
            stands_down < first,
            "{change} before the reduce-motion check"
        );
    }
    // The Hero (its video) and the Wheel are never hidden: the script leaves them alone.
    assert!(script.contains("var KEEP = \".hero, .wheel\";"));
    assert!(script.contains("!kept(el)"));
    assert!(script.contains("IntersectionObserver") && script.contains("focusin"));
    assert!(script.contains("classList.add(\"js-motion\")"));
    assert!(script.contains("aria-label") && script.contains("\"aria-hidden\", \"true\""));
    assert!(
        script.lines().count() <= 210,
        "motion.js is {} lines long",
        script.lines().count()
    );
    for loading in ["import", "require(", "fetch(", "http", "<script", "eval("] {
        assert!(!script.contains(loading), "{loading} in motion.js");
    }
}

/// The moves a page's script asks for (docs/adr/0004) exist only without "reduce motion", so each
/// script that uses them checks first and makes its change either way.
#[test]
fn the_pages_scripts_work_without_the_moves() {
    let script = site().file("js/motion.js");
    let stands_down = script.find(".matches) return;").unwrap();
    let moves = script.find("window.motion = {").expect("the moves");
    assert!(
        stands_down < moves,
        "the moves exist with \"reduce motion\""
    );
    for (name, guard) in [
        ("js/alternatives.js", "motion = window.motion || null;"),
        ("js/videos.js", "if (window.motion && "),
    ] {
        let page = site().file(name);
        assert!(page.contains(guard), "{name} takes the moves for granted");
        for (at, _) in page.match_indices(" motion.") {
            let line = page[..at].rsplit('\n').next().unwrap();
            assert!(line.contains("if (motion)"), "{name}: {line}");
        }
    }
}

/// The effects of the motion demo that were left out for good: the intro curtain, the custom
/// cursor, the marquee, the grain, the page wipe, the magnetic buttons, the tilting cards and
/// its progress bar.
#[test]
fn none_of_the_dropped_effects_is_present() {
    let css = site().file("main.css");
    let script = site().file("js/motion.js");
    let selectors: Vec<String> = css_rules(&css).into_iter().map(|rule| rule.0).collect();
    for dropped in [
        "intro",
        "cursor",
        "has-cursor",
        "marquee",
        "grain",
        "is-magnetic",
        "is-tilting",
    ] {
        // The class itself or one of its parts (`.intro--out`, `.cursor__dot`), not a class that
        // only starts the same way.
        let class = format!(".{dropped}");
        let found = selectors.iter().any(|selector| {
            selector.match_indices(&class).any(|(at, _)| {
                let rest = &selector[at + class.len()..];
                rest.starts_with("__")
                    || rest.starts_with("--")
                    || !rest
                        .starts_with(|c: char| c.is_ascii_alphanumeric() || c == '-' || c == '_')
            })
        });
        assert!(!found, "{class} is in the stylesheet");
    }
    for dropped in ["@keyframes grain", "view-transition", "page-out"] {
        assert!(!css.contains(dropped), "{dropped} is in the stylesheet");
    }
    // The script's own comments name none of them either, so the whole file is searched.
    for dropped in [
        "intro",
        "cursor",
        "marquee",
        "grain",
        "magnetic",
        "tilt",
        "scroll-progress",
        "sessionStorage",
        "pointermove",
        "scroll\"",
    ] {
        assert!(!script.contains(dropped), "{dropped} is in motion.js");
    }
}

/// The media query every motion rule sits in, as the built stylesheet spells it.
const MOTION_ALLOWED: &str = "(prefers-reduced-motion: no-preference)";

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

/// Internal links and assets follow the one base URL setting: under a sub-path and at the root.
#[test]
fn internal_links_follow_the_base_url() {
    let root_site = Site::build_at("https://example.com");
    for built in [site(), &root_site] {
        let base = format!("{}/", built.base_url());
        for page in every_html_page(built) {
            let mut addresses = page.attributes("header a, main a", "href");
            addresses.extend(page.attributes("link[href]", "href"));
            addresses.extend(page.attributes("img", "src"));
            assert!(!addresses.is_empty());
            // The site's own host: the base URL up to its path.
            let origin: String = base.splitn(4, '/').take(3).collect::<Vec<_>>().join("/");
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
