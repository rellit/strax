//! Finding a file among the open tabs: one identity per file, however its
//! path was written (docs/KONZEPT-LANG.md, "Tabs": no duplicates).

use std::fs;
use std::path::{Path, PathBuf};

use strax_app::paths::{extension_roots, grammar_roots, identity, label};

#[test]
fn the_same_file_written_differently_has_one_identity() {
    let folder = tempfile::tempdir().expect("temp dir");
    fs::create_dir(folder.path().join("sub")).expect("sub");
    let file = folder.path().join("notes.txt");
    fs::write(&file, "x").expect("write");
    let detour = folder
        .path()
        .join("sub")
        .join("..")
        .join(".")
        .join("notes.txt");
    assert_eq!(identity(&file), identity(&detour));
}

#[cfg(unix)]
#[test]
fn a_symbolic_link_leads_to_the_file_it_points_to() {
    let folder = tempfile::tempdir().expect("temp dir");
    let file = folder.path().join("real.txt");
    fs::write(&file, "x").expect("write");
    let link = folder.path().join("link.txt");
    std::os::unix::fs::symlink(&file, &link).expect("symlink");
    assert_eq!(identity(&link), identity(&file));
}

#[test]
fn a_file_that_does_not_exist_yet_has_a_stable_identity() {
    let folder = tempfile::tempdir().expect("temp dir");
    let missing = folder.path().join("new.txt");
    let detour = folder.path().join(".").join("new.txt");
    assert_eq!(identity(&missing), identity(&detour));
    fs::write(&missing, "now it exists").expect("write");
    assert_eq!(
        identity(&missing),
        identity(&detour),
        "creating the file does not change its identity"
    );
}

#[test]
fn relative_paths_become_absolute() {
    let relative = std::path::Path::new("some-file-that-is-not-there.txt");
    let id = identity(relative);
    assert!(id.is_absolute(), "{}", id.display());
    assert!(id.ends_with("some-file-that-is-not-there.txt"));
}

#[test]
fn a_tab_is_labelled_with_the_file_name() {
    assert_eq!(
        label(std::path::Path::new("/home/u/src/main.rs")),
        "main.rs"
    );
}

#[test]
fn grammars_come_from_the_user_first_then_next_to_the_program() {
    let folder = tempfile::tempdir().expect("temp dir");
    let program = folder.path().join("bin").join("strax");
    fs::create_dir(program.parent().expect("bin")).expect("bin");
    fs::write(&program, "").expect("program");
    // The temporary folder itself may lie behind a link (/var on macOS).
    let bin = identity(&folder.path().join("bin"));

    let roots = grammar_roots(Some(Path::new("/home/u/.config/strax")), Some(&program));

    assert_eq!(
        roots,
        [
            PathBuf::from("/home/u/.config/strax/grammars"),
            bin.join("grammars"),
            bin.join("..").join("share").join("strax").join("grammars"),
            bin.join("..").join("Resources").join("grammars"),
            bin.join("..").join("grammars"),
        ]
    );
}

#[test]
fn extensions_are_found_where_the_grammars_are() {
    let folder = tempfile::tempdir().expect("temp dir");
    let program = folder.path().join("bin").join("strax");
    fs::create_dir(program.parent().expect("bin")).expect("bin");
    fs::write(&program, "").expect("program");
    let bin = identity(&folder.path().join("bin"));

    let roots = extension_roots(Some(Path::new("/home/u/.config/strax")), Some(&program));

    assert_eq!(
        roots,
        [
            PathBuf::from("/home/u/.config/strax/extensions"),
            bin.join("extensions"),
            bin.join("..")
                .join("share")
                .join("strax")
                .join("extensions"),
            bin.join("..").join("Resources").join("extensions"),
            bin.join("..").join("extensions"),
        ]
    );
}

#[cfg(unix)]
#[test]
fn grammars_are_found_in_the_app_bundle_a_symbolic_link_points_into() {
    // /usr/local/bin/strax -> /Applications/Strax.app/Contents/MacOS/strax:
    // `current_exe` returns the link on macOS.
    let folder = tempfile::tempdir().expect("temp dir");
    let contents = folder.path().join("Strax.app").join("Contents");
    let program = contents.join("MacOS").join("strax");
    let shipped = contents.join("Resources").join("grammars");
    fs::create_dir_all(program.parent().expect("MacOS folder")).expect("MacOS");
    fs::write(&program, "").expect("program");
    fs::create_dir_all(&shipped).expect("grammars");
    let bin = folder.path().join("bin");
    fs::create_dir(&bin).expect("bin");
    let link = bin.join("strax");
    std::os::unix::fs::symlink(&program, &link).expect("symlink");

    let roots = grammar_roots(None, Some(&link));

    assert!(
        roots
            .iter()
            .any(|root| identity(root) == identity(&shipped)),
        "{roots:?}"
    );
}
