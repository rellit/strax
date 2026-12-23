//! The icons of the window chrome as vector paths (docs/DESIGN.md, "Icons"):
//! line icons on a 24-pixel grid, written as SVG path data and compiled into
//! the program. Nothing is decoded at start-up; a path is read while it is
//! drawn, without allocating, and handed to the renderer as segments.
//!
//! The paths are placeholders until the icons are drawn with Claude Design;
//! replacing one means replacing its path string.

/// The size of the grid the paths are drawn on.
pub const GRID: f32 = 24.0;

/// Every icon of the interface.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Icon {
    Paste,
    Cut,
    Copy,
    Undo,
    Redo,
    NextOccurrence,
    AllOccurrences,
    Search,
    Replace,
    GoToLine,
    FindInFiles,
    DuplicateLines,
    DeleteLines,
    SortLines,
    Case,
    Whitespace,
    LineEndings,
    Wrap,
    ZoomIn,
    ZoomOut,
    ZoomReset,
    Encoding,
    Reopen,
    Save,
    LineFeed,
    IndentSpaces,
    IndentTabs,
    IndentWidth,
    Language,
    LineComment,
    BlockComment,
    FoldAll,
    UnfoldAll,
    SplitView,
    About,
    Check,
    /// An indented list: the definitions of a file.
    FunctionList,
    /// A page with a marked part: the document map.
    DocumentMap,
    /// A printer.
    Print,
    /// A page with an arrow down: export as PDF.
    Pdf,
    /// Two windows: a named session.
    Session,
    Compare,
    /// A commit on a line: the last Git commit.
    Commit,
    CompareTabs,
    RemoveDuplicates,
    TrimWhitespace,
    RemoveEmptyLines,
    Base64,
    Url,
    Json,
    Record,
    Play,
    Close,
    Plus,
    ChevronUp,
    ChevronDown,
    ChevronRight,
    ChevronLeft,
    Warning,
    NewFile,
    Open,
    Folder,
    /// Two stacked server units.
    Server,
    /// A prompt in a window: the terminal of a tab.
    Terminal,
    /// "0x": the bytes of a tab in hexadecimal.
    Hex,
    /// A padlock: a read-only tab.
    Lock,
    /// A calendar sheet: insert date and time.
    Calendar,
    /// A numbered list: insert a number sequence.
    Numbers,
    /// A hash sign: checksums.
    Checksum,
    /// Lines with an arrow down beside them: follow a growing file.
    Follow,
    /// A bookmark ribbon: bookmarked lines.
    Bookmark,
    Window,
    Settings,
    /// A new release: an arrow down into a tray.
    Update,
    Minimize,
    Maximize,
    Restore,
    CloseWindow,
}

impl Icon {
    /// Every icon, for tests and previews.
    pub const ALL: [Icon; 76] = [
        Icon::Paste,
        Icon::Cut,
        Icon::Copy,
        Icon::Undo,
        Icon::Redo,
        Icon::NextOccurrence,
        Icon::AllOccurrences,
        Icon::Search,
        Icon::Replace,
        Icon::GoToLine,
        Icon::FindInFiles,
        Icon::DuplicateLines,
        Icon::DeleteLines,
        Icon::SortLines,
        Icon::Case,
        Icon::Whitespace,
        Icon::LineEndings,
        Icon::Wrap,
        Icon::ZoomIn,
        Icon::ZoomOut,
        Icon::ZoomReset,
        Icon::Encoding,
        Icon::Reopen,
        Icon::Save,
        Icon::LineFeed,
        Icon::IndentSpaces,
        Icon::IndentTabs,
        Icon::IndentWidth,
        Icon::Language,
        Icon::LineComment,
        Icon::BlockComment,
        Icon::FoldAll,
        Icon::UnfoldAll,
        Icon::SplitView,
        Icon::About,
        Icon::Check,
        Icon::FunctionList,
        Icon::DocumentMap,
        Icon::Print,
        Icon::Pdf,
        Icon::Session,
        Icon::Compare,
        Icon::CompareTabs,
        Icon::RemoveDuplicates,
        Icon::TrimWhitespace,
        Icon::RemoveEmptyLines,
        Icon::Base64,
        Icon::Url,
        Icon::Json,
        Icon::Record,
        Icon::Play,
        Icon::Close,
        Icon::Plus,
        Icon::ChevronUp,
        Icon::ChevronDown,
        Icon::ChevronRight,
        Icon::ChevronLeft,
        Icon::Warning,
        Icon::NewFile,
        Icon::Open,
        Icon::Folder,
        Icon::Terminal,
        Icon::Hex,
        Icon::Lock,
        Icon::Calendar,
        Icon::Numbers,
        Icon::Checksum,
        Icon::Follow,
        Icon::Bookmark,
        Icon::Window,
        Icon::Settings,
        Icon::Update,
        Icon::Minimize,
        Icon::Maximize,
        Icon::Restore,
        Icon::CloseWindow,
    ];

    /// The SVG path data on the 24-pixel grid.
    pub fn path(self) -> &'static str {
        match self {
            Icon::Paste => {
                "M9 3.5h6v3H9z M8 5H6a1 1 0 0 0-1 1v13a1 1 0 0 0 1 1h12a1 1 0 0 0 1-1V6a1 1 0 0 0-1-1h-2 M9 12h6 M9 16h4"
            }
            Icon::Cut => {
                "M9 17a3 3 0 1 1-6 0a3 3 0 1 1 6 0z M21 17a3 3 0 1 1-6 0a3 3 0 1 1 6 0z M8.2 15L18 4 M15.8 15L6 4"
            }
            Icon::Copy => {
                "M10 8h9a1 1 0 0 1 1 1v10a1 1 0 0 1-1 1h-9a1 1 0 0 1-1-1V9a1 1 0 0 1 1-1z M5 16H4a1 1 0 0 1-1-1V4a1 1 0 0 1 1-1h10a1 1 0 0 1 1 1v1"
            }
            Icon::Undo => "M9 14L4 9l5-5 M4 9h10.5a5.5 5.5 0 0 1 0 11H11",
            Icon::Redo => "M15 14l5-5-5-5 M20 9H9.5a5.5 5.5 0 0 0 0 11H13",
            Icon::NextOccurrence => "M5 5h4 M7 5v14 M5 19h4 M14 12h7 M17.5 8.5v7",
            Icon::AllOccurrences => {
                "M3 5h4 M5 5v14 M3 19h4 M10 5h4 M12 5v14 M10 19h4 M17 5h4 M19 5v14 M17 19h4"
            }
            Icon::Search => "M18 11a7 7 0 1 1-14 0a7 7 0 1 1 14 0z M20.5 20.5L16 16",
            Icon::Replace => "M4 7h12 M13 4l3 3-3 3 M20 17H8 M11 14l-3 3 3 3",
            Icon::GoToLine => "M4 12h11 M11 8l4 4-4 4 M20 5v14",
            Icon::FindInFiles => {
                "M11 19H4a1 1 0 0 1-1-1V6a1 1 0 0 1 1-1h5l2 2h8a1 1 0 0 1 1 1v3 M20 17a3 3 0 1 1-6 0a3 3 0 1 1 6 0z M21.5 21.5l-2.3-2.3"
            }
            Icon::DuplicateLines => "M4 6h10 M4 11h10 M4 16h6 M18 13v8 M14 17h8",
            Icon::DeleteLines => "M4 6h16 M4 11h10 M4 16h6 M15 14l6 6 M21 14l-6 6",
            Icon::SortLines => "M4 6h9 M4 12h6 M4 18h3 M18 5v14 M15 16l3 3 3-3",
            Icon::Case => {
                "M3 19l5-13 5 13 M5 15h6 M20.5 12v7 M20.5 16.5a2.5 2.5 0 1 1-5 0a2.5 2.5 0 1 1 5 0z"
            }
            Icon::Whitespace => "M18 4h-7.5a4 4 0 0 0 0 8H12 M12 4v16 M16 4v16",
            Icon::LineEndings => "M20 5v7a3 3 0 0 1-3 3H5 M9 11l-4 4 4 4",
            Icon::Wrap => "M4 6h16 M4 12h13a3 3 0 0 1 0 6h-4 M15 16l-2 2 2 2 M4 18h5",
            Icon::ZoomIn => {
                "M18 11a7 7 0 1 1-14 0a7 7 0 1 1 14 0z M20.5 20.5L16 16 M8 11h6 M11 8v6"
            }
            Icon::ZoomOut => "M18 11a7 7 0 1 1-14 0a7 7 0 1 1 14 0z M20.5 20.5L16 16 M8 11h6",
            Icon::ZoomReset => {
                "M4 9V5a1 1 0 0 1 1-1h4 M15 4h4a1 1 0 0 1 1 1v4 M20 15v4a1 1 0 0 1-1 1h-4 M9 20H5a1 1 0 0 1-1-1v-4 M9 12h6"
            }
            Icon::Encoding => {
                "M3 19l4.5-12 4.5 12 M4.7 15h5.6 M15 10c1-1.3 2-1.3 3 0c1 1.3 2 1.3 3 0 M15 15c1-1.3 2-1.3 3 0c1 1.3 2 1.3 3 0"
            }
            Icon::Reopen => {
                "M19.5 10A8 8 0 0 0 5 7.5 M4 3.5v4h4 M4.5 14A8 8 0 0 0 19 16.5 M20 20.5v-4h-4"
            }
            Icon::Save => {
                "M5 4h11l4 4v11a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1V5a1 1 0 0 1 1-1z M8 4v5h7V4 M8 20v-6h8v6"
            }
            Icon::LineFeed => "M12 4v15 M7 14l5 5 5-5",
            Icon::IndentSpaces => "M4 6h16 M4 18h16 M5 12h0.01 M8.5 12h0.01 M12 12h8",
            Icon::IndentTabs => "M4 6h16 M4 18h16 M4 12h6 M7.5 9l3 3-3 3 M14 12h6",
            Icon::IndentWidth => "M4 7v10 M20 7v10 M4 12h16 M8 9l-3 3 3 3 M16 9l3 3-3 3",
            Icon::Language => "M8 7l-5 5 5 5 M16 7l5 5-5 5 M14 4l-4 16",
            Icon::LineComment => "M11 4L7 20 M18 4l-4 16",
            Icon::BlockComment => "M7 5L3 19 M21 5l-4 14 M12 8v8 M8.5 10l7 4 M15.5 10l-7 4",
            Icon::FoldAll => "M4 12h16 M8 3l4 4 4-4 M8 21l4-4 4 4",
            Icon::UnfoldAll => "M4 12h16 M8 7l4-4 4 4 M8 17l4 4 4-4",
            Icon::About => "M20 12a8 8 0 1 1-16 0a8 8 0 1 1 16 0z M12 11v5 M12 8h0.01",
            Icon::Check => "M5 12.5l4.5 4.5L19 7.5",
            Icon::SplitView => "M4 5h16v14H4z M12 5v14",
            Icon::FunctionList => "M4 6h2 M9 6h11 M8 12h2 M13 12h7 M8 18h2 M13 18h7",
            Icon::DocumentMap => "M6 3h12v18H6z M9 7h6 M9 10h4 M6 13h12v4H6z",
            Icon::Print => "M7 9V4h10v5 M7 17H4v-8h16v8h-3 M7 13h10v7H7z",
            Icon::Pdf => "M6 3h8l4 4v14H6z M14 3v4h4 M12 10v7 M9 14l3 3 3-3",
            Icon::Session => "M3 8h13v12H3z M3 11h13 M8 8V4h13v12h-5 M8 7h13",
            Icon::Compare => "M3 4h7v16H3z M14 4h7v16h-7z M5.5 9h2 M5.5 13h2 M16.5 9h2 M16.5 13h2",
            Icon::Commit => "M3 12h5.5 M15.5 12H21 M12 8.5a3.5 3.5 0 1 0 0 7a3.5 3.5 0 1 0 0-7z",
            Icon::CompareTabs => {
                "M4 4h16a1 1 0 0 1 1 1v14a1 1 0 0 1-1 1H4a1 1 0 0 1-1-1V5a1 1 0 0 1 1-1z M12 4v16 M6 9h3 M15 9h3 M6 13h3 M15 13h3"
            }
            Icon::RemoveDuplicates => "M4 6h12 M4 10h12 M4 15h7 M15 18h6",
            Icon::TrimWhitespace => {
                "M4 6h8 M4 12h11 M4 18h6 M16 6h0.01 M19 6h0.01 M14 18h0.01 M17 18h0.01 M14 3l8 18"
            }
            Icon::RemoveEmptyLines => "M4 5h16 M4 19h16 M10 9.5l4 5 M14 9.5l-4 5",
            Icon::Base64 => {
                "M10 5H8.5a3.5 3.5 0 0 0-3.5 3.5V15 M5 15a3 3 0 1 0 6 0v-1a3 3 0 0 0-6 0 M18 19V5l-5 9h7"
            }
            Icon::Url => {
                "M10 14a4 4 0 0 0 5.7 0l3-3a4 4 0 0 0-5.7-5.7l-1 1 M14 10a4 4 0 0 0-5.7 0l-3 3a4 4 0 0 0 5.7 5.7l1-1"
            }
            Icon::Json => {
                "M8 4H7a2 2 0 0 0-2 2v4a2 2 0 0 1-2 2a2 2 0 0 1 2 2v4a2 2 0 0 0 2 2h1 M16 4h1a2 2 0 0 1 2 2v4a2 2 0 0 0 2 2a2 2 0 0 0-2 2v4a2 2 0 0 1-2 2h-1 M10 12h0.01 M14 12h0.01"
            }
            Icon::Record => {
                "M20 12a8 8 0 1 1-16 0a8 8 0 1 1 16 0z M15 12a3 3 0 1 1-6 0a3 3 0 1 1 6 0z"
            }
            Icon::Play => "M7 4.5v15l12.5-7.5z",
            Icon::Close => "M6 6l12 12 M18 6L6 18",
            Icon::Plus => "M12 5v14 M5 12h14",
            Icon::ChevronUp => "M6 15l6-6 6 6",
            Icon::ChevronDown => "M6 9l6 6 6-6",
            Icon::ChevronRight => "M9 6l6 6-6 6",
            Icon::ChevronLeft => "M15 6l-6 6 6 6",
            // A triangle with an exclamation mark: contrast warnings of the
            // theme editor, which must not rely on colour alone.
            Icon::Warning => "M12 4l9 16H3z M12 10v4.5 M12 17.3v.2",
            Icon::NewFile => {
                "M14 3H6a1 1 0 0 0-1 1v16a1 1 0 0 0 1 1h12a1 1 0 0 0 1-1V8z M14 3v5h5 M12 11v6 M9 14h6"
            }
            Icon::Open => "M3 18V6a1 1 0 0 1 1-1h5l2 2h7a1 1 0 0 1 1 1v2 M3 18l3-7h15l-3 7z",
            Icon::Folder => {
                "M4 5h5l2 2h9a1 1 0 0 1 1 1v10a1 1 0 0 1-1 1H4a1 1 0 0 1-1-1V6a1 1 0 0 1 1-1z"
            }
            Icon::Server => "M4 4h16v6H4z M4 14h16v6H4z M7.5 7h2 M7.5 17h2",
            Icon::Terminal => {
                "M4 4h16a1 1 0 0 1 1 1v14a1 1 0 0 1-1 1H4a1 1 0 0 1-1-1V5a1 1 0 0 1 1-1z M7 9l3 3-3 3 M12 15h5"
            }
            Icon::Hex => "M8 7a3 5 0 1 0 0 10a3 5 0 1 0 0-10z M14 11l5 6 M19 11l-5 6",
            Icon::Lock => "M6 11h12v9H6z M8.5 11V8a3.5 3.5 0 0 1 7 0v3 M12 15v2",
            Icon::Calendar => {
                "M5 6h14a1 1 0 0 1 1 1v12a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1V7a1 1 0 0 1 1-1z M4 10h16 M8 4v4 M16 4v4"
            }
            Icon::Numbers => {
                "M4.5 5L6 4v5 M10 7h10 M10 12h10 M10 17h10 M4 15.5a1.5 1.5 0 0 1 3 0c0 1-3 2.5-3 3.5h3"
            }
            Icon::Checksum => "M10 4L8 20 M16 4l-2 16 M5 9h15 M4 15h15",
            Icon::Follow => "M4 6h10 M4 10h10 M4 14h6 M18 7v11 M15 15l3 3 3-3",
            Icon::Bookmark => "M7 4h10v16l-5-4-5 4z",
            Icon::Window => {
                "M4 4h16a1 1 0 0 1 1 1v14a1 1 0 0 1-1 1H4a1 1 0 0 1-1-1V5a1 1 0 0 1 1-1z M3 8h18"
            }
            Icon::Settings => {
                "M4 7h10 M18 7h2 M4 17h2 M10 17h10 M18 7a2 2 0 1 1-4 0a2 2 0 1 1 4 0z M10 17a2 2 0 1 1-4 0a2 2 0 1 1 4 0z"
            }
            Icon::Update => "M12 4v11 M7 10.5l5 5 5-5 M4.5 16v3a1 1 0 0 0 1 1h13a1 1 0 0 0 1-1v-3",
            // The window buttons are a size smaller than the other icons,
            // like the system's, so they sit quietly at the window's edge.
            Icon::Minimize => "M7 12h10",
            Icon::Maximize => "M7 7h10v10H7z",
            Icon::Restore => "M7 9h8v8H7z M9 9V7h8v8h-2",
            Icon::CloseWindow => "M7 7l10 10 M17 7L7 17",
        }
    }
}

/// One piece of a path, in grid coordinates.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Segment {
    MoveTo(f32, f32),
    LineTo(f32, f32),
    /// Two control points, then the end point.
    CubicTo(f32, f32, f32, f32, f32, f32),
    /// The control point, then the end point.
    QuadTo(f32, f32, f32, f32),
    Close,
}

/// Why path data cannot be read; `at` is the byte offset.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PathError {
    pub at: usize,
}

/// Reads SVG path data (`M L H V C S Q T A Z`, absolute and relative) and
/// hands each segment to `emit`. Elliptical arcs become cubic curves.
pub fn read_path(data: &str, emit: &mut impl FnMut(Segment)) -> Result<(), PathError> {
    let mut reader = Reader {
        bytes: data.as_bytes(),
        at: 0,
    };
    let mut pen = Pen::default();
    let mut command = None;
    loop {
        reader.skip_separators();
        let Some(&byte) = reader.bytes.get(reader.at) else {
            return Ok(());
        };
        if byte.is_ascii_alphabetic() {
            reader.at += 1;
            command = Some(byte);
            if byte == b'Z' || byte == b'z' {
                pen.close(emit);
                continue;
            }
        } else if command.is_none() {
            return Err(PathError { at: reader.at });
        }
        let Some(current) = command else {
            return Err(PathError { at: reader.at });
        };
        pen.step(current, &mut reader, emit)?;
        // After a move, further pairs are lines.
        command = match current {
            b'M' => Some(b'L'),
            b'm' => Some(b'l'),
            other => Some(other),
        };
    }
}

struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl Reader<'_> {
    fn skip_separators(&mut self) {
        while self
            .bytes
            .get(self.at)
            .is_some_and(|byte| byte.is_ascii_whitespace() || *byte == b',')
        {
            self.at += 1;
        }
    }

    fn number(&mut self) -> Result<f32, PathError> {
        self.skip_separators();
        let start = self.at;
        let mut end = start;
        let mut seen_dot = false;
        let mut seen_exponent = false;
        while let Some(&byte) = self.bytes.get(end) {
            let sign_allowed =
                end == start || (seen_exponent && matches!(self.bytes[end - 1], b'e' | b'E'));
            match byte {
                b'0'..=b'9' => {}
                b'-' | b'+' if sign_allowed => {}
                b'.' if !seen_dot && !seen_exponent => seen_dot = true,
                b'e' | b'E' if !seen_exponent && end > start => seen_exponent = true,
                _ => break,
            }
            end += 1;
        }
        let text =
            std::str::from_utf8(&self.bytes[start..end]).map_err(|_| PathError { at: start })?;
        let value = text.parse::<f32>().map_err(|_| PathError { at: start })?;
        self.at = end;
        Ok(value)
    }

    fn numbers<const N: usize>(&mut self) -> Result<[f32; N], PathError> {
        let mut values = [0.0; N];
        for value in &mut values {
            *value = self.number()?;
        }
        Ok(values)
    }
}

/// Where drawing stands: the current point, the start of the subpath and
/// the last control point (for `S` and `T`).
#[derive(Default)]
struct Pen {
    x: f32,
    y: f32,
    start: (f32, f32),
    last_cubic: Option<(f32, f32)>,
    last_quad: Option<(f32, f32)>,
}

impl Pen {
    fn close(&mut self, emit: &mut impl FnMut(Segment)) {
        emit(Segment::Close);
        (self.x, self.y) = self.start;
        self.last_cubic = None;
        self.last_quad = None;
    }

    fn step(
        &mut self,
        command: u8,
        reader: &mut Reader<'_>,
        emit: &mut impl FnMut(Segment),
    ) -> Result<(), PathError> {
        let relative = command.is_ascii_lowercase();
        let (dx, dy) = if relative {
            (self.x, self.y)
        } else {
            (0.0, 0.0)
        };
        let mut cubic = None;
        let mut quad = None;
        match command.to_ascii_uppercase() {
            b'M' => {
                let [x, y] = reader.numbers()?;
                (self.x, self.y) = (x + dx, y + dy);
                self.start = (self.x, self.y);
                emit(Segment::MoveTo(self.x, self.y));
            }
            b'L' => {
                let [x, y] = reader.numbers()?;
                self.line_to(x + dx, y + dy, emit);
            }
            b'H' => {
                let [x] = reader.numbers()?;
                self.line_to(x + dx, self.y, emit);
            }
            b'V' => {
                let [y] = reader.numbers()?;
                self.line_to(self.x, y + dy, emit);
            }
            b'C' => {
                let [x1, y1, x2, y2, x, y] = reader.numbers()?;
                cubic =
                    Some(self.cubic_to([x1 + dx, y1 + dy, x2 + dx, y2 + dy, x + dx, y + dy], emit));
            }
            b'S' => {
                let [x2, y2, x, y] = reader.numbers()?;
                let (x1, y1) = self.reflected(self.last_cubic);
                cubic = Some(self.cubic_to([x1, y1, x2 + dx, y2 + dy, x + dx, y + dy], emit));
            }
            b'Q' => {
                let [x1, y1, x, y] = reader.numbers()?;
                quad = Some(self.quad_to([x1 + dx, y1 + dy, x + dx, y + dy], emit));
            }
            b'T' => {
                let [x, y] = reader.numbers()?;
                let (x1, y1) = self.reflected(self.last_quad);
                quad = Some(self.quad_to([x1, y1, x + dx, y + dy], emit));
            }
            b'A' => {
                let [rx, ry, rotation] = reader.numbers()?;
                let large = reader.number()? != 0.0;
                let sweep = reader.number()? != 0.0;
                let [x, y] = reader.numbers()?;
                let arc = Arc {
                    from: (self.x, self.y),
                    radii: (rx.abs(), ry.abs()),
                    rotation: rotation.to_radians(),
                    large,
                    sweep,
                    to: (x + dx, y + dy),
                };
                arc.to_cubics(emit);
                (self.x, self.y) = arc.to;
            }
            _ => return Err(PathError { at: reader.at }),
        }
        self.last_cubic = cubic;
        self.last_quad = quad;
        Ok(())
    }

    fn line_to(&mut self, x: f32, y: f32, emit: &mut impl FnMut(Segment)) {
        (self.x, self.y) = (x, y);
        emit(Segment::LineTo(x, y));
    }

    /// Returns the second control point.
    fn cubic_to(
        &mut self,
        [x1, y1, x2, y2, x, y]: [f32; 6],
        emit: &mut impl FnMut(Segment),
    ) -> (f32, f32) {
        emit(Segment::CubicTo(x1, y1, x2, y2, x, y));
        (self.x, self.y) = (x, y);
        (x2, y2)
    }

    /// Returns the control point.
    fn quad_to(&mut self, [x1, y1, x, y]: [f32; 4], emit: &mut impl FnMut(Segment)) -> (f32, f32) {
        emit(Segment::QuadTo(x1, y1, x, y));
        (self.x, self.y) = (x, y);
        (x1, y1)
    }

    /// The control point mirrored at the current point, or the current
    /// point when the last segment was of another kind.
    fn reflected(&self, control: Option<(f32, f32)>) -> (f32, f32) {
        control.map_or((self.x, self.y), |(cx, cy)| {
            (2.0 * self.x - cx, 2.0 * self.y - cy)
        })
    }
}

/// An SVG elliptical arc in endpoint form.
struct Arc {
    from: (f32, f32),
    radii: (f32, f32),
    rotation: f32,
    large: bool,
    sweep: bool,
    to: (f32, f32),
}

impl Arc {
    /// Emits the arc as cubic curves of at most a quarter turn each,
    /// after the SVG implementation notes (appendix B.2.4).
    fn to_cubics(&self, emit: &mut impl FnMut(Segment)) {
        let (x1, y1) = self.from;
        let (x2, y2) = self.to;
        let (mut rx, mut ry) = self.radii;
        if rx == 0.0 || ry == 0.0 || (x1 == x2 && y1 == y2) {
            emit(Segment::LineTo(x2, y2));
            return;
        }
        let (sin, cos) = self.rotation.sin_cos();
        let (hx, hy) = ((x1 - x2) / 2.0, (y1 - y2) / 2.0);
        let x1p = cos * hx + sin * hy;
        let y1p = -sin * hx + cos * hy;
        let lambda = (x1p * x1p) / (rx * rx) + (y1p * y1p) / (ry * ry);
        if lambda > 1.0 {
            rx *= lambda.sqrt();
            ry *= lambda.sqrt();
        }
        let numerator = rx * rx * ry * ry - rx * rx * y1p * y1p - ry * ry * x1p * x1p;
        let denominator = rx * rx * y1p * y1p + ry * ry * x1p * x1p;
        let mut factor = (numerator / denominator).max(0.0).sqrt();
        if self.large == self.sweep {
            factor = -factor;
        }
        let cxp = factor * rx * y1p / ry;
        let cyp = -factor * ry * x1p / rx;
        let cx = cos * cxp - sin * cyp + (x1 + x2) / 2.0;
        let cy = sin * cxp + cos * cyp + (y1 + y2) / 2.0;
        let angle = |ux: f32, uy: f32, vx: f32, vy: f32| {
            let sign = if ux * vy - uy * vx < 0.0 { -1.0 } else { 1.0 };
            let dot =
                (ux * vx + uy * vy) / ((ux * ux + uy * uy).sqrt() * (vx * vx + vy * vy).sqrt());
            sign * dot.clamp(-1.0, 1.0).acos()
        };
        let (ux, uy) = ((x1p - cxp) / rx, (y1p - cyp) / ry);
        let (vx, vy) = ((-x1p - cxp) / rx, (-y1p - cyp) / ry);
        let start = angle(1.0, 0.0, ux, uy);
        let mut delta = angle(ux, uy, vx, vy);
        let turn = std::f32::consts::TAU;
        if !self.sweep && delta > 0.0 {
            delta -= turn;
        } else if self.sweep && delta < 0.0 {
            delta += turn;
        }
        let pieces = (delta.abs() / (turn / 4.0)).ceil().max(1.0);
        let step = delta / pieces;
        let handle = 4.0 / 3.0 * (step / 4.0).tan();
        let point = |theta: f32| {
            let (s, c) = theta.sin_cos();
            let (ex, ey) = (rx * c, ry * s);
            (cos * ex - sin * ey + cx, sin * ex + cos * ey + cy)
        };
        let derivative = |theta: f32| {
            let (s, c) = theta.sin_cos();
            let (dx, dy) = (-rx * s, ry * c);
            (cos * dx - sin * dy, sin * dx + cos * dy)
        };
        let mut theta = start;
        for index in 0..pieces as usize {
            let next = theta + step;
            let (px, py) = point(theta);
            let (qx, qy) = if index + 1 == pieces as usize {
                (x2, y2)
            } else {
                point(next)
            };
            let (dx1, dy1) = derivative(theta);
            let (dx2, dy2) = derivative(next);
            emit(Segment::CubicTo(
                px + handle * dx1,
                py + handle * dy1,
                qx - handle * dx2,
                qy - handle * dy2,
                qx,
                qy,
            ));
            theta = next;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn segments(data: &str) -> Vec<Segment> {
        let mut out = Vec::new();
        read_path(data, &mut |segment| out.push(segment)).expect("path reads");
        out
    }

    #[test]
    fn every_icon_reads_and_stays_on_its_grid() {
        for icon in Icon::ALL {
            let mut points = Vec::new();
            read_path(icon.path(), &mut |segment| match segment {
                Segment::MoveTo(x, y) | Segment::LineTo(x, y) => points.push((x, y)),
                Segment::CubicTo(_, _, _, _, x, y) | Segment::QuadTo(_, _, x, y) => {
                    points.push((x, y))
                }
                Segment::Close => {}
            })
            .unwrap_or_else(|error| panic!("{icon:?}: {error:?}"));
            assert!(!points.is_empty(), "{icon:?} draws nothing");
            for (x, y) in points {
                assert!(
                    (0.0..=GRID).contains(&x) && (0.0..=GRID).contains(&y),
                    "{icon:?} leaves the grid at ({x}, {y})"
                );
            }
        }
    }

    #[test]
    fn relative_commands_continue_from_the_current_point() {
        assert_eq!(
            segments("M4 6h16v2l-2 2H4z"),
            [
                Segment::MoveTo(4.0, 6.0),
                Segment::LineTo(20.0, 6.0),
                Segment::LineTo(20.0, 8.0),
                Segment::LineTo(18.0, 10.0),
                Segment::LineTo(4.0, 10.0),
                Segment::Close,
            ]
        );
    }

    #[test]
    fn pairs_after_a_move_are_lines() {
        assert_eq!(
            segments("m1 2 3 4"),
            [Segment::MoveTo(1.0, 2.0), Segment::LineTo(4.0, 6.0)]
        );
    }

    #[test]
    fn numbers_may_follow_each_other_without_spaces() {
        assert_eq!(
            segments("M.5-1.5L1e1,2"),
            [Segment::MoveTo(0.5, -1.5), Segment::LineTo(10.0, 2.0)]
        );
    }

    #[test]
    fn a_half_circle_arc_ends_where_it_should() {
        let arc = segments("M4 12a8 8 0 0 1 16 0");
        assert_eq!(arc.len(), 3, "{arc:?}");
        let Segment::CubicTo(_, _, _, _, x, y) = arc[2] else {
            panic!("{arc:?}");
        };
        assert_eq!((x, y), (20.0, 12.0));
        // The middle of the upper half circle is at the top.
        let Segment::CubicTo(_, _, _, _, mx, my) = arc[1] else {
            panic!("{arc:?}");
        };
        assert!(
            (mx - 12.0).abs() < 1e-3 && (my - 4.0).abs() < 1e-3,
            "{mx}, {my}"
        );
    }

    #[test]
    fn broken_path_data_names_its_offset() {
        let mut ignore = |_| {};
        assert_eq!(read_path("M4 4 L", &mut ignore), Err(PathError { at: 6 }));
        assert_eq!(read_path("4 4", &mut ignore), Err(PathError { at: 0 }));
    }
}
