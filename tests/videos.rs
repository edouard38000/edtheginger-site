//! The Videos page: every Video, newest first, as pictures that link out to TikTok and Instagram.

use std::sync::OnceLock;

use site_checks::{Page, Site, SUB_PATH_BASE_URL};

fn site() -> &'static Site {
    static SITE: OnceLock<Site> = OnceLock::new();
    SITE.get_or_init(Site::build)
}

fn videos() -> Page {
    site().page("videos/")
}

/// The platform links shown for one Video, as (platform, address) pairs in page order.
fn links_of(page: &Page, title: &str) -> Vec<(String, String)> {
    let selector = format!(r#".video__links a[aria-label^="Watch {title} on "]"#);
    page.texts(&selector)
        .into_iter()
        .zip(page.attributes(&selector, "href"))
        .collect()
}

fn link(platform: &str, address: &str) -> (String, String) {
    (platform.to_owned(), address.to_owned())
}

#[test]
fn every_video_is_there_with_its_title_and_format_newest_first() {
    let page = videos();
    assert_eq!(
        page.attributes("main h1", "aria-label"),
        ["Watch my videos"]
    );
    assert_eq!(
        page.texts(".video__title"),
        [
            "Voice Clone",
            "Repo Radar",
            "Inbox Zero",
            "First Hackathon",
            "Robot Barista"
        ]
    );
    assert_eq!(
        page.texts(".video__format"),
        [
            "Real or BS",
            "GitHub tools",
            "Real or BS",
            "Storytelling",
            "Real or BS"
        ]
    );
}

/// A Video shows the object of its cover; one without an object shows the cover itself.
#[test]
fn every_video_has_a_picture() {
    let page = videos();
    assert_eq!(
        page.attributes(".video .print", "data-i"),
        ["parrot", "bell"]
    );
    let covers = page.attributes(".video img", "src");
    assert_eq!(covers.len(), 3);
    for cover in covers {
        let file = cover
            .strip_prefix(&format!("{SUB_PATH_BASE_URL}/"))
            .unwrap_or_else(|| panic!("{cover} is served by the site"));
        assert!(file.starts_with("processed_images/"), "{cover} is resized");
        assert!(site().has_file(file), "{file} is in the built site");
    }
    assert_eq!(page.attributes(".video img", "width"), ["360"; 3]);
    assert_eq!(page.attributes(".video img", "height"), ["640"; 3]);
}

#[test]
fn a_video_shows_a_link_for_each_platform_it_is_on_and_no_other() {
    let page = videos();
    let tiktok = |n: u32| {
        link(
            "TikTok",
            &format!("https://www.tiktok.com/@fixture/video/100000000000000000{n}"),
        )
    };
    let instagram = |n: u32| {
        link(
            "Instagram",
            &format!("https://www.instagram.com/reel/FIXTURE000{n}/"),
        )
    };
    assert_eq!(links_of(&page, "Robot Barista"), [instagram(1), tiktok(1)]);
    assert_eq!(links_of(&page, "Repo Radar"), [instagram(4), tiktok(4)]);
    assert_eq!(links_of(&page, "Inbox Zero"), [tiktok(2)]);
    assert_eq!(links_of(&page, "Voice Clone"), [instagram(3)]);
    assert_eq!(links_of(&page, "First Hackathon"), []);
    assert_eq!(page.texts(".video__no-link"), ["Link coming soon"]);
}

/// The picture repeats a labelled link, so it stays out of the keyboard order and unread.
#[test]
fn a_picture_links_to_the_video_only_when_it_has_a_link() {
    let page = videos();
    let pictures = page.attributes("a.video__picture", "href");
    assert_eq!(pictures.len(), 4, "the four Videos with a link");
    assert_eq!(
        page.count("a.video__picture[tabindex='-1'][aria-hidden=true]"),
        4
    );
    assert_eq!(page.count("span.video__picture"), 1);
}

#[test]
fn nothing_embeds_a_player() {
    assert_eq!(videos().count("iframe, video, audio, embed, object"), 0);
}

/// A Video whose cover is still the placeholder shows its still instead.
#[test]
fn a_video_with_the_placeholder_cover_shows_its_still() {
    let placeholder = std::fs::read(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/static/covers/placeholder-cover.png"
    ))
    .unwrap();
    let entry = |name: &str, cover: &str| {
        format!(
            "+++\ntitle = \"{name}\"\ndate = 2026-02-01\n\n[extra]\nformat = \"Storytelling\"\n\
             cover = \"{cover}\"\nclip = \"clips/fixture-clip.mp4\"\nstill = \"clips/fixture-clip.webp\"\n+++\n"
        )
    };
    let waiting = entry("Waiting Cover", "covers/placeholder-cover.png");
    let own = entry("Own Cover", "covers/fixture-cover.png");
    let site = Site::try_build_with(&[
        (
            "static/covers/placeholder-cover.png",
            placeholder.as_slice(),
        ),
        ("content/videos/waiting-cover.md", waiting.as_bytes()),
        ("content/videos/own-cover.md", own.as_bytes()),
    ])
    .unwrap_or_else(|message| panic!("{message}"));
    let page = site.page("videos/");
    let image = |title: &str| {
        let at = page.texts(".video__title").iter().position(|t| t == title);
        let n = at.unwrap_or_else(|| panic!("the Video {title}")) + 1;
        page.attributes(&format!(".video:nth-child({n}) img"), "src")
    };
    let (waiting, own) = (image("Waiting Cover"), image("Own Cover"));
    assert!(
        waiting[0].contains("fixture-clip"),
        "the still: {waiting:?}"
    );
    assert!(own[0].contains("fixture-cover"), "its own cover: {own:?}");
}
