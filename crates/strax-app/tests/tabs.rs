//! The tab model of a window: order of the bar, most recently used order for
//! Ctrl+Tab, Ctrl+PageUp/PageDown and the stack of closed tabs
//! (docs/KONZEPT-LANG.md, section "Tabs").

use std::path::{Path, PathBuf};

use strax_app::tabs::{CLOSED_LIMIT, ClosedTab, TabId, TabList, folder_hints};
use strax_core::TabState;

/// Three tabs "a", "b", "c", used in this order, so "c" is active.
fn three() -> (TabList<&'static str>, [TabId; 3]) {
    let mut tabs = TabList::new();
    let ids = [tabs.push("a"), tabs.push("b"), tabs.push("c")];
    for id in ids {
        tabs.activate(id);
    }
    (tabs, ids)
}

fn bar(tabs: &TabList<&'static str>) -> Vec<&'static str> {
    tabs.iter().map(|(_, name)| *name).collect()
}

fn active(tabs: &TabList<&'static str>) -> &'static str {
    tabs.active().copied().unwrap_or("none")
}

fn closed(path: &str, line: usize) -> ClosedTab {
    ClosedTab {
        index: 0,
        state: TabState {
            path: Some(PathBuf::from(path)),
            cursor: (line, 2),
            ..TabState::default()
        },
    }
}

#[test]
fn new_tabs_join_the_end_of_the_bar_without_becoming_active() {
    let mut tabs = TabList::new();
    tabs.push("a");
    tabs.push("b");
    assert_eq!(bar(&tabs), ["a", "b"]);
    assert_eq!(tabs.active_id(), None);
}

#[test]
fn ctrl_tab_switches_to_the_previously_used_tab() {
    let (mut tabs, [a, _, c]) = three();
    tabs.activate(a);
    assert_eq!(tabs.walk_recent(false), Some(c));
    tabs.finish_walk();
    assert_eq!(
        tabs.walk_recent(false),
        Some(a),
        "a second Ctrl+Tab goes back"
    );
}

#[test]
fn holding_ctrl_walks_further_back_in_the_recent_order() {
    let (mut tabs, _) = three();
    tabs.walk_recent(false);
    assert_eq!(active(&tabs), "b");
    tabs.walk_recent(false);
    assert_eq!(active(&tabs), "a");
    tabs.finish_walk();
    tabs.walk_recent(false);
    assert_eq!(
        active(&tabs),
        "c",
        "after the walk, the tab left is the previous one"
    );
}

#[test]
fn ctrl_shift_tab_walks_from_the_least_recently_used() {
    let (mut tabs, _) = three();
    tabs.walk_recent(true);
    assert_eq!(active(&tabs), "a");
    tabs.walk_recent(true);
    assert_eq!(active(&tabs), "b");
}

#[test]
fn the_walk_wraps_around() {
    let (mut tabs, _) = three();
    for _ in 0..3 {
        tabs.walk_recent(false);
    }
    assert_eq!(active(&tabs), "c");
}

#[test]
fn ctrl_tab_with_one_tab_stays() {
    let mut tabs = TabList::new();
    let only = tabs.push("only");
    tabs.activate(only);
    assert_eq!(tabs.walk_recent(false), Some(only));
}

#[test]
fn ctrl_page_down_follows_the_bar_and_wraps_around() {
    let (mut tabs, [a, b, _]) = three();
    tabs.activate(a);
    assert_eq!(tabs.step_in_bar(false), Some(b));
    tabs.step_in_bar(false);
    assert_eq!(active(&tabs), "c");
    tabs.step_in_bar(false);
    assert_eq!(active(&tabs), "a");
    tabs.step_in_bar(true);
    assert_eq!(active(&tabs), "c", "Ctrl+PageUp wraps the other way");
}

#[test]
fn closing_the_active_tab_activates_the_most_recently_used_other() {
    let (mut tabs, [a, _, c]) = three();
    tabs.activate(a);
    let (index, name) = tabs.remove(a).expect("removed");
    assert_eq!((index, name), (0, "a"));
    assert_eq!(tabs.active_id(), Some(c));
    assert_eq!(bar(&tabs), ["b", "c"]);
}

#[test]
fn closing_another_tab_keeps_the_active_one() {
    let (mut tabs, [_, b, c]) = three();
    tabs.remove(b);
    assert_eq!(tabs.active_id(), Some(c));
    tabs.walk_recent(false);
    assert_eq!(
        active(&tabs),
        "a",
        "the closed tab is gone from the recent order"
    );
}

#[test]
fn closing_the_last_tab_leaves_none_active() {
    let mut tabs = TabList::new();
    let only = tabs.push("only");
    tabs.activate(only);
    tabs.remove(only);
    assert!(tabs.is_empty());
    assert_eq!(tabs.active_id(), None);
    assert_eq!(tabs.walk_recent(false), None);
    assert_eq!(tabs.step_in_bar(false), None);
}

#[test]
fn closed_tabs_come_back_in_reverse_order_with_their_cursor() {
    let mut tabs: TabList<&str> = TabList::new();
    tabs.push_closed(closed("first.txt", 3));
    tabs.push_closed(closed("second.txt", 7));
    let last = tabs.pop_closed().expect("second");
    assert_eq!(last.state.path, Some(PathBuf::from("second.txt")));
    assert_eq!(last.state.cursor, (7, 2));
    let earlier = tabs.pop_closed().expect("first");
    assert_eq!(earlier.state.cursor, (3, 2));
    assert_eq!(tabs.pop_closed(), None);
}

#[test]
fn a_reopened_tab_goes_back_to_its_place() {
    let (mut tabs, _) = three();
    let id = tabs.insert(1, "back");
    assert_eq!(bar(&tabs), ["a", "back", "b", "c"]);
    assert_eq!(tabs.index_of(id), Some(1));
    tabs.insert(99, "end");
    assert_eq!(bar(&tabs).last(), Some(&"end"));
}

#[test]
fn the_closed_stack_is_limited() {
    let mut tabs: TabList<&str> = TabList::new();
    for line in 0..CLOSED_LIMIT + 5 {
        tabs.push_closed(closed("x.txt", line));
    }
    let mut count = 0;
    while let Some(tab) = tabs.pop_closed() {
        if count == 0 {
            assert_eq!(tab.state.cursor.0, CLOSED_LIMIT + 4, "newest first");
        }
        count += 1;
    }
    assert_eq!(count, CLOSED_LIMIT);
}

#[test]
fn a_tab_is_found_by_its_content() {
    let (tabs, [_, b, _]) = three();
    assert_eq!(tabs.find(|name| *name == "b"), Some(b));
    assert_eq!(tabs.find(|name| *name == "z"), None);
}

#[test]
fn tab_ids_are_unique_across_windows() {
    let mut first = TabList::new();
    let mut second = TabList::new();
    assert_ne!(first.push(1), second.push(1));
}

#[test]
fn dragging_a_tab_moves_it_in_the_bar_and_keeps_it_active() {
    let (mut tabs, [a, _, c]) = three();
    assert!(tabs.move_tab(c, 0));
    assert_eq!(bar(&tabs), ["c", "a", "b"]);
    assert_eq!(active(&tabs), "c");
    assert!(tabs.move_tab(c, 7));
    assert_eq!(bar(&tabs), ["a", "b", "c"]);
    assert!(tabs.move_tab(a, 1));
    assert_eq!(bar(&tabs), ["b", "a", "c"]);
}

#[test]
fn moving_an_unknown_tab_changes_nothing() {
    let (mut tabs, [a, ..]) = three();
    tabs.remove(a);
    assert!(!tabs.move_tab(a, 0));
    assert_eq!(bar(&tabs), ["b", "c"]);
}

fn hints(paths: &[Option<&str>]) -> Vec<Option<String>> {
    let paths: Vec<Option<PathBuf>> = paths.iter().map(|path| path.map(PathBuf::from)).collect();
    let refs: Vec<Option<&Path>> = paths.iter().map(|path| path.as_deref()).collect();
    folder_hints(&refs)
}

#[test]
fn equal_file_names_show_the_folder_that_tells_them_apart() {
    assert_eq!(
        hints(&[
            Some("/web/src/index.html"),
            Some("/web/test/index.html"),
            Some("/web/src/app.js"),
            None,
        ]),
        [Some("src".into()), Some("test".into()), None, None]
    );
}

#[test]
fn deeper_folders_are_shortened_to_where_the_paths_differ() {
    assert_eq!(
        hints(&[Some("/one/src/lib/mod.rs"), Some("/two/src/lib/mod.rs")]),
        [Some("one/…/lib".into()), Some("two/…/lib".into())]
    );
    assert_eq!(
        hints(&[Some("/one/lib/mod.rs"), Some("/two/lib/mod.rs")]),
        [Some("one/lib".into()), Some("two/lib".into())]
    );
}

#[test]
fn a_file_name_that_is_open_once_needs_no_folder() {
    assert_eq!(
        hints(&[Some("/a/notes.md"), Some("/b/todo.txt")]),
        [None, None]
    );
}
