//! Single instance: a second start hands its files to the running Strax and
//! quits (docs/KONZEPT-LANG.md, "Schneller Start durch Single-Instance").
//!
//! Only the standard library is used. The running instance listens on
//! 127.0.0.1 at a port the system picks and writes port and a random token
//! into a file only its user can read. A second start reads that file,
//! connects, sends the token and its paths, and waits for two answers:
//! `ACCEPTED` as soon as the request is valid, `OPENED` once the tabs are
//! shown. A file whose port refuses the connection is left over from a crash;
//! the second start then runs on its own and replaces the file later.

use std::fmt;
use std::fs;
use std::io::{self, Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use crate::random::random_hex;

/// Most paths one request may carry.
pub const MAX_PATHS: usize = 4096;
/// Longest path in bytes.
pub const MAX_PATH_BYTES: usize = 64 * 1024;

const MAGIC: &[u8; 6] = b"STRAX1";
/// Random bytes in the token; it is sent as twice as many hex digits.
const TOKEN_BYTES: usize = 16;
const ACCEPTED: &[u8] = b"ACCEPTED\n";
const OPENED: &[u8] = b"OPENED\n";
/// How long the running instance waits for a request to arrive completely.
const REQUEST_TIMEOUT: Duration = Duration::from_secs(2);

/// How to reach a running instance: the content of the instance file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Contact {
    pub port: u16,
    pub token: String,
}

impl Contact {
    /// The file content: port and token on one line.
    pub fn to_text(&self) -> String {
        format!("{} {}\n", self.port, self.token)
    }

    /// Reads [`Contact::to_text`]; `None` for anything else.
    pub fn parse(text: &str) -> Option<Self> {
        let mut parts = text.split_whitespace();
        let port = parts.next()?.parse().ok()?;
        let token = parts.next()?;
        let valid = token.len() == TOKEN_BYTES * 2 && token.bytes().all(|b| b.is_ascii_hexdigit());
        (valid && parts.next().is_none()).then(|| Self {
            port,
            token: token.to_string(),
        })
    }
}

/// Writes the instance file so that only its owner can read it (0600 on
/// Unix; on Windows the user's profile folder already belongs to the user).
pub fn write_contact(path: &Path, contact: &Contact) -> io::Result<()> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    let temporary = path.with_extension(format!("{}.tmp", std::process::id()));
    let mut options = fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let written = options
        .open(&temporary)
        .and_then(|mut file| file.write_all(contact.to_text().as_bytes()))
        .and_then(|()| fs::rename(&temporary, path));
    if written.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    written
}

/// Reads the instance file; `None` if there is none or it is damaged.
pub fn read_contact(path: &Path) -> Option<Contact> {
    Contact::parse(&fs::read_to_string(path).ok()?)
}

/// Deletes the instance file if it still names this instance (another one
/// may have taken over since).
pub fn remove_contact(path: &Path, contact: &Contact) {
    if read_contact(path).as_ref() == Some(contact) {
        let _ = fs::remove_file(path);
    }
}

/// Why a request was refused.
#[derive(Debug)]
pub enum ProtocolError {
    Io(io::Error),
    /// The data does not start like a Strax request.
    NotStrax,
    WrongToken,
    /// More paths or longer paths than allowed.
    TooLarge,
    /// A path that is not valid on this system.
    BadPath,
}

impl fmt::Display for ProtocolError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(f, "{error}"),
            Self::NotStrax => write!(f, "not a Strax request"),
            Self::WrongToken => write!(f, "wrong token"),
            Self::TooLarge => write!(f, "too many or too long paths"),
            Self::BadPath => write!(f, "a path is not valid on this system"),
        }
    }
}

impl From<io::Error> for ProtocolError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

/// A request: `STRAX1`, the token, the number of paths (u32, little
/// endian) and each path as its length in bytes (u32) and its bytes.
/// Paths are sent exactly as the system stores them (bytes on Unix, UTF-16
/// on Windows), so no file name is lost on the way.
pub fn encode_request(token: &str, paths: &[PathBuf]) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(64 + paths.len() * 64);
    bytes.extend_from_slice(MAGIC);
    bytes.extend_from_slice(token.as_bytes());
    bytes.extend_from_slice(&(paths.len() as u32).to_le_bytes());
    for path in paths {
        let encoded = path_bytes(path);
        bytes.extend_from_slice(&(encoded.len() as u32).to_le_bytes());
        bytes.extend_from_slice(&encoded);
    }
    bytes
}

/// Stands first in the paths of a request for `--diff`. No file system
/// allows a NUL in a path, so no file is mistaken for it.
const DIFF_MARKER: &str = "\0diff";

/// The paths of a request that compares two files (`--diff a b`).
pub fn diff_request(files: &[PathBuf; 2]) -> Vec<PathBuf> {
    let [left, right] = files.clone();
    vec![PathBuf::from(DIFF_MARKER), left, right]
}

/// The two files of a request made by [`diff_request`]; `None` for files
/// to open.
pub fn diff_files(paths: &[PathBuf]) -> Option<[PathBuf; 2]> {
    match paths {
        [marker, left, right] if marker.as_os_str() == DIFF_MARKER => {
            Some([left.clone(), right.clone()])
        }
        _ => None,
    }
}

/// Reads one request and checks its token.
pub fn read_request(reader: &mut impl Read, token: &str) -> Result<Vec<PathBuf>, ProtocolError> {
    let mut magic = [0; MAGIC.len()];
    reader.read_exact(&mut magic)?;
    if &magic != MAGIC {
        return Err(ProtocolError::NotStrax);
    }
    let mut sent_token = vec![0; TOKEN_BYTES * 2];
    reader.read_exact(&mut sent_token)?;
    if !same_secret(&sent_token, token.as_bytes()) {
        return Err(ProtocolError::WrongToken);
    }
    let count = read_u32(reader)? as usize;
    if count > MAX_PATHS {
        return Err(ProtocolError::TooLarge);
    }
    let mut paths = Vec::with_capacity(count);
    for _ in 0..count {
        let len = read_u32(reader)? as usize;
        if len > MAX_PATH_BYTES {
            return Err(ProtocolError::TooLarge);
        }
        let mut encoded = vec![0; len];
        reader.read_exact(&mut encoded)?;
        paths.push(path_from_bytes(encoded).ok_or(ProtocolError::BadPath)?);
    }
    Ok(paths)
}

fn read_u32(reader: &mut impl Read) -> io::Result<u32> {
    let mut bytes = [0; 4];
    reader.read_exact(&mut bytes)?;
    Ok(u32::from_le_bytes(bytes))
}

/// Compares without stopping at the first difference, so the time taken
/// tells nothing about the token.
fn same_secret(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a.iter().zip(b).fold(0, |acc, (x, y)| acc | (x ^ y)) == 0
}

#[cfg(unix)]
fn path_bytes(path: &Path) -> Vec<u8> {
    use std::os::unix::ffi::OsStrExt;
    path.as_os_str().as_bytes().to_vec()
}

#[cfg(unix)]
fn path_from_bytes(bytes: Vec<u8>) -> Option<PathBuf> {
    use std::os::unix::ffi::OsStringExt;
    Some(PathBuf::from(std::ffi::OsString::from_vec(bytes)))
}

#[cfg(windows)]
fn path_bytes(path: &Path) -> Vec<u8> {
    use std::os::windows::ffi::OsStrExt;
    path.as_os_str()
        .encode_wide()
        .flat_map(u16::to_le_bytes)
        .collect()
}

#[cfg(windows)]
fn path_from_bytes(bytes: Vec<u8>) -> Option<PathBuf> {
    use std::os::windows::ffi::OsStringExt;
    if bytes.len() % 2 != 0 {
        return None;
    }
    let wide: Vec<u16> = bytes
        .chunks_exact(2)
        .map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
        .collect();
    Some(PathBuf::from(std::ffi::OsString::from_wide(&wide)))
}

#[cfg(not(any(unix, windows)))]
fn path_bytes(path: &Path) -> Vec<u8> {
    path.to_string_lossy().into_owned().into_bytes()
}

#[cfg(not(any(unix, windows)))]
fn path_from_bytes(bytes: Vec<u8>) -> Option<PathBuf> {
    String::from_utf8(bytes).ok().map(PathBuf::from)
}

/// How long a second start waits.
#[derive(Debug, Clone, Copy)]
pub struct Timeouts {
    /// For the connection.
    pub connect: Duration,
    /// For `ACCEPTED`; without it the second start runs on its own.
    pub accept: Duration,
    /// For `OPENED`; the request is delivered either way.
    pub open: Duration,
}

impl Default for Timeouts {
    fn default() -> Self {
        Self {
            connect: Duration::from_millis(500),
            accept: Duration::from_secs(2),
            open: Duration::from_secs(10),
        }
    }
}

/// What became of a second start's request.
#[derive(Debug, PartialEq, Eq)]
pub enum Handoff {
    /// The running instance took the paths; `opened` says whether it also
    /// reported the tabs as shown.
    Delivered { opened: bool },
    /// No running instance took the request; the reason is for `--verbose`.
    NoInstance(String),
}

/// Sends absolute `paths` to the instance named in `contact_file`.
pub fn hand_off(contact_file: &Path, paths: &[PathBuf], timeouts: Timeouts) -> Handoff {
    let Some(contact) = read_contact(contact_file) else {
        return Handoff::NoInstance("no instance file".into());
    };
    let address = SocketAddr::from((Ipv4Addr::LOCALHOST, contact.port));
    let mut stream = match TcpStream::connect_timeout(&address, timeouts.connect) {
        Ok(stream) => stream,
        Err(error) => return Handoff::NoInstance(format!("stale instance file ({error})")),
    };
    let _ = stream.set_nodelay(true);
    let sent = stream
        .write_all(&encode_request(&contact.token, paths))
        .and_then(|()| expect(&mut stream, ACCEPTED, timeouts.accept));
    if let Err(error) = sent {
        return Handoff::NoInstance(format!("the instance did not accept ({error})"));
    }
    let opened = expect(&mut stream, OPENED, timeouts.open).is_ok();
    Handoff::Delivered { opened }
}

fn expect(stream: &mut TcpStream, answer: &[u8], timeout: Duration) -> io::Result<()> {
    stream.set_read_timeout(Some(timeout))?;
    let mut received = vec![0; answer.len()];
    stream.read_exact(&mut received)?;
    if received == answer {
        Ok(())
    } else {
        Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "unexpected answer",
        ))
    }
}

/// The listening side of a running instance.
#[derive(Debug)]
pub struct Server {
    listener: TcpListener,
    contact: Contact,
}

/// Paths a second start handed over. Call [`Request::opened`] once their
/// tabs are shown; dropping the request also lets the second start finish.
#[derive(Debug)]
pub struct Request {
    pub paths: Vec<PathBuf>,
    stream: TcpStream,
}

impl Request {
    /// Tells the second start that the tabs are shown.
    pub fn opened(mut self) {
        let _ = self.stream.write_all(OPENED);
    }
}

impl Server {
    /// Listens on 127.0.0.1 at a port the system picks, with a new token.
    pub fn bind() -> io::Result<Self> {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
        let port = listener.local_addr()?.port();
        Ok(Self {
            listener,
            contact: Contact {
                port,
                token: random_hex(TOKEN_BYTES),
            },
        })
    }

    /// What goes into the instance file.
    pub fn contact(&self) -> &Contact {
        &self.contact
    }

    /// Accepts requests on a thread of its own and hands each valid one to
    /// `deliver`, after answering `ACCEPTED`. Stops when `deliver` returns
    /// false (the application is gone).
    pub fn serve(
        self,
        mut deliver: impl FnMut(Request) -> bool + Send + 'static,
    ) -> io::Result<JoinHandle<()>> {
        thread::Builder::new()
            .name("single-instance".into())
            .spawn(move || {
                for stream in self.listener.incoming() {
                    let Ok(stream) = stream else {
                        continue;
                    };
                    match accept(stream, &self.contact.token) {
                        Ok(request) => {
                            if !deliver(request) {
                                return;
                            }
                        }
                        Err(error) => log::warn!("single-instance request refused: {error}"),
                    }
                }
            })
    }
}

fn accept(mut stream: TcpStream, token: &str) -> Result<Request, ProtocolError> {
    stream.set_read_timeout(Some(REQUEST_TIMEOUT))?;
    stream.set_write_timeout(Some(REQUEST_TIMEOUT))?;
    let _ = stream.set_nodelay(true);
    let paths = read_request(&mut stream, token)?;
    stream.write_all(ACCEPTED)?;
    Ok(Request { paths, stream })
}
