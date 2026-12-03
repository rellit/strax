//! Colours, font and measures of the editor area as runtime values, so font
//! zoom and selectable themes can change them later (docs/DESIGN.md).

use iced::{Color, Font};

/// Everything the editor widget needs to know about its look.
#[derive(Debug, Clone, PartialEq)]
pub struct EditorTheme {
    pub font: Font,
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
    pub background: Color,
    pub foreground: Color,
    pub current_line: Color,
    pub line_number: Color,
    pub cursor: Color,
    pub selection: Color,
}

impl EditorTheme {
    /// The dark theme from docs/DESIGN.md with the editor font at 100 %.
    pub fn dark(font: Font) -> Self {
        Self {
            font,
            font_size: 15.5,
            line_height: 29.0,
            padding_top: 16.0,
            padding_bottom: 16.0,
            padding_left: 16.0,
            padding_right: 24.0,
            gutter_gap: 24.0,
            cursor_width: 2.0,
            background: rgb(0x15171E),
            foreground: rgb(0xE6E8EE),
            current_line: rgb(0x1E2230),
            line_number: rgb(0x868DA0),
            cursor: rgb(0x8C96FF),
            selection: rgb(0x34407A),
        }
    }
}

fn rgb(hex: u32) -> Color {
    Color::from_rgb8((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}

/// Monospace families tried in this order; the first one installed is used.
/// JetBrains Mono is the font of the design mock-ups (docs/DESIGN.md); the
/// others ship with the operating system. Nothing is bundled in the spike.
pub const EDITOR_FONT_CANDIDATES: &[&str] = if cfg!(target_os = "windows") {
    &["JetBrains Mono", "Cascadia Mono", "Consolas"]
} else if cfg!(target_os = "macos") {
    &["JetBrains Mono", "SF Mono", "Menlo"]
} else {
    &[
        "JetBrains Mono",
        "DejaVu Sans Mono",
        "Noto Sans Mono",
        "Liberation Mono",
    ]
};
