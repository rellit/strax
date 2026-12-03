//! The file tree of an opened folder: levels are read when they are opened,
//! the rows follow expanding and collapsing, and the keyboard moves through
//! them (docs/DESIGN.md, "Dateibaum").

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use strax_app::file_tree::{FileTree, ReadState, RowKind, TreeAction, TreeKey};
use strax_core::folder_entries;
use tempfile::TempDir;

fn folder(files: &[&str]) -> TempDir {
    let dir = tempfile::tempdir().expect("temporary directory");
    for file in files {
        write(dir.path(), file);
    }
    dir
}

fn write(root: &Path, relative: &str) {
    let path = root.join(relative);
    if relative.ends_with('/') {
        fs::create_dir_all(&path).expect("create folder");
        return;
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("create folder");
    }
    fs::write(path, "").expect("write file");
}

/// Reads what the tree asked for, as the application does on a thread.
fn read(tree: &mut FileTree, action: TreeAction) {
    if let TreeAction::Read(folder) = action {
        let listing = folder_entries(&folder);
        tree.apply_listing(&folder, listing);
    }
}

/// A tree of `dir` with its root read.
fn opened(dir: &Path) -> FileTree {
    let mut tree = FileTree::new(dir.to_path_buf());
    let root = tree.read_root().expect("the root is read first");
    read(&mut tree, TreeAction::Read(root));
    tree
}

/// The rows as text: two spaces per level, `+` for a collapsed folder,
/// `-` for an expanded one, and `>` before the selected row.
fn shown(tree: &FileTree) -> Vec<String> {
    tree.rows()
        .iter()
        .enumerate()
        .map(|(index, row)| {
            let marker = match row.kind {
                RowKind::File => "",
                RowKind::Folder { expanded: true, .. } => "-",
                RowKind::Folder {
                    expanded: false, ..
                } => "+",
            };
            let selected = if tree.selected() == Some(index) {
                ">"
            } else {
                ""
            };
            format!("{}{selected}{marker}{}", "  ".repeat(row.depth), row.name)
        })
        .collect()
}

fn row_of(tree: &FileTree, name: &str) -> usize {
    tree.rows()
        .iter()
        .position(|row| row.name == name)
        .unwrap_or_else(|| panic!("no row {name}"))
}

fn click(tree: &mut FileTree, name: &str) -> TreeAction {
    let row = row_of(tree, name);
    tree.click(row)
}

fn press(tree: &mut FileTree, keys: &[TreeKey]) -> TreeAction {
    let mut last = TreeAction::Nothing;
    for key in keys {
        last = tree.key(*key, 10);
        if let TreeAction::Read(_) = last {
            read(tree, last.clone());
        }
    }
    last
}

#[test]
fn nothing_is_read_until_the_root_is_asked_for() {
    let dir = folder(&["a.txt"]);
    let mut tree = FileTree::new(dir.path().to_path_buf());
    assert!(tree.rows().is_empty());
    assert_eq!(tree.root_state(), &ReadState::Unread);
    assert_eq!(tree.read_root(), Some(dir.path().to_path_buf()));
    assert_eq!(tree.root_state(), &ReadState::Reading);
    assert_eq!(tree.read_root(), None, "one reading at a time");
}

#[test]
fn the_entries_of_the_root_are_the_first_level() {
    let dir = folder(&["b.txt", "src/main.rs", "a.txt", "docs/"]);
    let tree = opened(dir.path());
    assert_eq!(shown(&tree), ["+docs", "+src", "a.txt", "b.txt"]);
    assert_eq!(tree.root_state(), &ReadState::Read);
}

#[test]
fn a_folder_is_read_when_it_is_expanded_and_shows_its_entries_below_it() {
    let dir = folder(&["src/app/view.rs", "src/main.rs", "z.txt"]);
    let mut tree = opened(dir.path());
    let action = click(&mut tree, "src");
    assert_eq!(action, TreeAction::Read(dir.path().join("src")));
    assert_eq!(shown(&tree), [">-src", "z.txt"], "nothing below until read");
    read(&mut tree, action);
    assert_eq!(shown(&tree), [">-src", "  +app", "  main.rs", "z.txt"]);
}

#[test]
fn a_collapsed_folder_keeps_its_entries_and_reads_them_again_when_expanded() {
    let dir = folder(&["src/main.rs"]);
    let mut tree = opened(dir.path());
    let action = click(&mut tree, "src");
    read(&mut tree, action);
    assert_eq!(click(&mut tree, "src"), TreeAction::Nothing);
    assert_eq!(shown(&tree), [">+src"]);
    write(dir.path(), "src/lib.rs");
    let action = click(&mut tree, "src");
    assert_eq!(
        shown(&tree),
        [">-src", "  main.rs"],
        "the old entries at once"
    );
    read(&mut tree, action);
    assert_eq!(shown(&tree), [">-src", "  lib.rs", "  main.rs"]);
}

#[test]
fn reading_a_folder_again_keeps_its_open_subfolders_open() {
    let dir = folder(&["src/app/view.rs"]);
    let mut tree = opened(dir.path());
    let action = click(&mut tree, "src");
    read(&mut tree, action);
    let action = click(&mut tree, "app");
    read(&mut tree, action);
    write(dir.path(), "src/main.rs");
    let reread = tree
        .reread_for_change(&dir.path().join("src/main.rs"))
        .expect("src is shown");
    read(&mut tree, TreeAction::Read(reread));
    assert_eq!(
        shown(&tree),
        ["-src", "  >-app", "    view.rs", "  main.rs"]
    );
}

#[test]
fn a_listing_of_a_folder_no_longer_in_the_tree_is_dropped() {
    let dir = folder(&["a/x.txt"]);
    let mut tree = opened(dir.path());
    tree.apply_listing(&dir.path().join("elsewhere"), Ok(Vec::new()));
    tree.apply_listing(Path::new("/not/below/the/root"), Ok(Vec::new()));
    assert_eq!(shown(&tree), ["+a"]);
}

#[test]
fn a_folder_that_cannot_be_read_says_so_and_is_read_again_on_the_next_expand() {
    let dir = folder(&["locked/"]);
    let mut tree = opened(dir.path());
    let locked = dir.path().join("locked");
    assert_eq!(click(&mut tree, "locked"), TreeAction::Read(locked.clone()));
    tree.apply_listing(
        &locked,
        Err(io::Error::new(io::ErrorKind::PermissionDenied, "denied")),
    );
    let row = &tree.rows()[0];
    assert_eq!(
        row.kind,
        RowKind::Folder {
            expanded: true,
            unreadable: true
        }
    );
    click(&mut tree, "locked");
    assert_eq!(click(&mut tree, "locked"), TreeAction::Read(locked));
}

#[test]
fn a_root_that_cannot_be_read_names_the_problem() {
    let dir = folder(&[]);
    let mut tree = FileTree::new(dir.path().join("missing"));
    let root = tree.read_root().expect("root");
    tree.apply_listing(&root, folder_entries(&root));
    assert!(matches!(tree.root_state(), ReadState::Failed(_)));
    assert!(tree.rows().is_empty());
}

#[test]
fn ignored_files_are_not_in_the_tree() {
    let dir = folder(&[".git/HEAD", "target/debug/strax", "src/main.rs"]);
    fs::write(dir.path().join(".gitignore"), "target/\n").expect("write");
    let tree = opened(dir.path());
    assert_eq!(shown(&tree), ["+src", ".gitignore"]);
}

#[test]
fn a_click_on_a_file_opens_it() {
    let dir = folder(&["a.txt"]);
    let mut tree = opened(dir.path());
    assert_eq!(
        click(&mut tree, "a.txt"),
        TreeAction::Open(dir.path().join("a.txt"))
    );
    assert_eq!(tree.selected(), Some(0));
}

#[test]
fn arrow_keys_move_the_selection_and_stop_at_the_ends() {
    let dir = folder(&["a.txt", "b.txt", "c.txt"]);
    let mut tree = opened(dir.path());
    assert_eq!(tree.selected(), None);
    press(&mut tree, &[TreeKey::Down]);
    assert_eq!(
        tree.selected(),
        Some(0),
        "the first key selects the first row"
    );
    press(&mut tree, &[TreeKey::Down, TreeKey::Down, TreeKey::Down]);
    assert_eq!(tree.selected(), Some(2));
    press(&mut tree, &[TreeKey::Up, TreeKey::Up, TreeKey::Up]);
    assert_eq!(tree.selected(), Some(0));
}

#[test]
fn right_expands_a_folder_then_enters_it_and_left_goes_back_up() {
    let dir = folder(&["src/main.rs", "z.txt"]);
    let mut tree = opened(dir.path());
    press(&mut tree, &[TreeKey::Down, TreeKey::Right]);
    assert_eq!(shown(&tree), [">-src", "  main.rs", "z.txt"]);
    press(&mut tree, &[TreeKey::Right]);
    assert_eq!(shown(&tree), ["-src", "  >main.rs", "z.txt"]);
    press(&mut tree, &[TreeKey::Left]);
    assert_eq!(shown(&tree), [">-src", "  main.rs", "z.txt"]);
    press(&mut tree, &[TreeKey::Left]);
    assert_eq!(shown(&tree), [">+src", "z.txt"]);
}

#[test]
fn enter_opens_a_file_and_switches_a_folder() {
    let dir = folder(&["src/main.rs"]);
    let mut tree = opened(dir.path());
    press(&mut tree, &[TreeKey::Down, TreeKey::Enter]);
    assert_eq!(shown(&tree), [">-src", "  main.rs"]);
    let action = press(&mut tree, &[TreeKey::Down, TreeKey::Enter]);
    assert_eq!(action, TreeAction::Open(dir.path().join("src/main.rs")));
    press(&mut tree, &[TreeKey::Up, TreeKey::Enter]);
    assert_eq!(shown(&tree), [">+src"]);
}

#[test]
fn page_keys_move_by_a_page_and_home_and_end_go_to_the_ends() {
    let names: Vec<String> = (0..30).map(|n| format!("f{n:02}.txt")).collect();
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    let dir = folder(&names);
    let mut tree = opened(dir.path());
    press(&mut tree, &[TreeKey::Down, TreeKey::PageDown]);
    assert_eq!(tree.selected(), Some(9), "a page of 10 rows less one");
    press(&mut tree, &[TreeKey::End]);
    assert_eq!(tree.selected(), Some(29));
    press(&mut tree, &[TreeKey::PageUp]);
    assert_eq!(tree.selected(), Some(20));
    press(&mut tree, &[TreeKey::Home]);
    assert_eq!(tree.selected(), Some(0));
}

#[test]
fn the_rows_shown_follow_the_selection() {
    let names: Vec<String> = (0..30).map(|n| format!("f{n:02}.txt")).collect();
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    let dir = folder(&names);
    let mut tree = opened(dir.path());
    press(&mut tree, &[TreeKey::End]);
    assert_eq!(tree.scroll.range(10, 30), 20..30);
    press(&mut tree, &[TreeKey::Home]);
    assert_eq!(tree.scroll.range(10, 30), 0..10);
}

#[test]
fn hiding_the_selected_row_selects_its_folder() {
    let dir = folder(&["src/app/view.rs"]);
    let mut tree = opened(dir.path());
    let action = click(&mut tree, "src");
    read(&mut tree, action);
    let action = click(&mut tree, "app");
    read(&mut tree, action);
    click(&mut tree, "view.rs");
    click(&mut tree, "src");
    assert_eq!(shown(&tree), [">+src"]);
}

#[test]
fn a_deleted_file_leaves_the_selection_on_the_row_that_takes_its_place() {
    let dir = folder(&["a.txt", "b.txt", "c.txt"]);
    let mut tree = opened(dir.path());
    click(&mut tree, "b.txt");
    fs::remove_file(dir.path().join("b.txt")).expect("remove");
    let root = tree
        .reread_for_change(&dir.path().join("b.txt"))
        .expect("the root is shown");
    read(&mut tree, TreeAction::Read(root));
    assert_eq!(shown(&tree), ["a.txt", ">c.txt"]);
}

#[test]
fn only_changes_in_shown_folders_are_read_again() {
    let dir = folder(&["src/main.rs", "docs/a.md"]);
    let mut tree = opened(dir.path());
    let action = click(&mut tree, "src");
    read(&mut tree, action);
    let root = dir.path().to_path_buf();
    assert_eq!(
        tree.reread_for_change(&root.join("src/new.rs")),
        Some(root.join("src"))
    );
    assert_eq!(
        tree.reread_for_change(&root.join("new.txt")),
        Some(root.clone())
    );
    assert_eq!(tree.reread_for_change(&root.join("docs/b.md")), None);
    assert_eq!(tree.reread_for_change(Path::new("/elsewhere/x")), None);
}

#[test]
fn the_root_and_the_expanded_folders_are_the_ones_to_watch() {
    let dir = folder(&["src/app/view.rs", "docs/a.md"]);
    let mut tree = opened(dir.path());
    let action = click(&mut tree, "src");
    read(&mut tree, action);
    let action = click(&mut tree, "app");
    read(&mut tree, action);
    click(&mut tree, "app");
    let root = dir.path().to_path_buf();
    let expected: Vec<PathBuf> = vec![root.clone(), root.join("src")];
    assert_eq!(tree.shown_folders(), expected);
}
