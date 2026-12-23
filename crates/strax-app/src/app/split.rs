//! The second view (GOAL.md, M29; docs/DESIGN.md, "Zweite Ansicht"): the
//! text area shows two sides. The side with the keyboard always shows the
//! active tab, so everything that acts on the active tab acts there. The
//! other side shows another tab, or the active one at another place with
//! cursors of its own (parked in the document).

use std::ops::Range;

use iced::{Task, window};
use strax_app::tabs::TabId;

use super::workspace::{Tab, Window};
use super::{App, Message};
use crate::editor::ViewState;

/// The two sides of the text area.
#[derive(Debug)]
pub struct Split {
    /// The tab on the side without the keyboard.
    pub other: TabId,
    /// The scroll position of that side while it shows the active tab
    /// too; a tab of its own keeps its own.
    pub view: ViewState,
    /// The side with the keyboard is the right one.
    pub active_right: bool,
    /// The active tab as the split last saw it, to notice when the tab
    /// bar, Ctrl+Tab or opening a file changes it.
    active: TabId,
}

impl Split {
    /// Both sides show the same tab.
    pub fn same(&self) -> bool {
        self.other == self.active
    }
}

impl Window {
    /// Shows `tab` on the side without the keyboard, which opens right of
    /// the active tab. The active tab itself gets a second place with
    /// cursors of its own, starting where the first one is.
    pub fn show_beside(&mut self, tab: TabId) {
        let Some(active) = self.tabs.active_id() else {
            return;
        };
        if self.tabs.get(tab).is_none()
            || self.split.as_ref().is_some_and(|split| split.other == tab)
        {
            return;
        }
        let active_right = self.split.as_ref().is_some_and(|split| split.active_right);
        self.close_split();
        let mut view = ViewState::default();
        if tab == active
            && let Some(shown) = self.tabs.get_mut(active)
        {
            view = ViewState::starting_at(shown.view.top_line());
            if let Some(document) = shown.document_mut() {
                document.park_selections();
            }
        }
        self.split = Some(Split {
            other: tab,
            view,
            active_right,
            active,
        });
    }

    /// One side again; a second place in the same tab is forgotten.
    pub fn close_split(&mut self) {
        let Some(split) = self.split.take() else {
            return;
        };
        if split.same()
            && let Some(document) = self.tabs.get_mut(split.other).and_then(Tab::document_mut)
        {
            document.drop_parked_selections();
        }
    }

    /// The keyboard goes to the other side when both show the same tab:
    /// the places and cursors change sides. With two tabs the application
    /// activates the other one instead (see [`Window::follow_split`]).
    fn swap_places(&mut self) {
        let Some(split) = &mut self.split else {
            return;
        };
        let Some(tab) = self.tabs.get_mut(split.other) else {
            return;
        };
        split.active_right = !split.active_right;
        std::mem::swap(&mut tab.view, &mut split.view);
        if let Some(document) = tab.document_mut() {
            document.swap_parked_selections();
        }
        // Both sides report their lines again, for the colours.
        tab.view.forget_visible();
        split.view.forget_visible();
    }

    /// After every update: follows a change of the active tab made
    /// elsewhere, and closes the split when one of its tabs closed.
    pub fn follow_split(&mut self) {
        let Some(split) = &self.split else {
            return;
        };
        let (old, other) = (split.active, split.other);
        let active = self.tabs.active_id();
        if self.tabs.get(old).is_none() || self.tabs.get(other).is_none() || active.is_none() {
            self.close_split();
            return;
        }
        let Some(active) = active.filter(|&active| active != old) else {
            return;
        };
        let Some(split) = &mut self.split else {
            return;
        };
        if split.same() {
            // The other side keeps the tab at its own place and cursors.
            if let Some(tab) = self.tabs.get_mut(old) {
                std::mem::swap(&mut tab.view, &mut split.view);
                if let Some(document) = tab.document_mut() {
                    document.swap_parked_selections();
                    document.drop_parked_selections();
                }
                tab.view.forget_visible();
            }
        } else if active == other {
            // The tab of the other side was chosen: the keyboard goes there.
            split.other = old;
            split.active_right = !split.active_right;
        }
        split.active = active;
    }

    /// The tab on the side without the keyboard and the view it is shown
    /// in.
    pub fn other_side(&self) -> Option<(&Tab, &ViewState)> {
        let split = self.split.as_ref()?;
        let tab = self.tabs.get(split.other)?;
        let view = if split.same() { &split.view } else { &tab.view };
        Some((tab, view))
    }
}

impl App {
    /// After every update: every split view follows changes of the active
    /// tab and closes with its tabs.
    pub(super) fn follow_splits(&mut self) {
        let mut forget = Vec::new();
        for (id, window) in &mut self.windows {
            let had = window.split.as_ref().map(Split::same);
            window.follow_split();
            let has = window.split.as_ref().map(Split::same);
            if had == Some(true) && has != Some(true) {
                forget.push(*id);
            }
        }
        for id in forget {
            self.forget_also_lines(id);
        }
    }

    /// View › Window › Split view: opens it with the active tab, or closes it.
    pub(super) fn toggle_split(&mut self, id: window::Id) -> Task<Message> {
        let Some(window) = self.window_mut(id) else {
            return Task::none();
        };
        if window.split.is_some() {
            window.close_split();
            self.forget_also_lines(id);
            return Task::none();
        }
        let Some(active) = window.tabs.active_id() else {
            return Task::none();
        };
        self.show_beside(id, active)
    }

    /// Shows `tab` on the other side (tab menu › Show beside).
    pub(super) fn show_beside(&mut self, id: window::Id, tab: TabId) -> Task<Message> {
        let Some(window) = self.window_mut(id) else {
            return Task::none();
        };
        window.show_beside(tab);
        self.load_tab(id, tab)
    }

    /// Ctrl+1 and Ctrl+2: the keyboard to the left or right side; Ctrl+2
    /// opens the second view with the active tab first.
    pub(super) fn focus_side(&mut self, id: window::Id, right: bool) -> Task<Message> {
        let Some(window) = self.window_mut(id) else {
            return Task::none();
        };
        let open = window.split.is_some();
        let task = if !open && right {
            let active = window.tabs.active_id();
            active.map_or_else(Task::none, |active| self.show_beside(id, active))
        } else {
            Task::none()
        };
        let Some(window) = self.window_mut(id) else {
            return task;
        };
        let wrong_side = window
            .split
            .as_ref()
            .is_some_and(|split| split.active_right != right);
        if !wrong_side {
            return task;
        }
        Task::batch([task, self.focus_other_side(id)])
    }

    /// The keyboard to the side that does not have it (a click there).
    pub(super) fn focus_other_side(&mut self, id: window::Id) -> Task<Message> {
        let Some(window) = self.window_mut(id) else {
            return Task::none();
        };
        let Some(split) = &window.split else {
            return Task::none();
        };
        if split.same() {
            window.swap_places();
            self.forget_also_lines(id);
            return Task::none();
        }
        let other = split.other;
        let task = self.show(id, other);
        if let Some(window) = self.window_mut(id) {
            window.follow_split();
        }
        task
    }

    /// The other side shows `lines`: the colours for them.
    pub(super) fn on_other_lines(&mut self, id: window::Id, lines: Range<usize>) -> Task<Message> {
        let Some(window) = self.window_mut(id) else {
            return Task::none();
        };
        let Some(split) = &window.split else {
            return Task::none();
        };
        let (other, same) = (split.other, split.same());
        if same {
            self.show_also_lines(id, other, Some(lines));
        } else {
            self.show_lines_of(id, other, lines);
        }
        Task::none()
    }
}
