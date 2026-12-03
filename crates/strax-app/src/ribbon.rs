//! What the ribbon and the File menu offer (docs/DESIGN.md, "Menüband" and
//! "Das Datei-Menü"), as fixed data: tabs, groups, buttons with icon, key
//! tip, shortcut and a sentence of explanation. Only groups that are
//! decided ("beschlossen") or approved ("freigegeben") are here; line
//! wrapping and hiding line numbers are not approved and therefore absent.
//!
//! The window draws this data; nothing here knows the window toolkit.

use crate::icons::Icon;

/// The tabs of the ribbon, left to right.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum RibbonTab {
    #[default]
    Home,
    View,
    Encoding,
    Language,
    Tools,
}

impl RibbonTab {
    pub const ALL: [RibbonTab; 5] = [
        RibbonTab::Home,
        RibbonTab::View,
        RibbonTab::Encoding,
        RibbonTab::Language,
        RibbonTab::Tools,
    ];

    /// The name on the tab.
    pub fn name(self) -> &'static str {
        match self {
            RibbonTab::Home => "Home",
            RibbonTab::View => "View",
            RibbonTab::Encoding => "Encoding",
            RibbonTab::Language => "Language",
            RibbonTab::Tools => "Tools",
        }
    }

    /// The key that opens the tab while key tips are shown.
    pub fn key_tip(self) -> &'static str {
        match self {
            RibbonTab::Home => "H",
            RibbonTab::View => "V",
            RibbonTab::Encoding => "E",
            RibbonTab::Language => "L",
            RibbonTab::Tools => "T",
        }
    }

    /// The groups of the tab, left to right.
    pub fn groups(self) -> &'static [Group] {
        match self {
            RibbonTab::Home => HOME,
            RibbonTab::View => VIEW,
            RibbonTab::Encoding => ENCODING,
            RibbonTab::Language => LANGUAGE,
            RibbonTab::Tools => TOOLS,
        }
    }

    /// Every button of the tab in the order focus moves through them.
    pub fn items(self) -> impl Iterator<Item = &'static Item> {
        self.groups().iter().flat_map(|group| group.items.iter())
    }
}

/// The key tip of the File button.
pub const FILE_KEY_TIP: &str = "F";

/// How to select a column. Column selection is a drag, not a mode, so its
/// button explains it instead of switching something on.
pub const COLUMN_SELECTION_HINT: &str = if cfg!(target_os = "macos") {
    "Drag with Shift+Option held, or with the middle mouse button, to select a rectangle across lines."
} else {
    "Drag with Shift+Alt held, or with the middle mouse button, to select a rectangle across lines."
};

/// What a button of the ribbon, an entry of the File menu or a field of the
/// status bar asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum UiAction {
    // File menu
    New,
    Open,
    OpenRecent,
    OpenFolder,
    QuickOpen,
    Save,
    SaveAs,
    SaveWithEncoding,
    ReopenWithEncoding,
    SaveAll,
    NewWindow,
    Settings,
    Exit,
    // Home
    Paste,
    Cut,
    Copy,
    Undo,
    Redo,
    NextOccurrence,
    AllOccurrences,
    ColumnSelection,
    Find,
    Replace,
    GoToLine,
    FindInFiles,
    DuplicateLines,
    DeleteLines,
    SortLines,
    ChangeCase,
    // View
    TabsTop,
    TabsLeft,
    TabsRight,
    FileTree,
    Whitespace,
    LineEndingMarks,
    ZoomIn,
    ZoomOut,
    ZoomReset,
    ThemeLight,
    ThemeDark,
    ThemeHighContrast,
    ThemeSystem,
    // Encoding
    EncodingMenu,
    LineFeed,
    CarriageReturnLineFeed,
    CarriageReturn,
    IndentSpaces,
    IndentTabs,
    IndentWidth,
    // Language
    LanguageMenu,
    DetectLanguage,
    AllLanguages,
    ToggleLineComment,
    ToggleBlockComment,
    // Tools
    CompareWithFile,
    CompareWithActiveTab,
    RemoveDuplicateLines,
    TrimTrailingWhitespace,
    RemoveEmptyLines,
    Base64,
    UrlEncoding,
    FormatJson,
    RecordMacro,
    PlayMacro,
    // Header
    ToggleRibbon,
    ToggleDarkLight,
}

impl UiAction {
    /// Whether the target of the action is built in another milestone and
    /// not connected yet: comparison (M13). Its buttons are shown, but
    /// disabled.
    pub fn awaits_wiring(self) -> bool {
        matches!(
            self,
            UiAction::CompareWithFile | UiAction::CompareWithActiveTab
        )
    }
}

/// How a button is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemSize {
    /// Icon above the label, at least 76 pixels wide: the main action of
    /// a group.
    Large,
    /// Icon left of the label, 40 pixels high, two to a column.
    Small,
}

/// A key combination as it is shown in tooltips and menus.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Shortcut {
    /// Ctrl, or Cmd on macOS.
    pub command: bool,
    pub shift: bool,
    pub alt: bool,
    pub key: &'static str,
}

impl Shortcut {
    const fn command(key: &'static str) -> Self {
        Self {
            command: true,
            shift: false,
            alt: false,
            key,
        }
    }

    const fn command_shift(key: &'static str) -> Self {
        Self {
            shift: true,
            ..Self::command(key)
        }
    }

    const fn shift_alt(key: &'static str) -> Self {
        Self {
            command: false,
            shift: true,
            alt: true,
            key,
        }
    }

    /// Where VS Code gives Linux another key (its desktops and the cursor
    /// keys take some Alt combinations): `linux` there, `other` elsewhere.
    const fn per_system(linux: Self, other: Self) -> Self {
        if cfg!(target_os = "linux") {
            linux
        } else {
            other
        }
    }

    /// Copy lines down: Shift+Alt+Down adds a cursor on Linux.
    const fn duplicate_lines() -> Self {
        Self::per_system(
            Self {
                command: true,
                ..Self::shift_alt("Down")
            },
            Self::shift_alt("Down"),
        )
    }

    /// The combination as text for this system: `Ctrl+Shift+S`, on macOS
    /// `⇧⌘S`.
    pub fn label(self) -> String {
        self.label_for(cfg!(target_os = "macos"))
    }

    /// The combination as text, in the macOS form or the form of the other
    /// systems.
    pub fn label_for(self, macos: bool) -> String {
        if macos {
            let mut label = String::new();
            if self.alt {
                label.push('⌥');
            }
            if self.shift {
                label.push('⇧');
            }
            if self.command {
                label.push('⌘');
            }
            label.push_str(self.key);
            return label;
        }
        let mut parts = Vec::new();
        if self.command {
            parts.push("Ctrl");
        }
        if self.shift {
            parts.push("Shift");
        }
        if self.alt {
            parts.push("Alt");
        }
        parts.push(self.key);
        parts.join("+")
    }
}

/// One button of the ribbon or entry of the File menu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Item {
    pub action: UiAction,
    pub label: &'static str,
    pub icon: Icon,
    pub size: ItemSize,
    /// Letters to type while key tips are shown; prefix-free within a tab.
    pub key_tip: &'static str,
    pub shortcut: Option<Shortcut>,
    /// One sentence for the tooltip.
    pub explanation: &'static str,
}

/// A group of buttons with its name below them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Group {
    pub name: &'static str,
    pub items: &'static [Item],
}

const fn large(
    action: UiAction,
    label: &'static str,
    icon: Icon,
    key_tip: &'static str,
    shortcut: Option<Shortcut>,
    explanation: &'static str,
) -> Item {
    Item {
        action,
        label,
        icon,
        size: ItemSize::Large,
        key_tip,
        shortcut,
        explanation,
    }
}

const fn small(
    action: UiAction,
    label: &'static str,
    icon: Icon,
    key_tip: &'static str,
    shortcut: Option<Shortcut>,
    explanation: &'static str,
) -> Item {
    Item {
        size: ItemSize::Small,
        ..large(action, label, icon, key_tip, shortcut, explanation)
    }
}

const HOME: &[Group] = &[
    Group {
        name: "Clipboard",
        items: &[
            large(
                UiAction::Paste,
                "Paste",
                Icon::Paste,
                "V",
                Some(Shortcut::command("V")),
                "Inserts the clipboard at every cursor.",
            ),
            small(
                UiAction::Cut,
                "Cut",
                Icon::Cut,
                "X",
                Some(Shortcut::command("X")),
                "Moves the selection, or the line without one, to the clipboard.",
            ),
            small(
                UiAction::Copy,
                "Copy",
                Icon::Copy,
                "C",
                Some(Shortcut::command("C")),
                "Copies the selection, or the line without one.",
            ),
        ],
    },
    Group {
        name: "History",
        items: &[
            small(
                UiAction::Undo,
                "Undo",
                Icon::Undo,
                "Z",
                Some(Shortcut::command("Z")),
                "Takes back the last change.",
            ),
            small(
                UiAction::Redo,
                "Redo",
                Icon::Redo,
                "Y",
                Some(Shortcut::command("Y")),
                "Makes the change you took back again.",
            ),
        ],
    },
    Group {
        name: "Selection",
        items: &[
            small(
                UiAction::NextOccurrence,
                "Next occurrence",
                Icon::NextOccurrence,
                "N",
                Some(Shortcut::command("D")),
                "Selects the next place with the same text, with a cursor of its own.",
            ),
            small(
                UiAction::AllOccurrences,
                "All occurrences",
                Icon::AllOccurrences,
                "A",
                Some(Shortcut::command_shift("L")),
                "Puts a cursor on every place with the same text.",
            ),
            small(
                UiAction::ColumnSelection,
                "Column selection",
                Icon::ColumnSelection,
                "B",
                Some(Shortcut::shift_alt("Drag")),
                COLUMN_SELECTION_HINT,
            ),
        ],
    },
    Group {
        name: "Find",
        items: &[
            large(
                UiAction::Find,
                "Find",
                Icon::Search,
                "F",
                Some(Shortcut::command("F")),
                "Searches the text, with options for case, words and patterns.",
            ),
            small(
                UiAction::Replace,
                "Replace",
                Icon::Replace,
                "R",
                Some(Shortcut::command("H")),
                "Searches and replaces, one by one or all at once.",
            ),
            small(
                UiAction::GoToLine,
                "Go to line",
                Icon::GoToLine,
                "G",
                Some(Shortcut::command("G")),
                "Jumps to a line, or a line and column.",
            ),
            small(
                UiAction::FindInFiles,
                "Find in files",
                Icon::FindInFiles,
                "I",
                Some(Shortcut::command_shift("F")),
                "Searches every file of the open folder.",
            ),
        ],
    },
    Group {
        name: "Lines",
        items: &[
            small(
                UiAction::DuplicateLines,
                "Duplicate",
                Icon::DuplicateLines,
                "DU",
                Some(Shortcut::duplicate_lines()),
                "Copies the selected lines below them.",
            ),
            small(
                UiAction::DeleteLines,
                "Delete",
                Icon::DeleteLines,
                "DE",
                Some(Shortcut::command_shift("K")),
                "Deletes the selected lines.",
            ),
            small(
                UiAction::SortLines,
                "Sort",
                Icon::SortLines,
                "S",
                None,
                "Sorts the selected lines, or all lines.",
            ),
            small(
                UiAction::ChangeCase,
                "Upper/lower case",
                Icon::Case,
                "K",
                None,
                "Turns the selection into upper or lower case.",
            ),
        ],
    },
];

const VIEW: &[Group] = &[
    Group {
        name: "Tabs",
        items: &[
            large(
                UiAction::TabsTop,
                "Top",
                Icon::TabsTop,
                "TT",
                None,
                "Shows the tabs in a bar above the text.",
            ),
            large(
                UiAction::TabsLeft,
                "Left",
                Icon::TabsLeft,
                "TL",
                None,
                "Shows the tabs in a column left of the text.",
            ),
            large(
                UiAction::TabsRight,
                "Right",
                Icon::TabsRight,
                "TR",
                None,
                "Shows the tabs in a column right of the text.",
            ),
        ],
    },
    Group {
        name: "Show",
        items: &[
            small(
                UiAction::FileTree,
                "File tree",
                Icon::Folder,
                "F",
                Some(Shortcut::command("B")),
                "Shows the opened folder in a column beside the text; without a folder it asks for one.",
            ),
            small(
                UiAction::Whitespace,
                "Whitespace",
                Icon::Whitespace,
                "W",
                None,
                "Shows spaces and tabs as · and →.",
            ),
            small(
                UiAction::LineEndingMarks,
                "Line endings",
                Icon::LineEndings,
                "E",
                None,
                "Shows LF, CRLF or CR at the end of every line.",
            ),
        ],
    },
    Group {
        name: "Font size",
        items: &[
            small(
                UiAction::ZoomIn,
                "Larger",
                Icon::ZoomIn,
                "I",
                Some(Shortcut::command("+")),
                "Makes the text larger in every tab.",
            ),
            small(
                UiAction::ZoomOut,
                "Smaller",
                Icon::ZoomOut,
                "O",
                Some(Shortcut::command("-")),
                "Makes the text smaller in every tab.",
            ),
            small(
                UiAction::ZoomReset,
                "100 %",
                Icon::ZoomReset,
                "0",
                Some(Shortcut::command("0")),
                "Shows the text at its normal size.",
            ),
        ],
    },
    Group {
        name: "Theme",
        items: &[
            small(
                UiAction::ThemeLight,
                "Light",
                Icon::Sun,
                "L",
                None,
                "Light colours.",
            ),
            small(
                UiAction::ThemeDark,
                "Dark",
                Icon::Moon,
                "D",
                None,
                "Dark colours.",
            ),
            small(
                UiAction::ThemeHighContrast,
                "High contrast",
                Icon::Contrast,
                "H",
                None,
                "Black and white with strong colours, for low vision and bright rooms.",
            ),
            small(
                UiAction::ThemeSystem,
                "Like the system",
                Icon::System,
                "S",
                None,
                "Light or dark as the system is set.",
            ),
        ],
    },
];

const ENCODING: &[Group] = &[
    Group {
        name: "Character set",
        items: &[
            large(
                UiAction::EncodingMenu,
                "UTF-8",
                Icon::Encoding,
                "C",
                None,
                "The character set of the file. Choose to reopen or save with another one.",
            ),
            small(
                UiAction::ReopenWithEncoding,
                "Reopen with …",
                Icon::Reopen,
                "R",
                None,
                "Reads the file again with another character set, when the guess was wrong.",
            ),
            small(
                UiAction::SaveWithEncoding,
                "Save with …",
                Icon::Save,
                "S",
                None,
                "Converts the text to another character set and saves it.",
            ),
        ],
    },
    Group {
        name: "Line ending",
        items: &[
            large(
                UiAction::LineFeed,
                "LF",
                Icon::LineFeed,
                "LF",
                None,
                "Linux and macOS. Converting is one undo step.",
            ),
            large(
                UiAction::CarriageReturnLineFeed,
                "CRLF",
                Icon::CarriageReturnLineFeed,
                "LC",
                None,
                "Windows. Converting is one undo step.",
            ),
            large(
                UiAction::CarriageReturn,
                "CR",
                Icon::CarriageReturn,
                "LR",
                None,
                "Classic Mac OS. Converting is one undo step.",
            ),
        ],
    },
    Group {
        name: "Indentation",
        items: &[
            small(
                UiAction::IndentSpaces,
                "Spaces",
                Icon::IndentSpaces,
                "P",
                None,
                "Indents with spaces and converts existing tabs.",
            ),
            small(
                UiAction::IndentTabs,
                "Tabs",
                Icon::IndentTabs,
                "T",
                None,
                "Indents with tabs and converts existing spaces.",
            ),
            small(
                UiAction::IndentWidth,
                "Width",
                Icon::IndentWidth,
                "W",
                None,
                "Columns per indentation level.",
            ),
        ],
    },
];

const LANGUAGE: &[Group] = &[
    Group {
        name: "Language",
        items: &[
            large(
                UiAction::LanguageMenu,
                "Text",
                Icon::Language,
                "L",
                None,
                "The language of the file, for colours, comments and closing brackets.",
            ),
            small(
                UiAction::DetectLanguage,
                "Detect",
                Icon::DetectLanguage,
                "D",
                None,
                "Detects the language from the file name and the first line.",
            ),
            small(
                UiAction::AllLanguages,
                "All languages …",
                Icon::AllLanguages,
                "A",
                None,
                "Chooses the language by hand.",
            ),
        ],
    },
    Group {
        name: "Comments",
        items: &[
            small(
                UiAction::ToggleLineComment,
                "Comment lines",
                Icon::LineComment,
                "C",
                Some(Shortcut::command("/")),
                "Comments the selected lines out, or in again.",
            ),
            small(
                UiAction::ToggleBlockComment,
                "Comment block",
                Icon::BlockComment,
                "B",
                Some(Shortcut::per_system(
                    Shortcut::command_shift("A"),
                    Shortcut::shift_alt("A"),
                )),
                "Wraps the selection in a block comment, or unwraps it.",
            ),
        ],
    },
];

const TOOLS: &[Group] = &[
    Group {
        name: "Compare",
        items: &[
            large(
                UiAction::CompareWithFile,
                "With file …",
                Icon::Compare,
                "F",
                None,
                "Compares this tab with a file, side by side.",
            ),
            large(
                UiAction::CompareWithActiveTab,
                "With tab …",
                Icon::CompareTabs,
                "T",
                None,
                "Compares this tab with another open tab.",
            ),
        ],
    },
    Group {
        name: "Text",
        items: &[
            small(
                UiAction::RemoveDuplicateLines,
                "Remove duplicates",
                Icon::RemoveDuplicates,
                "D",
                None,
                "Keeps the first of repeated lines in the selection, or the whole text.",
            ),
            small(
                UiAction::TrimTrailingWhitespace,
                "Trim line ends",
                Icon::TrimWhitespace,
                "W",
                None,
                "Removes spaces and tabs at the end of the lines.",
            ),
            small(
                UiAction::RemoveEmptyLines,
                "Remove empty lines",
                Icon::RemoveEmptyLines,
                "E",
                None,
                "Removes empty and blank lines.",
            ),
        ],
    },
    Group {
        name: "Convert",
        items: &[
            small(
                UiAction::Base64,
                "Base64",
                Icon::Base64,
                "B",
                None,
                "Encodes the selection as Base64, or decodes it.",
            ),
            small(
                UiAction::UrlEncoding,
                "URL encoding",
                Icon::Url,
                "U",
                None,
                "Encodes the selection for a URL, or decodes it.",
            ),
            small(
                UiAction::FormatJson,
                "Format JSON",
                Icon::Json,
                "J",
                None,
                "Indents JSON; numbers and key order stay exactly as they are.",
            ),
        ],
    },
    Group {
        name: "Macro",
        items: &[
            large(
                UiAction::RecordMacro,
                "Record",
                Icon::Record,
                "R",
                None,
                "Records what you do to the text until you click again.",
            ),
            large(
                UiAction::PlayMacro,
                "Play",
                Icon::Play,
                "P",
                None,
                "Does the recorded steps again, at every cursor.",
            ),
        ],
    },
];

/// The File menu, top to bottom. `None` is a separator line.
pub const FILE_MENU: &[Option<Item>] = &[
    Some(small(
        UiAction::New,
        "New",
        Icon::NewFile,
        "N",
        Some(Shortcut::command("N")),
        "An empty tab.",
    )),
    Some(small(
        UiAction::Open,
        "Open …",
        Icon::Open,
        "O",
        Some(Shortcut::command("O")),
        "Opens files in tabs.",
    )),
    Some(small(
        UiAction::OpenRecent,
        "Open recent",
        Icon::Reopen,
        "R",
        None,
        "Files you opened lately.",
    )),
    Some(small(
        UiAction::OpenFolder,
        "Open folder …",
        Icon::Folder,
        "D",
        Some(Shortcut::command_shift("O")),
        "Opens a folder for this window.",
    )),
    Some(small(
        UiAction::QuickOpen,
        "Quick open …",
        Icon::Search,
        "P",
        Some(Shortcut::command("P")),
        "Finds a file of the folder, or a recent file, by a few letters of its name.",
    )),
    None,
    Some(small(
        UiAction::Save,
        "Save",
        Icon::Save,
        "S",
        Some(Shortcut::command("S")),
        "Saves the active tab.",
    )),
    Some(small(
        UiAction::SaveAs,
        "Save as …",
        Icon::Save,
        "A",
        Some(Shortcut::command_shift("S")),
        "Saves the active tab under another name.",
    )),
    Some(small(
        UiAction::SaveWithEncoding,
        "Save with character set …",
        Icon::Encoding,
        "E",
        None,
        "Converts the text to another character set and saves it.",
    )),
    Some(small(
        UiAction::ReopenWithEncoding,
        "Reopen with character set …",
        Icon::Reopen,
        "C",
        None,
        "Reads the file again with another character set.",
    )),
    Some(small(
        UiAction::SaveAll,
        "Save all",
        Icon::Save,
        "L",
        None,
        "Saves every tab with changes.",
    )),
    None,
    Some(small(
        UiAction::NewWindow,
        "New window",
        Icon::Window,
        "W",
        Some(Shortcut::command_shift("N")),
        "Opens another window.",
    )),
    Some(small(
        UiAction::Settings,
        "Settings",
        Icon::Settings,
        "T",
        Some(Shortcut::command(",")),
        "Opens settings.toml as a tab; saving it applies it.",
    )),
    Some(small(
        UiAction::Exit,
        "Exit",
        Icon::Close,
        "X",
        None,
        "Closes every window. Unsaved tabs come back at the next start.",
    )),
];

/// The entries of the File menu without separators.
pub fn file_menu_items() -> impl Iterator<Item = &'static Item> {
    FILE_MENU.iter().flatten()
}

/// Key tips while some letters are typed: the items whose tip starts with
/// `typed`, and the one that is complete, if any.
pub fn match_key_tip<'a>(items: impl Iterator<Item = &'a Item>, typed: &str) -> KeyTipMatch<'a> {
    let mut candidates = Vec::new();
    for item in items {
        if item.key_tip == typed {
            return KeyTipMatch::Complete(item);
        }
        if item.key_tip.starts_with(typed) {
            candidates.push(item);
        }
    }
    if candidates.is_empty() {
        KeyTipMatch::None
    } else {
        KeyTipMatch::Partial
    }
}

/// See [`match_key_tip`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyTipMatch<'a> {
    Complete(&'a Item),
    /// Some tips start with what was typed; wait for the next letter.
    Partial,
    /// No tip starts with what was typed.
    None,
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    fn labels(tab: RibbonTab) -> Vec<&'static str> {
        tab.groups().iter().map(|group| group.name).collect()
    }

    #[test]
    fn the_ribbon_has_every_decided_and_approved_group() {
        assert_eq!(
            labels(RibbonTab::Home),
            ["Clipboard", "History", "Selection", "Find", "Lines"]
        );
        assert_eq!(
            labels(RibbonTab::View),
            ["Tabs", "Show", "Font size", "Theme"]
        );
        assert_eq!(
            labels(RibbonTab::Encoding),
            ["Character set", "Line ending", "Indentation"]
        );
        assert_eq!(labels(RibbonTab::Language), ["Language", "Comments"]);
        assert_eq!(
            labels(RibbonTab::Tools),
            ["Compare", "Text", "Convert", "Macro"]
        );
    }

    #[test]
    fn line_wrapping_and_hiding_line_numbers_are_not_offered() {
        for tab in RibbonTab::ALL {
            for item in tab.items() {
                let label = item.label.to_lowercase();
                assert!(
                    !label.contains("wrap") && !label.contains("line number"),
                    "{label}"
                );
            }
        }
    }

    #[test]
    fn every_group_leads_with_at_most_one_kind_of_large_button() {
        // Large buttons come first in a group, small ones after them.
        for tab in RibbonTab::ALL {
            for group in tab.groups() {
                let first_small = group
                    .items
                    .iter()
                    .position(|item| item.size == ItemSize::Small)
                    .unwrap_or(group.items.len());
                assert!(
                    group.items[first_small..]
                        .iter()
                        .all(|item| item.size == ItemSize::Small),
                    "{}",
                    group.name
                );
            }
        }
    }

    #[test]
    fn key_tips_are_unique_and_no_tip_starts_another() {
        let check = |name: &str, tips: Vec<&str>| {
            for (index, tip) in tips.iter().enumerate() {
                assert!(!tip.is_empty(), "{name}: empty tip");
                for (other_index, other) in tips.iter().enumerate() {
                    assert!(
                        index == other_index || !other.starts_with(tip),
                        "{name}: {tip} and {other}"
                    );
                }
            }
        };
        for tab in RibbonTab::ALL {
            check(tab.name(), tab.items().map(|item| item.key_tip).collect());
        }
        check(
            "File menu",
            file_menu_items().map(|item| item.key_tip).collect(),
        );
        let mut header: Vec<&str> = RibbonTab::ALL.iter().map(|tab| tab.key_tip()).collect();
        header.push(FILE_KEY_TIP);
        check("header", header);
    }

    #[test]
    fn every_action_appears_once_in_the_ribbon() {
        let mut seen = HashSet::new();
        for tab in RibbonTab::ALL {
            for item in tab.items() {
                assert!(seen.insert(item.action), "{:?} twice", item.action);
            }
        }
    }

    #[test]
    fn only_comparison_waits_for_its_milestone() {
        let waiting: Vec<UiAction> = RibbonTab::ALL
            .iter()
            .flat_map(|tab| tab.items())
            .map(|item| item.action)
            .filter(|action| action.awaits_wiring())
            .collect();
        assert_eq!(
            waiting,
            [UiAction::CompareWithFile, UiAction::CompareWithActiveTab]
        );
    }

    #[test]
    fn typed_letters_narrow_the_key_tips_down() {
        let items = || RibbonTab::Home.items();
        assert_eq!(match_key_tip(items(), "D"), KeyTipMatch::Partial);
        assert!(matches!(
            match_key_tip(items(), "DE"),
            KeyTipMatch::Complete(item) if item.action == UiAction::DeleteLines
        ));
        assert!(matches!(
            match_key_tip(items(), "V"),
            KeyTipMatch::Complete(item) if item.action == UiAction::Paste
        ));
        assert_eq!(match_key_tip(items(), "Q"), KeyTipMatch::None);
    }

    #[test]
    fn shortcuts_read_like_the_system_writes_them() {
        let save_as = Shortcut::command_shift("S");
        assert_eq!(save_as.label_for(false), "Ctrl+Shift+S");
        assert_eq!(save_as.label_for(true), "⇧⌘S");
        assert_eq!(Shortcut::shift_alt("A").label_for(false), "Shift+Alt+A");
    }

    #[test]
    fn lines_are_duplicated_with_the_keys_vs_code_has_on_this_system() {
        let label = Shortcut::duplicate_lines().label_for(false);
        if cfg!(target_os = "linux") {
            assert_eq!(label, "Ctrl+Shift+Alt+Down");
        } else {
            assert_eq!(label, "Shift+Alt+Down");
        }
    }
}
