//! `sync-playbooks [--check]`: adds an Entry and a cover for every published Playbook PDF that
//! has no Entry (see `site_checks::sync`), in the checkout it was built from: `just sync-playbooks`.
//! Exit 0: in step (or the Entries were added); 1: `--check` found PDFs with no Entry; 2: error,
//! nothing written.

use std::path::Path;
use std::process::ExitCode;

use site_checks::sync::{run, GitHub};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let check = match args.as_slice() {
        [] => false,
        [flag] if flag == "--check" => true,
        _ => {
            eprintln!("usage: sync-playbooks [--check]");
            return ExitCode::from(2);
        }
    };
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    match run(root, &GitHub::from_env(), check, &mut std::io::stdout()) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(message) => {
            eprintln!("sync-playbooks: {message}");
            ExitCode::from(2)
        }
    }
}
