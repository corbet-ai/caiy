// SPDX-License-Identifier: LGPL-3.0-only WITH LGPL-3.0-linking-exception
//! Yard document store: governed Markdown documents, their strict frontmatter
//! parsing and their SHA-256 inventory.

use std::fs::File;
use std::io::{BufReader, Read};
use std::path::{Path, PathBuf};

use anyhow::{Context, bail};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use walkdir::WalkDir;

/// A governed folder of the yard.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Section {
    /// Decisions, dated, and why they were taken.
    #[default]
    Reasons,
    /// What is planned and what is still open.
    Plans,
    /// Generated house conventions, never edited by hand.
    House,
}

impl Section {
    /// The folder name of this section.
    pub fn dir_name(&self) -> &'static str {
        match self {
            Section::Reasons => "reasons",
            Section::Plans => "plans",
            Section::House => "house",
        }
    }

    /// The section governed by a folder name, if any.
    pub fn from_dir_name(s: &str) -> Option<Section> {
        match s {
            "reasons" => Some(Section::Reasons),
            "plans" => Some(Section::Plans),
            "house" => Some(Section::House),
            _ => None,
        }
    }
}

/// One governed document: TOML frontmatter plus a Markdown body.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Document {
    /// Document name; must equal the file stem.
    pub name: String,
    /// One-line summary of what the document holds.
    pub description: String,
    /// ISO date (`YYYY-MM-DD`) of the decision or plan.
    pub date: Option<String>,
    /// File stem of the document this one replaces.
    pub supersedes: Option<String>,
    /// Filled from the filesystem, not from the file.
    #[serde(skip)]
    pub section: Section,
    /// The Markdown body after the closing `+++`.
    #[serde(skip)]
    pub body: String,
    /// Where the document was loaded from.
    #[serde(skip)]
    pub path: PathBuf,
}

impl Document {
    /// Parse a document's text, validating its frontmatter.
    pub fn parse(section: Section, stem: &str, text: &str) -> anyhow::Result<Document> {
        // Line spans: (start, end of content without newline, content).
        let mut spans: Vec<(usize, usize, &str)> = Vec::new();
        let mut start = 0;
        for part in text.split_inclusive('\n') {
            let content = part.strip_suffix('\n').unwrap_or(part);
            let content = content.strip_suffix('\r').unwrap_or(content);
            spans.push((start, start + content.len(), content));
            start += part.len();
        }

        match spans.first() {
            Some((_, _, "+++")) => {}
            _ => bail!("document {stem}: missing frontmatter"),
        }

        let Some(closer_index) = spans
            .iter()
            .skip(1)
            .position(|(_, _, line)| *line == "+++")
            .map(|index| index + 1)
        else {
            bail!("document {stem}: unterminated frontmatter");
        };

        let frontmatter = &text[spans[1].0..spans[closer_index].0];
        let body = match spans.get(closer_index + 1) {
            Some((body_start, _, _)) => &text[*body_start..],
            None => "",
        };

        let mut document: Document =
            toml::from_str(frontmatter).with_context(|| format!("document {stem}"))?;
        document.section = section;
        document.body = body.to_owned();

        if !is_valid_name(&document.name) {
            bail!(
                "document {stem}: name {:?} must match [a-z0-9_-]+",
                document.name
            );
        }
        if document.name != stem {
            bail!(
                "document {stem}: name \"{}\" does not match file name \"{stem}\"",
                document.name
            );
        }
        if document.description.trim().is_empty() {
            bail!("document {stem}: description must not be empty");
        }
        if document.description.contains('\n') {
            bail!("document {stem}: description must be a single line");
        }
        if let Some(date) = document.date.as_deref()
            && !is_iso_date(date)
        {
            bail!("document {stem}: date must be YYYY-MM-DD");
        }
        if let Some(supersedes) = document.supersedes.as_deref()
            && !is_valid_name(supersedes)
        {
            bail!("document {stem}: supersedes must match [a-z0-9_-]+");
        }
        if document.body.trim().is_empty() {
            bail!("document {stem}: body must not be empty");
        }

        Ok(document)
    }

    /// Load and parse one document from the filesystem.
    pub fn load(path: &Path) -> anyhow::Result<Document> {
        let section = path
            .parent()
            .and_then(Path::file_name)
            .and_then(|name| name.to_str())
            .and_then(Section::from_dir_name);
        let stem = path
            .file_stem()
            .map(|stem| stem.to_string_lossy().into_owned())
            .unwrap_or_default();
        let Some(section) = section else {
            bail!("document {stem}: not under reasons/, plans/ or house/");
        };
        let text = std::fs::read_to_string(path)
            .with_context(|| format!("document {stem}: cannot read {}", path.display()))?;
        let mut document = Document::parse(section, &stem, &text)?;
        document.path = path.to_path_buf();
        Ok(document)
    }
}

/// The inventory row of one governed document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    /// The governed folder the document lives in.
    pub section: Section,
    /// Document name (the file stem).
    pub name: String,
    /// One-line summary.
    pub description: String,
    /// ISO date, when the document carries one.
    pub date: Option<String>,
    /// Lowercase hexadecimal SHA-256 of the file.
    pub sha256: String,
    /// File size in bytes.
    pub bytes: u64,
}

/// Inventory the governed folders under `root`.
///
/// Missing folders contribute nothing. Every `*.md` file under `reasons/`,
/// `plans/` or `house/` must parse, or the whole collection fails.
pub fn collect(root: &Path) -> anyhow::Result<Vec<Entry>> {
    let mut entries = Vec::new();
    for section in [Section::Reasons, Section::Plans, Section::House] {
        let dir = root.join(section.dir_name());
        if !dir.is_dir() {
            continue;
        }
        for item in WalkDir::new(&dir) {
            let item = item.with_context(|| format!("walking {}", dir.display()))?;
            if !item.file_type().is_file() {
                continue;
            }
            let path = item.path();
            if path.extension().and_then(|extension| extension.to_str()) != Some("md") {
                continue;
            }
            let document = Document::load(path)?;
            let (sha256, bytes) = digest_of(path)?;
            entries.push(Entry {
                section: document.section,
                name: document.name,
                description: document.description,
                date: document.date,
                sha256,
                bytes,
            });
        }
    }
    entries.sort_by(|a, b| {
        (a.section.dir_name(), a.name.as_str()).cmp(&(b.section.dir_name(), b.name.as_str()))
    });
    Ok(entries)
}

/// Stream a file and return `(lowercase hexadecimal SHA-256, byte count)`.
pub fn digest_of(path: &Path) -> anyhow::Result<(String, u64)> {
    let file = File::open(path).with_context(|| format!("open {}", path.display()))?;
    let mut reader = BufReader::new(file);
    let mut hasher = Sha256::new();
    let mut buffer = [0u8; 64 * 1024];
    let mut bytes: u64 = 0;
    loop {
        let read = reader
            .read(&mut buffer)
            .with_context(|| format!("read {}", path.display()))?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
        bytes += read as u64;
    }
    Ok((hex_lower(&hasher.finalize()), bytes))
}

fn hex_lower(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        out.push(HEX[(byte >> 4) as usize] as char);
        out.push(HEX[(byte & 0x0f) as usize] as char);
    }
    out
}

fn is_valid_name(name: &str) -> bool {
    !name.is_empty()
        && name.bytes().all(|byte| {
            byte.is_ascii_lowercase() || byte.is_ascii_digit() || matches!(byte, b'-' | b'_')
        })
}

fn is_iso_date(date: &str) -> bool {
    let bytes = date.as_bytes();
    bytes.len() == 10
        && bytes[4] == b'-'
        && bytes[7] == b'-'
        && bytes
            .iter()
            .enumerate()
            .all(|(index, byte)| index == 4 || index == 7 || byte.is_ascii_digit())
}
