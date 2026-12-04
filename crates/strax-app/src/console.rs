//! Terminal output of a program that Windows starts without a console.
//!
//! The release build is a GUI program on Windows (`windows_subsystem` in
//! main.rs), so Windows opens no console window for it, not even when it is
//! started from a terminal. Output the user asked for there (help, version,
//! usage errors, `--verbose`, measurements) would be lost; [`attach`] leads
//! it to the terminal. Elsewhere, and in debug builds on Windows, the
//! standard streams lead to the terminal anyway.

/// Leads standard output and standard error to the console of the process
/// that started Strax, such as cmd or PowerShell, where they lead nowhere.
/// A stream redirected into a file or pipe keeps its target. Without a
/// console to attach to (started from Explorer) nothing changes.
///
/// Only for output the user asked for: attached, Strax shares the console
/// of the terminal, and closing the terminal ends it.
#[cfg(windows)]
pub fn attach() {
    use windows_sys::Win32::System::Console::{
        ATTACH_PARENT_PROCESS, AttachConsole, GetStdHandle, STD_ERROR_HANDLE, STD_OUTPUT_HANDLE,
        SetStdHandle,
    };

    let streams = [STD_OUTPUT_HANDLE, STD_ERROR_HANDLE];
    // SAFETY: GetStdHandle takes no pointers and only reads the standard
    // handles of this process.
    let handles = streams.map(|stream| unsafe { GetStdHandle(stream) });
    // Piped, as in `$(strax --version)` or by the measurement harness:
    // nothing to do, and no time spent connecting to a console.
    if handles.iter().all(|&handle| redirected(handle)) {
        return;
    }
    // Fails without a console to attach to and when one is attached already
    // (debug builds); either way the streams stay as they are.
    // SAFETY: AttachConsole takes no pointers.
    if unsafe { AttachConsole(ATTACH_PARENT_PROCESS) } == 0 {
        return;
    }
    // Attaching sets the missing standard handles to the console, and it may
    // replace redirected ones as well: those get their file or pipe back.
    for (stream, handle) in streams.into_iter().zip(handles) {
        if redirected(handle) {
            // SAFETY: `handle` is one of this process's standard handles,
            // which nothing has closed.
            unsafe { SetStdHandle(stream, handle) };
        }
    }
}

/// Does nothing: outside Windows the standard streams lead to the terminal.
#[cfg(not(windows))]
pub fn attach() {}

/// Whether `handle` leads to a file, a pipe or the null device, rather than
/// to a console or nowhere.
#[cfg(windows)]
fn redirected(handle: windows_sys::Win32::Foundation::HANDLE) -> bool {
    use windows_sys::Win32::Foundation::INVALID_HANDLE_VALUE;
    use windows_sys::Win32::System::Console::GetConsoleMode;

    let mut mode = 0;
    !handle.is_null()
        && handle != INVALID_HANDLE_VALUE
        // SAFETY: `mode` is a valid, writable u32; for a handle that is not
        // a console GetConsoleMode fails without writing.
        && unsafe { GetConsoleMode(handle, &mut mode) } == 0
}

#[cfg(all(test, windows))]
mod tests {
    use std::os::windows::io::AsRawHandle;

    use windows_sys::Win32::Foundation::INVALID_HANDLE_VALUE;

    use super::redirected;

    #[test]
    fn a_file_counts_as_redirected() {
        let file = tempfile::tempfile().expect("temporary file");
        assert!(redirected(file.as_raw_handle()));
    }

    #[test]
    fn a_pipe_counts_as_redirected() {
        let (_reader, writer) = std::io::pipe().expect("pipe");
        assert!(redirected(writer.as_raw_handle()));
    }

    #[test]
    fn no_handle_is_not_redirected() {
        assert!(!redirected(std::ptr::null_mut()));
    }

    #[test]
    fn an_invalid_handle_is_not_redirected() {
        assert!(!redirected(INVALID_HANDLE_VALUE));
    }
}
