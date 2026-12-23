# edtheginger-site

Personal website of edouardtheginger: the Real or BS list, the Playbooks, the Videos, Ed's Daily (the
signup and every Edition) and the Alternatives library (free tools to use instead of paid apps).
Served at <https://edtheginger.com/>.

Static site, generated with [Zola](https://www.getzola.org/). Templates and CSS, plus small self-hosted
scripts: one on the Videos page (`static/js/videos.js`, showing one Format at a time; the page works without
it), one on the Alternatives page (`static/js/alternatives.js`, the search box, the categories in place and
the savings calculator; without it the whole list still reads), one on the Playbook pages (`static/js/playbook.js`, for the Copy buttons; hidden without it),
one on Ed's Daily's Install page (`static/js/install.js`, putting the repo of the address in the prompt; without it the prompt keeps its blank),
two for Ed's Daily (`static/js/crt.js`, drawing the CRT screen, and `static/js/eds-daily.js`, the signup form, the
channels and the Copy buttons; without them the picture is a plain photo, every channel shows and the form still posts) and
two on the home page (`static/js/hero.js`, pausing the Hero video out of view, and `static/js/wheel.js`,
turning the Wheel by itself and by hand, lifting a card on hover or focus and playing its Clips;
without them the Hero still plays and the Wheel holds still, its buttons hidden):
no third-party scripts, fonts self-hosted. The words used here are defined in [`GLOSSARY.md`](GLOSSARY.md).

## Build and check

You need Rust (cargo, clippy, rustfmt), Node (a few checks run the site's scripts in it), Zola 0.23.6 and [just](https://just.systems/)
(`brew install zola just`). CI pins the same Zola version in `.github/workflows/site.yml`.

```sh
just check
```

That one command checks formatting and lints, runs the Rust test suite (which builds the site from
the fixture Entries and asserts on the generated pages), checks internal links and builds the real
site into `public/`. `just serve` previews the real site locally.

Pull requests are reviewed, and merged when clean, by the review loop
(`.github/workflows/review.yml`, [edouard38000/review-loop](https://github.com/edouard38000/review-loop) v7).

The task runner is a `justfile` and not Rust code because it only chains four commands; `just`
itself is a Rust tool.

## Layout

| Path | What it holds |
| --- | --- |
| `config.toml` | Site settings: the one `base_url`, the Formats, the categories and licences of the Alternatives library, the Dock links (`[extra.dock]`) |
| `content/videos/*.md`, `content/playbooks/*.md`, `content/alternatives/*.md` | The real Entries |
| `data/paid-apps.toml` | The paid apps the free tools replace, each with its price once |
| `content/_index.md`, `content/real-or-bs.md`, `content/*/_index.md` | The pages (not Entries) |
| `static/covers/` | Cover images of the real Entries |
| `static/fonts/` | Montserrat, copied from `brand-assets/fonts/`; Outfit (SIL OFL 1.1), for the Alternatives library only |
| `templates/base.html`, `templates/partials/dock.html` | Base layout and the Dock, shared by every page |
| `templates/{index,real-or-bs,playbooks,videos}.html` | One template per page |
| `templates/playbook.html`, `templates/components/playbook-page.html` | A Playbook page, and the components its Markdown is written with |
| `templates/{alternatives,alternative,taxonomy_single,taxonomy_list}.html`, `templates/components/alternatives.html` | The Alternatives library: the list, a tool, a paid app or category, and the index of each |
| `content/daily/_index.md`, `templates/daily.html`, `templates/partials/eds-daily.html` | Ed's Daily: the signup, the four channels of the newest Edition and the list of every Edition. The home page shows the same screen |
| `content/daily/editions/<date>.md`, `templates/daily-edition.html` | One Edition each, at `/daily/<date>/`. eds-daily writes them (`eds-daily archive`), nobody by hand; `tests/fixtures/editions/` shows the format |
| `content/daily/{check-your-inbox,confirmed,link-expired}.md`, `templates/daily-page.html` | The pages the signup and its emails lead to |
| `static/js/{crt,eds-daily}.js`, `static/daily/crt/` | The CRT screen and its pictures (credits in ADR 0005) |
| `templates/daily-install.html`, `static/js/install.js` | Ed's Daily's Install page, where the email's "Copy prompt" buttons lead |
| `static/daily/assets/` | The pictures of Ed's Daily's emails. Emails already sent load them from here, so none is ever renamed or deleted |
| `static/playbooks/<name>/`, `static/playbooks/stickers/` | Screenshots of a Playbook page; the stickers the Playbook pages share |
| `sass/_tokens.scss`, `_fonts.scss`, `_base.scss`, `_dock.scss` | Shared styles; brand tokens are CSS custom properties |
| `sass/pages/_{home,real-or-bs,playbooks,videos,daily}.scss` | One stylesheet partial per page |
| `sass/pages/_playbook.scss`, `sass/pages/_alternatives.scss` | The Playbook pages; the pages of the Alternatives library |
| `src/lib.rs` | The check harness: fixture Entries in, built pages out |
| `src/alternatives.rs`, `src/bin/check-alternatives.rs` | `just check-alternatives`: asks GitHub whether each tool's repo is public, alive and under its stated licence. By hand, with `GITHUB_TOKEN=$(gh auth token)`: it needs the network |
| `tests/skeleton.rs` | Checks on what every page shares |
| `tests/{home,real_or_bs,playbooks,videos,alternatives,eds_daily,daily}.rs` | One test file per page (`daily.rs` is the Install page) |
| `tests/fixtures/` | Fixture Entries and covers; the checks on the pages never build the real Entries. The fixture Playbook page (`tests/fixtures/playbook-pages/`) is added only by the checks that use it |
| `tests/adding_content.rs`, `tests/bad-entries/` | Checks that a broken Entry is refused, with one bad Entry per refusal; one check reads the real Entries for a missing date |
| `templates/components/validate.html` | The refusals; `templates/entry.html` and every page that lists Entries use them |
| `docs/adding-content.md` | The guide to adding a Video, a Playbook or a free tool |
| `docs/domain.md` | The DNS records for edtheginger.com and the switch-over steps |
| `static/CNAME`, `tests/domain.rs` | The custom domain, and the checks that it matches `base_url` |
| `brand-assets/` | Source files for the look. Read and copy only |

A change to one page touches its template, its stylesheet partial and its test file.

Every internal link and asset address comes from `base_url`: use `get_url(path="@/videos/_index.md")`
for pages and `get_url(path="covers/x.png")` for static files in templates, and addresses relative
to `main.css` in styles. Never write a link starting with `/`.

## Ed's Daily's signup

`eds_daily_subscribe` in `config.toml` is the address the signup form posts to. While it is empty the
pages say the signup opens soon and show no form.

## Entries

An Entry is one Markdown file with TOML front matter: a Video in `content/videos/<name>.md`, a
Playbook in `content/playbooks/<name>.md`, a free tool in `content/alternatives/<name>.md`. A Video has no body. A Playbook page has its whole
Playbook as the body, in Markdown with the components of `templates/components/playbook-page.html`;
a PDF-only Playbook has no body and a `pdf` address. Adding the file (and its cover in
`static/covers/`, and a Playbook page's screenshots in `static/playbooks/<name>/`) is the only step
needed.

[`docs/adding-content.md`](docs/adding-content.md) is the guide: copy-paste templates, naming, the
cover, and what each refusal message means. A broken Entry is refused by `just check` and by CI, so
it never deploys. The refusals are in `templates/components/validate.html` (every Entry is rendered
through `templates/entry.html`, and a page that reads the Entries starts with
`{{<validate.entries formats={config.extra.formats} />}}` so the refusal is printed whichever page
Zola renders first), plus one Rust check for a missing date in `src/lib.rs`; their
tests are `tests/adding_content.rs` with one bad Entry each in `tests/bad-entries/`.

A Playbook with a body is a page of its own, at `/playbooks/<name>/` (`templates/playbook.html`), and
its cards link to it. Every other Entry has no page of its own: Videos link out to TikTok and
Instagram, PDF-only Playbooks to their PDF. Zola still writes an address per Entry
(`/videos/<name>/`), which sends the visitor to the page that lists it.

## Deploy

`.github/workflows/site.yml` runs `just check` on every pull request and every push to `main`, and
on `main` deploys `public/` to GitHub Pages. In the repo settings, Pages must have
"GitHub Actions" as its source. `gh workflow run site.yml --ref main` rebuilds and redeploys `main`
by hand.

The site is served at <https://edtheginger.com/>. Three things hold the address: `base_url` in
`config.toml` (every link is built from it), `static/CNAME` (kept in step with it by
`tests/domain.rs`) and the custom domain set in the repo's Pages settings. With a GitHub Actions
deploy, the Pages settings are what actually serve the domain; GitHub ignores the CNAME file. The
DNS records at Porkbun and the switch-over order are in [`docs/domain.md`](docs/domain.md).

## Playbook sync

`.github/workflows/playbook-sync.yml` puts every newly published Playbook on the site by itself.
Every day at 04:17 UTC it runs `just sync-playbooks` on `main`: for each PDF at the root of
[edtheginger-playbook](https://github.com/edouard38000/edtheginger-playbook) with no Entry, it adds
a PDF-only Entry and a cover. It reads that repo with the workflow's own token, so the Playbook
repo must stay public. When it added something, it runs `just check`, commits the new files
to `main` as `github-actions[bot]` ("Playbook sync: add <names>") and deploys the site by calling
the Site workflow on `main` (a push made by a workflow starts no other workflow). When nothing
is missing it commits nothing, deploys nothing and ends green.

Run it by hand with `gh workflow run playbook-sync.yml --ref main` (or "Run workflow" on the
Actions tab), and follow it with `gh run watch`. A run started from any other branch does nothing.

When it fails, nothing was committed unless the failure is in the Deploy job:

- **Add the missing Playbooks** failed: a PDF has no Title or cannot be read, or GitHub could not be
  reached. Run `just sync-playbooks` locally to see the message, then fix the PDF in the Playbook
  repo or add the Entry by hand (`docs/adding-content.md`).
- **Build the site and run the checks** failed: the new Entry is refused. Run
  `just sync-playbooks && just check` locally, fix the Entry, and push it to `main` yourself.
- **Commit and push to main** failed: `main` moved during the run, or the push was refused (see
  the log). Run it again.
- **Deploy** failed: the commit is on `main` but not live. Run `gh workflow run site.yml --ref main`.

GitHub turns a scheduled workflow off after 60 days without activity in the repo; turn it back on
from the Actions tab.
