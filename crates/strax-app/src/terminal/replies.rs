//! Answers to what a program asks the terminal: where the cursor is, which
//! terminal this is, whether it is fine. Programs such as fish, vim or
//! PowerShell wait for these answers; without them they hang or guess.
//! Also keeps the title a program sets.

use vt100::{Callbacks, Screen};

/// What the emulator collected while parsing: answers to send back to the
/// shell and the window title.
#[derive(Debug, Default)]
pub struct Replies {
    answers: Vec<u8>,
    title: Option<String>,
}

impl Replies {
    /// The answers collected since the last call, to be written to the
    /// shell.
    pub fn take(&mut self) -> Vec<u8> {
        std::mem::take(&mut self.answers)
    }

    /// The title the program set last (OSC 0 or 2), if any.
    pub fn title(&self) -> Option<&str> {
        self.title.as_deref()
    }
}

impl Callbacks for Replies {
    fn set_window_title(&mut self, _: &mut Screen, title: &[u8]) {
        self.title = Some(String::from_utf8_lossy(title).into_owned());
    }

    fn unhandled_csi(
        &mut self,
        screen: &mut Screen,
        first: Option<u8>,
        second: Option<u8>,
        params: &[&[u16]],
        c: char,
    ) {
        if second.is_some() {
            return;
        }
        let param = params.first().and_then(|param| param.first()).copied();
        let answer = match (first, c, param) {
            // Device status report: "all is well".
            (None, 'n', Some(5)) => "\x1b[0n".to_string(),
            // Cursor position report, 1-based (DSR 6 and DECXCPR).
            (None, 'n', Some(6)) => {
                let (row, col) = screen.cursor_position();
                format!("\x1b[{};{}R", u32::from(row) + 1, u32::from(col) + 1)
            }
            (Some(b'?'), 'n', Some(6)) => {
                let (row, col) = screen.cursor_position();
                format!("\x1b[?{};{}R", u32::from(row) + 1, u32::from(col) + 1)
            }
            // Primary device attributes: a VT100 with advanced video, as
            // xterm.js answers.
            (None, 'c', None | Some(0)) => "\x1b[?1;2c".to_string(),
            // Secondary device attributes: type, version, keyboard.
            (Some(b'>'), 'c', None | Some(0)) => "\x1b[>0;10;1c".to_string(),
            _ => return,
        };
        self.answers.extend_from_slice(answer.as_bytes());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parser() -> vt100::Parser<Replies> {
        vt100::Parser::new_with_callbacks(
            vt100::Parser::<()>::DEFAULT_ROWS,
            vt100::Parser::<()>::DEFAULT_COLS,
            0,
            Replies::default(),
        )
    }

    fn answer(output: &str) -> String {
        let mut parser = parser();
        parser.process(output.as_bytes());
        String::from_utf8(parser.callbacks_mut().take()).expect("ASCII")
    }

    #[test]
    fn the_cursor_position_is_reported_one_based() {
        assert_eq!(answer("ab\r\ncd\x1b[6n"), "\x1b[2;3R");
    }

    #[test]
    fn the_private_cursor_position_report_has_a_question_mark() {
        assert_eq!(answer("\x1b[?6n"), "\x1b[?1;1R");
    }

    #[test]
    fn the_status_report_says_all_is_well() {
        assert_eq!(answer("\x1b[5n"), "\x1b[0n");
    }

    #[test]
    fn device_attributes_name_a_vt100_with_advanced_video() {
        assert_eq!(answer("\x1b[c"), "\x1b[?1;2c");
        assert_eq!(answer("\x1b[0c"), "\x1b[?1;2c");
        assert_eq!(answer("\x1b[>c"), "\x1b[>0;10;1c");
    }

    #[test]
    fn answers_are_taken_once() {
        let mut parser = parser();
        parser.process(b"\x1b[5n");
        assert!(!parser.callbacks_mut().take().is_empty());
        assert!(parser.callbacks_mut().take().is_empty());
    }

    #[test]
    fn unknown_questions_get_no_answer() {
        assert_eq!(answer("\x1b[18t\x1b[?2026$p"), "");
    }

    #[test]
    fn a_program_can_set_the_title() {
        let mut parser = parser();
        parser.process(b"\x1b]2;vim notes.txt\x07");
        assert_eq!(parser.callbacks().title(), Some("vim notes.txt"));
    }
}
