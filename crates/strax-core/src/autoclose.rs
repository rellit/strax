//! Automatic closing of brackets, quotes and tags while typing.
//!
//! Each cursor gets a [`Plan`]: the changes it causes (in positions of the
//! text before the key press) and where its cursor ends up. All plans of a key
//! press are applied as one transaction, so one undo step takes back the
//! typed character together with what was added.

use crate::custom_language::custom_quotes;
use crate::document::Document;
use crate::grapheme::prev_boundary;
use crate::history::EditKind;
use crate::language::{Context, Language, Scope};
use crate::markup::{self, WINDOW};
use crate::selection::{Selection, Selections};
use crate::transaction::Change;

/// How tags are closed in a language.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TagRules {
    None,
    /// HTML (with void elements) or XML.
    Markup {
        html: bool,
    },
    /// JSX in JavaScript and TSX: closing tags only, after `return`, `(`, `=`.
    Jsx,
}

/// The typing rules of a language, as data.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Rules {
    pub brackets: &'static [(char, char)],
    pub quotes: &'static [char],
    /// Pairs that only surround a selection (Markdown `*`, `_`).
    pub surround_only: &'static [char],
    pub tags: TagRules,
    pub triple_quotes: bool,
    pub colon_indents: bool,
    pub doc_comments: bool,
    pub markdown: bool,
}

const BRACKETS: &[(char, char)] = &[('(', ')'), ('[', ']'), ('{', '}')];
const PLAIN: Rules = Rules {
    brackets: BRACKETS,
    quotes: &[],
    surround_only: &[],
    tags: TagRules::None,
    triple_quotes: false,
    colon_indents: false,
    doc_comments: false,
    markdown: false,
};
const C_LIKE: Rules = Rules {
    quotes: &['"', '\''],
    doc_comments: true,
    ..PLAIN
};
/// A closing character is only added before these (or blanks, or the end).
const CLOSE_BEFORE: &str = ";:.,=}])>";
/// Characters some typing rule reacts to: pairs, quotes, Markdown
/// surrounding and tags. Others are inserted as typed (or rename a tag),
/// without looking at the context.
const RULE_CHARS: &str = "([{\"'`*_<>/=-";

/// The typing rules for a language.
pub(crate) fn rules(language: Language) -> Rules {
    match language {
        Language::PlainText => PLAIN,
        Language::Json => Rules {
            quotes: &['"'],
            ..PLAIN
        },
        Language::Rust => Rules {
            quotes: &['"'],
            ..C_LIKE
        },
        Language::C | Language::Cpp | Language::CSharp | Language::Java | Language::Php => C_LIKE,
        Language::Go => Rules {
            quotes: &['"', '\'', '`'],
            ..C_LIKE
        },
        Language::TypeScript => Rules {
            quotes: &['"', '\'', '`'],
            ..C_LIKE
        },
        Language::JavaScript | Language::Tsx => Rules {
            quotes: &['"', '\'', '`'],
            tags: TagRules::Jsx,
            ..C_LIKE
        },
        Language::Css => C_LIKE,
        Language::Python => Rules {
            quotes: &['"', '\''],
            triple_quotes: true,
            colon_indents: true,
            ..PLAIN
        },
        Language::Bash => Rules {
            quotes: &['"', '\'', '`'],
            ..PLAIN
        },
        Language::Ruby | Language::Sql | Language::Yaml | Language::Toml | Language::Ini => Rules {
            quotes: &['"', '\''],
            ..PLAIN
        },
        Language::Markdown => Rules {
            quotes: &['`'],
            surround_only: &['*', '_'],
            markdown: true,
            ..PLAIN
        },
        Language::Html => Rules {
            quotes: &['"', '\''],
            tags: TagRules::Markup { html: true },
            ..PLAIN
        },
        Language::Xml => Rules {
            quotes: &['"', '\''],
            tags: TagRules::Markup { html: false },
            ..PLAIN
        },
        Language::Swift | Language::Dart | Language::Zig => C_LIKE,
        Language::Lua | Language::R | Language::Elixir | Language::PowerShell => Rules {
            quotes: &['"', '\''],
            ..PLAIN
        },
        // An apostrophe is part of names in Haskell (`x'`) and closes
        // nothing there.
        Language::Haskell | Language::CMake | Language::Batch => Rules {
            quotes: &['"'],
            ..PLAIN
        },
        Language::Pascal => Rules {
            quotes: &['\''],
            ..PLAIN
        },
        Language::Makefile | Language::Diff => PLAIN,
        Language::Custom(custom) => Rules {
            quotes: custom_quote_set(custom_quotes(custom)),
            ..PLAIN
        },
    }
}

/// The quotes `"`, `'` and `` ` `` an own language closes, as a list.
fn custom_quote_set([double, single, back]: [bool; 3]) -> &'static [char] {
    match (double, single, back) {
        (false, false, false) => &[],
        (true, false, false) => &['"'],
        (false, true, false) => &['\''],
        (true, true, false) => &['"', '\''],
        (false, false, true) => &['`'],
        (true, false, true) => &['"', '`'],
        (false, true, true) => &['\'', '`'],
        (true, true, true) => &['"', '\'', '`'],
    }
}

/// A position after the transaction: inside the text a change inserted
/// (change index, char offset), or an old position mapped through it.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Spot {
    Inserted(usize, usize),
    Old(usize),
}

/// What one cursor does on a key press.
#[derive(Debug, Clone)]
pub(crate) struct Plan {
    pub changes: Vec<Change>,
    pub head: Spot,
    /// For a selection that stays (surrounding); `None` means a cursor.
    pub anchor: Option<Spot>,
    /// Characters added automatically, which typing may skip over.
    pub closers: Vec<Spot>,
}

impl Plan {
    fn replace(start: usize, end: usize, text: String, cursor_offset: usize) -> Self {
        Plan {
            changes: vec![Change { start, end, text }],
            head: Spot::Inserted(0, cursor_offset),
            anchor: None,
            closers: Vec::new(),
        }
    }

    fn plain(selection: &Selection, text: String) -> Self {
        let len = text.chars().count();
        Self::replace(selection.start(), selection.end(), text, len)
    }

    fn move_to(position: usize) -> Self {
        Plan {
            changes: Vec::new(),
            head: Spot::Old(position),
            anchor: None,
            closers: Vec::new(),
        }
    }

    fn with_closer(mut self, offset: usize) -> Self {
        self.closers.push(Spot::Inserted(0, offset));
        self
    }
}

impl Document {
    /// The language typing rules and highlighting use.
    pub fn language(&self) -> Language {
        self.language
    }

    /// Sets the language (detected on open, or chosen in the status bar).
    pub fn set_language(&mut self, language: Language) {
        if language != self.language {
            // The tree belongs to the old language.
            self.syntax_tree = None;
        }
        self.language = language;
        self.revision += 1;
    }

    /// Switches automatic closing of brackets and quotes, and of tags.
    pub fn set_auto_close(&mut self, brackets_and_quotes: bool, tags: bool) {
        self.auto_close = brackets_and_quotes;
        self.auto_close_tags = tags;
    }

    /// Typed text at every cursor. A single character goes through the
    /// typing rules; longer text (input methods) is inserted as it is.
    pub(crate) fn type_text(&mut self, text: String) -> bool {
        let ends_with_whitespace = text.ends_with(char::is_whitespace);
        let mut chars = text.chars();
        let plans: Vec<Plan> = match (chars.next(), chars.next()) {
            (Some(ch), None) => self
                .selections
                .iter()
                .map(|selection| self.plan_char(selection, ch))
                .collect(),
            _ => self
                .selections
                .iter()
                .map(|selection| Plan::plain(selection, text.clone()))
                .collect(),
        };
        self.apply_plans(plans, EditKind::Typing, ends_with_whitespace)
    }

    /// Enter at every cursor, with the format's rules for brackets, tags,
    /// lists and comments.
    pub(crate) fn newline(&mut self) -> bool {
        let plans: Vec<Plan> = self
            .selections
            .iter()
            .map(|selection| self.plan_newline(selection))
            .collect();
        self.apply_plans(plans, EditKind::Other, true)
    }

    /// Backspace at every cursor: an empty pair of automatically added
    /// characters goes as a whole; tag names stay linked.
    pub(crate) fn backspace(&mut self) -> bool {
        let plans: Vec<Plan> = self
            .selections
            .iter()
            .map(|selection| self.plan_backspace(selection))
            .collect();
        self.apply_plans(plans, EditKind::Deleting, false)
    }

    /// Applies the plans of all cursors as one transaction.
    pub(crate) fn apply_plans(
        &mut self,
        plans: Vec<Plan>,
        kind: EditKind,
        ends_with_whitespace: bool,
    ) -> bool {
        let (changes, index_of) = merge_changes(&plans);
        let old_closers = std::mem::take(&mut self.auto_closers);
        let mut closers = Vec::new();
        let changed = self.transact(kind, ends_with_whitespace, changes, |applied, before| {
            let resolve = |plan_index: usize, spot: Spot| match spot {
                Spot::Inserted(change, offset) => {
                    applied.start_of(index_of.get(plan_index, change)) + offset
                }
                Spot::Old(position) => applied.map(position),
            };
            closers.extend(old_closers.iter().filter_map(|&at| applied.map_char(at)));
            let mut selections = Vec::with_capacity(plans.len());
            for (index, plan) in plans.iter().enumerate() {
                let head = resolve(index, plan.head);
                let anchor = plan.anchor.map_or(head, |spot| resolve(index, spot));
                selections.push(Selection {
                    anchor,
                    head,
                    goal_column: None,
                });
                closers.extend(plan.closers.iter().map(|&spot| resolve(index, spot)));
            }
            Selections::with_primary(selections, before.primary_index())
        });
        closers.sort_unstable();
        closers.dedup();
        self.auto_closers = closers;
        changed
    }

    fn plan_char(&self, selection: &Selection, ch: char) -> Plan {
        let position = selection.head;
        let overtype =
            selection.is_empty() && self.char_at(position) == Some(ch) && self.is_closer(position);
        if !overtype && !RULE_CHARS.contains(ch) {
            return self
                .plan_linked(selection, ch.to_string())
                .unwrap_or_else(|| Plan::plain(selection, ch.to_string()));
        }
        let context = self.context_at(selection.start());
        let rules = rules(context.language);
        if !selection.is_empty() {
            if self.auto_close
                && let Some(close) = surround_partner(&rules, context, ch)
            {
                return Plan {
                    changes: vec![
                        Change::insert(selection.start(), ch.to_string()),
                        Change::insert(selection.end(), close.to_string()),
                    ],
                    // The selection stays on the text between the two.
                    head: inner_side(selection, selection.head),
                    anchor: Some(inner_side(selection, selection.anchor)),
                    closers: Vec::new(),
                };
            }
            return self
                .plan_linked(selection, ch.to_string())
                .unwrap_or_else(|| Plan::plain(selection, ch.to_string()));
        }
        if self.auto_close_tags
            && let Some(plan) = self.plan_tag_char(position, ch, context, &rules, overtype)
        {
            return plan;
        }
        if overtype {
            return Plan::move_to(position + 1);
        }
        if self.auto_close
            && let Some(plan) = self.plan_pair(position, ch, context, &rules)
        {
            return plan;
        }
        self.plan_linked(selection, ch.to_string())
            .unwrap_or_else(|| Plan::plain(selection, ch.to_string()))
    }

    /// Brackets and quotes: the closing character is added where it fits.
    fn plan_pair(
        &self,
        position: usize,
        ch: char,
        context: Context,
        rules: &Rules,
    ) -> Option<Plan> {
        let fits = self
            .char_at(position)
            .is_none_or(|next| next.is_whitespace() || CLOSE_BEFORE.contains(next));
        if rules.triple_quotes
            && "\"'".contains(ch)
            && position >= 2
            && self.char_at(position - 1) == Some(ch)
            && self.char_at(position - 2) == Some(ch)
            && (position < 3 || self.char_at(position - 3) != Some(ch))
        {
            return Some(Plan::replace(
                position,
                position,
                ch.to_string().repeat(4),
                1,
            ));
        }
        if let Some(&(_, close)) = rules.brackets.iter().find(|(open, _)| *open == ch) {
            let scope_fits = context.scope == Scope::Code;
            return (fits && scope_fits).then(|| {
                Plan::replace(position, position, format!("{ch}{close}"), 1).with_closer(1)
            });
        }
        if !rules.quotes.contains(&ch) {
            return None;
        }
        let markup_text =
            matches!(rules.tags, TagRules::Markup { .. }) && context.scope != Scope::Tag;
        let scope_fits = matches!(context.scope, Scope::Code | Scope::Tag) && !markup_text;
        let after_word = position > 0
            && self
                .char_at(position - 1)
                .is_some_and(|before| before.is_alphanumeric() || before == '_');
        (fits && scope_fits && !after_word)
            .then(|| Plan::replace(position, position, format!("{ch}{ch}"), 1).with_closer(1))
    }

    /// Tag rules: `<` pairs, `>` closes the element, `</` completes it,
    /// `=` adds quotes, comments and CDATA get their end.
    fn plan_tag_char(
        &self,
        position: usize,
        ch: char,
        context: Context,
        rules: &Rules,
        overtype: bool,
    ) -> Option<Plan> {
        let in_markup = matches!(context.language, Language::Html | Language::Xml);
        let html = context.language == Language::Html;
        let auto_gt = usize::from(self.char_at(position) == Some('>') && self.is_closer(position));
        match (rules.tags, ch) {
            (TagRules::None, _) => None,
            (_, '>') => self.plan_closing_tag(position, rules.tags, overtype),
            (TagRules::Markup { .. }, '<') if in_markup && context.scope == Scope::Code => {
                Some(Plan::replace(position, position, "<>".into(), 1).with_closer(1))
            }
            (TagRules::Markup { .. }, '/')
                if in_markup && position > 0 && self.char_at(position - 1) == Some('<') =>
            {
                let name = self.open_element_before(position - 1, html)?;
                let text = format!("/{name}>");
                let len = text.chars().count();
                Some(Plan::replace(position, position + auto_gt, text, len))
            }
            (TagRules::Markup { .. }, '=') if context.scope == Scope::Tag && self.auto_close => {
                let after_name =
                    position > 0 && self.char_at(position - 1).is_some_and(markup::is_name_char);
                after_name
                    .then(|| Plan::replace(position, position, "=\"\"".into(), 2).with_closer(2))
            }
            (TagRules::Markup { .. }, '-') if self.line_before(position).ends_with("<!-") => Some(
                Plan::replace(position, position + auto_gt, "- -->".into(), 1),
            ),
            (TagRules::Markup { .. }, '[') if self.line_before(position).ends_with("<![CDATA") => {
                Some(Plan::replace(
                    position,
                    position + auto_gt,
                    "[]]>".into(),
                    1,
                ))
            }
            _ => None,
        }
    }

    /// `>` ending an opening tag adds its closing tag right behind it.
    fn plan_closing_tag(&self, position: usize, tags: TagRules, overtype: bool) -> Option<Plan> {
        let before = self.line_before(position);
        let open = before.rfind('<')?;
        let tag = &before[open..];
        if tag.contains('>')
            || tag.starts_with("</")
            || tag.starts_with("<!")
            || tag.starts_with("<?")
            || tag.ends_with('/')
        {
            return None;
        }
        let name: String = tag[1..]
            .chars()
            .take_while(|&ch| markup::is_name_char(ch))
            .collect();
        if !name.chars().next().is_some_and(markup::is_name_start) {
            return None;
        }
        match tags {
            TagRules::Markup { html: true } if markup::is_void(&name) => return None,
            TagRules::Jsx if !jsx_position(&before[..open]) => return None,
            _ => {}
        }
        let skip = usize::from(overtype);
        let closing = format!("</{name}>");
        let after: String = self
            .text
            .slice(
                position + skip..(position + skip + closing.chars().count()).min(self.len_chars()),
            )
            .to_string();
        if after == closing {
            return None;
        }
        Some(Plan::replace(
            position,
            position + skip,
            format!(">{closing}"),
            1,
        ))
    }

    /// Typing or deleting inside a tag name renames the partner tag as well.
    fn plan_linked(&self, selection: &Selection, text: String) -> Option<Plan> {
        let html = match rules(self.language).tags {
            TagRules::Markup { html } if self.auto_close_tags => html,
            _ => return None,
        };
        if !text.chars().all(markup::is_name_char) {
            return None;
        }
        let range = selection.range();
        // Quick check before tokenizing: only `<name` or `</name` may stand
        // between the last `<` of the line and the change.
        let before = self.line_before(range.start);
        let in_name = before.rfind('<').is_some_and(|open| {
            let name = before[open + 1..]
                .strip_prefix('/')
                .unwrap_or(&before[open + 1..]);
            name.chars().all(markup::is_name_char)
        });
        if !in_name {
            return None;
        }
        let start = range.start.saturating_sub(WINDOW);
        let end = (range.end + WINDOW).min(self.len_chars());
        let chars: Vec<char> = self.text.slice(start..end).chars().collect();
        let tags = markup::tags(&chars, start, html);
        let pairs = markup::tag_pairs(&tags, html);
        let contains =
            |name: &std::ops::Range<usize>| name.start <= range.start && range.end <= name.end;
        let (name, partner) = pairs.iter().find_map(|(open, close)| {
            if contains(open) {
                Some((open.clone(), close.clone()))
            } else if contains(close) {
                Some((close.clone(), open.clone()))
            } else {
                None
            }
        })?;
        let old: String = self.text.slice(name.clone()).to_string();
        let prefix: String = old.chars().take(range.start - name.start).collect();
        let suffix: String = old.chars().skip(range.end - name.start).collect();
        let new_name = format!("{prefix}{text}{suffix}");
        if new_name.is_empty() {
            return None;
        }
        let len = text.chars().count();
        Some(Plan {
            changes: vec![
                Change {
                    start: range.start,
                    end: range.end,
                    text,
                },
                Change {
                    start: partner.start,
                    end: partner.end,
                    text: new_name,
                },
            ],
            head: Spot::Inserted(0, len),
            anchor: None,
            closers: Vec::new(),
        })
    }

    fn plan_backspace(&self, selection: &Selection) -> Plan {
        if !selection.is_empty() {
            return self
                .plan_linked(selection, String::new())
                .unwrap_or_else(|| Plan::plain(selection, String::new()));
        }
        let position = selection.head;
        if position == 0 {
            return Plan::move_to(0);
        }
        let before = self.char_at(position - 1);
        let after = self.char_at(position);
        let pair = rules(self.context_at(position).language);
        let is_pair = BRACKETS
            .iter()
            .any(|&(open, close)| before == Some(open) && after == Some(close))
            || (before == after && before.is_some_and(|ch| pair.quotes.contains(&ch) || ch == '"'))
            || (before == Some('<') && after == Some('>'));
        if is_pair && self.is_closer(position) {
            return Plan::replace(position - 1, position + 1, String::new(), 0);
        }
        let start = prev_boundary(&self.text.slice(..), position);
        let deletion = Selection {
            anchor: start,
            head: position,
            goal_column: None,
        };
        self.plan_linked(&deletion, String::new())
            .unwrap_or_else(|| Plan::plain(&deletion, String::new()))
    }

    /// A typing rule added the character at `position`.
    fn is_closer(&self, position: usize) -> bool {
        self.auto_closers.binary_search(&position).is_ok()
    }

    /// The element that is open before `position` (what `</` would close).
    fn open_element_before(&self, position: usize, html: bool) -> Option<String> {
        let start = position.saturating_sub(WINDOW);
        let chars: Vec<char> = self.text.slice(start..position).chars().collect();
        markup::open_element(&markup::tags(&chars, start, html), html)
    }
}

/// Where a selection end lands after surrounding: behind the opening
/// character (change 0) or before the closing one (change 1).
fn inner_side(selection: &Selection, end: usize) -> Spot {
    if end == selection.start() {
        Spot::Inserted(0, 1)
    } else {
        Spot::Inserted(1, 0)
    }
}

/// The closing character that surrounds a selection, if `ch` opens a pair.
fn surround_partner(rules: &Rules, context: Context, ch: char) -> Option<char> {
    if let Some(&(_, close)) = rules.brackets.iter().find(|(open, _)| *open == ch) {
        return Some(close);
    }
    let quote = rules.quotes.contains(&ch)
        || (matches!(rules.tags, TagRules::Markup { .. }) && "\"'".contains(ch));
    ((quote && context.scope != Scope::Comment) || rules.surround_only.contains(&ch)).then_some(ch)
}

/// In JSX a tag follows `return`, an opening bracket, `=`, `>`, `,`, `?`,
/// `:` or `&&`, or stands at the start of a line.
fn jsx_position(before: &str) -> bool {
    let trimmed = before.trim_end();
    trimmed.is_empty()
        || trimmed.ends_with("return")
        || trimmed.ends_with(['(', '{', '[', '=', '>', ',', '?', ':', '&', '|'])
}

/// All changes of all plans, sorted and without overlaps, and for every
/// (plan, change) its index in that list. Identical changes (two cursors
/// renaming the same tag) are kept once; a change overlapping another is
/// dropped.
fn merge_changes(plans: &[Plan]) -> (Vec<Change>, ChangeIndex) {
    let mut offsets = Vec::with_capacity(plans.len());
    let mut all: Vec<(&Change, usize)> = Vec::with_capacity(plans.len());
    for plan in plans {
        let first = all.len();
        offsets.push(first);
        all.extend(
            plan.changes
                .iter()
                .enumerate()
                .map(|(index, change)| (change, first + index)),
        );
    }
    // Sorting by the flat index too keeps plans and their changes in order.
    all.sort_by_key(|(change, flat)| (change.start, change.end, *flat));
    let mut changes: Vec<Change> = Vec::with_capacity(all.len());
    let mut merged = vec![0; all.len()];
    for (change, flat) in all {
        if let Some(last) = changes.last()
            && (last == change || change.start < last.end)
        {
            // The same change from another cursor, or one that overlaps:
            // keep the first; this plan's spots refer to it.
            merged[flat] = changes.len() - 1;
            continue;
        }
        merged[flat] = changes.len();
        changes.push(change.clone());
    }
    (changes, ChangeIndex { offsets, merged })
}

/// Where the changes of each plan ended up in the merged list.
struct ChangeIndex {
    /// Per plan: the flat index of its first change.
    offsets: Vec<usize>,
    /// Per flat (plan, change) index: the index in the merged list.
    merged: Vec<usize>,
}

impl ChangeIndex {
    fn get(&self, plan: usize, change: usize) -> usize {
        self.merged[self.offsets[plan] + change]
    }
}
