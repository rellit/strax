//! What changed between two versions, read from `CHANGELOG.md` (Keep a
//! Changelog: `## [1.2.0] - 2026-12-20`, then `### Added` and list items).
//! Lines wrapped in the file are joined, so the dialog can wrap them to its
//! own width.

use super::Version;

/// The sections of the changelog between two versions, newest first.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Changes {
    pub sections: Vec<Section>,
}

/// The changes of one version.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Section {
    pub version: Version,
    /// The date after the version, as written (`2026-12-20`), if any.
    pub date: Option<String>,
    pub blocks: Vec<Block>,
}

/// A piece of a section, its lines joined into one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Block {
    /// `### Added`, `### Fixed` …
    Heading(String),
    /// A list item without its `- `.
    Item(String),
    Paragraph(String),
}

impl Changes {
    /// The sections of `changelog` for versions after `installed` up to and
    /// including `latest`; `[Unreleased]` and sections without a version are
    /// left out.
    pub fn between(changelog: &str, installed: &Version, latest: &Version) -> Self {
        let mut sections = Vec::new();
        let mut current: Option<Section> = None;
        let mut block: Option<Block> = None;
        for line in changelog.lines() {
            if let Some(heading) = line.strip_prefix("## ") {
                finish(&mut current, &mut block, &mut sections);
                current = section(heading)
                    .filter(|section| section.version > *installed && section.version <= *latest);
                continue;
            }
            let Some(section) = current.as_mut() else {
                continue;
            };
            read_line(line, section, &mut block);
        }
        finish(&mut current, &mut block, &mut sections);
        sections.sort_by(|a, b| b.version.cmp(&a.version));
        Self { sections }
    }

    /// Whether no version between the two has a section.
    pub fn is_empty(&self) -> bool {
        self.sections.is_empty()
    }
}

/// `[1.2.0] - 2026-12-20` → version and date.
fn section(heading: &str) -> Option<Section> {
    let rest = heading.trim().strip_prefix('[')?;
    let (version, rest) = rest.split_once(']')?;
    let date = rest
        .trim()
        .trim_start_matches(['-', '–'])
        .trim()
        .to_string();
    Some(Section {
        version: Version::parse(version)?,
        date: (!date.is_empty()).then_some(date),
        blocks: Vec::new(),
    })
}

fn read_line(line: &str, section: &mut Section, block: &mut Option<Block>) {
    let trimmed = line.trim();
    if trimmed.is_empty() {
        flush(block, section);
    } else if let Some(heading) = trimmed.strip_prefix('#') {
        flush(block, section);
        let heading = heading.trim_start_matches('#').trim();
        section.blocks.push(Block::Heading(heading.to_string()));
    } else if let Some(item) = trimmed
        .strip_prefix("- ")
        .or_else(|| trimmed.strip_prefix("* "))
    {
        flush(block, section);
        *block = Some(Block::Item(item.trim().to_string()));
    } else {
        match block {
            Some(Block::Item(text) | Block::Paragraph(text)) => {
                text.push(' ');
                text.push_str(trimmed);
            }
            _ => *block = Some(Block::Paragraph(trimmed.to_string())),
        }
    }
}

fn flush(block: &mut Option<Block>, section: &mut Section) {
    if let Some(block) = block.take() {
        section.blocks.push(block);
    }
}

fn finish(current: &mut Option<Section>, block: &mut Option<Block>, sections: &mut Vec<Section>) {
    if let Some(mut section) = current.take() {
        flush(block, &mut section);
        sections.push(section);
    }
    *block = None;
}
