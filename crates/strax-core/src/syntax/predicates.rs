//! Query predicates of Neovim in the form tree-sitter evaluates. Grammars
//! written for Neovim (tree-sitter-cmake, tree-sitter-zig) filter captures
//! with `#lua-match?`, a Lua pattern; tree-sitter does not know it, leaves
//! such a pattern unfiltered, and so paints every comment of CMake as a
//! shebang. Rewritten to `#match?` with the Lua pattern as a regular
//! expression, the query means what its authors meant.

use std::borrow::Cow;

const LUA_MATCH: &str = "#lua-match?";
const NOT_LUA_MATCH: &str = "#not-lua-match?";

/// The query text with every `#lua-match?` as `#match?` (and
/// `#not-lua-match?` as `#not-match?`), its pattern as a regular
/// expression. Text without them is returned as it is.
pub(crate) fn portable_query(text: &str) -> Cow<'_, str> {
    if !text.contains("lua-match?") {
        return Cow::Borrowed(text);
    }
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    loop {
        // `#not-lua-match?` does not contain `#lua-match?`; the earlier of
        // the two comes next.
        let plain = rest.find(LUA_MATCH).map(|at| (at, LUA_MATCH, "#match?"));
        let negated = rest
            .find(NOT_LUA_MATCH)
            .map(|at| (at, NOT_LUA_MATCH, "#not-match?"));
        let Some((at, name, replacement)) = [plain, negated]
            .into_iter()
            .flatten()
            .min_by_key(|(at, ..)| *at)
        else {
            break;
        };
        out.push_str(&rest[..at]);
        out.push_str(replacement);
        let after = &rest[at + name.len()..];
        let (converted, consumed) = convert_pattern(after);
        out.push_str(&converted);
        rest = &after[consumed..];
    }
    out.push_str(rest);
    Cow::Owned(out)
}

/// The arguments after a predicate name up to and including its first
/// string, with the string's Lua pattern as a regular expression; and how
/// many bytes of `text` that was.
fn convert_pattern(text: &str) -> (String, usize) {
    let Some(open) = text.find('"') else {
        return (String::new(), 0);
    };
    let mut out = String::from(&text[..=open]);
    let mut in_set = false;
    let mut chars = text[open + 1..].char_indices();
    while let Some((index, char)) = chars.next() {
        match char {
            '"' => {
                out.push('"');
                return (out, open + 1 + index + 1);
            }
            // An escape of the query string itself, kept as it is.
            '\\' => {
                out.push('\\');
                if let Some((_, escaped)) = chars.next() {
                    out.push(escaped);
                }
            }
            '%' => match chars.next() {
                Some((_, class)) => out.push_str(&lua_class(class, in_set)),
                None => out.push('%'),
            },
            '[' if !in_set => {
                in_set = true;
                out.push('[');
            }
            ']' if in_set => {
                in_set = false;
                out.push(']');
            }
            _ => out.push(char),
        }
    }
    (out, text.len())
}

/// A Lua `%x` as a regular expression, written as in a query string (a
/// backslash doubled). Inside a set (`[%w_]`) a POSIX class stands
/// without its own brackets.
fn lua_class(class: char, in_set: bool) -> String {
    let posix = match class {
        'a' => "alpha",
        'c' => "cntrl",
        'l' => "lower",
        'p' => "punct",
        'u' => "upper",
        'w' => "alnum",
        'x' => "xdigit",
        'd' => return "\\\\d".into(),
        's' => return "\\\\s".into(),
        '%' => return "%".into(),
        // `%.`, `%-` and the like: the character itself.
        other if other.is_ascii_alphanumeric() => return other.to_string(),
        other => return format!("\\\\{other}"),
    };
    if in_set {
        format!("[:{posix}:]")
    } else {
        format!("[[:{posix}:]]")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_query_without_lua_patterns_is_kept_as_it_is() {
        let text = "((identifier) @type (#match? @type \"^[A-Z]\"))";
        assert!(matches!(portable_query(text), Cow::Borrowed(_)));
    }

    #[test]
    fn lua_match_becomes_match() {
        let text = "((identifier) @type\n  (#lua-match? @type \"^[A-Z_][a-zA-Z0-9_]*\"))";
        assert_eq!(
            portable_query(text),
            "((identifier) @type\n  (#match? @type \"^[A-Z_][a-zA-Z0-9_]*\"))"
        );
    }

    #[test]
    fn the_negated_form_becomes_not_match() {
        let text = "(#not-lua-match? @a \"^#\") (#lua-match? @b \"x\")";
        assert_eq!(
            portable_query(text),
            "(#not-match? @a \"^#\") (#match? @b \"x\")"
        );
    }

    #[test]
    fn lua_classes_become_regex_classes() {
        let text = "(#lua-match? @n \"^%d+%.%w[%w_]%%\")";
        assert_eq!(
            portable_query(text),
            "(#match? @n \"^\\\\d+\\\\.[[:alnum:]][[:alnum:]_]%\")"
        );
    }

    #[test]
    fn only_the_pattern_of_the_predicate_is_converted() {
        let text = "(#lua-match? @c \"^//!\") (#eq? @d \"100%d\")";
        assert_eq!(
            portable_query(text),
            "(#match? @c \"^//!\") (#eq? @d \"100%d\")"
        );
    }
}
