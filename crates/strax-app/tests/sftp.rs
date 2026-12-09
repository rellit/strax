//! Files on a server through the system's `sftp` (GOAL.md, M22), against
//! an `sshd` of the test's own: its own host key, client key and port, so
//! nothing of the user's SSH setup is touched. Ignored by default, because
//! it needs `sshd` and `ssh-keygen`:
//! `cargo test -p strax-app --test sftp -- --ignored`.

use std::fs;
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::Duration;

use strax_app::sftp::{RemoteFolders, Sftp};
use strax_core::SshPath;

/// An sshd on a free port of 127.0.0.1, ended when dropped.
struct Server {
    child: Child,
    folder: tempfile::TempDir,
    /// The client configuration with the host `strax-test`.
    config: PathBuf,
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Server {
    fn start() -> Self {
        let sshd = ["/usr/bin/sshd", "/usr/sbin/sshd"]
            .into_iter()
            .find(|path| Path::new(path).exists())
            .expect("sshd installed");
        let folder = tempfile::tempdir().expect("temporary folder");
        let dir = folder.path();
        for key in ["host_key", "client_key"] {
            let status = Command::new("ssh-keygen")
                .args(["-q", "-t", "ed25519", "-N", "", "-f"])
                .arg(dir.join(key))
                .status()
                .expect("ssh-keygen runs");
            assert!(status.success());
        }
        fs::copy(dir.join("client_key.pub"), dir.join("authorized_keys")).expect("keys");
        let port = TcpListener::bind("127.0.0.1:0")
            .and_then(|listener| listener.local_addr())
            .expect("a free port")
            .port();
        let sshd_config = dir.join("sshd_config");
        fs::write(
            &sshd_config,
            format!(
                "Port {port}\nListenAddress 127.0.0.1\nHostKey {dir}/host_key\n\
                 AuthorizedKeysFile {dir}/authorized_keys\nPidFile {dir}/sshd.pid\n\
                 StrictModes no\nUsePAM no\nPasswordAuthentication no\n\
                 KbdInteractiveAuthentication no\nSubsystem sftp internal-sftp\nLogLevel ERROR\n",
                dir = dir.display()
            ),
        )
        .expect("sshd config");
        let child = Command::new(sshd)
            .args(["-D", "-e", "-f"])
            .arg(&sshd_config)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .expect("sshd starts");
        let host_key = fs::read_to_string(dir.join("host_key.pub")).expect("host key");
        fs::write(
            dir.join("known_hosts"),
            format!("[127.0.0.1]:{port} {host_key}"),
        )
        .expect("known hosts");
        let user = std::env::var("USER").expect("USER set");
        let config = dir.join("ssh_config");
        fs::write(
            &config,
            format!(
                "Host strax-test\n  HostName 127.0.0.1\n  Port {port}\n  User {user}\n\
                 IdentityFile {dir}/client_key\n  IdentitiesOnly yes\n  IdentityAgent none\n\
                 UserKnownHostsFile {dir}/known_hosts\n  StrictHostKeyChecking yes\n\
                 Host strax-unknown\n  HostName 127.0.0.1\n  Port {port}\n  User {user}\n\
                 IdentityFile {dir}/client_key\n  IdentitiesOnly yes\n  IdentityAgent none\n\
                 UserKnownHostsFile {dir}/empty_known_hosts\n",
                dir = dir.display()
            ),
        )
        .expect("ssh config");
        for _ in 0..100 {
            if TcpStream::connect(("127.0.0.1", port)).is_ok() {
                break;
            }
            thread::sleep(Duration::from_millis(50));
        }
        Self {
            child,
            folder,
            config,
        }
    }

    fn sftp(&self) -> Sftp {
        Sftp::find()
            .expect("sftp installed")
            .with_options(["-F".into(), self.config.clone().into_os_string()])
    }

    /// A file on the "server", which is this machine.
    fn remote(&self, name: &str, content: &str) -> PathBuf {
        let path = self.folder.path().join("server").join(name);
        fs::create_dir_all(path.parent().expect("folder")).expect("folder");
        fs::write(&path, content).expect("remote file");
        path
    }

    fn address(&self, host: &str, path: &Path) -> SshPath {
        let text = path.to_string_lossy().replace('%', "%25");
        SshPath::parse(&format!("ssh://{host}{text}")).expect("an ssh path")
    }
}

#[test]
#[ignore = "needs sshd and ssh-keygen"]
fn a_file_is_fetched_into_its_copy() {
    let server = Server::start();
    let remote = server.remote("it's a file.txt", "from the server\n");
    let folders = RemoteFolders::below(&server.folder.path().join("data"));
    let file = server.address("strax-test", &remote);
    let copy = folders.copy_of(&file);
    server.sftp().fetch(&file, &copy).expect("fetched");
    assert_eq!(
        fs::read_to_string(&copy).expect("copy"),
        "from the server\n"
    );
}

#[test]
#[ignore = "needs sshd and ssh-keygen"]
fn a_name_with_glob_characters_is_one_file() {
    let server = Server::start();
    let remote = server.remote("star*[1]?.txt", "only this\n");
    server.remote("starX1Y.txt", "not this\n");
    let folders = RemoteFolders::below(&server.folder.path().join("data"));
    let file = server.address("strax-test", &remote);
    let copy = folders.copy_of(&file);
    server.sftp().fetch(&file, &copy).expect("fetched");
    assert_eq!(fs::read_to_string(&copy).expect("copy"), "only this\n");
}

#[cfg(unix)]
#[test]
#[ignore = "needs sshd and ssh-keygen"]
fn a_sent_copy_replaces_the_file_and_keeps_its_permissions() {
    use std::os::unix::fs::PermissionsExt;
    let server = Server::start();
    let remote = server.remote("config.conf", "old\n");
    fs::set_permissions(&remote, fs::Permissions::from_mode(0o640)).expect("mode");
    let folders = RemoteFolders::below(&server.folder.path().join("data"));
    let file = server.address("strax-test", &remote);
    let copy = folders.copy_of(&file);
    let sftp = server.sftp();
    sftp.fetch(&file, &copy).expect("fetched");
    fs::write(&copy, "new\n").expect("edit the copy");
    sftp.send(&copy, &file).expect("sent");
    assert_eq!(fs::read_to_string(&remote).expect("remote"), "new\n");
    let mode = fs::metadata(&remote).expect("remote").permissions().mode();
    assert_eq!(mode & 0o777, 0o640);
}

#[test]
#[ignore = "needs sshd and ssh-keygen"]
fn a_missing_file_leaves_the_copy_alone() {
    let server = Server::start();
    let folders = RemoteFolders::below(&server.folder.path().join("data"));
    let missing = server.folder.path().join("server").join("missing.txt");
    let file = server.address("strax-test", &missing);
    let copy = folders.copy_of(&file);
    fs::create_dir_all(copy.parent().expect("folder")).expect("folder");
    fs::write(&copy, "kept\n").expect("old copy");
    let error = server.sftp().fetch(&file, &copy).expect_err("no such file");
    assert!(!error.is_empty());
    assert_eq!(fs::read_to_string(&copy).expect("copy"), "kept\n");
}

#[test]
#[ignore = "needs sshd and ssh-keygen"]
fn an_unknown_server_gets_advice_instead_of_a_question() {
    let server = Server::start();
    let remote = server.remote("a.txt", "a\n");
    let folders = RemoteFolders::below(&server.folder.path().join("data"));
    let file = server.address("strax-unknown", &remote);
    let error = server
        .sftp()
        .fetch(&file, &folders.copy_of(&file))
        .expect_err("unknown host key");
    assert!(error.contains("ssh strax-unknown"), "{error}");
}

#[test]
fn a_mark_keeps_an_unsent_copy() {
    let folder = tempfile::tempdir().expect("temporary folder");
    let folders = RemoteFolders::below(folder.path());
    let file = SshPath::parse("ssh://server/etc/hosts").expect("an ssh path");
    let copy = folders.copy_of(&file);
    fs::create_dir_all(copy.parent().expect("folder")).expect("folder");
    fs::write(&copy, "edited\n").expect("copy");
    folders.mark_unsent(&file).expect("mark");
    assert!(folders.is_unsent(&file));
    folders.forget(&file);
    assert!(copy.exists());
    folders.mark_sent(&file);
    assert!(!folders.is_unsent(&file));
    folders.forget(&file);
    assert!(!copy.exists());
}

#[test]
fn a_copy_names_its_file_and_nothing_else_does() {
    let folders = RemoteFolders::below(Path::new("/data"));
    let file = SshPath::parse("ssh://tim@server/srv/a.txt").expect("an ssh path");
    assert_eq!(folders.file_of(&folders.copy_of(&file)), Some(file));
    assert_eq!(folders.file_of(Path::new("/data/session.toml")), None);
}
