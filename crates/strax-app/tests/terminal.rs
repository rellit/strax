//! A real shell in a real pseudo console (GOAL.md, M17): it starts in the
//! folder it is given, learns its size, follows a resize and reports its
//! end. Unix only; ConPTY needs Windows.
#![cfg(unix)]

use std::path::Path;
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, Instant};

use strax_app::terminal::{Event, Launch, Shell, Size, Terminal};

const PATIENCE: Duration = Duration::from_secs(10);

fn start(folder: &Path, size: Size) -> (Terminal, Receiver<Event>) {
    let (sender, events) = mpsc::channel();
    let notify = Arc::new(move |_id: u64, event: Event| {
        let _ = sender.send(event);
    });
    let launch = Launch {
        shell: Shell {
            program: "/bin/sh".into(),
            args: Vec::new(),
        },
        directory: folder.to_path_buf(),
        size,
    };
    let terminal = Terminal::start(launch, notify).expect("shell starts");
    (terminal, events)
}

/// Waits until the screen shows `text`, taking output as it comes.
fn wait_for(terminal: &Terminal, events: &Receiver<Event>, text: &str) {
    let deadline = Instant::now() + PATIENCE;
    loop {
        if terminal.screen().screen().contents().contains(text) {
            return;
        }
        let left = deadline.saturating_duration_since(Instant::now());
        assert!(
            !left.is_zero(),
            "no {text:?} on the screen:\n{}",
            terminal.screen().screen().contents()
        );
        if let Ok(Event::Output) = events.recv_timeout(left.min(Duration::from_millis(200))) {
            terminal.take_output();
        }
    }
}

#[test]
fn the_shell_starts_in_the_given_folder() {
    let folder = tempfile::tempdir().expect("temporary folder");
    let folder = folder.path().canonicalize().expect("canonical folder");
    let (terminal, events) = start(&folder, Size::new(24, 80));
    terminal.write(b"pwd\r".to_vec());
    wait_for(&terminal, &events, &folder.display().to_string());
}

#[test]
fn the_shell_learns_its_size_and_follows_a_resize() {
    let folder = tempfile::tempdir().expect("temporary folder");
    let (mut terminal, events) = start(folder.path(), Size::new(24, 80));
    terminal.write(b"stty size\r".to_vec());
    wait_for(&terminal, &events, "24 80");
    terminal.resize(Size::new(30, 100));
    terminal.write(b"stty size\r".to_vec());
    wait_for(&terminal, &events, "30 100");
}

#[test]
fn exit_ends_the_shell_with_its_code() {
    let folder = tempfile::tempdir().expect("temporary folder");
    let (terminal, events) = start(folder.path(), Size::new(24, 80));
    terminal.write(b"exit 3\r".to_vec());
    let deadline = Instant::now() + PATIENCE;
    loop {
        let left = deadline.saturating_duration_since(Instant::now());
        match events.recv_timeout(left) {
            Ok(Event::Exited(code)) => {
                assert_eq!(code, Some(3));
                return;
            }
            Ok(Event::Output) => terminal.take_output(),
            Err(error) => panic!("the shell did not end: {error}"),
        }
    }
}

#[test]
fn dropping_the_terminal_ends_the_shell() {
    let folder = tempfile::tempdir().expect("temporary folder");
    let (terminal, events) = start(folder.path(), Size::new(24, 80));
    terminal.write(b"echo ready\r".to_vec());
    wait_for(&terminal, &events, "ready");
    drop(terminal);
    let deadline = Instant::now() + PATIENCE;
    loop {
        let left = deadline.saturating_duration_since(Instant::now());
        match events.recv_timeout(left) {
            Ok(Event::Exited(_)) => return,
            Ok(Event::Output) => {}
            Err(error) => panic!("the shell did not end: {error}"),
        }
    }
}

#[test]
fn colours_and_the_cursor_reach_the_screen() {
    let folder = tempfile::tempdir().expect("temporary folder");
    let (terminal, events) = start(folder.path(), Size::new(24, 80));
    terminal.write(b"printf '\\033[31mred\\033[0m\\n'\r".to_vec());
    wait_for(&terminal, &events, "red\n");
    let screen = terminal.screen();
    let screen = screen.screen();
    let red = (0..24)
        .flat_map(|row| (0..80).map(move |col| (row, col)))
        .filter_map(|(row, col)| screen.cell(row, col))
        .find(|cell| cell.contents() == "r" && cell.fgcolor() == vt100::Color::Idx(1));
    assert!(red.is_some(), "no red r:\n{}", screen.contents());
}
