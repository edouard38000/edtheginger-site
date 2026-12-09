//! The real Playbook Entries in `content/playbooks/`, built into the fixture site next to the
//! fixture Playbooks: the home page's "Newest Playbook" button opens the one with the latest
//! `date`, and the Playbooks page lists them all, newest first, before the older fixtures. The
//! rest of the site stays the fixture site, so only the Playbooks are real here.

use std::path::Path;
use std::sync::OnceLock;

use site_checks::{Site, SUB_PATH_BASE_URL};

const ROOT: &str = env!("CARGO_MANIFEST_DIR");

/// What a real Playbook Entry says, read from its front matter.
struct Playbook {
    /// The Entry's file name without `.md`, e.g. `hellofork`.
    slug: String,
    title: String,
    date: String,
    pdf: Option<String>,
    has_body: bool,
}

impl Playbook {
    /// Where its buttons lead: its page when it has a body, else its PDF.
    fn target(&self) -> String {
        if self.has_body {
            format!("{SUB_PATH_BASE_URL}/playbooks/{}/", self.slug)
        } else {
            self.pdf
                .clone()
                .unwrap_or_else(|| panic!("the PDF-only Playbook {} has a pdf", self.slug))
        }
    }
}

/// The front matter of an Entry (between the two `+++` lines) and its body.
fn split(entry: &str) -> (&str, &str) {
    let rest = entry
        .trim_start()
        .strip_prefix("+++")
        .expect("front matter");
    rest.split_once("\n+++")
        .expect("the end of the front matter")
}

/// The value of `key = ...` in a front matter, without its quotes.
fn value(front_matter: &str, key: &str) -> Option<String> {
    front_matter.lines().find_map(|line| {
        let (name, value) = line.split_once('=')?;
        (name.trim() == key).then(|| value.trim().trim_matches(['"', '\'']).to_owned())
    })
}

/// The real Playbook Entries, newest first.
fn real_playbooks() -> &'static [Playbook] {
    static PLAYBOOKS: OnceLock<Vec<Playbook>> = OnceLock::new();
    PLAYBOOKS.get_or_init(|| {
        let mut playbooks: Vec<Playbook> = entry_files()
            .iter()
            .map(|path| {
                let entry = std::fs::read_to_string(path).unwrap();
                let (front_matter, body) = split(&entry);
                let required = |key: &str| {
                    value(front_matter, key)
                        .unwrap_or_else(|| panic!("{key} in {}", path.display()))
                };
                Playbook {
                    slug: path.file_stem().unwrap().to_string_lossy().into_owned(),
                    title: required("title"),
                    date: required("date"),
                    pdf: value(front_matter, "pdf"),
                    has_body: !body.trim().is_empty(),
                }
            })
            .collect();
        playbooks.sort_by(|a, b| b.date.cmp(&a.date));
        playbooks
    })
}

/// The real Playbook Entry files, without the section's `_index.md`.
fn entry_files() -> Vec<std::path::PathBuf> {
    let mut files: Vec<_> = std::fs::read_dir(format!("{ROOT}/content/playbooks"))
        .unwrap()
        .map(|file| file.unwrap().path())
        .filter(|path| {
            path.extension().is_some_and(|e| e == "md")
                && path.file_name().is_some_and(|name| name != "_index.md")
        })
        .collect();
    files.sort();
    files
}

/// The fixture site plus the real Playbook Entries and their covers. The fixture Playbooks stay,
/// because fixture Videos point at them; they are dated January 2026, older than every real one.
fn site() -> &'static Site {
    static SITE: OnceLock<Site> = OnceLock::new();
    SITE.get_or_init(|| {
        let mut files: Vec<(String, Vec<u8>)> = Vec::new();
        for path in entry_files() {
            let entry = std::fs::read(&path).unwrap();
            let text = String::from_utf8_lossy(&entry).into_owned();
            if let Some(cover) = value(split(&text).0, "cover") {
                let bytes = std::fs::read(Path::new(ROOT).join("static").join(&cover))
                    .unwrap_or_else(|e| panic!("the cover static/{cover}: {e}"));
                files.push((format!("static/{cover}"), bytes));
            }
            let name = path.file_name().unwrap().to_string_lossy();
            files.push((format!("content/playbooks/{name}"), entry));
        }
        let extra: Vec<(&str, &[u8])> = files
            .iter()
            .map(|(path, bytes)| (path.as_str(), bytes.as_slice()))
            .collect();
        Site::try_build_with(&extra).unwrap_or_else(|message| panic!("{message}"))
    })
}

fn playbook(slug: &str) -> &'static Playbook {
    real_playbooks()
        .iter()
        .find(|playbook| playbook.slug == slug)
        .unwrap_or_else(|| panic!("the Playbook content/playbooks/{slug}.md"))
}

#[test]
fn the_newest_playbook_button_opens_the_playbook_with_the_latest_date() {
    let newest = &real_playbooks()[0];
    let home = site().page("");
    assert_eq!(
        home.attributes(".hero a.button", "href"),
        [newest.target()],
        "the Newest Playbook button opens {:?} ({})",
        newest.title,
        newest.date
    );
    assert_eq!(
        home.attributes(".rail__item:first-child a.rail__go", "href"),
        [newest.target()],
        "the same Playbook leads the rail"
    );
}

#[test]
fn the_playbooks_page_lists_every_real_playbook_newest_first() {
    let expected: Vec<String> = real_playbooks().iter().map(|p| p.title.clone()).collect();
    let titles = site().page("playbooks/").texts(".playbooks__list > li h2");
    assert_eq!(
        titles.get(..expected.len()),
        Some(expected.as_slice()),
        "the real Playbooks, newest first, ahead of the January 2026 fixtures: {titles:?}"
    );
}

/// HelloFork (2026-12-03) is newer than fake customers (2026-11-25), which is newer than every
/// Playbook before it.
#[test]
fn hellofork_then_fake_customers_come_before_the_older_playbooks() {
    let titles = site().page("playbooks/").texts(".playbooks__list > li h2");
    let position = |slug: &str| {
        let title = &playbook(slug).title;
        titles
            .iter()
            .position(|t| t == title)
            .unwrap_or_else(|| panic!("{title:?} on the Playbooks page"))
    };
    let hellofork = position("hellofork");
    let fake_customers = position("fake-customers");
    assert!(hellofork < fake_customers, "{titles:?}");
    assert!(fake_customers < position("ai-tutor"), "{titles:?}");
    for slug in ["hellofork", "fake-customers"] {
        assert_eq!(
            playbook(slug).pdf.as_deref(),
            Some(
                format!("https://edouard38000.github.io/edtheginger-playbook/{slug}-playbook.pdf")
                    .as_str()
            ),
            "{slug} opens its PDF"
        );
    }
}
