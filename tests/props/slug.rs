//! The slug maker.

use ephyra::prelude::*;
use ephyra::{classify, gens};
use site_checks::sync::{entry_name, slugify};

use super::props;

/// Text of any characters, often the ones the slug maker keeps or turns into hyphens.
fn texts() -> BoxGen<String> {
    let tricky = gens::pick_from(vec!['-', ' ', '.', 'A', 'z', '0', '_', '\u{e9}']);
    gens::string_len(
        gens::frequency(vec![(1, gens::char().boxed()), (3, tricky.boxed())]),
        0..=24,
    )
    .boxed()
}

/// Running the slug maker on its own output changes nothing.
#[ephyra::test(config = props(500), gen = texts())]
fn slugify_is_idempotent(text: String) -> TestResult {
    let once = slugify(&text);
    classify(once.is_empty(), "empty slug");
    TestResult::check(slugify(&once) == once, format!("{once:?} slugifies again"))
}

/// An Entry name is always a non-empty slug, whatever the PDF's file name.
#[ephyra::test(config = props(500), gen = texts())]
fn entry_names_are_slugs(stem: String) -> TestResult {
    let name = entry_name(&format!("{stem}.pdf"));
    TestResult::check(
        !name.is_empty() && slugify(&name) == name,
        format!("{name:?} is not a slug"),
    )
}
