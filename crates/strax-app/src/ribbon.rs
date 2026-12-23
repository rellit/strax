//! What the ribbon and the menu offer (docs/DESIGN.md, "Menüband" and
//! "Das Menü"), as fixed data: tabs, groups, buttons with icon, key
//! tip, shortcut and a sentence of explanation. Only groups that are
//! decided ("beschlossen") or approved ("freigegeben") are here; hiding
//! line numbers is not approved and therefore absent.
//!
//! The window draws this data; nothing here knows the window toolkit.

use crate::icons::Icon;
use crate::locale::key_label;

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

/// The key tip of the menu button.
pub const MENU_KEY_TIP: &str = "F";

/// The tooltip of "All occurrences", which also says how to select a
/// column: that is a drag, not a command, so it has no button. On macOS
/// first, then on the other systems; the catalogs translate both, as a
/// build only ever shows one.
pub const ALL_OCCURRENCES_EXPLANATIONS: [&str; 2] = [
    "Puts a cursor on every place with the same text. For a column, drag with Shift+Option held or with the middle mouse button.",
    "Puts a cursor on every place with the same text. For a column, drag with Shift+Alt held or with the middle mouse button.",
];

/// The explanation of [`ALL_OCCURRENCES_EXPLANATIONS`] for this system.
const ALL_OCCURRENCES_EXPLANATION: &str = if cfg!(target_os = "macos") {
    ALL_OCCURRENCES_EXPLANATIONS[0]
} else {
    ALL_OCCURRENCES_EXPLANATIONS[1]
};

/// What a button of the ribbon, an entry of the menu or a field of the
/// status bar asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum UiAction {
    // Menu
    New,
    Open,
    OpenRecent,
    OpenFolder,
    OpenFromServer,
    QuickOpen,
    Save,
    SaveAs,
    Print,
    ExportPdf,
    OpenSession,
    SaveSession,
    SaveWithEncoding,
    ReopenWithEncoding,
    SaveAll,
    ReadOnly,
    NewWindow,
    Settings,
    Updates,
    About,
    Exit,
    // Home
    Paste,
    Cut,
    Copy,
    Undo,
    Redo,
    NextOccurrence,
    AllOccurrences,
    Find,
    Replace,
    GoToLine,
    FindInFiles,
    DuplicateLines,
    DeleteLines,
    SortLines,
    ChangeCase,
    FileTree,
    Terminal,
    Hex,
    Whitespace,
    LineEndingMarks,
    WordWrap,
    Follow,
    ZoomIn,
    ZoomOut,
    ZoomReset,
    // Encoding
    EncodingMenu,
    LineEndingMenu,
    IndentSpaces,
    IndentTabs,
    IndentWidth,
    // Language
    LanguageMenu,
    ToggleLineComment,
    FoldAll,
    UnfoldAll,
    SplitView,
    FunctionList,
    DocumentMap,
    ToggleBlockComment,
    // Tools
    CompareWithFile,
    CompareWithActiveTab,
    CompareWithSaved,
    CompareWithCommit,
    CompareWithClipboard,
    RemoveDuplicateLines,
    TrimTrailingWhitespace,
    RemoveEmptyLines,
    Base64,
    UrlEncoding,
    FormatJson,
    Checksum,
    Bookmarks,
    InsertDateTime,
    InsertNumbers,
    RecordMacro,
    PlayMacro,
    // Header
    ToggleRibbon,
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
    /// The key pressed with Ctrl (Cmd) before, for two-key shortcuts
    /// such as Ctrl+K Ctrl+0.
    pub after: Option<&'static str>,
}

impl Shortcut {
    /// `key` with Ctrl, or Cmd on macOS.
    pub const fn command(key: &'static str) -> Self {
        Self {
            command: true,
            shift: false,
            alt: false,
            key,
            after: None,
        }
    }

    /// Ctrl+K, then `key` with Ctrl (Cmd+K and Cmd on macOS).
    const fn after_k(key: &'static str) -> Self {
        Self {
            after: Some("K"),
            ..Self::command(key)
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
            after: None,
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
        if let Some(first) = self.after {
            let first = Self::command(first).label_for(macos);
            let then = Self {
                after: None,
                ..self
            };
            return format!("{first} {}", then.label_for(macos));
        }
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
            label.push_str(key_label(self.key));
            return label;
        }
        let mut parts = Vec::new();
        if self.command {
            parts.push(key_label("Ctrl"));
        }
        if self.shift {
            parts.push(key_label("Shift"));
        }
        if self.alt {
            parts.push(key_label("Alt"));
        }
        parts.push(key_label(self.key));
        parts.join("+")
    }
}

/// One button of the ribbon or entry of the menu.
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
        name: "File",
        items: &[large(
            UiAction::New,
            "New",
            Icon::NewFile,
            "N",
            Some(Shortcut::command("N")),
            "Opens an empty tab.",
        )],
    },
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
                "O",
                Some(Shortcut::command("D")),
                "Selects the next place with the same text, with a cursor of its own.",
            ),
            small(
                UiAction::AllOccurrences,
                "All occurrences",
                Icon::AllOccurrences,
                "A",
                Some(Shortcut::command_shift("L")),
                ALL_OCCURRENCES_EXPLANATION,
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
                "Searches every file of a folder: the open one, the one of this file, or one you choose.",
            ),
            small(
                UiAction::Bookmarks,
                "Bookmarks",
                Icon::Bookmark,
                "B",
                None,
                "Marks lines to jump between them (Ctrl+F2 sets or removes one, F2 and Shift+F2 jump), bookmarks the lines with matches, and copies, cuts or deletes the bookmarked lines.",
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
        ],
    },
    Group {
        name: "Insert",
        items: &[
            small(
                UiAction::InsertDateTime,
                "Date and time",
                Icon::Calendar,
                "T",
                None,
                "Inserts the date and time in a format you choose, in local time.",
            ),
            small(
                UiAction::InsertNumbers,
                "Numbers",
                Icon::Numbers,
                "U",
                None,
                "Inserts a number sequence at every cursor, like a column editor: start, step, repeat, base and padding.",
            ),
        ],
    },
];

const VIEW: &[Group] = &[
    Group {
        name: "Panels",
        items: &[
            small(
                UiAction::FileTree,
                "File tree",
                Icon::Folder,
                "B",
                Some(Shortcut::command("B")),
                "Shows the opened folder in a column beside the text; without a folder it asks for one.",
            ),
            small(
                UiAction::Terminal,
                "Terminal",
                Icon::Terminal,
                "J",
                Some(Shortcut::command("J")),
                "Shows a terminal below the text of this tab, in the folder of its file.",
            ),
        ],
    },
    Group {
        name: "Window",
        items: &[
            small(
                UiAction::SplitView,
                "Split view",
                Icon::SplitView,
                "I",
                Some(Shortcut::command("2")),
                "Shows a second view beside the text: the same file at another place, or another tab from the tab menu. Ctrl+1 and Ctrl+2 move the keyboard between them.",
            ),
            small(
                UiAction::NewWindow,
                "New window",
                Icon::Window,
                "N",
                Some(Shortcut::command_shift("N")),
                "Opens another window.",
            ),
        ],
    },
    Group {
        name: "Show",
        items: &[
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
            small(
                UiAction::WordWrap,
                "Wrap lines",
                Icon::Wrap,
                "R",
                None,
                "Wraps long lines at the width of the window, at spaces. Up and Down go through the rows.",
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
                "L",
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
        name: "Compare",
        items: &[
            large(
                UiAction::CompareWithFile,
                "Compare with file …",
                Icon::Compare,
                "F",
                None,
                "Compares this tab with a file, side by side.",
            ),
            large(
                UiAction::CompareWithActiveTab,
                "Compare with tab …",
                Icon::CompareTabs,
                "T",
                None,
                "Compares this tab with another open tab.",
            ),
            small(
                UiAction::CompareWithSaved,
                "Compare with saved",
                Icon::Save,
                "S",
                None,
                "Compares the unsaved changes with the file on disk.",
            ),
            small(
                UiAction::CompareWithCommit,
                "Compare with last commit",
                Icon::Commit,
                "M",
                None,
                "Compares this file with its version in the last Git commit.",
            ),
            small(
                UiAction::CompareWithClipboard,
                "Compare with clipboard",
                Icon::Paste,
                "C",
                None,
                "Compares this tab with the text on the clipboard.",
            ),
        ],
    },
];

const ENCODING: &[Group] = &[
    Group {
        name: "Character set",
        items: &[large(
            UiAction::EncodingMenu,
            "UTF-8",
            Icon::Encoding,
            "C",
            None,
            "The character set of the file. Choose to read the file again with another one, when the guess was wrong, or to convert and save it.",
        )],
    },
    Group {
        name: "Line ending",
        items: &[large(
            UiAction::LineEndingMenu,
            "LF",
            Icon::LineFeed,
            "L",
            None,
            "The line ending of the file: LF for Linux and macOS, CRLF for Windows. Choose to convert it in one undo step.",
        )],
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
        items: &[large(
            UiAction::LanguageMenu,
            "Text",
            Icon::Language,
            "L",
            None,
            "The language of the file, for colours, comments and closing brackets. Choose another one, or let Strax detect it again.",
        )],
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
    Group {
        name: "Folding",
        items: &[
            small(
                UiAction::FoldAll,
                "Fold all",
                Icon::FoldAll,
                "F",
                Some(Shortcut::after_k("0")),
                "Folds every block: indented lines, in Markdown the text under a heading. Ctrl+K Ctrl+L folds the block at the cursor.",
            ),
            small(
                UiAction::UnfoldAll,
                "Unfold all",
                Icon::UnfoldAll,
                "U",
                Some(Shortcut::after_k("J")),
                "Shows every folded block again.",
            ),
        ],
    },
    Group {
        name: "Overview",
        items: &[
            small(
                UiAction::FunctionList,
                "Function list",
                Icon::FunctionList,
                "D",
                Some(Shortcut::command("R")),
                "Lists the functions, classes and other definitions of the file, in Markdown its headings; type to narrow the list, Enter jumps there.",
            ),
            small(
                UiAction::DocumentMap,
                "Document map",
                Icon::DocumentMap,
                "M",
                None,
                "Shows the whole file small at the right edge of the text, the visible part marked; click or drag there to scroll.",
            ),
        ],
    },
];

const TOOLS: &[Group] = &[
    Group {
        name: "Text",
        items: &[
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
            small(
                UiAction::Checksum,
                "Checksum",
                Icon::Checksum,
                "C",
                None,
                "MD5, SHA-1, SHA-256 or SHA-512 of the selection, else of the file as saving writes it; copied to the clipboard.",
            ),
        ],
    },
    Group {
        name: "Bytes",
        items: &[large(
            UiAction::Hex,
            "Hex editor",
            Icon::Hex,
            "H",
            None,
            "Shows the bytes of this tab in hexadecimal instead of its text and lets you change them, in hex or as characters.",
        )],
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

/// The menu, top to bottom. `None` is a separator line.
pub const MENU: &[Option<Item>] = &[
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
        UiAction::OpenSession,
        "Open session …",
        Icon::Session,
        "J",
        None,
        "Opens the windows, folders and files of a session you saved.",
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
        UiAction::OpenFromServer,
        "Open from server …",
        Icon::Server,
        "V",
        None,
        "Opens a file on a server over SSH (sftp), as ssh://server/path.",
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
    Some(small(
        UiAction::SaveSession,
        "Save session …",
        Icon::Session,
        "M",
        None,
        "Keeps the open windows with their folders and files under a name, to open them again later.",
    )),
    Some(small(
        UiAction::ReadOnly,
        "Read-only",
        Icon::Lock,
        "K",
        None,
        "Protects the tab's text from changes, or allows them again. Files you may not write open read-only.",
    )),
    Some(small(
        UiAction::Follow,
        "Follow file",
        Icon::Follow,
        "G",
        None,
        "Follows the file as it grows on disk, like tail -f: new lines appear at the end, the tab is read-only meanwhile.",
    )),
    None,
    Some(small(
        UiAction::Print,
        "Print …",
        Icon::Print,
        "H",
        None,
        "Makes a PDF of the tab with line numbers and syntax colours and opens it in your PDF viewer, which prints it.",
    )),
    Some(small(
        UiAction::ExportPdf,
        "Export as PDF …",
        Icon::Pdf,
        "B",
        None,
        "Saves the tab as a PDF with line numbers and syntax colours.",
    )),
    None,
    Some(small(
        UiAction::Settings,
        "Settings",
        Icon::Settings,
        "T",
        Some(Shortcut::command(",")),
        "Theme, tabs, font, editor and start; written to settings.toml.",
    )),
    Some(small(
        UiAction::Updates,
        "Check for updates",
        Icon::Update,
        "U",
        None,
        "Looks for a new release of Strax and shows what changed.",
    )),
    Some(small(
        UiAction::About,
        "About Strax",
        Icon::About,
        "I",
        None,
        "Version and build, links, and the licenses of Strax and its components.",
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

/// The groups of a tab whose small buttons drop their labels when the
/// ribbon is too narrow, in the order they do: from the right, as in
/// Office. Groups with large buttons only are left out, since large
/// buttons keep their labels.
pub fn groups_to_shorten(groups: &[Group]) -> Vec<usize> {
    (0..groups.len())
        .rev()
        .filter(|number| {
            groups[*number]
                .items
                .iter()
                .any(|item| item.size == ItemSize::Small)
        })
        .collect()
}

/// The entries of the menu without separators.
pub fn menu_items() -> impl Iterator<Item = &'static Item> {
    MENU.iter().flatten()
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
    fn groups_drop_the_labels_of_small_buttons_from_the_right() {
        // File has only the large "New" button.
        assert_eq!(
            groups_to_shorten(RibbonTab::Home.groups()),
            [6, 5, 4, 3, 2, 1]
        );
    }

    #[test]
    fn the_ribbon_has_every_decided_and_approved_group() {
        assert_eq!(
            labels(RibbonTab::Home),
            [
                "File",
                "Clipboard",
                "History",
                "Selection",
                "Find",
                "Lines",
                "Insert"
            ]
        );
        assert_eq!(
            labels(RibbonTab::View),
            ["Panels", "Window", "Show", "Font size", "Compare"]
        );
        assert_eq!(
            labels(RibbonTab::Encoding),
            ["Character set", "Line ending", "Indentation"]
        );
        assert_eq!(
            labels(RibbonTab::Language),
            ["Language", "Comments", "Folding", "Overview"]
        );
        assert_eq!(
            labels(RibbonTab::Tools),
            ["Text", "Convert", "Bytes", "Macro"]
        );
    }

    #[test]
    fn hiding_line_numbers_is_not_offered() {
        for tab in RibbonTab::ALL {
            for item in tab.items() {
                let label = item.label.to_lowercase();
                assert!(!label.contains("line number"), "{label}");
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
        check("menu", menu_items().map(|item| item.key_tip).collect());
        let mut header: Vec<&str> = RibbonTab::ALL.iter().map(|tab| tab.key_tip()).collect();
        header.push(MENU_KEY_TIP);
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
