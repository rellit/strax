//! Keyboard focus in a dialog of controls (the settings dialog,
//! docs/DESIGN.md, "Einstellungen"): Tab and Shift+Tab walk the controls in
//! reading order and wrap around at the ends; the other keys act on the
//! focused control. Knows nothing of the window toolkit, so the rules are
//! tested without a window.

/// A control the keyboard can reach, as far as the keys care.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Stop {
    /// One of a few values (sections, segments): the arrows choose the
    /// previous or next value and wrap around at the ends, Home and End the
    /// first and the last.
    Choice { count: usize, current: usize },
    /// A switch or a button: Space and Enter press it.
    Button,
    /// A number with minus and plus: arrow right or up and `+` make it
    /// larger, arrow left or down and `-` smaller.
    Stepper,
    /// A closed drop-down list: the arrows, Home and End choose without
    /// opening it and stop at the ends; a letter chooses the next entry
    /// that starts with it.
    List { labels: Vec<String>, current: usize },
    /// Cards in rows of `columns`: the arrows, Home and End move the focus
    /// between the cards and stop at the edges; Space and Enter choose the
    /// focused card. The focus comes in on the `chosen` card, else on the
    /// first.
    Grid {
        count: usize,
        columns: usize,
        chosen: Option<usize>,
    },
}

/// A key the dialog acts on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    /// Tab, or Shift+Tab with `backward`.
    Tab { backward: bool },
    /// Arrow left.
    Left,
    /// Arrow right.
    Right,
    /// Arrow up.
    Up,
    /// Arrow down.
    Down,
    /// Home (Pos1).
    Home,
    /// End.
    End,
    /// Space or Enter.
    Press,
    /// A typed character.
    Letter(char),
}

/// Where the focus is: a stop and, in a grid, a card.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Focus {
    /// The control, counted in reading order from 0.
    pub stop: usize,
    /// The focused card if the control is a grid; else 0.
    pub card: usize,
}

/// What a key does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Effect {
    /// The focus moves.
    Focus(Focus),
    /// The focused control takes the value with this index.
    Choose(usize),
    /// The focused switch, button or card is pressed.
    Press,
    /// The focused number gets larger or smaller.
    Step { larger: bool },
    /// The key does nothing here.
    None,
}

/// What `key` does with the focus at `focus` among `stops`. A focus past
/// the last stop (a control went away) counts as on the last one.
pub fn effect(stops: &[Stop], focus: Focus, key: Key) -> Effect {
    let Some(last) = stops.len().checked_sub(1) else {
        return Effect::None;
    };
    let index = focus.stop.min(last);
    if let Key::Tab { backward } = key {
        let stop = cycle(index, stops.len(), backward);
        return Effect::Focus(Focus {
            stop,
            card: entry_card(&stops[stop]),
        });
    }
    match &stops[index] {
        Stop::Choice { count, current } => choice(*count, *current, key),
        Stop::Button => match key {
            Key::Press => Effect::Press,
            _ => Effect::None,
        },
        Stop::Stepper => match key {
            Key::Right | Key::Up | Key::Letter('+') => Effect::Step { larger: true },
            Key::Left | Key::Down | Key::Letter('-') => Effect::Step { larger: false },
            _ => Effect::None,
        },
        Stop::List { labels, current } => list(labels, *current, key),
        Stop::Grid { .. } if key == Key::Press => Effect::Press,
        Stop::Grid { count, columns, .. } => grid(*count, *columns, focus.card, key)
            .map_or(Effect::None, |card| {
                Effect::Focus(Focus { stop: index, card })
            }),
    }
}

/// The stop after `index` among `count`, or the one before it, around the
/// ends.
pub fn cycle(index: usize, count: usize, backward: bool) -> usize {
    if count == 0 {
        0
    } else if backward {
        (index + count - 1) % count
    } else {
        (index + 1) % count
    }
}

/// The card the focus comes in on.
fn entry_card(stop: &Stop) -> usize {
    match stop {
        Stop::Grid { chosen, .. } => chosen.unwrap_or(0),
        _ => 0,
    }
}

fn choice(count: usize, current: usize, key: Key) -> Effect {
    let index = match key {
        Key::Left | Key::Up => cycle(current, count, true),
        Key::Right | Key::Down => cycle(current, count, false),
        Key::Home => 0,
        Key::End => count.saturating_sub(1),
        _ => return Effect::None,
    };
    changed(index, current)
}

fn list(labels: &[String], current: usize, key: Key) -> Effect {
    let last = labels.len().saturating_sub(1);
    let index = match key {
        Key::Left | Key::Up => current.saturating_sub(1),
        Key::Right | Key::Down => (current + 1).min(last),
        Key::Home => 0,
        Key::End => last,
        Key::Letter(letter) => match next_starting_with(labels, current, letter) {
            Some(index) => index,
            None => return Effect::None,
        },
        _ => return Effect::None,
    };
    changed(index, current)
}

/// The first label after `current`, around the end, that starts with
/// `letter` whatever its case.
fn next_starting_with(labels: &[String], current: usize, letter: char) -> Option<usize> {
    let wanted: String = letter.to_lowercase().collect();
    (1..=labels.len())
        .map(|step| (current + step) % labels.len())
        .find(|&index| labels[index].to_lowercase().starts_with(&wanted))
}

/// The card an arrow, Home or End moves to, if it moves.
fn grid(count: usize, columns: usize, card: usize, key: Key) -> Option<usize> {
    let last = count.checked_sub(1)?;
    let columns = columns.max(1);
    let card = card.min(last);
    let target = match key {
        Key::Left => card.checked_sub(1)?,
        Key::Right => (card + 1).min(last),
        Key::Up => card.checked_sub(columns)?,
        // Down from a row above the last goes at least to the last card,
        // even when the last row is shorter.
        Key::Down if card / columns < last / columns => (card + columns).min(last),
        Key::Home => 0,
        Key::End => last,
        _ => return None,
    };
    (target != card).then_some(target)
}

fn changed(index: usize, current: usize) -> Effect {
    if index == current {
        Effect::None
    } else {
        Effect::Choose(index)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(stop: usize) -> Focus {
        Focus { stop, card: 0 }
    }

    fn on_card(stop: usize, card: usize) -> Focus {
        Focus { stop, card }
    }

    const TAB: Key = Key::Tab { backward: false };
    const BACK_TAB: Key = Key::Tab { backward: true };

    fn segments(current: usize) -> Stop {
        Stop::Choice { count: 3, current }
    }

    fn fonts(current: usize) -> Stop {
        Stop::List {
            labels: ["JetBrains Mono", "Cascadia Code", "Consolas", "courier New"]
                .map(String::from)
                .to_vec(),
            current,
        }
    }

    /// Ten cards in rows of four: 0–3, 4–7, 8–9.
    fn themes(chosen: Option<usize>) -> Stop {
        Stop::Grid {
            count: 10,
            columns: 4,
            chosen,
        }
    }

    #[test]
    fn tab_moves_to_the_next_control_in_reading_order() {
        let stops = [segments(0), Stop::Button, Stop::Stepper];
        assert_eq!(effect(&stops, at(0), TAB), Effect::Focus(at(1)));
        assert_eq!(effect(&stops, at(1), TAB), Effect::Focus(at(2)));
    }

    #[test]
    fn tab_on_the_last_control_wraps_to_the_first() {
        let stops = [segments(0), Stop::Button, Stop::Stepper];
        assert_eq!(effect(&stops, at(2), TAB), Effect::Focus(at(0)));
    }

    #[test]
    fn shift_tab_on_the_first_control_wraps_to_the_last() {
        let stops = [segments(0), Stop::Button, Stop::Stepper];
        assert_eq!(effect(&stops, at(0), BACK_TAB), Effect::Focus(at(2)));
        assert_eq!(effect(&stops, at(2), BACK_TAB), Effect::Focus(at(1)));
    }

    #[test]
    fn a_focus_past_a_vanished_control_counts_as_on_the_last() {
        let stops = [segments(0), Stop::Button];
        assert_eq!(effect(&stops, at(5), BACK_TAB), Effect::Focus(at(0)));
        assert_eq!(effect(&stops, at(5), Key::Press), Effect::Press);
    }

    #[test]
    fn no_controls_take_no_keys() {
        assert_eq!(effect(&[], at(0), TAB), Effect::None);
    }

    #[test]
    fn tab_into_a_grid_lands_on_the_chosen_card() {
        let stops = [Stop::Button, themes(Some(6)), Stop::Button];
        assert_eq!(effect(&stops, at(0), TAB), Effect::Focus(on_card(1, 6)));
        assert_eq!(
            effect(&stops, at(2), BACK_TAB),
            Effect::Focus(on_card(1, 6))
        );
    }

    #[test]
    fn tab_into_a_grid_without_a_chosen_card_lands_on_the_first() {
        let stops = [Stop::Button, themes(None)];
        assert_eq!(effect(&stops, at(0), TAB), Effect::Focus(on_card(1, 0)));
    }

    #[test]
    fn arrows_choose_the_neighbouring_segment() {
        let stops = [segments(1)];
        assert_eq!(effect(&stops, at(0), Key::Right), Effect::Choose(2));
        assert_eq!(effect(&stops, at(0), Key::Left), Effect::Choose(0));
        assert_eq!(effect(&stops, at(0), Key::Down), Effect::Choose(2));
        assert_eq!(effect(&stops, at(0), Key::Up), Effect::Choose(0));
    }

    #[test]
    fn arrows_wrap_around_the_segments() {
        assert_eq!(effect(&[segments(2)], at(0), Key::Right), Effect::Choose(0));
        assert_eq!(effect(&[segments(0)], at(0), Key::Left), Effect::Choose(2));
    }

    #[test]
    fn home_and_end_choose_the_first_and_last_segment() {
        assert_eq!(effect(&[segments(1)], at(0), Key::Home), Effect::Choose(0));
        assert_eq!(effect(&[segments(1)], at(0), Key::End), Effect::Choose(2));
        assert_eq!(effect(&[segments(0)], at(0), Key::Home), Effect::None);
    }

    #[test]
    fn space_and_enter_press_a_switch_or_button() {
        assert_eq!(effect(&[Stop::Button], at(0), Key::Press), Effect::Press);
        assert_eq!(effect(&[Stop::Button], at(0), Key::Right), Effect::None);
    }

    #[test]
    fn pressing_segments_changes_nothing() {
        assert_eq!(effect(&[segments(1)], at(0), Key::Press), Effect::None);
    }

    #[test]
    fn arrows_and_signs_step_a_number() {
        let larger = Effect::Step { larger: true };
        let smaller = Effect::Step { larger: false };
        for (key, expected) in [
            (Key::Right, larger),
            (Key::Up, larger),
            (Key::Letter('+'), larger),
            (Key::Left, smaller),
            (Key::Down, smaller),
            (Key::Letter('-'), smaller),
            (Key::Press, Effect::None),
        ] {
            assert_eq!(effect(&[Stop::Stepper], at(0), key), expected, "{key:?}");
        }
    }

    #[test]
    fn arrows_choose_the_neighbouring_entry_of_a_closed_list() {
        assert_eq!(effect(&[fonts(1)], at(0), Key::Down), Effect::Choose(2));
        assert_eq!(effect(&[fonts(1)], at(0), Key::Up), Effect::Choose(0));
    }

    #[test]
    fn arrows_stop_at_the_ends_of_a_list() {
        assert_eq!(effect(&[fonts(0)], at(0), Key::Up), Effect::None);
        assert_eq!(effect(&[fonts(3)], at(0), Key::Down), Effect::None);
    }

    #[test]
    fn home_and_end_choose_the_first_and_last_entry() {
        assert_eq!(effect(&[fonts(2)], at(0), Key::Home), Effect::Choose(0));
        assert_eq!(effect(&[fonts(2)], at(0), Key::End), Effect::Choose(3));
    }

    #[test]
    fn a_letter_chooses_the_next_entry_starting_with_it_in_any_case() {
        assert_eq!(
            effect(&[fonts(0)], at(0), Key::Letter('c')),
            Effect::Choose(1)
        );
        assert_eq!(
            effect(&[fonts(1)], at(0), Key::Letter('C')),
            Effect::Choose(2)
        );
        assert_eq!(
            effect(&[fonts(2)], at(0), Key::Letter('c')),
            Effect::Choose(3)
        );
    }

    #[test]
    fn a_letter_wraps_around_the_list() {
        assert_eq!(
            effect(&[fonts(3)], at(0), Key::Letter('c')),
            Effect::Choose(1)
        );
    }

    #[test]
    fn a_letter_no_entry_starts_with_changes_nothing() {
        assert_eq!(effect(&[fonts(0)], at(0), Key::Letter('x')), Effect::None);
        assert_eq!(effect(&[fonts(0)], at(0), Key::Letter('j')), Effect::None);
    }

    #[test]
    fn arrows_move_the_focus_between_cards() {
        let stops = [themes(None)];
        assert_eq!(
            effect(&stops, on_card(0, 5), Key::Right),
            Effect::Focus(on_card(0, 6))
        );
        assert_eq!(
            effect(&stops, on_card(0, 5), Key::Left),
            Effect::Focus(on_card(0, 4))
        );
        assert_eq!(
            effect(&stops, on_card(0, 5), Key::Up),
            Effect::Focus(on_card(0, 1))
        );
        assert_eq!(
            effect(&stops, on_card(0, 5), Key::Down),
            Effect::Focus(on_card(0, 9))
        );
    }

    #[test]
    fn right_at_the_end_of_a_row_goes_on_to_the_next_row() {
        assert_eq!(
            effect(&[themes(None)], on_card(0, 3), Key::Right),
            Effect::Focus(on_card(0, 4))
        );
    }

    #[test]
    fn down_into_a_shorter_last_row_lands_on_the_last_card() {
        assert_eq!(
            effect(&[themes(None)], on_card(0, 7), Key::Down),
            Effect::Focus(on_card(0, 9))
        );
    }

    #[test]
    fn arrows_stop_at_the_edges_of_the_grid() {
        let stops = [themes(None)];
        assert_eq!(effect(&stops, on_card(0, 0), Key::Left), Effect::None);
        assert_eq!(effect(&stops, on_card(0, 2), Key::Up), Effect::None);
        assert_eq!(effect(&stops, on_card(0, 9), Key::Right), Effect::None);
        assert_eq!(effect(&stops, on_card(0, 8), Key::Down), Effect::None);
    }

    #[test]
    fn home_and_end_move_to_the_first_and_last_card() {
        let stops = [themes(None)];
        assert_eq!(
            effect(&stops, on_card(0, 5), Key::Home),
            Effect::Focus(on_card(0, 0))
        );
        assert_eq!(
            effect(&stops, on_card(0, 5), Key::End),
            Effect::Focus(on_card(0, 9))
        );
    }

    #[test]
    fn space_and_enter_choose_the_focused_card() {
        assert_eq!(
            effect(&[themes(None)], on_card(0, 5), Key::Press),
            Effect::Press
        );
    }
}
