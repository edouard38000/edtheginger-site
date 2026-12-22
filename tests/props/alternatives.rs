//! The hand-run check of the Alternatives library.

use ephyra::gens;
use ephyra::prelude::*;
use site_checks::alternatives::{day_of, states};

use super::props;

/// A Unix time from 1970 to 2100, a day after which nobody runs this check.
fn seconds() -> BoxGen<u64> {
    gens::int(0u64..=4_102_444_799).boxed()
}

/// Days written as text sort like the times they come from: the 12-month rule compares text.
#[ephyra::test(config = props(500), gen = (seconds(), seconds()))]
fn days_sort_like_times(times: (u64, u64)) -> TestResult {
    let (early, late) = (times.0.min(times.1), times.0.max(times.1));
    TestResult::check(
        day_of(early) <= day_of(late) && day_of(early).len() == 10,
        format!("{} then {}", day_of(early), day_of(late)),
    )
}

/// How a licence file is wrapped or cased changes nothing to what it states.
#[ephyra::test(config = props(200), gen = gens::pick_from(vec![" ", "\n", "\r\n\t", "    \n"]))]
fn wrapping_never_changes_the_licence(gap: &'static str) -> TestResult {
    let texts = [
        ("AGPL-3.0", "GNU Affero General Public License Version 3"),
        ("GPL-3.0", "GNU General Public License Version 3"),
        ("GPL-2.0", "GNU General Public License Version 2"),
        ("MPL-2.0", "Mozilla Public License Version 2.0"),
        ("Apache-2.0", "Apache License Version 2.0"),
        ("MIT", "Permission is hereby granted, free of charge"),
    ];
    let wrong = texts.iter().find(|(_, text)| {
        let wrapped = text.replace(' ', gap).to_uppercase();
        texts
            .iter()
            .any(|(licence, own)| states(licence, &wrapped) != (own == text))
    });
    TestResult::check(wrong.is_none(), format!("{wrong:?} with {gap:?}"))
}
