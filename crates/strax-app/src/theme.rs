//! Colours, font and measures of the editor area as runtime values, taken
//! from a core [`strax_core::Theme`] at a zoom level (docs/DESIGN.md).

use std::sync::Arc;

use iced::{Color, Font};
use strax_core::{CursorShape, Theme};

/// Everything the editor widget needs to know about its look.
#[derive(Debug, Clone, PartialEq)]
pub struct EditorTheme {
    /// The theme these values come from, for what is looked up by name
    /// (syntax styles) and for the window chrome around the editor.
    pub source: Arc<Theme>,
    pub font: Font,
    /// Zoom in percent; 100 is the theme's font size.
    pub zoom: u16,
    /// Logical pixels.
    pub font_size: f32,
    /// Logical pixels.
    pub line_height: f32,
    pub padding_top: f32,
    pub padding_bottom: f32,
    pub padding_left: f32,
    pub padding_right: f32,
    /// Space between the line numbers and the text.
    pub gutter_gap: f32,
    pub cursor_width: f32,
    pub cursor_shape: CursorShape,
    pub cursor_blink: bool,
    pub background: Color,
    pub foreground: Color,
    pub current_line: Color,
    pub line_number: Color,
    pub cursor: Color,
    pub selection: Color,
    pub selection_inactive: Color,
    pub find_match: Color,
    pub whitespace: Color,
    pub bracket_match: Color,
    pub control_char: Color,
}

impl EditorTheme {
    /// The editor look of `theme` with `font` at `zoom` percent. Font size
    /// and line height scale with the zoom; the paddings stay.
    pub fn new(theme: Arc<Theme>, font: Font, zoom: u16) -> Self {
        let scale = f32::from(zoom) / 100.0;
        let editor = &theme.editor;
        Self {
            font,
            zoom,
            font_size: theme.font.editor_size * scale,
            line_height: (theme.font.line_height * scale).round(),
            padding_top: 16.0,
            padding_bottom: 16.0,
            padding_left: 16.0,
            padding_right: 24.0,
            gutter_gap: 24.0,
            cursor_width: 2.0,
            cursor_shape: theme.cursor.shape,
            cursor_blink: theme.cursor.blink,
            background: color(editor.background),
            foreground: color(editor.foreground),
            current_line: color(editor.current_line),
            line_number: color(editor.line_number),
            cursor: color(editor.cursor),
            selection: color(editor.selection),
            selection_inactive: color(editor.selection_inactive),
            find_match: color(editor.find_match),
            whitespace: color(editor.whitespace),
            bracket_match: color(editor.bracket_match),
            control_char: color(editor.control_char),
            source: theme,
        }
    }

    /// The built-in dark theme with the editor font at 100 %.
    pub fn dark(font: Font) -> Self {
        Self::new(Arc::new(Theme::default()), font, 100)
    }
}

/// A core colour as an iced colour.
pub fn color(color: strax_core::Color) -> Color {
    Color::from_rgba8(color.r, color.g, color.b, f32::from(color.a) / 255.0)
}
