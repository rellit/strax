//! The own languages of the running program. [`Language::Custom`] holds a
//! number into this list, so a language stays `Copy` and keeps its
//! identity when its file is read again: entries are only ever added, and
//! reading the files again replaces their definitions. An entry may be
//! known before its file is read (a session names it), or after the file
//! is gone; then the language has a name but no colours.
//!
//! The list is shared by the whole process because names and comment
//! tokens are asked for wherever a language is shown, far from the place
//! that read the files. Names and tokens are kept for the life of the
//! process (`&'static str`); each distinct text once.

use std::collections::BTreeSet;
use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError, RwLock};

use super::LanguageDefinition;
use crate::language::{CommentTokens, Language};

/// The number of an own language; see [`Language::Custom`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct CustomId(u16);

#[derive(Debug)]
struct Entry {
    id: &'static str,
    name: &'static str,
    definition: Option<Arc<LanguageDefinition>>,
    comments: CommentTokens,
}

static ENTRIES: RwLock<Vec<Entry>> = RwLock::new(Vec::new());
static TEXTS: Mutex<BTreeSet<&'static str>> = Mutex::new(BTreeSet::new());

/// More own languages than this are ignored.
const MAX_ENTRIES: usize = u16::MAX as usize;

/// `text` for the life of the process, kept once per distinct text.
fn keep(text: &str) -> &'static str {
    let mut texts = TEXTS.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(kept) = texts.get(text) {
        return kept;
    }
    let kept: &'static str = Box::leak(text.into());
    texts.insert(kept);
    kept
}

fn read<T>(look: impl FnOnce(&[Entry]) -> T) -> T {
    look(&ENTRIES.read().unwrap_or_else(PoisonError::into_inner))
}

/// Makes `definitions` the own languages, in place of those read before.
/// Languages whose file is gone keep their name and lose their colours.
pub fn install_custom_languages(definitions: Vec<LanguageDefinition>) {
    let mut entries = ENTRIES.write().unwrap_or_else(PoisonError::into_inner);
    for entry in entries.iter_mut() {
        entry.definition = None;
        entry.comments = CommentTokens {
            line: None,
            block: None,
        };
    }
    for definition in definitions {
        let Some(index) = index_of(&mut entries, &definition.id) else {
            continue;
        };
        let (line, block) = definition.comment_tokens();
        let entry = &mut entries[index];
        entry.name = keep(&definition.name);
        entry.comments = CommentTokens {
            line: line.map(keep),
            block: block.map(|(start, end)| (keep(start), keep(end))),
        };
        entry.definition = Some(Arc::new(definition));
    }
}

/// The entry of `id`, added if it is new; `None` when the list is full.
fn index_of(entries: &mut Vec<Entry>, id: &str) -> Option<usize> {
    if let Some(index) = entries.iter().position(|entry| entry.id == id) {
        return Some(index);
    }
    if entries.len() >= MAX_ENTRIES {
        return None;
    }
    let id = keep(id);
    entries.push(Entry {
        id,
        name: id,
        definition: None,
        comments: CommentTokens {
            line: None,
            block: None,
        },
    });
    Some(entries.len() - 1)
}

/// The own language with this id if its file has been read.
pub(crate) fn custom_id_of(id: &str) -> Option<CustomId> {
    read(|entries| {
        entries
            .iter()
            .position(|entry| entry.id == id && entry.definition.is_some())
            .map(|index| CustomId(index as u16))
    })
}

/// The own language `id` as a session names it, whether its file is read
/// yet or not; `None` only when the list is full.
pub(crate) fn custom_saved(id: &str) -> Option<CustomId> {
    let mut entries = ENTRIES.write().unwrap_or_else(PoisonError::into_inner);
    index_of(&mut entries, id).map(|index| CustomId(index as u16))
}

/// The id of an own language.
pub(crate) fn custom_id(custom: CustomId) -> &'static str {
    read(|entries| {
        entries
            .get(usize::from(custom.0))
            .map_or("", |entry| entry.id)
    })
}

/// The name of an own language.
pub(crate) fn custom_name(custom: CustomId) -> &'static str {
    read(|entries| {
        entries
            .get(usize::from(custom.0))
            .map_or("", |entry| entry.name)
    })
}

/// The definition of an own language, if its file has been read.
pub(crate) fn custom_definition(custom: CustomId) -> Option<Arc<LanguageDefinition>> {
    read(|entries| entries.get(usize::from(custom.0))?.definition.clone())
}

/// The comment tokens of an own language.
pub(crate) fn custom_comment_tokens(custom: CustomId) -> CommentTokens {
    read(|entries| {
        entries.get(usize::from(custom.0)).map_or(
            CommentTokens {
                line: None,
                block: None,
            },
            |entry| entry.comments,
        )
    })
}

/// Which of `"`, `'` and `` ` `` close themselves in an own language.
pub(crate) fn custom_quotes(custom: CustomId) -> [bool; 3] {
    custom_definition(custom).map_or([false; 3], |definition| definition.quotes())
}

/// The own languages whose files have been read.
pub(crate) fn custom_languages() -> Vec<Language> {
    read(|entries| {
        entries
            .iter()
            .enumerate()
            .filter(|(_, entry)| entry.definition.is_some())
            .map(|(index, _)| Language::Custom(CustomId(index as u16)))
            .collect()
    })
}

/// The own language of a file by its name or ending; whole names first.
pub(crate) fn custom_detect(path: &Path) -> Option<Language> {
    let name = path.file_name()?.to_str()?;
    let extension = path
        .extension()
        .and_then(|extension| extension.to_str())
        .map(str::to_lowercase);
    read(|entries| {
        let defined = || {
            entries
                .iter()
                .enumerate()
                .filter_map(|(index, entry)| Some((index, entry.definition.as_ref()?)))
        };
        let by_name = defined().find(|(_, definition)| {
            definition
                .file_names
                .iter()
                .any(|file_name| file_name == name)
        });
        let by_extension = || {
            let extension = extension.as_deref()?;
            defined().find(|(_, definition)| {
                definition
                    .extensions
                    .iter()
                    .any(|candidate| candidate == extension)
            })
        };
        by_name
            .or_else(by_extension)
            .map(|(index, _)| Language::Custom(CustomId(index as u16)))
    })
}
