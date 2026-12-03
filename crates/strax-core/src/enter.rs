//! Enter: a line break with the indentation of the line, plus the rules of
//! the format (brackets and tags opened, Python blocks, Markdown lists and
//! code fences, comment blocks).

use crate::autoclose::{Plan, Spot, TagRules, rules};
use crate::document::Document;
use crate::language::Scope;
use crate::markup;
use crate::selection::Selection;
use crate::transaction::Change;

impl Document {
    pub(crate) fn plan_newline(&self, selection: &Selection) -> Plan {
        let start = selection.start();
        let eol = self.line_ending.as_str();
        let indent = self.indentation_before(start);
        let simple = format!("{eol}{indent}");
        if !selection.is_empty() || !(self.auto_close || self.auto_close_tags) {
            return insert(selection, simple, None);
        }
        let context = self.context_at(start);
        let rules = rules(context.language);
        let before = self.line_before(start);
        let unit = self.indentation.unit();
        let opened = format!("{eol}{indent}{unit}");

        if self.between_pair(start, rules.tags) {
            let cursor = opened.chars().count();
            return insert(selection, format!("{opened}{eol}{indent}"), Some(cursor));
        }
        if rules.doc_comments && before.trim() == "/**" {
            let first = format!("{eol}{indent} * ");
            let cursor = first.chars().count();
            return insert(selection, format!("{first}{eol}{indent} */"), Some(cursor));
        }
        if rules.doc_comments && context.scope == Scope::Comment {
            let trimmed = before.trim_start();
            if trimmed.starts_with('*') && !trimmed.starts_with("*/") {
                return insert(selection, format!("{eol}{indent}* "), None);
            }
        }
        if rules.colon_indents && before.trim_end().ends_with(':') {
            return insert(selection, opened, None);
        }
        if rules.markdown
            && let Some(plan) = self.plan_markdown_enter(selection, &before, eol, &indent)
        {
            return plan;
        }
        insert(selection, simple, None)
    }

    /// The cursor sits between an opening and closing bracket, or between an
    /// opening and its closing tag.
    fn between_pair(&self, position: usize, tags: TagRules) -> bool {
        let before = position.checked_sub(1).and_then(|at| self.char_at(at));
        let after = self.char_at(position);
        let brackets = [('(', ')'), ('[', ']'), ('{', '}')];
        if self.auto_close
            && brackets
                .iter()
                .any(|&(open, close)| before == Some(open) && after == Some(close))
        {
            return true;
        }
        if !self.auto_close_tags || tags == TagRules::None || before != Some('>') {
            return false;
        }
        let line = self.line_before(position);
        let Some(open) = line.rfind('<') else {
            return false;
        };
        let name: String = line[open + 1..]
            .chars()
            .take_while(|&ch| markup::is_name_char(ch))
            .collect();
        if name.is_empty() {
            return false;
        }
        let closing = format!("</{name}>");
        let end = (position + closing.chars().count()).min(self.len_chars());
        self.text.slice(position..end) == closing.as_str()
    }

    fn plan_markdown_enter(
        &self,
        selection: &Selection,
        before: &str,
        eol: &str,
        indent: &str,
    ) -> Option<Plan> {
        let position = selection.head;
        let line = self.text.char_to_line(position);
        let rest_of_line = self.line_content_len(line) + self.text.line_to_char(line) - position;
        if before.trim_start().starts_with("```") && rest_of_line == 0 && self.opens_fence(line) {
            let first = format!("{eol}{indent}");
            let cursor = first.chars().count();
            return Some(insert(
                selection,
                format!("{first}{eol}{indent}```"),
                Some(cursor),
            ));
        }
        let item = ListItem::parse(before)?;
        if item.content_is_empty && rest_of_line == 0 {
            // Enter on an empty item ends the list: the marker goes.
            let line_start = self.text.line_to_char(line);
            return Some(Plan {
                changes: vec![Change::delete(line_start, position)],
                head: Spot::Inserted(0, 0),
                anchor: None,
                closers: Vec::new(),
            });
        }
        Some(insert(
            selection,
            format!("{eol}{}", item.next_marker()),
            None,
        ))
    }

    /// Whether the fence on `line` opens a code block (an even number of
    /// fences comes before it).
    fn opens_fence(&self, line: usize) -> bool {
        let fences = self
            .lines(0, line)
            .filter(|earlier| earlier.text.trim_start().starts_with("```"))
            .count();
        fences % 2 == 0
    }
}

/// Replaces the selection with `text`; the cursor goes to `cursor` chars into
/// it, or to its end.
fn insert(selection: &Selection, text: String, cursor: Option<usize>) -> Plan {
    let offset = cursor.unwrap_or_else(|| text.chars().count());
    Plan {
        changes: vec![Change {
            start: selection.start(),
            end: selection.end(),
            text,
        }],
        head: Spot::Inserted(0, offset),
        anchor: None,
        closers: Vec::new(),
    }
}

/// A Markdown list item: `- `, `* `, `+ `, `1. `, `1) `, optionally `[ ] `.
struct ListItem {
    indent: String,
    bullet: Option<char>,
    number: Option<(u64, char)>,
    task: bool,
    content_is_empty: bool,
}

impl ListItem {
    fn parse(line: &str) -> Option<Self> {
        let indent: String = line
            .chars()
            .take_while(|ch| *ch == ' ' || *ch == '\t')
            .collect();
        let rest = &line[indent.len()..];
        let (bullet, number, after) = if let Some(after) = rest
            .strip_prefix("- ")
            .or_else(|| rest.strip_prefix("* "))
            .or_else(|| rest.strip_prefix("+ "))
        {
            (rest.chars().next(), None, after)
        } else {
            let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
            let delimiter = rest[digits.len()..].chars().next()?;
            if digits.is_empty() || !".)".contains(delimiter) {
                return None;
            }
            let after = rest[digits.len() + 1..].strip_prefix(' ')?;
            (None, Some((digits.parse().ok()?, delimiter)), after)
        };
        let task_rest = after
            .strip_prefix("[ ] ")
            .or_else(|| after.strip_prefix("[x] "))
            .or_else(|| after.strip_prefix("[X] "));
        let task = task_rest.is_some();
        let content = task_rest.unwrap_or(after);
        Some(ListItem {
            indent,
            bullet,
            number,
            task,
            content_is_empty: content.trim().is_empty(),
        })
    }

    fn next_marker(&self) -> String {
        let marker = match (self.bullet, self.number) {
            (Some(bullet), _) => format!("{bullet} "),
            (None, Some((number, delimiter))) => format!("{}{delimiter} ", number + 1),
            (None, None) => String::new(),
        };
        let task = if self.task { "[ ] " } else { "" };
        format!("{}{marker}{task}", self.indent)
    }
}
