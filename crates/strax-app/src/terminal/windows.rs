//! The pseudo console on Windows: ConPTY (Windows 10 1809 and later). The
//! shell runs attached to a pseudo console that Strax feeds through one
//! pipe and reads through another; ConPTY translates between the console
//! API and the escape sequences the emulator understands.

use std::ffi::{OsStr, c_void};
use std::fs::File;
use std::io;
use std::mem;
use std::os::windows::ffi::OsStrExt;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::ptr;
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;

use windows_sys::Win32::Foundation::HANDLE;
use windows_sys::Win32::System::Console::{
    COORD, ClosePseudoConsole, CreatePseudoConsole, HPCON, ResizePseudoConsole,
};
use windows_sys::Win32::System::Pipes::CreatePipe;
use windows_sys::Win32::System::Threading::{
    CreateProcessW, DeleteProcThreadAttributeList, EXTENDED_STARTUPINFO_PRESENT,
    GetExitCodeProcess, INFINITE, InitializeProcThreadAttributeList,
    PROC_THREAD_ATTRIBUTE_PSEUDOCONSOLE, PROCESS_INFORMATION, STARTF_USESTDHANDLES, STARTUPINFOEXW,
    UpdateProcThreadAttribute, WaitForSingleObject,
};

use super::{Launch, Shell, Size, Spawned};

/// The shell's output.
pub type Output = File;
/// The shell's input.
pub type InputPipe = File;

/// The pseudo console. Closed once, by whoever comes first: the end of the
/// shell (so the reader sees the end of the output) or of the terminal
/// (which ends the shell).
type Console = Arc<Mutex<Option<HPCON>>>;

/// Changes the size of the pseudo console.
pub struct Resizer {
    console: Console,
}

impl Resizer {
    pub fn resize(&self, size: Size) -> io::Result<()> {
        let console = self.console.lock().unwrap_or_else(PoisonError::into_inner);
        let Some(console) = *console else {
            return Ok(());
        };
        // SAFETY: the pseudo console is open: it is closed only after
        // being taken out of the mutex this code holds.
        let result = unsafe { ResizePseudoConsole(console, coord(size)) };
        if result < 0 {
            return Err(io::Error::other(format!(
                "ResizePseudoConsole failed: {result:#010x}"
            )));
        }
        Ok(())
    }
}

/// Waits for the shell to end.
pub struct Waiter {
    process: OwnedHandle,
    console: Console,
}

impl Waiter {
    /// Blocks until the shell ends; its exit code.
    pub fn wait(self) -> Option<i32> {
        let handle = self.process.as_raw_handle();
        let mut code = 0u32;
        // SAFETY: the process handle is open for the life of `self`; the
        // exit code goes to a local.
        let read = unsafe {
            WaitForSingleObject(handle, INFINITE);
            GetExitCodeProcess(handle, &raw mut code)
        };
        // The output pipe ends only when the pseudo console is closed.
        close(&self.console);
        // Exit codes are DWORDs; NTSTATUS values such as 0xC000013A
        // become negative, as cmd.exe shows them.
        (read != 0).then_some(code.cast_signed())
    }
}

/// The running shell.
pub struct Process {
    console: Console,
}

impl Process {
    /// Closes the pseudo console, which ends the programs attached to it.
    /// On a thread of its own: closing waits until the last output has
    /// been read.
    pub fn end(&mut self) {
        let console = Arc::clone(&self.console);
        let closed = thread::Builder::new()
            .name("terminal close".into())
            .spawn(move || close(&console));
        if closed.is_err() {
            close(&self.console);
        }
    }
}

/// Closes the pseudo console unless that happened already.
fn close(console: &Console) {
    let taken = console
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .take();
    if let Some(console) = taken {
        // SAFETY: the handle came from CreatePseudoConsole and, taken out
        // of the mutex, is closed exactly once.
        unsafe { ClosePseudoConsole(console) };
    }
}

/// Starts the shell of `launch` attached to a new pseudo console.
pub(super) fn spawn(launch: &Launch) -> io::Result<Spawned> {
    let (input_read, input_write) = pipe()?;
    let (output_read, output_write) = pipe()?;
    let mut console: HPCON = 0;
    // SAFETY: both pipe handles are open; the new pseudo console is
    // written to a local.
    let result = unsafe {
        CreatePseudoConsole(
            coord(launch.size),
            input_read.as_raw_handle(),
            output_write.as_raw_handle(),
            0,
            &raw mut console,
        )
    };
    if result < 0 {
        return Err(io::Error::other(format!(
            "CreatePseudoConsole failed: {result:#010x}"
        )));
    }
    // The pseudo console holds its own copies of these two.
    drop(input_read);
    drop(output_write);
    let process = start_process(launch, console);
    let console = Console::new(Mutex::new(Some(console)));
    let process = match process {
        Ok(process) => process,
        Err(error) => {
            close(&console);
            return Err(error);
        }
    };
    Ok(Spawned {
        reader: File::from(output_read),
        writer: File::from(input_write),
        resizer: Resizer {
            console: Arc::clone(&console),
        },
        waiter: Waiter {
            process,
            console: Arc::clone(&console),
        },
        process: Process { console },
    })
}

/// An anonymous pipe: the end to read and the end to write.
fn pipe() -> io::Result<(OwnedHandle, OwnedHandle)> {
    let mut read: HANDLE = ptr::null_mut();
    let mut write: HANDLE = ptr::null_mut();
    // SAFETY: CreatePipe writes two handles into the locals; no security
    // attributes, so neither end is inherited.
    let created = unsafe { CreatePipe(&raw mut read, &raw mut write, ptr::null(), 0) };
    if created == 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: CreatePipe succeeded, so both handles are open and owned by
    // nobody else.
    Ok(unsafe {
        (
            OwnedHandle::from_raw_handle(read),
            OwnedHandle::from_raw_handle(write),
        )
    })
}

/// Frees a process thread attribute list when it goes out of scope.
struct AttributeList {
    /// Pointer-aligned storage of the list.
    storage: Vec<usize>,
}

impl AttributeList {
    /// A list with one attribute: the pseudo console.
    fn with_console(console: HPCON) -> io::Result<Self> {
        let mut size = 0usize;
        // SAFETY: with a null list the call only reports the size needed;
        // it fails with ERROR_INSUFFICIENT_BUFFER, as documented.
        unsafe { InitializeProcThreadAttributeList(ptr::null_mut(), 1, 0, &raw mut size) };
        let mut list = Self {
            storage: vec![0; size.div_ceil(mem::size_of::<usize>())],
        };
        // SAFETY: the storage is at least `size` bytes and pointer-aligned.
        if unsafe { InitializeProcThreadAttributeList(list.pointer(), 1, 0, &raw mut size) } == 0 {
            // Nothing to delete: the list was not initialised.
            let error = io::Error::last_os_error();
            list.storage.clear();
            return Err(error);
        }
        // SAFETY: the list is initialised. For this attribute the value is
        // the pseudo console handle itself, as Microsoft's examples pass it.
        let updated = unsafe {
            UpdateProcThreadAttribute(
                list.pointer(),
                0,
                PROC_THREAD_ATTRIBUTE_PSEUDOCONSOLE as usize,
                console as *const c_void,
                mem::size_of::<HPCON>(),
                ptr::null_mut(),
                ptr::null(),
            )
        };
        if updated == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(list)
    }

    fn pointer(&mut self) -> *mut c_void {
        self.storage.as_mut_ptr().cast()
    }
}

impl Drop for AttributeList {
    fn drop(&mut self) {
        if !self.storage.is_empty() {
            // SAFETY: a non-empty storage holds an initialised list.
            unsafe { DeleteProcThreadAttributeList(self.pointer()) };
        }
    }
}

/// Creates the shell's process attached to `console`; its process handle.
fn start_process(launch: &Launch, console: HPCON) -> io::Result<OwnedHandle> {
    let mut attributes = AttributeList::with_console(console)?;
    // SAFETY: STARTUPINFOEXW is plain data; all zero is its empty value.
    let mut startup: STARTUPINFOEXW = unsafe { mem::zeroed() };
    startup.StartupInfo.cb = u32::try_from(mem::size_of::<STARTUPINFOEXW>())
        .map_err(|_| io::Error::other("STARTUPINFOEXW is too large"))?;
    // Null standard handles: the shell must not get those of Strax (a
    // redirected start), only the pseudo console's.
    startup.StartupInfo.dwFlags = STARTF_USESTDHANDLES;
    startup.lpAttributeList = attributes.pointer();
    let mut command_line = command_line(&launch.shell);
    let directory = wide(launch.directory.as_os_str());
    // SAFETY: PROCESS_INFORMATION is plain data; CreateProcessW fills it.
    let mut information: PROCESS_INFORMATION = unsafe { mem::zeroed() };
    // SAFETY: the command line is a mutable, NUL-terminated wide string,
    // as CreateProcessW requires; the folder is NUL-terminated; the start
    // information and its attribute list live until the call returns.
    let created = unsafe {
        CreateProcessW(
            ptr::null(),
            command_line.as_mut_ptr(),
            ptr::null(),
            ptr::null(),
            0,
            EXTENDED_STARTUPINFO_PRESENT,
            ptr::null(),
            directory.as_ptr(),
            &raw const startup.StartupInfo,
            &raw mut information,
        )
    };
    if created == 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: CreateProcessW succeeded and returned two open handles that
    // nothing else owns; the thread handle is not needed.
    unsafe {
        drop(OwnedHandle::from_raw_handle(information.hThread));
        Ok(OwnedHandle::from_raw_handle(information.hProcess))
    }
}

/// The command line of `shell`, quoted the way the C runtime splits it.
fn command_line(shell: &Shell) -> Vec<u16> {
    let mut line = Vec::new();
    for (index, argument) in std::iter::once(&shell.program)
        .chain(&shell.args)
        .enumerate()
    {
        if index > 0 {
            line.push(u16::from(b' '));
        }
        quote(argument, &mut line);
    }
    line.push(0);
    line
}

/// Appends `argument`, in quotes if it has spaces, tabs or quotes; inside
/// quotes, backslashes before a quote are doubled.
fn quote(argument: &OsStr, line: &mut Vec<u16>) {
    let units: Vec<u16> = argument.encode_wide().collect();
    let plain = !units.is_empty()
        && !units.iter().any(|&unit| {
            unit == u16::from(b' ') || unit == u16::from(b'\t') || unit == u16::from(b'"')
        });
    if plain {
        line.extend_from_slice(&units);
        return;
    }
    line.push(u16::from(b'"'));
    let mut backslashes = 0;
    for &unit in &units {
        if unit == u16::from(b'\\') {
            backslashes += 1;
            continue;
        }
        let doubled = if unit == u16::from(b'"') {
            2 * backslashes + 1
        } else {
            backslashes
        };
        line.extend(std::iter::repeat_n(u16::from(b'\\'), doubled));
        backslashes = 0;
        line.push(unit);
    }
    line.extend(std::iter::repeat_n(u16::from(b'\\'), 2 * backslashes));
    line.push(u16::from(b'"'));
}

/// A NUL-terminated wide string.
fn wide(text: &OsStr) -> Vec<u16> {
    text.encode_wide().chain(std::iter::once(0)).collect()
}

fn coord(size: Size) -> COORD {
    COORD {
        X: i16::try_from(size.cols).unwrap_or(i16::MAX),
        Y: i16::try_from(size.rows).unwrap_or(i16::MAX),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(program: &str, args: &[&str]) -> String {
        let shell = Shell {
            program: program.into(),
            args: args.iter().map(Into::into).collect(),
        };
        let mut units = command_line(&shell);
        units.pop();
        String::from_utf16(&units).expect("UTF-16")
    }

    #[test]
    fn programs_with_spaces_are_quoted() {
        assert_eq!(
            line(r"C:\Program Files\PowerShell\7\pwsh.exe", &["-NoLogo"]),
            r#""C:\Program Files\PowerShell\7\pwsh.exe" -NoLogo"#
        );
    }

    #[test]
    fn quotes_and_trailing_backslashes_survive() {
        assert_eq!(line("cmd.exe", &[r#"a "b""#]), r#"cmd.exe "a \"b\"""#);
        assert_eq!(line("cmd.exe", &[r"C:\a b\"]), r#"cmd.exe "C:\a b\\""#);
        assert_eq!(line("cmd.exe", &[""]), r#"cmd.exe """#);
    }
}
