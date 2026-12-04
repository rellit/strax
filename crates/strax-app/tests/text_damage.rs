//! The software renderer redraws only the regions whose primitives changed.
//! Text drawn from an anchor point (a pick list's label, centred on the
//! middle of its box) must report the region it is drawn in, or a changed
//! label is redrawn only in part (patches/iced_graphics/STRAX-PATCH.md).

use iced::advanced::graphics::text::Text;
use iced::advanced::text::{Alignment, Shaping};
use iced::alignment::Vertical;
use iced::{Color, Font, Pixels, Rectangle};

const WIDTH: f32 = 256.0;
const LINE_HEIGHT: f32 = 20.0;

/// A line of text anchored at (300, 50), `WIDTH` wide and one line high.
fn anchored(align_x: Alignment, align_y: Vertical) -> Text {
    Text::Cached {
        content: String::from("JetBrains Mono"),
        bounds: Rectangle::new([300.0, 50.0].into(), [WIDTH, LINE_HEIGHT].into()),
        color: Color::BLACK,
        size: Pixels(14.0),
        line_height: Pixels(LINE_HEIGHT),
        font: Font::MONOSPACE,
        align_x,
        align_y,
        shaping: Shaping::Basic,
        clip_bounds: Rectangle::new([0.0, 0.0].into(), [1000.0, 1000.0].into()),
    }
}

fn visible(text: &Text) -> Rectangle {
    text.visible_bounds()
        .expect("the text lies inside its clip bounds")
}

#[test]
fn vertically_centred_text_reports_the_line_around_its_anchor() {
    let bounds = visible(&anchored(Alignment::Default, Vertical::Center));

    assert_eq!(
        bounds,
        Rectangle::new([300.0, 40.0].into(), [WIDTH, LINE_HEIGHT].into())
    );
}

#[test]
fn bottom_aligned_text_reports_the_line_above_its_anchor() {
    let bounds = visible(&anchored(Alignment::Default, Vertical::Bottom));

    assert_eq!(
        bounds,
        Rectangle::new([300.0, 30.0].into(), [WIDTH, LINE_HEIGHT].into())
    );
}

#[test]
fn right_aligned_text_reports_the_width_left_of_its_anchor() {
    let bounds = visible(&anchored(Alignment::Right, Vertical::Top));

    assert_eq!(
        bounds,
        Rectangle::new([300.0 - WIDTH, 50.0].into(), [WIDTH, LINE_HEIGHT].into())
    );
}

#[test]
fn horizontally_centred_text_reports_the_width_around_its_anchor() {
    let bounds = visible(&anchored(Alignment::Center, Vertical::Top));

    assert_eq!(
        bounds,
        Rectangle::new(
            [300.0 - WIDTH / 2.0, 50.0].into(),
            [WIDTH, LINE_HEIGHT].into()
        )
    );
}

#[test]
fn top_left_text_reports_its_bounds_unchanged() {
    let bounds = visible(&anchored(Alignment::Left, Vertical::Top));

    assert_eq!(
        bounds,
        Rectangle::new([300.0, 50.0].into(), [WIDTH, LINE_HEIGHT].into())
    );
}
