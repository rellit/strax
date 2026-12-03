//! Macros: record a sequence of commands and play it back, at every cursor
//! the document has at that moment.

use crate::command::Command;
use crate::document::Document;

/// A recorded sequence of commands.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Macro {
    pub commands: Vec<Command>,
}

/// Records the commands the user interface applies while recording is on.
/// Undo and redo are not recorded: they act on a played macro as a whole.
#[derive(Debug, Default)]
pub struct MacroRecorder {
    recording: Option<Vec<Command>>,
}

impl MacroRecorder {
    /// Starts a new recording; an unfinished one is discarded.
    pub fn start(&mut self) {
        self.recording = Some(Vec::new());
    }

    pub fn is_recording(&self) -> bool {
        self.recording.is_some()
    }

    /// Notes a command the user interface just applied.
    pub fn record(&mut self, command: &Command) {
        if let Some(commands) = &mut self.recording
            && !matches!(command, Command::Undo | Command::Redo)
        {
            commands.push(command.clone());
        }
    }

    /// Ends the recording. `None` if nothing was recording or nothing was
    /// recorded.
    pub fn stop(&mut self) -> Option<Macro> {
        let commands = self.recording.take()?;
        (!commands.is_empty()).then_some(Macro { commands })
    }
}

impl Document {
    /// Plays a macro `times` times as one undo step. Returns whether text or
    /// selections changed.
    pub fn play_macro(&mut self, recorded: &Macro, times: usize) -> bool {
        self.history.seal();
        let first_entry = self.history.undo_len();
        let mut changed = false;
        for _ in 0..times {
            for command in &recorded.commands {
                if !matches!(command, Command::Undo | Command::Redo) {
                    changed |= self.apply(command.clone());
                }
            }
        }
        self.history.group_from(first_entry);
        changed
    }
}
