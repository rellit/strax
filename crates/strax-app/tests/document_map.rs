//! The document map (GOAL.md, M30): which lines it shows, where the
//! visible part sits in it, and where dragging that part scrolls to.

use strax_app::document_map::MapScroll;

fn map(len_lines: usize, map_lines: usize, top: f64, visible: usize) -> MapScroll {
    MapScroll {
        len_lines,
        map_lines,
        top,
        visible,
    }
}

#[test]
fn a_file_that_fits_the_map_starts_at_its_first_line() {
    let short = map(100, 200, 40.0, 30);
    assert_eq!(short.first_line(), 0.0);
    assert_eq!(short.slider_top(), 40.0);
}

#[test]
fn a_long_file_scrolls_the_map_in_proportion() {
    let long = map(1_000, 200, 0.0, 50);
    assert_eq!(long.first_line(), 0.0);
    let end = map(1_000, 200, 950.0, 50);
    assert_eq!(end.first_line(), 800.0);
    assert_eq!(end.slider_top(), 150.0);
    let middle = map(1_000, 200, 475.0, 50);
    assert_eq!(middle.first_line(), 400.0);
}

#[test]
fn dragging_the_visible_part_to_the_bottom_shows_the_end() {
    let long = map(1_000, 200, 0.0, 50);
    assert_eq!(long.top_for_slider(150.0), 950.0);
    assert_eq!(long.top_for_slider(500.0), 950.0);
    assert_eq!(long.top_for_slider(-20.0), 0.0);
}

#[test]
fn dragging_puts_the_visible_part_where_the_mouse_is() {
    for top in [0.0, 120.0, 475.0, 950.0] {
        let long = map(1_000, 200, top, 50);
        let slider = long.slider_top();
        assert!((long.top_for_slider(slider) - top).abs() < 1e-9, "{top}");
    }
    let short = map(100, 200, 0.0, 30);
    assert_eq!(short.top_for_slider(25.0), 25.0);
    assert_eq!(short.top_for_slider(90.0), 70.0);
}

#[test]
fn the_wheel_over_the_map_stops_at_both_ends() {
    let long = map(1_000, 200, 940.0, 50);
    assert_eq!(long.scrolled_by(30.0), 950.0);
    assert_eq!(long.scrolled_by(-1_000.0), 0.0);
    assert_eq!(long.scrolled_by(-40.0), 900.0);
}

#[test]
fn the_map_asks_for_the_colours_of_the_lines_it_shows() {
    assert_eq!(map(1_000, 200, 475.0, 50).lines(), 400..600);
    assert_eq!(map(100, 200, 40.0, 30).lines(), 0..100);
}
