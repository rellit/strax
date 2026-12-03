//! A parsed (sub)document: the whole file, or one embedded language such as
//! the JavaScript inside an HTML `<script>`.

use std::collections::HashMap;
use std::ops::Range;
use std::sync::Arc;

use tree_sitter::{InputEdit, Node, Tree};

use super::grammar::GrammarConfig;

/// Identifies an embedded layer across parses: its grammar (serial), depth
/// and where it starts.
pub(crate) type LayerKey = (u32, usize, usize);

/// One syntax tree and the part of the file it covers.
#[derive(Clone)]
pub(crate) struct Layer {
    pub grammar: Arc<GrammarConfig>,
    pub tree: Tree,
    /// The byte ranges this layer was parsed from, sorted; empty for the
    /// whole file.
    pub ranges: Vec<tree_sitter::Range>,
    /// 0 for the file, 1 for a language embedded in it, and so on.
    pub depth: usize,
    /// The bytes edits changed within the layer since it was parsed, as one
    /// covering range in today's positions; `None` if untouched.
    pub edited: Option<Range<usize>>,
    /// Indices of the layers embedded in this one, in the layer list of the
    /// same parse.
    pub children: Range<usize>,
}

impl Layer {
    pub fn new(
        grammar: Arc<GrammarConfig>,
        tree: Tree,
        ranges: Vec<tree_sitter::Range>,
        depth: usize,
    ) -> Self {
        Layer {
            grammar,
            tree,
            ranges,
            depth,
            edited: None,
            children: 0..0,
        }
    }

    /// The key of an embedded layer; `None` for the whole file.
    pub fn key(&self) -> Option<LayerKey> {
        let start = self.ranges.first()?.start_byte;
        Some((self.grammar.serial, self.depth, start))
    }

    /// Whether an edit touched the layer since it was parsed.
    pub fn is_dirty(&self) -> bool {
        self.edited.is_some()
    }

    /// Keeps the tree and ranges in step with an edit of the text.
    pub fn edit(&mut self, edit: &InputEdit) {
        self.tree.edit(edit);
        let touched = self.ranges.is_empty() || self.touches(edit.start_byte..edit.old_end_byte);
        let shifted = self
            .edited
            .take()
            .map(|edited| shift(edit, edited.start)..shift(edit, edited.end));
        let this = touched.then_some(edit.start_byte..edit.new_end_byte);
        self.edited = match (shifted, this) {
            (Some(a), Some(b)) => Some(a.start.min(b.start)..a.end.max(b.end)),
            (a, b) => a.or(b),
        };
        for range in &mut self.ranges {
            edit.edit_range(range);
        }
    }

    /// The bytes where `new`, the incremental re-parse of this edited layer,
    /// differs from it: edited text plus changed structure (`/*` turning the
    /// rest of the file into a comment). `None` if nothing changed.
    pub fn changes_to(&self, new: &Tree) -> Option<Range<usize>> {
        self.tree
            .changed_ranges(new)
            .map(|range| range.start_byte..range.end_byte)
            .chain(self.edited.clone())
            .reduce(|a, b| a.start.min(b.start)..a.end.max(b.end))
    }

    /// Whether `bytes` overlaps or touches one of the layer's ranges.
    fn touches(&self, bytes: Range<usize>) -> bool {
        self.ranges
            .iter()
            .any(|range| range.start_byte <= bytes.end && bytes.start <= range.end_byte)
    }

    /// Whether the position `byte` lies in the layer, ends included: a
    /// cursor right after the last char of a `<script>` is in the script.
    pub fn contains(&self, byte: usize) -> bool {
        self.ranges.is_empty() || self.touches(byte..byte)
    }

    /// Whether the layer covers any of `bytes`.
    pub fn overlaps(&self, bytes: &Range<usize>) -> bool {
        self.ranges.is_empty()
            || self
                .ranges
                .iter()
                .any(|range| range.start_byte < bytes.end && bytes.start < range.end_byte)
    }

    /// The parts of `bytes` inside the layer. A node of an embedded language
    /// can span text excluded from it, such as the `> ` of a Markdown block
    /// quote inside an emphasis.
    pub fn clip(&self, bytes: Range<usize>) -> impl Iterator<Item = Range<usize>> + '_ {
        let (start, end) = (bytes.start, bytes.end);
        let whole_file = self.ranges.is_empty().then_some(bytes);
        let first = self.ranges.partition_point(|range| range.end_byte <= start);
        let parts = self.ranges[first..]
            .iter()
            .take_while(move |range| range.start_byte < end)
            .map(move |range| start.max(range.start_byte)..end.min(range.end_byte))
            .filter(|part| part.start < part.end);
        whole_file.into_iter().chain(parts)
    }

    /// The smallest node spanning `bytes`.
    pub fn node_at(&self, bytes: Range<usize>) -> Option<Node<'_>> {
        self.tree
            .root_node()
            .descendant_for_byte_range(bytes.start, bytes.end)
    }
}

/// The layers of the previous parse, handed out once each for reuse.
pub(crate) struct PreviousLayers {
    layers: Vec<Option<Layer>>,
    by_key: HashMap<LayerKey, usize>,
}

impl PreviousLayers {
    /// Splits the previous layers into the file's layer and the embedded
    /// ones.
    pub fn split(layers: Vec<Layer>) -> (Option<Layer>, Self) {
        let mut layers: Vec<Option<Layer>> = layers.into_iter().map(Some).collect();
        let root = layers.first_mut().and_then(Option::take);
        let by_key = layers
            .iter()
            .enumerate()
            .filter_map(|(index, layer)| Some((layer.as_ref()?.key()?, index)))
            .collect();
        (root, PreviousLayers { layers, by_key })
    }

    /// The embedded layer with this key, if still there.
    pub fn take(&mut self, key: &LayerKey) -> Option<Layer> {
        let index = self.by_key.remove(key)?;
        self.layers.get_mut(index)?.take()
    }

    /// The layers at `indices` that are still there.
    pub fn take_all(&mut self, indices: Range<usize>) -> Vec<Layer> {
        self.take_where(indices, |_| true)
    }

    /// The layers at `indices` that are still there and lie wholly outside
    /// `bytes`, not even touching it.
    pub fn take_outside(&mut self, indices: Range<usize>, bytes: &Range<usize>) -> Vec<Layer> {
        self.take_where(indices, |layer| {
            layer
                .ranges
                .iter()
                .all(|range| range.end_byte < bytes.start || bytes.end < range.start_byte)
        })
    }

    fn take_where(&mut self, indices: Range<usize>, keep: impl Fn(&Layer) -> bool) -> Vec<Layer> {
        let Some(slots) = self.layers.get_mut(indices) else {
            return Vec::new();
        };
        slots
            .iter_mut()
            .filter(|slot| slot.as_ref().is_some_and(&keep))
            .filter_map(Option::take)
            .collect()
    }
}

/// Embedded layers taken over from the previous parse because they lie
/// outside the change, sorted by start.
#[derive(Default)]
pub(crate) struct CarriedLayers {
    layers: Vec<Option<Layer>>,
    /// The first start byte of each layer.
    starts: Vec<usize>,
    /// For each index, the largest end byte of the layers up to it, so that
    /// a search for overlapping layers can stop early.
    reach: Vec<usize>,
}

impl CarriedLayers {
    pub fn new(mut layers: Vec<Layer>) -> Self {
        let start = |layer: &Layer| layer.ranges.first().map_or(0, |range| range.start_byte);
        let end = |layer: &Layer| layer.ranges.last().map_or(0, |range| range.end_byte);
        layers.sort_by_key(start);
        let starts = layers.iter().map(start).collect();
        let reach = layers
            .iter()
            .scan(0, |reach, layer| {
                *reach = end(layer).max(*reach);
                Some(*reach)
            })
            .collect();
        CarriedLayers {
            layers: layers.into_iter().map(Some).collect(),
            starts,
            reach,
        }
    }

    /// Removes the layers that overlap `ranges` (sorted), which a new layer
    /// replaces, and returns the one with `key` for reuse.
    pub fn take_replaced(
        &mut self,
        ranges: &[tree_sitter::Range],
        key: &LayerKey,
    ) -> Option<Layer> {
        let (Some(first), Some(last)) = (ranges.first(), ranges.last()) else {
            return None;
        };
        let below = self.starts.partition_point(|&start| start < last.end_byte);
        let mut reusable = None;
        for (slot, &reach) in self.layers[..below].iter_mut().zip(&self.reach).rev() {
            if reach <= first.start_byte {
                break;
            }
            let overlaps = slot.as_ref().is_some_and(|layer| {
                ranges
                    .iter()
                    .any(|range| layer.overlaps(&(range.start_byte..range.end_byte)))
            });
            if overlaps {
                let layer = slot.take();
                if layer.as_ref().and_then(Layer::key).as_ref() == Some(key) {
                    reusable = layer;
                }
            }
        }
        reusable
    }

    /// The layers not replaced.
    pub fn into_layers(self) -> Vec<Layer> {
        self.layers.into_iter().flatten().collect()
    }
}

/// Where a position ends up after an edit; positions inside the replaced
/// text move to its end.
fn shift(edit: &InputEdit, byte: usize) -> usize {
    if byte <= edit.start_byte {
        byte
    } else if byte >= edit.old_end_byte {
        byte - edit.old_end_byte + edit.new_end_byte
    } else {
        edit.new_end_byte
    }
}
