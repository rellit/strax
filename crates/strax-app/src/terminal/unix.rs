//! The pseudo console on Unix: `openpty`, and the shell as the leader of a
//! new session whose controlling terminal is the PTY, so Ctrl+C reaches
//! the program in front and the shell's job control works.

use std::fs::File;
use std::io;
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::os::unix::process::{CommandExt, ExitStatusExt};
use std::process::{Child, Command, Stdio};
use std::ptr;
use std::sync::{Arc, Mutex, PoisonError};

use super::{Launch, Size, Spawned};

/// The shell's output.
pub type Output = File;
/// The shell's input.
pub type InputPipe = File;

/// Changes the size of the PTY; the shell gets SIGWINCH.
pub struct Resizer {
    master: OwnedFd,
}

impl Resizer {
    pub fn resize(&self, size: Size) -> io::Result<()> {
        let size = window_size(size);
        // SAFETY: TIOCSWINSZ reads a `winsize` through the pointer, which
        // points to a live local value; the descriptor is open because
        // `self` owns it.
        let result = unsafe { libc::ioctl(self.master.as_raw_fd(), libc::TIOCSWINSZ, &size) };
        if result == -1 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }
}

/// Whether the shell has ended and been reaped; its process id may belong
/// to another process from then on.
type Reaped = Arc<Mutex<bool>>;

/// Waits for the shell to end.
pub struct Waiter {
    child: Child,
    reaped: Reaped,
}

impl Waiter {
    /// Blocks until the shell ends; its exit code, or 128 plus the signal
    /// that ended it.
    pub fn wait(mut self) -> Option<i32> {
        // Wait without reaping first: until `reaped` is set the process id
        // stays taken (a zombie), so `Process::end` cannot hit a stranger.
        // Only then is the lock taken, so `Process::end` never waits for
        // the shell.
        let pid = self.child.id();
        loop {
            // SAFETY: `info` is a zeroed `siginfo_t` that waitid fills in;
            // the process id is that of our own child.
            let waited = unsafe {
                let mut info: libc::siginfo_t = std::mem::zeroed();
                libc::waitid(
                    libc::P_PID,
                    pid,
                    &raw mut info,
                    libc::WEXITED | libc::WNOWAIT,
                )
            };
            // Any other error (no such child) lets the reaping below return
            // at once as well.
            if waited == 0 || io::Error::last_os_error().kind() != io::ErrorKind::Interrupted {
                break;
            }
        }
        let mut reaped = self.reaped.lock().unwrap_or_else(PoisonError::into_inner);
        let status = self.child.wait();
        *reaped = true;
        drop(reaped);
        let status = status.ok()?;
        status
            .code()
            .or_else(|| status.signal().map(|signal| 128 + signal))
    }
}

/// The running shell.
pub struct Process {
    pid: libc::pid_t,
    reaped: Reaped,
}

impl Process {
    /// Hangs up on the shell's process group, as closing a terminal window
    /// does; the shell passes the hang-up on to its jobs.
    pub fn end(&mut self) {
        let reaped = self.reaped.lock().unwrap_or_else(PoisonError::into_inner);
        if *reaped {
            return;
        }
        // SAFETY: kill takes plain integers. The shell is not reaped yet
        // (checked under the lock the waiter takes to reap it), so the id
        // is still its own and, as a session leader, its group's.
        unsafe {
            libc::kill(-self.pid, libc::SIGHUP);
            libc::kill(self.pid, libc::SIGHUP);
        }
    }
}

/// Starts the shell of `launch` in a new PTY.
pub(super) fn spawn(launch: &Launch) -> io::Result<Spawned> {
    let (master, slave) = open_pty(launch.size)?;
    let mut command = Command::new(&launch.shell.program);
    command
        .args(&launch.shell.args)
        .current_dir(&launch.directory)
        .env("TERM", "xterm-256color")
        .env("COLORTERM", "truecolor")
        .stdin(Stdio::from(slave.try_clone()?))
        .stdout(Stdio::from(slave.try_clone()?))
        .stderr(Stdio::from(slave));
    // SAFETY: the closure runs in the child between fork and exec. It only
    // calls setsid and ioctl, which are async-signal-safe, and allocates
    // nothing.
    unsafe {
        command.pre_exec(|| {
            // A new session without a controlling terminal …
            if libc::setsid() == -1 {
                return Err(io::Error::last_os_error());
            }
            // … whose controlling terminal becomes the PTY on standard input.
            if libc::ioctl(0, libc::TIOCSCTTY as _, 0) == -1 {
                return Err(io::Error::last_os_error());
            }
            Ok(())
        });
    }
    let child = command.spawn()?;
    let pid = libc::pid_t::try_from(child.id())
        .map_err(|_| io::Error::other("the shell's process id is out of range"))?;
    let reaped = Reaped::default();
    let reader = File::from(master.try_clone()?);
    let resizer = Resizer {
        master: master.try_clone()?,
    };
    Ok(Spawned {
        reader,
        writer: File::from(master),
        resizer,
        waiter: Waiter {
            child,
            reaped: Arc::clone(&reaped),
        },
        process: Process { pid, reaped },
    })
}

/// A new PTY of `size`: master and slave, both closed on exec.
fn open_pty(size: Size) -> io::Result<(OwnedFd, OwnedFd)> {
    let mut master: libc::c_int = -1;
    let mut slave: libc::c_int = -1;
    let mut size = window_size(size);
    // SAFETY: openpty writes two descriptors into the two integers and
    // reads the window size; name and terminal settings are null, which it
    // allows.
    let result = unsafe {
        libc::openpty(
            &raw mut master,
            &raw mut slave,
            ptr::null_mut::<libc::c_char>(),
            ptr::null_mut::<libc::termios>(),
            &raw mut size,
        )
    };
    if result != 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: openpty succeeded, so both are open descriptors that nothing
    // else owns.
    let (master, slave) = unsafe { (OwnedFd::from_raw_fd(master), OwnedFd::from_raw_fd(slave)) };
    close_on_exec(&master)?;
    close_on_exec(&slave)?;
    Ok((master, slave))
}

/// Keeps the descriptor out of the shell: the shell gets the slave as its
/// standard streams only, and never the master.
fn close_on_exec(fd: &OwnedFd) -> io::Result<()> {
    // SAFETY: fcntl on a descriptor `fd` owns, with integer arguments.
    let result = unsafe { libc::fcntl(fd.as_raw_fd(), libc::F_SETFD, libc::FD_CLOEXEC) };
    if result == -1 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

fn window_size(size: Size) -> libc::winsize {
    libc::winsize {
        ws_row: size.rows,
        ws_col: size.cols,
        ws_xpixel: 0,
        ws_ypixel: 0,
    }
}
