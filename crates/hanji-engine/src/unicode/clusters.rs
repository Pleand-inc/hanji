use super::facts::{Boundary, Conjunct, Width, facts_of};

pub fn cells_of_one_that_no_other_joins(character: char) -> Option<u8> {
    let facts = facts_of(character);
    let stands_apart = !facts.is_ignorable
        && facts.conjunct == Conjunct::Other
        && match facts.boundary {
            Boundary::Other | Boundary::OpenSyllable | Boundary::ClosedSyllable => true,
            Boundary::CarriageReturn
            | Boundary::LineFeed
            | Boundary::Control
            | Boundary::Extend
            | Boundary::Joiner
            | Boundary::SpacingMark
            | Boundary::Prepend
            | Boundary::Leading
            | Boundary::Vowel
            | Boundary::Trailing
            | Boundary::RegionalIndicator => false,
        };
    stands_apart.then_some(match facts.width {
        Width::Narrow => 1,
        Width::Wide | Width::EmojiByDefault => 2,
    })
}

#[must_use]
pub fn joins(cluster: &[char], next: char) -> bool {
    let Some((last, before_the_last)) = cluster.split_last() else {
        return false;
    };
    let boundary_of_the_last = facts_of(*last).boundary;
    let next = facts_of(next);
    joins_by_the_last(boundary_of_the_last, next.boundary)
        || (next.boundary == Boundary::RegionalIndicator
            && indicators_at_the_end_of(cluster) % 2 == 1)
        || (next.conjunct == Conjunct::Consonant && ends_in_a_linker(cluster))
        || (boundary_of_the_last == Boundary::Joiner
            && next.is_a_pictograph
            && ends_in_a_pictograph(before_the_last))
}

fn joins_by_the_last(last: Boundary, next: Boundary) -> bool {
    match next {
        Boundary::LineFeed => last == Boundary::CarriageReturn,
        Boundary::CarriageReturn | Boundary::Control => false,
        Boundary::Extend | Boundary::Joiner | Boundary::SpacingMark => ![
            Boundary::CarriageReturn,
            Boundary::LineFeed,
            Boundary::Control,
        ]
        .contains(&last),
        Boundary::Leading | Boundary::OpenSyllable | Boundary::ClosedSyllable => {
            [Boundary::Leading, Boundary::Prepend].contains(&last)
        }
        Boundary::Vowel => [
            Boundary::Leading,
            Boundary::OpenSyllable,
            Boundary::Vowel,
            Boundary::Prepend,
        ]
        .contains(&last),
        Boundary::Trailing => [
            Boundary::OpenSyllable,
            Boundary::ClosedSyllable,
            Boundary::Vowel,
            Boundary::Trailing,
            Boundary::Prepend,
        ]
        .contains(&last),
        Boundary::Other | Boundary::Prepend | Boundary::RegionalIndicator => {
            last == Boundary::Prepend
        }
    }
}

fn indicators_at_the_end_of(cluster: &[char]) -> usize {
    cluster
        .iter()
        .rev()
        .take_while(|character| is_an_indicator(**character))
        .count()
}

fn is_an_indicator(character: char) -> bool {
    facts_of(character).boundary == Boundary::RegionalIndicator
}

fn ends_in_a_linker(cluster: &[char]) -> bool {
    cluster
        .iter()
        .rev()
        .map(|character| facts_of(*character).conjunct)
        .find(|conjunct| *conjunct != Conjunct::Extend)
        == Some(Conjunct::Linker)
}

fn ends_in_a_pictograph(characters: &[char]) -> bool {
    characters
        .iter()
        .rev()
        .map(|character| facts_of(*character))
        .find(|facts| facts.boundary != Boundary::Extend)
        .is_some_and(|facts| facts.is_a_pictograph)
}

#[cfg(test)]
mod tests {
    use super::{cells_of_one_that_no_other_joins, facts_of, joins};
    use crate::unicode::{cells_alone, cells_of};

    fn those_that_no_other_joins() -> impl Iterator<Item = (char, u8)> {
        (char::MIN..=char::MAX)
            .filter_map(|character| Some((character, cells_of_one_that_no_other_joins(character)?)))
    }

    #[test]
    fn those_that_no_other_joins_take_the_cells_that_they_take_in_a_cluster() {
        for (character, cells) in those_that_no_other_joins() {
            assert_eq!(cells_alone(character), cells, "{character:?}");
            assert_eq!(cells_of(&[character]), cells, "{character:?}");
        }
    }

    #[test]
    fn those_that_no_other_joins_do_not_join_each_other() {
        let mut one_of_each_kind: Vec<char> = Vec::new();
        for (character, _) in those_that_no_other_joins() {
            let is_another_kind = one_of_each_kind
                .iter()
                .all(|known| facts_of(*known) != facts_of(character));
            if is_another_kind {
                one_of_each_kind.push(character);
            }
        }
        for first in &one_of_each_kind {
            for second in &one_of_each_kind {
                assert!(!joins(&[*first], *second), "{first:?} {second:?}");
            }
        }
    }

    #[test]
    fn letters_syllables_and_lines_are_among_those_that_no_other_joins() {
        for (character, cells) in [
            (' ', Some(1)),
            ('~', Some(1)),
            ('─', Some(1)),
            ('가', Some(2)),
            ('각', Some(2)),
            ('界', Some(2)),
            ('🧑', Some(2)),
            ('\u{600}', None),
            ('\u{301}', None),
            ('\u{200D}', None),
            ('\u{1112}', None),
            ('\u{915}', None),
            ('\u{1F1F0}', None),
            ('\u{AD}', None),
            ('\u{7F}', None),
        ] {
            assert_eq!(
                cells_of_one_that_no_other_joins(character),
                cells,
                "{character:?}"
            );
        }
    }
}
