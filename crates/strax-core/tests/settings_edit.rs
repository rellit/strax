//! Changing one setting in the text of settings.toml, as the ribbon does:
//! the rest of the file, comments included, stays as it is.

use strax_core::{SETTINGS_TEMPLATE, Settings, TabPosition, set_setting};

#[test]
fn a_set_value_replaces_the_existing_line() {
    let text = "# my settings\ntheme = \"dark\" # night\ntab_width = 2\n";
    let changed = set_setting(text, "theme", Some("\"light\""));
    assert_eq!(changed, "# my settings\ntheme = \"light\"\ntab_width = 2\n");
}

#[test]
fn a_new_value_goes_below_its_commented_template_line() {
    let changed = set_setting(SETTINGS_TEMPLATE, "tab_position", Some("\"left\""));
    assert!(changed.contains("# tab_position = \"top\"\ntab_position = \"left\"\n"));
    let (settings, problems) = Settings::parse(&changed);
    assert!(problems.is_empty(), "{problems:?}");
    assert_eq!(settings.tab_position, TabPosition::Left);
}

#[test]
fn a_new_value_goes_before_the_first_table() {
    let text = "theme = \"dark\"\n\n[language.markdown]\ntab_width = 2\n";
    let changed = set_setting(text, "tab_position", Some("\"right\""));
    assert_eq!(
        changed,
        "theme = \"dark\"\ntab_position = \"right\"\n\n[language.markdown]\ntab_width = 2\n"
    );
    assert_eq!(Settings::parse(&changed).0.tab_position, TabPosition::Right);
}

#[test]
fn a_value_is_added_to_an_empty_file() {
    assert_eq!(
        set_setting("", "theme", Some("\"light\"")),
        "theme = \"light\"\n"
    );
    assert_eq!(
        set_setting("theme = \"dark\"", "tab_width", Some("8")),
        "theme = \"dark\"\ntab_width = 8\n"
    );
}

#[test]
fn removing_a_value_comments_it_out() {
    let text = "theme = \"dark\"\ntheme_light = \"paper\"\ntheme_dark = \"night\"\n";
    let changed = set_setting(text, "theme_light", None);
    assert_eq!(
        changed,
        "theme = \"dark\"\n# theme_light = \"paper\"\ntheme_dark = \"night\"\n"
    );
    assert_eq!(Settings::parse(&changed).0.theme_light, None);
}

#[test]
fn keys_inside_tables_are_left_alone() {
    let text = "[language.markdown]\ntab_width = 2\n";
    let changed = set_setting(text, "tab_width", Some("8"));
    assert_eq!(
        changed,
        "tab_width = 8\n[language.markdown]\ntab_width = 2\n"
    );
}

#[test]
fn a_longer_key_with_the_same_start_is_not_touched() {
    let text = "theme_dark = \"night\"\n";
    let changed = set_setting(text, "theme", Some("\"light\""));
    assert_eq!(changed, "theme_dark = \"night\"\ntheme = \"light\"\n");
}

#[test]
fn line_endings_of_the_file_are_kept() {
    let text = "theme = \"dark\"\r\ntab_width = 2\r\n";
    let changed = set_setting(text, "theme", Some("\"light\""));
    assert_eq!(changed, "theme = \"light\"\r\ntab_width = 2\r\n");
    let added = set_setting(text, "tab_position", Some("\"left\""));
    assert_eq!(
        added,
        "theme = \"dark\"\r\ntab_width = 2\r\ntab_position = \"left\"\r\n"
    );
}

#[test]
fn line_end_markers_have_their_own_setting() {
    assert!(!Settings::default().show_line_endings);
    let (settings, problems) = Settings::parse("show_line_endings = true\n");
    assert!(problems.is_empty(), "{problems:?}");
    assert!(settings.show_line_endings);
}
