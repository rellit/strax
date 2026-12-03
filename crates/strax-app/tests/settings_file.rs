//! settings.toml in the configuration folder: defaults without a file, a
//! message with the line for problems, the template on first use
//! (GOAL.md, M2).

use std::fs;
use std::time::Duration;

use strax_app::folders::Folders;
use strax_app::settings_file::{create_if_missing, read};
use strax_core::{SETTINGS_TEMPLATE, Settings, TabPosition};

#[test]
fn without_a_settings_file_every_default_applies_silently() {
    let folder = tempfile::tempdir().expect("temp dir");
    let read = read(&folder.path().join("settings.toml"));
    assert_eq!(read.settings, Settings::default());
    assert_eq!(read.notice, None);
}

#[test]
fn values_from_the_file_apply() {
    let folder = tempfile::tempdir().expect("temp dir");
    let path = folder.path().join("settings.toml");
    fs::write(&path, "tab_position = \"left\"\nsingle_instance = false\n").expect("write");
    let read = read(&path);
    assert_eq!(read.settings.tab_position, TabPosition::Left);
    assert!(!read.settings.single_instance);
    assert_eq!(read.notice, None);
}

#[test]
fn a_broken_file_gives_defaults_and_a_message_with_its_line() {
    let folder = tempfile::tempdir().expect("temp dir");
    let path = folder.path().join("settings.toml");
    fs::write(&path, "theme = \"light\"\n\ntab_width = = 3\n").expect("write");
    let read = read(&path);
    assert_eq!(read.settings, Settings::default());
    let notice = read.notice.expect("a notice");
    assert!(notice.starts_with("settings.toml, line 3:"), "{notice}");
    assert!(notice.contains("defaults"), "{notice}");
}

#[test]
fn several_problems_are_counted_in_one_line() {
    let folder = tempfile::tempdir().expect("temp dir");
    let path = folder.path().join("settings.toml");
    fs::write(&path, "colour = 1\nshade = 2\ntab_width = 0\n").expect("write");
    let notice = read(&path).notice.expect("a notice");
    assert!(notice.contains("line 1"), "{notice}");
    assert!(notice.ends_with("(and 2 more problems)"), "{notice}");
}

#[test]
fn opening_the_settings_the_first_time_writes_the_template() {
    let folder = tempfile::tempdir().expect("temp dir");
    let path = folder.path().join("config").join("settings.toml");
    assert!(create_if_missing(&path).expect("created"));
    assert_eq!(fs::read_to_string(&path).expect("read"), SETTINGS_TEMPLATE);
    fs::write(&path, "theme = \"light\"\n").expect("edit");
    assert!(!create_if_missing(&path).expect("kept"));
    assert_eq!(
        fs::read_to_string(&path).expect("read"),
        "theme = \"light\"\n",
        "an existing file is never overwritten"
    );
}

#[test]
fn reading_the_full_template_takes_microseconds() {
    let folder = tempfile::tempdir().expect("temp dir");
    let path = folder.path().join("settings.toml");
    fs::write(&path, SETTINGS_TEMPLATE).expect("write");
    let mut times: Vec<Duration> = (0..21).map(|_| read(&path).took).collect();
    times.sort();
    let median = times[times.len() / 2];
    println!("settings.toml with the template: median {median:?}");
    // Debug builds are much slower than release; the start-up measurement
    // records the release value (settings_ms).
    assert!(median < Duration::from_millis(20), "{median:?}");
}

#[test]
fn the_folders_follow_the_environment_variables() {
    // Only this test sets the variables; the others never read them.
    let folder = tempfile::tempdir().expect("temp dir");
    let config = folder.path().join("c");
    let data = folder.path().join("d");
    // SAFETY: no other test in this binary reads or writes these variables,
    // and Folders::locate reads them on this thread.
    unsafe {
        std::env::set_var(strax_app::folders::CONFIG_VARIABLE, &config);
        std::env::set_var(strax_app::folders::DATA_VARIABLE, &data);
    }
    let folders = Folders::locate("Strax").expect("folders");
    assert_eq!(folders, Folders::at(config.clone(), data.clone()));
    assert_eq!(folders.settings_file(), config.join("settings.toml"));
    assert_eq!(folders.session_file(), data.join("session.toml"));
    assert_eq!(folders.recovery_dir(), data.join("recovery"));
    assert_eq!(folders.instance_file(), data.join("instance"));
}
