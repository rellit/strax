//! The terminal of a tab: a shell in a pseudo console, its screen and the
//! keys it understands (GOAL.md, M17).
//!
//! Nothing here exists before the user opens a terminal. Then a
//! [`Terminal`] starts the shell in a pseudo console (a PTY on Unix, ConPTY
//! on Windows) and three threads: one reads the shell's output and feeds
//! the emulator, one writes keys and size changes to the shell, one waits
//! for the shell to end. The window only locks the screen to draw it and
//! hands keys to the writer, so it never waits for the shell.

pub mod keys;
pub mod palette;
mod replies;
#[cfg(unix)]
mod unix;
#[cfg(windows)]
mod windows;

use std::ffi::OsString;
use std::io::{self, Read, Write};
use std::num::NonZeroU16;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;

use self::replies::Replies;
#[cfg(unix)]
use self::unix as pty;
#[cfg(windows)]
use self::windows as pty;

/// Rows above the screen that the mouse wheel brings back. A cell takes
/// 32 bytes in vt100, so a terminal 120 columns wide keeps at most about
/// 8 MB of output; VS Code keeps 1 000 rows.
pub const SCROLLBACK_ROWS: usize = 2_000;

/// Output is read in pieces of this size; one piece is parsed under the
/// screen lock, so a frame waits at most for one.
const READ_CHUNK: usize = 64 * 1024;

/// The emulator: the screen, its scrollback and what the shell asked for.
pub type Screen = vt100::Parser<Replies>;

/// Rows and columns of a terminal; both at least 1.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Size {
    pub rows: u16,
    pub cols: u16,
}

impl Size {
    /// A size of at least one row and one column.
    pub fn new(rows: u16, cols: u16) -> Self {
        Self {
            rows: rows.max(1),
            cols: cols.max(1),
        }
    }
}

/// The program a terminal runs, with its arguments.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shell {
    pub program: OsString,
    pub args: Vec<OsString>,
}

/// What to start.
#[derive(Debug, Clone)]
pub struct Launch {
    pub shell: Shell,
    pub directory: PathBuf,
    pub size: Size,
}

/// What a terminal reports from its threads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    /// New output is on the screen. Sent once until
    /// [`Terminal::take_output`] is called, however much arrives.
    Output,
    /// The shell has ended, with its exit code if it has one.
    Exited(Option<i32>),
}

/// Receives the events of every terminal: the terminal's id and the event.
/// Called from the terminal's threads.
pub type Notify = Arc<dyn Fn(u64, Event) + Send + Sync>;

/// The folder a tab's terminal starts in: the folder of the tab's `file`,
/// or `home` for a tab without a file (never saved) or whose folder is
/// gone. Without a home folder, the current folder of Strax.
pub fn working_directory(file: Option<&Path>, home: Option<&Path>) -> PathBuf {
    let folder = file.and_then(Path::parent).filter(|folder| folder.is_dir());
    match (folder, home) {
        (Some(folder), _) => folder.to_path_buf(),
        (None, Some(home)) if home.is_dir() => home.to_path_buf(),
        _ => std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")),
    }
}

/// The shell to start: `setting` (`terminal_shell` in settings.toml) if it
/// names a program, else the system's: `$SHELL` or `/bin/sh` on Unix
/// (macOS starts it as a login shell, as Terminal.app does), Windows
/// PowerShell or `%COMSPEC%` on Windows. `variable` reads an environment
/// variable; `exists` tells whether a file is there.
pub fn shell(
    setting: Option<&str>,
    variable: impl Fn(&str) -> Option<OsString>,
    exists: impl Fn(&Path) -> bool,
) -> Shell {
    if let Some(program) = setting.map(str::trim).filter(|program| !program.is_empty()) {
        return Shell {
            program: program.into(),
            args: Vec::new(),
        };
    }
    if cfg!(windows) {
        let powershell = variable("SystemRoot").map(|root| {
            PathBuf::from(root)
                .join("System32")
                .join("WindowsPowerShell")
                .join("v1.0")
                .join("powershell.exe")
        });
        let program = match powershell {
            Some(path) if exists(&path) => path.into_os_string(),
            _ => variable("COMSPEC").unwrap_or_else(|| "cmd.exe".into()),
        };
        return Shell {
            program,
            args: Vec::new(),
        };
    }
    let program = variable("SHELL")
        .filter(|shell| !shell.is_empty())
        .unwrap_or_else(|| "/bin/sh".into());
    let args = if cfg!(target_os = "macos") {
        vec!["-l".into()]
    } else {
        Vec::new()
    };
    Shell { program, args }
}

/// What the writer thread does next.
enum Input {
    Bytes(Vec<u8>),
    Resize(Size),
}

/// A running shell with its screen. Dropping it ends the shell.
pub struct Terminal {
    id: u64,
    screen: Arc<Mutex<Screen>>,
    input: Sender<Input>,
    /// Set by the reader when it reports output, cleared by the window.
    output_reported: Arc<AtomicBool>,
    size: Size,
    directory: PathBuf,
    process: pty::Process,
}

impl std::fmt::Debug for Terminal {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Terminal")
            .field("id", &self.id)
            .field("size", &self.size)
            .field("directory", &self.directory)
            .finish_non_exhaustive()
    }
}

impl Terminal {
    /// Starts `launch.shell` in a pseudo console of `launch.size` in
    /// `launch.directory`. Events go to `notify` with this terminal's id.
    pub fn start(launch: Launch, notify: Notify) -> io::Result<Self> {
        static NEXT_ID: AtomicU64 = AtomicU64::new(1);
        let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        let size = launch.size;
        let spawned = pty::spawn(&launch)?;
        let screen = Arc::new(Mutex::new(vt100::Parser::new_with_callbacks(
            non_zero(size.rows),
            non_zero(size.cols),
            SCROLLBACK_ROWS,
            Replies::default(),
        )));
        let (input, inputs) = mpsc::channel();
        let output_reported = Arc::new(AtomicBool::new(false));
        let resizer = spawned.resizer;
        thread::Builder::new()
            .name(format!("terminal {id} writer"))
            .spawn(move || write_loop(spawned.writer, &inputs, &resizer))?;
        let reader = Reader {
            id,
            screen: Arc::clone(&screen),
            replies: input.clone(),
            output_reported: Arc::clone(&output_reported),
            notify: Arc::clone(&notify),
        };
        thread::Builder::new()
            .name(format!("terminal {id} reader"))
            .spawn(move || reader.run(spawned.reader))?;
        let waiter = spawned.waiter;
        thread::Builder::new()
            .name(format!("terminal {id} waiter"))
            .spawn(move || notify(id, Event::Exited(waiter.wait())))?;
        Ok(Self {
            id,
            screen,
            input,
            output_reported,
            size,
            directory: launch.directory,
            process: spawned.process,
        })
    }

    /// Tells this terminal's events apart from those of others.
    pub fn id(&self) -> u64 {
        self.id
    }

    /// The folder the shell started in.
    pub fn directory(&self) -> &Path {
        &self.directory
    }

    /// The size the shell was last told.
    pub fn size(&self) -> Size {
        self.size
    }

    /// The screen, locked; the reader waits while it is held, so hold it
    /// only to draw or to read a selection.
    pub fn screen(&self) -> MutexGuard<'_, Screen> {
        self.screen.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The window has seen the output so far; the next output is reported
    /// again.
    pub fn take_output(&self) {
        self.output_reported.store(false, Ordering::Release);
    }

    /// Sends bytes to the shell, as if typed. Typing scrolls back to the
    /// bottom of the screen.
    pub fn write(&self, bytes: Vec<u8>) {
        if bytes.is_empty() {
            return;
        }
        self.screen().screen_mut().set_scrollback(0);
        // A send fails only after the shell has ended; the window closes
        // the terminal then anyway.
        let _ = self.input.send(Input::Bytes(bytes));
    }

    /// Pastes text: line breaks become Enter, and inside "bracketed paste"
    /// (which the shell asks for) the text is marked as pasted.
    pub fn paste(&self, text: &str) {
        let bracketed = self.screen().screen().bracketed_paste();
        self.write(keys::paste(text, bracketed));
    }

    /// Gives the shell another size; the screen follows at once.
    pub fn resize(&mut self, size: Size) {
        if size == self.size {
            return;
        }
        self.size = size;
        self.screen()
            .set_size(non_zero(size.rows), non_zero(size.cols));
        let _ = self.input.send(Input::Resize(size));
    }

    /// Scrolls the view `rows` up into the scrollback (negative: down),
    /// within what there is.
    pub fn scroll(&self, rows: i32) {
        let mut screen = self.screen();
        let screen = screen.screen_mut();
        let current = screen.scrollback();
        let wanted = if rows >= 0 {
            current.saturating_add(rows.unsigned_abs() as usize)
        } else {
            current.saturating_sub(rows.unsigned_abs() as usize)
        };
        // vt100 limits the offset to the rows it has.
        screen.set_scrollback(wanted);
    }

    /// Ends the shell now (closing a tab ends its terminal).
    pub fn end(&mut self) {
        self.process.end();
    }
}

impl Drop for Terminal {
    fn drop(&mut self) {
        self.process.end();
    }
}

/// A row or column count for the emulator, which needs at least one.
fn non_zero(count: u16) -> NonZeroU16 {
    NonZeroU16::new(count).unwrap_or(NonZeroU16::MIN)
}

/// What the reader thread needs besides the output.
struct Reader {
    id: u64,
    screen: Arc<Mutex<Screen>>,
    /// Answers to the shell's questions go back through the writer.
    replies: Sender<Input>,
    output_reported: Arc<AtomicBool>,
    notify: Notify,
}

impl Reader {
    /// Parses output until the pseudo console closes.
    fn run(self, mut output: impl Read) {
        let mut buffer = vec![0; READ_CHUNK];
        loop {
            let read = match output.read(&mut buffer) {
                Ok(0) => break,
                Ok(read) => read,
                Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                // EIO on Linux once the shell and its children are gone.
                Err(_) => break,
            };
            let replies = {
                let mut screen = self.screen.lock().unwrap_or_else(PoisonError::into_inner);
                screen.process(&buffer[..read]);
                screen.callbacks_mut().take()
            };
            if !replies.is_empty() {
                let _ = self.replies.send(Input::Bytes(replies));
            }
            if !self.output_reported.swap(true, Ordering::AcqRel) {
                (self.notify)(self.id, Event::Output);
            }
        }
    }
}

/// Writes keys and applies size changes until the terminal is dropped.
fn write_loop(mut writer: impl Write, inputs: &Receiver<Input>, resizer: &pty::Resizer) {
    while let Ok(input) = inputs.recv() {
        let written = match input {
            Input::Bytes(bytes) => writer.write_all(&bytes).and_then(|()| writer.flush()),
            Input::Resize(size) => resizer.resize(size),
        };
        if written.is_err() {
            break;
        }
    }
}

/// A started shell, as the platform code returns it.
struct Spawned {
    reader: pty::Output,
    writer: pty::InputPipe,
    resizer: pty::Resizer,
    waiter: pty::Waiter,
    process: pty::Process,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn no_variables(_: &str) -> Option<OsString> {
        None
    }

    #[test]
    fn a_saved_file_starts_its_terminal_in_its_folder() {
        let folder = tempfile::tempdir().expect("temporary folder");
        let file = folder.path().join("notes.txt");
        let home = tempfile::tempdir().expect("home");
        assert_eq!(
            working_directory(Some(&file), Some(home.path())),
            folder.path()
        );
    }

    #[test]
    fn an_unsaved_tab_starts_its_terminal_at_home() {
        let home = tempfile::tempdir().expect("home");
        assert_eq!(working_directory(None, Some(home.path())), home.path());
    }

    #[test]
    fn a_file_whose_folder_is_gone_starts_at_home() {
        let home = tempfile::tempdir().expect("home");
        let gone = home.path().join("gone").join("file.txt");
        assert_eq!(
            working_directory(Some(&gone), Some(home.path())),
            home.path()
        );
    }

    #[test]
    fn the_setting_names_the_shell() {
        let shell = shell(Some(" /usr/bin/fish "), no_variables, |_| false);
        assert_eq!(shell.program, OsString::from("/usr/bin/fish"));
        assert!(shell.args.is_empty());
    }

    #[test]
    fn an_empty_setting_means_the_system_shell() {
        let variables = |name: &str| match name {
            "SHELL" => Some(OsString::from("/bin/zsh")),
            "COMSPEC" => Some(OsString::from(r"C:\Windows\System32\cmd.exe")),
            _ => None,
        };
        let shell = shell(Some(""), variables, |_| false);
        if cfg!(windows) {
            assert_eq!(
                shell.program,
                OsString::from(r"C:\Windows\System32\cmd.exe")
            );
        } else {
            assert_eq!(shell.program, OsString::from("/bin/zsh"));
            assert_eq!(shell.args.is_empty(), !cfg!(target_os = "macos"));
        }
    }

    #[test]
    fn without_a_shell_variable_unix_uses_bin_sh() {
        let shell = shell(None, no_variables, |_| false);
        if cfg!(windows) {
            assert_eq!(shell.program, OsString::from("cmd.exe"));
        } else {
            assert_eq!(shell.program, OsString::from("/bin/sh"));
        }
    }

    #[test]
    fn windows_prefers_powershell_when_it_is_there() {
        let variables = |name: &str| match name {
            "SystemRoot" => Some(OsString::from(r"C:\Windows")),
            _ => None,
        };
        let shell = shell(None, variables, |_| true);
        if cfg!(windows) {
            assert!(shell.program.to_string_lossy().ends_with("powershell.exe"));
        }
    }

    #[test]
    fn a_size_has_at_least_one_row_and_column() {
        assert_eq!(Size::new(0, 0), Size { rows: 1, cols: 1 });
    }
}
