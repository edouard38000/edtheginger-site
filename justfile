# One command builds the site and runs every check: `just check`.

# The Ephyra property tests (tests/props.rs) run on a fixed seed, so a rare case can't fail an
# unrelated pull request. A run that sets EPHYRA_SEED itself (a nightly random run) keeps its own.
export EPHYRA_SEED := env_var_or_default("EPHYRA_SEED", "74")

# Formatting, lints, the test suite (builds the site from fixture Entries), then the real site.
check: fmt-check clippy test clip-test build

# Build the real site into public/ (also checks internal links).
build:
    zola check --skip-external-links
    zola build

# Serve the real site locally with live reload.
serve:
    zola serve

test:
    cargo test

clippy:
    cargo clippy --all-targets -- -D warnings

fmt-check:
    cargo fmt --check

fmt:
    cargo fmt

# The Clip command (scripts/clip, its own crate): formatting, lints and its test, which makes a
# Clip from a generated video. Needs ffmpeg and ffprobe.
clip-test:
    cargo fmt --check --manifest-path scripts/clip/Cargo.toml
    cargo clippy --manifest-path scripts/clip/Cargo.toml --all-targets -- -D warnings
    cargo test --manifest-path scripts/clip/Cargo.toml

# The Playbook sync reads edouard38000/edtheginger-playbook (with GITHUB_TOKEN when set).

# Add an Entry and a cover for each published Playbook PDF with none; --check changes nothing.
sync-playbooks *args:
    cargo run --quiet --bin sync-playbooks -- {{args}}
