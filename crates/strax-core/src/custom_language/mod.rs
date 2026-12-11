//! Own languages (GOAL.md, M32; docs/DESIGN.md, "Eigene Sprachen"): a
//! TOML file per language in the folder `languages` of the config folder
//! names its files, comments, strings and keywords. Strax colours such
//! files line by line without a grammar ([`lexer`]) and knows them
//! everywhere a built-in language appears ([`registry`]).

mod lexer;
mod registry;

use std::collections::HashMap;

use crate::config::{Problem, Reader, Severity, Table};
use crate::language::Language;
use crate::syntax::Highlight;

pub use lexer::{CustomHighlighter, LineState};
pub use registry::{CustomId, install_custom_languages};
pub(crate) use registry::{
    custom_comment_tokens, custom_definition, custom_detect, custom_id, custom_id_of,
    custom_languages, custom_name, custom_quotes, custom_saved,
};

/// The file a new own language starts from.
pub const LANGUAGE_TEMPLATE: &str = r##"# An own language for Strax. The file name without ".toml" is its id.
# Strax reads every file of this folder and notices changes at once.

# Shown in the status bar and the language picker.
name = "Example"

# Files of this language: endings without the dot, and whole file names.
extensions = ["example"]
file_names = []

# Comments: to the end of the line, and from a start to an end.
line_comments = ["#"]
block_comments = [["/*", "*/"]]

# Strings: a quote ends at the same quote or at the end of the line; a
# pair ["start", "end"] may span lines. The escape character keeps the
# next character in the string ("" for none).
strings = ['"', "'", ['"""', '"""']]
escape = "\\"

# Words to colour. With case_sensitive = false, "if" also finds IF and If.
case_sensitive = true
keywords = ["if", "else", "while", "for", "return", "function", "let"]
types = ["int", "float", "string", "bool"]
constants = ["true", "false", "null"]

# Numbers such as 42, 3.14, 1e-9 and 0xFF.
numbers = true
"##;

/// The keys a language file may have.
const KEYS: &[&str] = &[
    "name",
    "extensions",
    "file_names",
    "line_comments",
    "block_comments",
    "strings",
    "escape",
    "case_sensitive",
    "keywords",
    "types",
    "constants",
    "numbers",
];

/// An own language as its file describes it.
#[derive(Debug, Clone, PartialEq)]
pub struct LanguageDefinition {
    /// The file name without `.toml`, in lower case; kept in the session.
    pub id: String,
    /// Shown in the status bar and the picker; the id if the file has none.
    pub name: String,
    /// File endings without the dot, in lower case.
    pub extensions: Vec<String>,
    /// Whole file names (`nim.cfg`).
    pub file_names: Vec<String>,
    line_comments: Vec<String>,
    block_comments: Vec<(String, String)>,
    strings: Vec<(String, String)>,
    escape: Option<char>,
    case_sensitive: bool,
    /// Words made of letters, digits and `_`, in lower case without case
    /// sensitivity.
    words: HashMap<String, Highlight>,
    /// Keywords with other characters (`#include`, `{.pragma`), longest
    /// first.
    symbols: Vec<(String, Highlight)>,
    numbers: bool,
}

/// The id of the language a file of the languages folder defines: its
/// name without `.toml`, in lower case; `None` for other files.
pub fn custom_language_id(file_name: &str) -> Option<String> {
    let stem = file_name.strip_suffix(".toml")?;
    (!stem.is_empty() && !stem.starts_with('.')).then(|| stem.to_lowercase())
}

impl LanguageDefinition {
    /// Reads the file of language `id`. `None` when the file is no TOML or
    /// the id belongs to a built-in language; every problem comes with
    /// its line.
    pub fn parse(id: &str, text: &str) -> (Option<Self>, Vec<Problem>) {
        let built_in = Language::ALL.iter().any(|language| language.id() == id);
        if built_in {
            let problem = Problem {
                line: 1,
                message: format!(
                    "'{id}' is a language Strax knows already; give the file another name"
                ),
                severity: Severity::Error,
            };
            return (None, vec![problem]);
        }
        let (mut reader, document) = match Reader::parse(text) {
            Ok(parsed) => parsed,
            Err(problem) => return (None, vec![problem]),
        };
        let mut table = reader.table(&document);
        table.warn_unknown(KEYS);
        let definition = Self::read(id, &mut table);
        (Some(definition), reader.problems)
    }

    fn read(id: &str, table: &mut Table<'_, '_>) -> Self {
        let lower = |list: Option<Vec<String>>| -> Vec<String> {
            list.unwrap_or_default()
                .into_iter()
                .map(|item| item.trim_start_matches('.').to_lowercase())
                .filter(|item| !item.is_empty())
                .collect()
        };
        let case_sensitive = table.bool("case_sensitive").unwrap_or(true);
        let mut words = HashMap::new();
        let mut symbols = Vec::new();
        for (key, highlight) in [
            ("constants", Highlight::Constant),
            ("types", Highlight::Type),
            ("keywords", Highlight::Keyword),
        ] {
            for word in table.strings(key).unwrap_or_default() {
                let word = if case_sensitive {
                    word
                } else {
                    word.to_lowercase()
                };
                if word.chars().all(lexer::is_word_char) {
                    words.insert(word, highlight);
                } else if !word.is_empty() {
                    symbols.push((word, highlight));
                }
            }
        }
        symbols.sort_by_key(|(symbol, _)| std::cmp::Reverse(symbol.chars().count()));
        let line_comments = table.strings("line_comments").unwrap_or_default();
        let empty_line_comment = line_comments.iter().any(String::is_empty);
        if empty_line_comment {
            table.warn_value(
                "line_comments",
                "'line_comments' may only contain non-empty strings".into(),
            );
        }
        Self {
            id: id.to_string(),
            name: table.string("name").unwrap_or_else(|| id.to_string()),
            extensions: lower(table.strings("extensions")),
            file_names: table.strings("file_names").unwrap_or_default(),
            line_comments: line_comments
                .into_iter()
                .filter(|token| !token.is_empty())
                .collect(),
            block_comments: table.delimiters("block_comments").unwrap_or_default(),
            strings: table.delimiters("strings").unwrap_or_default(),
            escape: read_escape(table),
            case_sensitive,
            words,
            symbols,
            numbers: table.bool("numbers").unwrap_or(true),
        }
    }

    /// The first line comment and block comment, for "toggle comment".
    pub(crate) fn comment_tokens(&self) -> (Option<&str>, Option<(&str, &str)>) {
        (
            self.line_comments.first().map(String::as_str),
            self.block_comments
                .first()
                .map(|(start, end)| (start.as_str(), end.as_str())),
        )
    }

    /// Whether `"`, `'` and `` ` `` are quotes that end where they start,
    /// for closing them as they are typed.
    pub(crate) fn quotes(&self) -> [bool; 3] {
        let is_quote = |quote: &str| {
            self.strings
                .iter()
                .any(|(start, end)| start == quote && end == quote)
        };
        [is_quote("\""), is_quote("'"), is_quote("`")]
    }
}

/// The escape character: one character, `""` for none, `\` by default.
fn read_escape(table: &mut Table<'_, '_>) -> Option<char> {
    let Some(text) = table.string("escape") else {
        return Some('\\');
    };
    let mut chars = text.chars();
    match (chars.next(), chars.next()) {
        (None, _) => None,
        (Some(escape), None) => Some(escape),
        _ => {
            table.warn_value(
                "escape",
                "'escape' must be one character or \"\"; \\ applies".into(),
            );
            Some('\\')
        }
    }
}
