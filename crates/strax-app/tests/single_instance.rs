//! Single instance: the message format and the handshake over a real
//! localhost socket (GOAL.md, M9).

use std::net::TcpListener;
use std::path::PathBuf;
use std::sync::mpsc;
use std::time::Duration;

use strax_app::instance::{
    Contact, Handoff, MAX_PATHS, ProtocolError, Server, Timeouts, diff_files, diff_request,
    encode_request, hand_off, read_contact, read_request, remove_contact, write_contact,
};

const TOKEN: &str = "0123456789abcdef0123456789abcdef";

fn paths() -> Vec<PathBuf> {
    vec![
        PathBuf::from("/home/u/notes.md"),
        PathBuf::from("/tmp/with space/und Umlaut ä.txt"),
        PathBuf::new(),
    ]
}

#[test]
fn a_request_carries_its_paths_exactly() {
    let bytes = encode_request(TOKEN, &paths());
    let read = read_request(&mut bytes.as_slice(), TOKEN).expect("valid");
    assert_eq!(read, paths());
}

#[test]
fn a_comparison_request_carries_both_files() {
    let files = [PathBuf::from("/a.txt"), PathBuf::from("/b.txt")];
    let bytes = encode_request(TOKEN, &diff_request(&files));
    let read = read_request(&mut bytes.as_slice(), TOKEN).expect("valid");
    assert_eq!(diff_files(&read), Some(files));
}

#[test]
fn files_to_open_are_no_comparison() {
    assert_eq!(diff_files(&paths()), None);
    assert_eq!(diff_files(&paths()[..2]), None);
}

#[cfg(unix)]
#[test]
fn paths_that_are_not_unicode_survive() {
    use std::os::unix::ffi::OsStrExt;
    let odd = PathBuf::from(std::ffi::OsStr::from_bytes(b"/tmp/latin1-\xe4.txt"));
    let bytes = encode_request(TOKEN, std::slice::from_ref(&odd));
    assert_eq!(
        read_request(&mut bytes.as_slice(), TOKEN).expect("valid"),
        [odd]
    );
}

#[test]
fn a_wrong_token_is_refused() {
    let bytes = encode_request("ffffffffffffffffffffffffffffffff", &paths());
    let error = read_request(&mut bytes.as_slice(), TOKEN).expect_err("refused");
    assert!(matches!(error, ProtocolError::WrongToken), "{error}");
}

#[test]
fn other_data_is_refused() {
    let error =
        read_request(&mut b"GET / HTTP/1.1\r\n\r\n".as_slice(), TOKEN).expect_err("refused");
    assert!(matches!(error, ProtocolError::NotStrax), "{error}");
}

#[test]
fn a_truncated_request_is_refused() {
    let bytes = encode_request(TOKEN, &paths());
    let error = read_request(&mut &bytes[..bytes.len() - 3], TOKEN).expect_err("refused");
    assert!(matches!(error, ProtocolError::Io(_)), "{error}");
}

#[test]
fn too_many_paths_are_refused_before_reading_them() {
    let mut bytes = encode_request(TOKEN, &[]);
    let count = bytes.len() - 4;
    bytes[count..].copy_from_slice(&((MAX_PATHS + 1) as u32).to_le_bytes());
    let error = read_request(&mut bytes.as_slice(), TOKEN).expect_err("refused");
    assert!(matches!(error, ProtocolError::TooLarge), "{error}");
}

#[test]
fn the_instance_file_round_trips_and_rejects_garbage() {
    let folder = tempfile::tempdir().expect("temp dir");
    let file = folder.path().join("runtime").join("instance");
    let contact = Contact {
        port: 43_210,
        token: TOKEN.into(),
    };
    write_contact(&file, &contact).expect("write");
    assert_eq!(read_contact(&file), Some(contact.clone()));
    assert_eq!(Contact::parse("12 short"), None);
    assert_eq!(
        Contact::parse("not-a-port 0123456789abcdef0123456789abcdef"),
        None
    );

    let other = Contact {
        port: 1,
        token: TOKEN.into(),
    };
    remove_contact(&file, &other);
    assert!(file.exists(), "another instance's file stays");
    remove_contact(&file, &contact);
    assert!(!file.exists());
}

#[cfg(unix)]
#[test]
fn only_the_user_can_read_the_instance_file() {
    use std::os::unix::fs::PermissionsExt;
    let folder = tempfile::tempdir().expect("temp dir");
    let file = folder.path().join("instance");
    let contact = Contact {
        port: 1,
        token: TOKEN.into(),
    };
    write_contact(&file, &contact).expect("write");
    let mode = std::fs::metadata(&file)
        .expect("metadata")
        .permissions()
        .mode();
    assert_eq!(mode & 0o777, 0o600);
}

#[test]
fn a_second_start_hands_its_paths_over_and_waits_for_the_tabs() {
    let folder = tempfile::tempdir().expect("temp dir");
    let file = folder.path().join("instance");
    let server = Server::bind().expect("bind");
    write_contact(&file, server.contact()).expect("write");
    let (sender, received) = mpsc::channel();
    server
        .serve(move |request| sender.send(request).is_ok())
        .expect("serve");

    let client = std::thread::spawn({
        let file = file.clone();
        move || hand_off(&file, &paths(), Timeouts::default())
    });
    let request = received
        .recv_timeout(Duration::from_secs(10))
        .expect("request arrives");
    assert_eq!(request.paths, paths());
    request.opened();
    assert_eq!(
        client.join().expect("client"),
        Handoff::Delivered { opened: true }
    );
}

#[test]
fn without_an_answer_to_opened_the_request_still_counts_as_delivered() {
    let folder = tempfile::tempdir().expect("temp dir");
    let file = folder.path().join("instance");
    let server = Server::bind().expect("bind");
    write_contact(&file, server.contact()).expect("write");
    // The running instance drops the request without reporting the tabs.
    server
        .serve(|request| {
            drop(request);
            true
        })
        .expect("serve");
    let result = hand_off(&file, &paths(), Timeouts::default());
    assert_eq!(result, Handoff::Delivered { opened: false });
}

#[test]
fn a_stale_instance_file_means_no_instance() {
    let folder = tempfile::tempdir().expect("temp dir");
    let file = folder.path().join("instance");
    let closed_port = {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
        listener.local_addr().expect("address").port()
    };
    write_contact(
        &file,
        &Contact {
            port: closed_port,
            token: TOKEN.into(),
        },
    )
    .expect("write");
    assert!(matches!(
        hand_off(&file, &paths(), Timeouts::default()),
        Handoff::NoInstance(_)
    ));
}

#[test]
fn without_an_instance_file_there_is_no_instance() {
    let folder = tempfile::tempdir().expect("temp dir");
    assert!(matches!(
        hand_off(
            &folder.path().join("instance"),
            &paths(),
            Timeouts::default()
        ),
        Handoff::NoInstance(_)
    ));
}

#[test]
fn a_listener_that_does_not_know_the_token_is_not_an_instance() {
    let folder = tempfile::tempdir().expect("temp dir");
    let file = folder.path().join("instance");
    let server = Server::bind().expect("bind");
    // The file names the server's port, but with a token it does not have.
    let wrong = Contact {
        port: server.contact().port,
        token: "ffffffffffffffffffffffffffffffff".into(),
    };
    write_contact(&file, &wrong).expect("write");
    server.serve(|_| true).expect("serve");
    let timeouts = Timeouts {
        accept: Duration::from_secs(5),
        ..Timeouts::default()
    };
    assert!(matches!(
        hand_off(&file, &paths(), timeouts),
        Handoff::NoInstance(_)
    ));
}
