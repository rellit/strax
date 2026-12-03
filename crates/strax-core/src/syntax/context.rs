//! The syntactic context of a cursor position: string, comment, markup tag
//! or code, for the auto-closing rules.

use ropey::Rope;
use tree_sitter::Node;

use super::grammar::GrammarConfig;
use super::input::text_of;
use super::layer::Layer;
use crate::language::{Context, Language, Scope};

/// Node kinds of string literals across the grammars.
const STRING_KINDS: &[&str] = &[
    "string",
    "string_literal",
    "raw_string",
    "raw_string_literal",
    "char_literal",
    "character_literal",
    "rune_literal",
    "template_string",
    "interpreted_string_literal",
    "verbatim_string_literal",
    "interpolated_string_expression",
    "ansi_c_string",
    "translated_string",
    "heredoc_body",
    "encapsed_string",
    "heredoc",
    "nowdoc",
    "system_lib_string",
    "string_value",
    "double_quote_scalar",
    "single_quote_scalar",
    "quoted_attribute_value",
    "AttValue",
];

/// Node kinds of comments across the grammars.
const COMMENT_KINDS: &[&str] = &[
    "comment",
    "line_comment",
    "block_comment",
    "html_comment",
    "js_comment",
    "marginalia",
    "Comment",
];

/// Markup tags, from `<` to `>`.
const TAG_KINDS: &[&str] = &[
    "start_tag",
    "end_tag",
    "self_closing_tag",
    "erroneous_end_tag",
    "STag",
    "ETag",
    "EmptyElemTag",
    "jsx_opening_element",
    "jsx_closing_element",
    "jsx_self_closing_element",
];

/// Code embedded in a string or tag (`${…}`, `{…}` in JSX): code again.
const CODE_KINDS: &[&str] = &[
    "interpolation",
    "template_substitution",
    "string_interpolation",
    "expansion",
    "simple_expansion",
    "command_substitution",
    "arithmetic_expansion",
    "process_substitution",
    "jsx_expression",
];

/// The context at the cursor position `byte` within `layer`.
pub(crate) fn context_in(layer: &Layer, rope: &Rope, byte: usize) -> Context {
    let language = layer.grammar.context_language();
    // The smallest node around the char before the cursor and the cursor:
    // right after a closing quote this is the quote, not the string.
    let mut node = layer.node_at(byte.saturating_sub(1)..byte);
    while let Some(current) = node {
        if let Some(context) = context_of_node(current, &layer.grammar, rope, byte) {
            return context;
        }
        node = current.parent();
    }
    Context {
        language,
        scope: Scope::Code,
    }
}

/// The context `node` gives the cursor, if the node decides it.
fn context_of_node(
    node: Node,
    grammar: &GrammarConfig,
    rope: &Rope,
    byte: usize,
) -> Option<Context> {
    let kind = node.kind();
    let inside = node.start_byte() < byte && byte < node.end_byte();
    let at_open_end = byte == node.end_byte() && ends_unterminated(node);
    let scope = if CODE_KINDS.contains(&kind) && inside {
        Scope::Code
    } else if COMMENT_KINDS.contains(&kind) && (inside || is_line_comment_end(node, rope, byte)) {
        Scope::Comment
    } else if is_string(node, rope) && (inside || at_open_end) {
        Scope::String
    } else if TAG_KINDS.contains(&kind) && (inside || at_open_end) {
        Scope::Tag
    } else {
        let language = empty_embedded_language(node, grammar, byte)?;
        return Some(Context {
            language,
            scope: Scope::Code,
        });
    };
    Some(Context {
        language: grammar.context_language(),
        scope,
    })
}

fn is_string(node: Node, rope: &Rope) -> bool {
    let kind = node.kind();
    // SQL has one `literal` kind for strings and numbers.
    STRING_KINDS.contains(&kind)
        || (kind == "literal"
            && matches!(
                text_of(rope, node.start_byte()..node.start_byte() + 1).as_str(),
                "'" | "\""
            ))
}

/// A string or tag whose closing delimiter is missing (`"abc` at the end of
/// the file): the cursor at its end is still inside.
fn ends_unterminated(node: Node) -> bool {
    node.child_count()
        .checked_sub(1)
        .and_then(|last| node.child(last))
        .is_some_and(|last| last.is_missing())
}

/// A line comment ends at the line end, and so does the cursor typing into
/// it; a block comment ends with its closing delimiter.
fn is_line_comment_end(node: Node, rope: &Rope, byte: usize) -> bool {
    if byte != node.end_byte() {
        return false;
    }
    let tail = text_of(rope, node.end_byte().saturating_sub(3)..node.end_byte());
    !(tail.ends_with("*/") || tail.ends_with("-->"))
}

/// The language of an empty `<script>` or `<style>` element with the cursor
/// between its tags: there is no embedded document yet, but typing there is
/// JavaScript or CSS.
fn empty_embedded_language(node: Node, grammar: &GrammarConfig, byte: usize) -> Option<Language> {
    if grammar.language != Some(Language::Html) {
        return None;
    }
    let language = match node.kind() {
        "script_element" => Language::JavaScript,
        "style_element" => Language::Css,
        _ => return None,
    };
    let start_tag = node.child(0)?;
    let end_tag = node.child(node.child_count().checked_sub(1)?)?;
    let between = start_tag.kind() == "start_tag"
        && end_tag.kind() == "end_tag"
        && start_tag.end_byte() <= byte
        && byte <= end_tag.start_byte();
    between.then_some(language)
}
