//! Keys for the chrome (docs/DESIGN.md, "Verhalten"): Ctrl+F1 collapses
//! the ribbon; tapping Alt (Ctrl+F2 on macOS, where Alt types characters)
//! shows key tips on the menu button and the ribbon tabs, then on the
//! buttons of the chosen tab. Arrow keys move the focus between buttons,
//! Tab between groups, Enter or Space presses the focused button.

use iced::keyboard::{self, Key, key::Named};
use iced::{Task, window};

use strax_app::ribbon::{KeyTipMatch, MENU_KEY_TIP, RibbonTab, match_key_tip, menu_items};

use super::chrome::{KeyTips, Popup, TipLevel};
use super::{App, Message};

/// A key event the editor did not take, or any key while Alt is held.
#[derive(Debug, Clone)]
pub struct KeyInput {
    pub key: Key,
    /// The Latin letter of the key on any layout, for shortcuts.
    pub latin: Option<char>,
    pub modifiers: keyboard::Modifiers,
    pub pressed: bool,
    /// The editor already acted on it.
    pub captured: bool,
}

impl App {
    pub(super) fn on_key(&mut self, id: window::Id, input: KeyInput) -> Task<Message> {
        let Some(window) = self.window_mut(id) else {
            return Task::none();
        };
        if window.prompt.is_some() || window.update_dialog || window.about.is_some() {
            return Task::none();
        }
        if window.settings.is_some() {
            return self.on_settings_key(id, &input);
        }
        let chrome = &mut window.chrome;
        let alt = Key::Named(Named::Alt);
        if !input.pressed {
            if input.key == alt && std::mem::take(&mut chrome.alt_down) {
                return self.toggle_key_tips(id);
            }
            return Task::none();
        }
        let alone =
            !input.modifiers.control() && !input.modifiers.shift() && !input.modifiers.logo();
        // Alt tapped alone shows key tips; any other key in between (Shift
        // for Shift+Alt+drag, AltGr, a key the editor took) cancels that.
        // Not on macOS, where Option types characters (Ctrl+F2 there).
        chrome.alt_down =
            input.key == alt && alone && !input.captured && !cfg!(target_os = "macos");
        if input.captured || is_modifier(&input.key) {
            return Task::none();
        }
        if window.chrome.key_tips.is_none()
            && let Some(task) = self.folder_key(id, &input)
        {
            return task;
        }
        match &input.key {
            Key::Named(Named::F1) if input.modifiers.control() || input.modifiers.logo() => {
                self.toggle_ribbon();
                Task::none()
            }
            Key::Named(Named::F2) if cfg!(target_os = "macos") && input.modifiers.control() => {
                self.toggle_key_tips(id)
            }
            _ => self.key_in_chrome(id, &input),
        }
    }

    fn toggle_key_tips(&mut self, id: window::Id) -> Task<Message> {
        let Some(window) = self.window_mut(id) else {
            return Task::none();
        };
        let chrome = &mut window.chrome;
        if chrome.key_tips.is_some() {
            chrome.dismiss();
        } else {
            chrome.dismiss();
            chrome.key_tips = Some(KeyTips {
                level: TipLevel::Header,
                typed: String::new(),
            });
        }
        Task::none()
    }

    /// A key while key tips are shown.
    fn key_in_chrome(&mut self, id: window::Id, input: &KeyInput) -> Task<Message> {
        let collapsed = self.session.ribbon_collapsed;
        let Some(window) = self.window_mut(id) else {
            return Task::none();
        };
        let chrome = &mut window.chrome;
        let Some(tips) = chrome.key_tips.as_mut() else {
            return Task::none();
        };
        let level = tips.level;
        match (&input.key, level) {
            (Key::Character(typed), _) => {
                tips.typed.push_str(&typed.to_uppercase());
                self.typed_key_tip(id)
            }
            (Key::Named(Named::Backspace), _) => {
                tips.typed.pop();
                Task::none()
            }
            (Key::Named(Named::ArrowLeft | Named::ArrowRight), TipLevel::Header) => {
                let step = if input.key == Key::Named(Named::ArrowLeft) {
                    4
                } else {
                    1
                };
                let index = RibbonTab::ALL
                    .iter()
                    .position(|tab| *tab == chrome.ribbon_tab)
                    .unwrap_or(0);
                chrome.ribbon_tab = RibbonTab::ALL[(index + step) % RibbonTab::ALL.len()];
                chrome.peek = collapsed;
                Task::none()
            }
            (Key::Named(Named::ArrowDown | Named::Enter), TipLevel::Header) => {
                tips.level = TipLevel::Ribbon;
                tips.typed.clear();
                chrome.peek = collapsed;
                chrome.focus = Some(0);
                Task::none()
            }
            (Key::Named(named), TipLevel::Ribbon) => {
                let tab = chrome.ribbon_tab;
                let count = tab.items().count();
                let focus = chrome.focus.unwrap_or(0);
                let shift = input.modifiers.shift();
                chrome.focus = match named {
                    Named::ArrowRight | Named::ArrowDown => Some((focus + 1) % count),
                    Named::ArrowLeft | Named::ArrowUp => Some((focus + count - 1) % count),
                    Named::Tab => Some(next_group_start(tab, focus, shift)),
                    Named::Enter | Named::Space => {
                        let action = tab.items().nth(focus).map(|item| item.action);
                        return action.map_or_else(Task::none, |action| {
                            self.on_ui(id, super::chrome::UiEvent::Action(action))
                        });
                    }
                    _ => chrome.focus,
                };
                Task::none()
            }
            _ => Task::none(),
        }
    }

    /// The typed letters complete a key tip, narrow them down, or match
    /// nothing (then they are forgotten).
    fn typed_key_tip(&mut self, id: window::Id) -> Task<Message> {
        let collapsed = self.session.ribbon_collapsed;
        let Some(window) = self.window_mut(id) else {
            return Task::none();
        };
        let chrome = &mut window.chrome;
        let Some(tips) = chrome.key_tips.as_mut() else {
            return Task::none();
        };
        match tips.level {
            TipLevel::Header => {
                if tips.typed == MENU_KEY_TIP {
                    tips.level = TipLevel::Menu;
                    tips.typed.clear();
                    chrome.popup = Some(Popup::Menu { recent: false });
                } else if let Some(tab) = RibbonTab::ALL
                    .into_iter()
                    .find(|tab| tab.key_tip() == tips.typed)
                {
                    tips.level = TipLevel::Ribbon;
                    tips.typed.clear();
                    chrome.ribbon_tab = tab;
                    chrome.peek = collapsed;
                } else {
                    tips.typed.clear();
                }
                Task::none()
            }
            TipLevel::Ribbon => match match_key_tip(chrome.ribbon_tab.items(), &tips.typed) {
                KeyTipMatch::Complete(item) => {
                    let action = item.action;
                    self.on_ui(id, super::chrome::UiEvent::Action(action))
                }
                KeyTipMatch::Partial => Task::none(),
                KeyTipMatch::None => {
                    tips.typed.clear();
                    Task::none()
                }
            },
            TipLevel::Menu => match match_key_tip(menu_items(), &tips.typed) {
                KeyTipMatch::Complete(item) => {
                    let action = item.action;
                    self.on_ui(id, super::chrome::UiEvent::Action(action))
                }
                KeyTipMatch::Partial => Task::none(),
                KeyTipMatch::None => {
                    tips.typed.clear();
                    Task::none()
                }
            },
        }
    }

    /// Esc: closes what the chrome has open, else cancels the question,
    /// else closes the settings dialog or the search bar.
    pub(super) fn on_escape(&mut self, id: window::Id) -> Task<Message> {
        let Some(window) = self.window_mut(id) else {
            return Task::none();
        };
        if window.chrome.dismiss() {
            return Task::none();
        }
        let asking = window.prompt.is_some();
        if !asking && self.close_update_dialog(id) {
            return Task::none();
        }
        if !asking && self.close_about_dialog(id) {
            return Task::none();
        }
        if !asking && self.leave_theme_editor(id) {
            return Task::none();
        }
        if !asking && self.close_settings_dialog(id) {
            return Task::none();
        }
        // Escape is the shell's while the terminal has the keyboard.
        if !asking && self.terminal_has_focus(id) {
            return Task::none();
        }
        if !asking && self.folder_escape(id) {
            return Task::none();
        }
        if !asking && self.close_search(id) {
            return Task::none();
        }
        self.answer(id, super::workspace::Answer::Cancel)
    }
}

/// Modifier keys reach `on_key` only to cancel a tap on Alt.
fn is_modifier(key: &Key) -> bool {
    matches!(
        key,
        Key::Named(
            Named::Alt
                | Named::AltGraph
                | Named::Shift
                | Named::Control
                | Named::Super
                | Named::Meta
        )
    )
}

/// The first button of the next group (or the previous with Shift).
fn next_group_start(tab: RibbonTab, focus: usize, backward: bool) -> usize {
    let mut starts = Vec::new();
    let mut index = 0;
    for group in tab.groups() {
        starts.push(index);
        index += group.items.len();
    }
    let current = starts
        .iter()
        .rposition(|start| *start <= focus)
        .unwrap_or(0);
    let next = if backward {
        (current + starts.len() - 1) % starts.len()
    } else {
        (current + 1) % starts.len()
    };
    starts[next]
}
