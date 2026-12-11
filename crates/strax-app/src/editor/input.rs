//! Keys, the input method and the mouse, turned into actions and scrolling.

use std::time::{Duration, Instant};

use iced::advanced::Shell;
use iced::advanced::input_method;
use iced::keyboard::key::Named;
use iced::{Event, Pixels, Point, keyboard, mouse};

use strax_app::keymap::{self, Action};
use strax_core::{Command, Document, Motion, describe_char};

use super::fold_marks;
use super::geometry::{Geometry, ZoomAnchor};
use super::shaping::ShapedLine;
use super::{Editor, EditorEvent, State};

/// A click this close to the left edge, left of the line numbers, sets
/// or removes the bookmark of the line (the padding there is 16 px).
const BOOKMARK_MARGIN: f32 = 14.0;
use crate::key_event::key_press;

/// Lines scrolled per notch of the mouse wheel.
const WHEEL_LINES: f64 = 3.0;
/// How long the mouse rests on a character before its name shows.
const TOOLTIP_DELAY: Duration = Duration::from_millis(500);
/// Pixels of Ctrl+scrolling on a touchpad per zoom step.
const ZOOM_PIXELS: f32 = 60.0;

/// What moving the mouse with a button down does.
pub(super) enum Drag {
    /// Left button: extends the selection; the last position.
    Select { last: (usize, usize) },
    /// Shift+Alt with the left button, or the middle button: a column
    /// selection between two (line, cell) points.
    Column {
        anchor: (usize, usize),
        last: (usize, usize),
    },
}

/// A character with a name under the resting mouse.
pub(super) struct Hover {
    pub line: usize,
    pub column: usize,
    /// Code point and name, such as `U+00A0 NO-BREAK SPACE`.
    pub text: String,
    since: Instant,
}

impl Hover {
    /// Whether the tooltip is due at `now`.
    pub fn shown(&self, now: Instant) -> bool {
        now >= self.due()
    }

    /// When the tooltip appears.
    pub fn due(&self) -> Instant {
        self.since + TOOLTIP_DELAY
    }
}

/// Publishes an action and keeps the event from other widgets.
pub(super) fn act(shell: &mut Shell<'_, EditorEvent>, action: Action) {
    shell.publish(EditorEvent::Action(action));
    shell.capture_event();
}

fn is_modifier(key: &keyboard::Key) -> bool {
    matches!(
        key,
        keyboard::Key::Named(
            Named::Shift
                | Named::Control
                | Named::Alt
                | Named::AltGraph
                | Named::Super
                | Named::Meta
        )
    )
}

impl Editor<'_> {
    /// Keys, the input method and the mouse. Returns how far to scroll.
    pub(super) fn input(
        &self,
        state: &mut State,
        event: &Event,
        cursor: mouse::Cursor,
        document: &Document,
        geometry: &Geometry,
        shell: &mut Shell<'_, EditorEvent>,
    ) -> Option<(f64, f64)> {
        match event {
            Event::Keyboard(event) => self.key(state, event, document, geometry, shell),
            Event::InputMethod(event) => {
                self.input_method(state, event, shell);
                None
            }
            Event::Mouse(event) => self.mouse(state, event, cursor, document, geometry, shell),
            _ => None,
        }
    }

    fn key(
        &self,
        state: &mut State,
        event: &keyboard::Event,
        document: &Document,
        geometry: &Geometry,
        shell: &mut Shell<'_, EditorEvent>,
    ) -> Option<(f64, f64)> {
        let keyboard::Event::KeyPressed {
            key,
            physical_key,
            modifiers,
            text,
            ..
        } = event
        else {
            return None;
        };
        if is_modifier(key) {
            return None;
        }
        let press = key_press(key, *physical_key, *modifiers, text.as_deref());
        if let Some(prefix) = state.chord.take() {
            // The second key of Ctrl+K …; without a meaning it does nothing.
            match keymap::chord_action(prefix, &press) {
                Some(action) => act(shell, action),
                None => shell.capture_event(),
            }
            return None;
        }
        if let Some(prefix) = keymap::chord_prefix(&press) {
            state.chord = Some(prefix);
            shell.capture_event();
            return None;
        }
        let compare_key = self
            .compare
            .is_some()
            .then(|| keymap::compare_action(&press))
            .flatten();
        let action = compare_key.or_else(|| keymap::action(&press, geometry.page_lines()))?;
        // The view moves by a page together with the cursor.
        let page = geometry.page_lines() as f64 * f64::from(geometry.line_height);
        let page_scroll = match &action {
            Action::Edit(Command::Move {
                motion: Motion::PageDown(_),
                ..
            }) => page,
            Action::Edit(Command::Move {
                motion: Motion::PageUp(_),
                ..
            }) => -page,
            _ => 0.0,
        };
        let action = self
            .by_rows(state, &action, document, geometry)
            .unwrap_or(action);
        act(shell, action);
        Some((0.0, page_scroll))
    }

    fn input_method(
        &self,
        state: &mut State,
        event: &input_method::Event,
        shell: &mut Shell<'_, EditorEvent>,
    ) {
        match event {
            input_method::Event::Opened => {
                state.preedit = Some(input_method::Preedit::new());
            }
            input_method::Event::Preedit(content, selection) => {
                state.preedit = Some(input_method::Preedit {
                    content: content.clone(),
                    selection: selection.clone(),
                    text_size: Some(Pixels(self.theme.font_size)),
                });
            }
            input_method::Event::Commit(text) => {
                act(shell, Action::Edit(Command::InsertText(text.clone())));
            }
            input_method::Event::Closed => state.preedit = None,
        }
        shell.request_redraw();
    }

    /// Clicks and drags place cursors; the wheel scrolls (returned) or,
    /// with Ctrl, zooms.
    fn mouse(
        &self,
        state: &mut State,
        event: &mouse::Event,
        cursor: mouse::Cursor,
        document: &Document,
        geometry: &Geometry,
        shell: &mut Shell<'_, EditorEvent>,
    ) -> Option<(f64, f64)> {
        let bounds = geometry.bounds;
        match event {
            mouse::Event::ButtonPressed(button) => {
                let point = cursor.position_over(bounds)?;
                self.press(state, *button, point, document, geometry, shell);
                None
            }
            mouse::Event::CursorMoved { .. } => {
                match state.drag {
                    Some(_) => self.drag(state, cursor.position()?, document, geometry, shell),
                    None => self.hover(
                        state,
                        cursor.position_over(bounds),
                        document,
                        geometry,
                        shell,
                    ),
                }
                None
            }
            mouse::Event::CursorLeft => {
                self.hover(state, None, document, geometry, shell);
                None
            }
            mouse::Event::ButtonReleased(mouse::Button::Left | mouse::Button::Middle) => {
                state.drag = None;
                None
            }
            mouse::Event::WheelScrolled { delta } if cursor.is_over(bounds) => {
                shell.capture_event();
                let command = keymap::Modifiers {
                    control: state.modifiers.control(),
                    logo: state.modifiers.logo(),
                    ..keymap::Modifiers::default()
                }
                .command();
                if command {
                    self.wheel_zoom(state, *delta, cursor, geometry, shell);
                    return None;
                }
                Some(wheel_scroll(*delta, geometry, state.modifiers.shift()))
            }
            _ => None,
        }
    }

    /// A button went down over the editor.
    fn press(
        &self,
        state: &mut State,
        button: mouse::Button,
        point: Point,
        document: &Document,
        geometry: &Geometry,
        shell: &mut Shell<'_, EditorEvent>,
    ) {
        let modifiers = state.modifiers;
        let column_drag = match button {
            mouse::Button::Left => modifiers.alt() && modifiers.shift(),
            mouse::Button::Middle => true,
            _ => return,
        };
        state.hover = None;
        if column_drag {
            let at = self.cell_position(point, document, geometry);
            state.drag = Some(Drag::Column {
                anchor: at,
                last: at,
            });
            act(
                shell,
                Action::Edit(Command::ColumnSelect {
                    anchor: at,
                    head: at,
                }),
            );
            return;
        }
        let (line, column) = self.position_at(state, point, document, geometry);
        // Left of the line numbers, where bookmarks show (GOAL.md, M25).
        if self.compare.is_none() && point.x < geometry.bounds.x + BOOKMARK_MARGIN {
            state.drag = None;
            act(shell, Action::Edit(Command::ToggleBookmarkOn(line)));
            return;
        }
        // Right of them, where the marks of folding show (M28).
        if self.compare.is_none()
            && fold_marks::is_on_marks(geometry, point.x)
            && (document.folds().contains(&line) || document.starts_fold(line))
        {
            state.drag = None;
            act(shell, Action::Edit(Command::ToggleFoldAt(line)));
            return;
        }
        if modifiers.alt() {
            state.drag = None;
            act(shell, Action::Edit(Command::ToggleCursor { line, column }));
            return;
        }
        state.drag = Some(Drag::Select {
            last: (line, column),
        });
        act(
            shell,
            Action::Edit(Command::PlaceCursor {
                line,
                column,
                extend: modifiers.shift(),
            }),
        );
    }

    /// The mouse moved with a button down.
    fn drag(
        &self,
        state: &mut State,
        point: Point,
        document: &Document,
        geometry: &Geometry,
        shell: &mut Shell<'_, EditorEvent>,
    ) {
        match state.drag {
            Some(Drag::Select { last }) => {
                let (line, column) = self.position_at(state, point, document, geometry);
                if (line, column) != last {
                    state.drag = Some(Drag::Select {
                        last: (line, column),
                    });
                    act(
                        shell,
                        Action::Edit(Command::PlaceCursor {
                            line,
                            column,
                            extend: true,
                        }),
                    );
                }
            }
            Some(Drag::Column { anchor, last }) => {
                let head = self.cell_position(point, document, geometry);
                if head != last {
                    state.drag = Some(Drag::Column { anchor, last: head });
                    act(shell, Action::Edit(Command::ColumnSelect { anchor, head }));
                }
            }
            None => {}
        }
    }

    /// Notes the character with a name under the mouse; its tooltip shows
    /// after a moment.
    fn hover(
        &self,
        state: &mut State,
        point: Option<Point>,
        document: &Document,
        geometry: &Geometry,
        shell: &mut Shell<'_, EditorEvent>,
    ) {
        let over_gutter = self.compare.is_none()
            && point.is_some_and(|point| {
                geometry.bounds.contains(point) && point.x < geometry.text_clip.x
            });
        if over_gutter != state.over_gutter {
            state.over_gutter = over_gutter;
            shell.request_redraw();
        }
        let found = point.and_then(|point| self.named_char_at(state, point, document, geometry));
        let same = match (&state.hover, &found) {
            (Some(hover), Some((line, column, _))) => {
                (hover.line, hover.column) == (*line, *column)
            }
            (None, None) => true,
            _ => false,
        };
        if same {
            return;
        }
        let shown = state
            .hover
            .as_ref()
            .is_some_and(|hover| hover.shown(Instant::now()));
        state.hover = found.map(|(line, column, text)| Hover {
            line,
            column,
            text,
            since: Instant::now(),
        });
        if shown {
            shell.request_redraw();
        }
        if let Some(hover) = &state.hover {
            shell.request_redraw_at(hover.due());
        }
    }

    /// Line, column and description of the boxed or unusual character
    /// under a point, if there is one.
    fn named_char_at(
        &self,
        state: &State,
        point: Point,
        document: &Document,
        geometry: &Geometry,
    ) -> Option<(usize, usize, String)> {
        if !geometry.text_clip.contains(point) {
            return None;
        }
        let scroll_y = self.view.y(geometry.line_height);
        let line = geometry.line_at(point.y, scroll_y, document.len_lines());
        let cache = state.cache.borrow();
        let shaped = cache.lines.get(&line)?;
        let x = match geometry.row_at(point.y) {
            Some((_, start, _)) => {
                point.x - geometry.text_clip.x + shaped.x_of_column(start.column)
            }
            None => point.x - geometry.text_origin(&shaped.display, self.view.scroll_x()),
        };
        let column = shaped.column_under(x, geometry.line_height)?;
        let ch = document.char_at(document.line_to_char(line) + column)?;
        describe_char(ch).map(|text| (line, column, text))
    }

    /// Ctrl+wheel: a zoom step per notch, keeping the line under the mouse
    /// where it is.
    fn wheel_zoom(
        &self,
        state: &mut State,
        delta: mouse::ScrollDelta,
        cursor: mouse::Cursor,
        geometry: &Geometry,
        shell: &mut Shell<'_, EditorEvent>,
    ) {
        state.zoom_wheel += match delta {
            mouse::ScrollDelta::Lines { y, .. } => y,
            mouse::ScrollDelta::Pixels { y, .. } => y / ZOOM_PIXELS,
        };
        let steps = state.zoom_wheel.trunc();
        if steps == 0.0 {
            return;
        }
        state.zoom_wheel -= steps;
        if let Some(point) = cursor.position() {
            let offset = point.y - geometry.bounds.y;
            self.view.set_zoom_anchor(ZoomAnchor {
                line: self.view.line_at_offset(offset, geometry),
                offset,
            });
        }
        let action = if steps > 0.0 {
            Action::ZoomIn
        } else {
            Action::ZoomOut
        };
        for _ in 0..steps.abs() as usize {
            shell.publish(EditorEvent::Action(action.clone()));
        }
    }

    /// Document position (line, column) under a point in window coordinates.
    fn position_at(
        &self,
        state: &State,
        point: Point,
        document: &Document,
        geometry: &Geometry,
    ) -> (usize, usize) {
        let scroll_y = self.view.y(geometry.line_height);
        let scroll_x = self.view.scroll_x();
        let line = geometry.line_at(point.y, scroll_y, document.len_lines());
        let cache = state.cache.borrow();
        let fresh;
        let shaped = match cache.lines.get(&line) {
            Some(shaped) => shaped,
            None => {
                let window = geometry
                    .window_of(line, scroll_x)
                    .unwrap_or_else(|| geometry.cell_window(scroll_x));
                fresh = ShapedLine::plain(document, line, window, self.theme);
                &fresh
            }
        };
        let Some((_, start, end)) = geometry.row_at(point.y) else {
            let x = point.x - geometry.text_origin(&shaped.display, scroll_x);
            return (line, shaped.column_at(x, geometry.line_height));
        };
        // A click past the end of a row that goes on in the next one
        // stays in it: before the column where the next row starts.
        let x = point.x - geometry.text_clip.x + shaped.x_of_column(start.column);
        let column = shaped.column_at(x, geometry.line_height).max(start.column);
        let column = end.map_or(column, |end| {
            column.min(end.saturating_sub(1).max(start.column))
        });
        (line, column)
    }

    /// Line and cell (visual column) under a point, for column selection;
    /// past the end of a line too.
    fn cell_position(
        &self,
        point: Point,
        document: &Document,
        geometry: &Geometry,
    ) -> (usize, usize) {
        let scroll_y = self.view.y(geometry.line_height);
        let line = geometry.line_at(point.y, scroll_y, document.len_lines());
        match geometry.row_at(point.y) {
            Some((_, start, _)) => (line, start.cell + geometry.cell_at(point.x, 0.0)),
            None => (line, geometry.cell_at(point.x, self.view.scroll_x())),
        }
    }
}

/// How far a wheel event scrolls: notches by lines, touchpads by pixels.
/// Shift turns the wheel sideways.
fn wheel_scroll(delta: mouse::ScrollDelta, geometry: &Geometry, shift: bool) -> (f64, f64) {
    let (x, y) = match delta {
        mouse::ScrollDelta::Lines { x, y } => (
            f64::from(x) * WHEEL_LINES * f64::from(geometry.char_width),
            f64::from(y) * WHEEL_LINES * f64::from(geometry.line_height),
        ),
        mouse::ScrollDelta::Pixels { x, y } => (f64::from(x), f64::from(y)),
    };
    if shift && x == 0.0 {
        (-y, 0.0)
    } else {
        (-x, -y)
    }
}
