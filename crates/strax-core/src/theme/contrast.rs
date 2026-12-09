//! The contrast rules of docs/DESIGN.md, "Kontrastregeln", as data: which
//! colours of a theme are drawn on which, and how far apart they must be.
//! The theme editor warns with them and moves a colour until it meets them.

use super::{Color, ColorKey, Theme};

/// How much contrast a pair of colours needs, after WCAG 2.x.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContrastGoal {
    /// Text: 4.5:1, in a high-contrast theme 7:1.
    Text,
    /// Shapes without text (cursor, accent, invisibles) and text on the
    /// selection: 3:1.
    Shape,
}

impl ContrastGoal {
    /// The ratio to reach; `high` for the goals of a high-contrast theme.
    pub fn ratio(self, high: bool) -> f64 {
        match (self, high) {
            (ContrastGoal::Text, false) => 4.5,
            (ContrastGoal::Text, true) => 7.0,
            (ContrastGoal::Shape, _) => 3.0,
        }
    }
}

/// Two colours of a theme where one is drawn on the other.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ContrastRule {
    pub foreground: ColorKey,
    pub background: ColorKey,
    pub goal: ContrastGoal,
}

impl ContrastRule {
    /// Whether `key` is one of the two colours.
    pub fn involves(&self, key: ColorKey) -> bool {
        self.foreground == key || self.background == key
    }

    /// The other colour of the rule than `key`.
    pub fn partner(&self, key: ColorKey) -> ColorKey {
        if self.foreground == key {
            self.background
        } else {
            self.foreground
        }
    }

    /// Every rule: those of the core test `built_in_themes_keep_the_contrast_
    /// rules`, plus text on the ribbon and on the colours of a comparison,
    /// and the Git marks on the editor and the chrome.
    pub fn all() -> Vec<ContrastRule> {
        use ContrastGoal::{Shape, Text};
        let key = |path: &str| ColorKey::named(path);
        let pairs: [(&str, &str, ContrastGoal); 12] = [
            ("editor.foreground", "editor.background", Text),
            ("ui.text", "ui.chrome", Text),
            ("ui.text_muted", "ui.chrome", Text),
            ("ui.text", "ui.ribbon", Text),
            ("ui.text_muted", "ui.ribbon", Text),
            ("editor.line_number", "editor.current_line", Text),
            ("editor.foreground", "editor.find_match", Text),
            ("ui.accent_on", "ui.accent", Text),
            ("ui.accent_strong", "ui.accent_soft", Text),
            ("editor.whitespace", "editor.background", Shape),
            ("ui.accent", "ui.chrome", Shape),
            ("editor.cursor", "editor.background", Shape),
        ];
        let mut rules: Vec<ContrastRule> = pairs
            .into_iter()
            .filter_map(|(foreground, background, goal)| {
                Some(ContrastRule {
                    foreground: key(foreground)?,
                    background: key(background)?,
                    goal,
                })
            })
            .collect();
        let syntax = ColorKey::ALL.iter().filter(|key| key.table == "syntax");
        let diff = ColorKey::ALL.iter().filter(|key| key.table == "diff");
        for category in syntax {
            for (background, goal) in [
                ("editor.background", Text),
                ("editor.current_line", Text),
                ("editor.selection", Shape),
            ] {
                rules.extend(key(background).map(|background| ContrastRule {
                    foreground: *category,
                    background,
                    goal,
                }));
            }
        }
        for color in diff {
            if color.key.ends_with("_mark") {
                // Bars beside the line numbers and letters in the file
                // tree, which stands on the chrome.
                for background in ["editor.background", "ui.chrome"] {
                    rules.extend(key(background).map(|background| ContrastRule {
                        foreground: *color,
                        background,
                        goal: Shape,
                    }));
                }
            } else {
                rules.extend(key("editor.foreground").map(|foreground| ContrastRule {
                    foreground,
                    background: *color,
                    goal: Text,
                }));
            }
        }
        rules
    }
}

/// A rule a theme misses.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ContrastIssue {
    pub rule: ContrastRule,
    /// The ratio the theme has.
    pub ratio: f64,
    /// The ratio it should have.
    pub goal: f64,
}

/// How far a colour may be moved to meet its rules, in steps of 5 % towards
/// black or white, as the ported themes are made readable.
const STEP: f32 = 0.05;

impl Theme {
    /// The rules this theme misses; `high` holds it to the goals of a
    /// high-contrast theme.
    pub fn contrast_issues(&self, high: bool) -> Vec<ContrastIssue> {
        ContrastRule::all()
            .into_iter()
            .filter_map(|rule| self.issue(rule, high))
            .collect()
    }

    /// Whether the theme meets the goals of a high-contrast theme; a theme
    /// made from one is then held to them.
    pub fn meets_high_contrast(&self) -> bool {
        self.contrast_issues(true).is_empty()
    }

    /// The colour of `key`, moved towards black or white in steps of 5 %
    /// until every rule it takes part in is met, as little as needed. The
    /// colour itself when it meets them already; `None` when no step does.
    pub fn readable_color(&self, key: ColorKey, high: bool) -> Option<Color> {
        let rules: Vec<ContrastRule> = ContrastRule::all()
            .into_iter()
            .filter(|rule| rule.involves(key))
            .collect();
        let start = self.color(key);
        let meets = |color: Color| {
            let mut theme = self.clone();
            theme.set_color(key, color);
            rules.iter().all(|rule| theme.issue(*rule, high).is_none())
        };
        let steps = (1.0 / STEP).round() as u16;
        (0..=steps).find_map(|step| {
            let amount = f32::from(step) * STEP;
            [Color::rgb(0x000000), Color::rgb(0xFFFFFF)]
                .into_iter()
                .map(|extreme| start.mix(extreme, amount))
                .find(|&color| meets(color))
                .map(|color| if step == 0 { start } else { color })
        })
    }

    fn issue(&self, rule: ContrastRule, high: bool) -> Option<ContrastIssue> {
        let ratio = self
            .color(rule.foreground)
            .contrast(self.color(rule.background));
        let goal = rule.goal.ratio(high);
        (ratio < goal).then_some(ContrastIssue { rule, ratio, goal })
    }
}
