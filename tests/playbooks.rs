//! The Playbooks page: every Playbook Entry, newest first, each with a button to its page or its
//! PDF. Then the Playbook pages themselves: a Playbook Entry with a body has a page of its own,
//! written with the components of `templates/components/playbook-page.html`.
//!
//! The fixture Playbook page lives in `tests/fixtures/playbook-pages/` and is added to the fixture
//! site only by the checks below, so the checks on what every Entry shares (tests/skeleton.rs) keep
//! building the PDF-only fixtures they expect.

use std::sync::OnceLock;

use site_checks::{Page, Site, SUB_PATH_BASE_URL};

/// What a fixture Playbook Entry says, read from its front matter.
struct Playbook {
    title: String,
    date: String,
    description: String,
    pdf: String,
    cover: Option<String>,
}

fn site() -> &'static Site {
    static SITE: OnceLock<Site> = OnceLock::new();
    SITE.get_or_init(Site::build)
}

fn page() -> Page {
    site().page("playbooks/")
}

/// The value of `key = ...` in an Entry's front matter, without its quotes.
fn value(entry: &str, key: &str) -> Option<String> {
    entry.lines().find_map(|line| {
        let (name, value) = line.split_once('=')?;
        (name.trim() == key).then(|| value.trim().trim_matches('"').to_owned())
    })
}

/// The fixture Playbook Entries, newest first.
fn fixture_playbooks() -> Vec<Playbook> {
    let folder = format!("{}/tests/fixtures/playbooks", env!("CARGO_MANIFEST_DIR"));
    let mut playbooks: Vec<Playbook> = std::fs::read_dir(folder)
        .unwrap()
        .map(|file| {
            let path = file.unwrap().path();
            let entry = std::fs::read_to_string(&path).unwrap();
            let required = |key: &str| {
                value(&entry, key).unwrap_or_else(|| panic!("{key} in {}", path.display()))
            };
            Playbook {
                title: required("title"),
                date: required("date"),
                description: required("description"),
                pdf: required("pdf"),
                cover: value(&entry, "cover"),
            }
        })
        .collect();
    assert!(playbooks.len() >= 2, "fixture Playbook Entries");
    playbooks.sort_by(|a, b| b.date.cmp(&a.date));
    playbooks
}

/// The selector of the nth card on the page, counting from 1.
fn card(position: usize) -> String {
    format!(".playbooks__list > li:nth-child({position})")
}

#[test]
fn the_playbooks_page_has_its_heading() {
    assert_eq!(page().texts("main h1"), ["Playbooks"]);
}

#[test]
fn every_playbook_is_on_the_page_newest_first() {
    let expected: Vec<String> = fixture_playbooks().into_iter().map(|p| p.title).collect();
    assert_eq!(page().texts(".playbooks__list > li h2"), expected);
}

#[test]
fn every_playbook_shows_what_it_helps_you_do() {
    let page = page();
    for (index, playbook) in fixture_playbooks().iter().enumerate() {
        assert_eq!(
            page.texts(&format!("{} p", card(index + 1))),
            std::slice::from_ref(&playbook.description),
            "the Playbook {:?}",
            playbook.title
        );
    }
}

#[test]
fn every_playbook_has_one_button_to_its_pdf_at_the_address_in_its_entry() {
    let page = page();
    for (index, playbook) in fixture_playbooks().iter().enumerate() {
        assert_eq!(
            page.attributes(&format!("{} a", card(index + 1)), "href"),
            std::slice::from_ref(&playbook.pdf),
            "the Playbook {:?}",
            playbook.title
        );
    }
}

#[test]
fn every_button_says_grab_it_here_and_names_its_playbook() {
    let page = page();
    for (index, playbook) in fixture_playbooks().iter().enumerate() {
        let texts = page.texts(&format!("{} a", card(index + 1)));
        let [text] = texts.as_slice() else {
            panic!("one button for the Playbook {:?}", playbook.title);
        };
        assert!(text.starts_with("Grab it here"), "{text:?}");
        assert!(
            text.contains(&playbook.title),
            "{text:?} names its Playbook"
        );
    }
}

#[test]
fn the_playbooks_are_a_list_with_one_item_each() {
    let page = page();
    let playbooks = fixture_playbooks().len();
    assert_eq!(page.count("main ul.playbooks__list"), 1);
    assert_eq!(page.count(".playbooks__list > li"), playbooks);
    assert_eq!(page.count(".playbooks__list > li > article h2"), playbooks);
}

#[test]
fn a_playbook_with_a_cover_shows_it_resized_and_described() {
    let page = page();
    let playbooks = fixture_playbooks();
    let with_cover: Vec<(usize, &Playbook)> = playbooks
        .iter()
        .enumerate()
        .filter(|(_, playbook)| playbook.cover.is_some())
        .collect();
    assert!(!with_cover.is_empty(), "a fixture Playbook with a cover");
    for (index, playbook) in with_cover {
        let image = format!("{} img.playbook-card__image", card(index + 1));
        assert_eq!(
            page.attributes(&image, "alt"),
            [format!("Cover of the {} Playbook", playbook.title)]
        );
        let sources = page.attributes(&image, "src");
        let [source] = sources.as_slice() else {
            panic!("one cover for the Playbook {:?}", playbook.title);
        };
        let resized = source
            .strip_prefix(&format!("{SUB_PATH_BASE_URL}/"))
            .unwrap_or_else(|| panic!("{source} is not served by the site itself"));
        assert!(
            resized.starts_with("processed_images/"),
            "{source} is resized"
        );
        assert!(site().has_file(resized), "{resized} is in the built site");
    }
}

#[test]
fn a_playbook_without_a_cover_gets_a_title_block_instead() {
    let page = page();
    let playbooks = fixture_playbooks();
    let without_cover: Vec<(usize, &Playbook)> = playbooks
        .iter()
        .enumerate()
        .filter(|(_, playbook)| playbook.cover.is_none())
        .collect();
    assert!(
        !without_cover.is_empty(),
        "a fixture Playbook without a cover"
    );
    for (index, playbook) in without_cover {
        let card = card(index + 1);
        assert_eq!(page.count(&format!("{card} img.playbook-card__image")), 0);
        assert_eq!(
            page.texts(&format!("{card} .playbook-card__block-title")),
            std::slice::from_ref(&playbook.title)
        );
    }
}

#[test]
fn every_image_on_the_page_has_an_alt_attribute() {
    let page = page();
    assert_eq!(page.count("main img"), page.count("main img[alt]"));
}

#[test]
fn no_pdf_is_copied_into_the_site() {
    fn pdfs(dir: &std::path::Path, found: &mut Vec<String>) {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                pdfs(&path, found);
            } else if path.extension().and_then(|e| e.to_str()) == Some("pdf") {
                found.push(path.display().to_string());
            }
        }
    }
    let mut found = Vec::new();
    pdfs(&site().output(), &mut found);
    assert!(found.is_empty(), "PDFs stay where they are: {found:?}");
}

// --- Playbook pages -----------------------------------------------------------------------------

/// The fixture Playbook page, as a path inside the Zola project.
const PAGE_ENTRY: &str = "content/playbooks/field-guide.md";

/// Its address under the base URL.
const PAGE_PATH: &str = "playbooks/field-guide/";

/// The fixture site plus the fixture Playbook page.
fn page_site() -> &'static Site {
    static SITE: OnceLock<Site> = OnceLock::new();
    SITE.get_or_init(|| {
        let entry = std::fs::read(format!(
            "{}/tests/fixtures/playbook-pages/field-guide.md",
            env!("CARGO_MANIFEST_DIR")
        ))
        .unwrap();
        Site::try_build_with(&[(PAGE_ENTRY, &entry)]).unwrap_or_else(|message| panic!("{message}"))
    })
}

fn playbook_page() -> Page {
    page_site().page(PAGE_PATH)
}

#[test]
fn a_playbook_with_a_body_and_no_pdf_has_its_own_page_at_its_address() {
    let page = playbook_page();
    let address = format!("{SUB_PATH_BASE_URL}/{PAGE_PATH}");
    assert_eq!(page.count("meta[http-equiv=refresh]"), 0, "no redirect");
    assert_eq!(
        page.attributes("link[rel=canonical]", "href"),
        std::slice::from_ref(&address)
    );
    assert_eq!(page.count("article.pb"), 1);
}

#[test]
fn the_playbook_page_has_one_h1_its_title_and_the_by_line() {
    let page = playbook_page();
    assert_eq!(page.texts("h1"), ["Fixture: the \"Field\" Guide"]);
    assert_eq!(page.texts(".pb__by"), ["by edouardtheginger"]);
    assert_eq!(
        page.attributes("a.pb__back", "href"),
        [format!("{SUB_PATH_BASE_URL}/playbooks/")]
    );
}

#[test]
fn the_playbook_page_has_its_meta_tags() {
    let page = playbook_page();
    let address = format!("{SUB_PATH_BASE_URL}/{PAGE_PATH}");
    assert_eq!(
        page.texts("title"),
        ["Fixture: the \"Field\" Guide | Edouard the Ginger"]
    );
    let description = "Fixture: a Playbook page that uses every component.";
    assert_eq!(
        page.attributes("meta[name=description]", "content"),
        [description]
    );
    assert_eq!(
        page.attributes("meta[property='og:title']", "content"),
        ["Fixture: the \"Field\" Guide"]
    );
    assert_eq!(
        page.attributes("meta[property='og:description']", "content"),
        [description]
    );
    assert_eq!(
        page.attributes("meta[property='og:url']", "content"),
        [address]
    );
    assert_eq!(
        page.attributes("meta[property='og:image']", "content"),
        [format!("{SUB_PATH_BASE_URL}/covers/fixture-cover.png")]
    );
}

#[test]
fn every_prompt_box_holds_the_exact_text_and_a_copy_button() {
    let page = playbook_page();
    assert_eq!(
        page.texts(".pb-prompt__text"),
        [
            "Find the best coffee in [YOUR CITY] & tell me \"why\", under [A PRICE] <today>.",
            "Open the app so I can pair my phone.",
            MULTI_PARAGRAPH_PROMPT
        ]
    );
    assert_eq!(
        page.texts(".pb-prompt .pb-label"),
        ["PROMPT 1", "PROMPT 2", "PROMPT 3"]
    );
    assert_eq!(page.count(".pb-prompt"), 3);
    assert_eq!(page.count(".pb-prompt button[data-copy][type=button]"), 3);
    // Hidden until the script shows it, so it is harmless without JavaScript.
    assert_eq!(page.count(".pb-prompt button[data-copy][hidden]"), 3);
    assert_eq!(page.texts(".pb-prompt button"), ["Copy", "Copy", "Copy"]);
    // The page's own script, beside the motion layer's (on every page, see skeleton.rs).
    let scripts = page.attributes("script[src]:not([src*='/js/motion.js'])", "src");
    assert_eq!(scripts.len(), 1);
    assert!(
        scripts[0].starts_with(&format!("{SUB_PATH_BASE_URL}/js/playbook.js")),
        "{scripts:?}"
    );
    assert!(page_site().has_file("js/playbook.js"));
}

/// The third fixture prompt, exactly as written in its body: blank lines, numbered lines, an
/// indented line, Markdown-looking text, `<`, `&` and quotes.
const MULTI_PARAGRAPH_PROMPT: &str = "Plan [MY LAUNCH] for <Friday> & \"after\".\n\n1. List the steps.\n2. Mark [MISSING] facts.\n\n  Keep this indented line.\n**not bold**, # not a heading";

#[test]
fn a_prompt_with_blank_lines_stays_one_box_with_its_exact_text() {
    let page = playbook_page();
    // One <pre> per prompt, holding the whole text: Markdown did not split it into paragraphs,
    // a list or bold text, so the Copy button copies every line.
    assert_eq!(page.count(".pb-prompt__text"), 3);
    assert_eq!(
        page.count(
            ".pb-prompt__text *:not(.pb-hot), .pb-prompt__box > :is(p:not(.pb-prompt__example), ol, ul, h1)"
        ),
        0
    );
    assert_eq!(page.texts(".pb-prompt__text")[2], MULTI_PARAGRAPH_PROMPT);
    assert_eq!(
        page.texts(".pb-prompt__box")[2],
        format!("{MULTI_PARAGRAPH_PROMPT}\nCopy")
    );
}

#[test]
fn a_prompt_says_where_to_paste_it_and_shows_its_example_apart() {
    let page = playbook_page();
    assert_eq!(
        page.texts(".pb-prompt__dest"),
        [
            "paste in ChatGPT or Claude",
            "paste in Claude Code",
            "paste in Claude Code"
        ]
    );
    assert_eq!(page.count(".pb-prompt:nth-of-type(1) .pb-prompt__logo"), 2);
    assert_eq!(
        page.texts(".pb-prompt__example"),
        ["One of mine: Find a cafe in Lyon."]
    );
}

#[test]
fn the_placeholders_of_a_prompt_are_wrapped_to_show_in_orange() {
    assert_eq!(
        playbook_page().texts(".pb-prompt__text .pb-hot"),
        ["[YOUR CITY]", "[A PRICE]", "[MY LAUNCH]", "[MISSING]"]
    );
}

#[test]
fn a_skill_shows_its_name_and_a_link_only_when_it_has_one() {
    let page = playbook_page();
    assert_eq!(
        page.texts(".pb-skill__name"),
        ["fixture-skill", "no-link-skill"]
    );
    assert_eq!(
        page.attributes(".pb-skill a", "href"),
        ["https://example.com/fixture-skill.zip"]
    );
    assert!(page.texts(".pb-skill a")[0].starts_with("GRAB IT HERE"));
}

#[test]
fn the_screenshots_are_resized_described_and_lazy() {
    let page = playbook_page();
    let images = ".pb-figure__image, .pb-shot__image";
    assert_eq!(page.count(images), 4);
    assert_eq!(page.count(&format!(":is({images})[loading=lazy]")), 4);
    assert_eq!(
        page.attributes(images, "alt"),
        [
            "Fixture: the wide screenshot.",
            "Fixture: the first phone screen.",
            "Fixture: the second phone screen.",
            "Fixture: the screen beside the steps."
        ]
    );
    for source in page.attributes(images, "src") {
        let file = source
            .strip_prefix(&format!("{SUB_PATH_BASE_URL}/"))
            .unwrap_or_else(|| panic!("{source} is not served by the site itself"));
        assert!(file.starts_with("processed_images/"), "{source} is resized");
        assert!(page_site().has_file(file), "{file} is in the built site");
    }
    assert_eq!(
        page.texts(".pb-shot .pb-label"),
        ["01 ONE", "02 TWO", "03 BESIDE"]
    );
    assert_eq!(page.texts(".pb-figure__caption"), ["Fixture caption."]);
    // Every image has an alt; the stickers are decoration.
    assert_eq!(page.count("main img"), page.count("main img[alt]"));
}

#[test]
fn the_parts_are_headings_with_the_anchors_the_list_links_to() {
    let page = playbook_page();
    assert_eq!(
        page.texts(".pb-part h2 .pb-part__text"),
        ["Part 1: Start here", "Part 2: Finish"]
    );
    // The big orange number of each part, in place of the crayon badge.
    assert_eq!(page.texts(".pb-part h2 > .pb-part__n"), ["01", "02"]);
    assert_eq!(page.count(".pb-part img"), 0);
    assert_eq!(
        page.attributes("header.pb-part", "id"),
        ["part-1", "part-2"]
    );
    let links = page.attributes(".pb__body > ol a", "href");
    assert_eq!(links.len(), 2);
    for (link, part) in links.iter().zip(["#part-1", "#part-2"]) {
        assert!(link.ends_with(part), "{link} links to {part}");
    }
    assert_eq!(
        page.texts("h2.pb-subhead"),
        ["What you need", "The two parts"]
    );
    assert_eq!(
        page.texts("h3.pb-subhead"),
        ["On your computer", "Fixture timing"]
    );
}

#[test]
fn steps_rows_labels_and_link_buttons_are_shown() {
    let page = playbook_page();
    assert_eq!(page.texts(".pb-step__n"), ["01", "02", "03", "01", "02"]);
    assert_eq!(
        page.texts(".pb-step__head strong"),
        [
            "Say \"hello\"",
            "Paste the prompt",
            "Beside one",
            "Beside two"
        ]
    );
    assert_eq!(page.texts(".pb-step__body strong"), ["hello", "text"]);
    assert_eq!(page.texts(".pb-row__key"), ["A phone"]);
    assert_eq!(page.texts(".pb-label--block"), ["THIS ERASES EVERYTHING"]);
    assert_eq!(
        page.attributes("a.pb-button", "href"),
        [
            "https://example.com/free-week",
            "https://example.com/github"
        ]
    );
    assert_eq!(page.texts(".pb-note"), ["Fixture note."]);
}

#[test]
fn a_card_links_to_the_page_of_a_page_playbook_and_to_the_pdf_of_a_pdf_only_one() {
    let site = page_site();
    let page_address = format!("{SUB_PATH_BASE_URL}/{PAGE_PATH}");
    // The Playbooks page's cards, and the cards of the Playbook rail on the home page.
    for (listing, card, link) in [
        (
            "playbooks/",
            ".playbooks__list > li",
            "a.playbook-card__button",
        ),
        ("", ".rail__item", "a.rail__go"),
    ] {
        let page = site.page(listing);
        // The Playbook page is the newest fixture Playbook, so it comes first.
        let first = format!("{card}:first-child {link}");
        assert_eq!(
            page.attributes(&first, "href"),
            std::slice::from_ref(&page_address),
            "{listing:?}"
        );
        assert!(
            page.attributes(&first, "rel").is_empty(),
            "no rel=external on an internal link ({listing:?})"
        );
        let text = page.texts(&first).join("");
        assert!(text.starts_with("Grab it here"), "{text:?}");
        assert!(
            text.contains("the Fixture: the \"Field\" Guide Playbook") && !text.contains("PDF"),
            "{text:?}"
        );
        // The PDF-only Playbooks keep their PDF button.
        assert_eq!(
            page.attributes(&format!("{card}:not(:first-child) {link}"), "href"),
            [
                "https://example.com/playbooks/prompt-pack.pdf",
                "https://example.com/playbooks/inbox-zero-playbook.pdf"
            ],
            "{listing:?}"
        );
    }
    assert_eq!(
        site.page("playbooks/")
            .texts(".playbooks__list > li:first-child .playbook-card__tag"),
        ["Playbook", "Online", "Jan 2026"]
    );
}

#[test]
fn pdf_only_playbooks_and_videos_still_send_the_visitor_to_their_listing() {
    let site = page_site();
    for (entry, listing) in [
        ("playbooks/prompt-pack/", "playbooks/"),
        ("playbooks/inbox-zero/", "playbooks/"),
        ("videos/real-or-bs-02-inbox-zero/", "videos/"),
        ("videos/github-tools-repo-radar/", "videos/"),
    ] {
        let target = format!("{SUB_PATH_BASE_URL}/{listing}");
        let page = site.page(entry);
        assert_eq!(
            page.attributes("meta[http-equiv=refresh]", "content"),
            [format!("0; url={target}")],
            "{entry}"
        );
        assert_eq!(page.count("article.pb"), 0, "{entry}");
    }
}

#[test]
fn a_step_without_a_title_puts_its_number_beside_its_text() {
    let page = playbook_page();
    assert_eq!(page.count(".pb-step--plain"), 1);
    assert_eq!(page.count(".pb-step--plain .pb-step__head"), 0);
    assert_eq!(page.texts(".pb-step--plain > .pb-step__n"), ["03"]);
    assert_eq!(
        page.texts(".pb-step--plain .pb-step__body"),
        ["Step 3: No title: the number sits beside this text."]
    );
}

#[test]
fn a_screenshot_carries_its_shape_so_wide_screens_can_cap_its_width() {
    let styles = playbook_page().attributes(".pb-figure", "style");
    let [style] = styles.as_slice() else {
        panic!("one screenshot: {styles:?}");
    };
    let ratio: f64 = style
        .strip_prefix("--pb-ratio: ")
        .unwrap_or_else(|| panic!("{style:?}"))
        .parse()
        .unwrap_or_else(|_| panic!("{style:?}"));
    // The fixture cover is portrait 9:16.
    assert!((ratio - 0.5625).abs() < 0.01, "{ratio}");
}

#[test]
fn screenshots_beside_their_steps_hold_both() {
    let page = playbook_page();
    assert_eq!(page.count(".pb-beside"), 1);
    assert_eq!(page.attributes(".pb-beside", "style"), ["--pb-count: 1"]);
    assert_eq!(
        page.count(".pb-beside > .pb-beside__shots .pb-shot__image"),
        1
    );
    assert_eq!(
        page.texts(".pb-beside__text .pb-step__head strong"),
        ["Beside one", "Beside two"]
    );
}

#[test]
fn a_subhead_that_names_a_sticker_shows_no_image() {
    // The Entries still pass icon="check", "lightbulb" or "clock": the heading shows, the crayon
    // sticker does not.
    let page = playbook_page();
    assert_eq!(page.count(".pb-subhead"), 4);
    assert_eq!(page.count(".pb-subhead img"), 0);
}

// --- Cinema dark (ticket 62) --------------------------------------------------------------------

#[test]
fn every_playbook_on_the_list_has_exactly_one_button() {
    let page = page_site().page("playbooks/");
    let cards = page.count(".playbooks__list > li");
    assert_eq!(cards, fixture_playbooks().len() + 1, "every Playbook");
    for position in 1..=cards {
        let card = card(position);
        assert_eq!(page.count(&format!("{card} a")), 1, "card {position}");
        assert_eq!(
            page.count(&format!("{card} a.button")),
            1,
            "card {position}"
        );
    }
    // Newest first, numbered from the newest.
    assert_eq!(
        page.texts(".playbooks__list > li h2")[0],
        "Fixture: the \"Field\" Guide"
    );
    assert_eq!(
        page.texts(".playbook-card__number"),
        (1..=cards).map(|n| format!("{n:02}")).collect::<Vec<_>>()
    );
}

#[test]
fn the_playbooks_list_shows_no_sticker() {
    // Only covers: no tape, no NEW! pill.
    let page = page_site().page("playbooks/");
    assert_eq!(
        page.count("main img"),
        page.count("main img.playbook-card__image")
    );
}

#[test]
fn the_reading_bar_is_on_playbook_pages_and_on_no_other_page() {
    let site = page_site();
    let mut with_bar = Vec::new();
    for file in site.html_files() {
        let bars = Page::from_file(site, &file).count("[data-reading-bar]");
        assert!(bars <= 1, "{file}: {bars} Reading bars");
        if bars == 1 {
            with_bar.push(file);
        }
    }
    assert_eq!(with_bar, [format!("{PAGE_PATH}index.html")]);
    // Decoration: hidden from screen readers, and it holds the fill the script moves.
    let page = playbook_page();
    assert_eq!(
        page.count(".pb-bar[data-reading-bar][aria-hidden=true] > .pb-bar__fill"),
        1
    );
}

#[test]
fn the_reading_bar_is_4px_high_empty_without_the_script_and_still_under_reduced_motion() {
    let css = Css::of(page_site());
    let bar = css.declarations("", ".pb-bar");
    assert_eq!(bar.get("position"), Some("fixed"));
    assert_eq!(bar.get("height"), Some("var(--space-1)"));
    assert_eq!(token(&css, "--space-1"), "4px");
    // The fill follows --pb-read, which only the script sets: without it the fill is 0 wide, and
    // nothing of the page is hidden or waits for it.
    let fill = css.declarations("", ".pb-bar__fill");
    assert_eq!(fill.get("transform"), Some("scaleX(var(--pb-read, 0))"));
    let still = css.declarations("(prefers-reduced-motion: reduce)", ".pb-bar__fill");
    assert_eq!(still.get("transform"), Some("scaleX(0)"));
    // The script leaves the bar empty for a reader who asked for reduced motion.
    let script = page_site().file("js/playbook.js");
    assert!(script.contains("(prefers-reduced-motion: reduce)"));
    assert!(script.contains("--pb-read"));
}

#[test]
fn the_parts_list_links_to_every_part() {
    let page = playbook_page();
    assert_eq!(page.count("article.pb.pb--parts > nav.pb__parts"), 1);
    let parts = page.attributes("header.pb-part", "id");
    assert!(!parts.is_empty());
    let links = page.attributes("nav.pb__parts li > a", "href");
    assert_eq!(
        links,
        parts.iter().map(|id| format!("#{id}")).collect::<Vec<_>>()
    );
    assert_eq!(
        page.texts("nav.pb__parts li > a"),
        ["01Start here", "02Finish"]
    );
    assert_eq!(page.count("nav.pb__parts li"), parts.len());
}

#[test]
fn the_parts_list_is_hidden_on_a_phone_and_sticky_from_900px() {
    let css = Css::of(page_site());
    assert_eq!(
        css.declarations("", ".pb__parts").get("display"),
        Some("none")
    );
    let wide = css.declarations("(min-width: 900px)", ".pb__parts");
    assert_eq!(wide.get("display"), Some("block"));
    assert_eq!(wide.get("position"), Some("sticky"));
    assert!(wide.get("top").is_some());
    // No narrower screen gets the second column.
    for rule in &css.rules {
        if rule.selector.contains(".pb__parts") || rule.selector.contains(".pb--parts") {
            assert!(
                rule.media.is_empty() || rule.media == "(min-width: 900px)",
                "{} in @media {}",
                rule.selector,
                rule.media
            );
        }
    }
}

/// A link of the parts list lands on a part with room above it. The motion layer (skeleton.rs)
/// fades a part in but must not make it rise: the jump would stop on the place it rises from.
#[test]
fn a_part_keeps_its_place_when_the_motion_layer_fades_it_in() {
    let css = Css::of(page_site());
    let part = css.declarations("", ".pb-part");
    assert!(part.get("scroll-margin-top").is_some());
    assert_eq!(part.get("translate"), Some("none !important"));
}

#[test]
fn no_sticker_is_on_a_playbook_page_except_the_click_here_arrow() {
    let page = playbook_page();
    // Every image of the page is a screenshot, a logo of where a prompt goes, or the arrow.
    let known = page.count(".pb-figure__image, .pb-shot__image")
        + page.count(".pb-prompt__logo")
        + page.count(".pb-buttons__click img");
    assert_eq!(page.count("main img"), known);
    let arrows = page.attributes(".pb-buttons__click img", "src");
    assert_eq!(arrows.len(), page.count(".pb-buttons"));
    for image in page.attributes("main img", "src") {
        let is_arrow = image.contains("/arrow-click-left.");
        assert_eq!(arrows.contains(&image), is_arrow, "{image}");
        for sticker in [
            "badge-",
            "speech-bubble",
            "check.",
            "clock.",
            "lightbulb.",
            "exclamation.",
            "tape",
            "pill-",
        ] {
            assert!(
                !image.rsplit('/').next().unwrap().starts_with(sticker),
                "{image} is a sticker"
            );
        }
    }
    assert_eq!(page.texts(".pb-buttons__click"), ["CLICK HERE"]);
    // (Placeholders outside a prompt sit on the canvas: the text tint, not the accent.)
    let css = Css::of(page_site());
    assert_eq!(
        css.declarations("", ".pb-hot").get("color"),
        Some("var(--color-orange-text)")
    );
    assert_eq!(
        css.declarations("", ".pb-prompt .pb-hot").get("color"),
        Some("var(--color-orange)")
    );
    // The sticker files stay in the site: the PDF playbooks and old links use them.
    assert!(page_site().has_file("playbooks/stickers/badge-1.png"));
    assert!(page_site().has_file("playbooks/stickers/speech-bubble.png"));
}

#[test]
fn the_title_sits_in_orange_boxes_and_a_prompt_in_a_white_block_with_an_orange_edge() {
    let css = Css::of(page_site());
    assert_eq!(playbook_page().count("h1.pb__title > .pb-box"), 1);
    let title = css.declarations("", ".pb-box");
    assert_eq!(title.get("background"), Some("var(--color-orange)"));
    assert_eq!(title.get("color"), Some("var(--color-on-orange)"));
    assert_eq!(title.get("box-decoration-break"), Some("clone"));
    let prompt = css.declarations("", ".pb-prompt");
    assert_eq!(prompt.get("background"), Some("var(--color-display)"));
    assert_eq!(prompt.get("color"), Some("var(--color-canvas)"));
    assert_eq!(
        prompt.get("border-left"),
        Some("6px solid var(--color-orange)")
    );
    assert_eq!(token(&css, "--color-display"), "#fff");
    // Steps, rows and the body's numbered lists are ruled rows.
    for selector in [".pb-step", ".pb-row", ".pb__body>ol>li"] {
        assert_eq!(
            css.declarations("", selector).get("border-top"),
            Some("var(--rule-width) solid var(--color-hairline)"),
            "{selector}"
        );
    }
    let number = css.declarations("", ".pb-part__n");
    assert_eq!(number.get("color"), Some("var(--color-orange)"));
    assert_eq!(number.get("font-size"), Some("var(--text-number)"));
}

// --- Phone layout: a Playbook page on a 360px screen --------------------------------------------
//
// Almost every reader opens a Playbook page on a phone. These checks read the built stylesheet,
// as it applies below every min-width breakpoint, for what would make the page scroll sideways or
// hard to use at 360px: a fixed width wider than the screen, text that cannot wrap, an image that
// cannot shrink, a tap target under 44px. (Model: the phone-layout checks of PR 30, which measured
// the same in a browser.)

/// The narrowest phone a Playbook page is laid out for, and what is left of it between the page
/// gutters.
const PHONE: f64 = 360.0;

/// Whether a rule shapes a Playbook page or the Playbooks list.
fn is_playbook_rule(selector: &str) -> bool {
    selector.contains(".pb") || selector.contains(".playbook")
}

#[test]
fn no_playbook_rule_has_a_fixed_width_wider_than_a_360px_phone() {
    let css = Css::of(page_site());
    let gutter = px(&token(&css, "--gutter").replace("var(--space-3)", &token(&css, "--space-3")))
        .expect("the gutter in px");
    let room = PHONE - 2.0 * gutter;
    let mut lengths = 0;
    for rule in css.rules.iter().filter(|rule| rule.on_a_phone()) {
        if !is_playbook_rule(&rule.selector) {
            continue;
        }
        for (property, value) in &rule.declarations {
            // What sets a floor under an element's width, or takes room beside it.
            let sized = matches!(
                property.as_str(),
                "width" | "min-width" | "flex-basis" | "flex" | "grid-template-columns" | "gap"
            ) || property.starts_with("padding")
                || property.starts_with("margin");
            if !sized {
                continue;
            }
            for length in fixed_lengths(value) {
                lengths += 1;
                assert!(
                    length <= room,
                    "{} {{ {property}: {value} }} needs {length}px of a {room}px column",
                    rule.selector
                );
            }
        }
    }
    assert!(lengths > 10, "only {lengths} Playbook lengths were read");
}

#[test]
fn long_prompts_links_and_screenshots_fit_the_phone_instead_of_widening_it() {
    let css = Css::of(page_site());
    // A prompt keeps its line breaks but wraps, even one long address with no space in it.
    let prompt = css.declarations("", ".pb-prompt__text");
    assert_eq!(prompt.get("white-space"), Some("pre-wrap"));
    assert_eq!(prompt.get("overflow-wrap"), Some("anywhere"));
    assert_eq!(prompt.get("min-width"), Some("0"));
    // Body text breaks long words; every image shrinks to its column.
    assert_eq!(
        css.declarations("", "body").get("overflow-wrap"),
        Some("break-word")
    );
    assert_eq!(
        css.declarations("", "img,svg").get("max-width"),
        Some("100%")
    );
    for image in [".pb-figure__image", ".pb-shot__image"] {
        assert_eq!(
            css.declarations("", image).get("width"),
            Some("100%"),
            "{image}"
        );
    }
    // Grid and flex children may shrink below their content.
    for selector in [
        ".pb__body",
        ".pb-step__body",
        ".pb-shot",
        ".playbooks__item",
    ] {
        assert_eq!(
            css.declarations("", selector).get("min-width"),
            Some("0"),
            "{selector}"
        );
    }
    // Phone screenshots: one per row on a phone, up to 280px wide, so what is on them can be read.
    assert_eq!(
        css.declarations("", ".pb-shots")
            .get("grid-template-columns"),
        Some("minmax(0, 1fr)")
    );
    assert_eq!(
        css.declarations("", ".pb-shot__image").get("max-width"),
        Some("280px")
    );
    // The page is laid out for the device width.
    assert_eq!(
        playbook_page().attributes("meta[name=viewport]", "content"),
        ["width=device-width, initial-scale=1"]
    );
}

#[test]
fn reading_text_is_at_least_16px_and_tap_targets_at_least_44px() {
    let css = Css::of(page_site());
    assert_eq!(token(&css, "--text-body"), "16px");
    assert_eq!(
        css.declarations("", ".pb").get("font-size"),
        Some("var(--text-body)")
    );
    // What a reader reads keeps the body size (or more): no smaller size is set on it.
    for selector in [
        ".pb__body>p",
        ".pb-step__body",
        ".pb-row__value",
        ".pb-note",
        ".pb-figure__caption",
        ".pb-prompt__example",
        ".pb-part__intro p",
    ] {
        let rules: Vec<&Rule> = css
            .rules
            .iter()
            .filter(|rule| rule.on_a_phone() && squeeze(&rule.selector) == selector)
            .collect();
        assert!(!rules.is_empty(), "{selector} is in the stylesheet");
        for rule in rules {
            assert!(
                rule.declarations
                    .iter()
                    .all(|(name, _)| name != "font-size"),
                "{selector} sets a font-size"
            );
        }
    }
    assert_eq!(
        css.declarations("", ".pb-prompt__text").get("font-size"),
        Some("var(--text-body)")
    );
    // Tags (labels, keys, buttons) are short capitals, 13px at the smallest.
    assert_eq!(token(&css, "--text-button"), "13px");
    for selector in [".pb-label", ".pb-row__key", ".pb-prompt__copy"] {
        assert_eq!(
            css.declarations("", selector).get("font-size"),
            Some("var(--text-button)"),
            "{selector}"
        );
    }
    // Tap targets: the back link, the Copy button, a skill's link and the link buttons.
    assert_eq!(token(&css, "--dock-key"), "44px");
    assert_eq!(token(&css, "--button-height"), "50px");
    // A link of the body's list of parts is 18px of text plus 13px above and under it.
    let part_link = css.declarations("", ".pb__body>ol a");
    assert_eq!(part_link.get("display"), Some("inline-block"));
    assert_eq!(part_link.get("padding-block"), Some("13px"));
    for selector in [".pb__back", ".pb-prompt__copy", ".pb-skill__grab"] {
        assert_eq!(
            css.declarations("", selector).get("min-height"),
            Some("var(--dock-key)"),
            "{selector}"
        );
    }
    assert_eq!(
        css.declarations("", ".button").get("min-height"),
        Some("var(--button-height)")
    );
    assert_eq!(playbook_page().count("a.pb-button:not(.button)"), 0);
}

/// One rule of the built stylesheet: the `@media` condition it sits in (`""` for none), its
/// selector and its declarations.
struct Rule {
    media: String,
    selector: String,
    declarations: Vec<(String, String)>,
}

impl Rule {
    /// Whether the rule applies on a 360px phone: outside any `@media`, or in one that does not
    /// ask for a minimum width.
    fn on_a_phone(&self) -> bool {
        !self.media.contains("min-width")
    }
}

/// The declarations of one selector, by property.
struct Declarations(Vec<(String, String)>);

impl Declarations {
    fn get(&self, property: &str) -> Option<&str> {
        // The last one wins, as in a browser.
        self.0
            .iter()
            .rev()
            .find(|(name, _)| name == property)
            .map(|(_, value)| value.as_str())
    }
}

/// The built stylesheet, read rule by rule.
struct Css {
    rules: Vec<Rule>,
}

impl Css {
    fn of(site: &Site) -> Css {
        let text = site.file("main.css");
        let mut rules = Vec::new();
        read_rules(text.trim_start_matches('\u{feff}'), "", &mut rules);
        assert!(rules.len() > 50, "the stylesheet was read");
        Css { rules }
    }

    /// Every declaration of the rules with exactly this selector (or with it in their selector
    /// list) inside exactly this `@media` condition.
    fn declarations(&self, media: &str, selector: &str) -> Declarations {
        let wanted = squeeze(selector);
        Declarations(
            self.rules
                .iter()
                .filter(|rule| rule.media == media)
                .filter(|rule| {
                    squeeze(&rule.selector) == wanted
                        || rule.selector.split(',').any(|one| squeeze(one) == wanted)
                })
                .flat_map(|rule| rule.declarations.clone())
                .collect(),
        )
    }
}

/// A selector without its optional spaces, so `.a > .b` and `.a>.b` compare equal.
fn squeeze(selector: &str) -> String {
    selector
        .trim()
        .replace(" > ", ">")
        .replace(", ", ",")
        .replace(" + ", "+")
}

/// Reads `selector { declarations }` blocks, going into `@media` blocks.
fn read_rules(mut css: &str, media: &str, rules: &mut Vec<Rule>) {
    while let Some(open) = css.find('{') {
        let head = css[..open].trim();
        // The matching closing brace.
        let mut depth = 0;
        let mut close = None;
        for (index, character) in css[open..].char_indices() {
            match character {
                '{' => depth += 1,
                '}' => {
                    depth -= 1;
                    if depth == 0 {
                        close = Some(open + index);
                        break;
                    }
                }
                _ => {}
            }
        }
        let close = close.expect("balanced braces in main.css");
        let body = &css[open + 1..close];
        if let Some(condition) = head.strip_prefix("@media") {
            read_rules(body, condition.trim(), rules);
        } else if !head.starts_with('@') {
            rules.push(Rule {
                media: media.to_owned(),
                selector: head.to_owned(),
                declarations: body
                    .split(';')
                    .filter_map(|declaration| {
                        let (property, value) = declaration.split_once(':')?;
                        Some((property.trim().to_owned(), value.trim().to_owned()))
                    })
                    .collect(),
            });
        }
        css = &css[close + 1..];
    }
}

/// The value of a token, e.g. `--space-1`.
fn token(css: &Css, name: &str) -> String {
    css.declarations("", ":root")
        .get(name)
        .unwrap_or_else(|| panic!("the token {name}"))
        .to_owned()
}

/// A length in px: `24px`, or `1.5rem` and `1.5em` at 16px. `None` for anything else.
fn px(length: &str) -> Option<f64> {
    let length = length.trim();
    if let Some(number) = length.strip_suffix("rem").or(length.strip_suffix("em")) {
        return number.parse::<f64>().ok().map(|n| n * 16.0);
    }
    length.strip_suffix("px")?.parse().ok()
}

/// The lengths a value asks for whatever the screen: every px, rem or em length in it, with the
/// lower bound of each `minmax()` and the tracks of each `repeat()`. Anything inside `min()`,
/// `clamp()`, `calc()` or `var()` follows the screen or a token and is left out.
fn fixed_lengths(value: &str) -> Vec<f64> {
    let mut found = Vec::new();
    for token in top_level(value, &[' ', ',']) {
        let Some((function, inside)) = token
            .strip_suffix(')')
            .and_then(|token| token.split_once('('))
        else {
            found.extend(px(token));
            continue;
        };
        let arguments = top_level(inside, &[',']);
        match function {
            "minmax" => found.extend(arguments.first().and_then(|floor| px(floor))),
            "repeat" => found.extend(
                arguments
                    .iter()
                    .skip(1)
                    .flat_map(|track| fixed_lengths(track)),
            ),
            _ => {}
        }
    }
    found
}

/// The pieces of a value between separators that are outside any parentheses.
fn top_level<'a>(value: &'a str, separators: &[char]) -> Vec<&'a str> {
    let mut pieces = Vec::new();
    let mut depth = 0;
    let mut start = 0;
    for (index, character) in value.char_indices() {
        match character {
            '(' => depth += 1,
            ')' => depth -= 1,
            _ if depth == 0 && separators.contains(&character) => {
                pieces.push(value[start..index].trim());
                start = index + character.len_utf8();
            }
            _ => {}
        }
    }
    pieces.push(value[start..].trim());
    pieces.retain(|piece| !piece.is_empty());
    pieces
}

#[test]
fn the_stylesheet_reader_reads_rules_media_and_lengths() {
    let mut rules = Vec::new();
    read_rules(
        ".a{width:10px;color:red}@media (min-width: 900px){.b>.c,.d{top:0}}@font-face{src:url(x)}",
        "",
        &mut rules,
    );
    assert_eq!(rules.len(), 2);
    assert_eq!(rules[0].declarations[0], ("width".into(), "10px".into()));
    assert!(rules[0].on_a_phone());
    assert_eq!(rules[1].media, "(min-width: 900px)");
    assert!(!rules[1].on_a_phone());
    let css = Css { rules };
    assert_eq!(
        css.declarations("(min-width: 900px)", ".b > .c").get("top"),
        Some("0")
    );
    assert_eq!(fixed_lengths("400px"), [400.0]);
    assert_eq!(fixed_lengths("1 1 16rem"), [256.0]);
    assert_eq!(fixed_lengths("2.75rem minmax(0, 1fr)"), [44.0]);
    assert_eq!(fixed_lengths("500px minmax(0, 1fr)"), [500.0]);
    assert_eq!(
        fixed_lengths("calc(var(--n) * 10rem) minmax(20px, 1fr)"),
        [20.0]
    );
    assert_eq!(fixed_lengths("0 0 0 3.75rem"), [60.0]);
    assert_eq!(
        fixed_lengths("repeat(auto-fit, minmax(140px, 1fr))"),
        [140.0]
    );
    assert_eq!(fixed_lengths("min(100%, 40rem)"), Vec::<f64>::new());
    assert_eq!(fixed_lengths("100%"), Vec::<f64>::new());
}
