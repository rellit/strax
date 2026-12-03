//! Selections: a list of ranges, each with an anchor and a cursor (head).

use std::ops::Range;

/// One selection. `anchor` stays put while extending; `head` is the cursor.
/// Positions are char indices into the document. Empty when both are equal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Selection {
    pub anchor: usize,
    pub head: usize,
    /// Visual column kept while moving up and down over shorter lines.
    pub goal_column: Option<usize>,
}

impl Selection {
    pub const fn cursor(position: usize) -> Self {
        Self {
            anchor: position,
            head: position,
            goal_column: None,
        }
    }

    pub fn start(&self) -> usize {
        self.anchor.min(self.head)
    }

    pub fn end(&self) -> usize {
        self.anchor.max(self.head)
    }

    pub fn range(&self) -> Range<usize> {
        self.start()..self.end()
    }

    pub fn is_empty(&self) -> bool {
        self.anchor == self.head
    }
}

/// All selections of a document, sorted and without overlaps. Never empty.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Selections {
    ranges: Vec<Selection>,
    primary: usize,
}

impl Selections {
    pub fn single(selection: Selection) -> Self {
        Self {
            ranges: vec![selection],
            primary: 0,
        }
    }

    /// Sorts and merges overlapping selections. The last one given is primary.
    pub fn new(ranges: Vec<Selection>) -> Self {
        assert!(!ranges.is_empty(), "at least one selection");
        let primary = ranges.len() - 1;
        Self::with_primary(ranges, primary)
    }

    pub(crate) fn with_primary(ranges: Vec<Selection>, primary: usize) -> Self {
        let primary_selection = ranges[primary];
        let mut indexed: Vec<(usize, Selection)> = ranges.into_iter().enumerate().collect();
        indexed.sort_by_key(|(_, selection)| (selection.start(), selection.end()));

        let mut merged: Vec<Selection> = Vec::with_capacity(indexed.len());
        let mut new_primary = 0;
        for (index, selection) in indexed {
            let overlaps = merged.last().is_some_and(|last: &Selection| {
                selection.start() < last.end()
                    || (selection.start() == last.end()
                        && (selection.is_empty() || last.is_empty()))
            });
            if overlaps {
                let last = merged.last_mut().expect("checked above");
                let start = last.start().min(selection.start());
                let end = last.end().max(selection.end());
                // Keep the direction of the larger selection; an empty one
                // has none.
                let forward = if last.end() - last.start() >= selection.end() - selection.start() {
                    last.head >= last.anchor
                } else {
                    selection.head >= selection.anchor
                };
                *last = if forward {
                    Selection {
                        anchor: start,
                        head: end,
                        goal_column: None,
                    }
                } else {
                    Selection {
                        anchor: end,
                        head: start,
                        goal_column: None,
                    }
                };
            } else {
                merged.push(selection);
            }
            if index == primary {
                new_primary = merged.len() - 1;
            }
        }
        if merged.len() == 1 && merged[0].range() == primary_selection.range() {
            merged[0] = primary_selection;
        }
        Self {
            ranges: merged,
            primary: new_primary,
        }
    }

    pub fn primary(&self) -> &Selection {
        &self.ranges[self.primary]
    }

    pub fn primary_index(&self) -> usize {
        self.primary
    }

    pub fn len(&self) -> usize {
        self.ranges.len()
    }

    /// Always false; a document has at least one selection.
    pub fn is_empty(&self) -> bool {
        self.ranges.is_empty()
    }

    pub fn iter(&self) -> impl Iterator<Item = &Selection> {
        self.ranges.iter()
    }

    /// The selections that overlap or touch the chars `range`, including
    /// cursors at either end. Selections are sorted and do not overlap, so
    /// this is a binary search, also among many thousands.
    pub fn touching(&self, range: Range<usize>) -> &[Selection] {
        let first = self
            .ranges
            .partition_point(|selection| selection.end() < range.start);
        let end = self
            .ranges
            .partition_point(|selection| selection.start() <= range.end);
        &self.ranges[first..end.max(first)]
    }

    pub(crate) fn map(&self, f: impl FnMut(&Selection) -> Selection) -> Self {
        Self::with_primary(self.ranges.iter().map(f).collect(), self.primary)
    }
}
