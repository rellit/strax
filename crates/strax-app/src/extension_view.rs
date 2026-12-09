//! The view of an extension on screen (GOAL.md, M18), such as the hex
//! view: the lines the extension sent, in the editor font and coloured by
//! their roles from the theme, and a scroll bar at the right edge.
//!
//! The widget draws only the rows that fit and reports how many that are;
//! which lines to ask the extension for is the business of
//! [`ViewLines`]. The wheel, the scroll bar and the keys that move the
//! cursor in the text move the view; other keys of the application go on
//! as actions, except those that would edit the hidden text
//! ([`view_lines::reaches_the_application`]).
//!
//! An editable view (GOAL.md, M19) has a cursor: on the byte it is on, a
//! box on the side that is typed on and a frame on the other side. Then
//! the keys that move and edit, and clicks on a byte, go to the
//! application as [`ByteInput`]; the wheel and the scroll bar still only
//! move the view. Selected bytes (M20) lie on a band in the selection
//! colour on both sides; Shift with the keys or a click, or dragging with
//! the mouse, selects. Copy, Cut, Paste and the keys of the search go to
//! the application, which acts on the bytes.

use std::cell::Cell as SharedCell;

use iced::advanced::Renderer as _;
use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer::{self, Quad};
use iced::advanced::text::{self, Renderer as _};
use iced::advanced::widget::{Tree, Widget, tree};
use iced::advanced::{Clipboard, Shell};
use iced::{
    Border, Color, Element, Event, Font, Length, Pixels, Point, Rectangle, Size, Theme, alignment,
    font, keyboard, mouse,
};

use strax_app::byte_editor::ByteInput;
use strax_app::extension_thread::ViewKey;
use strax_app::keymap::Action;
use strax_app::view_lines::{self, ViewLines, WHEEL_LINES};
use strax_core::Command;
use strax_core::extension::{Part, Place, Role, ViewLine};

use crate::cell::Metrics;
use crate::key_event;
use crate::theme::{EditorTheme, color};

/// Width of the scroll bar's thumb, logical pixels.
const BAR_WIDTH: f32 = 6.0;
/// Space between the thumb and the edges of the area.
const BAR_INSET: f32 = 3.0;
/// Where a press counts as one on the scroll bar, from the right edge.
const BAR_HIT_WIDTH: f32 = 16.0;
/// The thumb is never shorter than this.
const MIN_THUMB: f32 = 24.0;
/// Wheel pixels per zoom step with Ctrl held, as in the editor.
const ZOOM_PIXELS: f32 = 60.0;
/// Thickness of the cursor's bar and underline, logical pixels.
const CURSOR_LINE: f32 = 2.0;

/// What the view reports.
#[derive(Debug, Clone)]
pub enum ViewEvent {
    /// The area holds this many rows now.
    Rows(u32),
    /// Show the view from this line on.
    Top(u64),
    /// A key of the application, such as Ctrl+S or Ctrl+Tab.
    Action(Action),
    /// A key or a click for the bytes of an editable view.
    Input(ByteInput),
}

/// The cursor of an editable view, as it is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ViewCursor {
    /// The line it is on.
    pub line: u64,
    /// The character typed on next.
    pub active: Place,
    /// The same byte on the other side.
    pub other: Place,
    /// Typing inserts: a bar before the character instead of a box on it.
    pub insert: bool,
    /// The selected bytes, from the first to after the last.
    pub selection: Option<(u64, u64)>,
    /// How many bytes a line shows.
    pub bytes_per_line: u64,
}

/// See the module documentation.
pub struct ExtensionView<'a> {
    key: ViewKey,
    lines: &'a ViewLines,
    theme: &'a EditorTheme,
    interactive: bool,
    cursor: Option<ViewCursor>,
}

impl<'a> ExtensionView<'a> {
    /// The view `key` showing `lines` with the font and colours of the
    /// editor.
    pub fn new(key: ViewKey, lines: &'a ViewLines, theme: &'a EditorTheme) -> Self {
        Self {
            key,
            lines,
            theme,
            interactive: true,
            cursor: None,
        }
    }

    /// The cursor of an editable view; without one the view only shows.
    pub fn cursor(mut self, cursor: Option<ViewCursor>) -> Self {
        self.cursor = cursor;
        self
    }

    /// Whether the view takes input; not while a dialog, a menu or the key
    /// tips have the keyboard.
    pub fn interactive(mut self, interactive: bool) -> Self {
        self.interactive = interactive;
        self
    }
}

/// The widget's memory between frames.
#[derive(Default)]
struct State {
    /// The view this belongs to; a tab switch puts another view in the
    /// same place.
    key: ViewKey,
    modifiers: keyboard::Modifiers,
    /// The character cell, measured for the font and size it holds.
    metrics: SharedCell<Option<Metrics>>,
    /// The rows last reported, so they are reported once.
    reported: Option<u32>,
    /// Wheel movement in lines not yet scrolled (touchpads).
    wheel: f32,
    /// Ctrl+wheel movement in zoom steps not yet taken.
    zoom_wheel: f32,
    /// The scroll bar is dragged; the thumb was grabbed this far below its
    /// top.
    grab: Option<f32>,
    /// The mouse selects bytes: it was pressed on one and is held.
    selecting: bool,
}

impl State {
    fn follow(&mut self, key: ViewKey) {
        if self.key != key {
            self.key = key;
            self.reported = None;
            self.wheel = 0.0;
            self.grab = None;
            self.selecting = false;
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

/// Where the rows and the scroll bar are.
#[derive(Debug, Clone, Copy)]
struct Area {
    bounds: Rectangle,
    /// The top left of the first row.
    origin: Point,
    cell: Size,
    rows: u32,
}

impl Area {
    fn new(bounds: Rectangle, metrics: Metrics, theme: &EditorTheme) -> Self {
        let height = (bounds.height - theme.padding_top - theme.padding_bottom).max(0.0);
        Self {
            bounds,
            origin: Point::new(bounds.x + theme.padding_left, bounds.y + theme.padding_top),
            cell: Size::new(metrics.char_width, metrics.line_height),
            rows: (height / metrics.line_height).floor() as u32,
        }
    }

    /// The scroll bar's track and thumb, if the view has more lines than
    /// fit.
    fn bar(&self, lines: &ViewLines) -> Option<(Rectangle, Rectangle)> {
        let total = lines.total();
        if total <= u64::from(lines.rows()) {
            return None;
        }
        let track = Rectangle {
            x: self.bounds.x + self.bounds.width - BAR_INSET - BAR_WIDTH,
            y: self.bounds.y + BAR_INSET,
            width: BAR_WIDTH,
            height: (self.bounds.height - 2.0 * BAR_INSET).max(0.0),
        };
        let share = f64::from(lines.rows()) / total as f64;
        let height = (track.height * share as f32)
            .max(MIN_THUMB)
            .min(track.height);
        let thumb = Rectangle {
            y: track.y + (track.height - height) * lines.fraction() as f32,
            height,
            ..track
        };
        Some((track, thumb))
    }

    /// Whether a press at `point` is one on the scroll bar.
    fn on_bar(&self, point: Point) -> bool {
        self.bounds.contains(point) && point.x >= self.bounds.x + self.bounds.width - BAR_HIT_WIDTH
    }
}

impl Widget<ViewEvent, Theme, iced::Renderer> for ExtensionView<'_> {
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
        shell: &mut Shell<'_, ViewEvent>,
        _viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_mut::<State>();
        state.follow(self.key);
        let area = Area::new(layout.bounds(), state.metrics(self.theme), self.theme);
        match event {
            Event::Keyboard(keyboard::Event::ModifiersChanged(modifiers)) => {
                state.modifiers = *modifiers;
            }
            Event::Window(iced::window::Event::RedrawRequested(_)) => {
                if area.rows != self.lines.rows() && state.reported != Some(area.rows) {
                    state.reported = Some(area.rows);
                    shell.publish(ViewEvent::Rows(area.rows));
                }
            }
            Event::Keyboard(keyboard::Event::KeyPressed { .. }) if self.interactive => {
                self.key(event, shell);
            }
            Event::Mouse(event) if self.interactive => {
                self.mouse(state, *event, cursor, area, shell);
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
        let metrics = state.metrics(self.theme);
        let area = Area::new(layout.bounds(), metrics, self.theme);
        fill(renderer, area.bounds, self.theme.background, 0.0);
        if let Some(cursor) = self.cursor {
            self.draw_selection(renderer, cursor, area);
            self.draw_cursor(renderer, cursor, area);
        }
        let painter = Painter {
            metrics,
            looks: Looks::of(self.theme, metrics.font),
            clip: area.bounds,
        };
        for (row, index) in self.lines.visible().enumerate() {
            if let Some(line) = self.lines.line(index) {
                let at = Point::new(area.origin.x, area.origin.y + row as f32 * area.cell.height);
                painter.line(renderer, line, at);
            }
        }
        if let Some((_, thumb)) = area.bar(self.lines) {
            let ink = if state.grab.is_some() {
                self.theme.foreground
            } else {
                self.theme.line_number
            };
            fill(renderer, thumb, ink.scale_alpha(0.6), BAR_WIDTH / 2.0);
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _viewport: &Rectangle,
        _renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        let state = tree.state.downcast_ref::<State>();
        let area = Area::new(layout.bounds(), state.metrics(self.theme), self.theme);
        let over_bar = cursor
            .position()
            .is_some_and(|point| area.on_bar(point) && area.bar(self.lines).is_some());
        if state.grab.is_some() || over_bar {
            mouse::Interaction::Grab
        } else {
            mouse::Interaction::None
        }
    }
}

impl ExtensionView<'_> {
    /// The selected bytes of the lines on screen below their characters:
    /// one band per run, the spaces between selected digits included.
    fn draw_selection(&self, renderer: &mut iced::Renderer, cursor: ViewCursor, area: Area) {
        let Some((start, end)) = cursor.selection else {
            return;
        };
        let per_line = cursor.bytes_per_line.max(1);
        for (row, index) in self.lines.visible().enumerate() {
            let first = index.saturating_mul(per_line);
            if first >= end || first.saturating_add(per_line) <= start {
                continue;
            }
            let Some(line) = self.lines.line(index) else {
                continue;
            };
            let selected = |byte: u16| (start..end).contains(&(first + u64::from(byte)));
            let y = area.origin.y + row as f32 * area.cell.height;
            for (from, to) in selected_runs(&line.places, selected) {
                let band = Rectangle {
                    x: area.origin.x + from as f32 * area.cell.width,
                    y,
                    width: (to - from) as f32 * area.cell.width,
                    height: area.cell.height,
                };
                fill(renderer, band, self.theme.selection, 0.0);
            }
        }
    }

    /// The cursor below the characters of its line, if that line is on
    /// screen and has come: a box on the active character, or a bar before
    /// it when typing inserts, and a frame around the byte on the other
    /// side.
    fn draw_cursor(&self, renderer: &mut iced::Renderer, cursor: ViewCursor, area: Area) {
        if !self.lines.visible().contains(&cursor.line) {
            return;
        }
        let row = (cursor.line - self.lines.top()) as f32;
        let y = area.origin.y + row * area.cell.height;
        let cell = |column: usize, width: usize| Rectangle {
            x: area.origin.x + column as f32 * area.cell.width,
            y,
            width: width as f32 * area.cell.width,
            height: area.cell.height,
        };
        // With a selection the band shows the bytes on both sides; the
        // cursor is a bar at the edge where it grows, since a box would
        // look like one more selected byte.
        let selecting = cursor.selection.is_some();
        if let Some(column) = self.lines.column_of(cursor.line, cursor.active) {
            let active = cell(column, 1);
            if cursor.insert || selecting {
                fill(
                    renderer,
                    Rectangle {
                        width: CURSOR_LINE,
                        ..active
                    },
                    self.theme.cursor,
                    0.0,
                );
            } else {
                fill(renderer, active, self.theme.selection, 2.0);
                let underline = Rectangle {
                    y: active.y + active.height - CURSOR_LINE,
                    height: CURSOR_LINE,
                    ..active
                };
                fill(renderer, underline, self.theme.cursor, 0.0);
            }
        }
        // The other side shows the whole byte: both digits or the character.
        if selecting {
            return;
        }
        if let Some(column) = self.lines.column_of(cursor.line, cursor.other) {
            let width = if cursor.other.part == Part::Character {
                1
            } else {
                2
            };
            let quad = Quad {
                bounds: cell(column, width),
                border: Border::default()
                    .color(self.theme.cursor.scale_alpha(0.6))
                    .width(1.0)
                    .rounded(2.0),
                ..Quad::default()
            };
            renderer.fill_quad(quad, Color::TRANSPARENT);
        }
    }

    /// The keys that move the cursor in the text move the view, or the
    /// cursor of an editable view, where the keys that edit change bytes;
    /// other keys of the application go on unless they would edit.
    fn key(&self, event: &Event, shell: &mut Shell<'_, ViewEvent>) {
        let page = self.lines.rows().saturating_sub(1).max(1) as usize;
        if self.cursor.is_some() {
            if let Some(input) = byte_input(event, page) {
                shell.publish(ViewEvent::Input(input));
                shell.capture_event();
                return;
            }
            // The clipboard and the search act on the bytes.
            if let Some(
                action @ (Action::Copy
                | Action::Cut
                | Action::Paste
                | Action::Find
                | Action::FindNext
                | Action::FindPrevious),
            ) = key_event::action(event, page)
            {
                shell.publish(ViewEvent::Action(action));
                shell.capture_event();
                return;
            }
        }
        match key_event::action(event, page) {
            Some(Action::Edit(Command::Move { motion, .. })) => {
                if let Some(top) = self.lines.moved(motion) {
                    shell.publish(ViewEvent::Top(top));
                    shell.capture_event();
                }
            }
            Some(action) if view_lines::reaches_the_application(&action) => {
                shell.publish(ViewEvent::Action(action));
                shell.capture_event();
            }
            _ => {}
        }
    }

    fn mouse(
        &self,
        state: &mut State,
        event: mouse::Event,
        cursor: mouse::Cursor,
        area: Area,
        shell: &mut Shell<'_, ViewEvent>,
    ) {
        match event {
            mouse::Event::WheelScrolled { delta } if cursor.is_over(area.bounds) => {
                if state.modifiers.command() {
                    zoom(state, delta, shell);
                } else {
                    self.wheel(state, delta, area, shell);
                }
                shell.capture_event();
            }
            mouse::Event::ButtonPressed(mouse::Button::Left) => {
                let Some(point) = cursor.position_over(area.bounds) else {
                    return;
                };
                let bar = area.bar(self.lines).filter(|_| area.on_bar(point));
                let Some((_, thumb)) = bar else {
                    self.press(state, point, area, shell);
                    return;
                };
                // A press on the thumb holds it where it was grabbed; one
                // beside it brings the thumb's middle there.
                let grab = if thumb.contains(Point::new(thumb.center_x(), point.y)) {
                    point.y - thumb.y
                } else {
                    thumb.height / 2.0
                };
                state.grab = Some(grab);
                self.drag(point.y - grab, area, shell);
                shell.capture_event();
            }
            mouse::Event::CursorMoved { position } => {
                if let Some(grab) = state.grab {
                    self.drag(position.y - grab, area, shell);
                    shell.capture_event();
                } else if state.selecting {
                    self.select_to(position, area, shell);
                    shell.capture_event();
                }
            }
            mouse::Event::ButtonReleased(mouse::Button::Left) if state.grab.is_some() => {
                state.grab = None;
                shell.request_redraw();
                shell.capture_event();
            }
            mouse::Event::ButtonReleased(mouse::Button::Left) => state.selecting = false,
            _ => {}
        }
    }

    /// A press in an editable view: the cursor to the byte nearest to it
    /// on the line it hits, on the side it hits; with Shift the bytes from
    /// the cursor to there are selected. Holding the button selects on.
    fn press(&self, state: &mut State, point: Point, area: Area, shell: &mut Shell<'_, ViewEvent>) {
        if self.cursor.is_none() || point.y < area.origin.y {
            return;
        }
        if let Some((line, place)) = self.place_at(point, area) {
            let extend = state.modifiers.shift();
            shell.publish(ViewEvent::Input(ByteInput::Click {
                line,
                place,
                extend,
            }));
            state.selecting = true;
            shell.capture_event();
        }
    }

    /// The mouse moved with the button held: the bytes from where it was
    /// pressed to the one under it are selected. Above or below the rows
    /// the view scrolls a line, so a selection can grow past the screen.
    fn select_to(&self, point: Point, area: Area, shell: &mut Shell<'_, ViewEvent>) {
        let top = self.lines.top();
        let bottom = area.origin.y + self.lines.rows() as f32 * area.cell.height;
        if point.y < area.origin.y && top > 0 {
            shell.publish(ViewEvent::Top(top - 1));
        } else if point.y >= bottom && self.lines.visible().end < self.lines.total() {
            shell.publish(ViewEvent::Top(top + 1));
        }
        if let Some((line, place)) = self.place_at(point, area) {
            shell.publish(ViewEvent::Input(ByteInput::Drag { line, place }));
        }
    }

    /// The line on screen at `point`, the first or the last one above or
    /// below them, and the place nearest to it on that line.
    fn place_at(&self, point: Point, area: Area) -> Option<(u64, Place)> {
        let visible = self.lines.visible();
        if visible.is_empty() {
            return None;
        }
        let row = ((point.y - area.origin.y).max(0.0) / area.cell.height) as u64;
        let line = (visible.start + row).min(visible.end - 1);
        let column = ((point.x - area.origin.x).max(0.0) / area.cell.width) as usize;
        let place = self.lines.place_near(line, column)?;
        Some((line, place))
    }

    fn wheel(
        &self,
        state: &mut State,
        delta: mouse::ScrollDelta,
        area: Area,
        shell: &mut Shell<'_, ViewEvent>,
    ) {
        state.wheel += match delta {
            mouse::ScrollDelta::Lines { y, .. } => y * WHEEL_LINES as f32,
            mouse::ScrollDelta::Pixels { y, .. } => y / area.cell.height,
        };
        let whole = state.wheel.trunc();
        state.wheel -= whole;
        // Up on the wheel shows earlier lines.
        let top = self.lines.scrolled(-(whole as i64));
        if top != self.lines.top() {
            shell.publish(ViewEvent::Top(top));
        }
    }

    /// The thumb of the scroll bar with its top at `thumb_top`.
    fn drag(&self, thumb_top: f32, area: Area, shell: &mut Shell<'_, ViewEvent>) {
        let Some((track, thumb)) = area.bar(self.lines) else {
            return;
        };
        let room = track.height - thumb.height;
        let fraction = if room > 0.0 {
            f64::from((thumb_top - track.y) / room)
        } else {
            0.0
        };
        let top = self.lines.at_fraction(fraction);
        if top != self.lines.top() {
            shell.publish(ViewEvent::Top(top));
        }
    }
}

/// What a key does to the bytes of an editable view: the keys that move
/// the cursor in the text move it over the bytes (with Shift they
/// select), typing, Delete, Backspace, Undo and Redo edit them, Tab goes
/// to the other side, Insert switches between overwriting and inserting,
/// Ctrl+A selects all, and Esc ends a selection.
fn byte_input(event: &Event, page: usize) -> Option<ByteInput> {
    if let Event::Keyboard(keyboard::Event::KeyPressed {
        key: keyboard::Key::Named(keyboard::key::Named::Insert),
        modifiers,
        ..
    }) = event
        && modifiers.is_empty()
    {
        return Some(ByteInput::ToggleInsert);
    }
    let Some(Action::Edit(command)) = key_event::action(event, page) else {
        return None;
    };
    Some(match command {
        Command::Move { motion, extend } => ByteInput::Move { motion, extend },
        Command::SelectAll => ByteInput::SelectAll,
        // The application gets Esc as well, whoever takes it, and closes
        // the search bar.
        Command::SingleCursor => ByteInput::ClearSelection,
        Command::InsertText(text) => ByteInput::Type(text),
        Command::Backspace => ByteInput::Backspace,
        Command::Delete => ByteInput::Delete,
        Command::Tab => ByteInput::SwitchSide,
        Command::Undo => ByteInput::Undo,
        Command::Redo => ByteInput::Redo,
        _ => return None,
    })
}

/// The columns `[from, to)` of a line to show as selected: every
/// character of a byte `selected` says is selected, and the characters of
/// no byte between two selected hex digits, so the digits of selected
/// bytes form one band.
fn selected_runs(places: &[Option<Place>], selected: impl Fn(u16) -> bool) -> Vec<(usize, usize)> {
    let is_digit = |place: &Place| place.part != Part::Character;
    let marked = |place: &Option<Place>| place.is_some_and(|place| selected(place.index));
    // For each column: whether the nearest place before it is a selected
    // digit, and the same after it.
    let mut digit_before = vec![false; places.len()];
    let mut last = false;
    for (column, place) in places.iter().enumerate() {
        digit_before[column] = last;
        if let Some(place) = place {
            last = is_digit(place) && selected(place.index);
        }
    }
    let mut runs: Vec<(usize, usize)> = Vec::new();
    let mut next = false;
    let mut shown = vec![false; places.len()];
    for (column, place) in places.iter().enumerate().rev() {
        shown[column] = match place {
            Some(_) => marked(place),
            None => digit_before[column] && next,
        };
        if let Some(place) = place {
            next = is_digit(place) && selected(place.index);
        }
    }
    for (column, &on) in shown.iter().enumerate() {
        match runs.last_mut() {
            Some((_, to)) if on && *to == column => *to += 1,
            _ if on => runs.push((column, column + 1)),
            _ => {}
        }
    }
    runs
}

/// Ctrl+wheel: a zoom step per notch, as in the editor.
fn zoom(state: &mut State, delta: mouse::ScrollDelta, shell: &mut Shell<'_, ViewEvent>) {
    state.zoom_wheel += match delta {
        mouse::ScrollDelta::Lines { y, .. } => y,
        mouse::ScrollDelta::Pixels { y, .. } => y / ZOOM_PIXELS,
    };
    let steps = state.zoom_wheel.trunc();
    state.zoom_wheel -= steps;
    let action = if steps > 0.0 {
        Action::ZoomIn
    } else {
        Action::ZoomOut
    };
    for _ in 0..steps.abs() as usize {
        shell.publish(ViewEvent::Action(action.clone()));
    }
}

/// The colour and font of a role.
#[derive(Debug, Clone, Copy)]
struct Look {
    color: Color,
    font: Font,
}

/// The looks of the roles, in the order of [`layer`].
struct Looks([Look; 6]);

impl Looks {
    /// Text and the muted role in the editor's colours for text and line
    /// numbers; numbers, strings and keywords as the theme colours them in
    /// code. Special characters take the colour of tags: the theme's colour
    /// for control characters is its colour for numbers in every built-in
    /// theme, and the hex view must tell control bytes from high ones.
    fn of(theme: &EditorTheme, font: Font) -> Self {
        let plain = |color| Look { color, font };
        let syntax = |name: &str| {
            let style = theme.source.syntax_style(name);
            Look {
                color: color(style.color),
                font: Font {
                    weight: if style.bold {
                        font::Weight::Bold
                    } else {
                        font.weight
                    },
                    style: if style.italic {
                        font::Style::Italic
                    } else {
                        font.style
                    },
                    ..font
                },
            }
        };
        Self([
            plain(theme.foreground),
            plain(theme.line_number),
            syntax("number"),
            syntax("string"),
            syntax("keyword"),
            syntax("tag"),
        ])
    }
}

/// Where a role's characters are drawn: one layer per role.
fn layer(role: Role) -> usize {
    match role {
        Role::Text => 0,
        Role::Muted => 1,
        Role::Number => 2,
        Role::String => 3,
        Role::Keyword => 4,
        Role::Special => 5,
    }
}

/// Draws lines of a view.
struct Painter {
    metrics: Metrics,
    looks: Looks,
    /// The view's area; nothing is drawn outside.
    clip: Rectangle,
}

impl Painter {
    /// A line with its top left at `at`: the ASCII characters of each role
    /// as one text, the others as spaces, so a line costs at most one text
    /// per role and the monospaced font keeps every character on its cell.
    /// Any other character is drawn on its own at its cell, so a wider
    /// glyph from a fallback font does not push the rest of the line.
    fn line(&self, renderer: &mut iced::Renderer, line: &ViewLine, at: Point) {
        let mut layers: [String; 6] = Default::default();
        for (column, (character, role)) in line.text.chars().zip(&line.roles).enumerate() {
            let own = layer(*role);
            for (index, text) in layers.iter_mut().enumerate() {
                text.push(if index == own && character.is_ascii() {
                    character
                } else {
                    ' '
                });
            }
            if !character.is_ascii() {
                let x = at.x + column as f32 * self.metrics.char_width;
                self.text(
                    renderer,
                    character.to_string(),
                    self.looks.0[own],
                    Point::new(x, at.y),
                    text::Shaping::Advanced,
                );
            }
        }
        for (index, content) in layers.into_iter().enumerate() {
            let content = content.trim_end();
            if !content.is_empty() {
                let look = self.looks.0[index];
                self.text(renderer, content.to_owned(), look, at, text::Shaping::Basic);
            }
        }
    }

    fn text(
        &self,
        renderer: &mut iced::Renderer,
        content: String,
        look: Look,
        at: Point,
        shaping: text::Shaping,
    ) {
        let text = text::Text {
            content,
            bounds: Size::new(f32::INFINITY, self.metrics.line_height),
            size: Pixels(self.metrics.font_size),
            line_height: text::LineHeight::Absolute(Pixels(self.metrics.line_height)),
            font: look.font,
            align_x: text::Alignment::Left,
            align_y: alignment::Vertical::Top,
            shaping,
            wrapping: text::Wrapping::None,
        };
        renderer.fill_text(text, at, look.color, self.clip);
    }
}

fn fill(renderer: &mut iced::Renderer, bounds: Rectangle, color: Color, radius: f32) {
    let quad = Quad {
        bounds,
        border: Border::default().rounded(radius),
        ..Quad::default()
    };
    renderer.fill_quad(quad, color);
}

impl<'a> From<ExtensionView<'a>> for Element<'a, ViewEvent, Theme, iced::Renderer> {
    fn from(view: ExtensionView<'a>) -> Self {
        Element::new(view)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The places of "00  61 62  ab": the offset, two bytes as digits, the
    /// same two as characters.
    fn places() -> Vec<Option<Place>> {
        let digit = |index, part| Some(Place { index, part });
        vec![
            None,
            None,
            None,
            None,
            digit(0, Part::HighNibble),
            digit(0, Part::LowNibble),
            None,
            digit(1, Part::HighNibble),
            digit(1, Part::LowNibble),
            None,
            None,
            digit(0, Part::Character),
            digit(1, Part::Character),
        ]
    }

    #[test]
    fn selected_digits_form_one_band_with_the_space_between() {
        let runs = selected_runs(&places(), |_| true);
        assert_eq!(runs, vec![(4, 9), (11, 13)]);
    }

    #[test]
    fn a_single_selected_byte_has_no_space_beside_it() {
        let runs = selected_runs(&places(), |byte| byte == 1);
        assert_eq!(runs, vec![(7, 9), (12, 13)]);
    }

    #[test]
    fn nothing_selected_shows_nothing() {
        assert!(selected_runs(&places(), |_| false).is_empty());
    }
}
