//! Line endings: which kinds a text uses and which one new lines get.

/// A line break. Only these three break lines in Strax; Unicode separators
/// (U+0085, U+2028, U+2029) and form feed do not.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LineEnding {
    Lf,
    CrLf,
    Cr,
}

impl LineEnding {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Lf => "\n",
            Self::CrLf => "\r\n",
            Self::Cr => "\r",
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::Lf => "LF",
            Self::CrLf => "CRLF",
            Self::Cr => "CR",
        }
    }

    /// Line ending for new files: CRLF on Windows, LF elsewhere.
    pub const fn native() -> Self {
        if cfg!(windows) { Self::CrLf } else { Self::Lf }
    }
}

/// How often each kind of line ending occurs.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LineEndingStats {
    pub lf: usize,
    pub crlf: usize,
    pub cr: usize,
}

impl LineEndingStats {
    /// Counts line endings in a text given as consecutive chunks. A CRLF split
    /// across two chunks counts once.
    pub fn scan<'a>(chunks: impl IntoIterator<Item = &'a str>) -> Self {
        let mut lf_total = 0;
        let mut cr_total = 0;
        let mut crlf = 0;
        let mut previous_was_cr = false;
        for chunk in chunks {
            let bytes = chunk.as_bytes();
            if bytes.is_empty() {
                continue;
            }
            // Simple counting loops; the compiler vectorises them.
            lf_total += bytes.iter().filter(|&&b| b == b'\n').count();
            let crs = bytes.iter().filter(|&&b| b == b'\r').count();
            cr_total += crs;
            if previous_was_cr && bytes[0] == b'\n' {
                crlf += 1;
            }
            if crs > 0 {
                crlf += bytes.windows(2).filter(|pair| pair == b"\r\n").count();
            }
            previous_was_cr = bytes[bytes.len() - 1] == b'\r';
        }
        Self {
            lf: lf_total - crlf,
            crlf,
            cr: cr_total - crlf,
        }
    }

    pub fn total(&self) -> usize {
        self.lf + self.crlf + self.cr
    }

    /// More than one kind of line ending.
    pub fn is_mixed(&self) -> bool {
        [self.lf, self.crlf, self.cr]
            .iter()
            .filter(|&&count| count > 0)
            .count()
            > 1
    }

    /// The most frequent line ending; on a tie LF before CRLF before CR.
    pub fn dominant(&self) -> Option<LineEnding> {
        if self.total() == 0 {
            return None;
        }
        let candidates = [
            (self.lf, LineEnding::Lf),
            (self.crlf, LineEnding::CrLf),
            (self.cr, LineEnding::Cr),
        ];
        let max = candidates
            .iter()
            .map(|(count, _)| *count)
            .max()
            .unwrap_or(0);
        candidates
            .into_iter()
            .find(|(count, _)| *count == max)
            .map(|(_, ending)| ending)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_each_kind() {
        let stats = LineEndingStats::scan(["a\nb\r\nc\rd\r\n"]);
        assert_eq!(
            stats,
            LineEndingStats {
                lf: 1,
                crlf: 2,
                cr: 1
            }
        );
        assert!(stats.is_mixed());
        assert_eq!(stats.dominant(), Some(LineEnding::CrLf));
    }

    #[test]
    fn crlf_split_across_chunks_counts_once() {
        let stats = LineEndingStats::scan(["a\r", "\nb\r", "", "c"]);
        assert_eq!(
            stats,
            LineEndingStats {
                lf: 0,
                crlf: 1,
                cr: 1
            }
        );
    }

    #[test]
    fn no_line_endings() {
        let stats = LineEndingStats::scan(["abc"]);
        assert_eq!(stats.total(), 0);
        assert_eq!(stats.dominant(), None);
        assert!(!stats.is_mixed());
    }
}
