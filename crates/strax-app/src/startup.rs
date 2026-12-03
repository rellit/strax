//! Start-up: what the background threads prepare while the main thread
//! creates the windows, and the start-up measurement (docs/spike/GOAL-SPIKE.md,
//! Z5), reported only with `--bench-startup` or `--verbose`.

use std::sync::OnceLock;
use std::thread;
use std::time::{Duration, Instant};

use iced::futures::channel::oneshot;

use strax_app::loader::{LoadRequest, LoadResult, load};
use strax_core::{Document, Settings};

use crate::fonts::{self, StartupFonts};
use crate::measure::{self, Clock, FrameProbe, Json};

/// What the start-up threads deliver.
#[derive(Debug)]
pub struct Opened {
    /// The fonts loaded before the first frame.
    pub fonts: StartupFonts,
    /// The active tab of each start-up window, in window order, then the
    /// other sides of a comparison (`--diff`).
    pub loads: Vec<LoadResult>,
    /// When the documents were ready.
    pub finished: Instant,
}

/// Loads the fonts and the active tab of every start-up window on threads
/// of their own. If no thread can be started, the receiver reports
/// cancellation and the application loads on its own.
pub fn load_in_background(
    requests: Vec<LoadRequest>,
    settings: Settings,
) -> oneshot::Receiver<Opened> {
    let (sender, receiver) = oneshot::channel();
    let fonts = thread::Builder::new()
        .name("fonts".into())
        .spawn(fonts::load_startup_fonts);
    let _ = thread::Builder::new().name("open".into()).spawn(move || {
        let loads = load_side_by_side(&requests, &settings);
        let finished = Instant::now();
        let fonts = match fonts {
            Ok(thread) => thread.join().unwrap_or_else(|_| StartupFonts::none()),
            Err(_) => fonts::load_startup_fonts(),
        };
        // The receiver is gone only if the application already quit.
        let _ = sender.send(Opened {
            fonts,
            loads,
            finished,
        });
    });
    receiver
}

/// Loads every request at the same time, in the order given: the two
/// sides of a comparison, or the active tabs of several windows, would
/// otherwise wait for each other before the first frame. A request whose
/// thread cannot be started loads on the calling thread.
fn load_side_by_side(requests: &[LoadRequest], settings: &Settings) -> Vec<LoadResult> {
    let Some((first, others)) = requests.split_first() else {
        return Vec::new();
    };
    thread::scope(|scope| {
        let others: Vec<_> = others
            .iter()
            .map(|request| {
                let thread = thread::Builder::new()
                    .name("open".into())
                    .spawn_scoped(scope, move || load(request, settings));
                (request, thread)
            })
            .collect();
        let mut loads = vec![load(first, settings)];
        for (request, thread) in others {
            loads.push(match thread {
                // A panic while loading ends this thread as it did before
                // loading in parallel; the application then loads on its own.
                Ok(thread) => thread
                    .join()
                    .unwrap_or_else(|panic| std::panic::resume_unwind(panic)),
                Err(_) => load(request, settings),
            });
        }
        loads
    })
}

/// Loads one tab on a thread of its own; on the calling thread if no
/// thread can be started.
pub fn load_later(request: LoadRequest, settings: Settings) -> oneshot::Receiver<LoadResult> {
    let (sender, receiver) = oneshot::channel();
    let (request_here, settings_here) = (request.clone(), settings.clone());
    let spawned = thread::Builder::new().name("load".into()).spawn(move || {
        // The receiver is gone only if the tab was closed meanwhile.
        let _ = sender.send(load(&request, &settings));
    });
    if spawned.is_err() {
        let (sender, receiver) = oneshot::channel();
        let _ = sender.send(load(&request_here, &settings_here));
        return receiver;
    }
    receiver
}

/// The wgpu adapter as iced_wgpu reports it at info level, see
/// `AdapterLog` in main.rs.
pub static SELECTED_ADAPTER: OnceLock<(String, String)> = OnceLock::new();

/// Start-up milestones.
#[derive(Debug)]
pub struct Startup {
    pub clock: Clock,
    pub t_main: Instant,
    pub t_window: Option<Instant>,
    /// When the loaded documents reached the user interface.
    pub t_loaded: Option<Instant>,
    pub fonts: Option<(Instant, Duration)>,
    pub documents: Option<Instant>,
    /// Loading the shown document.
    pub open: Option<Duration>,
    /// Reading settings.toml and the session file.
    pub settings: Duration,
    pub session: Option<Duration>,
    pub renderer_requested: &'static str,
    pub bench: bool,
    pub verbose: bool,
}

impl Startup {
    pub fn measuring(&self) -> bool {
        self.bench || self.verbose
    }

    /// One JSON line with the milestones of the first window.
    /// With `comparison` (`--diff`), `document` is the left side and the
    /// line has the comparison's milestones too.
    pub fn report(
        &self,
        probe: &FrameProbe,
        document: Option<&Document>,
        tabs: usize,
        interface_font: Option<&str>,
        comparison: Option<&ComparisonReport>,
    ) -> String {
        let ms = |at: Option<Instant>| at.map(|at| self.clock.ms(at));
        let duration = |d: Option<Duration>| d.map(|d| d.as_secs_f64() * 1000.0);
        let renderer = probe.renderer.get().unwrap_or("none");
        let ((backend, adapter_name), adapter_source) = adapter(renderer);
        let first_frame = probe.presented.get();
        let mut json = Json::default();
        json.text("renderer", renderer)
            .text("renderer_requested", self.renderer_requested)
            .text("backend", &backend)
            .text("adapter", &adapter_name)
            .text("adapter_source", adapter_source)
            .text("t0", self.clock.source)
            .number("t_main_ms", ms(Some(self.t_main)))
            .number("settings_ms", duration(Some(self.settings)))
            .number("session_ms", duration(self.session))
            .number("t_window_ms", ms(self.t_window))
            .number("t_first_redraw_ms", ms(probe.first_redraw.get()))
            .number("t_fonts_ms", ms(self.fonts.map(|f| f.0)))
            .number("fonts_ms", duration(self.fonts.map(|f| f.1)))
            .number("t_document_ms", ms(self.documents))
            .number("open_ms", duration(self.open))
            .number("t_loaded_ms", ms(self.t_loaded))
            .number("t_first_draw_ms", ms(probe.first_text_draw.get()))
            .number("t_first_frame_ms", ms(first_frame))
            .number("t_editable_ms", ms(first_frame))
            .number("rss_mb", measure::rss_mb())
            .number("file_bytes", file_bytes(document))
            .number("lines", lines(document))
            .number("tabs", Some(tabs as f64))
            .text("font", fonts::EDITOR_FAMILY)
            .text(
                "interface_font",
                interface_font.unwrap_or(fonts::EDITOR_FAMILY),
            )
            .text("os", std::env::consts::OS)
            .text("version", env!("CARGO_PKG_VERSION"));
        if let Some(comparison) = comparison {
            let after_first_frame = first_frame
                .zip(comparison.presented)
                .map(|(first, shown)| shown.saturating_duration_since(first));
            json.number("file_bytes_right", file_bytes(comparison.right))
                .number("lines_right", lines(comparison.right))
                .number("t_compare_requested_ms", ms(comparison.requested))
                .number("t_compared_ms", ms(comparison.compared))
                .number("compare_ms", duration(comparison.took))
                .number("t_differences_frame_ms", ms(comparison.presented))
                .number(
                    "differences_after_first_frame_ms",
                    duration(after_first_frame),
                )
                .number("differences", Some(comparison.differences as f64))
                .flag("exact", comparison.exact);
        }
        json.finish()
    }
}

/// The comparison of `--diff`, for the start-up measurement.
#[derive(Debug, Clone, Copy)]
pub struct ComparisonReport<'a> {
    /// The right side; the report's document is the left one.
    pub right: Option<&'a Document>,
    /// When the texts went to the diff thread.
    pub requested: Option<Instant>,
    /// When its result reached the user interface.
    pub compared: Option<Instant>,
    /// How long the thread took.
    pub took: Option<Duration>,
    /// The first frame with the differences.
    pub presented: Option<Instant>,
    pub differences: usize,
    /// False if the time limit made the differences coarser.
    pub exact: bool,
}

/// The size of a document's file.
fn file_bytes(document: Option<&Document>) -> Option<f64> {
    document
        .and_then(Document::path)
        .and_then(|path| std::fs::metadata(path).ok())
        .map(|meta| meta.len() as f64)
}

fn lines(document: Option<&Document>) -> Option<f64> {
    document.map(|document| document.len_lines() as f64)
}

/// The wgpu adapter and where its name came from.
fn adapter(renderer: &str) -> ((String, String), &'static str) {
    if renderer != "wgpu" {
        return ((String::new(), String::new()), "");
    }
    SELECTED_ADAPTER
        .get()
        .cloned()
        .map(|adapter| (adapter, "log"))
        .or_else(|| probe_wgpu_adapter().map(|adapter| (adapter, "probe")))
        .unwrap_or(((String::new(), String::new()), ""))
}

/// Asks wgpu which adapter it picks with the same settings. Runs after the
/// measurement, so its cost does not count.
fn probe_wgpu_adapter() -> Option<(String, String)> {
    use iced::wgpu;
    let backends = wgpu::Backends::from_env().unwrap_or(wgpu::Backends::all());
    let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor {
        backends,
        ..Default::default()
    });
    let adapter =
        iced::futures::executor::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference:
                wgpu::PowerPreference::from_env().unwrap_or(wgpu::PowerPreference::HighPerformance),
            compatible_surface: None,
            force_fallback_adapter: false,
        }))
        .ok()?;
    let info = adapter.get_info();
    Some((format!("{:?}", info.backend).to_lowercase(), info.name))
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    #[test]
    fn start_up_documents_arrive_in_the_order_they_were_requested() {
        let folder = tempfile::tempdir().expect("temp dir");
        let requests: Vec<LoadRequest> = ["first", "second", "third"]
            .iter()
            .map(|name| {
                let path = folder.path().join(name);
                fs::write(&path, name).expect("write");
                LoadRequest {
                    path: Some(path),
                    ..LoadRequest::default()
                }
            })
            .collect();
        let opened =
            iced::futures::executor::block_on(load_in_background(requests, Settings::default()))
                .expect("loaded");
        let texts: Vec<String> = opened
            .loads
            .into_iter()
            .map(|load| load.document.expect("a text file").contents())
            .collect();
        assert_eq!(texts, ["first", "second", "third"]);
    }
}
