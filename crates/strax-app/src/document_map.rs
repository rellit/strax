//! Where the document map (GOAL.md, M30) is scrolled to: the file drawn
//! small at the right edge, a few pixels a line, with the part the editor
//! shows marked. A file taller than the map scrolls the map in proportion
//! to the editor, so the top of the file is at the top of the map when the
//! editor shows the start and the end at the bottom when it shows the end;
//! dragging the marked part follows the mouse exactly.

use std::ops::Range;

/// The editor's position against the size of the map, all in lines.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MapScroll {
    pub len_lines: usize,
    /// How many lines fit the map's height.
    pub map_lines: usize,
    /// The editor's top line, with a fraction while scrolling by pixels.
    pub top: f64,
    /// How many lines the editor shows.
    pub visible: usize,
}

impl MapScroll {
    /// The file line at the top of the map, with a fraction.
    pub fn first_line(&self) -> f64 {
        let (len, map, visible) = self.sizes();
        if len <= map {
            return 0.0;
        }
        let scrollable = (len - visible).max(1.0);
        (self.top / scrollable).clamp(0.0, 1.0) * (len - map)
    }

    /// Where the marked part starts, in map lines from the top of the map.
    pub fn slider_top(&self) -> f64 {
        self.top - self.first_line()
    }

    /// The editor's top line that puts the marked part's start at
    /// `slider_top` map lines; kept between the start and the last screen.
    pub fn top_for_slider(&self, slider_top: f64) -> f64 {
        let (len, map, visible) = self.sizes();
        let top = if len <= map {
            slider_top
        } else {
            slider_top * (len - visible) / (map - visible).max(1.0)
        };
        top.clamp(0.0, self.last_top())
    }

    /// The editor's top line `lines` lines further down (up if negative),
    /// kept between the start and the last screen.
    pub fn scrolled_by(&self, lines: f64) -> f64 {
        (self.top + lines).clamp(0.0, self.last_top())
    }

    /// The top line of the last screen.
    fn last_top(&self) -> f64 {
        let (len, _, visible) = self.sizes();
        (len - visible).max(0.0)
    }

    /// The file lines the map shows, also one cut at its bottom edge.
    pub fn lines(&self) -> Range<usize> {
        let first_line = self.first_line();
        let first = first_line.floor() as usize;
        let end = ((first_line + self.map_lines as f64).ceil() as usize).min(self.len_lines);
        first.min(end)..end
    }

    fn sizes(&self) -> (f64, f64, f64) {
        let visible = self.visible.max(1).min(self.map_lines.max(1));
        (self.len_lines as f64, self.map_lines as f64, visible as f64)
    }
}
