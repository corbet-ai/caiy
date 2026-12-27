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
            .into_iter()
            .flat_map(Path::components)
            .rev()
            .filter_map(|component| match component {
                std::path::Component::Normal(name) => name.to_str(),
                _ => None,
            })
            .find_map(Section::from_dir_name);
        let stem = path
            .file_stem()
            .map(|stem| stem.to_string_lossy().into_owned())
            .unwrap_or_default();
        let Some(section) = section else {
            bail!("document {stem}: not under reasons/, plans/ or house/");
        };
        Self::load_with_section(section, path)
    }

    fn load_with_section(section: Section, path: &Path) -> anyhow::Result<Document> {
        let stem = path
            .file_stem()
            .map(|stem| stem.to_string_lossy().into_owned())
            .unwrap_or_default();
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

/// Whether `path` may stand in `house/MANIFEST.toml`: `AGENTS.md` or a plain path below `house/`.
fn validate_house_manifest_path(path: &str) -> anyhow::Result<()> {
    use std::path::Component;
    if path.is_empty() || path.contains('\\') || path.contains("//") || path.ends_with('/') {
        bail!("house/MANIFEST.toml: invalid path {path:?}");
    }
    if path != "AGENTS.md" && (!path.starts_with("house/") || path == "house/MANIFEST.toml") {
        bail!("house/MANIFEST.toml: invalid path {path:?}");
    }
    for component in Path::new(path).components() {
        if !matches!(component, Component::Normal(_)) {
            bail!("house/MANIFEST.toml: invalid path {path:?}");
        }
    }
    Ok(())
}

/// The metadata of `rel` below `root`, walked part by part so that no link leads out of the tree;
/// `None` where nothing is there.
fn check_no_symlink_components(
    root: &Path,
    rel: &Path,
) -> anyhow::Result<Option<std::fs::Metadata>> {
    use std::io::ErrorKind;
    use std::path::Component;
    let mut cur = root.to_path_buf();
    let mut parts = rel.components().peekable();
    let mut last_meta = None;
    while let Some(part) = parts.next() {
        let Component::Normal(name) = part else {
            bail!("house/MANIFEST.toml: invalid path {:?}", rel.display());
        };
        cur.push(name);
        let meta = match std::fs::symlink_metadata(&cur) {
            Ok(meta) => meta,
            Err(err) if err.kind() == ErrorKind::NotFound => return Ok(None),
            Err(err) => {
                return Err(err).with_context(|| format!("inspect {}", cur.display()));
            }
        };
        if meta.file_type().is_symlink() {
            bail!(
                "house/MANIFEST.toml: symlink {} is not allowed",
                cur.display()
            );
        }
        if parts.peek().is_some() && !meta.file_type().is_dir() {
            return Ok(None);
        }
        last_meta = Some(meta);
    }
    Ok(last_meta)
}

/// The generated house tree is verified by its manifest, not by the
/// family-document parser: `ckg yard` owns these files and ships them with
/// their own frontmatter dialect (YAML `---` blocks, `SKILL.md` bundles,
/// support files). A house file is governed when the manifest at
/// `house/MANIFEST.toml` lists it with a matching SHA-256; everything the
/// manifest lists must be present and digest-clean, and every file under
/// `house/` (plus root `AGENTS.md`) must be listed.
fn verify_house_tree(root: &Path) -> anyhow::Result<()> {
    let house_dir = root.join(Section::House.dir_name());
    let house_meta = match std::fs::symlink_metadata(&house_dir) {
        Ok(meta) => Some(meta),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => None,
        Err(err) => return Err(err).with_context(|| format!("inspect {}", house_dir.display())),
    };
    if let Some(meta) = &house_meta
        && meta.file_type().is_symlink()
    {
        bail!(
            "house/MANIFEST.toml: symlink {} is not allowed",
            house_dir.display()
        );
    }
    let manifest_path = house_dir.join("MANIFEST.toml");
    let manifest_meta = match std::fs::symlink_metadata(&manifest_path) {
        Ok(meta) => Some(meta),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => None,
        Err(err) => {
            return Err(err).with_context(|| format!("inspect {}", manifest_path.display()));
        }
    };
    if let Some(meta) = &manifest_meta
        && meta.file_type().is_symlink()
    {
        bail!(
            "house/MANIFEST.toml: symlink {} is not allowed",
            manifest_path.display()
        );
    }
    if !manifest_meta.is_some_and(|m| m.file_type().is_file()) {
        if house_meta.is_some_and(|m| m.file_type().is_dir()) {
            // A house folder without its manifest is not a generated tree.
            bail!("house/MANIFEST.toml: missing house manifest");
        }
        return Ok(());
    }
    let manifest_text = std::fs::read_to_string(&manifest_path).with_context(|| {
        format!(
            "house/MANIFEST.toml: cannot read {}",
            manifest_path.display()
        )
    })?;
    let manifest: HouseManifest =
        toml::from_str(&manifest_text).context("house/MANIFEST.toml: invalid house manifest")?;
    if !manifest.publisher.starts_with("ckg ") {
        bail!(
            "house/MANIFEST.toml: publisher {:?} is not a ckg yard manifest",
            manifest.publisher
        );
    }

    let mut listed: Vec<String> = Vec::new();
    for file in &manifest.file {
        validate_house_manifest_path(&file.path)?;
        if listed.contains(&file.path) {
            bail!("house/MANIFEST.toml: duplicate path {:?}", file.path);
        }
        listed.push(file.path.clone());
        let on_disk_meta = check_no_symlink_components(root, Path::new(&file.path))?;
        if !on_disk_meta.is_some_and(|m| m.file_type().is_file()) {
            bail!(
                "house/MANIFEST.toml: listed file {:?} is missing",
                file.path
            );
        }
        let on_disk = root.join(&file.path);
        let (sha256, _) = digest_of(&on_disk)?;
        if sha256 != file.sha256 {
            bail!(
                "document {}: sha256 does not match house/MANIFEST.toml",
                on_disk
                    .file_stem()
                    .map(|stem| stem.to_string_lossy().into_owned())
                    .unwrap_or_default()
            );
        }
    }

    let mut present: Vec<String> = Vec::new();
    let agents = root.join("AGENTS.md");
    match std::fs::symlink_metadata(&agents) {
        Ok(meta) if meta.file_type().is_symlink() => {
            bail!(
                "house/MANIFEST.toml: symlink {} is not allowed",
                agents.display()
            );
        }
        Ok(meta) if meta.file_type().is_file() => present.push("AGENTS.md".to_owned()),
        Ok(_) => {}
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
        Err(err) => return Err(err).with_context(|| format!("inspect {}", agents.display())),
    }
    for item in WalkDir::new(&house_dir) {
        let item = item.with_context(|| format!("walking {}", house_dir.display()))?;
        if item.file_type().is_symlink() {
            bail!(
                "house/MANIFEST.toml: symlink {} is not allowed under house/",
                item.path().display()
            );
        }
        if !item.file_type().is_file() {
            continue;
        }
        let relative = item
            .path()
            .strip_prefix(root)
            .with_context(|| format!("house file {}", item.path().display()))?;
        // The manifest cannot list its own digest; it is the verifier.
        if relative == Path::new("house/MANIFEST.toml") {
            continue;
        }
        present.push(relative.to_string_lossy().into_owned());
    }
    listed.sort();
    present.sort();
    if listed != present {
        bail!("house/MANIFEST.toml: manifest does not cover exactly the files on disk");
    }
    Ok(())
}

/// The generated part of the yard: root `AGENTS.md` and `house/MANIFEST.toml`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct HouseManifest {
    publisher: String,
    file: Vec<HouseManifestFile>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct HouseManifestFile {
    path: String,
    sha256: String,
}

/// Inventory the governed folders under `root`.
///
/// Missing folders contribute nothing. Every `*.md` file under `reasons/` and
/// `plans/` must parse as a family document, or the whole collection fails.
/// The generated `house/` tree is instead verified against
/// `house/MANIFEST.toml` (see [`verify_house_tree`]) and contributes no
/// entries: its files are house conventions, not family documents.
pub fn collect(root: &Path) -> anyhow::Result<Vec<Entry>> {
    let root_meta = std::fs::metadata(root)
        .with_context(|| format!("root {} does not exist or cannot be read", root.display()))?;
    if !root_meta.is_dir() {
        bail!("root {} is not a directory", root.display());
    }
    verify_house_tree(root)?;
    let mut entries = Vec::new();
    for section in [Section::Reasons, Section::Plans] {
        let dir = root.join(section.dir_name());
        let dir_meta = match std::fs::symlink_metadata(&dir) {
            Ok(meta) => meta,
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => continue,
            Err(err) => return Err(err).with_context(|| format!("inspect {}", dir.display())),
        };
        if dir_meta.file_type().is_symlink() {
            bail!(
                "symlink {} is not allowed under {}/",
                dir.display(),
                section.dir_name()
            );
        }
        if !dir_meta.file_type().is_dir() {
            continue;
        }
        for item in WalkDir::new(&dir) {
            let item = item.with_context(|| format!("walking {}", dir.display()))?;
            if item.file_type().is_symlink() {
                bail!(
                    "symlink {} is not allowed under {}/",
                    item.path().display(),
                    section.dir_name()
                );
            }
            if !item.file_type().is_file() {
                continue;
            }
            let path = item.path();
            if path.extension().and_then(|extension| extension.to_str()) != Some("md") {
                continue;
            }
            let document = Document::load_with_section(section, path)?;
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
