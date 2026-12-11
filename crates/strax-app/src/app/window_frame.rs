//! The window's own frame (docs/DESIGN.md, "Eigene Titelleiste"): the
//! header is the title bar. Dragging it moves the window, a double click
//! maximises or restores it, and a right click opens the system's window
//! menu where there is one. Minimise, maximise and close sit at the right
//! end of the header; invisible strips along the edges resize the window.
//! On macOS the system keeps its window buttons, over the header.

use std::time::{Duration, Instant};

use iced::widget::{Space, button, column, container, mouse_area, row, stack};
use iced::window::Direction;
use iced::{Color, Element, Length, Task, mouse, window};

use strax_app::icons::Icon;
use strax_app::locale::tr;

use super::look::{self, Look};
use super::ribbon_view::header_tooltip;
use super::workspace::Window;
use super::{App, Message, WindowEvent};
use crate::icon::icon;

/// Strax draws minimise, maximise and close itself; on macOS the system's
/// buttons stay.
pub(super) const OWN_BUTTONS: bool = !cfg!(target_os = "macos");

/// Room for the system's window buttons at the left of the header (macOS).
pub(super) const SYSTEM_BUTTONS_WIDTH: f32 = if OWN_BUTTONS { 0.0 } else { 72.0 };

/// The window buttons: as wide as the system's on Windows, as high as the
/// header, so the close button reaches into the window's corner.
const BUTTON_WIDTH: f32 = 46.0;
const BUTTON_ICON: f32 = 22.0;
/// The invisible strip along the edges that resizes the window, and how far
/// a corner reaches along each edge. Thin, because the strips lie over the
/// header and the close button.
const EDGE: f32 = 4.0;
const CORNER: f32 = 12.0;
/// Two presses on the header within this time maximise or restore the
/// window; the double-click time Windows starts with.
const DOUBLE_CLICK: Duration = Duration::from_millis(500);
/// Behind the close button under the mouse, with white on it, as on
/// Windows 11. Red is the common sign for closing in every theme.
const CLOSE_HOVER: Color = Color::from_rgb8(0xC4, 0x2B, 0x1C);

/// What the frame of a window reports.
#[derive(Debug, Clone)]
pub enum FrameEvent {
    /// A press on free space in the header: moves the window, or maximises
    /// and restores it when it follows another one quickly.
    HeaderPressed,
    /// A right click on free space in the header.
    SystemMenu,
    Minimize,
    ToggleMaximize,
    Close,
    /// The mouse entered or left the close button.
    CloseHovered(bool),
    /// A press on an edge or corner.
    Resize(Direction),
    /// The window changed its size; whether it is maximised now is asked.
    Resized,
    Maximized(bool),
}

/// The frame's state in one window.
#[derive(Debug, Default)]
pub struct WindowFrame {
    /// As the system last reported it.
    maximized: bool,
    close_hovered: bool,
    last_header_press: Option<Instant>,
}

/// Window settings for the own frame: no system title bar and border on
/// Windows and Linux; on macOS the content reaches under the title bar,
/// which keeps only its buttons.
pub(super) fn window_settings(mut settings: window::Settings) -> window::Settings {
    #[cfg(target_os = "macos")]
    {
        settings.platform_specific.title_hidden = true;
        settings.platform_specific.titlebar_transparent = true;
        settings.platform_specific.fullsize_content_view = true;
    }
    #[cfg(not(target_os = "macos"))]
    {
        settings.decorations = false;
    }
    // Windows 11 then still draws the shadow and rounds the corners.
    #[cfg(target_os = "windows")]
    {
        settings.platform_specific.undecorated_shadow = true;
        settings.platform_specific.corner_preference =
            window::settings::platform::CornerPreference::Round;
    }
    settings
}

fn frame(event: FrameEvent) -> WindowEvent {
    WindowEvent::Frame(event)
}

impl App {
    pub(super) fn on_frame_event(&mut self, id: window::Id, event: FrameEvent) -> Task<Message> {
        let Some(window) = self.window_mut(id) else {
            return Task::none();
        };
        let state = &mut window.frame;
        match event {
            FrameEvent::HeaderPressed => {
                let now = Instant::now();
                let second = state
                    .last_header_press
                    .is_some_and(|last| now.duration_since(last) < DOUBLE_CLICK);
                if second {
                    state.last_header_press = None;
                    window::toggle_maximize(id)
                } else {
                    state.last_header_press = Some(now);
                    window::drag(id)
                }
            }
            FrameEvent::SystemMenu => window::show_system_menu(id),
            FrameEvent::Minimize => window::minimize(id, true),
            FrameEvent::ToggleMaximize => window::toggle_maximize(id),
            FrameEvent::Close => {
                state.close_hovered = false;
                self.on_close_requested(id)
            }
            FrameEvent::CloseHovered(hovered) => {
                state.close_hovered = hovered;
                Task::none()
            }
            FrameEvent::Resize(direction) => window::drag_resize(id, direction),
            FrameEvent::Resized => window::is_maximized(id)
                .map(move |maximized| Message::Window(id, frame(FrameEvent::Maximized(maximized)))),
            FrameEvent::Maximized(maximized) => {
                state.maximized = maximized;
                Task::none()
            }
        }
    }
}

/// Free space of `header` moves the window, maximises it on a double
/// click and opens the window menu on a right click.
pub(super) fn title_bar<'a>(
    header: impl Into<Element<'a, WindowEvent>>,
) -> Element<'a, WindowEvent> {
    mouse_area(header)
        .on_press(frame(FrameEvent::HeaderPressed))
        .on_right_press(frame(FrameEvent::SystemMenu))
        .into()
}

/// Minimise, maximise or restore, and close, for the right end of the
/// header; nothing on macOS.
pub(super) fn window_buttons<'a>(window: &Window, look: Look) -> Option<Element<'a, WindowEvent>> {
    if !OWN_BUTTONS {
        return None;
    }
    let state = &window.frame;
    let (maximize, maximize_name) = if state.maximized {
        (Icon::Restore, tr("Restore"))
    } else {
        (Icon::Maximize, tr("Maximize"))
    };
    let close_color = if state.close_hovered {
        Color::WHITE
    } else {
        look.text
    };
    let close = mouse_area(window_button(
        Icon::CloseWindow,
        close_color,
        FrameEvent::Close,
        Some(CLOSE_HOVER),
        look,
    ))
    .on_enter(frame(FrameEvent::CloseHovered(true)))
    .on_exit(frame(FrameEvent::CloseHovered(false)));
    let buttons = row![
        header_tooltip(
            window_button(Icon::Minimize, look.text, FrameEvent::Minimize, None, look),
            tr("Minimize"),
            look,
        ),
        header_tooltip(
            window_button(maximize, look.text, FrameEvent::ToggleMaximize, None, look),
            maximize_name,
            look,
        ),
        header_tooltip(close, tr("Close"), look),
    ];
    Some(buttons.into())
}

fn window_button<'a>(
    glyph: Icon,
    color: Color,
    event: FrameEvent,
    hover: Option<Color>,
    look: Look,
) -> Element<'a, WindowEvent> {
    button(container(icon(glyph, BUTTON_ICON, color)).center(Length::Fill))
        .width(BUTTON_WIDTH)
        .height(look::HEADER_HEIGHT)
        .on_press(frame(event))
        .style(move |_, status| {
            let mut style = look.flat_button(status, 0.0, false, false);
            if let Some(hover) = hover {
                style.background = match status {
                    button::Status::Hovered => Some(hover.into()),
                    button::Status::Pressed => Some(hover.scale_alpha(0.85).into()),
                    _ => None,
                };
            }
            style
        })
        .into()
}

/// The strips along the edges that resize the window, and a thin border
/// where the system draws none; nothing while the window is maximised or
/// on macOS, where the system keeps its frame.
pub(super) fn resize_edges<'a>(window: &Window, look: Look) -> Option<Element<'a, WindowEvent>> {
    if !OWN_BUTTONS || window.frame.maximized {
        return None;
    }
    let edge = |direction: Direction, width: Length, height: Length| -> Element<'a, WindowEvent> {
        mouse_area(Space::new().width(width).height(height))
            .interaction(cursor(direction))
            .on_press(frame(FrameEvent::Resize(direction)))
            .into()
    };
    let fill = Length::Fill;
    let (edge_size, corner) = (Length::Fixed(EDGE), Length::Fixed(CORNER));
    let side_corner = Length::Fixed(CORNER - EDGE);
    let side = |top: Direction, middle: Direction, bottom: Direction| {
        column![
            edge(top, edge_size, side_corner),
            edge(middle, edge_size, fill),
            edge(bottom, edge_size, side_corner),
        ]
        .height(fill)
    };
    let edges = column![
        row![
            edge(Direction::NorthWest, corner, edge_size),
            edge(Direction::North, fill, edge_size),
            edge(Direction::NorthEast, corner, edge_size),
        ],
        row![
            side(Direction::NorthWest, Direction::West, Direction::SouthWest),
            Space::new().width(fill).height(fill),
            side(Direction::NorthEast, Direction::East, Direction::SouthEast),
        ]
        .height(fill),
        row![
            edge(Direction::SouthWest, corner, edge_size),
            edge(Direction::South, fill, edge_size),
            edge(Direction::SouthEast, corner, edge_size),
        ],
    ];
    let edges: Element<'a, WindowEvent> = edges.into();
    // Windows 11 draws a border with its shadow; X11 and Wayland without
    // server-side decorations draw nothing, so the window gets its own.
    if cfg!(target_os = "windows") {
        return Some(edges);
    }
    // Four thin fills rather than a bordered container over the whole
    // window, which costs the software renderer time in the first frame.
    let line = |width: Length, height: Length| {
        container(Space::new())
            .width(width)
            .height(height)
            .style(move |_| look.fill(look.border))
    };
    let thin = Length::Fixed(1.0);
    let border = column![
        line(fill, thin),
        row![
            line(thin, fill),
            Space::new().width(fill).height(fill),
            line(thin, fill)
        ]
        .height(fill),
        line(fill, thin),
    ];
    Some(stack![border, edges].into())
}

fn cursor(direction: Direction) -> mouse::Interaction {
    match direction {
        Direction::North | Direction::South => mouse::Interaction::ResizingVertically,
        Direction::East | Direction::West => mouse::Interaction::ResizingHorizontally,
        Direction::NorthEast | Direction::SouthWest => mouse::Interaction::ResizingDiagonallyUp,
        Direction::NorthWest | Direction::SouthEast => mouse::Interaction::ResizingDiagonallyDown,
    }
}
