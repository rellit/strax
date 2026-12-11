//! The editor widget. It asks the document only for the visible lines, shapes
//! only those (and only their visible window) and keeps the shaped lines
//! between frames, so the size of the file does not matter.
//!
//! The widget never changes the text. Keys, typed text and clicks become
//! [`Action`]s that the application applies to the document. What it draws
//! besides the text comes from the application too: syntax colours
//! ([`Highlights`]), the invisible-characters mode and the search matches.

mod compare;
mod draw;
mod fold_marks;
mod geometry;
mod input;
mod line_layout;
mod map;
mod rows;
mod shaping;

use std::cell::{Cell, RefCell};
use std::ops::Range;
use std::rc::Rc;
use std::time::{Duration, Instant};

use iced::advanced::input_method::{self, InputMethod};
use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::widget::{Tree, Widget, tree};
use iced::advanced::{Clipboard, Shell};
use iced::{Element, Event, Length, Rectangle, Shadow, Size, Theme, keyboard, mouse, window};

use strax_app::highlights::Highlights;
use strax_app::keymap::Action;
use strax_core::{Document, Invisibles, LineChange, Matcher, Selections};

use crate::key_event;
use crate::measure::FrameProbe;
use crate::theme::EditorTheme;

pub use self::compare::CompareMarks;
use self::geometry::Geometry;
pub use self::geometry::ViewState;
use self::input::{Drag, Hover};
use self::line_layout::{LineLayout, Rows, WrapCache};
pub use self::map::DocumentMap;
use self::shaping::{Cache, DocumentRevision};

/// How long the caret is shown, then hidden, while it blinks.
const BLINK_INTERVAL: Duration = Duration::from_millis(530);
/// After this long without typing or moving, the caret stops blinking and
/// stays (as in GTK), so an idle window draws nothing.
const BLINK_TIMEOUT: Duration = Duration::from_secs(10);

/// What the editor reports to the application.
#[derive(Debug, Clone)]
pub enum EditorEvent {
    /// A key, typed text or a click asks for this.
    Action(Action),
    /// The frame the probe was armed for has been presented.
    Presented,
    /// Other lines are on screen now (scrolling, resizing, zooming, the
    /// cursor moved out of view): the lines to highlight.
    VisibleLines(Range<usize>),
}

/// The search matches to highlight in the visible lines.
#[derive(Debug, Clone, Copy)]
pub struct FindMarks<'a> {
    /// The compiled query of the search bar.
    pub matcher: &'a Matcher,
    /// Changes with every new query; matches found for another one are
    /// dropped.
    pub generation: u64,
}

/// Words offered to complete the word at the primary cursor, drawn in a
/// list below it (GOAL.md, M26).
#[derive(Debug, Clone, Copy)]
pub struct CompletionMarks<'a> {
    pub words: &'a [String],
    pub selected: usize,
    /// How many characters before the cursor the words complete; the list
    /// starts where the word does.
    pub prefix_len: usize,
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
    highlights: Option<&'a Highlights>,
    invisibles: Invisibles,
    /// `show_line_endings`: LF, CRLF or CR after every line.
    line_endings: bool,
    find: Option<FindMarks<'a>>,
    /// Remote mode: the caret does not blink and nothing animates.
    remote: bool,
    /// Under the character tooltip; empty when the chrome draws none.
    shadow: Shadow,
    /// Room at the top that the cursor line keeps clear of (the search bar).
    top_inset: f32,
    /// One side of a comparison: rows with placeholders and marks.
    compare: Option<CompareMarks<'a>>,
    /// Keys go to this editor; false for the other side of a comparison,
    /// which takes clicks only.
    focused: bool,
    /// Lines changed since the last commit, marked beside the line numbers.
    line_changes: &'a [LineChange],
    completion: Option<CompletionMarks<'a>>,
    /// Long lines wrap at the width of the editor (GOAL.md, M27); never in
    /// a comparison.
    wrap: bool,
    /// The view scrolls to the cursor when the document changes; false
    /// for the side of a second view without the keyboard (M29).
    follows: bool,
    /// Draws the parked cursors of the document instead of the live ones:
    /// the side without the keyboard of a second view of it (M29).
    parked: bool,
}

impl<'a> Editor<'a> {
    /// An editor for `document` (none while it loads) showing `notice` at the
    /// bottom, scrolled as `view` says.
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
            highlights: None,
            invisibles: Invisibles::None,
            line_endings: false,
            find: None,
            remote: false,
            shadow: Shadow::default(),
            top_inset: 0.0,
            compare: None,
            focused: true,
            line_changes: &[],
            completion: None,
            wrap: false,
            follows: true,
            parked: false,
        }
    }

    /// Whether keys and clicks reach the editor.
    pub fn interactive(mut self, interactive: bool) -> Self {
        self.interactive = interactive;
        self
    }

    /// Reports the first frame with text to `probe`.
    pub fn probe(mut self, probe: &'a FrameProbe) -> Self {
        self.probe = Some(probe);
        self
    }

    /// Syntax colours. Spans of an older text revision are mapped onto the
    /// current text (see [`strax_app::highlights`]).
    pub fn highlights(mut self, highlights: Option<&'a Highlights>) -> Self {
        self.highlights = highlights;
        self
    }

    /// Which spaces, tabs and line endings are drawn as symbols. Control and
    /// invisible Unicode characters are boxes in every mode.
    pub fn invisibles(mut self, invisibles: Invisibles) -> Self {
        self.invisibles = invisibles;
        self
    }

    /// Draws LF, CRLF or CR at the end of every line, whatever
    /// [`Editor::invisibles`] shows (`show_line_endings`).
    pub fn line_endings(mut self, line_endings: bool) -> Self {
        self.line_endings = line_endings;
        self
    }

    /// Search matches to highlight; the one the primary selection covers is
    /// the current match.
    pub fn find(mut self, find: Option<FindMarks<'a>>) -> Self {
        self.find = find;
        self
    }

    /// Remote mode: no blinking caret.
    pub fn remote(mut self, remote: bool) -> Self {
        self.remote = remote;
        self
    }

    /// The shadow under the character tooltip, as the chrome's popups have
    /// it (none in the remote mode or with the software renderer).
    pub fn shadow(mut self, shadow: Shadow) -> Self {
        self.shadow = shadow;
        self
    }

    /// Pixels at the top the cursor line is kept out of, for a bar floating
    /// over the text. Opening or closing it keeps the text in place.
    pub fn top_inset(mut self, inset: f32) -> Self {
        self.top_inset = inset;
        self
    }

    /// Shows the document as one side of a comparison.
    pub fn compare(mut self, marks: CompareMarks<'a>) -> Self {
        self.compare = Some(marks);
        self
    }

    /// Lines changed since the last commit (Git), in ascending order; they
    /// get marks beside the line numbers. Not drawn in a comparison.
    pub fn line_changes(mut self, changes: &'a [LineChange]) -> Self {
        self.line_changes = changes;
        self
    }

    /// Whether keys reach this editor and its caret shows. An editor
    /// without the focus still takes clicks; the application then moves the
    /// focus to it.
    pub fn focused(mut self, focused: bool) -> Self {
        self.focused = focused;
        self
    }

    /// Whether long lines wrap at the width of the editor.
    pub fn wrap(mut self, wrap: bool) -> Self {
        self.wrap = wrap;
        self
    }

    /// Whether the view scrolls to the cursor when the document changes;
    /// the side of a second view without the keyboard stays where it is.
    pub fn follows(mut self, follows: bool) -> Self {
        self.follows = follows;
        self
    }

    /// Shows the parked cursors of the document (see
    /// [`Document::parked_selections`]) instead of the live ones.
    pub fn parked(mut self, parked: bool) -> Self {
        self.parked = parked;
        self
    }

    /// The cursors this editor shows: the parked ones on the side of a
    /// second view without the keyboard, else the live ones.
    fn shown_selections<'d>(&self, document: &'d Document) -> &'d Selections {
        match document.parked_selections() {
            Some(parked) if self.parked => parked,
            _ => document.selections(),
        }
    }

    /// Words to complete the word at the cursor, in a list below it.
    pub fn completion(mut self, completion: Option<CompletionMarks<'a>>) -> Self {
        self.completion = completion;
        self
    }
}

/// Input state and shaped lines; lives in the widget tree between frames.
/// The scroll position belongs to the tab ([`ViewState`]).
struct State {
    modifiers: keyboard::Modifiers,
    drag: Option<Drag>,
    window_focused: bool,
    /// Text the input method is composing; drawn by iced at the cursor.
    preedit: Option<input_method::Preedit>,
    /// Ctrl+K waits for its second key.
    chord: Option<char>,
    /// Ctrl+wheel movement not yet turned into a zoom step (touchpads).
    zoom_wheel: f32,
    /// A character with a name under the mouse, for the tooltip.
    hover: Option<Hover>,
    /// The mouse is over the line numbers: the blocks that can fold show
    /// their marks.
    over_gutter: bool,
    blink: Blink,
    /// Filled while drawing, which only gets `&State`.
    cache: RefCell<Cache>,
    /// Where the rows of wrapped lines start.
    wraps: RefCell<WrapCache>,
    /// The lines folded away, for the document identity and revision.
    hidden: Memo<(u64, u64), Rc<[Range<usize>]>>,
    /// The visible lines that start a block, for the document identity,
    /// revision and visible lines (the marks while the mouse is over the
    /// line numbers).
    fold_starts: Memo<(u64, u64, Range<usize>), Rc<[usize]>>,
    /// Where in their rows the cursors were before moving by rows.
    row_goal: Option<rows::RowGoal>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            modifiers: keyboard::Modifiers::default(),
            drag: None,
            window_focused: true,
            preedit: None,
            chord: None,
            zoom_wheel: 0.0,
            hover: None,
            over_gutter: false,
            blink: Blink::default(),
            cache: RefCell::default(),
            wraps: RefCell::default(),
            hidden: Memo::default(),
            fold_starts: Memo::default(),
            row_goal: None,
        }
    }
}

/// When the caret last moved: it is shown from then on for an interval,
/// then blinks until [`BLINK_TIMEOUT`].
#[derive(Default)]
struct Blink {
    since: Cell<Option<Instant>>,
    /// The document state the caret last moved in.
    revision: Cell<Option<DocumentRevision>>,
}

/// A value worked out for a key and kept until it is asked for with
/// another key.
struct Memo<K, V>(RefCell<Option<(K, V)>>);

impl<K, V> Default for Memo<K, V> {
    fn default() -> Self {
        Self(RefCell::new(None))
    }
}

impl<K: PartialEq, V: Clone> Memo<K, V> {
    /// The value for `key`, from `work_out` when the key changed.
    fn get(&self, key: K, work_out: impl FnOnce(&K) -> V) -> V {
        let mut memo = self.0.borrow_mut();
        if let Some((_, value)) = memo.as_ref().filter(|(cached, _)| *cached == key) {
            return value.clone();
        }
        let value = work_out(&key);
        *memo = Some((key, value.clone()));
        value
    }
}

impl State {
    /// The lines folded away in `document` (GOAL.md, M28), worked out once
    /// per revision.
    /// The lines of `visible` that start a block, worked out once per
    /// revision and scroll position.
    fn fold_starts(&self, document: &Document, visible: Range<usize>) -> Rc<[usize]> {
        let key = (document.identity(), document.revision(), visible);
        self.fold_starts.get(key, |(_, _, visible)| {
            document.fold_starts(visible.clone()).into()
        })
    }

    fn hidden_lines(&self, document: &Document) -> Rc<[Range<usize>]> {
        let key = (document.identity(), document.revision());
        self.hidden.get(key, |_| document.hidden_lines().into())
    }

    fn geometry(
        &self,
        bounds: Rectangle,
        theme: &EditorTheme,
        document: &Document,
        inset: f32,
    ) -> Geometry {
        let mut cache = self.cache.borrow_mut();
        cache.prepare(theme);
        Geometry::new(bounds, theme, cache.char_width, document.len_lines(), inset)
    }
}

impl Editor<'_> {
    /// Reports when the first frame with text, or with the reason a file
    /// cannot be shown, has been presented.
    fn run_probe(&self, shell: &mut Shell<'_, EditorEvent>) {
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
    }

    /// Where things are for this frame, with the rows of a comparison.
    fn geometry(&self, state: &State, bounds: Rectangle, document: &Document) -> Geometry {
        let geometry = state
            .geometry(bounds, self.theme, document, self.top_inset)
            .with_gaps(self.compare.as_ref().map(CompareMarks::gaps));
        // The sides of a comparison stand line by line.
        if self.compare.is_some() {
            return geometry;
        }
        let hidden = state.hidden_lines(document);
        if !self.wrap && hidden.is_empty() {
            return geometry;
        }
        let width = self.wrap.then(|| geometry.wrap_width());
        let mut wraps = state.wraps.borrow_mut();
        let mut rows = Rows::new(document, &mut wraps, width, &hidden);
        let layout = LineLayout::new(self.view, &geometry, &mut rows, hidden.clone());
        geometry.with_layout(Some(layout))
    }

    /// Runs `f` with the rows of the lines as `geometry` lays them out.
    fn with_rows<R>(
        &self,
        state: &State,
        document: &Document,
        geometry: &Geometry,
        f: impl FnOnce(&mut Rows<'_>) -> R,
    ) -> R {
        let hidden = state.hidden_lines(document);
        let wraps = geometry.layout.as_ref().is_some_and(|layout| layout.wraps);
        let width = wraps.then(|| geometry.wrap_width());
        let mut cache = state.wraps.borrow_mut();
        f(&mut Rows::new(document, &mut cache, width, &hidden))
    }

    /// Before a frame: keeps the text in place across zoom steps and the
    /// search bar, follows the cursor after changes, runs the probe, keeps
    /// the caret blinking and places the input method.
    fn before_frame(
        &self,
        state: &State,
        document: &Document,
        geometry: &Geometry,
        now: Instant,
        shell: &mut Shell<'_, EditorEvent>,
    ) {
        let view = self.view;
        let laid_out;
        let geometry = if geometry.layout.is_some() {
            self.follow_layout(state, document, geometry);
            // The layout of this frame, after scrolling.
            laid_out = self.geometry(state, geometry.bounds, document);
            &laid_out
        } else {
            // A bar opened over the cursor line scrolls the text (DESIGN.md).
            let inset_changed = view.follow_inset(geometry);
            let zoomed = view.follow_zoom(document, geometry);
            let changed = view.take_revision(document) && self.follows;
            if changed || inset_changed {
                view.reveal_cursor(document, geometry, self.theme);
                view.clamp(document, geometry);
            } else if zoomed {
                view.clamp(document, geometry);
            }
            geometry
        };
        self.publish_visible(document, geometry, shell);
        self.run_probe(shell);
        self.schedule_blink(state, document, now, shell);
        if let Some(hover) = &state.hover
            && !hover.shown(now)
        {
            shell.request_redraw_at(hover.due());
        }
        if state.window_focused && self.interactive && self.focused {
            shell.request_input_method(&InputMethod::Enabled {
                cursor: view.caret_rectangle(document, geometry),
                purpose: input_method::Purpose::Normal,
                preedit: state.preedit.as_ref().map(input_method::Preedit::as_ref),
            });
        }
    }

    /// `before_frame` with wrapped or folded lines: the bar at the top
    /// scrolls by rows, a zoom step keeps the top line, and changes show
    /// the cursor.
    fn follow_layout(&self, state: &State, document: &Document, geometry: &Geometry) {
        let view = self.view;
        let wraps = geometry.layout.as_ref().is_some_and(|layout| layout.wraps);
        let shift = view.inset_shift(geometry);
        if let Some(shift) = shift {
            self.with_rows(state, document, geometry, |rows| {
                view.scroll_rows(shift, rows);
            });
        }
        view.note_drawn(geometry);
        let changed = view.take_revision(document) && self.follows;
        if changed || shift.is_some() {
            self.with_rows(state, document, geometry, |rows| {
                view.reveal_row(document, geometry, rows);
            });
            if !wraps {
                view.reveal_x(document, geometry, self.theme);
            }
        }
        view.clamp_rows(document, wraps);
        if !wraps {
            view.clamp_x(document, geometry, view.y(geometry.line_height));
        }
    }

    /// Tells the application when other lines are on screen.
    fn publish_visible(
        &self,
        document: &Document,
        geometry: &Geometry,
        shell: &mut Shell<'_, EditorEvent>,
    ) {
        let scroll_y = self.view.y(geometry.line_height);
        let visible = geometry.visible_lines(scroll_y, document.len_lines());
        if self.view.note_visible(&visible) {
            shell.publish(EditorEvent::VisibleLines(visible));
        }
    }

    /// Whether the caret blinks now: the theme wants it, no remote session,
    /// and the user is looking at this editor.
    fn blinking(&self, state: &State) -> bool {
        self.theme.cursor_blink
            && !self.remote
            && state.window_focused
            && self.interactive
            && self.focused
    }

    /// Restarts blinking when the caret moved and asks for the frame that
    /// shows or hides it next.
    fn schedule_blink(
        &self,
        state: &State,
        document: &Document,
        now: Instant,
        shell: &mut Shell<'_, EditorEvent>,
    ) {
        let blink = &state.blink;
        let revision = Some((document.identity(), document.revision()));
        if blink.revision.replace(revision) != revision || blink.since.get().is_none() {
            blink.since.set(Some(now));
        }
        if !self.blinking(state) {
            return;
        }
        let since = blink.since.get().unwrap_or(now);
        let elapsed = now.saturating_duration_since(since);
        if elapsed >= BLINK_TIMEOUT {
            return;
        }
        let phases = elapsed.as_millis() / BLINK_INTERVAL.as_millis() + 1;
        let next = since + BLINK_INTERVAL * u32::try_from(phases).unwrap_or(u32::MAX);
        shell.request_redraw_at(next);
    }

    /// Whether the caret is drawn in the frame at `now`; never in the side
    /// of a comparison without the focus.
    fn caret_visible(&self, state: &State, now: Instant) -> bool {
        if !self.focused {
            return false;
        }
        if !self.blinking(state) {
            return true;
        }
        let Some(since) = state.blink.since.get() else {
            return true;
        };
        let elapsed = now.saturating_duration_since(since);
        elapsed >= BLINK_TIMEOUT
            || (elapsed.as_millis() / BLINK_INTERVAL.as_millis()).is_multiple_of(2)
    }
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
            Event::Window(window::Event::Focused) => {
                state.window_focused = true;
                state.blink.since.set(None);
                shell.request_redraw();
            }
            Event::Window(window::Event::Unfocused) => {
                state.window_focused = false;
                shell.request_redraw();
            }
            _ => {}
        }
        let Some(document) = self.document else {
            if self.notice.is_some()
                && let Event::Window(window::Event::RedrawRequested(_)) = event
            {
                // The file cannot be shown; its reason is the first frame.
                self.run_probe(shell);
            }
            // Still loading or not shown: shortcuts work, typing does not.
            if self.interactive
                && let Some(action) = key_event::action(event, 1)
                && !matches!(action, Action::Edit(_))
            {
                input::act(shell, action);
            }
            return;
        };
        let geometry = self.geometry(state, layout.bounds(), document);
        if let Event::Window(window::Event::RedrawRequested(now)) = event {
            self.before_frame(state, document, &geometry, *now, shell);
            return;
        }
        let keys = matches!(event, Event::Keyboard(_) | Event::InputMethod(_));
        if !self.interactive || (keys && !self.focused) {
            return;
        }
        let Some((dx, dy)) = self.input(state, event, cursor, document, &geometry, shell) else {
            return;
        };
        let view = self.view;
        let line_height = geometry.line_height;
        let (old_x, old_y) = (view.scroll_x(), view.y(line_height));
        if let Some(layout) = &geometry.layout {
            let wraps = layout.wraps;
            self.with_rows(state, document, &geometry, |rows| {
                view.scroll_rows(dy / f64::from(line_height), rows);
            });
            if !wraps {
                view.set_scroll_x(old_x + dx as f32);
                view.clamp_x(document, &geometry, view.y(line_height));
            }
            view.clamp_rows(document, wraps);
        } else {
            view.set_scroll_x(old_x + dx as f32);
            view.set_y(old_y + dy, line_height);
            view.clamp(document, &geometry);
        }
        if (view.scroll_x(), view.y(line_height)) != (old_x, old_y) {
            shell.request_redraw();
            let geometry = self.geometry(state, layout.bounds(), document);
            self.publish_visible(document, &geometry, shell);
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
        self.draw_editor(state, renderer, layout.bounds());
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

impl<'a> From<Editor<'a>> for Element<'a, EditorEvent, Theme, iced::Renderer> {
    fn from(editor: Editor<'a>) -> Self {
        Element::new(editor)
    }
}

#[cfg(test)]
mod tests;
