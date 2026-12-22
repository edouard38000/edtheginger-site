//! The home page, top to bottom: the Hero (video, links, name, tagline, the one primary button), the
//! Playbook shelf (the Playbook rail), the Wheel (the newest Videos on a turning wheel), the Ed's
//! Daily band with its slot, and My Story (the Poster: lit portrait, beam lines, tool tiles,
//! captions, title; beside it the story text or the coming-soon line).
//! Built from the fixture Entries: five Videos, and two Playbooks, "Prompt Pack" (2026-01-20, no
//! cover) and "Inbox Zero" (2026-01-12, with a cover).

use std::sync::OnceLock;

use site_checks::{Page, Site, SUB_PATH_BASE_URL};

const ROOT: &str = env!("CARGO_MANIFEST_DIR");

fn site() -> &'static Site {
    static SITE: OnceLock<Site> = OnceLock::new();
    SITE.get_or_init(Site::build)
}

fn home() -> Page {
    site().page("")
}

/// The path of a file of the built site, from its address.
fn built_file(address: &str) -> &str {
    address
        .strip_prefix(&format!("{SUB_PATH_BASE_URL}/"))
        .unwrap_or_else(|| panic!("{address} is not served by the site itself"))
}

/// The text of `[extra] <key> = "..."` in the home page's front matter.
fn front_matter_text(key: &str) -> String {
    let text = std::fs::read_to_string(format!("{ROOT}/content/_index.md")).unwrap();
    let line = text
        .lines()
        .find(|line| line.trim_start().starts_with(&format!("{key} =")))
        .unwrap_or_else(|| panic!("{key} = \"...\" in content/_index.md"));
    line.split('"').nth(1).unwrap().to_owned()
}

fn template() -> String {
    std::fs::read_to_string(format!("{ROOT}/templates/index.html")).unwrap()
}

// --- Section order ------------------------------------------------------------------------------

#[test]
fn the_sections_are_hero_playbook_shelf_wheel_eds_daily_my_story() {
    let home = home();
    assert_eq!(
        home.count(
            "main > section.hero + section.shelf + section.wheel[data-slot=wheel] \
             + section.daily + section.story"
        ),
        1,
        "Hero, the Playbook shelf, the Wheel, Ed's Daily, My Story, in that order"
    );
    assert_eq!(
        home.count("main > *"),
        5,
        "nothing else in the page: {:?}",
        home.attributes("main > *", "class")
    );
}

/// Every section under the Hero opens with its number, counted as the sections come.
#[test]
fn the_section_heads_are_numbered_in_order() {
    let home = home();
    assert_eq!(
        home.texts(
            ".shelf .home-head__number, .wheel .home-head__number, .daily .daily__number, \
             .story .home-head__number"
        ),
        ["01", "02", "03", "04"]
    );
    assert_eq!(
        home.texts("main h2:not(.poster__title)"),
        [
            "Latest Playbooks",
            "Latest Videos",
            "Ed\u{2019}s Daily",
            "My Story"
        ],
        "one heading per numbered section"
    );
    assert_eq!(
        home.count(
            ".home-head__number:not([aria-hidden=true]), .daily__number:not([aria-hidden=true])"
        ),
        0,
        "the numbers are decoration: screen readers get the headings"
    );
}

#[test]
fn the_entry_cards_and_the_latest_video_are_gone() {
    let home = home();
    assert_eq!(
        home.count(".entry-points, .entry-card, .latest, .tally__count"),
        0
    );
    let css = site().file("main.css");
    for gone in [".entry-card", ".entry-points", ".latest", ".sticker-tag"] {
        assert!(!css.contains(gone), "the unused style {gone} is removed");
    }
}

// --- The Hero ----------------------------------------------------------------------------------

#[test]
fn the_hero_name_is_the_one_h1_and_real_text() {
    let home = home();
    assert_eq!(home.count("h1"), 1);
    assert_eq!(home.count("section.hero h1"), 1, "the h1 is in the Hero");
    let title = home.texts(".hero h1").join(" ");
    let words: Vec<&str> = title.split_whitespace().collect();
    assert_eq!(words.join(" ").to_uppercase(), "EDOUARD THE GINGER");
    assert_eq!(
        home.texts(".hero h1 > .hero__name"),
        ["Edouard", "the Ginger"],
        "EDOUARD over THE GINGER"
    );
    assert_eq!(home.count(".hero h1 > *"), 2, "the name and nothing else");
    assert_eq!(
        home.count(".hero svg.hero__mark[aria-hidden=true]"),
        1,
        "the brand mark is decoration"
    );
}

/// The Hero's one main action: a primary button to the newest Playbook. The fixtures' newest is
/// "Prompt Pack", a legacy PDF.
#[test]
fn the_hero_has_one_primary_button_to_the_newest_playbook() {
    let home = home();
    assert_eq!(home.count(".hero .button"), 1, "one button in the Hero");
    assert_eq!(
        home.count(".hero a.button:not(.button--secondary)"),
        1,
        "and it is the primary one"
    );
    assert_eq!(
        home.count("main .button"),
        1,
        "no other button competes with it on the page"
    );
    assert_eq!(
        home.attributes(".hero a.button", "href"),
        ["https://example.com/playbooks/prompt-pack.pdf"]
    );
    assert_eq!(home.attributes(".hero a.button", "rel"), ["external"]);
    let name = home.texts(".hero a.button").join(" ");
    let name = name.replace('\u{2192}', "");
    assert_eq!(
        name.split_whitespace().collect::<Vec<_>>().join(" "),
        "Newest Playbook: Prompt Pack (PDF)",
        "screen readers hear which Playbook it opens"
    );
}

/// A Playbook that is a page on the site is opened there, not at its legacy PDF.
#[test]
fn the_hero_button_opens_the_page_of_a_playbook_that_has_one() {
    let page = "+++\ntitle = \"Newest Page\"\ndate = 2026-03-01\n\
                description = \"Fixture: a Playbook page newer than every other.\"\n+++\n\nIts text.\n";
    let site = Site::try_build_with(&[("content/playbooks/newest-page.md", page.as_bytes())])
        .unwrap_or_else(|message| panic!("{message}"));
    let home = site.page("");
    assert_eq!(
        home.attributes(".hero a.button", "href"),
        [format!("{SUB_PATH_BASE_URL}/playbooks/newest-page/")]
    );
    assert_eq!(
        home.count(".hero a.button[rel]"),
        0,
        "a link inside the site"
    );
    assert_eq!(
        home.attributes(".rail__item:first-child a.rail__go", "href"),
        [format!("{SUB_PATH_BASE_URL}/playbooks/newest-page/")],
        "the same Playbook leads the rail"
    );
}

/// The Hero is full-bleed: the video covers the first screen under a scrim that ends in the canvas.
#[test]
fn the_hero_fills_the_first_screen_under_a_scrim() {
    let css = site().file("main.css");
    assert!(css_rule(&css, ".hero").contains("min-height:100svh"));
    assert!(css_rule(&css, ".hero__stage").contains("inset:0"));
    assert!(css_rule(&css, ".hero__poster img,.hero__video").contains("object-fit:cover"));
    let scrim = css_rule(&css, ".hero__stage::after");
    assert!(
        scrim.contains("linear-gradient(") && scrim.contains("var(--color-canvas)"),
        "{scrim}"
    );
}

#[test]
fn the_hero_tagline_is_text_held_in_the_front_matter() {
    let tagline = front_matter_text("tagline");
    assert!(!tagline.is_empty());
    assert_eq!(
        home().texts(".hero .hero__tagline"),
        std::slice::from_ref(&tagline)
    );
    assert!(
        !template().contains(&tagline),
        "the tagline is not typed in the template"
    );
}

/// The Hero's two pairs of files: (video key, poster key) in `[extra.hero]`, tall then wide.
const HERO_PAIRS: [(&str, &str); 2] = [("video", "poster"), ("wide_video", "wide_poster")];

/// The orientation each pair is for, in the same order as `HERO_PAIRS`.
const PORTRAIT: &str = "(orientation: portrait)";
const LANDSCAPE: &str = "(orientation: landscape)";

const HERO_VIDEO: &str = "section.hero video.hero__video";

#[test]
fn the_hero_video_is_muted_loops_plays_inline_and_has_a_poster() {
    let home = home();
    assert_eq!(home.count(HERO_VIDEO), 1);
    for attribute in ["autoplay", "muted", "loop", "playsinline"] {
        assert_eq!(
            home.count(&format!("{HERO_VIDEO}[{attribute}]")),
            1,
            "the Hero video has {attribute}"
        );
    }
    assert_eq!(home.attributes(HERO_VIDEO, "preload"), ["metadata"]);
    assert_eq!(
        home.count(&format!("{HERO_VIDEO} track")),
        0,
        "no captions to read"
    );
    assert_eq!(
        home.count(&format!("{HERO_VIDEO}[controls]")),
        0,
        "no controls on the Hero"
    );
    assert_eq!(
        home.count(".hero__stage > picture.hero__poster + video.hero__video"),
        1,
        "the poster is a picture under the video"
    );
    assert_eq!(
        home.count(&format!("{HERO_VIDEO}[poster]")),
        0,
        "the video has no poster of its own: it would show the tall one on wide screens too"
    );
    assert_eq!(
        home.attributes(".hero__poster img", "alt"),
        [""],
        "decorative"
    );
}

#[test]
fn the_hero_files_come_from_the_one_setting_and_are_published() {
    let home = home();
    let address = |key: &str| format!("{SUB_PATH_BASE_URL}/{}", front_matter_text(key));
    assert_eq!(
        home.attributes(&format!("{HERO_VIDEO} source"), "src"),
        [address("video"), address("wide_video")],
        "the tall video, then the wide one"
    );
    assert_eq!(
        home.attributes(".hero__poster source", "srcset"),
        [address("wide_poster")],
        "the wide poster for landscape screens"
    );
    assert_eq!(
        home.attributes(".hero__poster img", "src"),
        [address("poster")],
        "the tall poster otherwise"
    );
    let template = template();
    for (video, poster) in HERO_PAIRS {
        for file in [front_matter_text(video), front_matter_text(poster)] {
            assert!(site().has_file(&file), "{file} is published");
            assert!(
                !template.contains(file.as_str()),
                "{file} is not typed in the template: swapping the Hero needs no template change"
            );
        }
    }
}

/// One video per page view: each source matches one orientation only, so exactly one matches.
/// Both name "no reduce motion", so with "reduce motion" none matches, the video stays empty
/// and the poster under it shows, with or without JavaScript. The tall one comes first: a
/// browser that ignores `media` on a source plays it, and most visitors are on phones.
#[test]
fn each_screen_downloads_one_hero_video_and_reduce_motion_plays_none() {
    let home = home();
    assert_eq!(
        home.attributes(&format!("{HERO_VIDEO} source"), "media"),
        [
            format!("{PORTRAIT} and (prefers-reduced-motion: no-preference)"),
            format!("{LANDSCAPE} and (prefers-reduced-motion: no-preference)"),
        ]
    );
    assert_eq!(
        home.attributes(&format!("{HERO_VIDEO} source"), "type"),
        ["video/mp4", "video/mp4"]
    );
    assert_eq!(
        home.attributes(".hero__poster source", "media"),
        [LANDSCAPE],
        "the poster follows the same split"
    );
    let css = site().file("main.css");
    let reduce = css
        .match_indices("@media (prefers-reduced-motion: reduce)")
        .map(|(at, _)| &css[at..at + css[at..].find('}').unwrap()])
        .find(|rule| rule.contains(".hero__video"))
        .expect("with reduce motion the empty video is taken out, so the poster shows");
    assert!(reduce.replace(' ', "").contains("display:none"), "{reduce}");
}

#[test]
fn the_hero_videos_are_under_one_and_a_half_megabytes_and_the_posters_are_light() {
    let size = |key: &str| {
        std::fs::metadata(format!("{ROOT}/static/{}", front_matter_text(key)))
            .unwrap()
            .len()
    };
    for (video, poster) in HERO_PAIRS {
        let bytes = size(video);
        assert!(bytes < 1_500_000, "the Hero {video} is {bytes} bytes");
        let bytes = size(poster);
        assert!(bytes < 100_000, "the Hero {poster} is {bytes} bytes");
    }
}

#[test]
fn the_hero_videos_have_no_audio_track_and_start_fast() {
    for (video, _) in HERO_PAIRS {
        let bytes = std::fs::read(format!("{ROOT}/static/{}", front_matter_text(video))).unwrap();
        let find = |tag: &[u8]| bytes.windows(4).position(|window| window == tag);
        let moov = find(b"moov").expect("an MP4 with a moov box");
        let mdat = find(b"mdat").expect("an MP4 with an mdat box");
        assert!(
            moov < mdat,
            "{video}: fast-start, the index comes before the media"
        );
        assert!(find(b"vide").is_some(), "{video}: a video track");
        assert!(find(b"soun").is_none(), "{video}: no audio track");
        assert!(find(b"avc1").is_some(), "{video}: H.264");
    }
}

/// The tall pair is 9:16 and the wide pair 16:9, read from the posters (each its video's first
/// frame).
#[test]
fn the_tall_hero_is_nine_by_sixteen_and_the_wide_one_sixteen_by_nine() {
    let home = home();
    let size = |selector: &str| {
        let width: u32 = home.attributes(selector, "width")[0].parse().unwrap();
        let height: u32 = home.attributes(selector, "height")[0].parse().unwrap();
        (width, height)
    };
    let (width, height) = size(".hero__poster img");
    assert_eq!(width * 16, height * 9, "tall poster {width} x {height}");
    let (width, height) = size(".hero__poster source");
    assert_eq!(width * 9, height * 16, "wide poster {width} x {height}");
}

/// The Hero video pauses out of view and when the tab is hidden, and picks its file again when
/// the screen turns: static/js/hero.js, loaded with `defer`.
#[test]
fn the_hero_script_pauses_the_video_out_of_view() {
    let site = site();
    assert!(site.has_file("js/hero.js"), "the script is published");
    assert!(
        site.file("index.html")
            .contains(&format!("<script src=\"{SUB_PATH_BASE_URL}/js/hero.js?h=")),
        "the home page loads the script"
    );
    let scripts = home().attributes("script[src*='/js/hero.js'][defer]", "src");
    assert_eq!(scripts.len(), 1, "loaded once, with defer");
    let script = std::fs::read_to_string(format!("{ROOT}/static/js/hero.js")).unwrap();
    for needed in [
        "IntersectionObserver",
        "visibilitychange",
        "(prefers-reduced-motion: reduce)",
        LANDSCAPE,
        "video.load()",
    ] {
        assert!(script.contains(needed), "hero.js uses {needed}");
    }
}

/// Each orientation preloads its own poster only.
#[test]
fn the_hero_poster_is_fetched_first() {
    let site = site();
    let page = site.file("index.html");
    for (key, media) in [("poster", PORTRAIT), ("wide_poster", LANDSCAPE)] {
        let poster = format!("{SUB_PATH_BASE_URL}/{}", front_matter_text(key));
        let preload = format!(
            "<link rel=\"preload\" as=\"image\" href=\"{poster}\" media=\"{media}\" fetchpriority=\"high\">"
        );
        assert!(
            page.contains(&preload),
            "the Hero {key} is preloaded for {media}"
        );
    }
    assert_eq!(
        home().count("img[fetchpriority=high]:not(.hero__poster img)"),
        0,
        "no other image competes with it"
    );
}

#[test]
fn the_hero_links_go_to_the_three_other_pages() {
    let home = home();
    assert_eq!(home.count(".hero nav.hero__links[aria-label]"), 1);
    assert_eq!(
        home.texts(".hero__links a"),
        ["Real or BS", "Playbooks", "Videos"]
    );
    assert_eq!(
        home.attributes(".hero__links a", "href"),
        ["real-or-bs/", "playbooks/", "videos/"].map(|path| format!("{SUB_PATH_BASE_URL}/{path}"))
    );
}

// --- The slots ---------------------------------------------------------------------------------

/// Ed's Daily is one band in the accent colour, the only one on the page, and still a slot.
#[test]
fn eds_daily_is_one_orange_band_named_by_its_heading() {
    let home = home();
    let label = home.attributes("main > section.daily", "aria-labelledby");
    assert_eq!(label.len(), 1, "the band is labelled");
    assert_eq!(
        home.texts(&format!("section.daily h2#{}", label[0])),
        ["Ed\u{2019}s Daily"]
    );
    assert_eq!(
        home.count("section.daily .home-slot[data-slot=eds-daily]"),
        1,
        "the signup's slot is inside the band"
    );
    let css = site().file("main.css");
    assert!(css_rule(&css, ".daily").contains("background:var(--color-orange)"));
}

#[test]
fn the_eds_daily_slot_is_empty_for_now() {
    let home = home();
    let selector = ".home-slot[data-slot=eds-daily]";
    assert_eq!(home.count(selector), 1, "the Ed's Daily slot");
    assert_eq!(
        home.count(&format!("{selector} *")),
        0,
        "the Ed's Daily slot is empty"
    );
}

// --- The Wheel ---------------------------------------------------------------------------------
// The fixtures hold five Videos; newest first: Voice Clone (Instagram only), Repo Radar (both
// links), Inbox Zero (TikTok only), First Hackathon (no link yet), Robot Barista (both links).
// Only the three with an Instagram link are on the Wheel.

const WHEEL_LIST: &str = "section.wheel .wheel__ring > ul.wheel__list > li.wheel__slot";
const WHEEL_REPEATS: &str = "section.wheel .wheel__ring > .wheel__repeats > .wheel__slot";

/// The names a screen reader hears for the cards of the Wheel's list, in order.
fn wheel_names(home: &Page) -> Vec<String> {
    let names = home.attributes(&format!("{WHEEL_LIST} > a.wheel__card"), "aria-label");
    assert_eq!(names.len(), home.count(WHEEL_LIST), "every card is a link");
    names
}

#[test]
fn the_wheel_is_named_by_its_heading() {
    let home = home();
    let label = home.attributes("section.wheel", "aria-labelledby");
    assert_eq!(label.len(), 1, "the Wheel is labelled");
    assert_eq!(
        home.texts(&format!("section.wheel h2#{}", label[0])),
        ["Latest Videos"]
    );
    assert_eq!(home.count("section.wheel .wheel__tagline"), 1);
}

#[test]
fn the_wheel_lists_the_videos_with_an_instagram_link_newest_first() {
    let home = home();
    assert_eq!(
        wheel_names(&home),
        [
            "Watch Voice Clone on Instagram",
            "Watch Repo Radar on Instagram",
            "Watch Robot Barista on Instagram",
        ],
        "one list item per Video with an Instagram link, newest first"
    );
    assert_eq!(
        home.attributes(&format!("{WHEEL_LIST} a.wheel__card"), "href"),
        [
            "https://www.instagram.com/reel/FIXTURE0003/",
            "https://www.instagram.com/reel/FIXTURE0004/",
            "https://www.instagram.com/reel/FIXTURE0001/",
        ],
        "each card opens the Video on Instagram, even when it also has a TikTok link"
    );
    assert_eq!(
        home.count("section.wheel span.wheel__card"),
        0,
        "no card without a link"
    );
}

#[test]
fn no_wheel_card_links_to_tiktok() {
    let home = home();
    let links = home.attributes("section.wheel a", "href");
    assert_eq!(links.len(), 16);
    for link in links {
        assert!(
            link.starts_with("https://www.instagram.com/"),
            "{link} is not an Instagram link"
        );
    }
    assert!(!home.texts("section.wheel").concat().contains("TikTok"));
}

#[test]
fn videos_without_an_instagram_link_stay_on_the_videos_page() {
    let names = wheel_names(&home()).concat();
    let videos = site().file("videos/index.html");
    for title in ["Inbox Zero", "First Hackathon"] {
        assert!(!names.contains(title), "{title} is left off the Wheel");
        assert!(
            videos.contains(title),
            "{title} is still on the Videos page"
        );
    }
}

/// A Video Entry dated `2026-02-<day>`, with a TikTok link, an Instagram link when `instagram`,
/// and the fixture Clip.
fn video_entry(day: u32, instagram: bool) -> String {
    let instagram = if instagram {
        format!("instagram = \"https://www.instagram.com/reel/NEW{day:02}/\"\n")
    } else {
        String::new()
    };
    format!(
        "+++\ntitle = \"New {day:02}\"\ndate = 2026-02-{day:02}\n\
         description = \"Fixture: one more Video.\"\n\n[extra]\nformat = \"Talking head\"\n\
         cover = \"covers/fixture-cover.png\"\n\
         tiktok = \"https://www.tiktok.com/@fixture/video/20000000000000000{day:02}\"\n\
         {instagram}clip = \"clips/fixture-clip.mp4\"\nstill = \"clips/fixture-clip.webp\"\n+++\n"
    )
}

#[test]
fn the_wheel_shows_the_eight_newest_videos_with_an_instagram_link() {
    // Seven more Videos, six with an Instagram link; the newest has none.
    let entries: Vec<(String, String)> = (1..=7)
        .map(|day| {
            (
                format!("content/videos/new-{day:02}.md"),
                video_entry(day, day != 7),
            )
        })
        .collect();
    let files: Vec<(&str, &[u8])> = entries
        .iter()
        .map(|(path, text)| (path.as_str(), text.as_bytes()))
        .collect();
    let site = Site::try_build_with(&files).unwrap_or_else(|message| panic!("{message}"));
    let home = site.page("");
    assert_eq!(
        wheel_names(&home),
        [
            "Watch New 06 on Instagram",
            "Watch New 05 on Instagram",
            "Watch New 04 on Instagram",
            "Watch New 03 on Instagram",
            "Watch New 02 on Instagram",
            "Watch New 01 on Instagram",
            "Watch Voice Clone on Instagram",
            "Watch Repo Radar on Instagram",
        ],
        "nine Videos with an Instagram link, the eight newest on the Wheel, newest first; \
         New 07 has no Instagram link and is left off"
    );
    assert_eq!(
        home.attributes(&format!("{WHEEL_LIST} a.wheel__card"), "href")[0],
        "https://www.instagram.com/reel/NEW06/"
    );
    // Sixteen slots: the eight, then the same eight again, hidden.
    assert_eq!(home.count(WHEEL_REPEATS), 8);
    assert_eq!(
        home.attributes(&format!("{WHEEL_REPEATS} a.wheel__card"), "href"),
        home.attributes(&format!("{WHEEL_LIST} a.wheel__card"), "href"),
        "the repeats are the same Videos in the same order"
    );
}

#[test]
fn a_site_with_no_instagram_link_has_no_wheel() {
    let site = Site::try_build_changed(
        &[
            "content/videos/real-or-bs-01-robot-barista.md",
            "content/videos/real-or-bs-03-voice-clone.md",
            "content/videos/github-tools-repo-radar.md",
        ],
        &[],
    )
    .unwrap_or_else(|message| panic!("{message}"));
    let home = site.page("");
    assert_eq!(home.count("section.wheel"), 0, "no Wheel");
    assert_eq!(home.count("section.hero + section.shelf"), 1);
    assert!(
        site.file("videos/index.html").contains("Inbox Zero"),
        "the Videos are still on the Videos page"
    );
}

#[test]
fn the_rim_is_filled_by_repeats_hidden_from_screen_readers_and_the_keyboard() {
    let home = home();
    assert_eq!(home.count(WHEEL_LIST), 3);
    assert_eq!(home.count(WHEEL_REPEATS), 13, "sixteen slots round the rim");
    assert_eq!(
        home.attributes(".wheel__slot", "style"),
        (0..16)
            .map(|slot| format!("--slot: {slot}"))
            .collect::<Vec<_>>(),
        "each slot knows its place on the rim"
    );
    assert_eq!(
        home.count(".wheel__ring > .wheel__repeats[aria-hidden=true]"),
        1
    );
    let repeat_links = format!("{WHEEL_REPEATS} a");
    assert!(home.count(&repeat_links) > 0);
    assert_eq!(
        home.count(&format!("{repeat_links}[tabindex='-1']")),
        home.count(&repeat_links),
        "no repeated card takes the keyboard focus"
    );
    assert_eq!(home.count(&format!("{WHEEL_REPEATS} [aria-label]")), 0);
    assert_eq!(
        home.count(&format!("{WHEEL_REPEATS} .playbooks__sr-only")),
        0
    );
}

fn wheel_script() -> String {
    std::fs::read_to_string(format!("{ROOT}/static/js/wheel.js")).unwrap()
}

/// The body of the first rule of `css` that starts with `selector{`.
fn css_rule<'a>(css: &'a str, selector: &str) -> &'a str {
    css.split(&format!("{selector}{{"))
        .nth(1)
        .unwrap_or_else(|| panic!("a rule for {selector}"))
        .split('}')
        .next()
        .unwrap()
}

#[test]
fn the_ring_is_the_one_element_that_turns() {
    let home = home();
    assert_eq!(home.count("section.wheel .wheel__ring"), 1);
    assert_eq!(
        home.count(".wheel__ring .wheel__slot"),
        16,
        "every card turns with the ring"
    );
    let css = site().file("main.css");
    assert!(
        !css.contains("@keyframes wheel-turn"),
        "the script turns the ring, not a CSS animation"
    );
    assert_eq!(
        css_rule(&css, ".wheel--ready .wheel__ring"),
        "will-change:transform"
    );
    let script = wheel_script();
    assert!(script.contains("requestAnimationFrame(frame)"));
    assert!(
        script.contains("ring.style.transform = \"rotate(\""),
        "the script sets the ring's transform, and nothing else moves"
    );
    for layout_read in [
        "getBoundingClientRect",
        "offsetWidth",
        "offsetLeft",
        "scrollLeft",
    ] {
        assert!(
            !script.contains(layout_read),
            "the script never measures the page ({layout_read})"
        );
    }
}

/// Previous, pause and next: real buttons, named for screen readers, at least 44 px, hidden until
/// the script shows them.
#[test]
fn the_wheel_has_previous_pause_and_next_buttons() {
    let home = home();
    let buttons = "section.wheel > .wheel__controls > button.wheel__button[type=button]";
    assert_eq!(
        home.texts(&format!("{buttons} .playbooks__sr-only")),
        ["Previous video", "Pause the videos", "Next video"]
    );
    assert_eq!(home.count(&format!("{buttons}[hidden]")), 3);
    assert_eq!(
        home.attributes(&format!("{buttons}.wheel__step"), "data-step"),
        ["-1", "1"]
    );
    assert_eq!(home.count(&format!("{buttons}.wheel__toggle")), 1);
    assert_eq!(
        home.count(&format!("{buttons} [aria-hidden=true]")),
        3,
        "the icons are not read out"
    );
    let css = site().file("main.css");
    let button = css_rule(&css, ".wheel__button");
    assert!(
        button.contains("width:44px;height:44px"),
        "big enough to tap: {button}"
    );
    assert_eq!(css_rule(&css, ".wheel__button[hidden]"), "display:none");
}

/// A sideways drag turns the Wheel; a vertical swipe still scrolls the page and pinch zoom works.
#[test]
fn only_a_sideways_drag_turns_the_wheel() {
    let css = site().file("main.css");
    let stage = css_rule(&css, ".wheel--ready .wheel__stage");
    assert!(
        stage.starts_with("touch-action:pan-y pinch-zoom;"),
        "{stage}"
    );
    let base = css_rule(&css, ".wheel__stage");
    assert!(
        !base.contains("touch-action"),
        "only with the script: {base}"
    );
    let script = wheel_script();
    assert!(
        script.contains("\"pointerdown\""),
        "Pointer Events for touch and mouse"
    );
    assert!(
        script.contains("\"wheel\""),
        "wheel events for touchpad swipes"
    );
    assert!(script.contains("Math.abs(dx) <= Math.abs(dy)"));
}

/// The card under the mouse or the keyboard focus lifts, upright; on touch screens the top card does.
#[test]
fn a_card_lifts_on_hover_and_focus_and_the_top_card_on_touch_screens() {
    let css = site().file("main.css");
    assert!(css.contains(
        ".wheel__slot.is-lifted .wheel__card{box-shadow:0 22px 40px var(--wheel-shade),\
         0 6px 12px var(--wheel-shade-soft);transform:translateY(-14px) rotate(var(--upright, 0deg)) \
         scale(1.08)}"
    ));
    assert!(
        css_rule(&css, ".wheel__card")
            .contains("transition:transform var(--motion-move) var(--motion-spring)"),
        "on the site's own spring"
    );
    let touch = css
        .split("@media (hover: none){")
        .nth(1)
        .expect("a block for touch screens");
    assert!(touch.starts_with(".wheel__slot.is-top{z-index:1}.wheel__slot.is-top .wheel__card{"));
}

#[test]
fn no_clip_is_loaded_by_the_page_itself() {
    let home = home();
    let clips = "section.wheel video.wheel__clip";
    assert_eq!(home.count(clips), 16, "a Clip per card");
    assert_eq!(
        home.count(&format!("{clips}[src]")),
        0,
        "no Clip address in src"
    );
    assert_eq!(home.count(&format!("{clips} source")), 0);
    assert_eq!(
        home.count(&format!("{clips}[poster]")),
        0,
        "the still is the image under it"
    );
    for attribute in ["muted", "playsinline", "loop", "data-src"] {
        assert_eq!(
            home.count(&format!("{clips}[{attribute}]")),
            16,
            "every Clip has {attribute}"
        );
    }
    assert_eq!(home.count(&format!("{clips}[preload=none]")), 16);
    assert_eq!(home.count(&format!("{clips}[autoplay]")), 0);
    assert_eq!(home.count(&format!("{clips}[aria-hidden=true]")), 16);
    for address in home.attributes(clips, "data-src") {
        let file = built_file(&address);
        assert_eq!(file, "clips/fixture-clip.mp4");
        assert!(site().has_file(file), "{file} is published");
    }
}

/// Without JavaScript the cards are stills that still link out: each card holds its still, the
/// Wheel only turns once the script adds `.wheel--ready`, and the buttons stay hidden.
#[test]
fn without_javascript_the_wheel_holds_still_with_stills_that_link_out() {
    let home = home();
    let stills = "section.wheel img.wheel__still";
    assert_eq!(home.count(stills), 16, "a still per card");
    assert_eq!(
        home.count(&format!("{stills}[alt='']")),
        16,
        "named by the card"
    );
    assert_eq!(home.count(&format!("{stills}[loading=lazy]")), 16);
    for address in home.attributes(stills, "src") {
        let file = built_file(&address);
        assert!(site().has_file(file), "{file} is published");
    }
    assert_eq!(home.count("section.wheel.wheel--ready"), 0);
    assert!(!template().contains("wheel--ready"));
    let css = site().file("main.css");
    let base_rule = css_rule(&css, ".wheel__ring");
    assert!(
        !base_rule.contains("animation") && !base_rule.contains("transform"),
        "the ring does not turn on its own: {base_rule}"
    );
    assert_eq!(
        home.count("section.wheel .wheel__controls button[hidden]"),
        3,
        "no button without the script"
    );
    assert_eq!(
        home.count("section.wheel button.wheel__toggle[aria-pressed=false]"),
        1
    );
    assert!(site().has_file("js/wheel.js"), "the script is published");
    assert!(
        site().file("index.html").contains("/js/wheel.js?h="),
        "the page loads the script"
    );
}

#[test]
fn with_reduce_motion_the_wheel_holds_still_and_no_clip_plays() {
    let css = site().file("main.css");
    let reduce = css
        .split("@media (prefers-reduced-motion: reduce){")
        .find(|block| block.starts_with(".wheel__card"))
        .expect("a reduce-motion block for the Wheel");
    assert!(
        reduce.starts_with(".wheel__card{transition:none}"),
        "a card lifts without motion: {reduce}"
    );
    assert!(
        reduce.contains(".wheel__clip{display:none}"),
        "no Clip shows"
    );
    let script = wheel_script();
    assert!(
        script.contains("(prefers-reduced-motion: reduce)"),
        "the script neither turns the Wheel nor plays a Clip with reduce motion"
    );
}

/// The buttons sit outside the one list a screen reader gets, and outside the hidden repeats.
#[test]
fn the_cards_list_is_still_the_only_list_for_assistive_tech() {
    let home = home();
    assert_eq!(home.count("section.wheel ul"), 1);
    assert_eq!(home.count("section.wheel [aria-hidden=true] button"), 0);
    assert_eq!(home.count("section.wheel .wheel__ring button"), 0);
}

// --- My Story ----------------------------------------------------------------------------------

#[test]
fn my_story_is_named_by_its_visible_heading() {
    let home = home();
    let label = home.attributes("section.story", "aria-labelledby");
    assert_eq!(label.len(), 1, "My Story is labelled by its heading");
    assert_eq!(home.count("section.story[aria-label]"), 0);
    assert_eq!(
        home.texts(&format!("section.story > .story__header h2#{}", label[0])),
        ["My Story"]
    );
}

#[test]
fn my_story_opens_with_the_poster_then_the_coming_soon_line() {
    let home = home();
    assert_eq!(
        home.count("section.story > .story__header + .poster + .story__text"),
        1,
        "the heading, the Poster, then the story text"
    );
    assert_eq!(
        home.count("section.story > .story__header .home-head__number"),
        1,
        "a numbered head"
    );
    let title = home.texts(".story .poster h2.poster__title").join(" ");
    let words: Vec<&str> = title.split_whitespace().collect();
    assert_eq!(words.join(" ").to_uppercase(), "EDOUARD THE GINGER");
    let coming_soon = front_matter_text("story_coming_soon");
    assert_eq!(
        home.texts(".story__text .story__coming-soon"),
        std::slice::from_ref(&coming_soon)
    );
    assert!(
        !template().contains(&coming_soon),
        "the coming-soon line is not typed in the template"
    );
}

#[test]
fn my_story_shows_the_story_once_it_is_written() {
    let index = std::fs::read_to_string(format!("{ROOT}/content/_index.md")).unwrap();
    let with_story = format!("{index}\nI grew up somewhere. *Fixture story.*\n");
    let site = Site::try_build_with(&[("content/_index.md", with_story.as_bytes())])
        .unwrap_or_else(|message| panic!("{message}"));
    let home = site.page("");
    assert_eq!(home.count(".story__coming-soon"), 0, "no coming-soon line");
    assert_eq!(
        home.texts(".story__text p"),
        ["I grew up somewhere. Fixture story."]
    );
    assert_eq!(home.count(".story__text em"), 1, "the story is Markdown");
}

/// On wide screens the Poster and the story sit side by side; the story's first paragraph is the
/// statement, set large.
#[test]
fn on_wide_screens_the_poster_sits_beside_the_statement() {
    let css = site().file("main.css");
    let wide = css
        .split("@media (min-width: 64rem){")
        .nth(1)
        .expect("a block for wide screens");
    assert!(
        css_rule(wide, ".story").contains("grid-template-columns:1fr 1fr"),
        "two columns"
    );
    let statement = css_rule(&css, ".story__text>:first-child");
    assert!(
        statement.contains("font-size:var(--text-head)"),
        "{statement}"
    );
}

#[test]
fn the_poster_shows_the_lit_portrait_resized_with_alt_text() {
    let home = home();
    let portraits = home.attributes(".poster img.poster__portrait[alt]:not([alt=''])", "src");
    assert_eq!(portraits.len(), 1, "one portrait on the Poster");
    let file = built_file(&portraits[0]);
    assert!(
        file.starts_with("processed_images/"),
        "the portrait is resized at build time, not the original: {file}"
    );
    assert!(site().has_file(file), "{file} is in the built site");
    let size = std::fs::metadata(site().output().join(file)).unwrap().len();
    assert!(size < 150_000, "the portrait served first is {size} bytes");
    assert_eq!(
        home.count(".poster__photo, .poster__frame, .poster__tape"),
        0,
        "the taped photo frame is gone from the Poster"
    );
}

/// The number values of one table of the home page's front matter, e.g. `[extra.beam]`.
fn front_matter_numbers(table: &str) -> Vec<(String, f64)> {
    let root = env!("CARGO_MANIFEST_DIR");
    let text = std::fs::read_to_string(format!("{root}/content/_index.md")).unwrap();
    numbers_after(&text, &format!("[{table}]"))
}

/// `key = number` lines after `header` (or from the start when it is empty), up to the next table.
fn numbers_after(text: &str, header: &str) -> Vec<(String, f64)> {
    let mut lines = text.lines();
    if !header.is_empty() {
        lines
            .by_ref()
            .find(|line| line.trim() == header)
            .unwrap_or_else(|| panic!("{header} is in the file"));
    }
    lines
        .map(|line| line.split('#').next().unwrap().trim())
        .take_while(|line| !line.starts_with('['))
        .filter_map(|line| line.split_once('='))
        .filter_map(|(key, value)| Some((key.trim().to_owned(), value.trim().parse().ok()?)))
        .collect()
}

fn number(values: &[(String, f64)], key: &str) -> f64 {
    values
        .iter()
        .find(|(k, _)| k == key)
        .unwrap_or_else(|| panic!("{key} is set"))
        .1
}

/// The width and height of a WebP file: lossy (VP8), lossless (VP8L) or extended (VP8X).
fn webp_size(bytes: &[u8]) -> (f64, f64) {
    assert_eq!(&bytes[0..4], b"RIFF");
    assert_eq!(&bytes[8..12], b"WEBP");
    let u16le = |at: usize| u32::from(bytes[at]) | u32::from(bytes[at + 1]) << 8;
    let u24 = |at: usize| u16le(at) | u32::from(bytes[at + 2]) << 16;
    match &bytes[12..16] {
        b"VP8X" => (f64::from(u24(24) + 1), f64::from(u24(27) + 1)),
        b"VP8 " => (f64::from(u16le(26) & 0x3fff), f64::from(u16le(28) & 0x3fff)),
        b"VP8L" => {
            let bits = u32::from_le_bytes([bytes[21], bytes[22], bytes[23], bytes[24]]);
            (
                f64::from((bits & 0x3fff) + 1),
                f64::from(((bits >> 14) & 0x3fff) + 1),
            )
        }
        other => panic!("unknown WebP chunk {other:?}"),
    }
}

/// The portrait the Poster shows: `portrait` in the home page's front matter, a path under static/.
fn portrait_file() -> String {
    let root = env!("CARGO_MANIFEST_DIR");
    let text = std::fs::read_to_string(format!("{root}/content/_index.md")).unwrap();
    let line = text
        .lines()
        .find(|line| line.trim_start().starts_with("portrait ="))
        .expect("portrait = \"...\" in content/_index.md");
    line.split('"').nth(1).unwrap().to_owned()
}

fn attribute_numbers(home: &Page, selector: &str, attribute: &str) -> Vec<f64> {
    home.attributes(selector, attribute)
        .iter()
        .map(|value| {
            value
                .parse()
                .unwrap_or_else(|_| panic!("{value} is a number"))
        })
        .collect()
}

fn assert_close(found: &[f64], expected: &[f64], what: &str) {
    assert_eq!(found.len(), expected.len(), "{what}");
    for (f, e) in found.iter().zip(expected) {
        assert!(
            (f - e).abs() < 0.01,
            "{what}: {found:?} is not {expected:?}"
        );
    }
}

/// The lines are the edges of the light: the template draws them from `[extra.beam]`, measured
/// in the pixels of the portrait the Poster shows, so they sit on the light at every width.
#[test]
fn the_lines_are_the_edges_of_the_light_on_the_portrait() {
    let root = env!("CARGO_MANIFEST_DIR");
    let beam = front_matter_numbers("extra.beam");
    let (x, y, slope, width) = (
        number(&beam, "x"),
        number(&beam, "y"),
        number(&beam, "slope"),
        number(&beam, "width"),
    );
    let image = std::fs::read(format!("{root}/static/{}", portrait_file())).unwrap();
    let (w, h) = webp_size(&image);

    let home = home();
    assert_eq!(
        home.attributes(".poster__lines", "viewBox"),
        [format!("{} 0 {} {}", -2.0 * w, 5.0 * w, h)],
        "the lines are drawn in the portrait's pixels"
    );
    let (left, right) = (-2.0 * w, 3.0 * w);
    let edge = |offset: f64, at: f64| y + offset + slope * (at - x);
    let beam_lines = ".poster__lines line.poster__line--beam";
    assert_close(
        &attribute_numbers(&home, beam_lines, "y1"),
        &[edge(-width / 2.0, left), edge(width / 2.0, left)],
        "where the beam's edges start",
    );
    assert_close(
        &attribute_numbers(&home, beam_lines, "y2"),
        &[edge(-width / 2.0, right), edge(width / 2.0, right)],
        "where the beam's edges end",
    );
    assert_eq!(
        home.count(".poster__lines line"),
        2,
        "two lines, the edges of the light"
    );
    let stage = home.attributes(".poster", "style").join("");
    assert!(
        stage.contains(&format!("--face-x: {}", x / w)),
        "the face is placed from the beam: {stage}"
    );
}

/// The scripted light is only ever the portrait itself: with the AI relight in use, the page adds
/// no light of its own and does not publish the scripted image. With the scripted portrait in use,
/// it must have been lit with the current beam: run `scripts/light-portrait` after any change.
#[test]
fn the_scripted_light_is_used_only_with_the_scripted_portrait() {
    let root = env!("CARGO_MANIFEST_DIR");
    let scripted = "home/portrait-lit.webp";
    if portrait_file() != scripted {
        assert!(!site().has_file(scripted), "{scripted} is not published");
        assert_eq!(
            home().count(".poster__beam"),
            0,
            "no light added on the page"
        );
        return;
    }
    let used =
        std::fs::read_to_string(format!("{root}/scripts/light-portrait/beam-used.toml")).unwrap();
    let used = numbers_after(&used, "");
    let beam = front_matter_numbers("extra.beam");
    for key in ["x", "y", "slope", "width", "soft"] {
        assert_eq!(
            number(&used, key),
            number(&beam, key),
            "{key}: the portrait was lit with another beam; run scripts/light-portrait"
        );
    }
    let published = std::fs::metadata(format!("{root}/static/{scripted}"))
        .unwrap()
        .len();
    assert_eq!(
        number(&used, "image_bytes"),
        published as f64,
        "static/{scripted} is not the file scripts/light-portrait wrote"
    );
}

/// `decoding="async"` on the portrait let Chromium paint the Poster without it and add it in a
/// later raster; with the software renderer that raster could be missed and the Poster showed no
/// face (PR #20 review). The portrait must decode with the page.
#[test]
fn the_portrait_is_not_decoded_asynchronously() {
    let home = home();
    assert_eq!(home.count("img.poster__portrait"), 1);
    assert_eq!(home.count("img.poster__portrait[decoding=async]"), 0);
    assert_eq!(home.count("img.poster__portrait[loading=lazy]"), 0);
}

#[test]
fn the_poster_captions_come_from_the_home_page_front_matter() {
    let root = env!("CARGO_MANIFEST_DIR");
    let front_matter = std::fs::read_to_string(format!("{root}/content/_index.md")).unwrap();
    let template = std::fs::read_to_string(format!("{root}/templates/index.html")).unwrap();
    let captions = home().texts(".poster__caption");
    assert_eq!(captions.len(), 3, "three captions on the Poster");
    for caption in captions {
        assert!(!caption.is_empty());
        assert!(
            front_matter.contains(&format!("\"{caption}\"")),
            "{caption:?} is held in content/_index.md"
        );
        assert!(
            !template.contains(&caption),
            "{caption:?} is not typed in the template"
        );
    }
}

#[test]
fn the_poster_keeps_its_corner_mark_and_thin_lines() {
    let home = home();
    // The fixtures hold five Videos.
    assert_eq!(home.texts(".poster__mark-number"), ["05"]);
    assert_eq!(home.count(".poster svg.poster__lines line"), 2);
}

/// The tools of the one list in `content/_index.md`, as (name, logo file) pairs, in order.
fn listed_tools() -> Vec<(String, String)> {
    let root = env!("CARGO_MANIFEST_DIR");
    let front_matter = std::fs::read_to_string(format!("{root}/content/_index.md")).unwrap();
    let value = |line: &str| line.split('"').nth(1).unwrap().to_owned();
    let mut tools = Vec::new();
    let mut lines = front_matter.lines();
    while let Some(line) = lines.next() {
        if line.trim() == "[[extra.tools]]" {
            let name = value(lines.next().expect("a tool has a name"));
            let logo = value(lines.next().expect("a tool has a logo"));
            tools.push((name, logo));
        }
    }
    tools
}

#[test]
fn the_tool_tiles_come_from_the_one_list_and_each_has_a_name() {
    let home = home();
    let tools = listed_tools();
    assert!(tools.len() >= 8, "at least the 8 tools a phone shows");

    let names: Vec<String> = tools.iter().map(|(name, _)| name.clone()).collect();
    assert_eq!(
        home.texts(".poster__tools .tool .tool__name"),
        names,
        "one tile per listed tool, in the list's order, each with its name"
    );
    assert_eq!(home.count(".poster__tools .tool"), tools.len());
    assert_eq!(
        home.count(".poster__tools[aria-label]"),
        1,
        "the group of tiles is named"
    );

    let logos = home.attributes(".poster__tools .tool img", "src");
    assert_eq!(logos.len(), tools.len(), "one logo per tile");
    for (address, (name, logo)) in logos.iter().zip(&tools) {
        let file = built_file(address);
        assert_eq!(file, format!("home/logos/{logo}"), "the logo of {name}");
        assert!(site().has_file(file), "{file} is in the built site");
        assert!(
            site().file(file).contains("<svg") && !site().file(file).contains("<script"),
            "{file} is a plain SVG"
        );
    }

    let template = std::fs::read_to_string(format!(
        "{}/templates/index.html",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap();
    for name in &names {
        assert!(
            !template.contains(name.as_str()),
            "{name} is not typed in the template"
        );
    }
}

#[test]
fn the_tool_tiles_are_not_links() {
    assert_eq!(home().count(".poster__tools a"), 0);
}

#[test]
fn the_home_page_links_to_the_three_other_pages() {
    let hrefs = home().attributes("main a", "href");
    for path in ["real-or-bs/", "playbooks/", "videos/"] {
        let expected = format!("{SUB_PATH_BASE_URL}/{path}");
        assert!(hrefs.contains(&expected), "home links to {expected}");
    }
}

/// Every image a visitor gets on the home page, by what it is. None is a crayon sticker but the
/// CLICK HERE arrow under the Hero's button.
const HOME_IMAGES: &str = ".hero__poster img, img.wheel__still, img.rail__cover, \
                           img.poster__portrait, .tool__tile img, .hero__click img";

#[test]
fn the_only_sticker_on_the_home_page_is_the_click_here_arrow() {
    let home = home();
    assert_eq!(
        home.count("main img"),
        home.count(HOME_IMAGES),
        "an image that is none of: the Hero poster, a Wheel still, a rail cover, the portrait, \
         a tool logo, the CLICK HERE arrow"
    );
    assert_eq!(home.count("main img.sticker"), 1, "one sticker");
    let arrow = home.attributes(
        ".hero .button + .hero__click[aria-hidden=true] > img.sticker[alt='']",
        "src",
    );
    assert_eq!(arrow.len(), 1, "it is the arrow under the Hero's button");
    assert_eq!(home.texts(".hero__click"), ["CLICK HERE"]);
    let file = built_file(&arrow[0]);
    assert!(file.starts_with("processed_images/"), "resized: {file}");
    assert!(site().has_file(file), "{file} is in the built site");

    // The arrow is the one sticker file the page is built from.
    let template = template();
    let stickers: Vec<&str> = template
        .split('"')
        .filter(|text| text.ends_with(".png"))
        .collect();
    assert_eq!(stickers, ["playbooks/stickers/arrow-click-left.png"]);
    assert_eq!(
        home.count(".playbook-card__tape, .playbook-card__new"),
        0,
        "no tape, no NEW! pill"
    );
}

/// Nothing of the sticker look is left in the home page's styles: no tilted box, no charcoal
/// shadow, and no colour typed outside the tokens.
#[test]
fn the_home_styles_use_the_tokens_and_tilt_nothing() {
    let sass = std::fs::read_to_string(format!("{ROOT}/sass/pages/_home.scss")).unwrap();
    for (number, line) in sass.lines().enumerate() {
        let code = line.split("//").next().unwrap();
        // "#c63b00" is a colour; "#{...}" (Sass) and "#beam-line" (an id) are not.
        let hex = code.split('#').skip(1).any(|after| {
            let digits = after.chars().take_while(char::is_ascii_hexdigit).count();
            let ends = !after[digits..].starts_with(|c: char| c.is_alphanumeric() || c == '-');
            [3, 4, 6, 8].contains(&digits) && ends
        });
        assert!(
            !hex && !code.contains("rgb(") && !code.contains("hsl("),
            "a colour outside the tokens on line {}: {line}",
            number + 1
        );
        assert!(
            !code.contains("rotate(-1deg)") && !code.contains("rotate(-4deg)"),
            "a tilted box on line {}: {line}",
            number + 1
        );
    }
}

/// With JavaScript off nothing is hidden: no section waits for a script to show it, and the two
/// scripts only add to the page (the Wheel's buttons are the one thing they reveal).
#[test]
fn the_page_is_complete_without_javascript() {
    let home = home();
    assert_eq!(
        home.count("main [hidden]"),
        home.count(".wheel__controls button[hidden]"),
        "only the Wheel's buttons wait for the script"
    );
    assert_eq!(
        home.count("main noscript"),
        0,
        "no second version of the page"
    );
    assert_eq!(
        home.count("main a:not([href]), main a[href=''], main a[href='#']"),
        0,
        "every link goes somewhere by itself"
    );
    let css = site().file("main.css");
    for selector in [
        ".hero__layer",
        ".rail",
        ".rail__item",
        ".daily",
        ".story",
        ".home-head",
    ] {
        let rule = css_rule(&css, selector);
        assert!(
            !rule.contains("opacity:0")
                && !rule.contains("visibility:hidden")
                && !rule.contains("display:none"),
            "{selector} is hidden until a script runs: {rule}"
        );
    }
}

// --- The Playbook shelf ------------------------------------------------------------------------

#[test]
fn the_playbook_shelf_is_named_by_its_heading() {
    let home = home();
    let label = home.attributes("section.shelf", "aria-labelledby");
    assert_eq!(label.len(), 1, "the shelf is labelled");
    let heading = format!("section.shelf h2#{}", label[0]);
    assert_eq!(home.texts(&heading), ["Latest Playbooks"]);
    assert_eq!(
        home.count("section.shelf h1"),
        0,
        "the Hero's name stays the one h1"
    );
}

#[test]
fn the_rail_lists_every_playbook_newest_first_with_its_number() {
    let home = home();
    assert_eq!(home.count("section.shelf > ol.rail > li.rail__item"), 2);
    assert_eq!(
        home.texts(".rail .rail__title"),
        ["Prompt Pack", "Inbox Zero"]
    );
    assert_eq!(home.texts(".rail .rail__number"), ["01", "02"]);
}

#[test]
fn each_rail_card_has_one_link_to_the_pdf_of_its_entry() {
    let home = home();
    assert_eq!(
        home.attributes(".rail__item a", "href"),
        [
            "https://example.com/playbooks/prompt-pack.pdf",
            "https://example.com/playbooks/inbox-zero-playbook.pdf"
        ],
        "one link per card"
    );
    assert_eq!(
        home.attributes(".rail a.rail__go", "rel"),
        ["external", "external"]
    );
    let names: Vec<String> = home
        .texts(".rail a.rail__go")
        .iter()
        .map(|text| {
            let text = text.replace('\u{2192}', "");
            text.split_whitespace().collect::<Vec<_>>().join(" ")
        })
        .collect();
    assert_eq!(
        names,
        [
            "Grab it here: the Prompt Pack Playbook (PDF)",
            "Grab it here: the Inbox Zero Playbook (PDF)"
        ],
        "screen readers hear which Playbook each link grabs"
    );
}

#[test]
fn a_rail_card_shows_the_cover_or_a_typographic_poster() {
    let home = home();
    // Inbox Zero has a cover: resized at build time, described, loaded lazily.
    let covers = ".rail .rail__poster img.rail__cover";
    assert_eq!(
        home.attributes(covers, "alt"),
        ["Cover of the Inbox Zero Playbook"]
    );
    assert_eq!(home.count(&format!("{covers}[loading=lazy]")), 1);
    let file = built_file(&home.attributes(covers, "src")[0]).to_owned();
    assert!(file.starts_with("processed_images/"), "{file}");
    assert!(site().has_file(&file), "{file} is in the built site");
    // Prompt Pack has none: its title set in type, decoration beside the real title under it.
    assert_eq!(
        home.texts(".rail .rail__poster--type[aria-hidden=true] .rail__type-title"),
        ["Prompt Pack"]
    );
    assert_eq!(home.count(".rail .rail__poster--type img"), 0);
}

/// One row that scrolls sideways inside itself and snaps card by card, at every width; each poster
/// is 4:5. A thumb scrolls it, so on touch screens it shows no bar.
#[test]
fn the_rail_scrolls_sideways_and_snaps_per_card() {
    let css = site().file("main.css");
    // The compressed stylesheet keeps or drops spaces inside values: compare without them.
    let css = css.replace(' ', "");
    let rail = css_rule(&css, ".rail");
    for part in [
        "display:flex",
        "overflow-x:auto",
        "scroll-snap-type:xmandatory",
        "scrollbar-width:none",
    ] {
        assert!(rail.contains(part), "{part} in .rail: {rail}");
    }
    let item = css_rule(&css, ".rail__item");
    assert!(item.contains("scroll-snap-align:start"), "{item}");
    assert!(
        item.contains("flex:00min(72vw,300px)"),
        "a card is narrower than a 390px screen, so the next one peeks in: {item}"
    );
    assert!(css_rule(&css, ".rail__poster").contains("aspect-ratio:4/5"));
    assert!(
        css_rule(&css, ".rail__go::after").contains("inset:0"),
        "the link covers the whole card"
    );
    for (query, block) in css
        .split("@media")
        .skip(1)
        .map(|media| media.split_once('{').unwrap())
    {
        assert!(
            !block.starts_with(".rail{") || query.contains("hover"),
            "the rail stays a rail at every width: @media {query}"
        );
    }
}

#[test]
fn the_shelf_links_to_all_playbooks() {
    assert_eq!(
        home().attributes(".shelf a.shelf__all", "href"),
        [format!("{SUB_PATH_BASE_URL}/playbooks/")]
    );
}

/// A Playbook Entry dated `2026-02-<day>`, for the shelf checks.
fn playbook_entry(day: u32) -> String {
    format!(
        "+++\ntitle = \"Extra {day:02}\"\ndate = 2026-02-{day:02}\n\
         description = \"Fixture: one more Playbook.\"\n\n[extra]\n\
         pdf = \"https://example.com/playbooks/extra-{day:02}.pdf\"\n+++\n"
    )
}

#[test]
fn the_shelf_shows_at_most_the_six_newest_playbooks() {
    let entries: Vec<(String, String)> = (1..=5)
        .map(|day| {
            (
                format!("content/playbooks/extra-{day:02}.md"),
                playbook_entry(day),
            )
        })
        .collect();
    let files: Vec<(&str, &[u8])> = entries
        .iter()
        .map(|(path, text)| (path.as_str(), text.as_bytes()))
        .collect();
    let site = Site::try_build_with(&files).unwrap_or_else(|message| panic!("{message}"));
    assert_eq!(
        site.page("").texts(".rail .rail__title"),
        [
            "Extra 05",
            "Extra 04",
            "Extra 03",
            "Extra 02",
            "Extra 01",
            "Prompt Pack"
        ],
        "seven Playbooks, the six newest on the rail"
    );
    assert_eq!(
        site.page("").attributes(".hero a.button", "href"),
        ["https://example.com/playbooks/extra-05.pdf"],
        "the Hero's button follows the newest"
    );
}

#[test]
fn a_site_with_no_playbooks_has_no_shelf() {
    // The fixture Video "Inbox Zero" names a Playbook, so it loses that line with them.
    let video = "videos/real-or-bs-02-inbox-zero.md";
    let text = std::fs::read_to_string(format!("{ROOT}/tests/fixtures/{video}")).unwrap();
    let without_playbook: String = text
        .lines()
        .filter(|line| !line.starts_with("playbook ="))
        .map(|line| format!("{line}\n"))
        .collect();
    let site = Site::try_build_changed(
        &[
            "content/playbooks/inbox-zero.md",
            "content/playbooks/prompt-pack.md",
            // The fixture tool that names a Playbook.
            "content/alternatives/eds-planner.md",
        ],
        &[(&format!("content/{video}"), without_playbook.as_bytes())],
    )
    .unwrap_or_else(|message| panic!("{message}"));
    let home = site.page("");
    assert_eq!(home.count(".shelf, .rail"), 0, "no shelf");
    assert_eq!(
        home.count(".hero .button, .hero__click"),
        0,
        "no button to nothing"
    );
    assert_eq!(
        home.texts(".home-head__number, .daily__number"),
        ["01", "02", "03"],
        "the numbers close up"
    );
    assert!(
        !home
            .texts("main h2")
            .iter()
            .any(|h| h == "Latest Playbooks"),
        "no empty heading"
    );
    assert_eq!(
        home.count("main > section.hero + section.wheel + section.daily + section.story"),
        1,
        "the rest of the page is still there, in order"
    );
}
