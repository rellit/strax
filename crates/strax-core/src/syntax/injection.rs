//! Finding embedded languages with a grammar's injection query.

use ropey::Rope;
use tree_sitter::{Node, Point, QueryCursor, Range, StreamingIterator};

use super::grammar::{Grammar, GrammarConfig, InjectionPattern};
use super::input::{RopeText, text_of};
use super::layer::{Layer, LayerKey};

/// An embedded language and the byte ranges it covers, sorted.
pub(crate) struct Injection {
    pub grammar: Grammar,
    pub ranges: Vec<Range>,
}

impl Injection {
    /// The key of the layer this injection becomes at `depth`.
    pub fn key(&self, depth: usize) -> Option<LayerKey> {
        Some((self.grammar, depth, self.ranges.first()?.start_byte))
    }
}

/// The embedded languages of a layer that Strax has a grammar for; only
/// those whose nodes meet the byte range `search`, if given.
pub(crate) fn injections_in(
    rope: &Rope,
    layer: &Layer,
    config: &GrammarConfig,
    search: Option<std::ops::Range<usize>>,
) -> Vec<Injection> {
    let Some(injections) = &config.injections else {
        return Vec::new();
    };
    let Some(content_capture) = injections.content_capture else {
        return Vec::new();
    };
    let mut found = Vec::new();
    // Combined patterns (all HTML around PHP code) form one injection per
    // pattern and language.
    let mut combined: Vec<(usize, Grammar, Vec<Node>)> = Vec::new();
    let mut cursor = QueryCursor::new();
    if let Some(search) = search {
        cursor.set_byte_range(search);
    }
    let mut matches = cursor.matches(
        &injections.query,
        layer.tree.root_node(),
        RopeText::new(rope),
    );
    while let Some(found_match) = matches.next() {
        let pattern = injections
            .patterns
            .get(found_match.pattern_index)
            .copied()
            .unwrap_or_default();
        let grammar = pattern.language.or_else(|| {
            let capture = injections.language_capture?;
            let node = found_match.nodes_for_capture_index(capture).next()?;
            Grammar::from_injection_name(&text_of(rope, node.byte_range()))
        });
        let Some(grammar) = grammar else { continue };
        let nodes: Vec<Node> = found_match
            .nodes_for_capture_index(content_capture)
            .collect();
        if pattern.combined {
            match combined.iter_mut().find(|(index, language, _)| {
                *index == found_match.pattern_index && *language == grammar
            }) {
                Some((_, _, all)) => all.extend(nodes),
                None => combined.push((found_match.pattern_index, grammar, nodes)),
            }
        } else {
            found.push(injection(layer, grammar, &nodes, pattern));
        }
    }
    for (pattern_index, grammar, mut nodes) in combined {
        nodes.sort_by_key(|node| node.start_byte());
        let pattern = injections
            .patterns
            .get(pattern_index)
            .copied()
            .unwrap_or_default();
        found.push(injection(layer, grammar, &nodes, pattern));
    }
    found.retain(|injection| !injection.ranges.is_empty());
    found
}

fn injection(
    layer: &Layer,
    grammar: Grammar,
    nodes: &[Node],
    pattern: InjectionPattern,
) -> Injection {
    let own = own_ranges(nodes, pattern.include_children);
    Injection {
        grammar,
        ranges: intersect(&own, &layer.ranges),
    }
}

/// The ranges of the content nodes. Unless `include_children` is set, the
/// nodes' named children are cut out (the `> ` of a Markdown block quote
/// inside a paragraph), as tree-sitter-md's own parser does; anonymous
/// children are tokens of the content itself.
fn own_ranges(nodes: &[Node], include_children: bool) -> Vec<Range> {
    let mut ranges = Vec::new();
    for node in nodes {
        let mut start = (node.start_byte(), node.start_position());
        if !include_children {
            let mut cursor = node.walk();
            for child in node.named_children(&mut cursor) {
                push_range(
                    &mut ranges,
                    start,
                    (child.start_byte(), child.start_position()),
                );
                start = (child.end_byte(), child.end_position());
            }
        }
        push_range(&mut ranges, start, (node.end_byte(), node.end_position()));
    }
    ranges
}

fn push_range(ranges: &mut Vec<Range>, start: (usize, Point), end: (usize, Point)) {
    if start.0 < end.0 {
        ranges.push(Range {
            start_byte: start.0,
            start_point: start.1,
            end_byte: end.0,
            end_point: end.1,
        });
    }
}

/// The parts of `ranges` that lie inside the parent layer's ranges (all of
/// them if the parent is the whole file). Both lists are sorted.
fn intersect(ranges: &[Range], parent: &[Range]) -> Vec<Range> {
    if parent.is_empty() {
        return ranges.to_vec();
    }
    let mut result = Vec::new();
    for range in ranges {
        let first = parent.partition_point(|outer| outer.end_byte <= range.start_byte);
        for outer in parent[first..]
            .iter()
            .take_while(|outer| outer.start_byte < range.end_byte)
        {
            let (start_byte, start_point) = if outer.start_byte > range.start_byte {
                (outer.start_byte, outer.start_point)
            } else {
                (range.start_byte, range.start_point)
            };
            let (end_byte, end_point) = if outer.end_byte < range.end_byte {
                (outer.end_byte, outer.end_point)
            } else {
                (range.end_byte, range.end_point)
            };
            push_range(
                &mut result,
                (start_byte, start_point),
                (end_byte, end_point),
            );
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    fn range(bytes: std::ops::Range<usize>) -> Range {
        Range {
            start_byte: bytes.start,
            end_byte: bytes.end,
            start_point: Point::new(0, bytes.start),
            end_point: Point::new(0, bytes.end),
        }
    }

    #[test]
    fn content_outside_the_parent_layer_is_cut_off() {
        let parent = [range(0..10), range(20..30)];
        let clipped = intersect(&[range(5..25)], &parent);
        let bytes: Vec<_> = clipped.iter().map(|r| r.start_byte..r.end_byte).collect();
        assert_eq!(bytes, vec![5..10, 20..25]);
    }
}
