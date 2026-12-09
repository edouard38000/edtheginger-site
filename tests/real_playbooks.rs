//! The real Playbook Entries in `content/playbooks/`, built into the fixture site next to the
//! fixture Playbooks: the home page's "Newest Playbook" button opens the one with the latest
//! `date`, and the Playbooks page lists them all, newest first, before the older fixtures. The
//! rest of the site stays the fixture site, so only the Playbooks are real here: a real Playbook
//! page that links to another real Entry (`@/videos/...`) would fail this build, not the real one.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use site_checks::{Site, SUB_PATH_BASE_URL};

const ROOT: &str = env!("CARGO_MANIFEST_DIR");

/// What a real Playbook Entry says, read from its front matter.
struct Playbook {
    /// The Entry's file, e.g. `.../content/playbooks/hellofork.md`.
    path: PathBuf,
    title: String,
    date: String,
    pdf: Option<String>,
    cover: Option<String>,
    has_body: bool,
}

impl Playbook {
    /// The Entry's file name without `.md`, e.g. `hellofork`.
    fn slug(&self) -> String {
        self.path
            .file_stem()
            .unwrap()
            .to_string_lossy()
            .into_owned()
    }

    /// Where its buttons lead: its page when it has a body, else its PDF.
    fn target(&self) -> String {
        if self.has_body {
            format!("{SUB_PATH_BASE_URL}/playbooks/{}/", self.slug())
        } else {
            self.pdf
                .clone()
                .unwrap_or_else(|| panic!("the PDF-only Playbook {} has a pdf", self.slug()))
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

/// The value of `key = ...` in a front matter, without its one pair of quotes.
fn value(front_matter: &str, key: &str) -> Option<String> {
    front_matter.lines().find_map(|line| {
        let (name, value) = line.split_once('=')?;
        if name.trim() != key {
            return None;
        }
        let value = value.trim();
        let unquoted = ['"', '\''].iter().find_map(|quote| {
            value
                .strip_prefix(*quote)
                .and_then(|rest| rest.strip_suffix(*quote))
        });
        Some(unquoted.unwrap_or(value).to_owned())
    })
}

/// The real Playbook Entries, newest first.
fn real_playbooks() -> &'static [Playbook] {
    static PLAYBOOKS: OnceLock<Vec<Playbook>> = OnceLock::new();
    PLAYBOOKS.get_or_init(|| {
        let mut playbooks: Vec<Playbook> = std::fs::read_dir(format!("{ROOT}/content/playbooks"))
            .unwrap()
            .map(|file| file.unwrap().path())
            .filter(|path| {
                path.extension().is_some_and(|e| e == "md")
                    && path.file_name().is_some_and(|name| name != "_index.md")
            })
            .map(|path| {
                let entry = std::fs::read_to_string(&path).unwrap();
                let (front_matter, body) = split(&entry);
                let required = |key: &str| {
                    value(front_matter, key)
                        .unwrap_or_else(|| panic!("{key} in {}", path.display()))
                };
                Playbook {
                    title: required("title"),
                    date: required("date"),
                    pdf: value(front_matter, "pdf"),
                    cover: value(front_matter, "cover"),
                    has_body: !body.trim().is_empty(),
                    path,
                }
            })
            .collect();
        playbooks.sort_by(|a, b| b.date.cmp(&a.date));
        playbooks
    })
}

/// The fixture site plus the real Playbook Entries and their covers. The fixture Playbooks stay,
/// because fixture Videos point at them; they are dated January 2026, older than every real one.
fn site() -> &'static Site {
    static SITE: OnceLock<Site> = OnceLock::new();
    SITE.get_or_init(|| {
        let mut files: Vec<(String, Vec<u8>)> = Vec::new();
        for playbook in real_playbooks() {
            if let Some(cover) = &playbook.cover {
                let bytes = std::fs::read(Path::new(ROOT).join("static").join(cover))
                    .unwrap_or_else(|e| panic!("the cover static/{cover}: {e}"));
                files.push((format!("static/{cover}"), bytes));
            }
            files.push((
                format!("content/playbooks/{}.md", playbook.slug()),
                std::fs::read(&playbook.path).unwrap(),
            ));
        }
        let extra: Vec<(&str, &[u8])> = files
            .iter()
            .map(|(path, bytes)| (path.as_str(), bytes.as_slice()))
            .collect();
        Site::try_build_with(&extra).unwrap_or_else(|message| panic!("{message}"))
    })
}

fn titles() -> Vec<String> {
    site().page("playbooks/").texts(".playbooks__list > li h2")
}

/// The selector of the nth card on the Playbooks page, counting from 1.
fn card(position: usize) -> String {
    format!(".playbooks__list > li:nth-child({position})")
}

#[test]
fn the_newest_playbook_button_opens_the_playbook_with_the_latest_date() {
    let latest = &real_playbooks()[0].date;
    let newest: Vec<String> = real_playbooks()
        .iter()
        .filter(|playbook| &playbook.date == latest)
        .map(Playbook::target)
        .collect();
    let home = site().page("");
    let button = home.attributes(".hero a.button", "href");
    let [button] = button.as_slice() else {
        panic!("one Newest Playbook button: {button:?}");
    };
    assert!(
        newest.contains(button),
        "the Newest Playbook button opens {button}, not a Playbook dated {latest}: {newest:?}"
    );
    assert_eq!(
        home.attributes(".rail__item:first-child a.rail__go", "href"),
        std::slice::from_ref(button),
        "the same Playbook leads the rail"
    );
}

#[test]
fn the_playbooks_page_lists_every_real_playbook_newest_first() {
    let expected: Vec<String> = real_playbooks().iter().map(|p| p.title.clone()).collect();
    let titles = titles();
    assert_eq!(
        titles.get(..expected.len()),
        Some(expected.as_slice()),
        "the real Playbooks, newest first, ahead of the January 2026 fixtures"
    );
}

/// Every PDF-only Playbook card has one button, to its PDF, and its cover when it has one.
#[test]
fn every_pdf_only_playbook_card_has_its_pdf_button_and_cover() {
    let page = site().page("playbooks/");
    for (index, playbook) in real_playbooks().iter().enumerate() {
        if playbook.has_body {
            continue;
        }
        let card = card(index + 1);
        assert_eq!(
            page.attributes(&format!("{card} a"), "href"),
            [playbook.target()],
            "the Playbook {:?}",
            playbook.title
        );
        assert_eq!(
            page.count(&format!("{card} img.playbook-card__image")),
            usize::from(playbook.cover.is_some()),
            "the cover of {:?}",
            playbook.title
        );
    }
}

/// Issue 72: HelloFork (2026-12-03) comes before fake customers (2026-11-25).
#[test]
fn hellofork_comes_before_fake_customers() {
    let titles = titles();
    let position = |slug: &str| {
        let playbook = real_playbooks()
            .iter()
            .find(|playbook| playbook.slug() == slug)
            .unwrap_or_else(|| panic!("the Playbook content/playbooks/{slug}.md"));
        titles
            .iter()
            .position(|title| *title == playbook.title)
            .unwrap_or_else(|| panic!("{:?} on the Playbooks page", playbook.title))
    };
    assert!(
        position("hellofork") < position("fake-customers"),
        "{titles:?}"
    );
}
