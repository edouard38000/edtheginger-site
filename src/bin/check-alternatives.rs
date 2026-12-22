//! `check-alternatives`: asks GitHub about every tool of the Alternatives library (see
//! `site_checks::alternatives`): `just check-alternatives`. By hand, not in `just check`, which
//! stays offline. Exit 0: every tool passes; 1: at least one does not; 2: error.

use std::path::Path;
use std::process::ExitCode;
use std::time::{SystemTime, UNIX_EPOCH};

use site_checks::alternatives::{day_of, run};
use site_checks::sync::GitHub;

fn main() -> ExitCode {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("a clock after 1970")
        .as_secs();
    let today = day_of(now);
    match run(root, &GitHub::from_env(), &today, &mut std::io::stdout()) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(message) => {
            eprintln!("check-alternatives: {message}");
            ExitCode::from(2)
        }
    }
}
