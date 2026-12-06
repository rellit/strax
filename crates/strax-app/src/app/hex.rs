//! The hex view of a tab (GOAL.md, M18): Tools › Bytes › Hex editor shows
//! the active tab's bytes as the hex extension renders them, instead of its
//! text; again, the text. A tab without unsaved changes shows its file on disk,
//! read as far as the screen needs it; one with unsaved changes or without
//! a file shows the bytes saving would write. A file that looks binary
//! opens with a notice and a button for this view.
//!
//! The extension runs on the extension thread, which starts with the first
//! view; nothing of it runs before the first frame. A view that fails or
//! stops is closed and says why in the tab's notice.

use iced::font::Weight;
use iced::futures::channel::mpsc;
use iced::widget::{button, column, container, row, text};
use iced::{Alignment, Element, Length, Task, window};

use strax_app::extension_thread::{Bytes, ExtensionThread, Report, ViewKey};
use strax_app::paths;
use strax_app::view_lines::ViewLines;
use strax_core::extension::Limits;

use super::look::{self, Look};
use super::workspace::{Content, HexSource, Tab, TabHex, Window};
use super::{App, Message, WindowEvent};
use crate::extension_view::{ExtensionView, ViewEvent};

/// The view the hex extension offers (`extensions/hex/extension.toml`).
const HEX_VIEW: &str = "hex";
const HEADER_HEIGHT: f32 = 30.0;
const CLOSE_SIZE: f32 = 24.0;

/// What the hex view and the notice of a binary file report.
#[derive(Debug, Clone)]
pub enum HexEvent {
    View(ViewEvent),
    /// The × of the header: the text again.
    Close,
    /// The button of a binary file's notice.
    Show,
}

/// The extension thread, from the first view on.
#[derive(Debug, Default)]
pub struct Extensions {
    thread: Option<ExtensionThread>,
    next_key: ViewKey,
}

impl App {
    /// Tools › Bytes › Hex editor: the active tab's bytes instead of its
    /// text, or its text again.
    pub(super) fn toggle_hex(&mut self, id: window::Id) -> Task<Message> {
        let shown = self
            .window(id)
            .and_then(Window::active)
            .is_some_and(Tab::hex_shown);
        if shown {
            if let Some(tab) = self
                .window_mut(id)
                .and_then(|window| window.tabs.active_mut())
            {
                tab.hex = None;
            }
            return Task::none();
        }
        self.show_hex(id)
    }

    /// Opens the hex view of the active tab; a tab without bytes to show
    /// (a comparison, a file still loading) says why.
    fn show_hex(&mut self, id: window::Id) -> Task<Message> {
        let Some(tab) = self.window(id).and_then(Window::active) else {
            return Task::none();
        };
        let bytes = match hex_bytes(tab) {
            Ok(bytes) => bytes,
            Err(reason) => {
                self.set_active_notice(id, reason);
                return Task::none();
            }
        };
        let (thread, listen) = match self.extension_thread() {
            Ok(started) => started,
            Err(reason) => {
                self.set_active_notice(id, reason);
                return Task::none();
            }
        };
        self.extensions.next_key += 1;
        let key = self.extensions.next_key;
        let (source, bytes) = bytes;
        let handle = thread.open(key, HEX_VIEW, bytes);
        if let Some(tab) = self
            .window_mut(id)
            .and_then(|window| window.tabs.active_mut())
        {
            tab.notice = None;
            tab.hex = Some(TabHex {
                handle,
                source,
                opened: None,
                lines: ViewLines::default(),
            });
        }
        listen
    }

    fn set_active_notice(&mut self, id: window::Id, reason: String) {
        if let Some(tab) = self
            .window_mut(id)
            .and_then(|window| window.tabs.active_mut())
        {
            tab.notice = Some(reason);
        }
    }

    /// The running extension thread; the first call starts it and listens
    /// to its reports.
    fn extension_thread(&mut self) -> Result<(ExtensionThread, Task<Message>), String> {
        if let Some(thread) = &self.extensions.thread {
            return Ok((thread.clone(), Task::none()));
        }
        let config = self.folders.as_ref().map(|folders| folders.config.clone());
        let executable = std::env::current_exe().ok();
        let roots = paths::extension_roots(config.as_deref(), executable.as_deref());
        let (sender, receiver) = mpsc::unbounded();
        let thread = ExtensionThread::start(roots, Limits::default(), move |report| {
            sender.unbounded_send(report).is_ok()
        })
        .map_err(|error| format!("The extensions could not start: {error}"))?;
        self.extensions.thread = Some(thread.clone());
        Ok((thread, Task::run(receiver, Message::Extension)))
    }

    /// A report of the extension thread for the view it names.
    pub(super) fn on_extension_report(&mut self, report: Report) -> Task<Message> {
        let key = match &report {
            Report::Opened { key, .. } | Report::Lines { key, .. } | Report::Failed { key, .. } => {
                *key
            }
        };
        let Some(tab) = self.tab_with_view(key) else {
            // Closed meanwhile.
            return Task::none();
        };
        match report {
            Report::Opened {
                name,
                lines,
                len,
                took,
                ..
            } => {
                let Some(hex) = tab.hex.as_mut() else {
                    return Task::none();
                };
                hex.opened = Some((name, len));
                let rows = hex.lines.rows();
                hex.lines = ViewLines::new(lines);
                hex.lines.set_rows(rows);
                request_lines(hex);
                self.log(&format!(
                    "hex view opened: {len} bytes in {:.1} ms",
                    took.as_secs_f64() * 1000.0
                ));
            }
            Report::Lines { first, lines, .. } => {
                if let Some(hex) = tab.hex.as_mut() {
                    hex.lines.receive(first, lines);
                    request_lines(hex);
                }
            }
            Report::Failed { message, .. } => {
                tab.hex = None;
                tab.notice = Some(message);
            }
        }
        Task::none()
    }

    fn tab_with_view(&mut self, key: ViewKey) -> Option<&mut Tab> {
        self.windows.iter_mut().find_map(|(_, window)| {
            window.tabs.iter_mut().find_map(|(_, tab)| {
                tab.hex
                    .as_ref()
                    .is_some_and(|hex| hex.handle.key() == key)
                    .then_some(tab)
            })
        })
    }

    pub(super) fn on_hex_event(&mut self, id: window::Id, event: HexEvent) -> Task<Message> {
        match event {
            HexEvent::View(ViewEvent::Action(action)) => self.on_action(id, action),
            HexEvent::Close => self.toggle_hex(id),
            HexEvent::Show => self.show_hex(id),
            HexEvent::View(event) => {
                let hex = self
                    .window_mut(id)
                    .and_then(|window| window.tabs.active_mut())
                    .and_then(|tab| tab.hex.as_mut());
                if let Some(hex) = hex {
                    match event {
                        ViewEvent::Rows(rows) => hex.lines.set_rows(rows),
                        ViewEvent::Top(top) => hex.lines.set_top(top),
                        ViewEvent::Action(_) => {}
                    }
                    request_lines(hex);
                }
                Task::none()
            }
        }
    }

    /// The hex view in place of the text: a header saying which bytes it
    /// shows, or `notice` (a save that failed), with × back to the text,
    /// and the lines.
    pub(super) fn hex_view<'a>(
        &'a self,
        hex: &'a TabHex,
        notice: Option<&'a str>,
        interactive: bool,
        look: Look,
    ) -> Element<'a, WindowEvent> {
        let close = button(
            container(text("×").font(look.font).size(18).color(look.text_muted))
                .center(Length::Fill),
        )
        .width(CLOSE_SIZE)
        .height(CLOSE_SIZE)
        .padding(0)
        .on_press(WindowEvent::Hex(HexEvent::Close))
        .style(move |_, status| look.flat_button(status, 6.0, false, false));
        let (name, about) = match &hex.opened {
            Some((name, len)) => (name.clone(), describe(*len, hex.source)),
            None => ("Hex".to_owned(), "Opening …".to_owned()),
        };
        let (about, color) = match notice {
            Some(notice) => (notice.to_owned(), look.warning),
            None => (about, look.text_muted),
        };
        let header = row![
            text(name)
                .font(look.weight(Weight::Semibold))
                .size(look::TEXT_STATUS)
                .color(look.text),
            container(
                text(about)
                    .font(look.font)
                    .size(look::TEXT_STATUS)
                    .color(color)
                    .wrapping(text::Wrapping::None),
            )
            .width(Length::Fill)
            .clip(true),
            close,
        ]
        .spacing(12)
        .padding([0, 8])
        .height(HEADER_HEIGHT)
        .align_y(Alignment::Center);
        let line = container(iced::widget::Space::new())
            .width(Length::Fill)
            .height(1)
            .style(move |_| look.fill(look.border));
        let view =
            ExtensionView::new(hex.handle.key(), &hex.lines, &self.theme).interactive(interactive);
        let view = Element::from(view).map(|event| WindowEvent::Hex(HexEvent::View(event)));
        column![
            container(header).style(move |_| look.fill(look.chrome)),
            line,
            view
        ]
        .into()
    }

    /// A file that looks binary: why it is not shown, `problem` (the hex
    /// view could not open) and a button that shows its bytes.
    pub(super) fn binary_notice<'a>(
        &self,
        reason: &'a str,
        problem: Option<&'a str>,
        look: Look,
    ) -> Element<'a, WindowEvent> {
        let show = button(
            text("Show as hex")
                .font(look.weight(Weight::Semibold))
                .size(look::TEXT_UI),
        )
        .padding([7, 16])
        .on_press(WindowEvent::Hex(HexEvent::Show))
        .style(move |_, status| look.accent_button(status, 9.0));
        let mut card = column![
            text(reason)
                .font(look.font)
                .size(look::TEXT_UI)
                .color(look.text),
        ]
        .spacing(16)
        .max_width(560);
        if let Some(problem) = problem {
            card = card.push(
                text(problem)
                    .font(look.font)
                    .size(look::TEXT_UI)
                    .color(look.warning),
            );
        }
        let card = card.push(show);
        container(card)
            .center(Length::Fill)
            .padding(24)
            .style(move |_| look.fill(look.editor_background))
            .into()
    }
}

/// Asks for the lines the screen needs, if it lacks any.
fn request_lines(hex: &mut TabHex) {
    if let Some((first, count)) = hex.lines.wanted() {
        hex.handle.lines(first, count);
    }
}

/// What the header says about the bytes: how many and from where.
fn describe(len: u64, source: HexSource) -> String {
    let unit = if len == 1 { "byte" } else { "bytes" };
    let count = group_thousands(len);
    match source {
        HexSource::Disk => format!("{count} {unit}, as on disk"),
        HexSource::Unsaved => format!("{count} {unit}, as saving would write them"),
    }
}

/// `1234567` as `1 234 567`, with thin spaces that do not break.
fn group_thousands(value: u64) -> String {
    let digits = value.to_string();
    let mut grouped = String::with_capacity(digits.len() + digits.len() / 3 * 3);
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            grouped.push('\u{202f}');
        }
        grouped.push(digit);
    }
    grouped
}

/// The bytes a hex view of `tab` shows, or why there are none: the file
/// on disk for a tab without unsaved changes or with a file not shown as
/// text, else what saving would write.
fn hex_bytes(tab: &Tab) -> Result<(HexSource, Bytes), String> {
    match &tab.content {
        Content::Ready(document) => {
            if !document.is_dirty()
                && let Some(path) = document.path()
            {
                return Ok((HexSource::Disk, Bytes::File(path.to_path_buf())));
            }
            Ok((HexSource::Unsaved, Bytes::Text(document.save_snapshot())))
        }
        Content::Unavailable(_) | Content::Waiting | Content::Loading => match &tab.path {
            Some(path) => Ok((HexSource::Disk, Bytes::File(path.clone()))),
            None => Err("This tab has no bytes to show as hex.".into()),
        },
        Content::Compare(_) => Err("A comparison cannot be shown as hex.".into()),
    }
}

/// Whether Tools › Bytes › Hex editor can act on `tab`.
pub(super) fn hex_offered(tab: &Tab) -> bool {
    tab.hex_shown() || hex_bytes_available(tab)
}

fn hex_bytes_available(tab: &Tab) -> bool {
    match &tab.content {
        Content::Ready(_) => true,
        Content::Unavailable(_) | Content::Waiting | Content::Loading => tab.path.is_some(),
        Content::Compare(_) => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn large_counts_are_grouped_by_thousands() {
        assert_eq!(group_thousands(0), "0");
        assert_eq!(group_thousands(999), "999");
        assert_eq!(group_thousands(1_000), "1\u{202f}000");
        assert_eq!(group_thousands(104_857_600), "104\u{202f}857\u{202f}600");
    }

    #[test]
    fn the_header_says_where_the_bytes_come_from() {
        assert_eq!(describe(1, HexSource::Disk), "1 byte, as on disk");
        assert_eq!(
            describe(20, HexSource::Unsaved),
            "20 bytes, as saving would write them"
        );
    }
}
