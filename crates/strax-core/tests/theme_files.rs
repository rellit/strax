//! Changing one colour in the text of a theme file, as the theme editor in
//! the settings dialog does: the rest of the file, comments included,
//! stays as it is (docs/DESIGN.md, "Themes bearbeiten").

use strax_core::{
    Color, ColorKey, Theme, ThemeEditError, ThemeFile, new_theme_file, set_theme_color,
    set_theme_name, theme_file_stem,
};

fn key(path: &str) -> ColorKey {
    ColorKey::named(path).unwrap_or_else(|| panic!("no colour key {path}"))
}

fn set(text: &str, path: &str, hex: u32) -> String {
    set_theme_color(text, key(path), Some(Color::rgb(hex))).expect("colour set")
}

fn remove(text: &str, path: &str) -> String {
    set_theme_color(text, key(path), None).expect("colour removed")
}

fn read(text: &str) -> ThemeFile {
    ThemeFile::read(text).expect("theme file reads")
}

fn theme(text: &str) -> Theme {
    let (theme, problems) = Theme::parse(text, &|name| Theme::builtin(name)).expect("theme parses");
    assert!(problems.is_empty(), "{problems:?}\n{text}");
    theme
}

#[test]
fn a_new_theme_file_extends_its_base_and_sets_nothing() {
    let text = new_theme_file("My Nord", "nord");
    let file = read(&text);
    assert_eq!(file.name.as_deref(), Some("My Nord"));
    assert_eq!(file.extends, "nord");
    assert!(file.colors.is_empty());
    let theme = theme(&text);
    assert_eq!(theme.name, "My Nord");
    assert_eq!(theme.editor, Theme::builtin("nord").expect("nord").editor);
}

#[test]
fn a_file_without_extends_extends_dark() {
    assert_eq!(read("name = \"x\"\n").extends, "dark");
}

#[test]
fn a_theme_file_reads_only_its_own_colors() {
    let file = read(
        "extends = \"light\"\n[ui]\naccent = \"#AA3300\"\nshadow = \"none\"\n\n[editor]\nbackground = \"#FBF8EF\"\n\n[syntax]\nkeyword = \"#123456\"\ncomment = { color = \"#808080\", italic = true }\n\"function.method\" = \"#654321\"\n\n[font]\nligatures = true\n",
    );
    let colors: Vec<(String, Color)> = file
        .colors
        .iter()
        .map(|(key, color)| (key.to_string(), *color))
        .collect();
    assert_eq!(
        colors,
        [
            ("ui.accent".to_string(), Color::rgb(0xAA3300)),
            ("editor.background".to_string(), Color::rgb(0xFBF8EF)),
            ("syntax.keyword".to_string(), Color::rgb(0x123456)),
            ("syntax.comment".to_string(), Color::rgb(0x808080)),
        ]
    );
}

#[test]
fn setting_a_color_adds_its_table() {
    let text = set(
        &new_theme_file("My Nord", "nord"),
        "editor.background",
        0x2B303B,
    );
    assert!(
        text.ends_with("\n[editor]\nbackground = \"#2B303B\"\n"),
        "{text}"
    );
    assert_eq!(theme(&text).editor.background, Color::rgb(0x2B303B));
}

#[test]
fn a_second_color_of_a_table_joins_that_table() {
    let text = new_theme_file("Paper", "light");
    let text = set(&text, "editor.background", 0xFBF8EF);
    let text = set(&text, "syntax.comment", 0x7B88A1);
    let text = set(&text, "editor.cursor", 0xAA3300);
    assert_eq!(text.matches("[editor]").count(), 1, "{text}");
    assert!(
        text.contains("[editor]\nbackground = \"#FBF8EF\"\ncursor = \"#AA3300\"\n"),
        "{text}"
    );
    let file = read(&text);
    assert_eq!(file.colors.len(), 3);
}

#[test]
fn setting_a_color_again_replaces_its_value_and_keeps_the_comment() {
    let text = "extends = \"light\"\n[editor]\n  background = \"#000000\" # paper\n";
    let changed = set(text, "editor.background", 0xFBF8EF);
    assert_eq!(
        changed,
        "extends = \"light\"\n[editor]\n  background = \"#FBF8EF\" # paper\n"
    );
}

#[test]
fn comments_and_other_settings_survive_a_color_change() {
    let text = "# My theme\nextends = \"light\"\n\n[font]\nligatures = true # yes\n\n[editor]\n# the page\nbackground = \"#FBF8EF\"\n\n[cursor]\nshape = \"block\"\n";
    let changed = set(text, "editor.background", 0xFFFFF0);
    let changed = set(&changed, "editor.cursor", 0xAA3300);
    assert_eq!(
        changed,
        "# My theme\nextends = \"light\"\n\n[font]\nligatures = true # yes\n\n[editor]\n# the page\nbackground = \"#FFFFF0\"\ncursor = \"#AA3300\"\n\n[cursor]\nshape = \"block\"\n"
    );
}

#[test]
fn removing_a_color_deletes_its_line() {
    let text = "extends = \"light\"\n[editor]\nbackground = \"#FBF8EF\"\ncursor = \"#AA3300\"\n";
    let changed = remove(text, "editor.background");
    assert_eq!(
        changed,
        "extends = \"light\"\n[editor]\ncursor = \"#AA3300\"\n"
    );
    assert_eq!(
        theme(&changed).editor.background,
        Theme::builtin("light").expect("light").editor.background
    );
}

#[test]
fn taking_back_the_only_color_of_a_table_leaves_the_file_as_it_was() {
    let fresh = new_theme_file("My Light", "light");
    let changed = set(&fresh, "editor.foreground", 0x000000);
    assert_eq!(remove(&changed, "editor.foreground"), fresh);
}

#[test]
fn a_table_that_empties_goes_with_its_gap() {
    let text = "extends = \"dark\"\n\n[editor]\nbackground = \"#2A1F3D\"\n\n[syntax]\ncomment = \"#938D9F\"\n";
    assert_eq!(
        remove(text, "editor.background"),
        "extends = \"dark\"\n\n[syntax]\ncomment = \"#938D9F\"\n"
    );
}

#[test]
fn a_table_with_a_comment_stays_when_it_empties() {
    let text = "[editor]\n# Warmer than Dark\nbackground = \"#2A1F3D\"\n";
    assert_eq!(
        remove(text, "editor.background"),
        "[editor]\n# Warmer than Dark\n"
    );
}

#[test]
fn removing_a_color_the_file_does_not_set_changes_nothing() {
    let text = "extends = \"light\"\n[editor]\ncursor = \"#AA3300\"\n";
    assert_eq!(remove(text, "editor.background"), text);
}

#[test]
fn a_syntax_style_keeps_bold_and_italic_when_its_color_changes() {
    let text = "[syntax]\ncomment = { color = \"#808080\", italic = true }\n";
    let changed = set(text, "syntax.comment", 0x7B88A1);
    assert_eq!(
        changed,
        "[syntax]\ncomment = { color = \"#7B88A1\", italic = true }\n"
    );
    let removed = remove(&changed, "syntax.comment");
    assert_eq!(removed, "[syntax]\ncomment = { italic = true }\n");
    assert!(theme(&removed).syntax_style("comment").italic);
}

#[test]
fn a_syntax_style_without_a_color_gets_one() {
    let text = "[syntax]\nkeyword = { bold = true }\n";
    let changed = set(text, "syntax.keyword", 0x123456);
    assert_eq!(
        changed,
        "[syntax]\nkeyword = { color = \"#123456\", bold = true }\n"
    );
    let style = theme(&changed).syntax_style("keyword");
    assert_eq!(style.color, Color::rgb(0x123456));
    assert!(style.bold);
}

#[test]
fn a_style_with_only_a_color_goes_when_the_color_goes() {
    let text = "[syntax]\nkeyword = { color = \"#123456\" }\nstring = \"#00AA00\"\n";
    assert_eq!(
        remove(text, "syntax.keyword"),
        "[syntax]\nstring = \"#00AA00\"\n"
    );
}

#[test]
fn a_syntax_table_of_its_own_is_edited_in_place() {
    let text = "[syntax.comment]\ncolor = \"#808080\"\nitalic = true\n";
    let changed = set(text, "syntax.comment", 0x7B88A1);
    assert_eq!(
        changed,
        "[syntax.comment]\ncolor = \"#7B88A1\"\nitalic = true\n"
    );
}

#[test]
fn crlf_files_keep_their_line_endings() {
    let text = "extends = \"light\"\r\n[editor]\r\nbackground = \"#000000\"\r\n";
    let changed = set(text, "editor.cursor", 0xAA3300);
    assert_eq!(
        changed,
        "extends = \"light\"\r\n[editor]\r\nbackground = \"#000000\"\r\ncursor = \"#AA3300\"\r\n"
    );
    let added = set(&changed, "diff.added_line", 0x00FF00);
    assert!(!added.replace("\r\n", "").contains('\n'), "{added:?}");
}

#[test]
fn colors_with_alpha_keep_it() {
    let text = set_theme_color("", key("editor.selection"), Color::parse("#1C3F7580"))
        .expect("colour set");
    assert_eq!(
        read(&text).colors[&key("editor.selection")],
        Color::parse("#1C3F7580").expect("colour")
    );
}

#[test]
fn a_layout_the_editor_cannot_change_safely_is_refused() {
    for text in [
        "editor = { background = \"#000000\" }\n",
        "editor.background = \"#000000\"\n",
    ] {
        assert_eq!(
            set_theme_color(text, key("editor.cursor"), Some(Color::rgb(0xFF0000))),
            Err(ThemeEditError::Layout),
            "{text}"
        );
    }
}

#[test]
fn a_broken_file_is_not_changed() {
    let result = set_theme_color(
        "[editor\n",
        key("editor.cursor"),
        Some(Color::rgb(0xFF0000)),
    );
    assert!(
        matches!(result, Err(ThemeEditError::Syntax(_))),
        "{result:?}"
    );
}

#[test]
fn a_theme_file_can_be_renamed() {
    let text = new_theme_file("My Nord", "nord");
    let renamed = set_theme_name(&text, Some("Paper \"2\" \\ blue"));
    assert_eq!(read(&renamed).name.as_deref(), Some("Paper \"2\" \\ blue"));
    assert_eq!(read(&renamed).extends, "nord");
    let unnamed = set_theme_name(&renamed, None);
    assert_eq!(read(&unnamed).name, None);
}

#[test]
fn a_file_name_comes_from_the_theme_name() {
    let free = |_: &str| false;
    assert_eq!(theme_file_stem("My Nord", &free), "my-nord");
    assert_eq!(theme_file_stem("  Rosé  Pine! ", &free), "rosé-pine");
    assert_eq!(theme_file_stem("   ", &free), "theme");
    assert_eq!(
        theme_file_stem("My Nord", &|stem| stem == "my-nord"),
        "my-nord-2"
    );
    // A file named like a theme of Strax would change that theme.
    assert_eq!(theme_file_stem("Dark", &free), "dark-2");
    assert_eq!(theme_file_stem("Nord", &free), "nord-2");
}
