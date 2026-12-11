//! Languages and formats: detection from file name and first line, comment
//! tokens, and the syntactic context of a position.

use std::path::Path;
use std::sync::Arc;

use crate::custom_language::{
    CustomId, LanguageDefinition, custom_comment_tokens, custom_definition, custom_detect,
    custom_id, custom_id_of, custom_languages, custom_name, custom_saved,
};

/// A language or file format Strax knows. `PlainText` for everything else.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Language {
    #[default]
    PlainText,
    Bash,
    C,
    Cpp,
    CSharp,
    Css,
    Go,
    Html,
    Java,
    JavaScript,
    Json,
    Markdown,
    Php,
    Python,
    Ruby,
    Rust,
    Sql,
    Toml,
    TypeScript,
    /// TypeScript with JSX.
    Tsx,
    Xml,
    Yaml,
    /// INI files, with their own closing rules.
    Ini,
    // GOAL.md, M32.
    /// Windows batch files (`.bat`, `.cmd`).
    Batch,
    CMake,
    Dart,
    /// Patches and the output of `diff -u`.
    Diff,
    Elixir,
    Haskell,
    Lua,
    Makefile,
    /// Pascal and Delphi.
    Pascal,
    PowerShell,
    R,
    Swift,
    Zig,
    /// An own language from a file in the config folder (GOAL.md, M32).
    Custom(CustomId),
}

/// How a language writes comments.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CommentTokens {
    pub line: Option<&'static str>,
    pub block: Option<(&'static str, &'static str)>,
}

impl Language {
    /// Every language, in the order of the language picker.
    pub const ALL: &'static [Language] = &[
        Language::PlainText,
        Language::Batch,
        Language::C,
        Language::CSharp,
        Language::Cpp,
        Language::CMake,
        Language::Css,
        Language::Dart,
        Language::Diff,
        Language::Elixir,
        Language::Go,
        Language::Haskell,
        Language::Html,
        Language::Ini,
        Language::Java,
        Language::JavaScript,
        Language::Json,
        Language::Lua,
        Language::Makefile,
        Language::Markdown,
        Language::Pascal,
        Language::Php,
        Language::PowerShell,
        Language::Python,
        Language::R,
        Language::Ruby,
        Language::Rust,
        Language::Bash,
        Language::Sql,
        Language::Swift,
        Language::Toml,
        Language::Tsx,
        Language::TypeScript,
        Language::Xml,
        Language::Yaml,
        Language::Zig,
    ];

    /// The name shown in the status bar.
    pub fn name(self) -> &'static str {
        match self {
            Language::Custom(custom) => custom_name(custom),
            Language::PlainText => "Text",
            Language::Bash => "Shell",
            Language::C => "C",
            Language::Cpp => "C++",
            Language::CSharp => "C#",
            Language::Css => "CSS",
            Language::Go => "Go",
            Language::Html => "HTML",
            Language::Ini => "INI",
            Language::Java => "Java",
            Language::JavaScript => "JavaScript",
            Language::Json => "JSON",
            Language::Markdown => "Markdown",
            Language::Php => "PHP",
            Language::Python => "Python",
            Language::Ruby => "Ruby",
            Language::Rust => "Rust",
            Language::Sql => "SQL",
            Language::Toml => "TOML",
            Language::TypeScript => "TypeScript",
            Language::Tsx => "TSX",
            Language::Xml => "XML",
            Language::Yaml => "YAML",
            Language::Batch => "Batch",
            Language::CMake => "CMake",
            Language::Dart => "Dart",
            Language::Diff => "Diff",
            Language::Elixir => "Elixir",
            Language::Haskell => "Haskell",
            Language::Lua => "Lua",
            Language::Makefile => "Makefile",
            Language::Pascal => "Pascal",
            Language::PowerShell => "PowerShell",
            Language::R => "R",
            Language::Swift => "Swift",
            Language::Zig => "Zig",
        }
    }

    /// A stable lower-case identifier, used in settings and the session.
    pub fn id(self) -> &'static str {
        match self {
            Language::Custom(custom) => custom_id(custom),
            Language::PlainText => "text",
            Language::Bash => "shell",
            Language::C => "c",
            Language::Cpp => "cpp",
            Language::CSharp => "csharp",
            Language::Css => "css",
            Language::Go => "go",
            Language::Html => "html",
            Language::Ini => "ini",
            Language::Java => "java",
            Language::JavaScript => "javascript",
            Language::Json => "json",
            Language::Markdown => "markdown",
            Language::Php => "php",
            Language::Python => "python",
            Language::Ruby => "ruby",
            Language::Rust => "rust",
            Language::Sql => "sql",
            Language::Toml => "toml",
            Language::TypeScript => "typescript",
            Language::Tsx => "tsx",
            Language::Xml => "xml",
            Language::Yaml => "yaml",
            Language::Batch => "batch",
            Language::CMake => "cmake",
            Language::Dart => "dart",
            Language::Diff => "diff",
            Language::Elixir => "elixir",
            Language::Haskell => "haskell",
            Language::Lua => "lua",
            Language::Makefile => "makefile",
            Language::Pascal => "pascal",
            Language::PowerShell => "powershell",
            Language::R => "r",
            Language::Swift => "swift",
            Language::Zig => "zig",
        }
    }

    /// The language with this [`id`](Self::id): a built-in one, or an own
    /// language whose file has been read.
    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL
            .iter()
            .copied()
            .find(|language| language.id() == id)
            .or_else(|| custom_id_of(id).map(Language::Custom))
    }

    /// The language a session names: as [`from_id`](Self::from_id), and
    /// an own language whose file is not read yet takes its colours once
    /// it is.
    pub fn from_saved_id(id: &str) -> Self {
        Self::from_id(id)
            .or_else(|| custom_saved(id).map(Language::Custom))
            .unwrap_or_default()
    }

    /// The own languages whose files have been read, by name.
    pub fn custom_languages() -> Vec<Self> {
        let mut languages = custom_languages();
        languages.sort_by_key(|language| language.name().to_lowercase());
        languages
    }

    /// What the file of an own language says; `None` for built-in
    /// languages and own ones whose file is not read.
    pub fn definition(self) -> Option<Arc<LanguageDefinition>> {
        match self {
            Language::Custom(custom) => custom_definition(custom),
            _ => None,
        }
    }

    /// Detects the language from the file name (own languages first),
    /// then from the first line (shebang, XML declaration). Unknown files
    /// are plain text.
    pub fn detect(path: Option<&Path>, first_line: &str) -> Self {
        path.and_then(|path| custom_detect(path).or_else(|| Self::from_path(path)))
            .or_else(|| Self::from_first_line(first_line))
            .unwrap_or_default()
    }

    fn from_path(path: &Path) -> Option<Self> {
        let name = path.file_name()?.to_str()?;
        let by_name = match name {
            "Cargo.lock" | "Pipfile" | "poetry.lock" => Some(Language::Toml),
            "Gemfile" | "Rakefile" | "Vagrantfile" | "Podfile" => Some(Language::Ruby),
            ".bashrc" | ".bash_profile" | ".bash_logout" | ".profile" | ".zshrc" | ".zprofile"
            | "PKGBUILD" => Some(Language::Bash),
            ".editorconfig" | ".gitconfig" | "desktop.ini" => Some(Language::Ini),
            "Makefile" | "makefile" | "GNUmakefile" => Some(Language::Makefile),
            "CMakeLists.txt" => Some(Language::CMake),
            ".Rprofile" => Some(Language::R),
            _ => None,
        };
        if by_name.is_some() {
            return by_name;
        }
        let extension = path.extension()?.to_str()?.to_ascii_lowercase();
        Some(match extension.as_str() {
            "sh" | "bash" | "zsh" | "ksh" => Language::Bash,
            "c" | "h" => Language::C,
            "cc" | "cpp" | "cxx" | "c++" | "hh" | "hpp" | "hxx" | "h++" | "ipp" | "inl" => {
                Language::Cpp
            }
            "cs" | "csx" => Language::CSharp,
            "css" => Language::Css,
            "go" => Language::Go,
            "html" | "htm" | "xhtml" | "shtml" => Language::Html,
            "ini" | "cfg" | "conf" | "properties" | "reg" => Language::Ini,
            "java" => Language::Java,
            "js" | "mjs" | "cjs" | "jsx" => Language::JavaScript,
            "json" | "jsonc" | "json5" | "geojson" | "webmanifest" => Language::Json,
            "md" | "markdown" | "mdown" | "mkd" => Language::Markdown,
            "php" | "phtml" => Language::Php,
            "py" | "pyw" | "pyi" => Language::Python,
            "rb" | "rake" | "gemspec" => Language::Ruby,
            "rs" => Language::Rust,
            "sql" => Language::Sql,
            "toml" => Language::Toml,
            "ts" | "mts" | "cts" => Language::TypeScript,
            "tsx" => Language::Tsx,
            "xml" | "svg" | "xaml" | "xsd" | "xsl" | "xslt" | "csproj" | "vbproj" | "fsproj"
            | "props" | "targets" | "plist" | "resx" | "nuspec" | "rss" | "atom" | "kml"
            | "gpx" | "wsdl" | "config" => Language::Xml,
            "yaml" | "yml" => Language::Yaml,
            "bat" | "cmd" => Language::Batch,
            "cmake" => Language::CMake,
            "dart" => Language::Dart,
            "diff" | "patch" | "rej" => Language::Diff,
            "ex" | "exs" => Language::Elixir,
            "hs" => Language::Haskell,
            "lua" => Language::Lua,
            "mk" | "mak" | "make" => Language::Makefile,
            "pas" | "pp" | "dpr" | "dpk" | "lpr" | "lpk" => Language::Pascal,
            "ps1" | "psm1" | "psd1" => Language::PowerShell,
            "r" => Language::R,
            "swift" => Language::Swift,
            "zig" | "zon" => Language::Zig,
            _ => return None,
        })
    }

    fn from_first_line(line: &str) -> Option<Self> {
        let line = line.trim_start_matches('\u{feff}');
        if line.starts_with("<?xml") {
            return Some(Language::Xml);
        }
        if line
            .get(..9)
            .is_some_and(|start| start.eq_ignore_ascii_case("<!doctype"))
        {
            return Some(Language::Html);
        }
        let interpreter = line.strip_prefix("#!")?;
        let mut words = interpreter.split_whitespace();
        let mut program = words.next()?.rsplit('/').next()?;
        if program == "env" {
            program = words.find(|word| !word.starts_with('-'))?;
        }
        let program = program.trim_end_matches(|c: char| c.is_ascii_digit() || c == '.');
        Some(match program {
            "sh" | "bash" | "zsh" | "ksh" | "dash" => Language::Bash,
            "python" => Language::Python,
            "node" | "deno" | "bun" => Language::JavaScript,
            "ruby" => Language::Ruby,
            "php" => Language::Php,
            "lua" => Language::Lua,
            "pwsh" | "powershell" => Language::PowerShell,
            "Rscript" => Language::R,
            "elixir" => Language::Elixir,
            "runghc" | "runhaskell" => Language::Haskell,
            "swift" => Language::Swift,
            "make" => Language::Makefile,
            _ => return None,
        })
    }

    /// Comment tokens for "toggle comment"; `None` where the format has none.
    pub fn comment_tokens(self) -> CommentTokens {
        const C_LIKE: CommentTokens = CommentTokens {
            line: Some("//"),
            block: Some(("/*", "*/")),
        };
        const HASH: CommentTokens = CommentTokens {
            line: Some("#"),
            block: None,
        };
        const MARKUP: CommentTokens = CommentTokens {
            line: None,
            block: Some(("<!--", "-->")),
        };
        match self {
            Language::Custom(custom) => custom_comment_tokens(custom),
            Language::C
            | Language::Cpp
            | Language::CSharp
            | Language::Go
            | Language::Java
            | Language::JavaScript
            | Language::Rust
            | Language::TypeScript
            | Language::Tsx
            | Language::Php => C_LIKE,
            Language::Css => CommentTokens {
                line: None,
                block: Some(("/*", "*/")),
            },
            Language::Bash
            | Language::Python
            | Language::Ruby
            | Language::Toml
            | Language::Yaml => HASH,
            Language::Ini => CommentTokens {
                line: Some(";"),
                block: None,
            },
            Language::Sql => CommentTokens {
                line: Some("--"),
                block: Some(("/*", "*/")),
            },
            Language::Html | Language::Xml | Language::Markdown => MARKUP,
            Language::Swift | Language::Dart => C_LIKE,
            Language::Zig => CommentTokens {
                line: Some("//"),
                block: None,
            },
            Language::CMake | Language::Elixir | Language::Makefile | Language::R => HASH,
            Language::PowerShell => CommentTokens {
                line: Some("#"),
                block: Some(("<#", "#>")),
            },
            Language::Lua => CommentTokens {
                line: Some("--"),
                block: Some(("--[[", "]]")),
            },
            Language::Haskell => CommentTokens {
                line: Some("--"),
                block: Some(("{-", "-}")),
            },
            Language::Pascal => CommentTokens {
                line: Some("//"),
                block: Some(("{", "}")),
            },
            Language::Batch => CommentTokens {
                line: Some("REM"),
                block: None,
            },
            Language::Json | Language::Diff | Language::PlainText => CommentTokens {
                line: None,
                block: None,
            },
        }
    }
}

/// What kind of text a position lies in, as far as typing rules care.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Scope {
    /// Ordinary code or prose.
    #[default]
    Code,
    /// Inside a string literal.
    String,
    /// Inside a comment.
    Comment,
    /// Inside a markup tag (`<a href="x">`), between `<` and `>`.
    Tag,
}

/// The syntactic context at a position: the innermost language (JavaScript
/// inside an HTML `<script>`) and the scope there.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Context {
    pub language: Language,
    pub scope: Scope,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn detect(name: &str, first_line: &str) -> Language {
        Language::detect(Some(Path::new(name)), first_line)
    }

    #[test]
    fn extensions_decide_the_language() {
        assert_eq!(detect("main.rs", ""), Language::Rust);
        assert_eq!(detect("src/App.TSX", ""), Language::Tsx);
        assert_eq!(detect("index.htm", ""), Language::Html);
        assert_eq!(detect("icon.svg", ""), Language::Xml);
        assert_eq!(detect("notes.txt", ""), Language::PlainText);
    }

    #[test]
    fn well_known_file_names_decide_the_language() {
        assert_eq!(detect("Cargo.lock", ""), Language::Toml);
        assert_eq!(detect("/home/u/.bashrc", ""), Language::Bash);
        assert_eq!(detect("Gemfile", ""), Language::Ruby);
    }

    #[test]
    fn a_shebang_decides_when_the_name_does_not() {
        assert_eq!(detect("deploy", "#!/bin/sh"), Language::Bash);
        assert_eq!(detect("tool", "#!/usr/bin/env python3"), Language::Python);
        assert_eq!(
            detect("run", "#!/usr/bin/env -S node --harmony"),
            Language::JavaScript
        );
        assert_eq!(Language::detect(None, "#!/usr/bin/ruby2.7"), Language::Ruby);
    }

    #[test]
    fn markup_declarations_decide_when_the_name_does_not() {
        assert_eq!(detect("feed", "<?xml version=\"1.0\"?>"), Language::Xml);
        assert_eq!(detect("page", "<!DOCTYPE html>"), Language::Html);
    }

    #[test]
    fn a_first_line_with_wide_characters_is_no_problem() {
        assert_eq!(detect("notes", "Größe: 日本語"), Language::PlainText);
    }

    #[test]
    fn the_name_wins_over_the_first_line() {
        assert_eq!(detect("script.py", "#!/bin/sh"), Language::Python);
    }

    #[test]
    fn the_languages_of_m32_are_detected() {
        assert_eq!(detect("init.lua", ""), Language::Lua);
        assert_eq!(detect("Makefile", ""), Language::Makefile);
        assert_eq!(detect("build.mk", ""), Language::Makefile);
        assert_eq!(detect("CMakeLists.txt", ""), Language::CMake);
        assert_eq!(detect("setup.PS1", ""), Language::PowerShell);
        assert_eq!(detect("run.cmd", ""), Language::Batch);
        assert_eq!(detect("fix.patch", ""), Language::Diff);
        assert_eq!(detect("unit.pas", ""), Language::Pascal);
        assert_eq!(detect("analysis.R", ""), Language::R);
        assert_eq!(detect("App.swift", ""), Language::Swift);
        assert_eq!(detect("main.dart", ""), Language::Dart);
        assert_eq!(detect("build.zig", ""), Language::Zig);
        assert_eq!(detect("Main.hs", ""), Language::Haskell);
        assert_eq!(detect("mix.exs", ""), Language::Elixir);
        assert_eq!(detect("tool", "#!/usr/bin/env lua5.4"), Language::Lua);
        assert_eq!(detect("tool", "#!/usr/bin/env Rscript"), Language::R);
        assert_eq!(detect("tool", "#!/usr/bin/env pwsh"), Language::PowerShell);
    }

    #[test]
    fn ids_round_trip() {
        for &language in Language::ALL {
            assert_eq!(Language::from_id(language.id()), Some(language));
        }
    }
}
