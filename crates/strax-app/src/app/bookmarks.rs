//! Home › Find › Bookmarks (GOAL.md, M25): what the picker does. Ctrl+F2,
//! F2 and Shift+F2 reach the same commands through the keymap.

use iced::{Task, window};

use strax_app::locale::{tr, trf};
use strax_core::{ClipboardText, Command, Document};

use super::{App, Message};
use crate::search_bar::Mode;

/// An entry of the bookmarks picker.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BookmarkEvent {
    Toggle,
    Next,
    Previous,
    /// Bookmark the lines with matches of the search bar's text.
    LinesWithMatches,
    Invert,
    Copy,
    Cut,
    Delete,
    /// Delete the lines without a bookmark.
    DeleteOthers,
    Clear,
}

impl App {
    pub(super) fn on_bookmark(&mut self, id: window::Id, event: BookmarkEvent) -> Task<Message> {
        let command = match event {
            BookmarkEvent::Toggle => Command::ToggleBookmark,
            BookmarkEvent::Next => Command::NextBookmark,
            BookmarkEvent::Previous => Command::PreviousBookmark,
            BookmarkEvent::Invert => Command::InvertBookmarks,
            BookmarkEvent::Delete => Command::DeleteBookmarkedLines,
            BookmarkEvent::DeleteOthers => Command::DeleteUnbookmarkedLines,
            BookmarkEvent::Clear => Command::ClearBookmarks,
            BookmarkEvent::LinesWithMatches => return self.bookmark_matches(id),
            BookmarkEvent::Copy => return self.copy_bookmarked(id, false),
            BookmarkEvent::Cut => return self.copy_bookmarked(id, true),
        };
        self.command(id, command)
    }

    /// The search text of the bar in window `id`, if it is valid.
    pub(super) fn search_text(&self, id: window::Id) -> Option<&str> {
        self.searches
            .get(&id)
            .filter(|bar| bar.matcher().is_some())
            .map(|bar| bar.query.pattern.as_str())
    }

    fn bookmark_matches(&mut self, id: window::Id) -> Task<Message> {
        let query = self
            .searches
            .get(&id)
            .filter(|bar| bar.matcher().is_some())
            .map(|bar| bar.query.clone());
        let Some(query) = query else {
            let task = self.open_search(id, Mode::Find);
            if let Some(tab) = self.focused_tab_mut(id) {
                tab.notice = Some(
                    tr("Type what to find, then choose Bookmarks › Lines with matches again.")
                        .into(),
                );
            }
            return task;
        };
        let before = self.bookmark_count(id);
        let task = self.command(id, Command::BookmarkMatches(query));
        let added = self.bookmark_count(id) - before;
        if let Some(tab) = self.focused_tab_mut(id) {
            tab.notice = Some(match added {
                0 => tr("No other line has a match.").into(),
                1 => tr("1 line bookmarked.").into(),
                added => trf("{} lines bookmarked.", &[&added]),
            });
        }
        task
    }

    fn bookmark_count(&self, id: window::Id) -> usize {
        self.active_document(id)
            .map_or(0, |document| document.bookmarks().len())
    }

    /// The bookmarked lines to the clipboard, as whole lines; cutting
    /// deletes them as well.
    fn copy_bookmarked(&mut self, id: window::Id, cut: bool) -> Task<Message> {
        let Some(text) = self
            .active_document(id)
            .map(Document::bookmarked_text)
            .filter(|text| !text.is_empty())
        else {
            return Task::none();
        };
        let deleted = if cut {
            self.command(id, Command::DeleteBookmarkedLines)
        } else {
            self.dismiss(id);
            Task::none()
        };
        self.last_copy = Some(ClipboardText {
            text: text.clone(),
            parts: vec![text.clone()],
            whole_lines: true,
        });
        Task::batch([deleted, iced::clipboard::write(text)])
    }
}
