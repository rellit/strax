//! The look of the window chrome from the core theme (docs/DESIGN.md,
//! "Farben", "Schrift", "Maße und Formen"): colours, fonts, sizes, and the
//! styles of buttons, cards and menus built from them. Shadows are decided
//! here and nowhere else, so the remote mode and the software renderer can
//! turn them off in one place.

use iced::font::Weight;
use iced::widget::{button, container};
use iced::{Background, Border, Color, Font, Shadow, Vector};

use strax_core::Theme;

use crate::logo_mark::MarkColors;
use crate::theme::color;

/// Text sizes in logical pixels.
pub const TEXT_UI: f32 = 14.5;
pub const TEXT_SMALL_BUTTON: f32 = 14.0;
pub const TEXT_LARGE_BUTTON: f32 = 13.5;
pub const TEXT_STATUS: f32 = 13.5;
pub const TEXT_GROUP: f32 = 12.5;

/// Room between a control and its focus ring, the 2-pixel ring included.
pub const FOCUS_RING_PADDING: f32 = 4.0;

/// Heights in logical pixels.
pub const HEADER_HEIGHT: f32 = 54.0;
pub const RIBBON_HEIGHT: f32 = 118.0;
pub const RIBBON_MARGIN: f32 = 10.0;
pub const TAB_BAR_HEIGHT: f32 = 56.0;
pub const STATUS_HEIGHT: f32 = 40.0;

/// Colours and fonts of the chrome, cheap to copy into style closures.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Look {
    pub font: Font,
    pub chrome: Color,
    pub ribbon: Color,
    pub border: Color,
    pub text: Color,
    pub text_muted: Color,
    pub tab_active: Color,
    pub tab_hover: Color,
    pub accent: Color,
    pub accent_on: Color,
    pub accent_soft: Color,
    pub accent_strong: Color,
    /// Gemischt (mixed line endings) and other things that must stand out.
    pub warning: Color,
    pub editor_background: Color,
    /// Files added, removed or changed since the last commit (Git).
    pub added_mark: Color,
    pub removed_mark: Color,
    pub changed_mark: Color,
    /// The theme's shadow, unless shadows are off.
    shadow: Option<Shadow>,
    /// High contrast: surfaces without a colour of their own get a border.
    pub outlined: bool,
}

impl Look {
    /// The colours of the logo mark: frame and cursor in the accent, the
    /// page like the ribbon card, the lines of text muted.
    pub fn mark_colors(&self) -> MarkColors {
        MarkColors {
            accent: self.accent,
            page: self.ribbon,
            lines: self.text_muted,
        }
    }

    /// The chrome of `theme` in the interface `font`. Without `shadows`
    /// (remote mode, software renderer) a 1-pixel border stands in
    /// (DESIGN.md, "Bewegung und Remote-Modus").
    pub fn new(theme: &Theme, font: Font, shadows: bool) -> Self {
        let ui = &theme.ui;
        let shadow = ui.shadow.filter(|_| shadows).map(|shadow| Shadow {
            color: color(shadow.color),
            offset: Vector::new(shadow.x, shadow.y),
            blur_radius: shadow.blur,
        });
        // Also themes that extend high contrast under another name keep
        // "contrast" in it by convention; colours alone cannot tell.
        let outlined = theme.name.contains("contrast");
        Self {
            font,
            chrome: color(ui.chrome),
            ribbon: color(ui.ribbon),
            border: color(ui.border),
            text: color(ui.text),
            text_muted: color(ui.text_muted),
            tab_active: color(ui.tab_active),
            tab_hover: color(ui.tab_hover),
            accent: color(ui.accent),
            accent_on: color(ui.accent_on),
            accent_soft: color(ui.accent_soft),
            accent_strong: color(ui.accent_strong),
            warning: color(theme.syntax_style("number").color),
            editor_background: color(theme.editor.background),
            added_mark: color(theme.diff.added_mark),
            removed_mark: color(theme.diff.removed_mark),
            changed_mark: color(theme.diff.changed_mark),
            shadow,
            outlined,
        }
    }

    /// The interface font with a weight (500 normal, 600 active).
    pub fn weight(&self, weight: Weight) -> Font {
        Font {
            weight,
            ..self.font
        }
    }

    /// The shadow of popups and the search bar, or none.
    pub fn popup_shadow(&self) -> Shadow {
        self.shadow.unwrap_or_default()
    }

    /// The faint shadow of the ribbon card and the active tab: the popup
    /// shadow, smaller and lighter.
    pub fn faint_shadow(&self) -> Shadow {
        self.shadow.map_or_else(Shadow::default, |shadow| Shadow {
            color: Color {
                a: shadow.color.a * 0.5,
                ..shadow.color
            },
            offset: Vector::new(0.0, 1.0),
            blur_radius: 3.0,
        })
    }

    /// Whether shadows are drawn; without them, cards get a border.
    pub fn has_shadow(&self) -> bool {
        self.shadow.is_some()
    }

    /// A card: the ribbon, menus, dialogs.
    pub fn card(&self, background: Color, radius: f32, shadow: Shadow) -> container::Style {
        container::Style {
            background: Some(Background::Color(background)),
            border: Border::default()
                .rounded(radius)
                .color(self.border)
                .width(1.0),
            shadow,
            text_color: Some(self.text),
            snap: true,
        }
    }

    /// A popup menu or picker.
    pub fn menu(&self) -> container::Style {
        self.card(self.ribbon, 10.0, self.popup_shadow())
    }

    /// A surface in a colour, without border.
    pub fn fill(&self, background: Color) -> container::Style {
        container::Style {
            background: Some(Background::Color(background)),
            text_color: Some(self.text),
            ..container::Style::default()
        }
    }

    /// A flat button: no surface until hovered; `on` shows a switched-on
    /// toggle; `focused` draws the 2-pixel focus ring.
    pub fn flat_button(
        &self,
        status: button::Status,
        radius: f32,
        on: bool,
        focused: bool,
    ) -> button::Style {
        let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
        let background = if on {
            Some(self.accent_soft)
        } else if hovered {
            Some(self.tab_hover)
        } else {
            None
        };
        let text_color = match status {
            button::Status::Disabled => Color {
                a: 0.45,
                ..self.text_muted
            },
            _ if on => self.accent_strong,
            _ => self.text,
        };
        let border = if focused {
            Border::default()
                .rounded(radius)
                .color(self.accent)
                .width(2.0)
        } else if self.outlined {
            Border::default()
                .rounded(radius)
                .color(self.border)
                .width(1.0)
        } else {
            Border::default().rounded(radius)
        };
        button::Style {
            background: background.map(Background::Color),
            text_color,
            border,
            shadow: Shadow::default(),
            snap: true,
        }
    }

    /// The focus ring around a control whose own border or fill means
    /// something else (a chosen theme card, the main answer of a dialog):
    /// 2 pixels in the accent, `FOCUS_RING_PADDING` around the control.
    /// Without the focus it stays in place, transparent, so nothing moves
    /// when the focus comes.
    pub fn focus_ring(&self, focused: bool, radius: f32) -> container::Style {
        let color = if focused {
            self.accent
        } else {
            Color::TRANSPARENT
        };
        container::Style {
            border: Border::default().rounded(radius).color(color).width(2.0),
            ..container::Style::default()
        }
    }

    /// The filled accent button (File, the main answer of a dialog).
    pub fn accent_button(&self, status: button::Status, radius: f32) -> button::Style {
        let background = match status {
            button::Status::Hovered | button::Status::Pressed => self.accent_strong,
            _ => self.accent,
        };
        let text_color = match status {
            button::Status::Hovered | button::Status::Pressed if self.outlined => self.accent_on,
            button::Status::Hovered | button::Status::Pressed => self.accent_soft,
            _ => self.accent_on,
        };
        button::Style {
            background: Some(Background::Color(background)),
            text_color,
            border: Border::default().rounded(radius),
            shadow: Shadow::default(),
            snap: true,
        }
    }

    /// A secondary button with a border (other answers of a dialog).
    pub fn outline_button(&self, status: button::Status, radius: f32) -> button::Style {
        let mut style = self.flat_button(status, radius, false, false);
        style.border = Border::default()
            .rounded(radius)
            .color(self.border)
            .width(1.0);
        style
    }

    /// The colour of disabled text.
    pub fn disabled(&self) -> Color {
        Color {
            a: 0.45,
            ..self.text_muted
        }
    }
}
