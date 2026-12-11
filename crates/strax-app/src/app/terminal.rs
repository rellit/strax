//! The terminal of each tab (GOAL.md, M17): shown below the text with
//! View › Panels › Terminal or Ctrl+J, started on first use in the folder of
//! the tab's file (in the home folder for a tab without one). Its shell
//! keeps running while the tab is in the background or the terminal is
//! hidden; closing the tab ends it, and `exit` closes the terminal.
//!
//! Nothing here runs before the first frame: the channel for the
//! terminals' events and the first pseudo console come with the first
//! terminal.

use std::sync::Arc;

use iced::advanced::widget::{operate, operation};
use iced::futures::channel::mpsc;
use iced::widget::{button, column, container, row, text};
use iced::{Alignment, Element, Length, Task, font::Weight, window};

use strax_app::locale::{tr, trf};
use strax_app::terminal::{self, Event, Launch, Terminal};

use super::folder_view::Focus;
use super::look::{self, Look};
use super::workspace::{TabTerminal, Window};
use super::{App, Message, WindowEvent};
use crate::divider::{self, Divider};
use crate::terminal_view::{TerminalEvent, TerminalView};

/// Height of the panel at first, logical pixels.
pub const DEFAULT_HEIGHT: f32 = 260.0;
/// The panel never gets lower than this: the header and a few rows.
const MIN_HEIGHT: f32 = 96.0;
const HEADER_HEIGHT: f32 = 30.0;
const CLOSE_SIZE: f32 = 24.0;
/// Columns a terminal starts with, before its area is measured.
const FIRST_COLS: u16 = 80;

/// What the panel of a terminal reports.
#[derive(Debug, Clone)]
pub enum PanelEvent {
    View(TerminalEvent),
    /// The divider above was dragged: the panel's new height.
    Height(f32),
    /// The × of the header: the terminal is hidden and keeps running.
    Hide,
}

/// What all terminals share.
#[derive(Debug)]
pub struct Terminals {
    /// Where the terminals report their output and their end, from the
    /// first terminal on.
    events: Option<mpsc::UnboundedSender<(u64, Event)>>,
    /// The height of the panel in every window.
    pub height: f32,
}

impl Default for Terminals {
    fn default() -> Self {
        Self {
            events: None,
            height: DEFAULT_HEIGHT,
        }
    }
}

/// What Ctrl+J does with the active tab's terminal.
enum Toggle {
    Start,
    Show,
    Hide,
}

impl App {
    /// Ctrl+J: starts the active tab's terminal or shows it and gives it the
    /// keyboard; if it already has the keyboard, hides it.
    pub(super) fn toggle_terminal(&mut self, id: window::Id) -> Task<Message> {
        let Some(window) = self.window_mut(id) else {
            return Task::none();
        };
        let focused = window.folder_view.focus == Focus::Terminal;
        let toggle = match window.active().and_then(|tab| tab.terminal.as_ref()) {
            None if window.active().is_some() => Toggle::Start,
            None => return Task::none(),
            Some(panel) if panel.open && focused => Toggle::Hide,
            Some(_) => Toggle::Show,
        };
        match toggle {
            Toggle::Start => self.start_terminal(id),
            Toggle::Show => {
                self.set_terminal_open(id, true);
                self.focus_terminal(id)
            }
            Toggle::Hide => {
                self.set_terminal_open(id, false);
                Task::none()
            }
        }
    }

    /// Starts a shell for the active tab, shown and with the keyboard; a
    /// shell that cannot start is reported on the tab.
    fn start_terminal(&mut self, id: window::Id) -> Task<Message> {
        let (sender, channel) = self.terminal_channel();
        let notify: terminal::Notify = Arc::new(move |terminal, event| {
            // The receiver lives as long as the application.
            let _ = sender.unbounded_send((terminal, event));
        });
        let shell = terminal::shell(
            self.settings.terminal_shell.as_deref(),
            |name| std::env::var_os(name),
            |path| path.exists(),
        );
        let program = shell.program.to_string_lossy().into_owned();
        let rows = ((self.terminals.height - HEADER_HEIGHT) / self.theme.line_height).max(1.0);
        let home = std::env::home_dir();
        let Some(tab) = self
            .window_mut(id)
            .and_then(|window| window.tabs.active_mut())
        else {
            return channel;
        };
        let launch = Launch {
            shell,
            directory: terminal::working_directory(tab.path.as_deref(), home.as_deref()),
            size: terminal::Size::new(rows as u16, FIRST_COLS),
        };
        match Terminal::start(launch, notify) {
            Ok(terminal) => {
                tab.terminal = Some(TabTerminal {
                    terminal,
                    open: true,
                });
                Task::batch([channel, self.focus_terminal(id)])
            }
            Err(error) => {
                tab.notice = Some(trf(
                    "The terminal could not start {}: {}",
                    &[&program, &error],
                ));
                channel
            }
        }
    }

    /// The sender for a new terminal; the first one also starts listening.
    fn terminal_channel(&mut self) -> (mpsc::UnboundedSender<(u64, Event)>, Task<Message>) {
        if let Some(sender) = &self.terminals.events {
            return (sender.clone(), Task::none());
        }
        let (sender, receiver) = mpsc::unbounded();
        self.terminals.events = Some(sender.clone());
        let listen = Task::run(receiver, |(terminal, event)| {
            Message::Terminal(terminal, event)
        });
        (sender, listen)
    }

    /// Shows or hides the active tab's terminal; hidden, the text gets the
    /// keyboard back.
    fn set_terminal_open(&mut self, id: window::Id, open: bool) {
        let Some(window) = self.window_mut(id) else {
            return;
        };
        if let Some(panel) = window
            .tabs
            .active_mut()
            .and_then(|tab| tab.terminal.as_mut())
        {
            panel.open = open;
        }
        if !open && window.folder_view.focus == Focus::Terminal {
            window.folder_view.focus = Focus::Text;
        }
    }

    /// The terminal takes the keyboard from the text, the file tree and the
    /// fields of the search bar.
    fn focus_terminal(&mut self, id: window::Id) -> Task<Message> {
        self.search_lost_focus(id);
        if let Some(window) = self.window_mut(id) {
            window.folder_view.focus = Focus::Terminal;
        }
        operate(operation::focusable::unfocus())
    }

    /// Output of a terminal (it is drawn with the next frame) or its end.
    pub(super) fn on_terminal_event(&mut self, terminal: u64, event: Event) -> Task<Message> {
        match event {
            // Every message redraws the windows; the terminal's widget
            // takes the output when it draws it.
            Event::Output => Task::none(),
            Event::Exited(_) => {
                self.close_terminal(terminal);
                Task::none()
            }
        }
    }

    /// The shell ended: its terminal goes, and the text of its tab gets
    /// the keyboard back.
    fn close_terminal(&mut self, terminal: u64) {
        for (_, window) in &mut self.windows {
            let active = window.tabs.active_id();
            let found = window.tabs.iter_mut().find(|(_, tab)| {
                tab.terminal
                    .as_ref()
                    .is_some_and(|panel| panel.terminal.id() == terminal)
            });
            if let Some((tab_id, tab)) = found {
                tab.terminal = None;
                if Some(tab_id) == active && window.folder_view.focus == Focus::Terminal {
                    window.folder_view.focus = Focus::Text;
                }
                return;
            }
        }
    }

    pub(super) fn on_panel_event(&mut self, id: window::Id, event: PanelEvent) -> Task<Message> {
        match event {
            PanelEvent::Height(height) => {
                self.terminals.height = height.max(MIN_HEIGHT);
                Task::none()
            }
            PanelEvent::Hide => {
                self.set_terminal_open(id, false);
                Task::none()
            }
            PanelEvent::View(TerminalEvent::Focus) => self.focus_terminal(id),
            PanelEvent::View(TerminalEvent::Action(action)) => self.on_action(id, action),
            PanelEvent::View(TerminalEvent::Copy(text)) => iced::clipboard::write(text),
            PanelEvent::View(event) => {
                if let Some(terminal) = self.active_terminal_mut(id) {
                    match event {
                        TerminalEvent::Input(bytes) => terminal.write(bytes),
                        TerminalEvent::Scroll(rows) => terminal.scroll(rows),
                        TerminalEvent::Resize(size) => terminal.resize(size),
                        TerminalEvent::Focus
                        | TerminalEvent::Action(_)
                        | TerminalEvent::Copy(_) => {}
                    }
                }
                Task::none()
            }
        }
    }

    /// Paste while the terminal has the keyboard: the text goes to the
    /// shell. Returns whether it did.
    pub(super) fn paste_into_terminal(&mut self, id: window::Id, text: &str) -> bool {
        let focused = self
            .window(id)
            .is_some_and(|window| window.folder_view.focus == Focus::Terminal);
        match self.active_terminal_mut(id) {
            Some(terminal) if focused => {
                terminal.paste(text);
                true
            }
            _ => false,
        }
    }

    /// Whether the terminal has the keyboard: keys such as Escape are the
    /// shell's then.
    pub(super) fn terminal_has_focus(&self, id: window::Id) -> bool {
        self.window(id)
            .is_some_and(|window| window.folder_view.focus == Focus::Terminal)
    }

    fn active_terminal_mut(&mut self, id: window::Id) -> Option<&mut Terminal> {
        let tab = self.window_mut(id)?.tabs.active_mut()?;
        tab.terminal
            .as_mut()
            .filter(|panel| panel.open)
            .map(|panel| &mut panel.terminal)
    }

    /// After every update: a window whose terminal has the keyboard but
    /// is gone from view (another tab, a closed tab) gives it back to the
    /// text.
    pub(super) fn settle_terminal_focus(&mut self) {
        for (_, window) in &mut self.windows {
            let shown = window
                .active()
                .and_then(|tab| tab.terminal.as_ref())
                .is_some_and(|panel| panel.open);
            if window.folder_view.focus == Focus::Terminal && !shown {
                window.folder_view.focus = Focus::Text;
            }
        }
    }

    /// The active tab's terminal below the text, if it is shown: the
    /// divider, a header with the folder and ×, and the screen.
    pub(super) fn terminal_panel<'a>(
        &'a self,
        window: &'a Window,
        look: Look,
        interactive: bool,
    ) -> Option<Element<'a, WindowEvent>> {
        let panel = window
            .active()?
            .terminal
            .as_ref()
            .filter(|panel| panel.open)?;
        let height = self.terminals.height;
        let divider = Element::from(Divider::new(height, look.border))
            .map(|height| WindowEvent::Terminal(PanelEvent::Height(height)));
        let close = button(
            container(text("×").font(look.font).size(18).color(look.text_muted))
                .center(Length::Fill),
        )
        .width(CLOSE_SIZE)
        .height(CLOSE_SIZE)
        .padding(0)
        .on_press(WindowEvent::Terminal(PanelEvent::Hide))
        .style(move |_, status| look.flat_button(status, 6.0, false, false));
        let folder = panel.terminal.directory().display().to_string();
        let header = row![
            text(tr("Terminal"))
                .font(look.weight(Weight::Semibold))
                .size(look::TEXT_STATUS)
                .color(look.text),
            container(
                text(folder)
                    .font(look.font)
                    .size(look::TEXT_STATUS)
                    .color(look.text_muted)
                    .wrapping(text::Wrapping::None),
            )
            .width(Length::Fill)
            .clip(true),
            close,
        ]
        .spacing(12)
        .padding(iced::Padding {
            top: 0.0,
            right: 6.0,
            bottom: 0.0,
            left: 12.0,
        })
        .height(HEADER_HEIGHT)
        .align_y(Alignment::Center);
        let header = container(header)
            .width(Length::Fill)
            .style(move |_| look.fill(look.chrome));
        let screen = TerminalView::new(&panel.terminal, &self.theme)
            .focused(window.folder_view.focus == Focus::Terminal)
            .interactive(interactive);
        let screen =
            Element::from(screen).map(|event| WindowEvent::Terminal(PanelEvent::View(event)));
        let panel = column![divider, header, screen]
            .width(Length::Fill)
            .height(height + divider::HEIGHT);
        Some(panel.into())
    }
}
