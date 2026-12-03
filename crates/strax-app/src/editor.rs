//! The editor widget. It asks the document only for the visible lines, shapes
//! only those (and only their visible window) and keeps the shaped lines
//! between frames, so the size of the file does not matter.
//!
//! The widget never changes the text. Keys, typed text and clicks become
//! [`Action`]s that the application applies to the document.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::ops::Range;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Instant;

use iced::advanced::graphics::text::Paragraph;
use iced::advanced::input_method::{self, InputMethod};
use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer::{self, Quad};
use iced::advanced::text::{self, Paragraph as _, Renderer as _};
use iced::advanced::widget::{Tree, Widget, tree};
use iced::advanced::{Clipboard, Renderer as _, Shell};
use iced::keyboard::key::Named;
use iced::{
    Element, Event, Length, Pixels, Point, Rectangle, Size, Theme, alignment, keyboard, mouse,
    window,
};

use strax_app::display::{DisplayLine, cell_of};
use strax_app::keymap::{self, Action, KeyPress, NamedKey};
use strax_core::{Command, Document, Motion};

use crate::measure::FrameProbe;
use crate::theme::EditorTheme;

/// Cells shaped beyond the visible part of a line, on each side. Windows are
/// aligned to this, so small horizontal scrolls reuse the shaped lines.
const CELL_MARGIN: usize = 32;
/// Lines scrolled per notch of the mouse wheel.
const WHEEL_LINES: f64 = 3.0;

/// What the editor reports to the application.
#[derive(Debug, Clone)]
pub enum EditorEvent {
    /// A key, typed text or a click asks for this.
    Action(Action),
    /// The frame the probe was armed for has been presented.
    Presented,
}

/// Draws a document, or a notice if there is none, and turns input into actions.
pub struct Editor<'a> {
    document: Option<&'a Document>,
    view: &'a ViewState,
    notice: Option<&'a str>,
    theme: &'a EditorTheme,
    /// False while a question covers the editor: no keys, no clicks.
    interactive: bool,
    /// Notes the first frame with text and reports when it has been
    /// presented (start-up measurement, single-instance answer).
    probe: Option<&'a FrameProbe>,
}

impl<'a> Editor<'a> {
    pub fn new(
        document: Option<&'a Document>,
        view: &'a ViewState,
        notice: Option<&'a str>,
        theme: &'a EditorTheme,
    ) -> Self {
        Self {
            document,
            view,
            notice,
            theme,
            interactive: true,
            probe: None,
        }
    }

    pub fn interactive(mut self, interactive: bool) -> Self {
        self.interactive = interactive;
        self
    }

    pub fn probe(mut self, probe: &'a FrameProbe) -> Self {
        self.probe = Some(probe);
        self
    }
}

/// The scroll position of one tab. The application keeps it with the tab,
/// so it survives switching tabs and, as a line, restarts.
#[derive(Debug, Default)]
pub struct ViewState {
    /// Lines from the top of the document to the top of the view; a
    /// fraction while scrolling by pixels. Lines rather than pixels, so the
    /// position stays when the line height changes.
    top_line: Cell<f64>,
    /// Pixels from the left edge of the text.
    scroll_x: Cell<f32>,
    /// The document revision the view last followed the cursor for.
    seen_revision: Cell<Option<u64>>,
}

impl ViewState {
    /// A view whose first line is `line`.
    pub fn starting_at(line: usize) -> Self {
        let view = Self::default();
        view.top_line.set(line as f64);
        view
    }

    /// The first visible line, for the session.
    pub fn top_line(&self) -> usize {
        self.top_line.get().round().max(0.0) as usize
    }

    /// Keeps the current position for the document as it is now instead of
    /// scrolling to its cursor (a restored tab shows what it showed).
    pub fn keep_position(&self, document: &Document) {
        self.seen_revision.set(Some(document.revision()));
    }

    /// Pixels from the top of the document. `f64` keeps whole pixels exact
    /// even for millions of lines.
    fn y(&self, line_height: f32) -> f64 {
        self.top_line.get() * line_height as f64
    }

    fn set_y(&self, y: f64, line_height: f32) {
        self.top_line.set(y / line_height as f64);
    }
}

/// Input state and shaped lines; lives in the widget tree between frames.
/// The scroll position belongs to the tab ([`ViewState`]).
struct State {
    modifiers: keyboard::Modifiers,
    /// Last position while the left button is down and extends the selection.
    dragging: Option<(usize, usize)>,
    window_focused: bool,
    /// Text the input method is composing; drawn by iced at the cursor.
    preedit: Option<input_method::Preedit>,
    /// Filled while drawing, which only gets `&State`.
    cache: RefCell<Cache>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            modifiers: keyboard::Modifiers::default(),
            dragging: None,
            window_focused: true,
            preedit: None,
            cache: RefCell::default(),
        }
    }
}

#[derive(Default)]
struct Cache {
    /// The look the cached paragraphs were shaped with.
    theme: Option<EditorTheme>,
    /// The font system version they were shaped with; fonts added later
    /// (system fonts after the first frame) may fill in missing glyphs.
    font_version: Option<crate::fonts::FontVersion>,
    char_width: f32,
    lines: HashMap<usize, ShapedLine>,
    numbers: HashMap<usize, Paragraph>,
}

struct ShapedLine {
    display: DisplayLine,
    paragraph: Paragraph,
}

impl ShapedLine {
    fn new(document: &Document, line: usize, window: Range<usize>, theme: &EditorTheme) -> Self {
        let text = document.line(line).text;
        let display = DisplayLine::new(&text, document.tab_width(), window);
        let paragraph = shape(&display.text, theme);
        Self { display, paragraph }
    }

    /// The x offset (relative to the paragraph) where `column` is drawn.
    /// Columns outside the shaped window lie far beyond its edges.
    fn x_of_column(&self, column: usize) -> f32 {
        match self.display.byte_of(column) {
            Some(byte) => x_of_byte(&self.paragraph, byte),
            None if column < self.display.first_column => -1.0e6,
            None => 1.0e6,
        }
    }

    /// The document column nearest to an x offset relative to the paragraph.
    fn column_at(&self, x: f32, line_height: f32) -> usize {
        if x <= 0.0 {
            return self.display.first_column;
        }
        let byte = self
            .paragraph
            .buffer()
            .hit(x, line_height / 2.0)
            .map_or(self.display.text.len(), |cursor| cursor.index);
        self.display.column_of(byte)
    }
}

impl Cache {
    /// Drops everything shaped with another font or size.
    fn prepare(&mut self, theme: &EditorTheme) {
        let font_version = crate::fonts::version();
        if self.theme.as_ref() != Some(theme) || self.font_version != font_version {
            self.lines.clear();
            self.numbers.clear();
            let sample = "0123456789";
            self.char_width = shape(sample, theme).min_bounds().width / sample.len() as f32;
            self.theme = Some(theme.clone());
            self.font_version = font_version;
        }
    }

    /// Shapes the visible lines that are new or changed and forgets the
    /// others. Unchanged lines are reused, so scrolling by one line shapes one.
    fn shape_visible(
        &mut self,
        document: &Document,
        theme: &EditorTheme,
        visible: Range<usize>,
        window: Range<usize>,
    ) {
        for (index, line) in visible
            .clone()
            .zip(document.lines(visible.start, visible.len()))
        {
            let display = DisplayLine::new(&line.text, document.tab_width(), window.clone());
            let unchanged = self
                .lines
                .get(&index)
                .is_some_and(|shaped| shaped.display == display);
            if !unchanged {
                let paragraph = shape(&display.text, theme);
                self.lines.insert(index, ShapedLine { display, paragraph });
            }
            self.numbers
                .entry(index)
                .or_insert_with(|| shape(&(index + 1).to_string(), theme));
        }
        self.lines.retain(|index, _| visible.contains(index));
        self.numbers.retain(|index, _| visible.contains(index));
    }
}

fn shape(content: &str, theme: &EditorTheme) -> Paragraph {
    Paragraph::with_text(text::Text {
        content,
        bounds: Size::new(f32::INFINITY, unique_height(theme.line_height)),
        size: Pixels(theme.font_size),
        line_height: text::LineHeight::Absolute(Pixels(theme.line_height)),
        font: theme.font,
        align_x: text::Alignment::Left,
        align_y: alignment::Vertical::Top,
        shaping: text::Shaping::Auto,
        wrapping: text::Wrapping::None,
    })
}

/// A bounds height that differs for every shaped paragraph.
///
/// iced 0.14 compares paragraphs by font, size and bounds, not by their text
/// (`PartialEq for Internal` in iced_graphics). tiny-skia's damage tracking
/// relies on that comparison, so after scrolling, a row whose new text has
/// the same width as the old one was not redrawn and showed stale text. A
/// single line without wrapping does not depend on the height, so a unique
/// height makes changed lines compare unequal without changing what is drawn.
fn unique_height(line_height: f32) -> f32 {
    static NEXT: AtomicU32 = AtomicU32::new(0);
    // Integers up to 2^24 are exact in f32; wrapping after 2^20 shapes only
    // matters if the same row got the same number in two consecutive frames.
    let id = NEXT.fetch_add(1, Ordering::Relaxed) % (1 << 20);
    line_height + 1.0 + id as f32
}

/// The x offset of a byte position inside a shaped single-line paragraph.
fn x_of_byte(paragraph: &Paragraph, byte: usize) -> f32 {
    let buffer = paragraph.buffer();
    let Some(run) = buffer.layout_runs().next() else {
        return 0.0;
    };
    for glyph in run.glyphs {
        if glyph.start >= byte {
            return glyph.x;
        }
        if byte < glyph.end {
            // Inside a cluster (ligature, combining marks): interpolate.
            let part = (byte - glyph.start) as f32 / (glyph.end - glyph.start) as f32;
            return glyph.x + glyph.w * part;
        }
    }
    run.line_w
}

/// Where things are inside the widget for the current size and scroll position.
struct Geometry {
    bounds: Rectangle,
    line_height: f32,
    padding_top: f32,
    padding_bottom: f32,
    padding_right: f32,
    char_width: f32,
    /// Right edge of the line numbers.
    gutter_right: f32,
    /// The text area; text is clipped to it.
    text_clip: Rectangle,
}

impl Geometry {
    fn new(bounds: Rectangle, theme: &EditorTheme, char_width: f32, len_lines: usize) -> Self {
        let digits = len_lines.max(1).ilog10() as f32 + 1.0;
        let gutter_right = bounds.x + theme.padding_left + digits * char_width;
        // Whole pixels, so a glyph cut at the left edge leaves no sliver.
        let text_left = (gutter_right + theme.gutter_gap).ceil();
        Self {
            bounds,
            line_height: theme.line_height,
            padding_top: theme.padding_top,
            padding_bottom: theme.padding_bottom,
            padding_right: theme.padding_right,
            char_width,
            gutter_right,
            text_clip: Rectangle {
                x: text_left,
                y: bounds.y,
                width: (bounds.x + bounds.width - text_left).max(0.0),
                height: bounds.height,
            },
        }
    }

    fn line_top(&self, line: usize, scroll_y: f64) -> f32 {
        let offset = self.padding_top as f64 + line as f64 * self.line_height as f64 - scroll_y;
        self.bounds.y + offset as f32
    }

    /// The line at a y position, clamped to the document.
    fn line_at(&self, y: f32, scroll_y: f64, len_lines: usize) -> usize {
        let offset = (y - self.bounds.y - self.padding_top) as f64 + scroll_y;
        let line = (offset / self.line_height as f64).floor().max(0.0) as usize;
        line.min(len_lines.saturating_sub(1))
    }

    /// Lines that are at least partly visible.
    fn visible_lines(&self, scroll_y: f64, len_lines: usize) -> Range<usize> {
        let line_height = self.line_height as f64;
        let top = scroll_y - self.padding_top as f64;
        let first = (top / line_height).floor().max(0.0) as usize;
        let last = ((top + self.bounds.height as f64) / line_height)
            .ceil()
            .max(0.0) as usize;
        first.min(len_lines)..(last + 1).min(len_lines)
    }

    /// Number of lines that fit completely.
    fn page_lines(&self) -> usize {
        ((self.bounds.height / self.line_height).floor() as usize).max(1)
    }

    /// The cells to shape for a horizontal scroll position, aligned to the margin.
    fn cell_window(&self, scroll_x: f32) -> Range<usize> {
        let first = (scroll_x / self.char_width).floor() as usize;
        let last = ((scroll_x + self.text_clip.width) / self.char_width).ceil() as usize;
        let start = first.saturating_sub(CELL_MARGIN) / CELL_MARGIN * CELL_MARGIN;
        let end = (last + CELL_MARGIN).div_ceil(CELL_MARGIN) * CELL_MARGIN;
        start..end
    }

    /// Where the paragraph of a display line starts.
    fn text_origin(&self, display: &DisplayLine, scroll_x: f32) -> f32 {
        self.text_clip.x - scroll_x + display.first_cell as f32 * self.char_width
    }
}

impl State {
    fn geometry(&self, bounds: Rectangle, theme: &EditorTheme, document: &Document) -> Geometry {
        let mut cache = self.cache.borrow_mut();
        cache.prepare(theme);
        Geometry::new(bounds, theme, cache.char_width, document.len_lines())
    }

    /// Document position (line, column) under a point in window coordinates.
    fn position_at(
        &self,
        view: &ViewState,
        point: Point,
        document: &Document,
        geometry: &Geometry,
        theme: &EditorTheme,
    ) -> (usize, usize) {
        let scroll_y = view.y(geometry.line_height);
        let scroll_x = view.scroll_x.get();
        let line = geometry.line_at(point.y, scroll_y, document.len_lines());
        let cache = self.cache.borrow();
        let fresh;
        let shaped = match cache.lines.get(&line) {
            Some(shaped) => shaped,
            None => {
                let window = geometry.cell_window(scroll_x);
                fresh = ShapedLine::new(document, line, window, theme);
                &fresh
            }
        };
        let x = point.x - geometry.text_origin(&shaped.display, scroll_x);
        (line, shaped.column_at(x, geometry.line_height))
    }
}

impl ViewState {
    fn clamp(&self, document: &Document, geometry: &Geometry) {
        let line_height = geometry.line_height;
        let max_y = document.len_lines().saturating_sub(1) as f64 * line_height as f64;
        let scroll_y = self.y(line_height).clamp(0.0, max_y);
        self.set_y(scroll_y, line_height);

        // Horizontally, as far as the longest visible line needs.
        let visible = geometry.visible_lines(scroll_y, document.len_lines());
        let widest = document
            .lines(visible.start, visible.len())
            .map(|line| cell_of(&line.text, usize::MAX, document.tab_width()))
            .max()
            .unwrap_or(0);
        let max_x = (widest as f32 * geometry.char_width + geometry.padding_right
            - geometry.text_clip.width)
            .max(0.0);
        self.scroll_x.set(self.scroll_x.get().clamp(0.0, max_x));
    }

    /// Scrolls just enough to show the primary cursor.
    fn reveal_cursor(&self, document: &Document, geometry: &Geometry, theme: &EditorTheme) {
        let (line, column) = document.cursor_line_col();
        let line_height = geometry.line_height as f64;
        let top = geometry.padding_top as f64 + line as f64 * line_height;
        let view = (geometry.bounds.height - geometry.padding_bottom) as f64;
        let scroll_y = self.y(geometry.line_height);
        if top - (geometry.padding_top as f64) < scroll_y {
            self.set_y(top - geometry.padding_top as f64, geometry.line_height);
        } else if top + line_height > scroll_y + view {
            self.set_y(top + line_height - view, geometry.line_height);
        }

        let cell = cell_of(&document.line(line).text, column, document.tab_width());
        let x = cell as f32 * geometry.char_width;
        let width = geometry.text_clip.width - geometry.padding_right;
        let scroll_x = self.scroll_x.get();
        if x < scroll_x {
            self.scroll_x.set((x - 4.0 * geometry.char_width).max(0.0));
        } else if x + theme.cursor_width > scroll_x + width {
            self.scroll_x.set(x + theme.cursor_width - width);
        }
    }

    /// Where the input method should open its window.
    fn caret_rectangle(&self, document: &Document, geometry: &Geometry) -> Rectangle {
        let (line, column) = document.cursor_line_col();
        let cell = cell_of(&document.line(line).text, column, document.tab_width());
        Rectangle {
            x: geometry.text_clip.x - self.scroll_x.get() + cell as f32 * geometry.char_width,
            y: geometry.line_top(line, self.y(geometry.line_height)),
            width: 1.0,
            height: geometry.line_height,
        }
    }
}

/// Translates an iced key event into the toolkit-independent form.
fn key_press<'a>(
    key: &keyboard::Key,
    physical_key: keyboard::key::Physical,
    modifiers: keyboard::Modifiers,
    text: Option<&'a str>,
) -> KeyPress<'a> {
    let named = match key {
        keyboard::Key::Named(named) => match named {
            Named::Enter => Some(NamedKey::Enter),
            Named::Tab => Some(NamedKey::Tab),
            Named::Backspace => Some(NamedKey::Backspace),
            Named::Delete => Some(NamedKey::Delete),
            Named::ArrowLeft => Some(NamedKey::ArrowLeft),
            Named::ArrowRight => Some(NamedKey::ArrowRight),
            Named::ArrowUp => Some(NamedKey::ArrowUp),
            Named::ArrowDown => Some(NamedKey::ArrowDown),
            Named::Home => Some(NamedKey::Home),
            Named::End => Some(NamedKey::End),
            Named::PageUp => Some(NamedKey::PageUp),
            Named::PageDown => Some(NamedKey::PageDown),
            _ => None,
        },
        _ => None,
    };
    KeyPress {
        named,
        latin: key.to_latin(physical_key),
        modifiers: keymap::Modifiers {
            shift: modifiers.shift(),
            control: modifiers.control(),
            alt: modifiers.alt(),
            logo: modifiers.logo(),
        },
        text,
    }
}

impl Editor<'_> {
    /// Before a frame: follows the cursor after changes, runs the probe and
    /// places the input method.
    fn before_frame(
        &self,
        state: &State,
        document: &Document,
        geometry: &Geometry,
        shell: &mut Shell<'_, EditorEvent>,
    ) {
        let view = self.view;
        let revision = document.revision();
        if view.seen_revision.get() != Some(revision) {
            view.seen_revision.set(Some(revision));
            view.reveal_cursor(document, geometry, self.theme);
            view.clamp(document, geometry);
        }
        if let Some(probe) = self.probe {
            if probe.first_text_draw.get().is_none() {
                // This frame shows text; one more frame tells when it has
                // been presented.
                shell.request_redraw();
            } else if probe.presented.get().is_none() {
                probe.presented.set(Some(Instant::now()));
                shell.publish(EditorEvent::Presented);
            }
        }
        if state.window_focused && self.interactive {
            shell.request_input_method(&InputMethod::Enabled {
                cursor: view.caret_rectangle(document, geometry),
                purpose: input_method::Purpose::Normal,
                preedit: state.preedit.as_ref().map(input_method::Preedit::as_ref),
            });
        }
    }

    /// Keys, the input method and the mouse. Returns how far to scroll.
    fn input(
        &self,
        state: &mut State,
        event: &Event,
        cursor: mouse::Cursor,
        document: &Document,
        geometry: &Geometry,
        shell: &mut Shell<'_, EditorEvent>,
    ) -> Option<(f64, f64)> {
        match event {
            Event::Keyboard(_) => {
                let action = key_action(event, geometry.page_lines())?;
                // The view moves by a page together with the cursor.
                let page = geometry.page_lines() as f64 * geometry.line_height as f64;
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
                act(shell, action);
                Some((0.0, page_scroll))
            }
            Event::InputMethod(event) => {
                self.input_method(state, event, shell);
                None
            }
            Event::Mouse(event) => self.mouse(state, event, cursor, document, geometry, shell),
            _ => None,
        }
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

    /// Clicks and drags place the cursor; the wheel returns how far to scroll.
    fn mouse(
        &self,
        state: &mut State,
        event: &mouse::Event,
        cursor: mouse::Cursor,
        document: &Document,
        geometry: &Geometry,
        shell: &mut Shell<'_, EditorEvent>,
    ) -> Option<(f64, f64)> {
        let place = |line, column, extend| {
            Action::Edit(Command::PlaceCursor {
                line,
                column,
                extend,
            })
        };
        let bounds = geometry.bounds;
        match event {
            mouse::Event::ButtonPressed(mouse::Button::Left) => {
                let point = cursor.position_over(bounds)?;
                let (line, column) =
                    state.position_at(self.view, point, document, geometry, self.theme);
                state.dragging = Some((line, column));
                act(shell, place(line, column, state.modifiers.shift()));
                None
            }
            mouse::Event::CursorMoved { .. } => {
                let (last, point) = (state.dragging?, cursor.position()?);
                let (line, column) =
                    state.position_at(self.view, point, document, geometry, self.theme);
                if (line, column) != last {
                    state.dragging = Some((line, column));
                    act(shell, place(line, column, true));
                }
                None
            }
            mouse::Event::ButtonReleased(mouse::Button::Left) => {
                state.dragging = None;
                None
            }
            mouse::Event::WheelScrolled { delta } if cursor.is_over(bounds) => {
                let (x, y) = match *delta {
                    mouse::ScrollDelta::Lines { x, y } => (
                        x as f64 * WHEEL_LINES * geometry.char_width as f64,
                        y as f64 * WHEEL_LINES * geometry.line_height as f64,
                    ),
                    mouse::ScrollDelta::Pixels { x, y } => (x as f64, y as f64),
                };
                shell.capture_event();
                // Shift turns the wheel sideways.
                if state.modifiers.shift() && x == 0.0 {
                    Some((-y, 0.0))
                } else {
                    Some((-x, -y))
                }
            }
            _ => None,
        }
    }
}

fn act(shell: &mut Shell<'_, EditorEvent>, action: Action) {
    shell.publish(EditorEvent::Action(action));
    shell.capture_event();
}

/// The action of a key press event, if it has one.
fn key_action(event: &Event, page_lines: usize) -> Option<Action> {
    let Event::Keyboard(keyboard::Event::KeyPressed {
        key,
        physical_key,
        modifiers,
        text,
        ..
    }) = event
    else {
        return None;
    };
    let press = key_press(key, *physical_key, *modifiers, text.as_deref());
    keymap::action(&press, page_lines)
}

impl Widget<EditorEvent, Theme, iced::Renderer> for Editor<'_> {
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
        shell: &mut Shell<'_, EditorEvent>,
        _viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_mut::<State>();
        match event {
            Event::Keyboard(keyboard::Event::ModifiersChanged(modifiers)) => {
                state.modifiers = *modifiers;
            }
            Event::Window(window::Event::RedrawRequested(_)) => {
                if let Some(probe) = self.probe
                    && probe.first_redraw.get().is_none()
                {
                    probe.first_redraw.set(Some(Instant::now()));
                }
            }
            Event::Window(window::Event::Focused) => state.window_focused = true,
            Event::Window(window::Event::Unfocused) => state.window_focused = false,
            _ => {}
        }
        let Some(document) = self.document else {
            // Still loading or not shown: shortcuts work, typing does not.
            if self.interactive
                && let Some(action) = key_action(event, 1)
                && !matches!(action, Action::Edit(_))
            {
                act(shell, action);
            }
            return;
        };
        let geometry = state.geometry(layout.bounds(), self.theme, document);
        if let Event::Window(window::Event::RedrawRequested(_)) = event {
            self.before_frame(state, document, &geometry, shell);
            return;
        }
        if !self.interactive {
            return;
        }
        let Some((dx, dy)) = self.input(state, event, cursor, document, &geometry, shell) else {
            return;
        };
        let view = self.view;
        let line_height = geometry.line_height;
        let (old_x, old_y) = (view.scroll_x.get(), view.y(line_height));
        view.scroll_x.set(old_x + dx as f32);
        view.set_y(old_y + dy, line_height);
        view.clamp(document, &geometry);
        if (view.scroll_x.get(), view.y(line_height)) != (old_x, old_y) {
            shell.request_redraw();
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
        let theme = self.theme;
        let bounds = layout.bounds();
        let fill = |renderer: &mut iced::Renderer, bounds: Rectangle, color| {
            renderer.fill_quad(
                Quad {
                    bounds,
                    ..Quad::default()
                },
                color,
            );
        };
        fill(renderer, bounds, theme.background);

        let Some(document) = self.document else {
            if let Some(notice) = self.notice {
                draw_notice(renderer, theme, bounds, notice);
            }
            return;
        };

        let geometry = state.geometry(bounds, theme, document);
        let scroll_y = self.view.y(geometry.line_height);
        let scroll_x = self.view.scroll_x.get();
        let visible = geometry.visible_lines(scroll_y, document.len_lines());
        let window = geometry.cell_window(scroll_x);
        let mut cache = state.cache.borrow_mut();
        cache.shape_visible(document, theme, visible.clone(), window);

        let line_rectangle = |line: usize, x0: f32, x1: f32| Rectangle {
            x: x0,
            y: geometry.line_top(line, scroll_y),
            width: (x1 - x0).max(0.0),
            height: geometry.line_height,
        };
        let origin = |shaped: &ShapedLine| geometry.text_origin(&shaped.display, scroll_x);

        let (cursor_line, _) = document.cursor_line_col();
        if visible.contains(&cursor_line) {
            let row = line_rectangle(cursor_line, bounds.x, bounds.x + bounds.width);
            fill(renderer, row, theme.current_line);
        }

        // Selections, line by line; a selected line break shows as one cell.
        for selection in document.selections().iter().filter(|s| !s.is_empty()) {
            let (start_line, start_column) = document.char_to_line_col(selection.start());
            let (end_line, end_column) = document.char_to_line_col(selection.end());
            let last_visible = visible.end.saturating_sub(1);
            for line in start_line.max(visible.start)..=end_line.min(last_visible) {
                let Some(shaped) = cache.lines.get(&line) else {
                    continue;
                };
                let x0 = if line == start_line {
                    origin(shaped) + shaped.x_of_column(start_column)
                } else {
                    geometry.text_clip.x - scroll_x
                };
                let x1 = if line == end_line {
                    origin(shaped) + shaped.x_of_column(end_column)
                } else {
                    origin(shaped)
                        + shaped.x_of_column(shaped.display.columns().end)
                        + geometry.char_width
                };
                if let Some(area) = line_rectangle(line, x0, x1).intersection(&geometry.text_clip) {
                    fill(renderer, area, theme.selection);
                }
            }
        }

        for index in visible.clone() {
            let top = geometry.line_top(index, scroll_y);
            let number = &cache.numbers[&index];
            let color = if index == cursor_line {
                theme.foreground
            } else {
                theme.line_number
            };
            renderer.fill_paragraph(
                number,
                Point::new(geometry.gutter_right - number.min_bounds().width, top),
                color,
                bounds,
            );
            let shaped = &cache.lines[&index];
            renderer.fill_paragraph(
                &shaped.paragraph,
                Point::new(origin(shaped), top),
                theme.foreground,
                geometry.text_clip,
            );
        }

        // Cursors: thin bars in the accent colour.
        for selection in document.selections().iter() {
            let (line, column) = document.char_to_line_col(selection.head);
            let Some(shaped) = cache.lines.get(&line) else {
                continue;
            };
            let x = origin(shaped) + shaped.x_of_column(column) - theme.cursor_width / 2.0;
            let caret = line_rectangle(line, x, x + theme.cursor_width);
            if let Some(caret) = caret.intersection(&geometry.text_clip) {
                fill(renderer, caret, theme.cursor);
            }
        }

        if let Some(notice) = self.notice {
            draw_notice(renderer, theme, bounds, notice);
        }

        if let Some(probe) = self.probe
            && probe.first_text_draw.get().is_none()
        {
            probe.first_text_draw.set(Some(Instant::now()));
            probe.renderer.set(Some(match renderer {
                iced::Renderer::Primary(_) => "wgpu",
                iced::Renderer::Secondary(_) => "tiny-skia",
            }));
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
        if self.document.is_some() && self.interactive && cursor.is_over(layout.bounds()) {
            mouse::Interaction::Text
        } else {
            mouse::Interaction::None
        }
    }
}

/// A single line of information at the bottom of the editor area.
fn draw_notice(
    renderer: &mut iced::Renderer,
    theme: &EditorTheme,
    bounds: Rectangle,
    notice: &str,
) {
    let height = theme.line_height + theme.padding_bottom;
    let area = Rectangle {
        x: bounds.x,
        y: bounds.y + bounds.height - height,
        width: bounds.width,
        height,
    };
    // A layer of its own: iced draws all text of a layer after its quads,
    // so the band would not cover the lines under it otherwise.
    renderer.with_layer(area, |renderer| {
        renderer.fill_quad(
            Quad {
                bounds: area,
                ..Quad::default()
            },
            theme.current_line,
        );
        renderer.fill_text(
            text::Text {
                content: notice.to_string(),
                bounds: Size::new(area.width - theme.padding_left * 2.0, theme.line_height),
                size: Pixels(theme.font_size),
                line_height: text::LineHeight::Absolute(Pixels(theme.line_height)),
                font: theme.font,
                align_x: text::Alignment::Left,
                align_y: alignment::Vertical::Top,
                shaping: text::Shaping::Auto,
                wrapping: text::Wrapping::None,
            },
            Point::new(
                area.x + theme.padding_left,
                area.y + theme.padding_bottom / 2.0,
            ),
            theme.foreground,
            area,
        );
    });
}

impl<'a> From<Editor<'a>> for Element<'a, EditorEvent, Theme, iced::Renderer> {
    fn from(editor: Editor<'a>) -> Self {
        Element::new(editor)
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::time::{Duration, Instant};

    use iced::Font;
    use strax_core::Loaded;

    use super::*;

    fn percentile(times: &mut [Duration], p: f64) -> Duration {
        times.sort();
        times[((times.len() - 1) as f64 * p).round() as usize]
    }

    /// CPU work per frame while scrolling the 100 MB log: fetching, preparing
    /// and shaping the visible lines. Presenting the frame is not included.
    #[test]
    #[ignore = "needs `cargo xtask gen-testdata`; run with --release -- --ignored --nocapture"]
    fn scrolling_the_100_mb_log_prepares_frames_quickly() {
        let path =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/generated/log-100mb.log");
        let Ok(Loaded::Text(document)) = Document::open(&path) else {
            panic!("{} missing: run cargo xtask gen-testdata", path.display());
        };
        let theme = EditorTheme::dark(Font::MONOSPACE);
        let bounds = Rectangle::new(Point::ORIGIN, Size::new(1200.0, 800.0));
        let state = State::default();
        let geometry = state.geometry(bounds, &theme, &document);
        let window = geometry.cell_window(0.0);
        let len = document.len_lines();
        let line_height = theme.line_height as f64;

        // Line by line, as with the mouse wheel: one new line per frame.
        let mut cache = state.cache.borrow_mut();
        let mut by_line = Vec::new();
        for step in 0..2000 {
            let visible = geometry.visible_lines(step as f64 * line_height, len);
            let start = Instant::now();
            cache.shape_visible(&document, &theme, visible, window.clone());
            by_line.push(start.elapsed());
        }

        // Jumps to unrelated places: every visible line is new.
        let mut jumps = Vec::new();
        for step in 0..200usize {
            let line = step.wrapping_mul(7919) % len;
            let visible = geometry.visible_lines(line as f64 * line_height, len);
            let start = Instant::now();
            cache.shape_visible(&document, &theme, visible, window.clone());
            jumps.push(start.elapsed());
        }

        let (line_median, line_p95) = (
            percentile(&mut by_line, 0.5),
            percentile(&mut by_line, 0.95),
        );
        let (jump_median, jump_p95) = (percentile(&mut jumps, 0.5), percentile(&mut jumps, 0.95));
        println!(
            "{len} lines; scrolling by one line: median {line_median:?}, p95 {line_p95:?}; \
             jumping: median {jump_median:?}, p95 {jump_p95:?}"
        );
        assert!(
            line_p95 < Duration::from_millis(4),
            "by line p95 {line_p95:?}"
        );
        assert!(
            jump_p95 < Duration::from_millis(16),
            "jumps p95 {jump_p95:?}"
        );
    }
}
