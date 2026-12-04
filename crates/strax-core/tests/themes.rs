//! Themes: built-in values, theme files with `extends`, and the contrast
//! rules from docs/DESIGN.md.

use std::fs;

use strax_core::{Color, CursorShape, Settings, Severity, Theme};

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
    assert_eq!(builtin("light").ui.accent, Color::rgb(0x0063FC));
    assert_eq!(builtin("high-contrast").editor.cursor, Color::rgb(0xFFD23F));
}

/// The hue of `color` in degrees, 0 to 360.
fn hue(color: Color) -> f64 {
    let [r, g, b] = [color.r, color.g, color.b].map(|channel| f64::from(channel) / 255.0);
    let max = r.max(g).max(b);
    let spread = max - r.min(g).min(b);
    if spread == 0.0 {
        return 0.0;
    }
    let sector = if max == r {
        ((g - b) / spread).rem_euclid(6.0)
    } else if max == g {
        (b - r) / spread + 2.0
    } else {
        (r - g) / spread + 4.0
    };
    sector * 60.0
}

#[test]
fn light_and_dark_take_their_accent_from_the_logo_blue() {
    // The logo runs from #00AEFF (hue 199) to #0040DC (hue 223); indigo,
    // the accent before the logo, lies at 235.
    for name in ["light", "dark"] {
        let theme = builtin(name);
        for (what, color) in [("accent", theme.ui.accent), ("cursor", theme.editor.cursor)] {
            let hue = hue(color);
            assert!(
                (199.0..=223.0).contains(&hue),
                "{name}: {what} has hue {hue:.0}"
            );
        }
    }
}

#[test]
fn the_default_theme_is_the_builtin_dark_one() {
    assert_eq!(Theme::default(), builtin("dark"));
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
        let ui = &theme.ui;
        check("text on accent", ui.accent_on, ui.accent, text_goal);
        check(
            "strong accent on soft accent",
            ui.accent_strong,
            ui.accent_soft,
            text_goal,
        );
        // Shapes without text (logo, focus, cursor) need 3:1.
        check("accent on chrome", ui.accent, ui.chrome, 3.0);
        check(
            "cursor on background",
            editor.cursor,
            editor.background,
            3.0,
        );
    }
}

#[test]
fn popular_free_themes_come_with_their_published_palettes() {
    assert_eq!(Theme::PORTED.len(), 14);
    for ported in Theme::PORTED {
        assert_eq!(builtin(ported.name).name, ported.name);
        assert!(!Theme::BUILTIN.contains(&ported.name));
    }
    let mocha = builtin("catppuccin-mocha");
    assert_eq!(mocha.editor.background, Color::rgb(0x1E1E2E));
    assert_eq!(mocha.editor.foreground, Color::rgb(0xCDD6F4));
    assert_eq!(mocha.syntax_style("keyword").color, Color::rgb(0xCBA6F7));
    assert_eq!(
        builtin("catppuccin-latte").editor.background,
        Color::rgb(0xEFF1F5)
    );
    assert_eq!(
        builtin("dracula").syntax_style("string").color,
        Color::rgb(0xF1FA8C)
    );
    assert_eq!(builtin("nord").ui.accent, Color::rgb(0x88C0D0));
    assert_eq!(
        builtin("rose-pine-dawn").editor.foreground,
        Color::rgb(0x464261)
    );
}

/// The text colours of a ported theme are its original's, some of which
/// are faint on purpose (Solarized). What Strax adds around them, the
/// window, keeps Strax's rules.
#[test]
fn ported_themes_keep_the_window_readable() {
    for ported in Theme::PORTED {
        let theme = builtin(ported.name);
        let (ui, editor) = (&theme.ui, &theme.editor);
        let name = ported.name;
        let check = |what: &str, foreground: Color, background: Color, goal: f64| {
            let ratio = foreground.contrast(background);
            assert!(
                ratio >= goal,
                "{name}: {what} is {ratio:.2}:1, goal {goal}:1"
            );
        };
        check("ui text on chrome", ui.text, ui.chrome, 4.5);
        check("muted text on chrome", ui.text_muted, ui.chrome, 4.5);
        check("muted text on ribbon", ui.text_muted, ui.ribbon, 4.5);
        check("text on accent", ui.accent_on, ui.accent, 4.5);
        check(
            "strong accent on soft accent",
            ui.accent_strong,
            ui.accent_soft,
            4.5,
        );
        check("accent on chrome", ui.accent, ui.chrome, 3.0);
        check(
            "line numbers on current line",
            editor.line_number,
            editor.current_line,
            4.5,
        );
        check(
            "text on find match",
            editor.foreground,
            editor.find_match,
            4.5,
        );
        check(
            "text on editor background",
            editor.foreground,
            editor.background,
            4.0,
        );
    }
}

#[test]
fn a_theme_file_can_extend_a_ported_theme() {
    let (theme, problems) = parse("extends = \"nord\"\n\n[editor]\ncursor = \"#FF0000\"\n");
    assert!(problems.is_empty(), "{problems:?}");
    assert_eq!(theme.editor.background, Color::rgb(0x2E3440));
    assert_eq!(theme.editor.cursor, Color::rgb(0xFF0000));
}

fn themes_folder(files: &[(&str, &str)]) -> tempfile::TempDir {
    let dir = tempfile::tempdir().expect("temporary directory");
    for (name, text) in files {
        fs::write(dir.path().join(format!("{name}.toml")), text).expect("write theme");
    }
    dir
}

#[test]
fn a_theme_file_with_three_colors_takes_the_rest_from_its_base() {
    let dir = themes_folder(&[(
        "paper",
        "extends = \"light\"\n[editor]\nbackground = \"#FBF8EF\"\ncursor = \"#AA3300\"\nselection = \"#EADFC0\"\n",
    )]);
    let loaded = Theme::load("paper", Some(dir.path()));
    assert!(loaded.problems.is_empty(), "{:?}", loaded.problems);
    let light = builtin("light");
    let mut expected = light.editor;
    expected.background = Color::rgb(0xFBF8EF);
    expected.cursor = Color::rgb(0xAA3300);
    expected.selection = Color::rgb(0xEADFC0);
    assert_eq!(loaded.theme.editor, expected);
    assert_eq!(loaded.theme.ui, light.ui);
    assert_eq!(loaded.theme.name, "paper");
}

#[test]
fn a_theme_file_can_extend_another_theme_file() {
    let dir = themes_folder(&[
        (
            "base",
            "extends = \"light\"\n[editor]\ncursor = \"#AA3300\"\n",
        ),
        (
            "child",
            "extends = \"base\"\n[editor]\nbackground = \"#FBF8EF\"\n",
        ),
    ]);
    let loaded = Theme::load("child", Some(dir.path()));
    assert!(loaded.problems.is_empty(), "{:?}", loaded.problems);
    assert_eq!(loaded.theme.editor.cursor, Color::rgb(0xAA3300));
    assert_eq!(loaded.theme.editor.background, Color::rgb(0xFBF8EF));
    let names: Vec<_> = loaded
        .files
        .iter()
        .map(|path| path.file_name().unwrap().to_string_lossy().into_owned())
        .collect();
    assert_eq!(names, ["child.toml", "base.toml"]);
}

#[test]
fn a_file_named_like_a_built_in_theme_extends_the_built_in_one() {
    let dir = themes_folder(&[(
        "dark",
        "extends = \"dark\"\n[editor]\ncursor = \"#FF0000\"\n",
    )]);
    let loaded = Theme::load("dark", Some(dir.path()));
    assert!(loaded.problems.is_empty(), "{:?}", loaded.problems);
    assert_eq!(loaded.theme.editor.cursor, Color::rgb(0xFF0000));
    assert_eq!(
        loaded.theme.editor.background,
        builtin("dark").editor.background
    );
}

#[test]
fn a_cycle_of_theme_files_warns_and_stops() {
    let dir = themes_folder(&[
        ("one", "extends = \"two\"\n"),
        ("two", "extends = \"one\"\n"),
    ]);
    let loaded = Theme::load("one", Some(dir.path()));
    assert_eq!(loaded.theme.editor, builtin("dark").editor);
    assert_eq!(loaded.problems.len(), 1, "{:?}", loaded.problems);
    assert!(loaded.problems[0].to_string().contains("two.toml"));
}

#[test]
fn a_broken_theme_file_falls_back_to_the_built_in_theme_and_names_the_line() {
    let dir = themes_folder(&[("broken", "extends = \"light\"\n[editor\ncursor = 1\n")]);
    let loaded = Theme::load("broken", Some(dir.path()));
    assert_eq!(loaded.theme, builtin("dark"));
    assert_eq!(loaded.problems.len(), 1);
    let problem = &loaded.problems[0];
    assert_eq!(problem.problem.line, 2);
    assert_eq!(problem.problem.severity, Severity::Error);
    assert!(problem.to_string().contains("broken.toml"), "{problem}");
}

#[test]
fn an_unknown_theme_name_falls_back_with_a_message() {
    let dir = themes_folder(&[]);
    let loaded = Theme::load("sepia", Some(dir.path()));
    assert_eq!(loaded.theme, builtin("dark"));
    assert_eq!(loaded.problems.len(), 1);
}

#[test]
fn built_in_themes_load_without_a_themes_folder() {
    let loaded = Theme::load("high-contrast", None);
    assert!(loaded.problems.is_empty());
    assert!(loaded.files.is_empty());
    assert_eq!(loaded.theme, builtin("high-contrast"));
}

#[test]
fn the_system_appearance_picks_the_light_or_dark_theme() {
    let mut settings = Settings {
        theme: "high-contrast".into(),
        ..Settings::default()
    };
    assert_eq!(settings.theme_for(Some(true)), "high-contrast");
    settings.theme_light = Some("paper".into());
    settings.theme_dark = Some("night".into());
    assert_eq!(settings.theme_for(Some(false)), "paper");
    assert_eq!(settings.theme_for(Some(true)), "night");
    assert_eq!(settings.theme_for(None), "high-contrast");
}

#[test]
fn variables_and_punctuation_follow_the_text_color() {
    let (theme, problems) = parse("[editor]\nforeground = \"#123456\"\n");
    assert!(problems.is_empty(), "{problems:?}");
    assert_eq!(theme.syntax_style("variable").color, Color::rgb(0x123456));
    assert_eq!(
        theme.syntax_style("punctuation.bracket").color,
        Color::rgb(0x123456)
    );
}
