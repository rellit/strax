//! Times of quick open and find in files for docs/measurements. With
//! `STRAX_BENCH_FOLDER` set, the first window, which needs a folder from
//! the session, repeats one step after its first frame and prints one JSON
//! line, then quits. `STRAX_BENCH_STEPS` sets the number of steps (default
//! 10).
//!
//! - `quick-open`: Ctrl+P, timed until the frame that shows the first list
//!   of the folder's files has been presented; then quick open closes.
//!   The first half of the steps forgets the file list before each step
//!   (the folder is listed again, "cold"), the second half keeps it
//!   ("warm").
//! - `find`: find in files for `STRAX_BENCH_QUERY` (default `fn`), timed
//!   until the first matches are in the list, until the search has ended,
//!   and until the frame showing the end has been presented.
//!
//! "Presented" is the frame after the first one that shows the result, as
//! in the start-up measurement.

use std::time::{Duration, Instant};

use iced::{Task, window};

use strax_core::SearchQuery;

use super::quick_open::FileListing;
use super::{App, Message};
use crate::BIN_NAME;
use crate::measure::Json;

const SCENARIO_VARIABLE: &str = "STRAX_BENCH_FOLDER";
const STEPS_VARIABLE: &str = "STRAX_BENCH_STEPS";
const QUERY_VARIABLE: &str = "STRAX_BENCH_QUERY";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Scenario {
    QuickOpen,
    Find,
}

/// The state of a running measurement.
#[derive(Debug)]
pub struct FolderBench {
    scenario: Scenario,
    steps: usize,
    query: String,
    /// When the step that runs started.
    started: Option<Instant>,
    /// The result is there; the frame showing it is awaited.
    armed: bool,
    /// Quick open: cold steps, then warm steps. Find: until presented.
    presented: Vec<Duration>,
    /// Find: until the first matches and until the end of the search.
    first: Vec<Duration>,
    done: Vec<Duration>,
    /// Files listed, or matches found.
    count: usize,
    files_searched: usize,
}

impl FolderBench {
    /// The measurement the environment asks for, if any.
    pub fn from_env() -> Option<Self> {
        let scenario = std::env::var(SCENARIO_VARIABLE).ok()?;
        // The result goes to the terminal the benchmark was started from.
        crate::console::attach();
        let scenario = match scenario.as_str() {
            "quick-open" => Scenario::QuickOpen,
            "find" => Scenario::Find,
            other => {
                eprintln!("{BIN_NAME}: {SCENARIO_VARIABLE}={other} is not quick-open or find");
                return None;
            }
        };
        let steps = std::env::var(STEPS_VARIABLE)
            .ok()
            .and_then(|steps| steps.parse().ok())
            .unwrap_or(10);
        Some(Self {
            scenario,
            steps,
            query: std::env::var(QUERY_VARIABLE).unwrap_or_else(|_| "fn".into()),
            started: None,
            armed: false,
            presented: Vec::new(),
            first: Vec::new(),
            done: Vec::new(),
            count: 0,
            files_searched: 0,
        })
    }

    fn total_steps(&self) -> usize {
        match self.scenario {
            Scenario::QuickOpen => 2 * self.steps,
            Scenario::Find => self.steps,
        }
    }

    fn report(&self) -> String {
        let mut json = Json::default();
        match self.scenario {
            Scenario::QuickOpen => {
                let (cold, warm) = self.presented.split_at(self.steps);
                json.text("scenario", "quick-open")
                    .number("files", Some(self.count as f64))
                    .number("steps", Some(self.steps as f64));
                stats(&mut json, "cold", cold);
                stats(&mut json, "warm", warm);
            }
            Scenario::Find => {
                json.text("scenario", "find")
                    .text("query", &self.query)
                    .number("matches", Some(self.count as f64))
                    .number("files_searched", Some(self.files_searched as f64))
                    .number("steps", Some(self.steps as f64));
                stats(&mut json, "first_matches", &self.first);
                stats(&mut json, "search_done", &self.done);
                stats(&mut json, "presented", &self.presented);
            }
        }
        json.finish()
    }
}

/// Median, minimum and maximum in milliseconds as `<name>_median_ms` and
/// so on.
fn stats(json: &mut Json, name: &str, times: &[Duration]) {
    let mut sorted = times.to_vec();
    sorted.sort();
    let ms = |duration: Option<&Duration>| duration.map(|duration| duration.as_secs_f64() * 1000.0);
    json.number(
        &format!("{name}_median_ms"),
        ms(sorted.get(sorted.len() / 2)),
    )
    .number(&format!("{name}_min_ms"), ms(sorted.first()))
    .number(&format!("{name}_max_ms"), ms(sorted.last()));
}

impl App {
    /// A frame of window `id` was presented: notes the step whose result
    /// it shows and starts the next one, or prints the results.
    pub(super) fn folder_bench_frame(&mut self, id: window::Id) -> Task<Message> {
        let Some(mut bench) = self.folder_bench.take() else {
            return Task::none();
        };
        if bench.armed {
            let presented = self
                .window(id)
                .and_then(|window| window.probe.presented.get());
            if let (Some(started), Some(presented)) = (bench.started, presented) {
                bench
                    .presented
                    .push(presented.saturating_duration_since(started));
            }
            bench.armed = false;
            bench.started = None;
            self.end_bench_step(id, &bench);
        }
        if bench.presented.len() >= bench.total_steps() {
            println!("{}", bench.report());
            return iced::exit();
        }
        if bench.started.is_some() {
            self.folder_bench = Some(bench);
            return Task::none();
        }
        if self.window(id).is_none_or(|window| window.folder.is_none()) {
            eprintln!("{BIN_NAME}: cannot measure: the window has no folder");
            return iced::exit();
        }
        bench.started = Some(Instant::now());
        let scenario = bench.scenario;
        let query = bench.query.clone();
        self.folder_bench = Some(bench);
        match scenario {
            Scenario::QuickOpen => self.open_quick_open(id),
            Scenario::Find => {
                if let Some(window) = self.window_mut(id) {
                    window.folder_view.find_query = SearchQuery {
                        pattern: query,
                        ..SearchQuery::default()
                    };
                }
                self.open_find_in_files(id)
            }
        }
    }

    /// Closes what the step opened; a cold step of quick open forgets the
    /// file list.
    fn end_bench_step(&mut self, id: window::Id, bench: &FolderBench) {
        let Some(window) = self.window_mut(id) else {
            return;
        };
        match bench.scenario {
            Scenario::QuickOpen => {
                window.folder_view.quick_open = None;
                // The next step is cold: the list is forgotten.
                if bench.presented.len() < bench.steps {
                    window.folder_view.files.cancel();
                    window.folder_view.files = FileListing::default();
                }
            }
            Scenario::Find => {
                self.close_find_in_files(id);
            }
        }
    }

    /// Quick open shows choices: once they come from the folder's files,
    /// the frame showing them is awaited.
    pub(super) fn quick_open_ready(&mut self, id: window::Id) -> Task<Message> {
        // The fields are borrowed apart: the window to arm its probe, the
        // measurement to note it.
        let Some(window) = self
            .windows
            .iter()
            .find(|(window, _)| *window == id)
            .map(|(_, window)| window)
        else {
            return Task::none();
        };
        let Some(count) = window
            .folder_view
            .quick_open
            .as_ref()
            .filter(|view| view.has_list() && !view.state.choices().is_empty())
            .map(|view| view.candidate_count())
        else {
            return Task::none();
        };
        let Some(bench) = self.folder_bench.as_mut().filter(|bench| {
            bench.scenario == Scenario::QuickOpen && bench.started.is_some() && !bench.armed
        }) else {
            return Task::none();
        };
        bench.count = count;
        bench.armed = true;
        window.probe.arm();
        Task::none()
    }

    /// Find in files has ended a search: the frame showing it is awaited.
    pub(super) fn find_finished(&mut self, id: window::Id) -> Task<Message> {
        let Some(bench) = self
            .folder_bench
            .as_mut()
            .filter(|bench| bench.scenario == Scenario::Find && !bench.armed)
        else {
            return Task::none();
        };
        let Some(started) = bench.started else {
            return Task::none();
        };
        let Some((window, find)) = self
            .windows
            .iter()
            .find(|(window, _)| *window == id)
            .and_then(|(_, window)| window.folder_view.find.as_ref().map(|find| (window, find)))
        else {
            return Task::none();
        };
        let since = |at: Option<Instant>| at.map(|at| at.saturating_duration_since(started));
        if let Some(first) = since(find.first_matches) {
            bench.first.push(first);
        }
        if let Some(done) = since(find.finished) {
            bench.done.push(done);
        }
        bench.count = find.progress().0;
        bench.files_searched = find.summary.map_or(0, |summary| summary.files_searched);
        bench.armed = true;
        window.probe.arm();
        Task::none()
    }
}
