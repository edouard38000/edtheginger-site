//! The sync.

use std::fs;

use ephyra::prelude::*;
use ephyra::{classify, gens};
use site_checks::sync::{run, PDF_BASE_URL};

use super::fixture_pdf::{pdf, snapshot, FakeListing};
use super::props;

/// PDF file names, two of which ask for the same Entry (`a`).
const NAMES: [&str; 6] = [
    "a-playbook.pdf",
    "A.pdf",
    "playbook.pdf",
    "My Guide.pdf",
    "x-y-playbook.pdf",
    "b.pdf",
];

/// Published PDFs: which name, its Title, and whether an Entry already records it.
type Published = Vec<(usize, String, bool)>;

fn published() -> impl Gen<Value = Published> {
    gens::vec((gens::int(0..NAMES.len()), gens::string(), gens::bool())).len(0..=3)
}

/// A second run changes nothing; a failed run changes nothing at all.
#[ephyra::test(config = props(40), gen = published())]
fn the_sync_is_idempotent(published: Published) -> TestResult {
    let site = tempfile::tempdir().unwrap();
    let playbooks = site.path().join("content/playbooks");
    fs::create_dir_all(&playbooks).unwrap();
    fs::create_dir_all(site.path().join("static/covers")).unwrap();
    fs::write(
        playbooks.join("_index.md"),
        "+++\ntitle = \"Playbooks\"\n+++\n",
    )
    .unwrap();
    let mut listing = FakeListing::default();
    for (i, (name, title, recorded)) in published.iter().enumerate() {
        let name = NAMES[*name];
        listing.add(name, "2026-12-09", pdf(Some(title), None));
        if *recorded {
            let entry = format!(
                "+++\ntitle = \"Old\"\ndate = 2026-01-01\n\n[extra]\npdf = \"{PDF_BASE_URL}{name}\"\n+++\n"
            );
            fs::write(playbooks.join(format!("old-{i}.md")), entry).unwrap();
        }
    }
    let before = snapshot(site.path());
    let mut out = Vec::new();
    let first = run(site.path(), &listing, false, &mut out);
    classify(first.is_err(), "first run fails");
    let after_first = snapshot(site.path());
    if first.is_err() {
        return TestResult::check(after_first == before, "a failed run changed a file");
    }
    let second = run(site.path(), &listing, false, &mut out);
    TestResult::check(
        second == Ok(true) && snapshot(site.path()) == after_first,
        format!("the second run gave {second:?} or changed a file"),
    )
}
