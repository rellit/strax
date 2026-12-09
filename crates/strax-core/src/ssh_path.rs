//! Files on a server, named `ssh://[user@]host[:port]/path` (GOAL.md,
//! M22). Strax fetches such a file with the system's `sftp` into a copy on
//! this computer, the text is edited there, and saving sends the copy back.
//! This module reads the names, places the copies so that every file has
//! its own, finds the file of a copy again, writes the arguments of `sftp`
//! commands and turns what `sftp` complains about into a sentence.
//!
//! The rules are strict on purpose: a name comes from a link or a command
//! line, and nothing in it may become an option of `ssh` or a path outside
//! the folder of the copies.

use std::fmt;
use std::path::{Component, Path, PathBuf};

/// A file on a server.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SshPath {
    user: Option<String>,
    /// A name or address as ssh takes it; an IPv6 address without brackets.
    host: String,
    port: Option<u16>,
    /// Below the home folder on the server instead of the root.
    in_home: bool,
    /// The parts of the path, each non-empty, none `.` or `..`.
    parts: Vec<String>,
}

/// Why a text is no file on a server.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SshPathError {
    /// It does not start with `ssh://` or `sftp://`.
    NotSsh,
    NoHost,
    /// The host has characters a host name cannot have.
    BadHost,
    BadUser,
    BadPort,
    /// No file is named, only a folder.
    NoFile,
    /// The path has a part `.` or `..`, or a character Strax does not send
    /// to a server (line breaks, backslashes, a bad `%` escape).
    BadPath,
}

impl fmt::Display for SshPathError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::NotSsh => "not an ssh:// address",
            Self::NoHost => "the server is missing",
            Self::BadHost => "the server name has characters a host name cannot have",
            Self::BadUser => "the user name has characters it cannot have",
            Self::BadPort => "the port is not a number from 1 to 65535",
            Self::NoFile => "no file is named, only a folder",
            Self::BadPath => "the path has . or .., a line break, a backslash or a broken % escape",
        })
    }
}

impl std::error::Error for SshPathError {}

impl SshPath {
    /// Reads `ssh://[user@]host[:port]/path` or the same with `sftp://`.
    /// `/~/path` is below the home folder on the server. `%` escapes in the
    /// path are decoded; an IPv6 address stands in brackets.
    pub fn parse(text: &str) -> Result<Self, SshPathError> {
        let rest = strip_scheme(text.trim()).ok_or(SshPathError::NotSsh)?;
        // Without a path, the server alone (`ssh://server`) names no file.
        let (authority, path) = rest.split_once('/').unwrap_or((rest, ""));
        let (user, host, port) = parse_authority(authority)?;
        let path = percent_decode(path).ok_or(SshPathError::BadPath)?;
        if path.contains(['\\', '\n', '\r', '\0']) {
            return Err(SshPathError::BadPath);
        }
        let (in_home, path) = match path.strip_prefix('~') {
            Some(rest) if rest.is_empty() || rest.starts_with('/') => (true, rest.to_string()),
            _ => (false, path),
        };
        if path.ends_with('/') || path.is_empty() {
            return Err(SshPathError::NoFile);
        }
        let parts: Vec<String> = path
            .split('/')
            .filter(|part| !part.is_empty())
            .map(str::to_string)
            .collect();
        if parts.is_empty() {
            return Err(SshPathError::NoFile);
        }
        if parts.iter().any(|part| part == "." || part == "..") {
            return Err(SshPathError::BadPath);
        }
        Ok(Self {
            user,
            host,
            port,
            in_home,
            parts,
        })
    }

    /// The server's name or address as it was written.
    pub fn host(&self) -> &str {
        &self.host
    }

    pub fn port(&self) -> Option<u16> {
        self.port
    }

    /// `[user@]host` as `ssh` and `sftp` take it, an IPv6 address in
    /// brackets.
    pub fn destination(&self) -> String {
        let host = if self.host.contains(':') {
            format!("[{}]", self.host)
        } else {
            self.host.clone()
        };
        match &self.user {
            Some(user) => format!("{user}@{host}"),
            None => host,
        }
    }

    /// The path as `sftp` takes it: from the root, or relative, which is
    /// below the home folder.
    pub fn remote_path(&self) -> String {
        let joined = self.parts.join("/");
        if self.in_home {
            joined
        } else {
            format!("/{joined}")
        }
    }

    /// The name of the file, the last part of the path.
    pub fn file_name(&self) -> &str {
        // `parse` and `from_copy_path` keep at least one part.
        self.parts.last().map_or("", String::as_str)
    }

    /// The server and the folder of the file, as the status bar shows it:
    /// `server:/etc/nginx`, `server:~/notes`, `server:~` for a file right in
    /// the home folder.
    pub fn folder_label(&self) -> String {
        let folder = self.parts[..self.parts.len().saturating_sub(1)].join("/");
        match (self.in_home, folder.is_empty()) {
            (true, true) => format!("{}:~", self.host),
            (true, false) => format!("{}:~/{folder}", self.host),
            (false, _) => format!("{}:/{folder}", self.host),
        }
    }

    /// The server and the last folder of the file, for a narrow place like
    /// the window's header: `server:…/nginx`; a folder right below the root
    /// or the home folder in full, as `server:/etc` or `server:~/notes`.
    pub fn short_folder_label(&self) -> String {
        let folders = &self.parts[..self.parts.len().saturating_sub(1)];
        match folders {
            [_, .., last] => format!("{}:…/{last}", self.host),
            _ => self.folder_label(),
        }
    }

    /// Where the copy of this file lies below `root`: a folder for the user,
    /// server and port, `~` for the home folder, then the parts of the path.
    /// Characters a file name cannot have on some system are `%` escapes.
    pub fn copy_path(&self, root: &Path) -> PathBuf {
        let mut path = root.join(file_name_part(&self.authority()));
        if self.in_home {
            path.push("~");
        }
        for part in &self.parts {
            path.push(file_name_part(part));
        }
        path
    }

    /// The file whose copy is `path` below `root`; `None` for any other
    /// path.
    pub fn from_copy_path(root: &Path, path: &Path) -> Option<Self> {
        let relative = path.strip_prefix(root).ok()?;
        let mut parts = Vec::new();
        for component in relative.components() {
            let Component::Normal(part) = component else {
                return None;
            };
            parts.push(decode_file_name_part(part.to_str()?)?);
        }
        let mut parts = parts.into_iter();
        let authority = parts.next()?;
        let mut rest: Vec<String> = parts.collect();
        let in_home = rest.first().is_some_and(|part| part == "~");
        if in_home {
            rest.remove(0);
        }
        let (user, host, port) = parse_authority(&authority).ok()?;
        let candidate = Self {
            user,
            host,
            port,
            in_home,
            parts: rest,
        };
        // The same rules as for a typed name.
        (Self::parse(&candidate.to_string()).ok()? == candidate).then_some(candidate)
    }

    /// `user@host:port` without brackets, for the folder of the copies.
    fn authority(&self) -> String {
        let mut text = String::new();
        if let Some(user) = &self.user {
            text.push_str(user);
            text.push('@');
        }
        if self.host.contains(':') {
            text.push('[');
            text.push_str(&self.host);
            text.push(']');
        } else {
            text.push_str(&self.host);
        }
        if let Some(port) = self.port {
            text.push_str(&format!(":{port}"));
        }
        text
    }
}

/// `ssh://user@host:port/path`, `/~/` for the home folder; `%` and
/// spaces in the path are escaped.
impl fmt::Display for SshPath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "ssh://{}/", self.authority())?;
        if self.in_home {
            f.write_str("~/")?;
        }
        let path = self.parts.join("/");
        f.write_str(&path.replace('%', "%25").replace(' ', "%20"))
    }
}

fn strip_scheme(text: &str) -> Option<&str> {
    ["ssh://", "sftp://"].iter().find_map(|scheme| {
        let head = text.get(..scheme.len())?;
        head.eq_ignore_ascii_case(scheme)
            .then(|| &text[scheme.len()..])
    })
}

type Authority = (Option<String>, String, Option<u16>);

/// `[user@]host[:port]`, the host as a name or `[IPv6]`.
fn parse_authority(authority: &str) -> Result<Authority, SshPathError> {
    let (user, host_port) = match authority.rsplit_once('@') {
        Some((user, rest)) => (Some(user), rest),
        None => (None, authority),
    };
    if let Some(user) = user
        && (user.is_empty()
            || user.starts_with('-')
            || user
                .chars()
                .any(|c| c.is_whitespace() || c.is_control() || matches!(c, ':' | '/' | '@')))
    {
        return Err(SshPathError::BadUser);
    }
    let (host, port) = if let Some(rest) = host_port.strip_prefix('[') {
        let (address, after) = rest.split_once(']').ok_or(SshPathError::BadHost)?;
        if address.is_empty()
            || !address
                .chars()
                .all(|c| c.is_ascii_hexdigit() || matches!(c, ':' | '.'))
        {
            return Err(SshPathError::BadHost);
        }
        let port = match after {
            "" => None,
            _ => Some(after.strip_prefix(':').ok_or(SshPathError::BadHost)?),
        };
        (address, port)
    } else {
        match host_port.split_once(':') {
            Some((host, port)) => (host, Some(port)),
            None => (host_port, None),
        }
    };
    if host.is_empty() {
        return Err(SshPathError::NoHost);
    }
    let name_like = !host_port.starts_with('[');
    if name_like
        && (host.starts_with(['-', '.'])
            || !host
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '.' | '_')))
    {
        return Err(SshPathError::BadHost);
    }
    let port = match port {
        None => None,
        Some(port) => match port.parse::<u16>() {
            Ok(0) | Err(_) => return Err(SshPathError::BadPort),
            Ok(port) => Some(port),
        },
    };
    Ok((user.map(str::to_string), host.to_string(), port))
}

/// `%XX` escapes decoded; `None` for a broken escape or bytes that are no
/// UTF-8.
fn percent_decode(text: &str) -> Option<String> {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' {
            let hex = text.get(index + 1..index + 3)?;
            out.push(u8::from_str_radix(hex, 16).ok()?);
            index += 3;
        } else {
            out.push(bytes[index]);
            index += 1;
        }
    }
    String::from_utf8(out).ok()
}

/// Names Windows keeps for devices, with or without an extension.
const DEVICE_NAMES: &[&str] = &[
    "con", "prn", "aux", "nul", "com1", "com2", "com3", "com4", "com5", "com6", "com7", "com8",
    "com9", "lpt1", "lpt2", "lpt3", "lpt4", "lpt5", "lpt6", "lpt7", "lpt8", "lpt9",
];

/// A part of a path as a file name every system takes: `%`, characters
/// Windows forbids, control characters, a dot or space at the end and the
/// first letter of a device name are `%` escapes.
fn file_name_part(part: &str) -> String {
    let stem = part.split('.').next().unwrap_or(part).to_ascii_lowercase();
    let device = DEVICE_NAMES.contains(&stem.as_str());
    let last = part.chars().count().saturating_sub(1);
    let mut out = String::with_capacity(part.len());
    for (index, c) in part.chars().enumerate() {
        let escape = matches!(
            c,
            '%' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' | '/'
        ) || c.is_control()
            || (index == last && matches!(c, '.' | ' '))
            || (index == 0 && device);
        if escape {
            let mut buffer = [0; 4];
            for byte in c.encode_utf8(&mut buffer).bytes() {
                out.push_str(&format!("%{byte:02X}"));
            }
        } else {
            out.push(c);
        }
    }
    out
}

/// The part of a path that [`file_name_part`] made a file name of.
fn decode_file_name_part(name: &str) -> Option<String> {
    percent_decode(name)
}

/// `text` as one argument of an `sftp` batch command: in single quotes, a
/// quote in it escaped. `None` for a line break, a NUL or a backslash,
/// which sftp would read differently.
pub fn sftp_argument(text: &str) -> Option<String> {
    if text.contains(['\n', '\r', '\0', '\\']) {
        return None;
    }
    Some(format!("'{}'", text.replace('\'', "\\'")))
}

/// What `sftp` wrote to its error output, as a sentence for the user. Known
/// failures get advice; otherwise the last line says it.
pub fn sftp_failure(errors: &str, host: &str) -> String {
    let all = errors.to_ascii_lowercase();
    if all.contains("host key verification failed") {
        return format!(
            "{host} is not a known server yet. Connect once with \"ssh {host}\" in a terminal and confirm its key."
        );
    }
    if all.contains("permission denied (") {
        return format!(
            "{host} did not accept the sign-in. Strax signs in with your SSH keys or the SSH agent, not with a password."
        );
    }
    if all.contains("could not resolve hostname") {
        return format!("Server {host} not found.");
    }
    if [
        "connection refused",
        "timed out",
        "no route to host",
        "network is unreachable",
    ]
    .iter()
    .any(|reason| all.contains(reason))
    {
        return format!("{host} did not answer.");
    }
    errors
        .lines()
        .rev()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .map_or_else(|| format!("sftp to {host} failed."), str::to_string)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(text: &str) -> SshPath {
        SshPath::parse(text).unwrap_or_else(|error| panic!("{text}: {error}"))
    }

    #[test]
    fn a_path_from_the_root_is_read() {
        let path = parse("ssh://server/etc/nginx/nginx.conf");
        assert_eq!(path.host(), "server");
        assert_eq!(path.port(), None);
        assert_eq!(path.destination(), "server");
        assert_eq!(path.remote_path(), "/etc/nginx/nginx.conf");
        assert_eq!(path.file_name(), "nginx.conf");
    }

    #[test]
    fn the_folder_label_names_server_and_folder() {
        assert_eq!(
            parse("ssh://tim@srv/etc/nginx/nginx.conf").folder_label(),
            "srv:/etc/nginx"
        );
        assert_eq!(
            parse("ssh://srv/~/notes/a.md").folder_label(),
            "srv:~/notes"
        );
        assert_eq!(parse("ssh://srv/~/a.md").folder_label(), "srv:~");
        assert_eq!(parse("ssh://srv/a.md").folder_label(), "srv:/");
    }

    #[test]
    fn user_and_port_are_read() {
        let path = parse("ssh://tim@example.com:2222/srv/a.txt");
        assert_eq!(path.destination(), "tim@example.com");
        assert_eq!(path.port(), Some(2222));
    }

    #[test]
    fn sftp_and_capital_letters_name_the_same_kind_of_file() {
        assert_eq!(parse("SFTP://server/a"), parse("ssh://server/a"));
    }

    #[test]
    fn a_tilde_means_the_home_folder() {
        let path = parse("ssh://server/~/notes/todo.md");
        assert_eq!(path.remote_path(), "notes/todo.md");
        assert_eq!(path.to_string(), "ssh://server/~/notes/todo.md");
    }

    #[test]
    fn an_ipv6_address_stands_in_brackets() {
        let path = parse("ssh://root@[2001:db8::1]:22/etc/hosts");
        assert_eq!(path.host(), "2001:db8::1");
        assert_eq!(path.destination(), "root@[2001:db8::1]");
        assert_eq!(path.port(), Some(22));
    }

    #[test]
    fn percent_escapes_are_decoded_and_written_back() {
        let path = parse("ssh://server/srv/my%20file%25.txt");
        assert_eq!(path.remote_path(), "/srv/my file%.txt");
        assert_eq!(path.to_string(), "ssh://server/srv/my%20file%25.txt");
        assert_eq!(parse(&path.to_string()), path);
    }

    #[test]
    fn a_host_that_could_be_an_option_is_refused() {
        assert_eq!(
            SshPath::parse("ssh://-oProxyCommand=evil/x"),
            Err(SshPathError::BadHost)
        );
        assert_eq!(
            SshPath::parse("ssh://-oProxyCommand=evil@host/x"),
            Err(SshPathError::BadUser)
        );
        assert_eq!(
            SshPath::parse("ssh://host name/x"),
            Err(SshPathError::BadHost)
        );
    }

    #[test]
    fn nothing_after_the_scheme_misses_the_server() {
        assert_eq!(SshPath::parse("ssh://"), Err(SshPathError::NoHost));
        assert_eq!(
            SshPath::parse("sftp:///etc/hosts"),
            Err(SshPathError::NoHost)
        );
    }

    #[test]
    fn the_short_folder_label_keeps_server_and_last_folder() {
        assert_eq!(
            parse("ssh://srv/etc/nginx/nginx.conf").short_folder_label(),
            "srv:…/nginx"
        );
        assert_eq!(
            parse("ssh://srv/etc/hosts").short_folder_label(),
            "srv:/etc"
        );
        assert_eq!(
            parse("ssh://srv/~/notes/a.md").short_folder_label(),
            "srv:~/notes"
        );
        assert_eq!(
            parse("ssh://srv/~/a/b/c.md").short_folder_label(),
            "srv:…/b"
        );
        assert_eq!(parse("ssh://srv/~/a.md").short_folder_label(), "srv:~");
        assert_eq!(parse("ssh://srv/a.md").short_folder_label(), "srv:/");
    }

    #[test]
    fn a_folder_or_a_way_up_is_refused() {
        assert_eq!(SshPath::parse("ssh://server/"), Err(SshPathError::NoFile));
        assert_eq!(
            SshPath::parse("ssh://server/etc/"),
            Err(SshPathError::NoFile)
        );
        assert_eq!(SshPath::parse("ssh://server"), Err(SshPathError::NoFile));
        assert_eq!(SshPath::parse("ssh://server/~"), Err(SshPathError::NoFile));
        assert_eq!(
            SshPath::parse("ssh://server/etc/../shadow"),
            Err(SshPathError::BadPath)
        );
        assert_eq!(
            SshPath::parse("ssh://server/a%0Ab"),
            Err(SshPathError::BadPath)
        );
        assert_eq!(
            SshPath::parse("ssh://server/a%zz"),
            Err(SshPathError::BadPath)
        );
    }

    #[test]
    fn other_addresses_are_not_ssh() {
        assert_eq!(SshPath::parse("/etc/hosts"), Err(SshPathError::NotSsh));
        assert_eq!(
            SshPath::parse("https://server/x"),
            Err(SshPathError::NotSsh)
        );
        assert_eq!(SshPath::parse("ssh://:22/x"), Err(SshPathError::NoHost));
        assert_eq!(
            SshPath::parse("ssh://server:99999/x"),
            Err(SshPathError::BadPort)
        );
    }

    #[test]
    fn the_copy_lies_below_the_root_in_a_folder_of_the_server() {
        let root = Path::new("/data/remote");
        let path = parse("ssh://tim@server:2222/etc/nginx/nginx.conf");
        assert_eq!(
            path.copy_path(root),
            root.join("tim@server%3A2222")
                .join("etc")
                .join("nginx")
                .join("nginx.conf")
        );
        let home = parse("ssh://server/~/todo.md");
        assert_eq!(
            home.copy_path(root),
            root.join("server").join("~").join("todo.md")
        );
    }

    #[test]
    fn the_file_of_a_copy_is_found_again() {
        let root = Path::new("/data/remote");
        for text in [
            "ssh://server/etc/hosts",
            "ssh://tim@[2001:db8::1]:22/a b/c%25d",
            "ssh://server/~/notes/todo.md",
            "ssh://server/srv/what?.txt",
            "ssh://server/srv/con.txt",
            "ssh://server/srv/ends with dot.",
        ] {
            let path = parse(text);
            let copy = path.copy_path(root);
            assert_eq!(SshPath::from_copy_path(root, &copy), Some(path), "{text}");
        }
    }

    #[test]
    fn copy_names_are_valid_file_names_everywhere() {
        let copy = parse("ssh://server/srv/a:b*c?.txt").copy_path(Path::new("/r"));
        let name = copy
            .file_name()
            .and_then(|name| name.to_str())
            .expect("name");
        assert_eq!(name, "a%3Ab%2Ac%3F.txt");
        let device = parse("ssh://server/srv/NUL.txt").copy_path(Path::new("/r"));
        assert_eq!(
            device.file_name().and_then(|n| n.to_str()),
            Some("%4EUL.txt")
        );
    }

    #[test]
    fn a_path_outside_the_root_is_no_copy() {
        let root = Path::new("/data/remote");
        assert_eq!(SshPath::from_copy_path(root, Path::new("/etc/hosts")), None);
        assert_eq!(SshPath::from_copy_path(root, &root.join("server")), None);
    }

    #[test]
    fn sftp_arguments_are_quoted() {
        assert_eq!(
            sftp_argument("/srv/a b.txt").as_deref(),
            Some("'/srv/a b.txt'")
        );
        assert_eq!(sftp_argument("it's").as_deref(), Some(r"'it\'s'"));
        assert_eq!(sftp_argument("a\nb"), None);
        assert_eq!(sftp_argument(r"C:\x"), None);
    }

    #[test]
    fn known_failures_get_advice() {
        assert!(
            sftp_failure(
                "Host key verification failed.\r\nConnection closed\n",
                "srv"
            )
            .contains("ssh srv")
        );
        assert!(
            sftp_failure(
                "tim@srv: Permission denied (publickey).\nConnection closed",
                "srv"
            )
            .contains("not with a password")
        );
        assert_eq!(
            sftp_failure("remote open(\"/etc/shadow\"): Permission denied\n", "srv"),
            "remote open(\"/etc/shadow\"): Permission denied"
        );
        assert_eq!(sftp_failure("", "srv"), "sftp to srv failed.");
    }
}
