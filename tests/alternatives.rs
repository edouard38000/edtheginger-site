//! The Alternatives library: the paid apps with their free tools and the calculator, the page of
//! each paid app, category and tool, what is left without JavaScript, the calculator's sums (static/js/alternatives.js, run in Node), and the
//! hand-run check of the repos (src/alternatives.rs) against a fake GitHub.

use std::collections::BTreeMap;
use std::process::Command;
use std::sync::OnceLock;

use site_checks::alternatives::{run, states, Facts, Repos};
use site_checks::{Site, SUB_PATH_BASE_URL};

const ROOT: &str = env!("CARGO_MANIFEST_DIR");

fn site() -> &'static Site {
    static SITE: OnceLock<Site> = OnceLock::new();
    SITE.get_or_init(Site::build)
}

/// Text with every run of spaces and line breaks as one space.
fn flat(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn flat_texts(path: &str, selector: &str) -> Vec<String> {
    let page = site().page(path);
    page.texts(selector).iter().map(|t| flat(t)).collect()
}

/// Each paid app with its price and what to use instead: tools that need no server first. The best
/// known apps, `first` in the section's front matter, would lead; the fixtures are none of them.
#[test]
fn the_page_lists_every_paid_app_with_its_price_and_its_free_tools() {
    assert_eq!(
        flat_texts("alternatives/", "#apps > .sub .sub__pick"),
        [
            "Paper Notes $12.50 a month",
            "Slow Mail \u{20ac}6.66 a month",
            "Box & Co $8 a month",
            "Mystery Suite price not confirmed",
        ]
    );
    assert_eq!(
        flat_texts("alternatives/", "#apps > .sub .sub__free"),
        [
            "Free: Eds Planner, Quick Notes",
            "Free: Eds Fork, Home Server (needs a server)",
            "Free: Quick Notes",
            "Free: Sketch Pad",
        ]
    );
}

#[test]
fn every_tool_is_on_the_page_under_its_category() {
    assert_eq!(
        flat_texts("alternatives/", "#tools .cat__tools a"),
        [
            "Sketch Pad",
            "Quick Notes",
            "Home Server",
            "Eds Planner",
            "Eds Fork"
        ],
        "the categories in the order of config.toml"
    );
    assert_eq!(site().page("alternatives/").count("#tools .cat__name a"), 5);
}

#[test]
fn a_fork_credits_its_upstream_and_is_never_called_his() {
    let page = site().page("alternatives/");
    assert_eq!(page.texts(".gold__name"), ["Eds Fork", "Eds Planner"]);
    let own = flat_texts("alternatives/", ".gold__tool");
    assert!(!own[1].contains("My version of"), "{own:?}");
    assert!(
        own[0].ends_with("My version of upstream/project."),
        "{own:?}"
    );
    let fork = site().page("alternatives/eds-fork/");
    assert_eq!(
        fork.attributes(".alt-credit a", "href"),
        ["https://github.com/upstream/project"]
    );
    assert!(!fork.texts("main").concat().contains("Made by"));
}

#[test]
fn a_tool_page_says_what_it_takes_and_what_it_lacks() {
    let facts = flat_texts("alternatives/home-server/", ".alt-fact");
    for expected in [
        "Setup Run it on a server. That means a computer that stays on,",
        "Cost The software is free. Fixture: a server from a few euros a month.",
        "What you lose Fixture: it does less.",
        "Not for Fixture: large teams.",
        "Licence AGPL-3.0, open source.",
        "Slow Mail Slow Mail costs €6.66 a month (Personal, paid by the year). That is €79.90 a \
         year. Price from its own page, checked on 15 January 2026.",
    ] {
        assert!(
            facts.iter().any(|fact| fact.starts_with(expected)),
            "{expected:?} in {facts:#?}"
        );
    }
    let page = site().page("alternatives/quick-notes/");
    assert_eq!(
        page.attributes(".tool__go a", "href"),
        [
            "https://example.com/tool",
            "https://github.com/fixture/tool"
        ]
    );
    let own = site().page("alternatives/eds-planner/");
    assert_eq!(
        own.attributes(".tool__go a", "href"),
        [
            "https://example.com/playbooks/inbox-zero-playbook.pdf",
            "https://github.com/edouard38000/eds-planner"
        ],
        "his own links to its Playbook first; a site that is the repo is not linked twice"
    );
    // The clicks that are counted: to a free app or its code, not to a Playbook.
    assert_eq!(page.count(".tool__go a[data-event=free-app]"), 2);
    assert_eq!(own.count(".tool__go a[data-event=free-app]"), 1);
}

#[test]
fn each_paid_app_has_a_page_with_its_tools_and_its_price() {
    let page = site().page("alternatives-to/paper-notes/");
    assert_eq!(
        page.texts("title"),
        ["Free alternatives to Paper Notes | Edouard the Ginger"]
    );
    assert_eq!(page.texts(".term__kicker"), ["Free alternatives to"]);
    assert_eq!(page.texts("h1"), ["Paper Notes"]);
    assert_eq!(
        page.texts(".alt-tool__title"),
        ["Eds Planner", "Quick Notes"]
    );
    assert_eq!(
        flat_texts("alternatives-to/paper-notes/", ".term__head .lead"),
        ["Paper Notes costs $12.50 a month (Plus). That is $150 a year. Price from its own page, checked on 15 January 2026."]
    );
    assert_eq!(
        page.attributes(".term__head .lead a", "href"),
        ["https://example.com/paper-notes/pricing"]
    );
    assert_eq!(
        flat_texts("alternatives-to/mystery-suite/", ".term__head .lead"),
        ["No price here: Mystery Suite's own pricing page did not give one that could be confirmed."]
    );
    assert_eq!(
        site().page("alternatives-to/box-co/").texts("h1"),
        ["Box & Co"]
    );
}

#[test]
fn each_category_has_a_page_with_its_tools() {
    let page = site().page("alternatives-for/office-and-writing/");
    assert_eq!(page.texts("h1"), ["Office and writing"]);
    assert_eq!(page.texts(".alt-tool__title"), ["Home Server"]);
    assert_eq!(site().page("alternatives-for/").count(".alt-index a"), 5);
    assert_eq!(site().page("alternatives-to/").count(".alt-index a"), 4);
}

/// Without the script the page is what Zola wrote: every paid app and every tool shows, and only
/// what needs the script is hidden.
#[test]
fn without_javascript_the_whole_list_reads_and_every_link_works() {
    let page = site().page("alternatives/");
    assert_eq!(page.count("#apps > .sub"), 4);
    assert_eq!(page.count("#apps [hidden]"), 0);
    let needs_script =
        "[data-needs-js][hidden], [data-needs-js] [hidden], [data-savings-more][hidden]";
    assert_eq!(
        page.count("main [hidden]"),
        page.count(needs_script),
        "only the search box, the bill and \"Show all\" are hidden"
    );
    let base = format!("{SUB_PATH_BASE_URL}/");
    let links = page.attributes("main :is(#apps, #tools, .gold) a", "href");
    assert!(links.len() >= 5 + 5 + 2 + 5, "{links:?}");
    for link in links {
        let path = link
            .strip_prefix(&base)
            .unwrap_or_else(|| panic!("{link} is a page of the site"));
        assert!(site().has_file(&format!("{path}index.html")), "{link}");
    }
}

#[test]
fn search_engines_find_the_pages() {
    let tool = site().page("alternatives/quick-notes/");
    assert_eq!(
        tool.texts("title"),
        ["Quick Notes: free alternative to Paper Notes and Box & Co | Edouard the Ginger"]
    );
    assert_eq!(
        tool.attributes("[itemscope]", "itemtype"),
        [
            "https://schema.org/SoftwareApplication",
            "https://schema.org/Offer"
        ]
    );
    assert_eq!(tool.attributes("[itemprop=price]", "content"), ["0"]);
    for path in [
        "alternatives/",
        "alternatives/quick-notes/",
        "alternatives-to/slow-mail/",
    ] {
        let page = site().page(path);
        assert_eq!(
            page.attributes("link[rel=canonical]", "href"),
            [format!("{SUB_PATH_BASE_URL}/{path}")]
        );
        assert!(!page.attributes("meta[name=description]", "content")[0].is_empty());
    }
    assert!(site()
        .file("sitemap.xml")
        .contains("/alternatives-to/slow-mail/"));
}

/// The calculator offers the paid apps with a confirmed price, each with what it costs a year.
#[test]
fn the_calculator_leaves_out_a_paid_app_with_no_price() {
    let page = site().page("alternatives/");
    let apps: Vec<_> = page
        .attributes("#apps input", "value")
        .into_iter()
        .zip(page.attributes("#apps input", "data-year-cents"))
        .zip(page.attributes("#apps input", "data-currency"))
        .map(|((app, cents), currency)| format!("{app} {cents} {currency}"))
        .collect();
    assert_eq!(
        apps,
        [
            "paper-notes 15000 USD",
            "slow-mail 7990 EUR",
            "box-co 9600 USD"
        ]
    );
    assert_eq!(page.count("#apps label"), 3, "nothing to tick without one");
}

/// Runs an expression in Node with the functions of static/js/alternatives.js in scope.
fn node(expression: &str) -> String {
    let script = format!(
        "const {{yearly, matches}} = require('{ROOT}/static/js/alternatives.js'); \
         process.stdout.write(String({expression}))"
    );
    let output = Command::new("node")
        .args(["-e", &script])
        .output()
        .expect("run node (it must be on the PATH)");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn the_calculator_adds_up_whole_cents_one_sum_per_currency() {
    let app = |currency: &str, cents: u64| format!("{{currency:'{currency}',yearCents:{cents}}}");
    for (apps, expected) in [
        (vec![app("USD", 14_400)], "$144"),
        (vec![app("USD", 15_000), app("USD", 9_600)], "$246"),
        (
            vec![app("USD", 15_000), app("EUR", 7_990), app("USD", 9_600)],
            "$246 + €79.90",
        ),
        (vec![app("EUR", 146_124), app("EUR", 1)], "€1,461.25"),
        // In floating-point euros this sum is 0.30000000000000004.
        (vec![app("EUR", 10), app("EUR", 20)], "€0.30"),
        (vec![], ""),
    ] {
        assert_eq!(node(&format!("yearly([{}])", apps.join(","))), expected);
    }
}

#[test]
fn the_search_finds_every_word_in_any_order_whatever_the_accents() {
    let text = "'AppFlowy Notion Notes and study'";
    for (query, found) in [
        ("", true),
        ("notion", true),
        ("  NOTES   app ", true),
        ("nötion", true),
        ("notion figma", false),
    ] {
        assert_eq!(
            node(&format!("matches('{query}', {text})")),
            found.to_string(),
            "{query:?}"
        );
    }
}

/// The real library: big enough to be worth a page, and no paid app left without a tool.
#[test]
fn the_real_library_holds_at_least_forty_tools_and_no_unused_paid_app() {
    let mut replaced = Vec::new();
    let mut tools = 0;
    for file in std::fs::read_dir(format!("{ROOT}/content/alternatives")).unwrap() {
        let path = file.unwrap().path();
        if path.ends_with("_index.md") {
            continue;
        }
        tools += 1;
        let text = std::fs::read_to_string(&path).unwrap();
        let table: toml::Table = text.split("+++").nth(1).unwrap().parse().unwrap();
        for name in table["taxonomies"]["alternatives-to"].as_array().unwrap() {
            replaced.push(name.as_str().unwrap().to_owned());
        }
    }
    assert!(tools >= 40, "{tools} tools");
    let data: toml::Table = std::fs::read_to_string(format!("{ROOT}/data/paid-apps.toml"))
        .unwrap()
        .parse()
        .unwrap();
    for app in data["app"].as_array().unwrap() {
        let name = app["name"].as_str().unwrap();
        assert!(
            replaced.iter().any(|r| r == name),
            "{name} in data/paid-apps.toml is replaced by no tool"
        );
    }
}

// --- The hand-run check of the repos --------------------------------------------------------------

/// A GitHub that answers what the test says.
struct Fake(BTreeMap<&'static str, (Facts, &'static str)>);

impl Repos for Fake {
    fn facts(&self, repo: &str) -> Result<Facts, String> {
        let known = self.0.get(repo).ok_or(format!("{repo}: 404"))?;
        Ok(known.0.clone())
    }
    fn licence_text(&self, repo: &str, _path: Option<&str>) -> Result<String, String> {
        Ok(self.0[repo].1.to_owned())
    }
}

fn healthy(repo: &str, licence: Option<&str>) -> Facts {
    Facts {
        full_name: repo.to_owned(),
        private: false,
        archived: false,
        pushed: "2026-06-01".to_owned(),
        licence: licence.map(str::to_owned),
    }
}

/// Runs the check on one tool, `fixture/tool` under `licence`, and gives back whether it passed
/// and what it printed.
fn check_one(licence: &str, more: &str, facts: Facts, text: &'static str) -> (bool, String) {
    let root = tempfile::tempdir().unwrap();
    let folder = root.path().join("content/alternatives");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("_index.md"), "+++\n+++\n").unwrap();
    std::fs::write(
        folder.join("tool.md"),
        format!(
            "+++\n[extra]\nlicence = \"{licence}\"\nrepo = \"https://github.com/fixture/tool\"\n{more}+++\n"
        ),
    )
    .unwrap();
    let fake = Fake(BTreeMap::from([("fixture/tool", (facts, text))]));
    let mut out = Vec::new();
    let passed = run(root.path(), &fake, "2026-12-22", &mut out).unwrap();
    (passed, String::from_utf8(out).unwrap())
}

#[test]
fn a_public_active_repo_under_its_licence_passes() {
    let (passed, out) = check_one("MIT", "", healthy("fixture/tool", Some("MIT")), "");
    assert!(passed, "{out}");
    assert!(
        out.contains("1 tools checked on 2026-12-22, 0 failed"),
        "{out}"
    );
}

#[test]
fn a_repo_that_breaks_a_rule_fails() {
    let good = || healthy("fixture/tool", Some("MIT"));
    for (facts, problem) in [
        (
            Facts {
                archived: true,
                ..good()
            },
            "the repo is archived",
        ),
        (
            Facts {
                private: true,
                ..good()
            },
            "the repo is private",
        ),
        (
            Facts {
                pushed: "2025-12-21".to_owned(),
                ..good()
            },
            "no push since 2025-12-21",
        ),
        (
            Facts {
                full_name: "other/tool".to_owned(),
                ..good()
            },
            "the repo moved to other/tool",
        ),
        (
            Facts {
                licence: Some("BUSL-1.1".to_owned()),
                ..good()
            },
            "its licence file does not state MIT (GitHub says BUSL-1.1)",
        ),
    ] {
        let (passed, out) = check_one("MIT", "", facts, "Business Source License 1.1");
        assert!(!passed && out.contains(problem), "{problem:?} in {out}");
    }
    let (passed, out) = check_one(
        "MIT",
        "",
        Facts {
            pushed: "2025-12-22".to_owned(),
            ..good()
        },
        "",
    );
    assert!(passed, "12 months to the day still passes: {out}");
}

#[test]
fn a_licence_github_cannot_tell_is_read_from_the_file() {
    let text =
        "Fixture preface.\n  GNU AFFERO GENERAL PUBLIC LICENSE\n   Version 3, 19 November 2007";
    let unknown = || healthy("fixture/tool", Some("NOASSERTION"));
    let (passed, out) = check_one("AGPL-3.0", "", unknown(), text);
    assert!(passed && out.contains("(from its licence file)"), "{out}");
    let (passed, _) = check_one("GPL-3.0", "", unknown(), text);
    assert!(!passed, "the AGPL is not the GPL");
    // A named file is read even when GitHub is sure: it may have read another one.
    let (passed, _) = check_one(
        "MIT",
        "licence_file = \"COPYING\"\n",
        healthy("fixture/tool", Some("MIT")),
        text,
    );
    assert!(!passed);
}

#[test]
fn a_licence_is_read_as_people_write_it_and_never_guessed() {
    // The words of the real files of Anki and Joplin.
    assert!(states(
        "AGPL-3.0",
        "licensed under the GNU Affero General Public License, version 3 or\nlater"
    ));
    assert!(states("AGPL-3.0", "under the AGPL-3.0-or-later License"));
    assert!(!states("BSD-3-Clause", "BSD 3-Clause License"));
    assert!(!states("GPL-3.0", "GNU General Public License, version 2"));
    assert!(!states("MPL-2.0", ""));
}
