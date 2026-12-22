//! Property tests with Ephyra: rules the slug maker, the Entry writer and the sync of the Playbooks
//! (#74), and the check of the Alternatives library (#83), must always keep, checked on generated
//! inputs.
//!
//! `just check` fixes `EPHYRA_SEED`, so a rare case can't fail an unrelated pull request. A longer
//! local run: `EPHYRA_TESTS=2000 cargo test --test props`. A failure prints an
//! `EPHYRA_REPLAY=seed:iteration` line that reruns exactly that case, and saves the input in
//! `.ephyra/regressions/` (tracked: commit it, so the case is replayed on every run).

use ephyra::prelude::*;

// Shared with tests/sync_playbooks.rs, which uses the rest of it.
#[path = "props/alternatives.rs"]
mod alternatives;
#[allow(dead_code)]
#[path = "support/fixture_pdf.rs"]
mod fixture_pdf;
#[path = "props/slug.rs"]
mod slug;
#[path = "props/sync.rs"]
mod sync;
#[path = "props/writer.rs"]
mod writer;

/// Where every property replays and saves its counterexamples.
const REGRESSIONS: &str = ".ephyra/regressions";

/// The config of every property: `tests` inputs.
fn props(tests: u64) -> Config {
    Config::default().tests(tests).regressions_dir(REGRESSIONS)
}
