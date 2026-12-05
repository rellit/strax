//! The terminal of a tab on screen (GOAL.md, M17): the cells of the
//! emulator's screen in the editor font, the cursor and a mouse selection.
//!
//! Keys become bytes for the shell, except the application's own (see
//! [`keymap::terminal_action`]); Cmd keys on macOS are left to the
//! application. The wheel scrolls back through the output, or, while a
//! program uses the second screen (less, vim), sends arrow keys as xterm
//! does. The widget reports its size in rows and columns whenever the area
//! changes, and draws only the visible screen: at most rows × columns
//! cells a frame, whatever the scrollback holds.

mod paint;

use std::cell::Cell as SharedCell;

use iced::advanced::graphics::text::Paragraph;
use iced::advanced::input_method::{self, InputMethod};
use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::text::{self, Paragraph as _};
use iced::advanced::widget::{Tree, Widget, tree};
use iced::advanced::{Clipboard, Shell};
use iced::keyboard::key::Named;
use iced::{
    Element, Event, Font, Length, Pixels, Point, Rectangle, Size, Theme, alignment, keyboard,
    mouse, window,
};

use strax_app::keymap::{self, Action};
use strax_app::terminal::keys::{self, Key, Modes, Press};
use strax_app::terminal::{self, Terminal};

use self::paint::{Colors, Painter, fill};
use crate::key_event;
use crate::theme::EditorTheme;

/// Space between the edge of the area and the cells, logical pixels.
const PADDING_X: f32 = 8.0;
const PADDING_Y: f32 = 4.0;
/// Lines per notch of the mouse wheel, as in the editor.
const WHEEL_LINES: f32 = 3.0;

/// What the terminal reports.
#[derive(Debug, Clone)]
pub enum TerminalEvent {
    /// Bytes for the shell: typed keys and committed input method text.
    Input(Vec<u8>),
    /// A key of the application, such as Ctrl+Tab or Ctrl+J.
    Action(Action),
    /// The selected text, for the clipboard (Ctrl+Shift+C, Cmd+C).
    Copy(String),
    /// Rows to scroll back into the output (negative: forward).
    Scroll(i32),
    /// The area holds this many rows and columns now.
    Resize(terminal::Size),
    /// A press in the terminal: it wants the keyboard.
    Focus,
}

/// See the module documentation.
pub struct TerminalView<'a> {
    terminal: &'a Terminal,
    theme: &'a EditorTheme,
    focused: bool,
    interactive: bool,
}

impl<'a> TerminalView<'a> {
    /// `terminal` drawn with the font and colours of the editor.
    pub fn new(terminal: &'a Terminal, theme: &'a EditorTheme) -> Self {
        Self {
            terminal,
            theme,
            focused: false,
            interactive: true,
        }
    }

    /// Whether keys reach the shell and the cursor is drawn filled.
    pub fn focused(mut self, focused: bool) -> Self {
        self.focused = focused;
        self
    }

    /// Whether the terminal takes input at all; not while a dialog, a menu
    /// or the key tips have the keyboard.
    pub fn interactive(mut self, interactive: bool) -> Self {
        self.interactive = interactive;
        self
    }

    fn takes_keys(&self, state: &State) -> bool {
        self.focused && self.interactive && state.window_focused
    }
}

/// The widget's memory between frames.
struct State {
    /// The terminal this belongs to; a tab switch puts another terminal
    /// in the same place.
    terminal: u64,
    modifiers: keyboard::Modifiers,
    /// The character cell, measured for the font and size it holds.
    metrics: SharedCell<Option<Metrics>>,
    selection: Option<Selection>,
    /// The left button is down and extends the selection.
    selecting: bool,
    /// The size last reported, so it is reported once.
    reported: Option<terminal::Size>,
    /// Wheel movement in lines not yet scrolled (touchpads).
    wheel: f32,
    window_focused: bool,
    preedit: Option<input_method::Preedit>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            terminal: 0,
            modifiers: keyboard::Modifiers::default(),
            metrics: SharedCell::new(None),
            selection: None,
            selecting: false,
            reported: None,
            wheel: 0.0,
            window_focused: true,
            preedit: None,
        }
    }
}

impl State {
    /// Forgets what belonged to another terminal: its selection and the
    /// size reported for it.
    fn follow(&mut self, terminal: u64) {
        if self.terminal != terminal {
            self.terminal = terminal;
            self.selection = None;
            self.selecting = false;
            self.reported = None;
            self.wheel = 0.0;
        }
    }

    fn metrics(&self, theme: &EditorTheme) -> Metrics {
        match self.metrics.get() {
            Some(metrics) if metrics.fits(theme) => metrics,
            _ => {
                let metrics = Metrics::measure(theme);
                self.metrics.set(Some(metrics));
                metrics
            }
        }
    }
}

/// The size of a character cell.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Metrics {
    font: Font,
    font_size: f32,
    line_height: f32,
    char_width: f32,
}

impl Metrics {
    /// The cell of the editor font: as wide as its digits, as high as an
    /// editor line.
    fn measure(theme: &EditorTheme) -> Self {
        let sample = "0123456789";
        let paragraph = Paragraph::with_text(text::Text {
            content: sample,
            bounds: Size::INFINITE,
            size: Pixels(theme.font_size),
            line_height: text::LineHeight::Absolute(Pixels(theme.line_height)),
            font: theme.font,
            align_x: text::Alignment::Left,
            align_y: alignment::Vertical::Top,
            shaping: text::Shaping::Basic,
            wrapping: text::Wrapping::None,
        });
        let char_width = paragraph.min_bounds().width / sample.len() as f32;
        Self {
            font: theme.font,
            font_size: theme.font_size,
            line_height: theme.line_height,
            // A font without digits measures nothing; half the size is
            // what monospaced fonts have.
            char_width: if char_width > 0.0 {
                char_width
            } else {
                theme.font_size / 2.0
            },
        }
    }

    fn fits(&self, theme: &EditorTheme) -> bool {
        self.font == theme.font
            && self.font_size == theme.font_size
            && self.line_height == theme.line_height
    }
}

/// Where the cells are in the area.
#[derive(Debug, Clone, Copy)]
struct Grid {
    origin: Point,
    cell: Size,
    size: terminal::Size,
}

impl Grid {
    fn new(bounds: Rectangle, metrics: Metrics) -> Self {
        let width = (bounds.width - 2.0 * PADDING_X).max(0.0);
        let height = (bounds.height - 2.0 * PADDING_Y).max(0.0);
        let count = |space: f32, cell: f32| (space / cell).floor().clamp(1.0, 1000.0) as u16;
        Self {
            origin: Point::new(bounds.x + PADDING_X, bounds.y + PADDING_Y),
            cell: Size::new(metrics.char_width, metrics.line_height),
            size: terminal::Size::new(
                count(height, metrics.line_height),
                count(width, metrics.char_width),
            ),
        }
    }

    /// The cells `col` to `col + width` of `row`.
    fn cells(&self, row: u16, col: u16, width: u16) -> Rectangle {
        Rectangle {
            x: self.origin.x + f32::from(col) * self.cell.width,
            y: self.origin.y + f32::from(row) * self.cell.height,
            width: f32::from(width) * self.cell.width,
            height: self.cell.height,
        }
    }

    /// The cells with the padding around them, where the mouse counts.
    fn area(&self) -> Rectangle {
        Rectangle {
            x: self.origin.x - PADDING_X,
            y: self.origin.y - PADDING_Y,
            width: f32::from(self.size.cols) * self.cell.width + 2.0 * PADDING_X,
            height: f32::from(self.size.rows) * self.cell.height + 2.0 * PADDING_Y,
        }
    }

    /// The row under `point` and the cell edge nearest to it, both within
    /// the screen.
    fn edge_at(&self, point: Point) -> Position {
        let row = ((point.y - self.origin.y) / self.cell.height).floor();
        let col = ((point.x - self.origin.x) / self.cell.width).round();
        Position {
            row: row.clamp(0.0, f32::from(self.size.rows - 1)) as u16,
            col: col.clamp(0.0, f32::from(self.size.cols)) as u16,
        }
    }
}

/// A row and a cell edge (0 is left of the first cell).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Position {
    row: u16,
    col: u16,
}

/// Text selected with the mouse, from the edge where the press was to the
/// edge the mouse is at. It holds screen positions, so scrolling and new
/// sizes end it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Selection {
    anchor: Position,
    head: Position,
}

impl Selection {
    fn ordered(self) -> (Position, Position) {
        (self.anchor.min(self.head), self.anchor.max(self.head))
    }

    fn is_empty(self) -> bool {
        self.anchor == self.head
    }

    /// The cells of `row` inside the selection, as a range of columns.
    fn columns(self, row: u16, cols: u16) -> Option<(u16, u16)> {
        let (start, end) = self.ordered();
        if row < start.row || row > end.row {
            return None;
        }
        let first = if row == start.row { start.col } else { 0 };
        let last = if row == end.row { end.col } else { cols };
        (first < last).then_some((first, last))
    }

    fn text(self, screen: &vt100::Screen) -> String {
        let (start, end) = self.ordered();
        screen.contents_between(start.row, start.col, end.row, end.col)
    }
}

impl Widget<TerminalEvent, Theme, iced::Renderer> for TerminalView<'_> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fill)
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        _renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        layout::Node::new(limits.max())
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _renderer: &iced::Renderer,
        _clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, TerminalEvent>,
        _viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_mut::<State>();
        state.follow(self.terminal.id());
        let grid = Grid::new(layout.bounds(), state.metrics(self.theme));
        match event {
            Event::Keyboard(keyboard::Event::ModifiersChanged(modifiers)) => {
                state.modifiers = *modifiers;
            }
            Event::Window(window::Event::Focused) => {
                state.window_focused = true;
                shell.request_redraw();
            }
            Event::Window(window::Event::Unfocused) => {
                state.window_focused = false;
                shell.request_redraw();
            }
            Event::Window(window::Event::RedrawRequested(_)) => {
                self.before_frame(state, grid, shell)
            }
            Event::Keyboard(keyboard::Event::KeyPressed {
                key,
                physical_key,
                modifiers,
                text,
                ..
            }) if self.takes_keys(state) => {
                let press = key_event::key_press(key, *physical_key, *modifiers, text.as_deref());
                self.key(state, key, &press, shell);
            }
            Event::InputMethod(event) if self.takes_keys(state) => {
                self.input_method(state, event, shell);
            }
            Event::Mouse(event) if self.interactive => {
                self.mouse(state, event, cursor, grid, shell)
            }
            _ => {}
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        _theme: &Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_ref::<State>();
        let bounds = layout.bounds();
        let metrics = state.metrics(self.theme);
        let grid = Grid::new(bounds, metrics);
        fill(renderer, bounds, self.theme.background);
        let parser = self.terminal.screen();
        let screen = parser.screen();
        let colors = Colors::of(self.theme);
        let (rows, cols) = screen.size();
        let rows = rows.get().min(grid.size.rows);
        let cols = cols.get().min(grid.size.cols);
        let painter = Painter {
            grid,
            metrics,
            colors,
            clip: bounds,
        };
        for row in 0..rows {
            painter.backgrounds(renderer, screen, row, cols);
            let selection = state
                .selection
                .filter(|_| state.terminal == self.terminal.id());
            if let Some((first, last)) = selection.and_then(|s| s.columns(row, cols)) {
                fill(
                    renderer,
                    grid.cells(row, first, last - first),
                    self.theme.selection,
                );
            }
            painter.text(renderer, screen, row, cols);
        }
        if screen.scrollback() == 0 && !screen.hide_cursor() {
            let focused = self.takes_keys(state);
            painter.cursor(renderer, screen, self.theme.cursor, focused);
        }
    }

    fn mouse_interaction(
        &self,
        _tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _viewport: &Rectangle,
        _renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        if self.interactive && cursor.is_over(layout.bounds()) {
            mouse::Interaction::Text
        } else {
            mouse::Interaction::None
        }
    }
}

impl TerminalView<'_> {
    /// Reports a new size and asks for the input method at the cursor.
    fn before_frame(&self, state: &mut State, grid: Grid, shell: &mut Shell<'_, TerminalEvent>) {
        // This frame shows the output so far; more output is reported
        // again. A hidden terminal is never drawn, so its output wakes
        // nobody until it is shown.
        self.terminal.take_output();
        if grid.size != self.terminal.size() && state.reported != Some(grid.size) {
            state.reported = Some(grid.size);
            state.selection = None;
            shell.publish(TerminalEvent::Resize(grid.size));
        }
        if self.takes_keys(state) {
            let (row, col) = self.terminal.screen().screen().cursor_position();
            shell.request_input_method(&InputMethod::Enabled {
                cursor: grid.cells(row, col, 1),
                purpose: input_method::Purpose::Terminal,
                preedit: state.preedit.as_ref().map(input_method::Preedit::as_ref),
            });
        }
    }

    fn key(
        &self,
        state: &mut State,
        key: &keyboard::Key,
        press: &keymap::KeyPress<'_>,
        shell: &mut Shell<'_, TerminalEvent>,
    ) {
        if is_modifier(key) {
            return;
        }
        if let Some(action) = keymap::terminal_action(press) {
            if action == Action::Copy {
                let text = state
                    .selection
                    .filter(|selection| !selection.is_empty())
                    .map(|selection| selection.text(self.terminal.screen().screen()));
                if let Some(text) = text {
                    shell.publish(TerminalEvent::Copy(text));
                }
            } else {
                shell.publish(TerminalEvent::Action(action));
            }
            shell.capture_event();
            return;
        }
        // Cmd belongs to the application on macOS, the logo key to the
        // system elsewhere.
        if press.modifiers.logo {
            return;
        }
        let space = *key == keyboard::Key::Named(Named::Space);
        let terminal_press = Press {
            key: terminal_key(key),
            latin: if space { Some(' ') } else { press.latin },
            text: press.text.or(space.then_some(" ")),
            modifiers: keys::Modifiers {
                shift: press.modifiers.shift,
                control: press.modifiers.control,
                alt: press.modifiers.alt,
            },
        };
        let modes = Modes {
            application_cursor: self.terminal.screen().screen().application_cursor(),
        };
        let bytes = keys::encode(&terminal_press, modes);
        if !bytes.is_empty() {
            state.selection = None;
            shell.publish(TerminalEvent::Input(bytes));
        }
        // Keys that send nothing (F13, say) are still the terminal's: they
        // must not reach the text behind it.
        shell.capture_event();
    }

    fn input_method(
        &self,
        state: &mut State,
        event: &input_method::Event,
        shell: &mut Shell<'_, TerminalEvent>,
    ) {
        match event {
            input_method::Event::Opened => state.preedit = Some(input_method::Preedit::new()),
            input_method::Event::Preedit(content, selection) => {
                state.preedit = Some(input_method::Preedit {
                    content: content.clone(),
                    selection: selection.clone(),
                    text_size: Some(Pixels(self.theme.font_size)),
                });
            }
            input_method::Event::Commit(text) => {
                state.selection = None;
                shell.publish(TerminalEvent::Input(text.as_bytes().to_vec()));
            }
            input_method::Event::Closed => state.preedit = None,
        }
        shell.request_redraw();
        shell.capture_event();
    }

    /// Presses take the keyboard and start a selection, dragging extends
    /// it, the wheel scrolls.
    fn mouse(
        &self,
        state: &mut State,
        event: &mouse::Event,
        cursor: mouse::Cursor,
        grid: Grid,
        shell: &mut Shell<'_, TerminalEvent>,
    ) {
        match event {
            mouse::Event::ButtonPressed(button) => {
                if let Some(point) = cursor.position_over(grid.area()) {
                    self.press(state, *button, grid.edge_at(point), shell);
                }
            }
            mouse::Event::CursorMoved { position } if state.selecting => {
                let head = grid.edge_at(*position);
                if let Some(selection) = &mut state.selection
                    && selection.head != head
                {
                    selection.head = head;
                    shell.request_redraw();
                }
            }
            mouse::Event::ButtonReleased(mouse::Button::Left) if state.selecting => {
                state.selecting = false;
                if state.selection.is_some_and(Selection::is_empty) {
                    state.selection = None;
                }
            }
            mouse::Event::WheelScrolled { delta } => {
                // Ctrl+wheel zooms the text, not here.
                if cursor.is_over(grid.area()) && !state.modifiers.command() {
                    self.scroll(state, *delta, grid, shell);
                }
            }
            _ => {}
        }
    }

    /// A button went down at `position`: the terminal wants the keyboard,
    /// the left button starts a selection there.
    fn press(
        &self,
        state: &mut State,
        button: mouse::Button,
        position: Position,
        shell: &mut Shell<'_, TerminalEvent>,
    ) {
        if !self.focused {
            shell.publish(TerminalEvent::Focus);
        }
        if button == mouse::Button::Left {
            state.selection = Some(Selection {
                anchor: position,
                head: position,
            });
            state.selecting = true;
            shell.request_redraw();
        }
        shell.capture_event();
    }

    /// The wheel moved: whole lines scroll, the rest waits for the next
    /// movement (touchpads report fractions).
    fn scroll(
        &self,
        state: &mut State,
        delta: mouse::ScrollDelta,
        grid: Grid,
        shell: &mut Shell<'_, TerminalEvent>,
    ) {
        state.wheel += match delta {
            mouse::ScrollDelta::Lines { y, .. } => y * WHEEL_LINES,
            mouse::ScrollDelta::Pixels { y, .. } => y / grid.cell.height,
        };
        let whole = state.wheel.trunc();
        state.wheel -= whole;
        if whole != 0.0 {
            state.selection = None;
            self.wheel(whole as i32, shell);
        }
        shell.capture_event();
    }

    /// `lines` notches of the wheel (positive: up). On the second screen
    /// there is no scrollback; the program gets arrow keys instead, as
    /// xterm's "alternate scroll" does.
    fn wheel(&self, lines: i32, shell: &mut Shell<'_, TerminalEvent>) {
        let (alternate, application_cursor) = {
            let parser = self.terminal.screen();
            let screen = parser.screen();
            (screen.alternate_screen(), screen.application_cursor())
        };
        if !alternate {
            shell.publish(TerminalEvent::Scroll(lines));
            return;
        }
        let press = Press {
            key: Some(if lines > 0 { Key::Up } else { Key::Down }),
            latin: None,
            text: None,
            modifiers: keys::Modifiers::default(),
        };
        let one = keys::encode(&press, Modes { application_cursor });
        let bytes = one.repeat(lines.unsigned_abs() as usize);
        shell.publish(TerminalEvent::Input(bytes));
    }
}

/// The terminal's name for a key that is not text.
fn terminal_key(key: &keyboard::Key) -> Option<Key> {
    let keyboard::Key::Named(named) = key else {
        return None;
    };
    Some(match named {
        Named::Enter => Key::Enter,
        Named::Tab => Key::Tab,
        Named::Backspace => Key::Backspace,
        Named::Escape => Key::Escape,
        Named::ArrowUp => Key::Up,
        Named::ArrowDown => Key::Down,
        Named::ArrowRight => Key::Right,
        Named::ArrowLeft => Key::Left,
        Named::Home => Key::Home,
        Named::End => Key::End,
        Named::Insert => Key::Insert,
        Named::Delete => Key::Delete,
        Named::PageUp => Key::PageUp,
        Named::PageDown => Key::PageDown,
        Named::F1 => Key::Function(1),
        Named::F2 => Key::Function(2),
        Named::F3 => Key::Function(3),
        Named::F4 => Key::Function(4),
        Named::F5 => Key::Function(5),
        Named::F6 => Key::Function(6),
        Named::F7 => Key::Function(7),
        Named::F8 => Key::Function(8),
        Named::F9 => Key::Function(9),
        Named::F10 => Key::Function(10),
        Named::F11 => Key::Function(11),
        Named::F12 => Key::Function(12),
        _ => return None,
    })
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

impl<'a> From<TerminalView<'a>> for Element<'a, TerminalEvent, Theme, iced::Renderer> {
    fn from(view: TerminalView<'a>) -> Self {
        Element::new(view)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn position(row: u16, col: u16) -> Position {
        Position { row, col }
    }

    #[test]
    fn a_selection_backwards_covers_the_same_cells() {
        let forward = Selection {
            anchor: position(1, 4),
            head: position(3, 2),
        };
        let backward = Selection {
            anchor: position(3, 2),
            head: position(1, 4),
        };
        for row in 0..5 {
            assert_eq!(forward.columns(row, 80), backward.columns(row, 80), "{row}");
        }
        assert_eq!(forward.columns(1, 80), Some((4, 80)));
        assert_eq!(forward.columns(2, 80), Some((0, 80)));
        assert_eq!(forward.columns(3, 80), Some((0, 2)));
        assert_eq!(forward.columns(0, 80), None);
    }

    #[test]
    fn the_mouse_selects_up_to_the_nearest_cell_edge() {
        let grid = Grid {
            origin: Point::new(10.0, 20.0),
            cell: Size::new(8.0, 16.0),
            size: terminal::Size::new(24, 80),
        };
        assert_eq!(
            grid.edge_at(Point::new(10.0 + 8.0 * 3.4, 20.0 + 16.0 * 2.5)),
            position(2, 3)
        );
        assert_eq!(
            grid.edge_at(Point::new(10.0 + 8.0 * 3.6, 20.0)),
            position(0, 4)
        );
        assert_eq!(grid.edge_at(Point::new(-100.0, -100.0)), position(0, 0));
        assert_eq!(grid.edge_at(Point::new(5000.0, 5000.0)), position(23, 80));
    }

    #[test]
    fn the_area_fits_whole_cells_and_at_least_one() {
        let metrics = Metrics {
            font: Font::MONOSPACE,
            font_size: 14.0,
            line_height: 20.0,
            char_width: 8.0,
        };
        let bounds = Rectangle::new(
            Point::ORIGIN,
            Size::new(2.0 * PADDING_X + 8.0 * 80.5, 2.0 * PADDING_Y + 20.0 * 10.9),
        );
        assert_eq!(Grid::new(bounds, metrics).size, terminal::Size::new(10, 80));
        let tiny = Rectangle::new(Point::ORIGIN, Size::new(1.0, 1.0));
        assert_eq!(Grid::new(tiny, metrics).size, terminal::Size::new(1, 1));
    }
}
