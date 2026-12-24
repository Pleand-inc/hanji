use hanji_engine_rules::{
    back_within, bounded_count, changed_since, fits, forward_within, parameter_after,
};

const EDGES_OF_A_SCREEN: [u16; 8] = [0, 1, 2, 79, 80, 81, 65_534, 65_535];
const EDGES_OF_A_LENGTH: [usize; 6] = [0, 1, 2, 4_096, usize::MAX - 1, usize::MAX];

#[test]
fn a_digit_makes_ten_times_the_value_and_itself_up_to_the_largest_parameter() {
    for value in 0..=u16::MAX {
        for digit in 0..=9_u16 {
            let unbounded = u32::from(value) * 10 + u32::from(digit);
            let expected = u16::try_from(unbounded).unwrap_or(u16::MAX);
            assert_eq!(
                parameter_after(value, digit),
                expected,
                "{value} then {digit}"
            );
        }
    }
}

#[test]
fn what_is_no_digit_leaves_the_parameter() {
    assert_eq!(parameter_after(12, 10), 12);
    assert_eq!(parameter_after(0, u16::MAX), 0);
}

#[test]
fn a_movement_forward_ends_at_the_last_place_at_most() {
    for place in EDGES_OF_A_SCREEN {
        for count in EDGES_OF_A_SCREEN {
            for last in EDGES_OF_A_SCREEN {
                let unbounded = u32::from(place) + u32::from(count);
                let expected = unbounded.min(u32::from(last));
                assert_eq!(
                    u32::from(forward_within(place, count, last)),
                    expected,
                    "from {place} by {count} within {last}"
                );
            }
        }
    }
}

#[test]
fn a_movement_back_ends_at_the_first_place_at_least() {
    for place in EDGES_OF_A_SCREEN {
        for count in EDGES_OF_A_SCREEN {
            for first in EDGES_OF_A_SCREEN {
                let unbounded = i32::from(place) - i32::from(count);
                let expected = unbounded.max(i32::from(first));
                assert_eq!(
                    i32::from(back_within(place, count, first)),
                    expected,
                    "from {place} by {count} within {first}"
                );
            }
        }
    }
}

#[test]
fn a_count_of_zero_is_one_and_no_count_passes_its_limit() {
    for asked in EDGES_OF_A_SCREEN {
        for limit in EDGES_OF_A_SCREEN {
            let expected = asked.max(1).min(limit);
            assert_eq!(bounded_count(asked, limit), expected, "{asked} of {limit}");
        }
    }
}

#[test]
fn what_is_added_fits_when_the_sum_is_at_most_the_limit() {
    for held in EDGES_OF_A_LENGTH {
        for added in EDGES_OF_A_LENGTH {
            for limit in EDGES_OF_A_LENGTH {
                let sum = u128::try_from(held).unwrap() + u128::try_from(added).unwrap();
                let expected = sum <= u128::try_from(limit).unwrap();
                assert_eq!(
                    fits(held, added, limit),
                    expected,
                    "{held} and {added} in {limit}"
                );
            }
        }
    }
}

#[test]
fn a_row_newer_than_the_reader_changed() {
    assert!(changed_since(8, 7, 9));
}

#[test]
fn a_row_as_old_as_the_reader_did_not_change() {
    assert!(!changed_since(7, 7, 9));
    assert!(!changed_since(7, 9, 9));
}

#[test]
fn every_row_changed_for_a_reader_ahead_of_the_present_number() {
    assert!(changed_since(1, 10, 9));
}
