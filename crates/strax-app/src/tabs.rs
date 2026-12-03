//! The tabs of one window, without any window toolkit: the order of the bar,
//! the most recently used order for Ctrl+Tab and the stack of closed tabs for
//! Ctrl+Shift+T. What a tab holds is up to the caller, so the designed tab bar
//! (top, left or right) can draw the same model in its own way.

use std::sync::atomic::{AtomicU64, Ordering};

use strax_core::TabState;

/// How many closed tabs Ctrl+Shift+T can bring back.
pub const CLOSED_LIMIT: usize = 50;

/// Identifies a tab across all windows for as long as the program runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TabId(u64);

impl TabId {
    /// An id no other tab has.
    pub fn unique() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(1);
        TabId(NEXT.fetch_add(1, Ordering::Relaxed))
    }
}

/// A closed tab that Ctrl+Shift+T can open again.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClosedTab {
    /// Its place in the bar when it was closed.
    pub index: usize,
    /// File, cursor and scroll position.
    pub state: TabState,
}

/// The tabs of one window.
#[derive(Debug)]
pub struct TabList<T> {
    /// In the order of the bar.
    tabs: Vec<(TabId, T)>,
    active: Option<TabId>,
    /// Most recently used first. Outside a Ctrl+Tab walk the active tab is
    /// the first.
    recent: Vec<TabId>,
    /// The position in `recent` reached while Ctrl stays held.
    walk: Option<usize>,
    /// Most recently closed last.
    closed: Vec<ClosedTab>,
}

impl<T> Default for TabList<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> TabList<T> {
    /// No tabs.
    pub fn new() -> Self {
        Self {
            tabs: Vec::new(),
            active: None,
            recent: Vec::new(),
            walk: None,
            closed: Vec::new(),
        }
    }

    /// Number of open tabs.
    pub fn len(&self) -> usize {
        self.tabs.len()
    }

    /// No tab is open.
    pub fn is_empty(&self) -> bool {
        self.tabs.is_empty()
    }

    /// Adds a tab at the end of the bar. It becomes active only through
    /// [`TabList::activate`].
    pub fn push(&mut self, content: T) -> TabId {
        self.insert(usize::MAX, content)
    }

    /// Adds a tab at `index` in the bar, or at the end if the bar is shorter.
    pub fn insert(&mut self, index: usize, content: T) -> TabId {
        let id = TabId::unique();
        self.tabs.insert(index.min(self.tabs.len()), (id, content));
        // Least recently used until activated.
        self.recent.push(id);
        id
    }

    /// Makes a tab active and the most recently used one; ends a Ctrl+Tab
    /// walk. Returns false for an unknown tab.
    pub fn activate(&mut self, id: TabId) -> bool {
        if self.index_of(id).is_none() {
            return false;
        }
        self.walk = None;
        self.active = Some(id);
        self.move_to_front(id);
        true
    }

    /// The active tab's id; `None` only when there are no tabs or none was
    /// activated yet.
    pub fn active_id(&self) -> Option<TabId> {
        self.active
    }

    /// The active tab.
    pub fn active(&self) -> Option<&T> {
        self.get(self.active?)
    }

    /// The active tab, for changing it.
    pub fn active_mut(&mut self) -> Option<&mut T> {
        self.get_mut(self.active?)
    }

    /// A tab by id.
    pub fn get(&self, id: TabId) -> Option<&T> {
        self.tabs
            .iter()
            .find(|(tab, _)| *tab == id)
            .map(|(_, content)| content)
    }

    /// A tab by id, for changing it.
    pub fn get_mut(&mut self, id: TabId) -> Option<&mut T> {
        self.tabs
            .iter_mut()
            .find(|(tab, _)| *tab == id)
            .map(|(_, content)| content)
    }

    /// Where a tab is in the bar.
    pub fn index_of(&self, id: TabId) -> Option<usize> {
        self.tabs.iter().position(|(tab, _)| *tab == id)
    }

    /// All tabs in the order of the bar.
    pub fn iter(&self) -> impl Iterator<Item = (TabId, &T)> {
        self.tabs.iter().map(|(id, content)| (*id, content))
    }

    /// All tabs in the order of the bar, for changing them.
    pub fn iter_mut(&mut self) -> impl Iterator<Item = (TabId, &mut T)> {
        self.tabs.iter_mut().map(|(id, content)| (*id, content))
    }

    /// The first tab in the bar whose content matches.
    pub fn find(&self, matches: impl Fn(&T) -> bool) -> Option<TabId> {
        self.tabs
            .iter()
            .find(|(_, content)| matches(content))
            .map(|(id, _)| *id)
    }

    /// Ctrl+Tab (forward) or Ctrl+Shift+Tab (backward): activates the next
    /// tab in the most recently used order. While Ctrl stays held, further
    /// presses go further back; the order changes only when
    /// [`TabList::finish_walk`] is called on releasing Ctrl. Returns the new
    /// active tab.
    pub fn walk_recent(&mut self, backward: bool) -> Option<TabId> {
        let len = self.recent.len();
        if len == 0 {
            return None;
        }
        let position = self.walk.unwrap_or(0);
        let next = if backward {
            (position + len - 1) % len
        } else {
            (position + 1) % len
        };
        self.walk = Some(next);
        self.active = Some(self.recent[next]);
        self.active
    }

    /// Ctrl was released: the tab a Ctrl+Tab walk reached becomes the most
    /// recently used.
    pub fn finish_walk(&mut self) {
        if self.walk.take().is_some()
            && let Some(active) = self.active
        {
            self.move_to_front(active);
        }
    }

    /// Ctrl+PageDown (forward) or Ctrl+PageUp (backward): activates the
    /// neighbour in the bar, wrapping around at the ends.
    pub fn step_in_bar(&mut self, backward: bool) -> Option<TabId> {
        let len = self.tabs.len();
        if len == 0 {
            return None;
        }
        let next = match self.active.and_then(|id| self.index_of(id)) {
            Some(index) if backward => (index + len - 1) % len,
            Some(index) => (index + 1) % len,
            None => 0,
        };
        let id = self.tabs[next].0;
        self.activate(id);
        Some(id)
    }

    /// Removes a tab and returns where it was and what it held. When it was
    /// the active one, the most recently used other tab becomes active.
    pub fn remove(&mut self, id: TabId) -> Option<(usize, T)> {
        self.finish_walk();
        let index = self.index_of(id)?;
        let (_, content) = self.tabs.remove(index);
        self.recent.retain(|tab| *tab != id);
        if self.active == Some(id) {
            self.active = self.recent.first().copied();
        }
        Some((index, content))
    }

    /// Remembers a closed tab for [`TabList::pop_closed`]; the oldest is
    /// forgotten beyond [`CLOSED_LIMIT`].
    pub fn push_closed(&mut self, closed: ClosedTab) {
        if self.closed.len() == CLOSED_LIMIT {
            self.closed.remove(0);
        }
        self.closed.push(closed);
    }

    /// The most recently closed tab, for Ctrl+Shift+T.
    pub fn pop_closed(&mut self) -> Option<ClosedTab> {
        self.closed.pop()
    }

    fn move_to_front(&mut self, id: TabId) {
        self.recent.retain(|tab| *tab != id);
        self.recent.insert(0, id);
    }
}
