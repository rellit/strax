//! Tags in HTML and XML: which element is open, which tags belong together.
//! A small tokenizer over a window of the text; tree-sitter is not needed for
//! these questions and is not always available.

use std::ops::Range;

/// HTML elements without content; they never get a closing tag.
pub(crate) const VOID_ELEMENTS: &[&str] = &[
    "area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "source", "track",
    "wbr",
];

/// How far around a position the tokenizer looks, in chars.
pub(crate) const WINDOW: usize = 64 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TagKind {
    Open,
    Close,
    SelfClosing,
}

/// A complete tag; positions are char indices in the document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Tag {
    pub kind: TagKind,
    pub name: String,
    pub name_range: Range<usize>,
}

pub(crate) fn is_name_start(ch: char) -> bool {
    ch.is_alphabetic() || ch == '_' || ch == ':'
}

pub(crate) fn is_name_char(ch: char) -> bool {
    ch.is_alphanumeric() || matches!(ch, '_' | ':' | '-' | '.')
}

pub(crate) fn is_void(name: &str) -> bool {
    VOID_ELEMENTS.contains(&name.to_ascii_lowercase().as_str())
}

/// All complete tags in `chars`, which start at document position `base`.
/// Comments, CDATA, declarations and the content of HTML `<script>` and
/// `<style>` are skipped.
pub(crate) fn tags(chars: &[char], base: usize, html: bool) -> Vec<Tag> {
    let mut tags = Vec::new();
    let mut at = 0;
    while at < chars.len() {
        if chars[at] != '<' {
            at += 1;
            continue;
        }
        if starts_with(chars, at, "<!--") {
            at = skip_past(chars, at + 4, "-->");
        } else if starts_with(chars, at, "<![CDATA[") {
            at = skip_past(chars, at + 9, "]]>");
        } else if starts_with(chars, at, "<!") || starts_with(chars, at, "<?") {
            at = skip_past(chars, at + 2, ">");
        } else if let Some((tag, end)) = read_tag(chars, at, base) {
            at = end;
            let raw_text = html
                && tag.kind == TagKind::Open
                && matches!(tag.name.to_ascii_lowercase().as_str(), "script" | "style");
            if raw_text {
                at = skip_to_closing(chars, at, &tag.name);
            }
            tags.push(tag);
        } else {
            at += 1;
        }
    }
    tags
}

/// Reads `<name …>`, `</name>` or `<name …/>` at `at`; `None` if it is not a
/// complete tag. Returns the tag and the index after it.
fn read_tag(chars: &[char], at: usize, base: usize) -> Option<(Tag, usize)> {
    let closing = chars.get(at + 1) == Some(&'/');
    let name_start = at + 1 + usize::from(closing);
    if !chars.get(name_start).is_some_and(|&ch| is_name_start(ch)) {
        return None;
    }
    let mut name_end = name_start;
    while chars.get(name_end).is_some_and(|&ch| is_name_char(ch)) {
        name_end += 1;
    }
    let mut end = name_end;
    let mut quote: Option<char> = None;
    loop {
        let ch = *chars.get(end)?;
        match (quote, ch) {
            (Some(open), ch) if ch == open => quote = None,
            (Some(_), _) => {}
            (None, '"' | '\'') => quote = Some(ch),
            (None, '<') => return None,
            (None, '>') => break,
            (None, _) => {}
        }
        end += 1;
    }
    let kind = if closing {
        TagKind::Close
    } else if end > 0 && chars[end - 1] == '/' {
        TagKind::SelfClosing
    } else {
        TagKind::Open
    };
    let tag = Tag {
        kind,
        name: chars[name_start..name_end].iter().collect(),
        name_range: base + name_start..base + name_end,
    };
    Some((tag, end + 1))
}

/// The element that is open at the end of `tags`, i.e. the one `</` closes.
pub(crate) fn open_element(tags: &[Tag], html: bool) -> Option<String> {
    let mut stack: Vec<&str> = Vec::new();
    for tag in tags {
        match tag.kind {
            TagKind::Open if html && is_void(&tag.name) => {}
            TagKind::Open => stack.push(&tag.name),
            TagKind::Close => {
                if let Some(index) = stack.iter().rposition(|name| *name == tag.name) {
                    stack.truncate(index);
                }
            }
            TagKind::SelfClosing => {}
        }
    }
    stack.last().map(|name| name.to_string())
}

/// Pairs of opening and closing tag names: (open name range, close name range).
pub(crate) fn tag_pairs(tags: &[Tag], html: bool) -> Vec<(Range<usize>, Range<usize>)> {
    let mut stack: Vec<&Tag> = Vec::new();
    let mut pairs = Vec::new();
    for tag in tags {
        match tag.kind {
            TagKind::Open if html && is_void(&tag.name) => {}
            TagKind::Open => stack.push(tag),
            TagKind::Close => {
                if let Some(index) = stack.iter().rposition(|open| open.name == tag.name) {
                    pairs.push((stack[index].name_range.clone(), tag.name_range.clone()));
                    stack.truncate(index);
                }
            }
            TagKind::SelfClosing => {}
        }
    }
    pairs
}

pub(crate) fn starts_with(chars: &[char], at: usize, pattern: &str) -> bool {
    (at..)
        .zip(pattern.chars())
        .all(|(index, expected)| chars.get(index) == Some(&expected))
}

fn skip_past(chars: &[char], from: usize, pattern: &str) -> usize {
    let mut at = from;
    while at < chars.len() {
        if starts_with(chars, at, pattern) {
            return at + pattern.chars().count();
        }
        at += 1;
    }
    chars.len()
}

/// The index of `</name` (case-insensitive) at or after `from`, or the end.
pub(crate) fn skip_to_closing(chars: &[char], from: usize, name: &str) -> usize {
    let pattern: Vec<char> = format!("</{}", name.to_ascii_lowercase()).chars().collect();
    let mut at = from;
    while at + pattern.len() <= chars.len() {
        let matches = chars[at..at + pattern.len()]
            .iter()
            .zip(&pattern)
            .all(|(a, b)| a.to_ascii_lowercase() == *b);
        if matches {
            return at;
        }
        at += 1;
    }
    chars.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chars(text: &str) -> Vec<char> {
        text.chars().collect()
    }

    #[test]
    fn the_innermost_unclosed_element_is_open() {
        let text = chars("<a><b x=\"1\"><c/></b><d>");
        assert_eq!(
            open_element(&tags(&text, 0, false), false).as_deref(),
            Some("d")
        );
    }

    #[test]
    fn void_elements_stay_closed_in_html_only() {
        let text = chars("<p><br>");
        assert_eq!(
            open_element(&tags(&text, 0, true), true).as_deref(),
            Some("p")
        );
        assert_eq!(
            open_element(&tags(&text, 0, false), false).as_deref(),
            Some("br")
        );
    }

    #[test]
    fn comments_and_script_content_are_not_tags() {
        let text = chars("<p><!-- <q> --><script>if (a<b) {}</script>");
        assert_eq!(
            open_element(&tags(&text, 0, true), true).as_deref(),
            Some("p")
        );
    }

    #[test]
    fn a_greater_than_inside_quotes_does_not_end_the_tag() {
        let text = chars("<a title=\"x>y\">");
        let tags = tags(&text, 0, false);
        assert_eq!(tags.len(), 1);
        assert_eq!(tags[0].name, "a");
    }

    #[test]
    fn opening_and_closing_tags_pair_up() {
        let text = chars("<a><b></b></a>");
        let pairs = tag_pairs(&tags(&text, 10, false), false);
        assert_eq!(pairs, vec![(14..15, 18..19), (11..12, 22..23)]);
    }
}
