//! HelloFork's download page: what it is, free, the Mac and Windows buttons on the latest release's
//! assets, the SmartScreen note and the repo link. No HelloFresh name or logo.

use std::sync::OnceLock;

use site_checks::{Page, Site};

fn page() -> Page {
    static SITE: OnceLock<Site> = OnceLock::new();
    SITE.get_or_init(Site::build).page("hellofork/")
}

const LATEST: &str = "https://github.com/edouard38000/civci-hellofresh/releases/latest/download/";

#[test]
fn the_page_names_hellofork_and_says_it_is_free() {
    let page = page();
    assert_eq!(page.texts("main h1"), ["HelloFork"]);
    assert_eq!(page.texts(".hellofork__price"), ["Free, no subscription."]);
    assert_eq!(page.count(".hellofork__line"), 1);
    assert_eq!(page.count("img.hellofork__logo"), 1);
}

#[test]
fn the_buttons_download_the_latest_release_for_mac_and_windows() {
    let page = page();
    assert_eq!(
        page.texts(".hellofork__button"),
        ["Download for Mac", "Download for Windows"]
    );
    assert_eq!(
        page.attributes(".hellofork__button", "href"),
        [
            format!("{LATEST}HelloFork_0.1.0_universal.dmg"),
            format!("{LATEST}HelloFork_0.1.0_x64-setup.exe"),
        ]
    );
}

#[test]
fn the_page_warns_about_smartscreen_and_links_the_repo() {
    let page = page();
    let warning = page.texts(".hellofork__warning");
    assert_eq!(warning.len(), 1, "one SmartScreen note");
    assert!(warning[0].contains("SmartScreen"), "{warning:?}");
    assert_eq!(
        page.attributes(".hellofork__repo a", "href"),
        ["https://github.com/edouard38000/civci-hellofresh"]
    );
}

#[test]
fn the_page_never_names_hellofresh() {
    let page = page();
    let mut shown = page.texts("main");
    shown.extend(page.texts("title"));
    shown.extend(page.attributes("meta[name=description]", "content"));
    shown.extend(page.attributes("img", "alt"));
    let shown = shown.join(" ").to_lowercase();
    assert!(!shown.contains("hellofresh"), "{shown}");
    let images = page.attributes("main img", "src").join(" ").to_lowercase();
    assert!(!images.contains("hellofresh"), "{images}");
}
