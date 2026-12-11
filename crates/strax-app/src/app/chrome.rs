//! The state of the window chrome: the chosen ribbon tab, the open menu or
//! picker, key tips and keyboard focus in the ribbon, and a tab being
//! dragged. One per window; nothing of it is saved except whether the
//! ribbon is collapsed, which lives in the session.

use std::path::PathBuf;

use strax_app::ribbon::{RibbonTab, UiAction};
use strax_app::tabs::TabId;
use strax_core::{Case, Indentation, Language, LineEnding, TextEncoding, Transform};

use super::bookmarks::BookmarkEvent;
use super::insert::InsertEvent;

/// The chrome state of one window.
#[derive(Debug, Default)]
pub struct Chrome {
    pub ribbon_tab: RibbonTab,
    pub popup: Option<Popup>,
    /// The collapsed ribbon is open over the text until an action is
    /// chosen or Esc is pressed.
    pub peek: bool,
    pub key_tips: Option<KeyTips>,
    /// The ribbon button with the keyboard focus (index into the items
    /// of the chosen tab), while key tips are shown.
    pub focus: Option<usize>,
    /// The tab the left button went down on; it follows the cursor along
    /// the bar until the button is released.
    pub dragging: Option<TabId>,
    /// Alt went down without another key so far; releasing it shows the
    /// key tips.
    pub alt_down: bool,
}

impl Chrome {
    /// Closes menus, pickers, key tips and the opened collapsed ribbon.
    /// Returns whether something was open.
    pub fn dismiss(&mut self) -> bool {
        let open = self.popup.is_some() || self.peek || self.key_tips.is_some();
        self.popup = None;
        self.peek = false;
        self.key_tips = None;
        self.focus = None;
        open
    }

    /// Keys go to the chrome, not to the text.
    pub fn takes_keys(&self) -> bool {
        self.key_tips.is_some() || self.popup.is_some()
    }
}

/// A menu or picker that is open.
#[derive(Debug, Clone, PartialEq)]
pub enum Popup {
    Menu {
        /// The "Open recent" submenu is open.
        recent: bool,
    },
    Picker(Picker, Origin),
    /// The context menu of a tab.
    TabMenu(TabId),
    /// The list of all tabs at the end of the tab bar.
    TabList,
}

/// Where a picker was opened, so it opens next to that place.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Origin {
    Ribbon(UiAction),
    StatusBar,
    /// An entry of the menu; the picker opens at the menu button.
    Menu,
}

/// A small choice next to a button: DESIGN.md wants no input fields or
/// galleries in the ribbon itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Picker {
    /// Reopen or save with another character set, before the list.
    EncodingChoice,
    Encoding(EncodingUse),
    Language,
    LineEnding,
    Indentation,
    IndentWidth,
    Case,
    SortOrder,
    Base64,
    Url,
    Zoom,
    /// The other tab for "Compare with tab".
    CompareTab,
    /// Tools › Insert › Date and time.
    DateTime,
    /// Tools › Convert › Checksum.
    Checksum,
    /// Tools › Insert › Numbers: a form, not a list.
    Numbers,
    /// Home › Find › Bookmarks.
    Bookmarks,
}

/// What choosing a character set does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EncodingUse {
    /// Read the file again with it.
    Reopen,
    /// Convert the text and save the file with it.
    Save,
}

/// Key tips are shown; `typed` holds the letters typed so far on this level.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyTips {
    pub level: TipLevel,
    pub typed: String,
}

/// Which key tips are shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TipLevel {
    /// On the menu button and the ribbon tabs.
    Header,
    /// On the buttons of the chosen ribbon tab.
    Ribbon,
    /// On the entries of the menu.
    Menu,
}

/// What the chrome of a window reports.
#[derive(Debug, Clone)]
pub enum UiEvent {
    Action(UiAction),
    ChooseRibbonTab(RibbonTab),
    /// Opens a popup, or closes it when it is the open one.
    Toggle(Popup),
    Dismiss,
    OpenRecent(PathBuf),
    Encoding(EncodingUse, TextEncoding),
    /// `None` detects the language again.
    Language(Option<Language>),
    /// The language picker's "Define a language …" (GOAL.md, M32).
    DefineLanguage,
    LineEnding(LineEnding),
    Indentation(Indentation),
    Case(Case),
    Sort {
        descending: bool,
    },
    Transform(Transform),
    ZoomReset,
    TabPressed(TabId),
    TabEntered(TabId),
    TabMiddleClicked(TabId),
    Tab(TabId, TabCommand),
    /// A double click on the empty part of the tab bar.
    NewTab,
    /// Tools › Insert and the checksums.
    Insert(InsertEvent),
    /// Home › Find › Bookmarks.
    Bookmark(BookmarkEvent),
}

/// The entries of a tab's context menu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TabCommand {
    Close,
    CloseOthers,
    CloseToTheRight,
    CloseSaved,
    CopyPath,
    /// The tab on the other side of the split view (GOAL.md, M29).
    ShowBeside,
}
