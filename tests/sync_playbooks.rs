//! The Playbook sync (`sync-playbooks`, issue #74), run through its entry point
//! `site_checks::sync::run` on a copy of the real Playbook Entries and covers, with fixture PDFs
//! and a fake listing of the playbook repo in place of GitHub.

use std::fs;
use std::path::Path;

use site_checks::sync::{run, PDF_BASE_URL};
use site_checks::Site;
use tempfile::TempDir;

#[path = "support/fixture_pdf.rs"]
mod fixture_pdf;

use fixture_pdf::{decode_jpeg, pdf, snapshot, FakeListing, ORANGE};

const ROOT: &str = env!("CARGO_MANIFEST_DIR");

/// The PDFs at the root of the playbook repo when the sync was written (December 2026).
const PUBLISHED: [&str; 8] = [
    "ai-job-search-playbook.pdf",
    "asmr-playbook.pdf",
    "fake-customers-playbook.pdf",
    "hackathon-playbook.pdf",
    "hellofork-playbook.pdf",
    "hey-claude-playbook.pdf",
    "phone-use-playbook.pdf",
    "playbook.pdf",
];

/// A copy of the parts of the site the sync reads and writes: the Playbook Entries and covers.
fn site_copy() -> TempDir {
    let dir = tempfile::tempdir().unwrap();
    for folder in ["content/playbooks", "static/covers"] {
        fs::create_dir_all(dir.path().join(folder)).unwrap();
        for file in fs::read_dir(Path::new(ROOT).join(folder)).unwrap() {
            let file = file.unwrap().path();
            fs::copy(
                &file,
                dir.path().join(folder).join(file.file_name().unwrap()),
            )
            .unwrap();
        }
    }
    dir
}

fn sync(root: &Path, listing: &FakeListing, check: bool) -> (Result<bool, String>, String) {
    let mut out = Vec::new();
    let result = run(root, listing, check, &mut out);
    (result, String::from_utf8(out).unwrap())
}

/// HelloFork as published, with its Entry and cover taken out of the site copy.
fn without_hellofork() -> (TempDir, FakeListing) {
    let site = site_copy();
    fs::remove_file(site.path().join("content/playbooks/hellofork.md")).unwrap();
    fs::remove_file(site.path().join("static/covers/hellofork-playbook.jpg")).unwrap();
    let mut listing = FakeListing::named(&PUBLISHED);
    listing.add(
        "hellofork-playbook.pdf",
        "2026-12-03",
        pdf(
            Some("HELLOFORK - SETUP GUIDE"),
            Some("Set up your own \"AI\" meal kit"),
        ),
    );
    (site, listing)
}

#[test]
fn on_the_real_site_nothing_is_missing_and_nothing_changes() {
    let listing = FakeListing::named(&PUBLISHED);
    let (result, out) = sync(Path::new(ROOT), &listing, true);
    assert_eq!(result, Ok(true), "{out}");
    assert_eq!(out, "Every Playbook PDF has an Entry.\n");

    let site = site_copy();
    let before = snapshot(site.path());
    let (result, _) = sync(site.path(), &listing, false);
    assert_eq!(result, Ok(true));
    assert_eq!(snapshot(site.path()), before, "the sync changed a file");
    assert_eq!(
        listing.downloads.get(),
        0,
        "no PDF is read when none is missing"
    );
}

/// Every Entry records the PDF it covers (ai-tutor has none), without a body change.
#[test]
fn every_entry_records_its_pdf() {
    let expected = [
        ("ai-asmr", Some("asmr-playbook.pdf")),
        ("ai-job-search", Some("ai-job-search-playbook.pdf")),
        ("ai-tutor", None),
        ("fake-customers", Some("fake-customers-playbook.pdf")),
        ("hackathon-win", Some("hackathon-playbook.pdf")),
        ("hellofork", Some("hellofork-playbook.pdf")),
        ("hey-claude", Some("hey-claude-playbook.pdf")),
        ("phone-use", Some("phone-use-playbook.pdf")),
        ("viral-launches", Some("playbook.pdf")),
    ];
    for (entry, pdf) in expected {
        let text = fs::read_to_string(format!("{ROOT}/content/playbooks/{entry}.md")).unwrap();
        let front_matter: toml::Table = site_checks::sync::front_matter(&text)
            .unwrap()
            .parse()
            .unwrap();
        let recorded = front_matter["extra"].get("pdf").and_then(|p| p.as_str());
        assert_eq!(
            recorded.map(str::to_owned),
            pdf.map(|pdf| format!("{PDF_BASE_URL}{pdf}")),
            "{entry}"
        );
    }
}

#[test]
fn a_pdf_with_no_entry_gets_its_entry_and_cover() {
    let (site, listing) = without_hellofork();
    let (result, out) = sync(site.path(), &listing, false);
    assert_eq!(result, Ok(true), "{out}");
    assert_eq!(
        out,
        "Added content/playbooks/hellofork.md and static/covers/hellofork-playbook.jpg for \
         hellofork-playbook.pdf\n"
    );
    let entry = fs::read_to_string(site.path().join("content/playbooks/hellofork.md")).unwrap();
    assert_eq!(
        entry,
        "+++\n\
         title = \"HELLOFORK - SETUP GUIDE\"\n\
         date = 2026-12-03\n\
         description = \"Set up your own \\\"AI\\\" meal kit\"\n\
         \n\
         [extra]\n\
         pdf = \"https://edouard38000.github.io/edtheginger-playbook/hellofork-playbook.pdf\"\n\
         cover = \"covers/hellofork-playbook.jpg\"\n\
         +++\n"
    );
    let cover = fs::read(site.path().join("static/covers/hellofork-playbook.jpg")).unwrap();
    let (width, height, pixels) = decode_jpeg(&cover);
    assert_eq!((width, height), (910, 1287), "the size of the other covers");
    let middle = (height / 2 * width + width / 2) * 3;
    let close = |a: u8, b: u8| a.abs_diff(b) <= 8;
    assert!(
        (0..3).all(|i| close(pixels[middle + i], ORANGE[i])),
        "the cover shows the orange first page: {:?}",
        &pixels[middle..middle + 3]
    );
    assert!(
        pixels[..width * height / 4 * 3]
            .chunks(3)
            .any(|p| p.iter().all(|&c| c < 60)),
        "the black HELLO is drawn at the top"
    );

    // The site builds with it, and its card opens the PDF under the new cover.
    let built = Site::try_build_with(&[
        ("content/playbooks/hellofork.md", entry.as_bytes()),
        ("static/covers/hellofork-playbook.jpg", &cover),
    ])
    .unwrap_or_else(|message| panic!("{message}"));
    let page = built.page("playbooks/");
    let card = ".playbooks__list > li:first-child";
    assert_eq!(
        page.texts(&format!("{card} h2")),
        ["HELLOFORK - SETUP GUIDE"]
    );
    assert_eq!(
        page.attributes(&format!("{card} a"), "href"),
        ["https://edouard38000.github.io/edtheginger-playbook/hellofork-playbook.pdf"]
    );
    assert_eq!(page.count(&format!("{card} img.playbook-card__image")), 1);
}

/// ReportLab writes "unspecified" in a PDF's Info when nobody gave it a Subject: no visitor or search
/// engine should read that as the Playbook's description.
#[test]
fn a_placeholder_subject_is_no_description() {
    let site = site_copy();
    fs::remove_file(site.path().join("content/playbooks/hellofork.md")).unwrap();
    fs::remove_file(site.path().join("static/covers/hellofork-playbook.jpg")).unwrap();
    let mut listing = FakeListing::named(&PUBLISHED);
    listing.add(
        "hellofork-playbook.pdf",
        "2026-12-03",
        pdf(Some("HELLOFORK"), Some("Unspecified")),
    );
    let (result, out) = sync(site.path(), &listing, false);
    assert_eq!(result, Ok(true), "{out}");
    let entry = fs::read_to_string(site.path().join("content/playbooks/hellofork.md")).unwrap();
    assert!(!entry.contains("description"), "{entry}");
}

/// The Entries on the site hold none either.
#[test]
fn no_entry_has_a_placeholder_description() {
    for file in fs::read_dir(format!("{ROOT}/content/playbooks")).unwrap() {
        let path = file.unwrap().path();
        let text = fs::read_to_string(&path).unwrap_or_default();
        assert!(!text.contains("\"unspecified\""), "{}", path.display());
    }
}

#[test]
fn a_second_run_changes_nothing() {
    let (site, listing) = without_hellofork();
    assert_eq!(sync(site.path(), &listing, false).0, Ok(true));
    let after_first = snapshot(site.path());
    let (result, out) = sync(site.path(), &listing, false);
    assert_eq!(result, Ok(true));
    assert_eq!(out, "Every Playbook PDF has an Entry.\n");
    assert_eq!(snapshot(site.path()), after_first);
}

#[test]
fn check_lists_what_is_missing_and_changes_nothing() {
    let (site, listing) = without_hellofork();
    let before = snapshot(site.path());
    let (result, out) = sync(site.path(), &listing, true);
    assert_eq!(result, Ok(false));
    assert_eq!(
        out,
        "1 Playbook PDF(s) with no Entry:\n  hellofork-playbook.pdf -> content/playbooks/hellofork.md\n"
    );
    assert_eq!(snapshot(site.path()), before);
}

#[test]
fn a_bad_pdf_stops_the_sync_before_anything_is_written() {
    for (bytes, problem) in [
        (pdf(None, Some("No title")), "the PDF has no Title"),
        (pdf(Some("   "), None), "the PDF has no Title"),
        (b"not a PDF".to_vec(), "not a readable PDF"),
    ] {
        let (site, mut listing) = without_hellofork();
        // A good new PDF next to the bad one is not written either.
        listing.add(
            "aa-good-playbook.pdf",
            "2026-12-08",
            pdf(Some("GOOD"), None),
        );
        listing.add("zz-bad-playbook.pdf", "2026-12-08", bytes);
        let before = snapshot(site.path());
        let (result, _) = sync(site.path(), &listing, false);
        let message = result.expect_err("a bad PDF is an error");
        assert!(
            message.starts_with("zz-bad-playbook.pdf: ") && message.contains(problem),
            "{message}"
        );
        assert_eq!(snapshot(site.path()), before, "{problem}: a file changed");
    }
}

#[test]
fn an_entry_file_in_the_way_is_an_error_not_an_overwrite() {
    let site = site_copy();
    let mut listing = FakeListing::named(&PUBLISHED);
    // ai-tutor.md exists and records no PDF: never overwritten.
    listing.add(
        "ai-tutor-playbook.pdf",
        "2026-11-19",
        pdf(Some("TUTOR"), None),
    );
    let before = snapshot(site.path());
    let (result, _) = sync(site.path(), &listing, false);
    let message = result.expect_err("the Entry name is taken");
    assert!(
        message.contains("content/playbooks/ai-tutor.md already exists"),
        "{message}"
    );
    assert_eq!(snapshot(site.path()), before);
}

/// A file name that needs escaping in a URL gets an escaped `pdf` the site accepts, and counts as
/// recorded on the next run.
#[test]
fn a_pdf_name_with_a_space_gets_an_escaped_address() {
    let site = site_copy();
    let mut listing = FakeListing::named(&PUBLISHED);
    listing.add("My Guide.pdf", "2026-12-08", pdf(Some("MY GUIDE"), None));
    assert_eq!(sync(site.path(), &listing, false).0, Ok(true));
    let entry = fs::read_to_string(site.path().join("content/playbooks/my-guide.md")).unwrap();
    assert!(
        entry.contains(
            "pdf = \"https://edouard38000.github.io/edtheginger-playbook/My%20Guide.pdf\""
        ),
        "{entry}"
    );
    let cover = fs::read(site.path().join("static/covers/my-guide-playbook.jpg")).unwrap();
    Site::try_build_with(&[
        ("content/playbooks/my-guide.md", entry.as_bytes()),
        ("static/covers/my-guide-playbook.jpg", &cover),
    ])
    .unwrap_or_else(|message| panic!("{message}"));
    let (result, out) = sync(site.path(), &listing, true);
    assert_eq!(result, Ok(true), "{out}");
}
