//! The hand-run check of the Alternatives library (`check-alternatives`, issue #83): the content
//! rules only the network can answer. Each tool's repo must be public, not archived, pushed to
//! within the last 12 months, and still under the licence its Entry states.
//!
//! The licence is the one GitHub detected. When GitHub detected another or none (it reads one file
//! and gives up on an edited one), or when the Entry names a `licence_file`, the file itself is
//! read and must state the licence.
//!
//! One seam: [`Repos`]. The GitHub client of the Playbook sync is the real one; the tests use a fake.

use std::fs;
use std::io::Write;
use std::path::Path;

use crate::sync::{front_matter, GitHub};

/// What GitHub says about a repo.
#[derive(Clone, Debug, PartialEq)]
pub struct Facts {
    /// `owner/name` as it is now: another one than asked for when the repo moved.
    pub full_name: String,
    pub private: bool,
    pub archived: bool,
    /// The day (`YYYY-MM-DD`) of the last push.
    pub pushed: String,
    /// The licence GitHub detected, as an SPDX id (`NOASSERTION` when it could not tell).
    pub licence: Option<String>,
}

/// The repos of the tools: the seam between the check and GitHub.
pub trait Repos {
    fn facts(&self, repo: &str) -> Result<Facts, String>;
    /// The text of a file of the repo, or of the licence file GitHub found when `path` is `None`.
    fn licence_text(&self, repo: &str, path: Option<&str>) -> Result<String, String>;
}

impl Repos for GitHub {
    fn facts(&self, repo: &str) -> Result<Facts, String> {
        let bytes = self.get_repo(repo, "application/vnd.github+json")?;
        let json: serde_json::Value =
            serde_json::from_slice(&bytes).map_err(|e| format!("{repo}: {e}"))?;
        let text = |value: &serde_json::Value| value.as_str().map(str::to_owned);
        let missing = |key: &str| format!("{repo}: GitHub gave no `{key}`");
        Ok(Facts {
            full_name: text(&json["full_name"]).ok_or_else(|| missing("full_name"))?,
            private: json["private"]
                .as_bool()
                .ok_or_else(|| missing("private"))?,
            archived: json["archived"]
                .as_bool()
                .ok_or_else(|| missing("archived"))?,
            pushed: text(&json["pushed_at"])
                .and_then(|at| at.get(..10).map(str::to_owned))
                .ok_or_else(|| missing("pushed_at"))?,
            licence: text(&json["license"]["spdx_id"]),
        })
    }

    fn licence_text(&self, repo: &str, path: Option<&str>) -> Result<String, String> {
        let from = match path {
            Some(path) => format!("{repo}/contents/{path}"),
            None => format!("{repo}/license"),
        };
        let bytes = self.get_repo(&from, "application/vnd.github.raw+json")?;
        Ok(String::from_utf8_lossy(&bytes).into_owned())
    }
}

/// A tool Entry, as far as this check reads it.
struct Tool {
    entry: String,
    repo: String,
    licence: String,
    licence_file: Option<String>,
}

fn tools(root: &Path) -> Result<Vec<Tool>, String> {
    let folder = root.join("content/alternatives");
    let listing = fs::read_dir(&folder).map_err(|e| format!("read {}: {e}", folder.display()))?;
    let mut found = Vec::new();
    for file in listing {
        let path = file.map_err(|e| e.to_string())?.path();
        let entry = path
            .file_stem()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        if entry == "_index" || path.extension().is_none_or(|e| e != "md") {
            continue;
        }
        let text = fs::read_to_string(&path).map_err(|e| format!("{entry}: {e}"))?;
        let table: toml::Table = front_matter(&text)
            .ok_or_else(|| format!("{entry}: no front matter"))?
            .parse()
            .map_err(|e| format!("{entry}: {e}"))?;
        let extra = |key: &str| table.get("extra")?.get(key)?.as_str().map(str::to_owned);
        found.push(Tool {
            repo: extra("repo")
                .and_then(|url| url.strip_prefix("https://github.com/").map(str::to_owned))
                .ok_or_else(|| format!("{entry}: no GitHub `repo`"))?,
            licence: extra("licence").ok_or_else(|| format!("{entry}: no `licence`"))?,
            licence_file: extra("licence_file"),
            entry,
        });
    }
    found.sort_by(|a, b| a.entry.cmp(&b.entry));
    Ok(found)
}

/// Checks every tool of the site in `root`, one line each. `today` is `YYYY-MM-DD`. True when
/// every tool passes.
pub fn run(
    root: &Path,
    repos: &dyn Repos,
    today: &str,
    out: &mut dyn Write,
) -> Result<bool, String> {
    let tools = tools(root)?;
    let mut failed = 0;
    for tool in &tools {
        let facts = repos.facts(&tool.repo)?;
        let mut problems = repo_problems(&tool.repo, &facts, today);
        let detected = facts.licence.as_deref() == Some(tool.licence.as_str());
        let read_from = match &tool.licence_file {
            None if detected => "GitHub".to_owned(),
            file => {
                let text = repos.licence_text(&tool.repo, file.as_deref())?;
                if !states(&tool.licence, &text) {
                    problems.push(format!(
                        "its licence file does not state {} (GitHub says {})",
                        tool.licence,
                        facts.licence.as_deref().unwrap_or("none")
                    ));
                }
                file.clone()
                    .unwrap_or_else(|| "its licence file".to_owned())
            }
        };
        let line = if problems.is_empty() {
            format!(
                "ok    {}: {}, {} (from {read_from}), pushed {}",
                tool.entry, tool.repo, tool.licence, facts.pushed
            )
        } else {
            failed += 1;
            format!(
                "FAIL  {}: {}: {}",
                tool.entry,
                tool.repo,
                problems.join("; ")
            )
        };
        writeln!(out, "{line}").map_err(|e| e.to_string())?;
    }
    writeln!(
        out,
        "{} tools checked on {today}, {failed} failed",
        tools.len()
    )
    .map_err(|e| e.to_string())?;
    Ok(failed == 0)
}

/// What is wrong with a repo, licence apart.
pub fn repo_problems(repo: &str, facts: &Facts, today: &str) -> Vec<String> {
    let mut problems = Vec::new();
    if !facts.full_name.eq_ignore_ascii_case(repo) {
        problems.push(format!("the repo moved to {}", facts.full_name));
    }
    if facts.private {
        problems.push("the repo is private".to_owned());
    }
    if facts.archived {
        problems.push("the repo is archived".to_owned());
    }
    if facts.pushed.as_str() < a_year_before(today).as_str() {
        problems.push(format!("no push since {}", facts.pushed));
    }
    problems
}

/// The same day a year earlier. Days are compared as text, so 29 February needs no care.
fn a_year_before(day: &str) -> String {
    let year: i32 = day[..4].parse().expect("a YYYY-MM-DD day");
    format!("{:04}{}", year - 1, &day[4..])
}

/// Whether the text of a licence file states a licence: its name and version, or for MIT, which
/// often goes unnamed, its first words. A licence with no rule here is never read from a file.
pub fn states(licence: &str, text: &str) -> bool {
    // "License, version 3" and "License Version 3" are the same words.
    let text = text.replace(',', " ").to_lowercase();
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let has = |phrase: &str| text.contains(phrase);
    let affero = [
        "gnu affero general public license version 3",
        "agplv3",
        "agpl-3.0",
    ]
    .into_iter()
    .any(has);
    match licence {
        "MIT" => has("permission is hereby granted free of charge"),
        "Apache-2.0" => has("apache license") && has("version 2.0"),
        "MPL-2.0" => has("mozilla public license") && (has("version 2.0") || has("mpl/2.0")),
        "AGPL-3.0" => affero,
        "GPL-3.0" => !affero && has("gnu general public license") && has("version 3"),
        "GPL-2.0" => has("gnu general public license") && has("version 2"),
        _ => false,
    }
}

/// The day (`YYYY-MM-DD`, UTC) of a Unix time.
pub fn day_of(unix_seconds: u64) -> String {
    let mut days = unix_seconds / 86_400;
    let leap = |year: u64| {
        (year.is_multiple_of(4) && !year.is_multiple_of(100)) || year.is_multiple_of(400)
    };
    let mut year = 1970;
    while days >= 365 + u64::from(leap(year)) {
        days -= 365 + u64::from(leap(year));
        year += 1;
    }
    let february = 28 + u64::from(leap(year));
    let mut month = 1;
    for length in [31, february, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31] {
        if days < length {
            break;
        }
        days -= length;
        month += 1;
    }
    format!("{year:04}-{month:02}-{:02}", days + 1)
}
