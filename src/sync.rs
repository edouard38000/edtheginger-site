//! The Playbook sync (`sync-playbooks`, issue #74): makes the site's Playbook Entries match the
//! Playbook PDFs published at the root of the playbook repo.
//!
//! Every Entry records the PDF it covers in `[extra] pdf`. A PDF that no Entry covers gets a new
//! PDF-only Entry, `content/playbooks/<slug>.md` (title = the PDF's Title, description = its
//! Subject, date = the day of the first commit that added the file), and a cover rendered from
//! the PDF's first page, `static/covers/<slug>-playbook.jpg`. An existing Entry is never changed.
//!
//! One seam: [`Listing`], the playbook repo's PDFs. [`GitHub`] is the real one; the tests use a
//! fake, so they need no network.

use std::fmt::Write as _;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

/// The repo the Playbook PDFs are published from (GitHub Pages), and its branch.
pub const PLAYBOOK_REPO: &str = "edouard38000/edtheginger-playbook";
pub const PLAYBOOK_BRANCH: &str = "main";

/// The public address of the PDFs: the playbook repo's GitHub Pages site.
pub const PDF_BASE_URL: &str = "https://edouard38000.github.io/edtheginger-playbook/";

/// The pixel size of a cover, the same as the existing Playbook covers: an A4 page 910 wide.
pub const COVER_WIDTH: u16 = 910;

/// The Playbook PDFs as published: the seam between the sync and GitHub.
pub trait Listing {
    /// The file names of the `.pdf` files at the root of the playbook repo.
    fn pdfs(&self) -> Result<Vec<String>, String>;
    /// The day (`YYYY-MM-DD`, UTC) of the first commit that added the file.
    fn first_added(&self, pdf: &str) -> Result<String, String>;
    /// The file's bytes.
    fn download(&self, pdf: &str) -> Result<Vec<u8>, String>;
}

/// The playbook repo on GitHub, through its REST API. Works without a token on the public repo;
/// sends `GITHUB_TOKEN` when it is set, for the higher rate limit.
pub struct GitHub {
    agent: ureq::Agent,
    token: Option<String>,
}

impl GitHub {
    /// Reads the token from `GITHUB_TOKEN` (ignored when empty).
    pub fn from_env() -> GitHub {
        GitHub {
            agent: ureq::Agent::new_with_defaults(),
            token: std::env::var("GITHUB_TOKEN")
                .ok()
                .filter(|token| !token.trim().is_empty()),
        }
    }

    fn get(&self, path: &str, accept: &str) -> Result<Vec<u8>, String> {
        let url = format!("https://api.github.com/repos/{PLAYBOOK_REPO}/{path}");
        let mut request = self
            .agent
            .get(&url)
            .header("User-Agent", "edtheginger-site-sync-playbooks")
            .header("Accept", accept)
            .header("X-GitHub-Api-Version", "2022-11-28");
        if let Some(token) = &self.token {
            request = request.header("Authorization", &format!("Bearer {token}"));
        }
        let mut response = request.call().map_err(|e| format!("GET {url}: {e}"))?;
        response
            .body_mut()
            .with_config()
            .limit(200 * 1024 * 1024)
            .read_to_vec()
            .map_err(|e| format!("GET {url}: {e}"))
    }

    fn get_json(&self, path: &str) -> Result<serde_json::Value, String> {
        let bytes = self.get(path, "application/vnd.github+json")?;
        serde_json::from_slice(&bytes).map_err(|e| format!("{path}: not JSON: {e}"))
    }
}

impl Listing for GitHub {
    fn pdfs(&self) -> Result<Vec<String>, String> {
        let listing = self.get_json(&format!("contents?ref={PLAYBOOK_BRANCH}"))?;
        let files = listing
            .as_array()
            .ok_or("the playbook repo's root listing is not a list")?;
        Ok(files
            .iter()
            .filter(|file| file["type"] == "file")
            .filter_map(|file| file["name"].as_str())
            .filter(|name| is_pdf(name))
            .map(str::to_owned)
            .collect())
    }

    fn first_added(&self, pdf: &str) -> Result<String, String> {
        // The commits API lists newest first; the first commit is the last one of the last page.
        let mut oldest = None;
        for page in 1.. {
            let commits = self.get_json(&format!(
                "commits?sha={PLAYBOOK_BRANCH}&path={}&per_page=100&page={page}",
                encode(pdf)
            ))?;
            let commits = commits.as_array().ok_or("the commit list is not a list")?;
            if let Some(last) = commits.last() {
                oldest = last["commit"]["author"]["date"].as_str().map(str::to_owned);
            }
            if commits.len() < 100 {
                break;
            }
        }
        let date = oldest.ok_or_else(|| format!("{pdf}: no commit added it"))?;
        day(&date).ok_or_else(|| format!("{pdf}: the commit date {date:?} is not a date"))
    }

    fn download(&self, pdf: &str) -> Result<Vec<u8>, String> {
        self.get(
            &format!("contents/{}?ref={PLAYBOOK_BRANCH}", encode(pdf)),
            "application/vnd.github.raw",
        )
    }
}

/// Percent-encodes a file name for a URL path or query.
fn encode(name: &str) -> String {
    name.bytes().fold(String::new(), |mut out, byte| {
        if byte.is_ascii_alphanumeric() || b"-._~".contains(&byte) {
            out.push(byte as char);
        } else {
            let _ = write!(out, "%{byte:02X}");
        }
        out
    })
}

/// The `YYYY-MM-DD` start of an ISO 8601 date-time, checked.
fn day(date_time: &str) -> Option<String> {
    let day = date_time.get(..10)?;
    let ok = day.bytes().enumerate().all(|(i, b)| match i {
        4 | 7 => b == b'-',
        _ => b.is_ascii_digit(),
    });
    ok.then(|| day.to_owned())
}

fn is_pdf(name: &str) -> bool {
    name.to_ascii_lowercase().ends_with(".pdf")
}

/// Lowercase ASCII letters and digits, runs of anything else turned into one hyphen, no hyphen at
/// either end: the shape of an Entry's name (`docs/adding-content.md`, Naming an Entry).
pub fn slugify(text: &str) -> String {
    let mut slug = String::new();
    for c in text.chars() {
        if c.is_ascii_alphanumeric() {
            slug.push(c.to_ascii_lowercase());
        } else if !slug.is_empty() && !slug.ends_with('-') {
            slug.push('-');
        }
    }
    slug.trim_end_matches('-').to_owned()
}

/// The Entry name for a PDF: its file name without `.pdf` and without the `-playbook` ending,
/// slugified (`hellofork-playbook.pdf` is `hellofork`).
pub fn entry_name(pdf: &str) -> String {
    let stem = if is_pdf(pdf) {
        &pdf[..pdf.len() - 4]
    } else {
        pdf
    };
    let slug = slugify(stem);
    match slug.strip_suffix("-playbook") {
        Some(name) if !name.is_empty() => name.to_owned(),
        _ if slug.is_empty() => "playbook".to_owned(),
        _ => slug,
    }
}

/// What a new PDF-only Entry says.
#[derive(Clone, Debug, PartialEq)]
pub struct NewEntry {
    pub title: String,
    /// The PDF's Subject; the `description` line is left out when there is none.
    pub description: Option<String>,
    /// `YYYY-MM-DD`.
    pub date: String,
    /// The PDF's public address.
    pub pdf: String,
    /// The cover's path under `static/`, like `covers/hellofork-playbook.jpg`.
    pub cover: String,
}

impl NewEntry {
    /// The Entry file: TOML front matter between two `+++` lines and no body (a PDF-only Playbook,
    /// Template 3 of `docs/adding-content.md`).
    pub fn render(&self) -> String {
        let mut text = String::from("+++\n");
        let _ = writeln!(text, "title = {}", toml_string(&self.title));
        let _ = writeln!(text, "date = {}", self.date);
        if let Some(description) = &self.description {
            let _ = writeln!(text, "description = {}", toml_string(description));
        }
        text.push_str("\n[extra]\n");
        let _ = writeln!(text, "pdf = {}", toml_string(&self.pdf));
        let _ = writeln!(text, "cover = {}", toml_string(&self.cover));
        text.push_str("+++\n");
        text
    }
}

/// A TOML basic string. Zola ends the front matter at the first `+++` anywhere, so a `+` in a
/// text holding `+++` is written as `+`.
fn toml_string(text: &str) -> String {
    let escape_plus = text.contains("+++");
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            '\r' => out.push_str("\\r"),
            '+' if escape_plus => out.push_str("\\u002B"),
            c if c.is_control() => {
                let _ = write!(out, "\\u{:04X}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// The front matter of an Entry, split the way Zola splits it: from the first `+++` line to the
/// next `+++`, wherever it is.
pub fn front_matter(entry: &str) -> Option<&str> {
    let rest = entry.trim_start().strip_prefix("+++")?;
    let rest = rest
        .strip_prefix("\r\n")
        .or_else(|| rest.strip_prefix('\n'))?;
    rest.find("+++").map(|end| &rest[..end])
}

/// One Playbook Entry on the site: its file and the PDF it records, if any.
struct Entry {
    file: PathBuf,
    pdf: Option<String>,
}

/// The Playbook Entries under `root/content/playbooks/`.
fn entries(root: &Path) -> Result<Vec<Entry>, String> {
    let folder = root.join("content").join("playbooks");
    let listing = fs::read_dir(&folder).map_err(|e| format!("read {}: {e}", folder.display()))?;
    let mut entries = Vec::new();
    for file in listing {
        let file = file
            .map_err(|e| format!("read {}: {e}", folder.display()))?
            .path();
        let name = file.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if !name.ends_with(".md") || name == "_index.md" {
            continue;
        }
        let text =
            fs::read_to_string(&file).map_err(|e| format!("read {}: {e}", file.display()))?;
        let table: toml::Table = front_matter(&text)
            .ok_or_else(|| format!("{}: no +++ front matter", file.display()))?
            .parse()
            .map_err(|e| format!("{}: the front matter is not TOML: {e}", file.display()))?;
        let pdf = table
            .get("extra")
            .and_then(|extra| extra.get("pdf"))
            .and_then(|pdf| pdf.as_str())
            .map(str::to_owned);
        entries.push(Entry { file, pdf });
    }
    entries.sort_by(|a, b| a.file.cmp(&b.file));
    Ok(entries)
}

/// Whether an Entry's `pdf` address is the published PDF of that file name.
fn covers(entry: &Entry, pdf: &str) -> bool {
    entry
        .pdf
        .as_deref()
        .is_some_and(|url| url.rsplit('/').next() == Some(pdf))
}

/// A published PDF with no Entry, and where its Entry and cover go.
struct Missing {
    pdf: String,
    entry: String,
    cover: String,
}

fn missing(root: &Path, listing: &dyn Listing) -> Result<Vec<Missing>, String> {
    let entries = entries(root)?;
    let mut pdfs = listing.pdfs()?;
    pdfs.sort();
    pdfs.dedup();
    let mut found = Vec::new();
    for pdf in pdfs {
        if entries.iter().any(|entry| covers(entry, &pdf)) {
            continue;
        }
        let name = entry_name(&pdf);
        let entry = format!("content/playbooks/{name}.md");
        let cover = format!("covers/{name}-playbook.jpg");
        for taken in [entry.clone(), format!("static/{cover}")] {
            if root.join(&taken).exists() {
                return Err(format!(
                    "{pdf} has no Entry, but {taken} already exists and does not record it: \
                     set `pdf = \"{PDF_BASE_URL}{pdf}\"` under [extra] in the right Entry"
                ));
            }
        }
        if found.iter().any(|m: &Missing| m.entry == entry) {
            return Err(format!("two PDFs would both get the Entry {entry}"));
        }
        found.push(Missing { pdf, entry, cover });
    }
    Ok(found)
}

/// The Title and Subject of a PDF, trimmed; `None` when absent or blank.
pub fn pdf_info(bytes: &[u8]) -> Result<(Option<String>, Option<String>), String> {
    let pdf = hayro::hayro_syntax::Pdf::new(bytes.to_vec())
        .map_err(|e| format!("not a readable PDF: {e:?}"))?;
    let text = |field: &Option<Box<[u8]>>| {
        field
            .as_deref()
            .map(pdf_text)
            .map(|text| text.trim().to_owned())
            .filter(|text| !text.is_empty())
    };
    let metadata = pdf.metadata();
    Ok((text(&metadata.title), text(&metadata.subject)))
}

/// Decodes a PDF text string: UTF-16BE or UTF-8 with their byte-order mark, else PDFDocEncoding.
pub fn pdf_text(bytes: &[u8]) -> String {
    if let Some(utf16) = bytes.strip_prefix(&[0xFE, 0xFF]) {
        let units: Vec<u16> = utf16
            .as_chunks::<2>()
            .0
            .iter()
            .map(|&pair| u16::from_be_bytes(pair))
            .collect();
        return String::from_utf16_lossy(&units);
    }
    if let Some(utf8) = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]) {
        return String::from_utf8_lossy(utf8).into_owned();
    }
    // PDFDocEncoding is Latin-1 except 0x80-0xA0 (shortcut: the rare 0x18-0x1F accents stay
    // control characters; decode them if a Title ever uses one).
    const HIGH: [char; 33] = [
        '\u{2022}', '\u{2020}', '\u{2021}', '\u{2026}', '\u{2014}', '\u{2013}', '\u{0192}',
        '\u{2044}', '\u{2039}', '\u{203A}', '\u{2212}', '\u{2030}', '\u{201E}', '\u{201C}',
        '\u{201D}', '\u{2018}', '\u{2019}', '\u{201A}', '\u{2122}', '\u{FB01}', '\u{FB02}',
        '\u{0141}', '\u{0152}', '\u{0160}', '\u{0178}', '\u{017D}', '\u{0131}', '\u{0142}',
        '\u{0153}', '\u{0161}', '\u{017E}', '\u{FFFD}', '\u{20AC}',
    ];
    bytes
        .iter()
        .map(|&b| match b {
            0x80..=0xA0 => HIGH[usize::from(b - 0x80)],
            b => char::from(b),
        })
        .collect()
}

/// The first page of a PDF as a JPEG [`COVER_WIDTH`] pixels wide, on white.
pub fn render_cover(bytes: &[u8]) -> Result<Vec<u8>, String> {
    use hayro::hayro_interpret::InterpreterSettings;
    use hayro::vello_cpu::color::palette::css::WHITE;

    let pdf = hayro::hayro_syntax::Pdf::new(bytes.to_vec())
        .map_err(|e| format!("not a readable PDF: {e:?}"))?;
    let page = pdf.pages().first().ok_or("the PDF has no page")?;
    let (width, height) = page.render_dimensions();
    if !(width >= 1.0 && height >= 1.0) {
        return Err(format!("the first page is {width} x {height} points"));
    }
    let x_scale = f32::from(COVER_WIDTH) / width;
    let target_height = (height * x_scale).round().clamp(1.0, 8000.0);
    // hayro truncates width * scale; the half pixel makes the truncation land on the target.
    let pixmap = hayro::render(
        page,
        &hayro::RenderCache::new(),
        &InterpreterSettings::default(),
        &hayro::RenderSettings::default(),
        &hayro::PixmapSettings {
            x_scale: (f32::from(COVER_WIDTH) + 0.5) / width,
            y_scale: (target_height + 0.5) / height,
            bg_color: WHITE,
        },
    );
    let mut jpeg = Vec::new();
    jpeg_encoder::Encoder::new(&mut jpeg, 90)
        .encode(
            pixmap.data_as_u8_slice(),
            pixmap.width(),
            pixmap.height(),
            jpeg_encoder::ColorType::Rgba,
        )
        .map_err(|e| format!("encode the cover: {e}"))?;
    Ok(jpeg)
}

/// The files of one new Entry, ready to write.
struct Planned {
    pdf: String,
    entry: String,
    text: String,
    cover: String,
    jpeg: Vec<u8>,
}

fn plan(listing: &dyn Listing, missing: &Missing) -> Result<Planned, String> {
    let pdf = &missing.pdf;
    let bytes = listing.download(pdf)?;
    let (title, description) = pdf_info(&bytes).map_err(|e| format!("{pdf}: {e}"))?;
    let title = title.ok_or_else(|| format!("{pdf}: the PDF has no Title"))?;
    let jpeg = render_cover(&bytes).map_err(|e| format!("{pdf}: {e}"))?;
    let date = listing.first_added(pdf)?;
    let entry = NewEntry {
        title,
        description,
        date,
        pdf: format!("{PDF_BASE_URL}{pdf}"),
        cover: missing.cover.clone(),
    };
    Ok(Planned {
        pdf: pdf.clone(),
        entry: missing.entry.clone(),
        text: entry.render(),
        cover: format!("static/{}", missing.cover),
        jpeg,
    })
}

/// Runs the sync on the site at `root`. With `check`, changes nothing and lists the PDFs with no
/// Entry. Returns whether the site was in step (check) or the sync succeeded; an error (an
/// unreadable PDF, a missing Title, GitHub unreachable) leaves every file as it was.
pub fn run(
    root: &Path,
    listing: &dyn Listing,
    check: bool,
    out: &mut dyn Write,
) -> Result<bool, String> {
    let missing = missing(root, listing)?;
    let say = |out: &mut dyn Write, line: String| {
        writeln!(out, "{line}").map_err(|e| format!("write the report: {e}"))
    };
    if missing.is_empty() {
        say(out, "Every Playbook PDF has an Entry.".to_owned())?;
        return Ok(true);
    }
    if check {
        say(
            out,
            format!("{} Playbook PDF(s) with no Entry:", missing.len()),
        )?;
        for m in &missing {
            say(out, format!("  {} -> {}", m.pdf, m.entry))?;
        }
        return Ok(false);
    }
    // Read every PDF before writing anything, so a bad one leaves the site as it was.
    let planned = missing
        .iter()
        .map(|m| plan(listing, m))
        .collect::<Result<Vec<_>, _>>()?;
    for p in &planned {
        for (path, bytes) in [(&p.cover, p.jpeg.as_slice()), (&p.entry, p.text.as_bytes())] {
            let file = root.join(path);
            fs::write(&file, bytes).map_err(|e| format!("write {}: {e}", file.display()))?;
        }
        say(
            out,
            format!("Added {} and {} for {}", p.entry, p.cover, p.pdf),
        )?;
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entry_names_follow_the_pdf_names() {
        assert_eq!(entry_name("hellofork-playbook.pdf"), "hellofork");
        assert_eq!(entry_name("fake-customers-playbook.pdf"), "fake-customers");
        assert_eq!(entry_name("playbook.pdf"), "playbook");
        assert_eq!(entry_name("My Guide.PDF"), "my-guide");
        assert_eq!(entry_name(".pdf"), "playbook");
    }

    #[test]
    fn pdf_text_decodes_the_three_encodings() {
        assert_eq!(
            pdf_text(b"HELLOFORK \x85 SETUP"),
            "HELLOFORK \u{2013} SETUP"
        );
        assert_eq!(pdf_text(b"\xFE\xFF\x00H\x00\xE9"), "H\u{e9}");
        assert_eq!(pdf_text(b"\xEF\xBB\xBFcaf\xC3\xA9"), "caf\u{e9}");
    }

    #[test]
    fn day_takes_the_date_of_a_github_timestamp() {
        assert_eq!(day("2026-12-03T20:40:29Z").as_deref(), Some("2026-12-03"));
        assert_eq!(day("yesterday"), None);
    }
}
