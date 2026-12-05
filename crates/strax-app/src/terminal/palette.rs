//! The colours of the terminal. Default text and background come from the
//! editor colours of the theme; the 16 base colours from a palette for dark
//! or light backgrounds (the terminal palettes of VS Code's Dark+ and
//! Light+, MIT), and the 240 further indexed colours are xterm's cube and
//! grey ramp.

use strax_core::Color;

/// The 16 base colours on a dark background: black, red, green, yellow,
/// blue, magenta, cyan, white, then the bright ones.
const DARK: [u32; 16] = [
    0x000000, 0xcd3131, 0x0dbc79, 0xe5e510, 0x2472c8, 0xbc3fbc, 0x11a8cd, 0xe5e5e5, 0x666666,
    0xf14c4c, 0x23d18b, 0xf5f543, 0x3b8eea, 0xd670d6, 0x29b8db, 0xe5e5e5,
];

/// The same on a light background.
const LIGHT: [u32; 16] = [
    0x000000, 0xcd3131, 0x00bc00, 0x949800, 0x0451a5, 0xbc05bc, 0x0598bc, 0x555555, 0x666666,
    0xcd3131, 0x14ce14, 0xb5ba00, 0x0451a5, 0xbc05bc, 0x0598bc, 0xa5a5a5,
];

/// The steps of each channel in xterm's 6 × 6 × 6 colour cube.
const CUBE_STEPS: [u8; 6] = [0x00, 0x5f, 0x87, 0xaf, 0xd7, 0xff];

/// Which palette a background needs.
pub fn is_dark(background: Color) -> bool {
    // Relative luminance with the sRGB weights, without linearising: good
    // enough to tell a dark theme from a light one.
    let luminance = 0.2126 * f32::from(background.r)
        + 0.7152 * f32::from(background.g)
        + 0.0722 * f32::from(background.b);
    luminance < 128.0
}

/// The colour of an indexed terminal colour (0 to 255).
pub fn indexed(index: u8, dark: bool) -> Color {
    match index {
        0..=15 => {
            let palette = if dark { &DARK } else { &LIGHT };
            hex(palette[usize::from(index)])
        }
        16..=231 => {
            let cube = index - 16;
            rgb(
                CUBE_STEPS[usize::from(cube / 36)],
                CUBE_STEPS[usize::from(cube / 6 % 6)],
                CUBE_STEPS[usize::from(cube % 6)],
            )
        }
        232..=255 => {
            let level = 8 + (index - 232) * 10;
            rgb(level, level, level)
        }
    }
}

fn hex(value: u32) -> Color {
    let [_, r, g, b] = value.to_be_bytes();
    rgb(r, g, b)
}

fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color { r, g, b, a: 255 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dark_and_light_themes_get_their_palette() {
        assert!(is_dark(rgb(0x1e, 0x1e, 0x1e)));
        assert!(!is_dark(rgb(0xff, 0xff, 0xff)));
        assert_eq!(indexed(4, true), rgb(0x24, 0x72, 0xc8));
        assert_eq!(indexed(4, false), rgb(0x04, 0x51, 0xa5));
    }

    #[test]
    fn indexed_colours_beyond_16_are_xterms_cube_and_grey_ramp() {
        assert_eq!(indexed(16, true), rgb(0, 0, 0));
        assert_eq!(indexed(196, true), rgb(0xff, 0, 0));
        assert_eq!(indexed(21, false), rgb(0, 0, 0xff));
        assert_eq!(indexed(231, true), rgb(0xff, 0xff, 0xff));
        assert_eq!(indexed(232, true), rgb(8, 8, 8));
        assert_eq!(indexed(255, true), rgb(238, 238, 238));
    }
}
