//! The Entry writer.

use ephyra::prelude::*;
use ephyra::{classify, gens};
use site_checks::sync::{front_matter, NewEntry};

use super::props;

/// Any Title and Subject text, and any date.
type Input = (String, Option<String>, (u32, u32, u32));

/// Text of any characters, often the ones TOML and Zola's front matter treat specially.
fn texts() -> BoxGen<String> {
    let tricky = gens::pick_from(vec![
        '+', '"', '\\', '\'', '\n', '\r', '\t', '\0', '\u{7f}', '=', '[', '#',
    ]);
    gens::string_len(
        gens::frequency(vec![(1, gens::char().boxed()), (1, tricky.boxed())]),
        0..=24,
    )
    .boxed()
}

fn inputs() -> impl Gen<Value = Input> {
    (
        texts(),
        gens::option(texts()),
        (
            gens::int(1..=9999u32),
            gens::int(1..=12u32),
            gens::int(1..=28u32),
        ),
    )
}

/// The written front matter, split the way Zola splits it, parses back to the same title,
/// description and date, whatever the Title and Subject say.
#[ephyra::test(config = props(500), gen = inputs())]
fn the_entry_parses_back(input: Input) -> TestResult {
    let (title, description, (year, month, day)) = input;
    classify(title.contains("+++"), "title with +++");
    classify(
        title.contains('"') || title.contains('\\'),
        "title with \" or \\",
    );
    let date = format!("{year:04}-{month:02}-{day:02}");
    let entry = NewEntry {
        title: title.clone(),
        description: description.clone(),
        date: date.clone(),
        pdf: "https://example.com/a.pdf".to_owned(),
        cover: "covers/a-playbook.jpg".to_owned(),
    };
    let text = entry.render();
    let Some(front_matter) = front_matter(&text) else {
        return TestResult::fail(format!("no front matter in {text:?}"));
    };
    let table: toml::Table = match front_matter.parse() {
        Ok(table) => table,
        Err(e) => return TestResult::fail(format!("not TOML: {e}\n{text}")),
    };
    let read_title = table.get("title").and_then(|v| v.as_str());
    let read_description = table.get("description").and_then(|v| v.as_str());
    let read_date = table
        .get("date")
        .and_then(|v| v.as_datetime())
        .map(|d| d.to_string());
    TestResult::check(
        read_title == Some(title.as_str())
            && read_description == description.as_deref()
            && read_date.as_deref() == Some(date.as_str())
            && text.ends_with("+++\n"),
        format!("read back {read_title:?} {read_description:?} {read_date:?} from\n{text}"),
    )
}
