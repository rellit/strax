//! Own languages (GOAL.md, M32; docs/DESIGN.md, "Eigene Sprachen"): the
//! files of the folder `languages` in the config folder are read after the
//! first frame, so they cost the start nothing, and again whenever one
//! changes. Open documents whose language was not chosen by hand are then
//! detected again, and those in an own language get its colours anew.

use std::path::{Path, PathBuf};
use std::time::Duration;

use iced::futures::channel::mpsc;
use iced::{Task, window};
use notify::{RecommendedWatcher, RecursiveMode, Watcher};

use strax_app::folders::Folders;
use strax_app::locale::tr;
use strax_core::{
    LANGUAGE_TEMPLATE, Language, LanguageDefinition, custom_language_id, install_custom_languages,
    write_file_atomically,
};

use super::background::after;
use super::workspace::Content;
use super::{App, Message};

/// Time for an editor to finish writing before the files are read.
const SETTLE: Duration = Duration::from_millis(150);

/// The file "Define a language …" opens, made from the template.
const EXAMPLE_FILE: &str = "example.toml";

/// The watcher of the languages folder and what was last reported.
#[derive(Default)]
pub struct CustomLanguages {
    watcher: Option<RecommendedWatcher>,
    reload_pending: bool,
    /// The problems shown last; the same ones are not shown again.
    reported: Vec<String>,
}

impl std::fmt::Debug for CustomLanguages {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CustomLanguages")
            .field("watching", &self.watcher.is_some())
            .field("reload_pending", &self.reload_pending)
            .field("reported", &self.reported)
            .finish()
    }
}

/// The folder of the language files.
pub fn languages_dir(folders: Option<&Folders>) -> Option<PathBuf> {
    folders.map(|folders| folders.config.join("languages"))
}

impl App {
    /// After the first frame, before the syntax thread starts: reads the
    /// own languages and watches their folder.
    pub(super) fn start_custom_languages(&mut self) -> Task<Message> {
        self.load_custom_languages();
        self.watch_custom_languages()
    }

    /// Reads the language files, detects the languages of open documents
    /// again and reports new problems.
    pub(super) fn load_custom_languages(&mut self) {
        self.custom_languages.reload_pending = false;
        let (definitions, problems) = languages_dir(self.folders.as_ref())
            .map(|dir| read_folder(&dir))
            .unwrap_or_default();
        install_custom_languages(definitions);
        self.detect_languages_again();
        self.restart_custom_syntax();
        if problems != self.custom_languages.reported {
            self.custom_languages.reported.clone_from(&problems);
            if !problems.is_empty() {
                self.report(tr("A language file has problems"), problems.join("\n"));
            }
        }
    }

    /// Documents whose language was detected, not chosen, take the
    /// language the files now give them.
    fn detect_languages_again(&mut self) {
        for (_, window) in &mut self.windows {
            for (_, tab) in window.tabs.iter_mut() {
                if tab.restored.language.is_some() {
                    continue;
                }
                let Content::Ready(document) = &mut tab.content else {
                    continue;
                };
                let first_line = document.line(0).text.into_owned();
                let detected = Language::detect(document.path(), &first_line);
                if detected != document.language() {
                    document.set_language(detected);
                }
            }
        }
    }

    fn watch_custom_languages(&mut self) -> Task<Message> {
        if self.custom_languages.watcher.is_some() || self.startup.bench {
            return Task::none();
        }
        let Some(dir) = languages_dir(self.folders.as_ref()).filter(|dir| dir.is_dir()) else {
            return Task::none();
        };
        let (sender, receiver) = mpsc::unbounded();
        let watcher = notify::recommended_watcher(move |event: notify::Result<notify::Event>| {
            if let Ok(event) = event
                && !event.kind.is_access()
            {
                let _ = sender.unbounded_send(event.paths);
            }
        });
        let watched = watcher.and_then(|mut watcher| {
            watcher
                .watch(&dir, RecursiveMode::NonRecursive)
                .map(|()| watcher)
        });
        match watched {
            Ok(watcher) => {
                self.custom_languages.watcher = Some(watcher);
                Task::run(receiver, Message::LanguageFilesChanged)
            }
            Err(_) => Task::none(),
        }
    }

    /// Something changed in the languages folder: read it again once the
    /// writing has settled.
    pub(super) fn on_language_files_changed(&mut self, paths: Vec<PathBuf>) -> Task<Message> {
        let ours = paths.iter().any(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| custom_language_id(name).is_some())
        });
        if !ours || self.custom_languages.reload_pending {
            return Task::none();
        }
        self.custom_languages.reload_pending = true;
        after(SETTLE).map(|()| Message::ReloadLanguages)
    }

    /// The language picker's "Define a language …": opens the example
    /// file in the languages folder, made from the template if it is not
    /// there.
    pub(super) fn define_language(&mut self, id: window::Id) -> Task<Message> {
        let Some(dir) = languages_dir(self.folders.as_ref()) else {
            self.problem(
                id,
                tr("No configuration folder"),
                tr("Strax found no folder for its settings.").into(),
            );
            return Task::none();
        };
        let file = dir.join(EXAMPLE_FILE);
        if !file.exists() {
            let written = std::fs::create_dir_all(&dir)
                .and_then(|()| write_file_atomically(&file, LANGUAGE_TEMPLATE.as_bytes()));
            if let Err(error) = written {
                let text = format!("{}: {error}", file.display());
                self.problem(id, tr("The language file cannot be written"), text);
                return Task::none();
            }
            self.load_custom_languages();
        }
        Task::batch([
            self.watch_custom_languages(),
            self.open_files(id, vec![file]),
        ])
    }
}

/// The languages of the files in `dir`, by file name, and their problems
/// as lines to show ("nim.toml, line 3: …").
fn read_folder(dir: &Path) -> (Vec<LanguageDefinition>, Vec<String>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return (Vec::new(), Vec::new());
    };
    let mut files: Vec<(String, PathBuf)> = entries
        .flatten()
        .filter_map(|entry| {
            let name = entry.file_name().to_str()?.to_string();
            custom_language_id(&name)?;
            Some((name, entry.path()))
        })
        .collect();
    files.sort();
    let mut definitions = Vec::new();
    let mut problems = Vec::new();
    for (name, path) in files {
        let Some(id) = custom_language_id(&name) else {
            continue;
        };
        let text = match std::fs::read_to_string(&path) {
            Ok(text) => text,
            Err(error) => {
                problems.push(format!("{name}: {error}"));
                continue;
            }
        };
        let (definition, found) = LanguageDefinition::parse(&id, &text);
        problems.extend(found.iter().map(|problem| format!("{name}, {problem}")));
        definitions.extend(definition);
    }
    (definitions, problems)
}
