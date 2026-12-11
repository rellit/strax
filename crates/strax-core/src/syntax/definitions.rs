//! The definitions of a document (functions, classes, headings) for the
//! function list, from the grammars' tags queries (`tags.scm`, the format
//! of tree-sitter's tagging): a pattern captures the definition as
//! `@definition.<kind>` and its name as `@name`. Patterns for references
//! are switched off, they would only cost time.

use std::ops::Range;

use ropey::Rope;
use tree_sitter::{Query, QueryCursor, StreamingIterator};

use super::grammar::{QuerySource, query_error};
use super::input::RopeText;
use super::layer::Layer;
use super::registry::GrammarError;

/// Names longer than this many chars are cut; a definition's name is meant
/// to be read in a list.
const MAX_NAME_CHARS: usize = 200;

/// What a definition defines, from the capture `@definition.<kind>`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DefinitionKind {
    Function,
    Method,
    /// Classes, structs, enums, unions.
    Class,
    /// Interfaces and traits.
    Interface,
    /// Type aliases and other types.
    Type,
    Module,
    Macro,
    Constant,
    Field,
    /// A Rust impl block, named after its type.
    Implementation,
    /// A Markdown heading.
    Heading,
}

impl DefinitionKind {
    /// The kind a capture name stands for, with the level a heading
    /// capture carries (`definition.heading.2`); `None` for other captures.
    fn from_capture(name: &str) -> Option<(Self, Option<usize>)> {
        let rest = name.strip_prefix("definition.")?;
        let (kind, level) = match rest.split_once('.') {
            Some((kind, level)) => (kind, level.parse().ok()),
            None => (rest, None),
        };
        let kind = match kind {
            "function" => DefinitionKind::Function,
            "method" => DefinitionKind::Method,
            "class" => DefinitionKind::Class,
            "interface" => DefinitionKind::Interface,
            "type" => DefinitionKind::Type,
            "module" => DefinitionKind::Module,
            "macro" => DefinitionKind::Macro,
            "constant" => DefinitionKind::Constant,
            "field" => DefinitionKind::Field,
            "implementation" => DefinitionKind::Implementation,
            "heading" => DefinitionKind::Heading,
            _ => return None,
        };
        Some((kind, level))
    }

    /// A short lower-case word for the kind, as the function list shows it.
    pub fn label(self) -> &'static str {
        match self {
            DefinitionKind::Function => "function",
            DefinitionKind::Method => "method",
            DefinitionKind::Class => "class",
            DefinitionKind::Interface => "interface",
            DefinitionKind::Type => "type",
            DefinitionKind::Module => "module",
            DefinitionKind::Macro => "macro",
            DefinitionKind::Constant => "constant",
            DefinitionKind::Field => "field",
            DefinitionKind::Implementation => "impl",
            DefinitionKind::Heading => "heading",
        }
    }
}

/// One definition of a document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Definition {
    /// The name, on one line: line breaks and runs of spaces in it become
    /// one space.
    pub name: String,
    pub kind: DefinitionKind,
    /// Where the name starts: line and char column.
    pub line: usize,
    pub column: usize,
    /// How many other definitions it lies in (a method in a class: 1); for
    /// a heading its level less one.
    pub depth: usize,
    /// The index of the innermost definition it lies in, in the same list.
    pub parent: Option<usize>,
}

/// A compiled tags query.
pub(crate) struct Tags {
    query: Query,
    name_capture: Option<u32>,
    /// What each capture defines, by capture index; `None` for `@name`,
    /// `@doc` and references.
    kinds: Vec<Option<(DefinitionKind, Option<usize>)>>,
}

impl Tags {
    pub fn build(
        language: &tree_sitter::Language,
        source: &QuerySource<'_>,
    ) -> Result<Self, GrammarError> {
        let mut query = Query::new(language, &source.text)
            .map_err(|error| query_error(&source.path, &error))?;
        for index in 0..query.pattern_count() {
            let start = query.start_byte_for_pattern(index);
            let end = query.end_byte_for_pattern(index);
            let pattern = source.text.get(start..end).unwrap_or_default();
            if !pattern.contains("@definition.") {
                query.disable_pattern(index);
            }
        }
        query.disable_capture("doc");
        let kinds = query
            .capture_names()
            .iter()
            .map(|name| DefinitionKind::from_capture(name))
            .collect();
        Ok(Tags {
            name_capture: query.capture_index_for_name("name"),
            kinds,
            query,
        })
    }
}

/// A definition as a query found it, in bytes.
pub(crate) struct Found {
    name: Range<usize>,
    node: Range<usize>,
    kind: DefinitionKind,
    level: Option<usize>,
    pattern: usize,
}

/// Adds the definitions of `layer` to `found`.
pub(crate) fn find_in(layer: &Layer, tags: &Tags, rope: &Rope, found: &mut Vec<Found>) {
    let Some(name_capture) = tags.name_capture else {
        return;
    };
    let mut cursor = QueryCursor::new();
    let mut matches = cursor.matches(&tags.query, layer.tree.root_node(), RopeText::new(rope));
    while let Some(matched) = matches.next() {
        let mut name = None;
        let mut definition = None;
        for capture in matched.captures() {
            if capture.index == name_capture {
                name = Some(capture.node.byte_range());
            } else if let Some(Some((kind, level))) = tags.kinds.get(capture.index as usize) {
                definition = Some((capture.node.byte_range(), *kind, *level));
            }
        }
        if let (Some(name), Some((node, kind, level))) = (name, definition) {
            found.push(Found {
                name,
                node,
                kind,
                level,
                pattern: matched.pattern_index,
            });
        }
    }
}

/// The definitions in `found`, in the order of the text, each name once
/// (the first pattern that matched it decides its kind), with their depth.
pub(crate) fn sorted(mut found: Vec<Found>, rope: &Rope) -> Vec<Definition> {
    found.sort_by_key(|found| (found.name.start, found.name.end, found.pattern));
    found.dedup_by_key(|found| found.name.clone());
    found.sort_by_key(|found| (found.node.start, std::cmp::Reverse(found.node.end)));
    // The definitions around the current one: where each ends, and its
    // index in the list.
    let mut open: Vec<(usize, usize)> = Vec::new();
    let mut definitions = Vec::with_capacity(found.len());
    for found in found {
        while open.last().is_some_and(|(end, _)| *end <= found.node.start) {
            open.pop();
        }
        let depth = match found.level {
            Some(level) => level.saturating_sub(1),
            None => open.len(),
        };
        let parent = open.last().map(|(_, index)| *index);
        open.push((found.node.end, definitions.len()));
        let start = rope.byte_to_char(found.name.start.min(rope.len_bytes()));
        let line = rope.char_to_line(start);
        definitions.push(Definition {
            name: one_line(rope, found.name),
            kind: found.kind,
            line,
            column: start - rope.line_to_char(line),
            depth,
            parent,
        });
    }
    definitions
}

/// The text of `bytes` on one line, cut after [`MAX_NAME_CHARS`].
fn one_line(rope: &Rope, bytes: Range<usize>) -> String {
    let end = bytes.end.min(rope.len_bytes());
    let start = bytes.start.min(end);
    let first = rope.byte_to_char(start);
    let last = rope.byte_to_char(end).min(first + MAX_NAME_CHARS);
    let text = rope.slice(first..last).to_string();
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}
