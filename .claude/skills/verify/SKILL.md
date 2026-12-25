---
name: verify
description: Verify a change to edtheginger-site before opening a pull request. Runs `just check` (fmt, clippy, the tests, the Clip test and the real site build, as CI does), then builds the real site with the network cut off, serves it on 127.0.0.1 and drives every page in a browser with agent-browser, checking that each renders with its own assets and fits a phone, that a visitor can sign up, add up a bill and copy the partnership email, that the nav works, and that every internal link and asset answers. Prints a block to paste as the pull request's Evidence. Use it whenever you are about to open or update a pull request here, or are asked to verify, check or try out a change.
---

# verify (edtheginger-site)

Run it before you open a pull request, and again after each fix round, from the repo root of your worktree:

```bash
bash .claude/skills/verify/verify.sh
```

Commit first, so the Evidence names the commit you push. Name stages to run only those: `verify.sh check` (what `.claude/test-command` runs when a builder stops) or `verify.sh site`.

Needs `just`, `zola`, `ffmpeg`/`ffprobe` (the Clip test), `jq`, `curl`, `python3` (the static file server) and `agent-browser` (`agent-browser skills get core` explains it). Every step has a 20-minute limit (`VERIFY_TIME_LIMIT`, in seconds) that kills its whole process group.

## What it runs

| Stage | What |
| --- | --- |
| `check` | `just check`: `cargo fmt --check`, clippy, `cargo test` (builds the site from fixture Entries), the Clip command's checks and the real `zola check` and `zola build`. Cargo goes through the machine's compile queue |
| `site` | the real site, offline, in a browser (below) |

The `site` stage:

- builds the site with `zola build` inside the network sandbox, into a temporary directory, with `--base-url http://127.0.0.1:<port>` so every internal link and asset points at the local copy;
- inside the same sandbox, checks that `curl` cannot reach 1.1.1.1 or example.com, serves the build with `python3 -m http.server` on 127.0.0.1, and opens every page (every `index.html`) in agent-browser's Chrome at 390 x 844. A page passes when it has a title and an `h1`, its stylesheet applied, no sideways scroll, no broken image, no asset from another host, no request that left 127.0.0.1, no 4xx or 5xx, and no JavaScript error;
- signs up from the home page. The network is cut off, so the server never answers: the page must say so and keep the address;
- copies the partnership email from the home page and checks it is the one in `config.toml`;
- ticks an app in dollars and one in euros on the Free tools page, and checks the total against `data/paid-apps.toml`, added up apart by `bill.py`. It can't tell whether a price in that file is still the app's price: its pricing page says that;
- from the home page at 1440 px, clicks Ed's Daily, Free tools, Playbooks, Real or BS and Videos in the panel and checks each lands on its page with its heading;
- opens the page behind the email's "Copy prompt" button with a repo in its address, and checks the repo is in the prompt and the Copy button answers;
- fetches every distinct internal link and asset the pages name (images, clips, posters, fonts, scripts, styles, page links) and expects 200.

Outbound links (Instagram, TikTok, the Playbook PDFs) are not followed: they are only checked not to be loaded by the page. The `/favicon.ico` request Chrome makes on its own is ignored.

## What it can't touch

- On macOS the `site` stage runs under `sandbox-exec` with outbound connections and name lookups denied (loopback allowed); on Linux in a network namespace with loopback only (`unshare`). Chrome runs with `--no-sandbox` there, since its own sandbox cannot start inside either. Where neither sandbox works, or agent-browser is missing, the stage is a skip, never a pass.
- The `site` stage builds into a temporary directory; `check` writes `public/`, as `just check` always does. The run fails if `HEAD` or `git status` changed. The browser session, the server and the temporary directory are removed when it ends.

## Evidence

The run ends with a fenced block under `---- paste into the pull request's Evidence ----`. Paste that block, unchanged, into the pull request's Evidence section. A skip is never a pass: a run with one ends `Result: INCOMPLETE`. If anything failed, fix it and run again; do not open the pull request on a FAIL. If you cannot fix a failure, say so in the pull request and keep the block as it is.

Use `Verified-by: verify` as your commits' trailer when every stage passed on the commit you push.

## Changing this skill

This folder is a protected path (`.claude/**`): a pull request that changes it needs the owner's yes. When `justfile` or `.github/workflows/site.yml` changes how the site is checked or built, change `verify.sh` in the same pull request.
