//! The comparison view (docs/DESIGN.md, "Vergleichsansicht"): a header with
//! the names of both sides, the state of the comparison and its controls;
//! both sides as editors that scroll together; a strip between them whose
//! arrows take a difference over; and the overview bar at the right edge.

use std::cell::Cell;

use iced::font::Weight;
use iced::widget::canvas::{self, Cache, Frame, Geometry, LineCap, Path, Stroke};
use iced::widget::{Row, Space, button, column, container, row, text};
use iced::{Alignment as Align, Color, Element, Length, Point, Rectangle, Renderer, Size, Theme};
use iced::{mouse, window};

use strax_app::compare::{Alignment, HunkKind, Side};
use strax_app::icons::Icon;
use strax_app::locale::{tr, trf};
use strax_core::Whitespace;

use super::compare::{CompareEvent, Comparison};
use super::look::{self, Look};
use super::workspace::{Content, Tab, Window};
use super::{App, WindowEvent};
use crate::editor::{CompareMarks, Editor, ViewState};
use crate::icon::icon;
use crate::search_bar::SearchBar;
use crate::theme::{EditorTheme, color};

/// The strip between both sides with the arrows.
const STRIP_WIDTH: f32 = 44.0;
/// The overview bar at the right edge.
const OVERVIEW_WIDTH: f32 = 16.0;
/// The header above both sides.
pub(super) const HEADER_HEIGHT: f32 = 44.0;
/// Smallest height of a difference in the overview bar.
const OVERVIEW_MARK: f32 = 3.0;

impl App {
    /// A comparison tab: header, both sides, strip and overview bar.
    pub(super) fn compare_view<'a>(
        &'a self,
        id: window::Id,
        window: &'a Window,
        comparison: &'a Comparison,
        interactive: bool,
        look: Look,
    ) -> Element<'a, WindowEvent> {
        let search = self.searches.get(&id);
        let current = self.rows_current(comparison);
        let strip = canvas::Canvas::new(Strip {
            alignment: &comparison.alignment,
            view: &comparison.views[0],
            theme: &self.theme,
            look,
            enabled: interactive && current,
        })
        .width(STRIP_WIDTH)
        .height(Length::Fill);
        let overview = canvas::Canvas::new(Overview {
            alignment: &comparison.alignment,
            view: &comparison.views[0],
            theme: &self.theme,
            look,
        })
        .width(OVERVIEW_WIDTH)
        .height(Length::Fill);
        let sides = row![
            self.side_editor(window, comparison, Side::Left, interactive, look, search),
            Element::from(strip).map(WindowEvent::Compare),
            self.side_editor(window, comparison, Side::Right, interactive, look, search),
            Element::from(overview).map(WindowEvent::Compare),
        ]
        .height(Length::Fill);
        let line = container(Space::new())
            .width(Length::Fill)
            .height(1)
            .style(move |_| look.fill(look.border));
        column![self.compare_header(comparison, look), line, sides].into()
    }

    fn side_editor<'a>(
        &'a self,
        window: &'a Window,
        comparison: &'a Comparison,
        side: Side,
        interactive: bool,
        look: Look,
        search: Option<&'a SearchBar>,
    ) -> Element<'a, WindowEvent> {
        let tab = self.side_tab(comparison, side);
        let notice = tab.and_then(|tab| match &tab.content {
            Content::Unavailable(reason) => Some(reason.reason.as_str()),
            _ => tab.notice.as_deref(),
        });
        let focused = comparison.focus == side;
        let mut editor = Editor::new(
            tab.and_then(Tab::document),
            &comparison.views[side.index()],
            notice,
            &self.theme,
        )
        .interactive(interactive)
        .invisibles(self.invisibles())
        .line_endings(self.settings.show_line_endings)
        .remote(self.remote())
        .shadow(look.popup_shadow())
        .highlights(tab.and_then(|tab| tab.syntax.highlights.as_ref()))
        .focused(focused && window.folder_view.focus != super::folder_view::Focus::Terminal);
        if focused {
            editor = editor.find(search.and_then(SearchBar::find_marks));
        }
        let documents =
            Side::BOTH.map(|side| self.side_tab(comparison, side).and_then(Tab::document));
        if let [Some(left), Some(right)] = documents {
            editor = editor.compare(CompareMarks {
                side,
                alignment: &comparison.alignment,
                inline: &comparison.inline,
                documents: [left, right],
                options: comparison.options,
            });
        }
        // The window's probe tells when the first frame is there, the
        // comparison's when the first frame with differences is.
        match side {
            Side::Left => editor = editor.probe(&window.probe),
            Side::Right if comparison.compared() => editor = editor.probe(&comparison.probe),
            Side::Right => {}
        }
        Element::from(editor)
            .map(move |event| WindowEvent::Compare(CompareEvent::Editor(side, event)))
    }

    /// Names of both sides; the state and the notice on the left, the
    /// controls on the right.
    fn compare_header<'a>(
        &'a self,
        comparison: &'a Comparison,
        look: Look,
    ) -> Element<'a, WindowEvent> {
        let title = |side: Side| {
            let dirty = self.side_tab(comparison, side).is_some_and(Tab::is_dirty);
            let name = &comparison.titles[side.index()];
            let label = if dirty {
                format!("{name} ●")
            } else {
                name.clone()
            };
            let weight = if comparison.focus == side {
                Weight::Semibold
            } else {
                Weight::Normal
            };
            text(label)
                .font(look.weight(weight))
                .size(look::TEXT_UI)
                .color(look.text)
                .wrapping(text::Wrapping::None)
        };
        let mut state = Row::new().spacing(12).align_y(Align::Center);
        state = state.push(
            text(status(comparison))
                .font(look.font)
                .size(look::TEXT_STATUS)
                .color(look.text_muted)
                .wrapping(text::Wrapping::None),
        );
        if let Some(notice) = &comparison.notice {
            state = state.push(
                text(notice.clone())
                    .font(look.font)
                    .size(look::TEXT_STATUS)
                    .color(look.warning)
                    .wrapping(text::Wrapping::None),
            );
        }
        let left = row![
            container(title(Side::Left)).width(Length::Fill).clip(true),
            state,
        ]
        .spacing(12)
        .align_y(Align::Center);
        let options = comparison.options;
        let controls = row![
            icon_button(
                Icon::ChevronUp,
                CompareEvent::Next { backward: true },
                false,
                look
            ),
            icon_button(
                Icon::ChevronDown,
                CompareEvent::Next { backward: false },
                false,
                look
            ),
            Space::new().width(8),
            toggle(
                Icon::Case,
                tr("Ignore case"),
                CompareEvent::IgnoreCase(!options.ignore_case),
                options.ignore_case,
                look,
            ),
            toggle(
                Icon::Whitespace,
                whitespace_label(options.whitespace),
                CompareEvent::Whitespace(next_whitespace(options.whitespace)),
                options.whitespace != Whitespace::Significant,
                look,
            ),
        ]
        .spacing(2)
        .align_y(Align::Center);
        let right = row![
            container(title(Side::Right)).width(Length::Fill).clip(true),
            controls,
        ]
        .spacing(12)
        .align_y(Align::Center);
        let header = row![
            container(left).width(Length::Fill).padding([0, 16]),
            Space::new().width(STRIP_WIDTH),
            container(right).width(Length::Fill).padding([0, 8]),
            Space::new().width(OVERVIEW_WIDTH),
        ]
        .align_y(Align::Center);
        container(header)
            .width(Length::Fill)
            .height(HEADER_HEIGHT)
            .align_y(Align::Center)
            .style(move |_| look.fill(look.chrome))
            .into()
    }
}

/// "Comparing …", "No differences in the text", "3 differences".
fn status(comparison: &Comparison) -> String {
    if !comparison.compared() {
        return tr("Comparing …").into();
    }
    let alignment = &comparison.alignment;
    let coarse = if alignment.exact { "" } else { tr(" (coarse)") };
    match alignment.hunks.len() {
        0 => tr("No differences in the text").into(),
        1 => trf("1 difference{}", &[&coarse]),
        count => trf("{} differences{}", &[&count, &coarse]),
    }
}

/// The next whitespace setting of the cycling button.
fn next_whitespace(whitespace: Whitespace) -> Whitespace {
    match whitespace {
        Whitespace::Significant => Whitespace::IgnoreTrailing,
        Whitespace::IgnoreTrailing => Whitespace::IgnoreAll,
        Whitespace::IgnoreAll => Whitespace::Significant,
    }
}

fn whitespace_label(whitespace: Whitespace) -> &'static str {
    match whitespace {
        Whitespace::Significant => tr("Whitespace counts"),
        Whitespace::IgnoreTrailing => tr("Ignore whitespace at line ends"),
        Whitespace::IgnoreAll => tr("Ignore all whitespace"),
    }
}

fn icon_button<'a>(
    glyph: Icon,
    event: CompareEvent,
    on: bool,
    look: Look,
) -> Element<'a, WindowEvent> {
    button(icon(glyph, 18.0, look.text))
        .padding(7)
        .on_press(WindowEvent::Compare(event))
        .style(move |_, status| look.flat_button(status, 8.0, on, false))
        .into()
}

fn toggle<'a>(
    glyph: Icon,
    label: &'a str,
    event: CompareEvent,
    on: bool,
    look: Look,
) -> Element<'a, WindowEvent> {
    let color = if on { look.accent_strong } else { look.text };
    let content = row![
        icon(glyph, 18.0, color),
        text(label)
            .font(look.font)
            .size(look::TEXT_STATUS)
            .color(color)
            .wrapping(text::Wrapping::None),
    ]
    .spacing(6)
    .align_y(Align::Center);
    button(content)
        .padding([6, 10])
        .on_press(WindowEvent::Compare(event))
        .style(move |_, status| look.flat_button(status, 8.0, on, false))
        .into()
}

/// The rows on screen: the first (with a fraction) and how many fit.
fn shown_rows(view: &ViewState, theme: &EditorTheme, height: f32) -> (f64, f64) {
    let top = view.top_row() - f64::from(theme.padding_top / theme.line_height);
    (top, f64::from(height / theme.line_height))
}

/// The line colour of a kind of difference.
fn band_color(theme: &EditorTheme, kind: HunkKind) -> Color {
    let diff = &theme.source.diff;
    color(match kind {
        HunkKind::Inserted => diff.added_line,
        HunkKind::Deleted => diff.removed_line,
        HunkKind::Changed => diff.changed_line,
    })
}

/// The strip between both sides: the differences continue across it, and
/// at the first row of each one two arrows take it over to the right or
/// to the left.
struct Strip<'a> {
    alignment: &'a Alignment,
    view: &'a ViewState,
    theme: &'a EditorTheme,
    look: Look,
    /// Arrows work only while the rows belong to the texts as they are.
    enabled: bool,
}

/// An arrow of the strip: a hunk and its direction.
type Arrow = (usize, bool);

impl Strip<'_> {
    /// The y of a row's top, relative to the strip.
    fn row_y(&self, row: usize) -> f32 {
        let offset = (row as f64 - self.view.top_row()) * f64::from(self.theme.line_height);
        self.theme.padding_top + offset as f32
    }

    /// The hunks on screen.
    fn visible(&self, height: f32) -> std::ops::Range<usize> {
        let (top, count) = shown_rows(self.view, self.theme, height);
        let first = top.floor().max(0.0) as usize;
        let end = (top + count).ceil().max(0.0) as usize + 1;
        self.alignment.hunks_in(first..end)
    }

    /// The arrow under a point relative to the strip.
    fn arrow_at(&self, point: Point, width: f32, height: f32) -> Option<Arrow> {
        self.visible(height).find_map(|hunk| {
            let y = self.row_y(self.alignment.hunk_rows(hunk).start);
            (point.y >= y && point.y < y + self.theme.line_height)
                .then_some((hunk, point.x < width / 2.0))
        })
    }
}

impl canvas::Program<CompareEvent> for Strip<'_> {
    type State = Option<Arrow>;

    fn update(
        &self,
        hovered: &mut Option<Arrow>,
        event: &canvas::Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<canvas::Action<CompareEvent>> {
        let iced::Event::Mouse(event) = event else {
            return None;
        };
        let found = cursor
            .position_in(bounds)
            .filter(|_| self.enabled)
            .and_then(|point| self.arrow_at(point, bounds.width, bounds.height));
        match event {
            mouse::Event::ButtonPressed(mouse::Button::Left) => found.map(|(hunk, to_right)| {
                canvas::Action::publish(CompareEvent::Take { hunk, to_right }).and_capture()
            }),
            mouse::Event::CursorMoved { .. } | mouse::Event::CursorLeft if *hovered != found => {
                *hovered = found;
                Some(canvas::Action::request_redraw())
            }
            _ => None,
        }
    }

    fn draw(
        &self,
        hovered: &Option<Arrow>,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        frame.fill_rectangle(Point::ORIGIN, bounds.size(), self.theme.background);
        let line_height = self.theme.line_height;
        let arrow_color = if self.enabled {
            self.look.text
        } else {
            self.look.disabled()
        };
        for hunk in self.visible(bounds.height) {
            let rows = self.alignment.hunk_rows(hunk);
            let y = self.row_y(rows.start);
            let height = rows.len().max(1) as f32 * line_height;
            frame.fill_rectangle(
                Point::new(0.0, y),
                Size::new(bounds.width, height),
                band_color(self.theme, self.alignment.hunk_kind(hunk)),
            );
            for to_right in [true, false] {
                let x = if to_right { 0.0 } else { bounds.width / 2.0 };
                if *hovered == Some((hunk, to_right)) {
                    let area = Path::rounded_rectangle(
                        Point::new(x + 2.0, y + 2.0),
                        Size::new(bounds.width / 2.0 - 4.0, line_height - 4.0),
                        6.0.into(),
                    );
                    frame.fill(&area, self.look.tab_hover);
                }
                draw_arrow(
                    &mut frame,
                    x,
                    y,
                    bounds.width / 2.0,
                    line_height,
                    to_right,
                    arrow_color,
                );
            }
        }
        vec![frame.into_geometry()]
    }

    fn mouse_interaction(
        &self,
        hovered: &Option<Arrow>,
        _bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> mouse::Interaction {
        if hovered.is_some() {
            mouse::Interaction::Pointer
        } else {
            mouse::Interaction::default()
        }
    }
}

/// An arrow pointing right or left, centred in a cell of the strip.
fn draw_arrow(
    frame: &mut Frame,
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    to_right: bool,
    color: Color,
) {
    let center = Point::new(x + width / 2.0, y + height / 2.0);
    let half = 6.0;
    let direction = if to_right { 1.0 } else { -1.0 };
    let tip = Point::new(center.x + half * direction, center.y);
    let path = Path::new(|builder| {
        builder.move_to(Point::new(center.x - half * direction, center.y));
        builder.line_to(tip);
        builder.move_to(Point::new(tip.x - 4.0 * direction, center.y - 4.0));
        builder.line_to(tip);
        builder.line_to(Point::new(tip.x - 4.0 * direction, center.y + 4.0));
    });
    frame.stroke(
        &path,
        Stroke::default()
            .with_width(1.8)
            .with_color(color)
            .with_line_cap(LineCap::Round),
    );
}

/// The overview bar: every difference at its place in the whole
/// comparison, and the part on screen. A click or drag scrolls there.
struct Overview<'a> {
    alignment: &'a Alignment,
    view: &'a ViewState,
    theme: &'a EditorTheme,
    look: Look,
}

/// The marks are drawn once per comparison and size.
#[derive(Default)]
struct OverviewState {
    marks: Cache,
    key: Cell<Option<(u64, usize, Size)>>,
    dragging: bool,
}

impl Overview<'_> {
    /// The first row to show for a click at `y`, so that the row clicked
    /// lands in the middle.
    fn top_for(&self, y: f32, height: f32) -> f64 {
        let rows = self.alignment.rows().max(1) as f64;
        let row = f64::from(y / height.max(1.0)) * rows;
        let (_, shown) = shown_rows(self.view, self.theme, height);
        (row - shown / 2.0).max(0.0)
    }
}

impl canvas::Program<CompareEvent> for Overview<'_> {
    type State = OverviewState;

    fn update(
        &self,
        state: &mut OverviewState,
        event: &canvas::Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<canvas::Action<CompareEvent>> {
        let iced::Event::Mouse(event) = event else {
            return None;
        };
        match event {
            mouse::Event::ButtonPressed(mouse::Button::Left) => {
                let point = cursor.position_in(bounds)?;
                state.dragging = true;
                let top = self.top_for(point.y, bounds.height);
                Some(canvas::Action::publish(CompareEvent::ScrollTo(top)).and_capture())
            }
            mouse::Event::CursorMoved { position } if state.dragging => {
                let top = self.top_for(position.y - bounds.y, bounds.height);
                Some(canvas::Action::publish(CompareEvent::ScrollTo(top)))
            }
            mouse::Event::ButtonReleased(mouse::Button::Left) => {
                state.dragging = false;
                None
            }
            _ => None,
        }
    }

    fn draw(
        &self,
        state: &OverviewState,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let size = bounds.size();
        let rows = self.alignment.rows();
        let key = Some((self.alignment.generation, rows, size));
        if state.key.get() != key {
            state.marks.clear();
            state.key.set(key);
        }
        let scale = size.height / rows.max(1) as f32;
        let marks = state.marks.draw(renderer, size, |frame| {
            frame.fill_rectangle(Point::ORIGIN, size, self.look.chrome);
            frame.fill_rectangle(Point::ORIGIN, Size::new(1.0, size.height), self.look.border);
            let diff = &self.theme.source.diff;
            for (rows, kind) in self.alignment.overview() {
                let mark = color(match kind {
                    HunkKind::Inserted => diff.added_char,
                    HunkKind::Deleted => diff.removed_char,
                    HunkKind::Changed => diff.changed_char,
                });
                let y = rows.start as f32 * scale;
                let height = (rows.len() as f32 * scale).max(OVERVIEW_MARK);
                frame.fill_rectangle(
                    Point::new(3.0, y.min(size.height - height)),
                    Size::new(size.width - 5.0, height),
                    mark,
                );
            }
        });
        let mut shown = Frame::new(renderer, size);
        if rows > 0 {
            let (top, count) = shown_rows(self.view, self.theme, size.height);
            let y = (top.max(0.0) as f32 * scale).min(size.height);
            let height = (count as f32 * scale).clamp(OVERVIEW_MARK, size.height);
            let area = Path::rectangle(Point::new(1.0, y), Size::new(size.width - 1.0, height));
            frame_fill_outline(&mut shown, &area, self.look);
        }
        vec![marks, shown.into_geometry()]
    }
}

/// The part on screen: a faint area with an outline in the muted text
/// colour.
fn frame_fill_outline(frame: &mut Frame, area: &Path, look: Look) {
    frame.fill(
        area,
        Color {
            a: 0.12,
            ..look.text_muted
        },
    );
    frame.stroke(
        area,
        Stroke::default().with_width(1.0).with_color(Color {
            a: 0.6,
            ..look.text_muted
        }),
    );
}
