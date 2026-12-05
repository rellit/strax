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

use strax_app::extension_thread::ViewKey;
use strax_app::keymap::Action;
use strax_app::view_lines::{self, ViewLines, WHEEL_LINES};
use strax_core::Command;
use strax_core::extension::{Role, ViewLine};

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

/// What the view reports.
#[derive(Debug, Clone)]
pub enum ViewEvent {
    /// The area holds this many rows now.
    Rows(u32),
    /// Show the view from this line on.
    Top(u64),
    /// A key of the application, such as Ctrl+S or Ctrl+Tab.
    Action(Action),
}

/// See the module documentation.
pub struct ExtensionView<'a> {
    key: ViewKey,
    lines: &'a ViewLines,
    theme: &'a EditorTheme,
    interactive: bool,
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
        }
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
}

impl State {
    fn follow(&mut self, key: ViewKey) {
        if self.key != key {
            self.key = key;
            self.reported = None;
            self.wheel = 0.0;
            self.grab = None;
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
    /// The keys that move the cursor in the text move the view; other
    /// keys of the application go on unless they would edit.
    fn key(&self, event: &Event, shell: &mut Shell<'_, ViewEvent>) {
        let page = self.lines.rows().saturating_sub(1).max(1) as usize;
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
                let Some(point) = cursor.position().filter(|point| area.on_bar(*point)) else {
                    return;
                };
                let Some((_, thumb)) = area.bar(self.lines) else {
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
                }
            }
            mouse::Event::ButtonReleased(mouse::Button::Left) if state.grab.is_some() => {
                state.grab = None;
                shell.request_redraw();
                shell.capture_event();
            }
            _ => {}
        }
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
