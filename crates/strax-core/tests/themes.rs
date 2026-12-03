//! Themes: built-in values, theme files with `extends`, and the contrast
//! rules from docs/DESIGN.md.

use strax_core::{Color, CursorShape, Severity, Theme};

fn builtin(name: &str) -> Theme {
    Theme::builtin(name).unwrap_or_else(|| panic!("no built-in theme {name}"))
}

fn parse(text: &str) -> (Theme, Vec<strax_core::Problem>) {
    Theme::parse(text, &|name| Theme::builtin(name)).expect("theme parses")
}

#[test]
fn three_themes_are_built_in() {
    for name in Theme::BUILTIN {
        assert_eq!(builtin(name).name, name);
    }
    assert_eq!(builtin("dark").editor.background, Color::rgb(0x15171E));
    assert_eq!(builtin("light").ui.accent, Color::rgb(0x4450D0));
    assert_eq!(builtin("high-contrast").editor.cursor, Color::rgb(0xFFD23F));
}

#[test]
fn a_theme_with_extends_changes_only_its_own_values() {
    let (theme, problems) = parse(
        "extends = \"light\"\nname = \"Mein\"\n\n[editor]\nbackground = \"#FAFAF5\"\ncursor = \"#FF0000\"\n\n[syntax]\nkeyword = \"#123456\"\n",
    );
    assert!(problems.is_empty(), "{problems:?}");
    let light = builtin("light");
    assert_eq!(theme.name, "Mein");
    assert_eq!(theme.editor.background, Color::rgb(0xFAFAF5));
    assert_eq!(theme.editor.cursor, Color::rgb(0xFF0000));
    assert_eq!(theme.syntax_style("keyword").color, Color::rgb(0x123456));
    assert_eq!(theme.editor.foreground, light.editor.foreground);
    assert_eq!(theme.ui, light.ui);
    assert_eq!(theme.syntax_style("string"), light.syntax_style("string"));
}

#[test]
fn syntax_entries_take_a_color_or_a_style() {
    let (theme, problems) =
        parse("[syntax]\ncomment = { color = \"#808080\", italic = false, bold = true }\n");
    assert!(problems.is_empty(), "{problems:?}");
    let comment = theme.syntax_style("comment");
    assert_eq!(comment.color, Color::rgb(0x808080));
    assert!(comment.bold && !comment.italic);
}

#[test]
fn capture_names_fall_back_to_their_category() {
    let theme = builtin("dark");
    assert_eq!(
        theme.syntax_style("function.method"),
        theme.syntax_style("function")
    );
    assert_eq!(theme.syntax_style("unknown").color, theme.editor.foreground);
}

#[test]
fn a_broken_theme_file_reports_its_line() {
    let error =
        Theme::parse("[editor]\nbackground = \n", &|name| Theme::builtin(name)).unwrap_err();
    assert_eq!(error.line, 2);
    assert_eq!(error.severity, Severity::Error);
}

#[test]
fn bad_values_warn_with_their_line_and_keep_the_base() {
    let (theme, problems) = parse("[editor]\ncursor = \"red\"\nshine = \"#FFFFFF\"\n");
    assert_eq!(theme.editor.cursor, builtin("dark").editor.cursor);
    let lines: Vec<usize> = problems.iter().map(|problem| problem.line).collect();
    assert_eq!(lines, vec![2, 3], "{problems:?}");
}

#[test]
fn an_unknown_base_warns_and_uses_dark() {
    let (theme, problems) = parse("extends = \"sepia\"\n");
    assert_eq!(theme.editor, builtin("dark").editor);
    assert_eq!(problems.len(), 1);
    assert_eq!(problems[0].line, 1);
}

#[test]
fn fonts_and_cursor_can_be_set() {
    let (theme, problems) = parse(
        "[font]\neditor_family = \"Fira Code\"\neditor_size = 14\nline_height = 24\nligatures = true\n\n[cursor]\nshape = \"block\"\nblink = false\n",
    );
    assert!(problems.is_empty(), "{problems:?}");
    assert_eq!(theme.font.editor_family.as_deref(), Some("Fira Code"));
    assert_eq!(theme.font.editor_size, 14.0);
    assert_eq!(theme.font.line_height, 24.0);
    assert!(theme.font.ligatures);
    assert_eq!(theme.cursor.shape, CursorShape::Block);
    assert!(!theme.cursor.blink);
}

#[test]
fn colors_parse_with_and_without_alpha() {
    assert_eq!(Color::parse("#4450d0"), Some(Color::rgb(0x4450D0)));
    assert_eq!(
        Color::parse("#14182820"),
        Some(Color {
            r: 0x14,
            g: 0x18,
            b: 0x28,
            a: 0x20
        })
    );
    assert_eq!(Color::parse("4450D0"), None);
    assert_eq!(Color::parse("#4450D"), None);
}

#[test]
fn contrast_is_computed_like_wcag() {
    let black = Color::rgb(0x000000);
    let white = Color::rgb(0xFFFFFF);
    assert!((black.contrast(white) - 21.0).abs() < 1e-9);
    assert!((white.contrast(white) - 1.0).abs() < 1e-9);
}

/// The contrast rules of docs/DESIGN.md, section „Kontrastregeln“, for the
/// built-in themes, so later colour changes cannot undercut them.
#[test]
fn built_in_themes_keep_the_contrast_rules() {
    for name in Theme::BUILTIN {
        let theme = builtin(name);
        let high = name == "high-contrast";
        let editor = &theme.editor;
        let text_goal = if high { 7.0 } else { 4.5 };
        let check = |what: &str, foreground: Color, background: Color, goal: f64| {
            let ratio = foreground.contrast(background);
            assert!(
                ratio >= goal,
                "{name}: {what} is {ratio:.2}:1, goal {goal}:1"
            );
        };
        check(
            "text on editor background",
            editor.foreground,
            editor.background,
            if high { 7.0 } else { 12.0 },
        );
        check(
            "ui text on chrome",
            theme.ui.text,
            theme.ui.chrome,
            text_goal,
        );
        check(
            "muted text on chrome",
            theme.ui.text_muted,
            theme.ui.chrome,
            text_goal,
        );
        for category in Theme::SYNTAX_CATEGORIES {
            let color = theme.syntax_style(category).color;
            check(category, color, editor.background, text_goal);
            check(
                &format!("{category} on current line"),
                color,
                editor.current_line,
                if high { 7.0 } else { 4.5 },
            );
            check(
                &format!("{category} on selection"),
                color,
                editor.selection,
                3.0,
            );
        }
        check(
            "line numbers on current line",
            editor.line_number,
            editor.current_line,
            text_goal,
        );
        check(
            "invisibles on background",
            editor.whitespace,
            editor.background,
            3.0,
        );
        check(
            "text on find match",
            editor.foreground,
            editor.find_match,
            text_goal,
        );
    }
}
