//! Frame times for docs/measurements: with `STRAX_BENCH_FRAMES` set to
//! `zoom`, `scroll` or `cursors`, the first window repeats one step after
//! its first frame and times each step from the moment the application
//! applies it until the frame showing it has been presented, then prints
//! one JSON line and quits. `STRAX_BENCH_STEPS` sets the number of steps
//! (default 200).
//!
//! - `zoom`: one zoom step, alternately in and out.
//! - `scroll`: three lines down, as one notch of the mouse wheel.
//! - `cursors`: every occurrence of the word at the cursor gets a cursor
//!   (Ctrl+Shift+L, not timed), then each step types one character at all
//!   of them.

use std::time::{Duration, Instant};

use iced::{Task, window};

use strax_app::keymap::Action;
use strax_core::Command;

use super::workspace::Tab;
use super::{App, Message};
use crate::BIN_NAME;
use crate::measure::Json;

/// The environment variable that turns the benchmark on.
const SCENARIO_VARIABLE: &str = "STRAX_BENCH_FRAMES";
const STEPS_VARIABLE: &str = "STRAX_BENCH_STEPS";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Scenario {
    Zoom,
    Scroll,
    Cursors,
}

/// The state of a running frame benchmark.
#[derive(Debug)]
pub struct FrameBench {
    scenario: Scenario,
    steps: usize,
    times: Vec<Duration>,
    /// From applying a step until the editor starts drawing it.
    draw_times: Vec<Duration>,
    /// When the step whose frame is awaited was applied; `None` while the
    /// frame of the set-up is awaited.
    started: Option<Instant>,
    set_up: bool,
}

impl FrameBench {
    /// The benchmark the environment asks for, if any.
    pub fn from_env() -> Option<Self> {
        let scenario = std::env::var(SCENARIO_VARIABLE).ok()?;
        // The result goes to the terminal the benchmark was started from.
        crate::console::attach();
        let scenario = match scenario.as_str() {
            "zoom" => Scenario::Zoom,
            "scroll" => Scenario::Scroll,
            "cursors" => Scenario::Cursors,
            other => {
                eprintln!("{BIN_NAME}: {SCENARIO_VARIABLE}={other} is not zoom, scroll or cursors");
                return None;
            }
        };
        let steps = std::env::var(STEPS_VARIABLE)
            .ok()
            .and_then(|steps| steps.parse().ok())
            .unwrap_or(200);
        Some(Self {
            scenario,
            steps,
            times: Vec::new(),
            draw_times: Vec::new(),
            started: None,
            set_up: false,
        })
    }

    fn report(&mut self, renderer: &str, cursors: usize, lines: usize) -> String {
        self.times.sort();
        self.draw_times.sort();
        let ms = |duration: Duration| duration.as_secs_f64() * 1000.0;
        let at = |p: f64| ms(self.times[((self.times.len() - 1) as f64 * p).round() as usize]);
        let draw_median = ms(self.draw_times[self.draw_times.len() / 2]);
        let mut json = Json::default();
        json.text("scenario", &format!("{:?}", self.scenario).to_lowercase())
            .text("renderer", renderer)
            .number("steps", Some(self.times.len() as f64))
            .number("median_ms", Some(at(0.5)))
            .number("p95_ms", Some(at(0.95)))
            .number("max_ms", Some(at(1.0)))
            .number("min_ms", Some(at(0.0)))
            .number("to_draw_median_ms", Some(draw_median))
            .number("cursors", Some(cursors as f64))
            .number("lines", Some(lines as f64));
        json.finish()
    }
}

impl App {
    /// A frame of window `id` was presented while measuring: notes the time
    /// of the last step and applies the next one, or prints the results.
    pub(super) fn bench_frame(&mut self, id: window::Id) -> Task<Message> {
        let Some(mut bench) = self.frame_bench.take() else {
            return Task::none();
        };
        let probe = self.window(id).map(|window| &window.probe);
        let presented = probe.and_then(|probe| probe.presented.get());
        let drawn = probe.and_then(|probe| probe.first_text_draw.get());
        if let (Some(started), Some(presented), Some(drawn)) = (bench.started, presented, drawn) {
            bench
                .times
                .push(presented.saturating_duration_since(started));
            bench
                .draw_times
                .push(drawn.saturating_duration_since(started));
        }
        if bench.times.len() >= bench.steps {
            return self.finish_bench(id, bench);
        }
        if bench.set_up {
            // The clock starts before the step, so the edit itself counts.
            bench.started = Some(Instant::now());
            self.bench_step(id, &bench);
        } else {
            if bench.scenario == Scenario::Cursors {
                self.edit(id, Command::SelectAllOccurrences);
            }
            bench.set_up = true;
            bench.started = None;
        }
        if let Some(window) = self.window(id) {
            window.probe.arm();
        }
        self.frame_bench = Some(bench);
        Task::none()
    }

    fn bench_step(&mut self, id: window::Id, bench: &FrameBench) {
        match bench.scenario {
            Scenario::Zoom => {
                let action = if bench.times.len().is_multiple_of(2) {
                    Action::ZoomIn
                } else {
                    Action::ZoomOut
                };
                self.zoom(&action);
            }
            Scenario::Scroll => {
                if let Some(tab) = self.window(id).and_then(|window| window.active()) {
                    tab.view.scroll_by_lines(3.0);
                }
            }
            Scenario::Cursors => self.edit(id, Command::InsertText("x".into())),
        }
    }

    fn finish_bench(&mut self, id: window::Id, mut bench: FrameBench) -> Task<Message> {
        let window = self.window(id);
        let renderer = window
            .and_then(|window| window.probe.renderer.get())
            .unwrap_or("unknown");
        let document = window
            .and_then(|window| window.active())
            .and_then(Tab::document);
        let cursors = document.map_or(0, |document| document.selections().len());
        let lines = document.map_or(0, |document| document.len_lines());
        println!("{}", bench.report(renderer, cursors, lines));
        iced::exit()
    }
}
