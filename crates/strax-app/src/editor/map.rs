//! The document map (GOAL.md, M30; docs/DESIGN.md, "Dokumentkarte"): the
//! file drawn small at the right edge of the text, a bar per word in the
//! colour of its syntax, the part the editor shows marked. A click scrolls
//! there, dragging moves the marked part, the wheel scrolls the text. Only
//! the lines that fit the map are read; their colours come from the spans
//! the syntax thread sends for them (the map reports its lines).

use std::collections::HashMap;
use std::ops::Range;

use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::widget::{Tree, Widget, tree};
use iced::advanced::{Clipboard, Shell};
use iced::{Color, Element, Event, Length, Rectangle, Size, Theme, mouse, window};

use strax_app::document_map::MapScroll;
use strax_app::highlights::Highlights;
use strax_app::tabs::TabId;
use strax_core::{Document, Highlight, HighlightSpan};

use super::ViewState;
use super::draw::fill;
use crate::theme::{EditorTheme, color};

/// The width of the map in logical pixels.
pub const MAP_WIDTH: f32 = 100.0;
/// The height of a line in the map, and of its bars.
const LINE_HEIGHT: f32 = 3.0;
const BAR_HEIGHT: f32 = 2.0;
/// The width of a character cell.
const CELL_WIDTH: f32 = 1.0;
const PADDING_X: f32 = 8.0;
/// How strongly the bars show: the map is a picture of the text's shape,
/// not something to read.
const BAR_ALPHA: f32 = 0.55;
/// The marked part, normally and while hovered or dragged.
const MARK_ALPHA: f32 = 0.07;
const MARK_ALPHA_ACTIVE: f32 = 0.13;
/// Lines a wheel step scrolls, as in the editor.
const WHEEL_LINES: f32 = 3.0;

/// The document map of one document and the view of the editor beside it.
pub struct DocumentMap<'a, Message> {
    tab: TabId,
    document: &'a Document,
    view: &'a ViewState,
    highlights: Option<&'a Highlights>,
    theme: &'a EditorTheme,
    on_lines: Box<dyn Fn(TabId, Range<usize>) -> Message + 'a>,
}

impl<'a, Message> DocumentMap<'a, Message> {
    /// A map of `document`, the text of tab `tab`, that scrolls `view`;
    /// `on_lines` reports the lines it shows whenever they change, so they
    /// get colours.
    pub fn new(
        tab: TabId,
        document: &'a Document,
        view: &'a ViewState,
        theme: &'a EditorTheme,
        on_lines: impl Fn(TabId, Range<usize>) -> Message + 'a,
    ) -> Self {
        Self {
            tab,
            document,
            view,
            highlights: None,
            theme,
            on_lines: Box::new(on_lines),
        }
    }

    /// The syntax spans of the document, as the editor has them.
    pub fn highlights(mut self, highlights: Option<&'a Highlights>) -> Self {
        self.highlights = highlights;
        self
    }

    fn scroll(&self, bounds: Rectangle) -> MapScroll {
        MapScroll {
            len_lines: self.document.len_lines(),
            map_lines: (bounds.height / LINE_HEIGHT).floor().max(1.0) as usize,
            top: self.view.top_row(),
            visible: self.view.visible_lines().len(),
        }
    }

    /// The marked part in pixels from the top of the map.
    fn mark(&self, scroll: &MapScroll) -> (f32, f32) {
        let top = scroll.slider_top() as f32 * LINE_HEIGHT;
        let height = scroll.visible.clamp(1, scroll.map_lines) as f32 * LINE_HEIGHT;
        (top, height)
    }

    /// Scrolls the editor so the marked part starts `top` pixels below the
    /// top of the map.
    fn scroll_to(&self, bounds: Rectangle, top: f32) {
        let scroll = self.scroll(bounds);
        let line = scroll.top_for_slider(f64::from(top / LINE_HEIGHT));
        self.view.scroll_to_row(line);
    }

    fn draw_lines(&self, renderer: &mut iced::Renderer, bounds: Rectangle, scroll: &MapScroll) {
        let document = self.document;
        let columns = ((bounds.width - 2.0 * PADDING_X) / CELL_WIDTH).max(0.0) as usize;
        let first = scroll.first_line();
        let mut styles: HashMap<Highlight, Color> = HashMap::new();
        for index in scroll.lines() {
            let y = bounds.y + ((index as f64 - first) as f32) * LINE_HEIGHT;
            if y < bounds.y || y + BAR_HEIGHT > bounds.y + bounds.height {
                continue;
            }
            // Every character takes at least one column: the rest of a long
            // line would not be drawn, so it is not read either.
            let text = document.line_start(index, columns);
            let spans = self.highlights.map(|highlights| {
                highlights.spans_for(index, &text, document.text_revision(), document.len_lines())
            });
            let spans = spans.as_deref().unwrap_or_default();
            for bar in bars(&text, spans, document.tab_width(), columns) {
                let ink = match bar.highlight {
                    None => self.theme.foreground,
                    Some(highlight) => *styles.entry(highlight).or_insert_with(|| {
                        color(self.theme.source.syntax_style(highlight.name()).color)
                    }),
                };
                let area = Rectangle {
                    x: bounds.x + PADDING_X + bar.start as f32 * CELL_WIDTH,
                    y,
                    width: (bar.end - bar.start) as f32 * CELL_WIDTH,
                    height: BAR_HEIGHT,
                };
                fill(
                    renderer,
                    area,
                    Color {
                        a: BAR_ALPHA,
                        ..ink
                    },
                );
            }
        }
    }
}

/// A run of characters of one colour, in cell columns.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Bar {
    start: usize,
    end: usize,
    highlight: Option<Highlight>,
}

/// The bars of a line: words split at spaces and where the colour
/// changes, tabs expanded, cut at `columns`.
fn bars(text: &str, spans: &[HighlightSpan], tab_width: usize, columns: usize) -> Vec<Bar> {
    let mut bars: Vec<Bar> = Vec::new();
    let mut column = 0;
    let mut spans = spans.iter().peekable();
    for (index, char) in text.chars().enumerate() {
        if column >= columns {
            break;
        }
        if char == '\t' {
            column += tab_width.max(1) - column % tab_width.max(1);
            continue;
        }
        if char.is_whitespace() {
            column += 1;
            continue;
        }
        while spans.next_if(|span| span.end <= index).is_some() {}
        let highlight = spans
            .peek()
            .filter(|span| span.start <= index)
            .map(|span| span.highlight);
        match bars.last_mut() {
            Some(bar) if bar.end == column && bar.highlight == highlight => bar.end += 1,
            _ => bars.push(Bar {
                start: column,
                end: column + 1,
                highlight,
            }),
        }
        column += 1;
    }
    bars
}

/// What the map remembers between frames.
#[derive(Debug, Default)]
struct State {
    /// While dragging: where the mouse grabbed the marked part, in pixels
    /// below its top.
    grab: Option<f32>,
    hovered: bool,
    /// The tab and lines last reported.
    reported: Option<(TabId, Range<usize>)>,
}

impl<Message> Widget<Message, Theme, iced::Renderer> for DocumentMap<'_, Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fixed(MAP_WIDTH), Length::Fill)
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        _renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        layout::Node::new(limits.width(MAP_WIDTH).max())
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _renderer: &iced::Renderer,
        _clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        _viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_mut::<State>();
        let bounds = layout.bounds();
        match event {
            Event::Window(window::Event::RedrawRequested(_)) => {
                let shown = (self.tab, self.scroll(bounds).lines());
                if state.reported.as_ref() != Some(&shown) {
                    state.reported = Some(shown.clone());
                    shell.publish((self.on_lines)(shown.0, shown.1));
                }
            }
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                let Some(position) = cursor.position_over(bounds) else {
                    return;
                };
                let y = position.y - bounds.y;
                let (top, height) = self.mark(&self.scroll(bounds));
                let grab = if (top..top + height).contains(&y) {
                    y - top
                } else {
                    height / 2.0
                };
                state.grab = Some(grab);
                self.scroll_to(bounds, y - grab);
                shell.capture_event();
                shell.request_redraw();
            }
            Event::Mouse(mouse::Event::CursorMoved { position }) => {
                let hovered = cursor.is_over(bounds);
                if hovered != state.hovered {
                    state.hovered = hovered;
                    shell.request_redraw();
                }
                if let Some(grab) = state.grab {
                    self.scroll_to(bounds, position.y - bounds.y - grab);
                    shell.capture_event();
                    shell.request_redraw();
                }
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                if state.grab.take().is_some() {
                    shell.request_redraw();
                }
            }
            Event::Mouse(mouse::Event::WheelScrolled { delta }) if cursor.is_over(bounds) => {
                let lines = match delta {
                    mouse::ScrollDelta::Lines { y, .. } => -y * WHEEL_LINES,
                    mouse::ScrollDelta::Pixels { y, .. } => -y / self.theme.line_height,
                };
                let top = self.scroll(bounds).scrolled_by(f64::from(lines));
                self.view.scroll_to_row(top);
                shell.capture_event();
                shell.request_redraw();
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
        fill(renderer, bounds, self.theme.background);
        let scroll = self.scroll(bounds);
        let (top, height) = self.mark(&scroll);
        let alpha = if state.hovered || state.grab.is_some() {
            MARK_ALPHA_ACTIVE
        } else {
            MARK_ALPHA
        };
        let mark = Rectangle {
            x: bounds.x,
            y: bounds.y + top,
            width: bounds.width,
            height,
        };
        if let Some(mark) = mark.intersection(&bounds) {
            let ink = Color {
                a: alpha,
                ..self.theme.foreground
            };
            fill(renderer, mark, ink);
        }
        self.draw_lines(renderer, bounds, &scroll);
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        _layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _viewport: &Rectangle,
        _renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        let state = tree.state.downcast_ref::<State>();
        if state.grab.is_some() {
            mouse::Interaction::Grabbing
        } else {
            mouse::Interaction::None
        }
    }
}

impl<'a, Message: 'a> From<DocumentMap<'a, Message>>
    for Element<'a, Message, Theme, iced::Renderer>
{
    fn from(map: DocumentMap<'a, Message>) -> Self {
        Element::new(map)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn span(start: usize, end: usize, highlight: Highlight) -> HighlightSpan {
        HighlightSpan {
            start,
            end,
            highlight,
        }
    }

    #[test]
    fn words_become_bars_split_at_spaces() {
        let found = bars("ab  cd", &[], 4, 80);
        let columns: Vec<(usize, usize)> = found.iter().map(|bar| (bar.start, bar.end)).collect();
        assert_eq!(columns, [(0, 2), (4, 6)]);
    }

    #[test]
    fn a_bar_ends_where_the_colour_changes() {
        let spans = [span(0, 2, Highlight::Keyword)];
        let found = bars("fnx", &spans, 4, 80);
        let kinds: Vec<Option<Highlight>> = found.iter().map(|bar| bar.highlight).collect();
        assert_eq!(kinds, [Some(Highlight::Keyword), None]);
        assert_eq!((found[1].start, found[1].end), (2, 3));
    }

    #[test]
    fn tabs_reach_the_next_tab_stop() {
        let found = bars("\tx", &[], 4, 80);
        assert_eq!((found[0].start, found[0].end), (4, 5));
    }

    #[test]
    fn a_long_line_is_cut_at_the_width_of_the_map() {
        let found = bars(&"x".repeat(500), &[], 4, 84);
        assert_eq!((found[0].start, found[0].end), (0, 84));
    }
}
