//! Popular free colour themes, ported (docs/DESIGN.md, "Mitgelieferte
//! Themes"). Their palettes are taken as published; what Strax needs beyond
//! an editor palette (ribbon, borders, soft accent, diff lines) is derived
//! from them. The colours of the text stay the originals', even where they
//! are faint by design; text of the window is moved towards black or white
//! until it is readable.
//!
//! Sources and licences are listed in docs/DEPENDENCIES.md.

use super::{Color, DiffColors, EditorColors, LIGHT, Palette, UiColors};

/// A ported theme as settings name it and the settings dialog shows it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PortedTheme {
    /// The name in settings.toml and for `extends`.
    pub name: &'static str,
    /// The name shown in the settings dialog.
    pub label: &'static str,
}

/// The colours a port is made from.
struct Source {
    theme: PortedTheme,
    /// Behind the text.
    background: u32,
    /// The window around the text.
    chrome: u32,
    /// Under active tabs (dark themes) and in the current line.
    surface: u32,
    text: u32,
    /// Quieter text of the window and line numbers.
    muted: u32,
    accent: u32,
    cursor: u32,
    /// The selection: a colour and how much of it covers the background.
    selection: (u32, f32),
    red: u32,
    orange: u32,
    yellow: u32,
    green: u32,
    /// keyword, string, comment, function, type, number/constant, tag,
    /// attribute.
    syntax: [u32; 8],
}

const fn theme(name: &'static str, label: &'static str) -> PortedTheme {
    PortedTheme { name, label }
}

const SOURCES: [Source; 14] = [
    Source {
        theme: theme("catppuccin-latte", "Catppuccin Latte"),
        background: 0xEFF1F5,
        chrome: 0xE6E9EF,
        surface: 0xCCD0DA,
        text: 0x4C4F69,
        muted: 0x6C6F85,
        accent: 0x8839EF,
        cursor: 0xDC8A78,
        selection: (0x7C7F93, 0.25),
        red: 0xD20F39,
        orange: 0xFE640B,
        yellow: 0xDF8E1D,
        green: 0x40A02B,
        syntax: [
            0x8839EF, 0x40A02B, 0x7C7F93, 0x1E66F5, 0xDF8E1D, 0xFE640B, 0x1E66F5, 0xDF8E1D,
        ],
    },
    Source {
        theme: theme("catppuccin-frappe", "Catppuccin Frappé"),
        background: 0x303446,
        chrome: 0x292C3C,
        surface: 0x414559,
        text: 0xC6D0F5,
        muted: 0xA5ADCE,
        accent: 0xCA9EE6,
        cursor: 0xF2D5CF,
        selection: (0x949CBB, 0.25),
        red: 0xE78284,
        orange: 0xEF9F76,
        yellow: 0xE5C890,
        green: 0xA6D189,
        syntax: [
            0xCA9EE6, 0xA6D189, 0x949CBB, 0x8CAAEE, 0xE5C890, 0xEF9F76, 0x8CAAEE, 0xE5C890,
        ],
    },
    Source {
        theme: theme("catppuccin-macchiato", "Catppuccin Macchiato"),
        background: 0x24273A,
        chrome: 0x1E2030,
        surface: 0x363A4F,
        text: 0xCAD3F5,
        muted: 0xA5ADCB,
        accent: 0xC6A0F6,
        cursor: 0xF4DBD6,
        selection: (0x939AB7, 0.25),
        red: 0xED8796,
        orange: 0xF5A97F,
        yellow: 0xEED49F,
        green: 0xA6DA95,
        syntax: [
            0xC6A0F6, 0xA6DA95, 0x939AB7, 0x8AADF4, 0xEED49F, 0xF5A97F, 0x8AADF4, 0xEED49F,
        ],
    },
    Source {
        theme: theme("catppuccin-mocha", "Catppuccin Mocha"),
        background: 0x1E1E2E,
        chrome: 0x181825,
        surface: 0x313244,
        text: 0xCDD6F4,
        muted: 0xA6ADC8,
        accent: 0xCBA6F7,
        cursor: 0xF5E0DC,
        selection: (0x9399B2, 0.25),
        red: 0xF38BA8,
        orange: 0xFAB387,
        yellow: 0xF9E2AF,
        green: 0xA6E3A1,
        syntax: [
            0xCBA6F7, 0xA6E3A1, 0x9399B2, 0x89B4FA, 0xF9E2AF, 0xFAB387, 0x89B4FA, 0xF9E2AF,
        ],
    },
    Source {
        theme: theme("dracula", "Dracula"),
        background: 0x282A36,
        chrome: 0x21222C,
        surface: 0x44475A,
        text: 0xF8F8F2,
        muted: 0x6272A4,
        accent: 0xBD93F9,
        cursor: 0xF8F8F2,
        selection: (0x44475A, 1.0),
        red: 0xFF5555,
        orange: 0xFFB86C,
        yellow: 0xF1FA8C,
        green: 0x50FA7B,
        syntax: [
            0xFF79C6, 0xF1FA8C, 0x6272A4, 0x50FA7B, 0x8BE9FD, 0xBD93F9, 0xFF79C6, 0x50FA7B,
        ],
    },
    Source {
        theme: theme("nord", "Nord"),
        background: 0x2E3440,
        chrome: 0x2E3440,
        surface: 0x3B4252,
        text: 0xD8DEE9,
        muted: 0x616E88,
        accent: 0x88C0D0,
        cursor: 0xD8DEE9,
        selection: (0x434C5E, 1.0),
        red: 0xBF616A,
        orange: 0xD08770,
        yellow: 0xEBCB8B,
        green: 0xA3BE8C,
        syntax: [
            0x81A1C1, 0xA3BE8C, 0x616E88, 0x88C0D0, 0x8FBCBB, 0xB48EAD, 0x81A1C1, 0x8FBCBB,
        ],
    },
    Source {
        theme: theme("gruvbox-dark", "Gruvbox Dark"),
        background: 0x282828,
        chrome: 0x1D2021,
        surface: 0x3C3836,
        text: 0xEBDBB2,
        muted: 0xA89984,
        accent: 0xFE8019,
        cursor: 0xEBDBB2,
        selection: (0x504945, 1.0),
        red: 0xFB4934,
        orange: 0xFE8019,
        yellow: 0xFABD2F,
        green: 0xB8BB26,
        syntax: [
            0xFB4934, 0xB8BB26, 0x928374, 0x8EC07C, 0xFABD2F, 0xD3869B, 0x83A598, 0x8EC07C,
        ],
    },
    Source {
        theme: theme("gruvbox-light", "Gruvbox Light"),
        background: 0xFBF1C7,
        chrome: 0xEBDBB2,
        surface: 0xEBDBB2,
        text: 0x3C3836,
        muted: 0x7C6F64,
        accent: 0xAF3A03,
        cursor: 0x3C3836,
        selection: (0xD5C4A1, 1.0),
        red: 0x9D0006,
        orange: 0xAF3A03,
        yellow: 0xB57614,
        green: 0x79740E,
        syntax: [
            0x9D0006, 0x79740E, 0x928374, 0x427B58, 0xB57614, 0x8F3F71, 0x076678, 0x427B58,
        ],
    },
    Source {
        theme: theme("solarized-dark", "Solarized Dark"),
        background: 0x002B36,
        chrome: 0x00212B,
        surface: 0x073642,
        text: 0x839496,
        muted: 0x586E75,
        accent: 0x268BD2,
        cursor: 0x839496,
        selection: (0x268BD2, 0.25),
        red: 0xDC322F,
        orange: 0xCB4B16,
        yellow: 0xB58900,
        green: 0x859900,
        syntax: [
            0x859900, 0x2AA198, 0x586E75, 0x268BD2, 0xB58900, 0xD33682, 0x268BD2, 0x6C71C4,
        ],
    },
    Source {
        theme: theme("solarized-light", "Solarized Light"),
        background: 0xFDF6E3,
        chrome: 0xEEE8D5,
        surface: 0xEEE8D5,
        text: 0x657B83,
        muted: 0x93A1A1,
        accent: 0x268BD2,
        cursor: 0x657B83,
        selection: (0x268BD2, 0.18),
        red: 0xDC322F,
        orange: 0xCB4B16,
        yellow: 0xB58900,
        green: 0x859900,
        syntax: [
            0x859900, 0x2AA198, 0x93A1A1, 0x268BD2, 0xB58900, 0xD33682, 0x268BD2, 0x6C71C4,
        ],
    },
    Source {
        theme: theme("one-dark", "One Dark"),
        background: 0x282C34,
        chrome: 0x21252B,
        surface: 0x2C313C,
        text: 0xABB2BF,
        muted: 0x636D83,
        accent: 0x61AFEF,
        cursor: 0x528BFF,
        selection: (0x3E4451, 1.0),
        red: 0xE06C75,
        orange: 0xD19A66,
        yellow: 0xE5C07B,
        green: 0x98C379,
        syntax: [
            0xC678DD, 0x98C379, 0x5C6370, 0x61AFEF, 0xE5C07B, 0xD19A66, 0xE06C75, 0xD19A66,
        ],
    },
    Source {
        theme: theme("tokyo-night", "Tokyo Night"),
        background: 0x1A1B26,
        chrome: 0x16161E,
        surface: 0x292E42,
        text: 0xC0CAF5,
        muted: 0x737AA2,
        accent: 0x7AA2F7,
        cursor: 0xC0CAF5,
        selection: (0x7AA2F7, 0.25),
        red: 0xF7768E,
        orange: 0xFF9E64,
        yellow: 0xE0AF68,
        green: 0x9ECE6A,
        syntax: [
            0xBB9AF7, 0x9ECE6A, 0x565F89, 0x7AA2F7, 0x2AC3DE, 0xFF9E64, 0xF7768E, 0x73DACA,
        ],
    },
    Source {
        theme: theme("rose-pine", "Rosé Pine"),
        background: 0x191724,
        chrome: 0x1F1D2E,
        surface: 0x26233A,
        text: 0xE0DEF4,
        muted: 0x908CAA,
        accent: 0xC4A7E7,
        cursor: 0xE0DEF4,
        selection: (0x908CAA, 0.25),
        red: 0xEB6F92,
        orange: 0xEBBCBA,
        yellow: 0xF6C177,
        green: 0x9CCFD8,
        syntax: [
            0x31748F, 0xF6C177, 0x6E6A86, 0xEBBCBA, 0x9CCFD8, 0xF6C177, 0x9CCFD8, 0xC4A7E7,
        ],
    },
    Source {
        theme: theme("rose-pine-dawn", "Rosé Pine Dawn"),
        background: 0xFAF4ED,
        chrome: 0xF2E9E1,
        surface: 0xFFFAF3,
        text: 0x464261,
        muted: 0x797593,
        accent: 0x907AA9,
        cursor: 0x464261,
        selection: (0x797593, 0.2),
        red: 0xB4637A,
        orange: 0xD7827E,
        yellow: 0xEA9D34,
        green: 0x56949F,
        syntax: [
            0x286983, 0xEA9D34, 0x9893A5, 0xD7827E, 0x56949F, 0xEA9D34, 0x56949F, 0x907AA9,
        ],
    },
];

/// The ported themes in the order the settings dialog shows them.
pub(super) const LIST: [PortedTheme; 14] = {
    let mut list = [theme("", ""); 14];
    let mut index = 0;
    while index < SOURCES.len() {
        list[index] = SOURCES[index].theme;
        index += 1;
    }
    list
};

/// The palette of the ported theme `name`.
pub(super) fn palette(name: &str) -> Option<Palette> {
    SOURCES
        .iter()
        .find(|source| source.theme.name == name)
        .map(Source::palette)
}

const BLACK: Color = Color::rgb(0x000000);
const WHITE: Color = Color::rgb(0xFFFFFF);

impl Source {
    fn palette(&self) -> Palette {
        let rgb = Color::rgb;
        let background = rgb(self.background);
        let chrome = rgb(self.chrome);
        let surface = rgb(self.surface);
        let text = rgb(self.text);
        let muted = rgb(self.muted);
        let accent = rgb(self.accent);
        let dark = background.relative_luminance() < 0.2;
        let current_line = mix(background, surface, 0.5);
        let accent_soft = mix(background, accent, 0.22);
        let (selection, cover) = self.selection;
        let selection = mix(background, rgb(selection), cover);
        let [red, yellow, green] = [self.red, self.yellow, self.green].map(rgb);
        Palette {
            name: self.theme.name,
            ui: UiColors {
                chrome,
                ribbon: background,
                border: mix(chrome, text, 0.12),
                text: readable(text, chrome, 4.5),
                // The ribbon is the background: muted text must read on both.
                text_muted: readable(readable(muted, chrome, 4.5), background, 4.5),
                // Light themes lift the active tab like their background,
                // dark ones like their surface.
                tab_active: if dark { surface } else { background },
                tab_hover: mix(chrome, text, 0.06),
                shadow: if dark { None } else { LIGHT.ui.shadow },
                accent,
                accent_on: on_accent(accent, background, text),
                accent_soft,
                accent_strong: readable(mix(accent, text, 0.35), accent_soft, 4.5),
            },
            editor: EditorColors {
                background,
                foreground: text,
                current_line,
                line_number: readable(muted, current_line, 4.5),
                cursor: rgb(self.cursor),
                selection,
                selection_inactive: selection,
                find_match: fill(mix(background, yellow, 0.35), text, 4.5),
                whitespace: mix(background, muted, 0.6),
                bracket_match: surface,
                control_char: rgb(self.orange),
            },
            diff: DiffColors {
                added_line: mix(background, green, 0.14),
                removed_line: mix(background, red, 0.14),
                changed_line: mix(background, yellow, 0.14),
                added_char: mix(background, green, 0.3),
                removed_char: mix(background, red, 0.3),
                changed_char: mix(background, yellow, 0.3),
            },
            syntax: self.syntax,
        }
    }
}

/// `amount` of `to` over `from`, opaque.
fn mix(from: Color, to: Color, amount: f32) -> Color {
    let channel = |from: u8, to: u8| {
        let value = f32::from(from) + (f32::from(to) - f32::from(from)) * amount;
        // The value lies between two bytes, so it fits into one.
        value.round().clamp(0.0, 255.0) as u8
    };
    Color {
        r: channel(from.r, to.r),
        g: channel(from.g, to.g),
        b: channel(from.b, to.b),
        a: 0xFF,
    }
}

/// Black or white, whichever stands out more on `color`.
fn extreme_for(color: Color) -> Color {
    if WHITE.contrast(color) >= BLACK.contrast(color) {
        WHITE
    } else {
        BLACK
    }
}

/// `color`, moved towards black or white in small steps until it reaches
/// `goal`:1 on `on`.
fn readable(color: Color, on: Color, goal: f64) -> Color {
    let towards = extreme_for(on);
    let mut result = color;
    let mut amount = 0.0;
    while result.contrast(on) < goal && amount < 1.0 {
        amount += 0.05;
        result = mix(color, towards, amount);
    }
    result
}

/// A fill behind `text`, moved away from the text's lightness until the
/// text reaches `goal`:1 on it.
fn fill(color: Color, text: Color, goal: f64) -> Color {
    let towards = extreme_for(text);
    let mut result = color;
    let mut amount = 0.0;
    while text.contrast(result) < goal && amount < 1.0 {
        amount += 0.05;
        result = mix(color, towards, amount);
    }
    result
}

/// Text on the accent: the theme's background or text colour, whichever
/// reads better, else black or white.
fn on_accent(accent: Color, background: Color, text: Color) -> Color {
    let best = if background.contrast(accent) >= text.contrast(accent) {
        background
    } else {
        text
    };
    if best.contrast(accent) >= 4.5 {
        best
    } else {
        extreme_for(accent)
    }
}
