//! Syntax highlighting and syntactic context with tree-sitter.
//!
//! The syntax work of all documents runs on one background thread. A
//! [`Syntax`] belongs to one document: it parses the whole text once, then
//! re-parses incrementally after each [`TextChange`]. Highlighting asks only
//! for the visible lines. A [`SyntaxTree`] is a cheap snapshot of the parse
//! result that another thread can highlight from. The grammars come from a
//! [`Grammars`] registry shared by all documents; the thread parses with one
//! [`SyntaxParser`], whose WebAssembly store all its documents share.

mod context;
mod definitions;
mod folder;
mod grammar;
mod highlight;
mod injection;
mod input;
mod layer;
mod parser;
mod predicates;
mod registry;

use std::collections::HashMap;
use std::fmt;
use std::ops::Range;
use std::sync::Arc;

use ropey::Rope;
use tree_sitter::{InputEdit, Point};

use crate::language::{Context, Language, Scope};
pub use definitions::{Definition, DefinitionKind};
use grammar::GrammarConfig;
use highlight::Canvas;
pub use highlight::{Highlight, HighlightSpan};
use injection::injections_in;
use layer::{CarriedLayers, Layer, PreviousLayers};
pub use parser::SyntaxParser;
pub use registry::{GrammarError, Grammars, NativeGrammar};

/// Embedded languages nest at most this deep: Markdown › inline Markdown ›
/// HTML › JavaScript is 3 below the file.
const MAX_INJECTION_DEPTH: usize = 3;

/// At most this many chars are highlighted per request, so one huge line
/// (minified JavaScript) cannot stall a frame.
const MAX_HIGHLIGHTED_CHARS: usize = 1 << 20;

/// One edit of the text, in chars: `removed` chars at `at` are replaced by
/// `inserted`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextChange {
    pub at: usize,
    pub removed: usize,
    pub inserted: String,
}

impl TextChange {
    /// Applies the change to `rope`. Positions past the end are clamped.
    pub fn apply(&self, rope: &mut Rope) {
        let at = self.at.min(rope.len_chars());
        let end = (at + self.removed).min(rope.len_chars());
        rope.remove(at..end);
        rope.insert(at, &self.inserted);
    }

    /// The change in tree-sitter's terms (bytes, rows, byte columns), or
    /// `None` if it does not fit `before`.
    fn input_edit(&self, before: &Rope) -> Option<InputEdit> {
        let old_end = self.at.checked_add(self.removed)?;
        if old_end > before.len_chars() {
            return None;
        }
        let start_byte = before.char_to_byte(self.at);
        let old_end_byte = before.char_to_byte(old_end);
        let start_position = point_at(before, start_byte);
        Some(InputEdit {
            start_byte,
            old_end_byte,
            new_end_byte: start_byte + self.inserted.len(),
            start_position,
            old_end_position: point_at(before, old_end_byte),
            new_end_position: point_after(start_position, &self.inserted),
        })
    }
}

/// The tree-sitter position of a byte. Columns count bytes since the last
/// LF, as tree-sitter's lexer does; external scanners (YAML, Python) read
/// them. Rows are ropey's lines, which also break at a lone CR; Strax uses
/// only byte offsets, so that difference does not show.
fn point_at(rope: &Rope, byte: usize) -> Point {
    let row = rope.byte_to_line(byte);
    let mut line_start = rope.line_to_byte(row);
    while line_start > 0 && rope.byte(line_start - 1) != b'\n' {
        line_start = rope.line_to_byte(rope.byte_to_line(line_start - 1));
    }
    Point {
        row,
        column: byte - line_start,
    }
}

fn point_after(start: Point, inserted: &str) -> Point {
    match inserted.rfind('\n') {
        Some(last) => Point {
            row: start.row + inserted.matches('\n').count(),
            column: inserted.len() - last - 1,
        },
        None => Point {
            row: start.row,
            column: start.column + inserted.len(),
        },
    }
}

/// Why a document has no syntax tree.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SyntaxError {
    /// The document is larger than [`Syntax::MAX_BYTES`].
    TooLarge { bytes: usize },
    /// tree-sitter returned no tree.
    ParseFailed,
}

impl fmt::Display for SyntaxError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SyntaxError::TooLarge { bytes } => write!(
                f,
                "no syntax highlighting: the file has {:.1} MB, the limit is {} MB",
                *bytes as f64 / f64::from(1 << 20),
                Syntax::MAX_BYTES >> 20
            ),
            SyntaxError::ParseFailed => write!(f, "the syntax parser gave up"),
        }
    }
}

impl std::error::Error for SyntaxError {}

/// The parse result of one document version: the file's tree plus one tree
/// per embedded language. Cloning is cheap (trees are reference-counted), so
/// a snapshot can be handed to the thread that draws.
#[derive(Clone, Default)]
pub struct SyntaxTree {
    language: Language,
    /// The file first, then embedded languages in the order they were found;
    /// a layer comes after the layer it is embedded in.
    layers: Vec<Layer>,
}

impl fmt::Debug for SyntaxTree {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SyntaxTree")
            .field("language", &self.language)
            .field("layers", &self.layers.len())
            .finish()
    }
}

impl SyntaxTree {
    /// Whether there is a parse result (false before the first parse and for
    /// documents above the size limit).
    pub fn is_empty(&self) -> bool {
        self.layers.is_empty()
    }

    /// Highlight spans for each line in `lines`, in char columns of the line.
    /// Lines past the end of `rope` are left out. `rope` must be the text
    /// this tree was parsed from; with other text the spans are wrong but
    /// nothing panics.
    pub fn highlight_lines(&self, rope: &Rope, lines: Range<usize>) -> Vec<Vec<HighlightSpan>> {
        let end = lines.end.min(rope.len_lines());
        let start = lines.start.min(end);
        let first_char = rope.line_to_char(start);
        let last_char = rope
            .line_to_char(end)
            .min(first_char + MAX_HIGHLIGHTED_CHARS);
        let mut canvas = Canvas::new(rope, first_char..last_char);
        for layer in &self.layers {
            if layer.overlaps(&canvas.bytes()) {
                canvas.paint_layer(rope, layer, &layer.grammar);
            }
        }
        canvas.into_spans(rope, start..end)
    }

    /// The definitions of the document (functions, classes, Markdown
    /// headings) in the order of the text, from the grammars' tags queries.
    /// Embedded languages count only where the file's language has no tags
    /// query (JavaScript in HTML), not in a Markdown code block. Walks the
    /// whole tree: call it off the UI thread.
    pub fn definitions(&self, rope: &Rope) -> Vec<Definition> {
        let mut found = Vec::new();
        let file_has_tags = self
            .layers
            .first()
            .is_some_and(|layer| layer.grammar.tags.is_some());
        for layer in &self.layers {
            if file_has_tags && layer.depth > 0 {
                break;
            }
            if let Some(tags) = &layer.grammar.tags {
                definitions::find_in(layer, tags, rope, &mut found);
            }
        }
        definitions::sorted(found, rope)
    }

    /// The innermost language at the cursor position `char_idx` (JavaScript
    /// inside `<script>`) and whether it lies in a string, comment or markup
    /// tag. Without a parse result: the document language and code.
    pub fn context_at(&self, rope: &Rope, char_idx: usize) -> Context {
        let byte = rope.char_to_byte(char_idx.min(rope.len_chars()));
        let innermost = self
            .layers
            .iter()
            .filter(|layer| layer.contains(byte))
            .max_by_key(|layer| layer.depth);
        match innermost {
            Some(layer) => context::context_in(layer, rope, byte),
            None => Context {
                language: self.language,
                scope: Scope::Code,
            },
        }
    }
}

/// Syntax state of one document: its trees, no parser. Created and parsed
/// with the [`SyntaxParser`] of the syntax thread; `Send`, so it can be
/// created elsewhere and moved there. The grammars are shared by all
/// documents and run in the parser's store.
pub struct Syntax {
    root: Arc<GrammarConfig>,
    /// Grammars of embedded languages by id, `None` if one failed to build.
    /// Saves asking the registry for every embedded layer.
    embedded: HashMap<Arc<str>, Option<Arc<GrammarConfig>>>,
    /// Failures of embedded grammars not yet taken by the caller.
    grammar_errors: Vec<GrammarError>,
    tree: SyntaxTree,
}

impl Syntax {
    /// Above this size (1 MiB) a document gets no syntax tree: no
    /// highlighting and context from the plain text rules. Beyond it a full
    /// parse takes longer than a second for some languages and the trees
    /// outgrow the memory budget; measured in
    /// `docs/measurements/results-linux-syntax.md`.
    pub const MAX_BYTES: usize = 1 << 20;

    /// Syntax state for a document in `language`, with the grammar of
    /// `parser`'s registry whose id is the language's
    /// [`id`](Language::id). [`GrammarError::NotFound`] if there is none, as
    /// always for plain text. The first call per grammar loads it into the
    /// parser's store and compiles its queries (milliseconds; measured in
    /// `docs/measurements/results-linux-syntax.md`), so call it off the UI
    /// thread. Further documents in the language load nothing.
    pub fn new(parser: &mut SyntaxParser, language: Language) -> Result<Self, GrammarError> {
        let root = parser.grammar_for(language)?;
        Ok(Syntax {
            root,
            embedded: HashMap::new(),
            grammar_errors: Vec::new(),
            tree: SyntaxTree {
                language,
                layers: Vec::new(),
            },
        })
    }

    /// The language of the document.
    pub fn language(&self) -> Language {
        self.tree.language
    }

    /// The current parse result.
    pub fn tree(&self) -> &SyntaxTree {
        &self.tree
    }

    /// Grammars of embedded languages that failed to build during
    /// [`parse`](Self::parse), each reported once per document; the
    /// embedded text stays unhighlighted.
    pub fn take_grammar_errors(&mut self) -> Vec<GrammarError> {
        std::mem::take(&mut self.grammar_errors)
    }

    /// Records a change, before it is applied to the text: `before` is the
    /// text the change refers to. Call [`parse`](Self::parse) with the new
    /// text afterwards; several changes can be recorded in between.
    pub fn edit(&mut self, before: &Rope, change: &TextChange) {
        let Some(edit) = change.input_edit(before) else {
            return;
        };
        for layer in &mut self.tree.layers {
            layer.edit(&edit);
        }
    }

    /// Parses `rope` with `parser`: in full the first time, afterwards
    /// incrementally from the changes recorded with [`edit`](Self::edit).
    /// Embedded languages are parsed too, their grammars loaded into the
    /// parser's store on first use; those the changes did not reach are
    /// kept as they are. Use a parser of the registry the document was
    /// created with.
    pub fn parse(&mut self, parser: &mut SyntaxParser, rope: &Rope) -> Result<(), SyntaxError> {
        let previous = std::mem::take(&mut self.tree.layers);
        if rope.len_bytes() > Self::MAX_BYTES {
            return Err(SyntaxError::TooLarge {
                bytes: rope.len_bytes(),
            });
        }
        let (old_root, mut previous) = PreviousLayers::split(previous);
        let root_grammar = self.root.clone();
        let (root, origin) = self
            .parse_layer(parser, rope, &root_grammar, Vec::new(), 0, old_root)
            .ok_or(SyntaxError::ParseFailed)?;
        let mut layers = vec![root];
        let mut origins = vec![origin];
        let mut index = 0;
        while let (Some(layer), Some(origin)) = (layers.get(index), origins.get(index)) {
            let first_child = layers.len();
            for (child, origin) in self.embedded_layers(parser, rope, layer, origin, &mut previous)
            {
                layers.push(child);
                origins.push(origin);
            }
            layers[index].children = first_child..layers.len();
            index += 1;
        }
        self.tree.layers = layers;
        Ok(())
    }

    /// Parses one layer, reusing `old`, the layer at the same place in the
    /// previous parse: unchanged if no edit touched it, else as the old tree
    /// of an incremental parse.
    fn parse_layer(
        &mut self,
        parser: &mut SyntaxParser,
        rope: &Rope,
        config: &Arc<GrammarConfig>,
        ranges: Vec<tree_sitter::Range>,
        depth: usize,
        old: Option<Layer>,
    ) -> Option<(Layer, Origin)> {
        match old {
            Some(old) if !old.is_dirty() && same_bytes(&old.ranges, &ranges) => {
                Some((old, Origin::Kept))
            }
            Some(old) => {
                let tree = parser.parse(config, rope, &ranges, Some(&old.tree))?;
                let origin = Origin::Reparsed {
                    changed: old.changes_to(&tree),
                    old_children: old.children.clone(),
                };
                Some((Layer::new(config.clone(), tree, ranges, depth), origin))
            }
            None => {
                let tree = parser.parse(config, rope, &ranges, None)?;
                Some((Layer::new(config.clone(), tree, ranges, depth), Origin::New))
            }
        }
    }

    /// The layers embedded in `layer`. Searching a large tree for embedded
    /// languages takes milliseconds, so after an incremental parse only the
    /// changed part is searched; embedded layers elsewhere are taken over.
    fn embedded_layers(
        &mut self,
        parser: &mut SyntaxParser,
        rope: &Rope,
        layer: &Layer,
        origin: &Origin,
        previous: &mut PreviousLayers,
    ) -> Vec<(Layer, Origin)> {
        let depth = layer.depth + 1;
        if depth > MAX_INJECTION_DEPTH {
            return Vec::new();
        }
        let host = &layer.grammar;
        let keep = |layers: Vec<Layer>| -> Vec<(Layer, Origin)> {
            layers
                .into_iter()
                .map(|layer| (layer, Origin::Kept))
                .collect()
        };
        let (mut carried, search) = match origin {
            Origin::Kept => return keep(previous.take_all(layer.children.clone())),
            Origin::Reparsed {
                changed: None,
                old_children,
            } => return keep(previous.take_all(old_children.clone())),
            Origin::Reparsed {
                changed: Some(changed),
                old_children,
            } if !host.has_combined_injections() => (
                // Layers strictly outside the change are carried over; the
                // search reaches one byte further so that it finds every
                // injection that touches the change.
                CarriedLayers::new(previous.take_outside(old_children.clone(), changed)),
                Some(changed.start.saturating_sub(1)..changed.end.saturating_add(1)),
            ),
            _ => (CarriedLayers::default(), None),
        };
        let mut children = Vec::new();
        for injection in injections_in(rope, layer, host, parser.grammars(), search) {
            let Some(config) = self.embedded_grammar(parser, &injection.grammar) else {
                continue;
            };
            let Some(first) = injection.ranges.first() else {
                continue;
            };
            let key = (config.serial, depth, first.start_byte);
            // A match reaching into the change can capture content outside
            // it, so a carried layer may be found again; the new find wins.
            let old = carried
                .take_replaced(&injection.ranges, &key)
                .or_else(|| previous.take(&key));
            if let Some(child) =
                self.parse_layer(parser, rope, &config, injection.ranges, depth, old)
            {
                children.push(child);
            }
        }
        children.extend(keep(carried.into_layers()));
        children.sort_by_key(|(child, _)| child.ranges.first().map(|range| range.start_byte));
        children
    }

    /// The grammar of an embedded language, built on first use. A failure
    /// is recorded once for [`take_grammar_errors`](Self::take_grammar_errors).
    fn embedded_grammar(
        &mut self,
        parser: &mut SyntaxParser,
        id: &Arc<str>,
    ) -> Option<Arc<GrammarConfig>> {
        if let Some(known) = self.embedded.get(id) {
            return known.clone();
        }
        let built = match parser.grammar(id) {
            Ok(config) => Some(config),
            Err(error) => {
                self.grammar_errors.push(error);
                None
            }
        };
        self.embedded.insert(id.clone(), built.clone());
        built
    }

    /// See [`SyntaxTree::highlight_lines`].
    pub fn highlight_lines(&self, rope: &Rope, lines: Range<usize>) -> Vec<Vec<HighlightSpan>> {
        self.tree.highlight_lines(rope, lines)
    }

    /// See [`SyntaxTree::context_at`].
    pub fn context_at(&self, rope: &Rope, char_idx: usize) -> Context {
        self.tree.context_at(rope, char_idx)
    }
}

/// How a layer of a parse came about; decides where to search it for
/// embedded languages.
enum Origin {
    /// Taken over from the previous parse unchanged, and so are the layers
    /// embedded in it.
    Kept,
    /// Parsed incrementally. Embedded layers outside `changed` (bytes, `None`
    /// if nothing changed) are taken over from `old_children`, indices into
    /// the previous parse.
    Reparsed {
        changed: Option<Range<usize>>,
        old_children: Range<usize>,
    },
    /// Parsed from scratch.
    New,
}

fn same_bytes(a: &[tree_sitter::Range], b: &[tree_sitter::Range]) -> bool {
    a.len() == b.len()
        && a.iter()
            .zip(b)
            .all(|(a, b)| a.start_byte == b.start_byte && a.end_byte == b.end_byte)
}

#[cfg(test)]
mod tests;
