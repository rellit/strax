//! The syntactic context of a position: from the syntax tree when the
//! syntax thread has parsed the current text, else a scan of the current
//! line, and for markup a scan of the text before the position. The scan is
//! good enough for typing rules; the tree gives the exact answer.

use ropey::Rope;

use crate::document::Document;
use crate::language::{Context, Language, Scope};
use crate::markup::{self, WINDOW};
use crate::syntax::SyntaxTree;

impl Document {
    /// Hands the document the syntax tree parsed from the text at
    /// `text_revision`. While the text stays at that revision, typing rules
    /// take the language and scope from the tree instead of scanning the
    /// line; once the text changes, the scan is used until the next tree.
    pub fn set_syntax_tree(&mut self, tree: SyntaxTree, text_revision: u64) {
        self.syntax_tree = Some((tree, text_revision));
    }

    /// The syntax tree with the text it was parsed from, if it belongs to
    /// the current text: for work on the whole tree off the UI thread, such
    /// as finding the definitions. Both are cheap copies.
    pub fn current_syntax(&self) -> Option<(SyntaxTree, Rope)> {
        match &self.syntax_tree {
            Some((tree, revision)) if *revision == self.text_revision && !tree.is_empty() => {
                Some((tree.clone(), self.text.clone()))
            }
            _ => None,
        }
    }

    /// The language and scope at a char position, for typing rules: from
    /// the syntax tree if it is current, else from a scan of the text.
    pub fn context_at(&self, position: usize) -> Context {
        if let Some((tree, revision)) = &self.syntax_tree
            && *revision == self.text_revision
            && !tree.is_empty()
        {
            return tree.context_at(&self.text, position);
        }
        match self.language {
            Language::Html | Language::Xml => self.markup_context(position),
            language => Context {
                language,
                scope: line_scope(language, &self.line_before(position)),
            },
        }
    }

    /// The text from the start of the line to `position`.
    pub(crate) fn line_before(&self, position: usize) -> String {
        let line_start = self.text.line_to_char(self.text.char_to_line(position));
        self.text.slice(line_start..position).to_string()
    }

    fn markup_context(&self, position: usize) -> Context {
        let html = self.language == Language::Html;
        let start = position.saturating_sub(WINDOW);
        let chars: Vec<char> = self.text.slice(start..position).chars().collect();
        let mut state = Markup::Text;
        let mut at = 0;
        while at < chars.len() {
            (state, at) = step(&chars, at, state, html);
        }
        let embedded = |language, from: usize| Context {
            language,
            scope: line_scope(language, &last_line(&chars[from..])),
        };
        match state {
            Markup::Text => context(self.language, Scope::Code),
            Markup::Tag | Markup::Quoted(_) => context(
                self.language,
                if matches!(state, Markup::Quoted(_)) {
                    Scope::String
                } else {
                    Scope::Tag
                },
            ),
            Markup::Comment => context(self.language, Scope::Comment),
            Markup::Script(from) => embedded(Language::JavaScript, from),
            Markup::Style(from) => embedded(Language::Css, from),
        }
    }
}

fn context(language: Language, scope: Scope) -> Context {
    Context { language, scope }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Markup {
    Text,
    Tag,
    Quoted(char),
    Comment,
    /// Inside `<script>`; the index where its content starts.
    Script(usize),
    Style(usize),
}

/// One step of the markup scanner: the state after the char(s) at `at`.
fn step(chars: &[char], at: usize, state: Markup, html: bool) -> (Markup, usize) {
    let ch = chars[at];
    match state {
        Markup::Text if markup::starts_with(chars, at, "<!--") => (Markup::Comment, at + 4),
        Markup::Text if ch == '<' => {
            let next = chars.get(at + 1).copied();
            let starts_tag =
                next.is_some_and(|next| markup::is_name_start(next) || "/!?".contains(next));
            if starts_tag || next.is_none() {
                (Markup::Tag, at + 1)
            } else {
                (Markup::Text, at + 1)
            }
        }
        Markup::Text => (Markup::Text, at + 1),
        Markup::Comment if markup::starts_with(chars, at, "-->") => (Markup::Text, at + 3),
        Markup::Comment => (Markup::Comment, at + 1),
        Markup::Quoted(quote) if ch == quote => (Markup::Tag, at + 1),
        Markup::Quoted(quote) => (Markup::Quoted(quote), at + 1),
        Markup::Tag if ch == '"' || ch == '\'' => (Markup::Quoted(ch), at + 1),
        Markup::Tag if ch == '>' => (after_tag(chars, at, html), at + 1),
        Markup::Tag => (Markup::Tag, at + 1),
        Markup::Script(from) | Markup::Style(from) => {
            let name = if matches!(state, Markup::Script(_)) {
                "script"
            } else {
                "style"
            };
            let end = markup::skip_to_closing(chars, at, name);
            if end < chars.len() {
                (Markup::Tag, end + 1)
            } else {
                (state, chars.len().max(from))
            }
        }
    }
}

/// After the `>` at `at`: inside a script or style element, or in text.
fn after_tag(chars: &[char], at: usize, html: bool) -> Markup {
    if !html {
        return Markup::Text;
    }
    let Some(open) = chars[..at].iter().rposition(|&ch| ch == '<') else {
        return Markup::Text;
    };
    let tag: String = chars[open + 1..at]
        .iter()
        .take_while(|ch| markup::is_name_char(**ch))
        .collect::<String>()
        .to_ascii_lowercase();
    match tag.as_str() {
        "script" => Markup::Script(at + 1),
        "style" => Markup::Style(at + 1),
        _ => Markup::Text,
    }
}

fn last_line(chars: &[char]) -> String {
    let start = chars
        .iter()
        .rposition(|&ch| ch == '\n' || ch == '\r')
        .map_or(0, |index| index + 1);
    chars[start..].iter().collect()
}

/// The scope at the end of `line` (the text before the cursor), scanning
/// strings and comments of the language.
pub(crate) fn line_scope(language: Language, line: &str) -> Scope {
    let tokens = language.comment_tokens();
    let quotes = string_quotes(language);
    let trimmed = line.trim_start();
    if tokens.block == Some(("/*", "*/")) && trimmed.starts_with('*') && !trimmed.starts_with("*/")
    {
        // A continued block comment, as in Javadoc.
        return Scope::Comment;
    }
    let chars: Vec<char> = line.chars().collect();
    let mut at = 0;
    let mut scope = Scope::Code;
    let mut quote = '"';
    while at < chars.len() {
        match scope {
            Scope::Code | Scope::Tag => {
                if let Some(line_comment) = tokens.line
                    && markup::starts_with(&chars, at, line_comment)
                {
                    return Scope::Comment;
                }
                if let Some((open, _)) = tokens.block
                    && markup::starts_with(&chars, at, open)
                {
                    scope = Scope::Comment;
                    at += open.chars().count();
                    continue;
                }
                if quotes.contains(&chars[at]) {
                    quote = chars[at];
                    scope = Scope::String;
                }
            }
            Scope::String => {
                if chars[at] == '\\' {
                    at += 1;
                } else if chars[at] == quote {
                    scope = Scope::Code;
                }
            }
            Scope::Comment => {
                if let Some((_, close)) = tokens.block
                    && markup::starts_with(&chars, at, close)
                {
                    scope = Scope::Code;
                    at += close.chars().count();
                    continue;
                }
            }
        }
        at += 1;
    }
    scope
}

/// Characters that start and end strings in a language. Rust's `'` is left
/// out because of lifetimes.
fn string_quotes(language: Language) -> &'static [char] {
    match language {
        Language::PlainText | Language::Markdown => &[],
        Language::Rust | Language::Json => &['"'],
        Language::JavaScript | Language::TypeScript | Language::Tsx | Language::Bash => {
            &['"', '\'', '`']
        }
        Language::Go => &['"', '\'', '`'],
        _ => &['"', '\''],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_comment_is_a_comment() {
        assert_eq!(
            line_scope(Language::Rust, "let a = 1; // it"),
            Scope::Comment
        );
        assert_eq!(line_scope(Language::Python, "x = 1  # it"), Scope::Comment);
    }

    #[test]
    fn an_open_string_is_a_string() {
        assert_eq!(line_scope(Language::Rust, "let a = \"it"), Scope::String);
        assert_eq!(line_scope(Language::Rust, "let a = \"it\" + "), Scope::Code);
        assert_eq!(line_scope(Language::Rust, "\"a\\\"b"), Scope::String);
    }

    #[test]
    fn comment_markers_in_strings_are_text() {
        assert_eq!(
            line_scope(Language::JavaScript, "x = \"//\" + "),
            Scope::Code
        );
    }

    #[test]
    fn a_closed_block_comment_ends() {
        assert_eq!(line_scope(Language::C, "/* a */ x"), Scope::Code);
        assert_eq!(line_scope(Language::C, "/* a "), Scope::Comment);
    }
}
