//! Fixture Playbook PDFs and a fake listing of the playbook repo, for the sync tests: no network.

use std::cell::Cell;
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use site_checks::sync::Listing;

/// The orange of the Playbook covers, painted over the whole fixture page.
pub const ORANGE: [u8; 3] = [0xC6, 0x3B, 0x00];

/// A one-page A4 PDF painted orange with black HELLO in Helvetica at the top, with the given Title and Subject (UTF-16BE, so any text).
pub fn pdf(title: Option<&str>, subject: Option<&str>) -> Vec<u8> {
    let hex = |text: &str| {
        let mut out = String::from("<FEFF");
        for unit in text.encode_utf16() {
            let _ = write!(out, "{unit:04X}");
        }
        out.push('>');
        out
    };
    let mut info = String::new();
    if let Some(title) = title {
        let _ = write!(info, "/Title {} ", hex(title));
    }
    if let Some(subject) = subject {
        let _ = write!(info, "/Subject {} ", hex(subject));
    }
    let content =
        "0.776 0.231 0 rg 0 0 595.28 841.89 re f BT 0 g /F1 96 Tf 40 700 Td (HELLO) Tj ET";
    let objects = [
        "<< /Type /Catalog /Pages 2 0 R >>".to_owned(),
        "<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_owned(),
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595.28 841.89] /Contents 4 0 R /Resources << /Font << /F1 << /Type /Font /Subtype /Type1 /BaseFont /Helvetica >> >> >> >>".to_owned(),
        format!(
            "<< /Length {} >>\nstream\n{content}\nendstream",
            content.len()
        ),
        format!("<< {info}>>"),
    ];
    let mut out = String::from("%PDF-1.7\n");
    let mut offsets = Vec::new();
    for (i, object) in objects.iter().enumerate() {
        offsets.push(out.len());
        let _ = write!(out, "{} 0 obj\n{object}\nendobj\n", i + 1);
    }
    let xref = out.len();
    let _ = write!(out, "xref\n0 {}\n0000000000 65535 f \n", objects.len() + 1);
    for offset in offsets {
        let _ = writeln!(out, "{offset:010} 00000 n ");
    }
    let _ = write!(
        out,
        "trailer\n<< /Size {} /Root 1 0 R /Info 5 0 R >>\nstartxref\n{xref}\n%%EOF\n",
        objects.len() + 1
    );
    out.into_bytes()
}

/// A fake playbook repo: file name to (first-commit day, bytes).
#[derive(Default)]
pub struct FakeListing {
    pub files: BTreeMap<String, (String, Vec<u8>)>,
    pub downloads: Cell<usize>,
}

impl FakeListing {
    /// The listing of these PDFs, all with the same valid fixture bytes.
    pub fn named(names: &[&str]) -> FakeListing {
        let mut listing = FakeListing::default();
        for name in names {
            listing.add(name, "2026-01-01", pdf(Some("FIXTURE"), None));
        }
        listing
    }

    pub fn add(&mut self, name: &str, date: &str, bytes: Vec<u8>) {
        self.files.insert(name.to_owned(), (date.to_owned(), bytes));
    }
}

impl Listing for FakeListing {
    fn pdfs(&self) -> Result<Vec<String>, String> {
        Ok(self.files.keys().cloned().collect())
    }

    fn first_added(&self, pdf: &str) -> Result<String, String> {
        self.files
            .get(pdf)
            .map(|(date, _)| date.clone())
            .ok_or_else(|| format!("{pdf}: not in the fake listing"))
    }

    fn download(&self, pdf: &str) -> Result<Vec<u8>, String> {
        self.downloads.set(self.downloads.get() + 1);
        self.files
            .get(pdf)
            .map(|(_, bytes)| bytes.clone())
            .ok_or_else(|| format!("{pdf}: not in the fake listing"))
    }
}

/// Every file under `dir`, as relative path to bytes: two equal snapshots mean nothing changed.
pub fn snapshot(dir: &Path) -> BTreeMap<String, Vec<u8>> {
    fn walk(root: &Path, dir: &Path, found: &mut BTreeMap<String, Vec<u8>>) {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                walk(root, &path, found);
            } else {
                let relative = path.strip_prefix(root).unwrap().to_string_lossy();
                found.insert(relative.replace('\\', "/"), fs::read(&path).unwrap());
            }
        }
    }
    let mut found = BTreeMap::new();
    walk(dir, dir, &mut found);
    found
}

/// The width, height and RGB pixels of a JPEG.
pub fn decode_jpeg(jpeg: &[u8]) -> (usize, usize, Vec<u8>) {
    let mut decoder = zune_jpeg::JpegDecoder::new(std::io::Cursor::new(jpeg));
    let pixels = decoder.decode().expect("a JPEG");
    let (width, height) = decoder.dimensions().expect("decoded");
    (width, height, pixels)
}
