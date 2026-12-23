//! What the About dialog shows (docs/DESIGN.md, "Über Strax"): version and
//! build, the text for bug reports, and the components compiled into the
//! program with their licenses. The list is embedded and written by
//! `cargo xtask licenses`; it is read when the dialog first shows it, never
//! at start-up.

use std::collections::BTreeMap;
use std::sync::OnceLock;

/// The version of the program.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
/// The commit it was built from, seven digits, or `unknown`.
pub const COMMIT: &str = env!("STRAX_COMMIT");
/// The day it was built, as in `2026-12-23`.
pub const BUILD_DATE: &str = env!("STRAX_BUILD_DATE");
/// The license of Strax itself.
pub const LICENSE: &str = include_str!("../../../LICENSE");

pub const WEBSITE: &str = "https://strax-edit.dev";
pub const SOURCE: &str = env!("CARGO_PKG_REPOSITORY");
pub const ISSUES: &str = concat!(env!("CARGO_PKG_REPOSITORY"), "/issues");

const COMPONENTS: &str = include_str!("../assets/licenses.txt");
const FONT_LICENSE: &str = include_str!("../fonts/OFL.txt");
const COLOUR_THEMES: &str = include_str!("../assets/colour-themes.txt");

/// The system and processor, such as `Linux x86_64`.
pub fn platform() -> String {
    let system = match std::env::consts::OS {
        "linux" => "Linux",
        "windows" => "Windows",
        "macos" => "macOS",
        other => other,
    };
    format!("{system} {}", std::env::consts::ARCH)
}

/// The text for a bug report: version, build, system and what draws. In
/// English whatever the interface speaks, and without personal data.
pub fn diagnostics(renderer: &str) -> String {
    format!(
        "Strax {VERSION}\nCommit: {COMMIT}\nBuild: {BUILD_DATE}\nPlatform: {}\nRenderer: {renderer}",
        platform()
    )
}

/// Something compiled into the program that others wrote.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Component {
    pub name: String,
    pub version: String,
    /// The SPDX expression, such as `MIT OR Apache-2.0`.
    pub license: String,
    pub repository: String,
    /// Places in [`Components::texts`].
    pub texts: Vec<usize>,
}

/// The text of a license.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LicenseText {
    /// The SPDX identifier.
    pub id: String,
    pub name: String,
    /// Paragraphs joined to one line each, so they wrap at any width.
    pub text: String,
}

/// The components and the texts of their licenses.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Components {
    pub list: Vec<Component>,
    pub texts: Vec<LicenseText>,
}

impl Components {
    /// Everything in this program, sorted by name; read on the first call.
    pub fn embedded() -> &'static Self {
        static EMBEDDED: OnceLock<Components> = OnceLock::new();
        EMBEDDED.get_or_init(|| {
            let mut components = Self::parse(COMPONENTS);
            components.add(
                ["JetBrains Mono", "2.304", "OFL-1.1"],
                "SIL Open Font License 1.1",
                FONT_LICENSE,
                "https://github.com/JetBrains/JetBrainsMono",
            );
            components.add(
                ["Colour themes", "", "MIT"],
                "MIT License",
                COLOUR_THEMES,
                "",
            );
            components
                .list
                .sort_by_cached_key(|component| component.name.to_lowercase());
            components
        })
    }

    /// Reads the list `cargo xtask licenses` writes: a line per component
    /// (`@crate`) and per text (`@text`, with the number of lines that
    /// follow), their fields separated by tabs. Other lines are skipped.
    pub fn parse(source: &str) -> Self {
        let mut components = Self::default();
        let mut lines = source.lines();
        while let Some(line) = lines.next() {
            let fields: Vec<&str> = line.split('\t').collect();
            match fields[..] {
                ["@crate", name, version, license, repository, texts] => {
                    components.list.push(Component {
                        name: name.into(),
                        version: version.into(),
                        license: license.into(),
                        repository: repository.into(),
                        texts: texts.split(',').filter_map(|at| at.parse().ok()).collect(),
                    });
                }
                ["@text", id, name, count] => {
                    let count = count.parse().unwrap_or(0);
                    let text: Vec<&str> = lines.by_ref().take(count).collect();
                    components.texts.push(LicenseText {
                        id: id.into(),
                        name: name.into(),
                        text: reflow(&text.join("\n")),
                    });
                }
                _ => {}
            }
        }
        components
    }

    fn add(
        &mut self,
        [name, version, license]: [&str; 3],
        license_name: &str,
        text: &str,
        repository: &str,
    ) {
        self.list.push(Component {
            name: name.into(),
            version: version.into(),
            license: license.into(),
            repository: repository.into(),
            texts: vec![self.texts.len()],
        });
        self.texts.push(LicenseText {
            id: license.into(),
            name: license_name.into(),
            text: reflow(text),
        });
    }

    /// Whether Strax uses `component` under the license `id`: one of its
    /// texts, not every choice an `OR` offers.
    fn uses(&self, component: &Component, id: &str) -> bool {
        component
            .texts
            .iter()
            .filter_map(|text| self.texts.get(*text))
            .any(|text| text.id == id)
    }

    /// The licenses in use with the number of components under each, the
    /// most frequent first.
    pub fn licenses(&self) -> Vec<(&str, usize)> {
        let ids: BTreeMap<&str, ()> = self.texts.iter().map(|text| (&*text.id, ())).collect();
        let mut counts: Vec<(&str, usize)> = ids
            .into_keys()
            .map(|id| {
                let users = self.list.iter().filter(|user| self.uses(user, id));
                (id, users.count())
            })
            .collect();
        counts.sort_by_key(|(_, count)| std::cmp::Reverse(*count));
        counts
    }

    /// The places in `list` of the components with `query` in their name,
    /// under `license` if one is given.
    pub fn matching(&self, query: &str, license: Option<&str>) -> Vec<usize> {
        let query = query.trim().to_lowercase();
        self.list
            .iter()
            .enumerate()
            .filter(|(_, component)| component.name.to_lowercase().contains(&query))
            .filter(|(_, component)| license.is_none_or(|id| self.uses(component, id)))
            .map(|(at, _)| at)
            .collect()
    }
}

/// A license text with the lines of each paragraph joined. Blank lines,
/// list items and changes of the indentation still start a new line.
pub fn reflow(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    // The indentation of the line before; none after a blank line.
    let mut before = None;
    for line in text.lines().map(str::trim_end) {
        if line.is_empty() {
            before = None;
            continue;
        }
        let content = line.trim_start();
        let indent = line.len() - content.len();
        match before {
            None if out.is_empty() => {}
            None => out.push_str("\n\n"),
            Some(last) if last == indent && !starts_item(content) => out.push(' '),
            Some(_) => out.push('\n'),
        }
        out.push_str(content);
        before = Some(indent);
    }
    out
}

/// Whether a line starts with a bullet or a number such as `1.`, `2)` or
/// `(a)`, or is a copyright notice, which each keep their own line.
fn starts_item(line: &str) -> bool {
    let first = line.split_whitespace().next().unwrap_or_default();
    let number = first
        .strip_suffix(['.', ')'])
        .map(|number| number.trim_start_matches('('));
    matches!(first, "-" | "*" | "•" | "Copyright")
        || number.is_some_and(|number| {
            (1..=3).contains(&number.len())
                && number.chars().all(|char| char.is_ascii_alphanumeric())
                && (first.starts_with('(')
                    || number.len() == 1
                    || number.chars().all(|char| char.is_ascii_digit()))
        })
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn the_build_is_known() {
        assert!(!COMMIT.is_empty());
        assert_eq!(BUILD_DATE.len(), "2026-12-23".len(), "{BUILD_DATE}");
    }

    #[test]
    fn diagnostics_name_version_commit_and_renderer() {
        let text = diagnostics("wgpu");
        for part in [VERSION, COMMIT, &platform(), "wgpu"] {
            assert!(text.contains(part), "{part} in {text}");
        }
    }

    #[test]
    fn a_list_is_read_with_its_texts() {
        let source = "# comment\n@crate\ta\t1.0\tMIT OR ISC\thttps://a\t0\n\
                      @text\tMIT\tMIT License\t2\none\ntwo\n\
                      @crate\tb\t2.0\tISC\t\t0,1\n@text\tISC\tISC License\t1\nthree\n";
        let components = Components::parse(source);
        assert_eq!(components.list[1].texts, [0, 1]);
        assert_eq!(components.texts[0].text, "one two");
        assert_eq!(components.texts[1].text, "three");
        assert_eq!(components.licenses(), [("MIT", 2), ("ISC", 1)]);
        assert_eq!(components.matching("A", None), [0]);
        // Used under MIT although the expression offers ISC too.
        assert_eq!(components.matching("", Some("ISC")), [1]);
    }

    #[test]
    fn paragraphs_become_one_line_each() {
        assert_eq!(
            reflow("Permission is\ngranted.\n\n\nTHE SOFTWARE\nIS PROVIDED\n"),
            "Permission is granted.\n\nTHE SOFTWARE IS PROVIDED"
        );
    }

    #[test]
    fn list_items_and_notices_keep_their_lines() {
        assert_eq!(
            reflow("met:\n1. Source\n2. Binary\n(a) more\nand so on\nCopyright A\nCopyright B"),
            "met:\n1. Source\n2. Binary\n(a) more and so on\nCopyright A\nCopyright B"
        );
    }

    #[test]
    fn every_component_has_a_license_text() {
        let components = Components::embedded();
        for name in ["iced", "wasmtime", "JetBrains Mono", "Colour themes"] {
            assert!(
                components
                    .list
                    .iter()
                    .any(|component| component.name == name),
                "{name}"
            );
        }
        for component in &components.list {
            assert!(!component.texts.is_empty(), "{}", component.name);
            for text in &component.texts {
                assert!(
                    !components.texts[*text].text.is_empty(),
                    "{}",
                    component.name
                );
            }
        }
    }

    #[test]
    fn the_embedded_list_has_only_locked_versions() {
        let lock = include_str!("../../../Cargo.lock").replace("\r\n", "\n");
        let locked: HashSet<&str> = lock.split("[[package]]\n").collect();
        for component in Components::parse(COMPONENTS).list {
            let start = format!(
                "name = \"{}\"\nversion = \"{}\"\n",
                component.name, component.version
            );
            assert!(
                locked.iter().any(|package| package.starts_with(&start)),
                "{} {} is not in Cargo.lock: run `cargo xtask licenses`",
                component.name,
                component.version
            );
        }
    }

    #[test]
    fn colour_theme_notices_match_the_release_licenses() {
        let template = include_str!("../../../about.hbs");
        for line in COLOUR_THEMES.lines().filter(|line| line.contains(": ")) {
            assert!(template.contains(line), "about.hbs lacks {line:?}");
        }
    }
}
