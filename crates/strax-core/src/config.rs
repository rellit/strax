//! Reading TOML files written by people (settings, session, themes): every
//! problem is reported with its line, and a bad value never spoils the rest.

use std::fmt;

use toml::de::{DeTable, DeValue};

/// How bad a [`Problem`] is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    /// The value was ignored; the default applies.
    Warning,
    /// The file could not be read at all; all defaults apply.
    Error,
}

/// Something wrong in a TOML file, with the line (counted from 1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    pub line: usize,
    pub message: String,
    pub severity: Severity,
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}: {}", self.line, self.message)
    }
}

/// The 1-based line of a byte offset.
pub(crate) fn line_of(text: &str, byte: usize) -> usize {
    text.as_bytes()[..byte.min(text.len())]
        .iter()
        .filter(|&&b| b == b'\n')
        .count()
        + 1
}

/// A parsed TOML document plus the problems found while reading values.
pub(crate) struct Reader<'a> {
    text: &'a str,
    pub problems: Vec<Problem>,
}

/// One table of the document, with the path for messages (`language.rust`).
pub(crate) struct Table<'a, 'r> {
    reader: &'r mut Reader<'a>,
    table: &'r DeTable<'a>,
    /// Byte offset of the table, for problems about the table itself.
    at: usize,
    path: String,
}

impl<'a> Reader<'a> {
    /// Parses `text`. A syntax error is returned as a [`Severity::Error`].
    pub fn parse(text: &'a str) -> Result<(Self, toml::Spanned<DeTable<'a>>), Problem> {
        match DeTable::parse(text) {
            Ok(table) => Ok((
                Self {
                    text,
                    problems: Vec::new(),
                },
                table,
            )),
            Err(error) => Err(Problem {
                line: error.span().map_or(1, |span| line_of(text, span.start)),
                message: error.message().trim().to_string(),
                severity: Severity::Error,
            }),
        }
    }

    pub fn table<'r>(&'r mut self, table: &'r toml::Spanned<DeTable<'a>>) -> Table<'a, 'r> {
        Table {
            at: table.span().start,
            table: table.get_ref(),
            reader: self,
            path: String::new(),
        }
    }

    fn warn(&mut self, at: usize, message: String) {
        let line = line_of(self.text, at);
        self.problems.push(Problem {
            line,
            message,
            severity: Severity::Warning,
        });
    }
}

impl<'a, 'r> Table<'a, 'r> {
    fn key_name(&self, key: &str) -> String {
        if self.path.is_empty() {
            key.to_string()
        } else {
            format!("{}.{key}", self.path)
        }
    }

    fn value(&self, key: &str) -> Option<&'r toml::Spanned<DeValue<'a>>> {
        self.table.get(key)
    }

    fn wrong_type(&mut self, key: &str, expected: &str) {
        if let Some(value) = self.value(key) {
            let message = format!(
                "'{}' must be {expected}, found {}",
                self.key_name(key),
                value.get_ref().type_str()
            );
            self.reader.warn(value.span().start, message);
        }
    }

    /// A boolean, or `None` if missing or not a boolean (with a warning).
    pub fn bool(&mut self, key: &str) -> Option<bool> {
        let value = self.value(key)?;
        let result = value.get_ref().as_bool();
        if result.is_none() {
            self.wrong_type(key, "true or false");
        }
        result
    }

    /// A string, or `None` if missing or not a string (with a warning).
    pub fn string(&mut self, key: &str) -> Option<String> {
        let value = self.value(key)?;
        let result = value.get_ref().as_str().map(str::to_string);
        if result.is_none() {
            self.wrong_type(key, "a string");
        }
        result
    }

    /// An integer within `range`, or `None` (with a warning).
    pub fn integer(&mut self, key: &str, range: std::ops::RangeInclusive<i64>) -> Option<i64> {
        let value = self.value(key)?;
        let parsed = value.get_ref().as_integer().and_then(|integer| {
            i64::from_str_radix(&integer.as_str().replace('_', ""), integer.radix()).ok()
        });
        match parsed {
            Some(number) if range.contains(&number) => Some(number),
            Some(number) => {
                let message = format!(
                    "'{}' must be between {} and {}, found {number}",
                    self.key_name(key),
                    range.start(),
                    range.end()
                );
                self.reader.warn(value.span().start, message);
                None
            }
            None => {
                self.wrong_type(key, "a whole number");
                None
            }
        }
    }

    /// A number (integer or float) within `range`, or `None` (with a warning).
    pub fn number(&mut self, key: &str, range: std::ops::RangeInclusive<f64>) -> Option<f64> {
        let value = self.value(key)?;
        let parsed = match value.get_ref() {
            DeValue::Float(float) => float.as_str().replace('_', "").parse::<f64>().ok(),
            DeValue::Integer(integer) => {
                i64::from_str_radix(&integer.as_str().replace('_', ""), integer.radix())
                    .ok()
                    .map(|number| number as f64)
            }
            _ => None,
        };
        match parsed {
            Some(number) if range.contains(&number) => Some(number),
            Some(number) => {
                let message = format!(
                    "'{}' must be between {} and {}, found {number}",
                    self.key_name(key),
                    range.start(),
                    range.end()
                );
                self.reader.warn(value.span().start, message);
                None
            }
            None => {
                self.wrong_type(key, "a number");
                None
            }
        }
    }

    /// One of `choices` (by name), or `None` (with a warning listing them).
    pub fn choice<T: Copy>(&mut self, key: &str, choices: &[(&str, T)]) -> Option<T> {
        let value = self.value(key)?;
        let Some(text) = value.get_ref().as_str() else {
            let names: Vec<_> = choices
                .iter()
                .map(|(name, _)| format!("\"{name}\""))
                .collect();
            self.wrong_type(key, &format!("one of {}", names.join(", ")));
            return None;
        };
        let found = choices
            .iter()
            .find(|(name, _)| *name == text)
            .map(|(_, choice)| *choice);
        if found.is_none() {
            let names: Vec<_> = choices
                .iter()
                .map(|(name, _)| format!("\"{name}\""))
                .collect();
            let message = format!(
                "'{}' must be one of {}, found \"{text}\"",
                self.key_name(key),
                names.join(", ")
            );
            self.reader.warn(value.span().start, message);
        }
        found
    }

    /// An array of strings; other items are skipped with a warning.
    pub fn strings(&mut self, key: &str) -> Option<Vec<String>> {
        let value = self.value(key)?;
        let Some(array) = value.get_ref().as_array() else {
            self.wrong_type(key, "a list of strings");
            return None;
        };
        let mut strings = Vec::new();
        for item in array.iter() {
            match item.get_ref().as_str() {
                Some(text) => strings.push(text.to_string()),
                None => {
                    let message = format!("'{}' may only contain strings", self.key_name(key));
                    self.reader.warn(item.span().start, message);
                }
            }
        }
        Some(strings)
    }

    /// An array of delimiters: a string stands for itself at both ends, a
    /// list of two strings for a start and an end. Empty and other items
    /// are skipped with a warning.
    pub fn delimiters(&mut self, key: &str) -> Option<Vec<(String, String)>> {
        let value = self.value(key)?;
        let Some(array) = value.get_ref().as_array() else {
            self.wrong_type(key, "a list of strings and pairs of strings");
            return None;
        };
        let mut delimiters = Vec::new();
        for item in array.iter() {
            let found = match item.get_ref() {
                DeValue::String(text) => Some((text.to_string(), text.to_string())),
                DeValue::Array(pair) => match pair
                    .iter()
                    .map(|end| end.get_ref().as_str())
                    .collect::<Vec<_>>()[..]
                {
                    [Some(start), Some(end)] => Some((start.to_string(), end.to_string())),
                    _ => None,
                },
                _ => None,
            };
            match found {
                Some((start, end)) if !start.is_empty() && !end.is_empty() => {
                    delimiters.push((start, end));
                }
                _ => {
                    let message = format!(
                        "'{}' may only contain non-empty strings and pairs [\"start\", \"end\"]",
                        self.key_name(key)
                    );
                    self.reader.warn(item.span().start, message);
                }
            }
        }
        Some(delimiters)
    }

    /// An array of whole numbers within `range`; other items are skipped
    /// with a warning.
    pub fn integers(
        &mut self,
        key: &str,
        range: std::ops::RangeInclusive<i64>,
    ) -> Option<Vec<i64>> {
        let value = self.value(key)?;
        let Some(array) = value.get_ref().as_array() else {
            self.wrong_type(key, "a list of whole numbers");
            return None;
        };
        let mut numbers = Vec::new();
        for item in array.iter() {
            let number = match item.get_ref() {
                DeValue::Integer(integer) => {
                    i64::from_str_radix(&integer.as_str().replace('_', ""), integer.radix()).ok()
                }
                _ => None,
            };
            match number {
                Some(number) if range.contains(&number) => numbers.push(number),
                _ => {
                    let message = format!(
                        "'{}' may only contain whole numbers from {} to {}",
                        self.key_name(key),
                        range.start(),
                        range.end()
                    );
                    self.reader.warn(item.span().start, message);
                }
            }
        }
        Some(numbers)
    }

    /// A sub-table, or `None` (with a warning if `key` is not a table).
    pub fn table<'s>(&'s mut self, key: &str) -> Option<Table<'a, 's>> {
        let value = self.value(key)?;
        let Some(table) = value.get_ref().as_table() else {
            self.wrong_type(key, "a table");
            return None;
        };
        let path = self.key_name(key);
        Some(Table {
            reader: self.reader,
            table,
            at: value.span().start,
            path,
        })
    }

    /// Calls `read` for every table in the array of tables under `key`
    /// (`[[window]]`); other items are skipped with a warning.
    pub fn for_each_table(&mut self, key: &str, mut read: impl FnMut(&mut Table<'a, '_>)) {
        let Some(value) = self.value(key) else {
            return;
        };
        let Some(array) = value.get_ref().as_array() else {
            self.wrong_type(key, "a list of tables");
            return;
        };
        let path = self.key_name(key);
        for item in array.iter() {
            match item.get_ref().as_table() {
                Some(table) => read(&mut Table {
                    reader: self.reader,
                    table,
                    at: item.span().start,
                    path: path.clone(),
                }),
                None => {
                    let message = format!("'{path}' may only contain tables");
                    self.reader.warn(item.span().start, message);
                }
            }
        }
    }

    /// The keys of this table, for tables whose keys are names (languages).
    pub fn keys(&self) -> Vec<(String, usize)> {
        self.table
            .iter()
            .map(|(key, _)| (key.get_ref().to_string(), key.span().start))
            .collect()
    }

    /// The line of a byte offset from [`Table::keys`].
    pub fn line(&self, at: usize) -> usize {
        line_of(self.reader.text, at)
    }

    /// Warns about every key not in `known`.
    pub fn warn_unknown(&mut self, known: &[&str]) {
        let unknown: Vec<(String, usize)> = self
            .table
            .iter()
            .filter(|(key, _)| !known.contains(&key.get_ref().as_ref()))
            .map(|(key, _)| (self.key_name(key.get_ref()), key.span().start))
            .collect();
        for (name, at) in unknown {
            self.reader
                .warn(at, format!("unknown setting '{name}' is ignored"));
        }
    }

    /// Whether `key` is there, whatever its value.
    pub fn has(&self, key: &str) -> bool {
        self.value(key).is_some()
    }

    /// Whether `key` holds a table (`comment = { color = … }`).
    pub fn has_table(&self, key: &str) -> bool {
        self.value(key)
            .is_some_and(|value| value.get_ref().as_table().is_some())
    }

    /// Warns at the value of `key`, or at this table if it is missing.
    pub fn warn_value(&mut self, key: &str, message: String) {
        let at = self.value(key).map_or(self.at, |value| value.span().start);
        self.reader.warn(at, message);
    }

    /// The full name of `key` for messages (`editor.cursor`).
    pub fn name_of(&self, key: &str) -> String {
        self.key_name(key)
    }

    /// Warns at this table's position.
    pub fn warn(&mut self, message: String) {
        let at = self.at;
        self.reader.warn(at, message);
    }
}
