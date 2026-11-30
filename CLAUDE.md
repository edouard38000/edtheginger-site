# edtheginger-site

## Working rules

- Run `just check` before pushing: formatting, lints, the tests and the real site build, the same as CI; the Clip tests need ffmpeg and ffprobe (README, Build and check).
- A content-only change (`content/videos/`, `content/playbooks/`, `static/covers/`, `static/clips/`, a Playbook's screenshots in `static/playbooks/<name>/`) goes straight to `main` after `just check`; anything else goes through a pull request (`docs/adding-content.md`, Push).
- `brand-assets/` is read and copy only: copy or process what you need into `static/`. Only `brand-assets/hero/` (the stand-in Hero generator script) is `ask` rather than `deny` in `.claude/guarded-paths`: Edouard approves each edit.

## Agent skills

### Issue tracker

Issues and specs live in GitHub Issues on edouard38000/edtheginger-site (via `gh`). See `docs/agents/issue-tracker.md`.

### Triage labels

The five default labels: `needs-triage`, `needs-info`, `ready-for-agent`, `ready-for-human`, `wontfix`. See `docs/agents/triage-labels.md`.

### Domain docs

Single-context: one `GLOSSARY.md` and `docs/adr/` at the repo root, created lazily. See `docs/agents/domain.md`.
