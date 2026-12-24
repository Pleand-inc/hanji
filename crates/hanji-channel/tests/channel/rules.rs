#![cfg(test)]

use hanji_channel::{EndReason, MOST_BYTES_ON_THE_WAY, longest_wait, may_send};

#[test]
fn the_longest_wait_doubles_from_one_second_to_sixty_and_stays_there() {
    let mut waits = vec![longest_wait(0, false)];
    for _ in 0..8 {
        waits.push(longest_wait(waits[waits.len() - 1], false));
    }
    assert_eq!(waits, [1, 2, 4, 8, 16, 32, 60, 60, 60]);
}

#[test]
fn the_longest_wait_is_never_below_the_one_before_it_until_it_is_set_back() {
    for before in 0..=61 {
        let next = longest_wait(before, false);
        assert!((1..=60).contains(&next), "{next} after {before}");
        assert!(next >= before.min(60));
        assert_eq!(longest_wait(before, true), 1);
    }
    assert_eq!(longest_wait(u32::MAX, false), 60);
}

#[test]
fn an_hour_without_the_relay_holds_at_most_130_attempts() {
    let (mut longest, mut half_seconds, mut attempts) = (longest_wait(0, true), 0, 0);
    while half_seconds < 7_200 {
        half_seconds += longest;
        attempts += 1;
        longest = longest_wait(longest, false);
    }
    assert!(
        attempts <= 130,
        "{attempts} attempts with the shortest waits"
    );
}

#[test]
fn nothing_is_sent_that_would_put_more_than_256_kib_on_the_way() {
    assert_eq!(MOST_BYTES_ON_THE_WAY, 256 * 1_024);
    let edges = [0, 1, 65_535, 262_143, 262_144, 262_145, usize::MAX];
    for on_the_way in edges {
        for length in edges {
            let fits = on_the_way
                .checked_add(length)
                .is_some_and(|sum| sum <= 262_144);
            assert_eq!(may_send(on_the_way, length), fits, "{on_the_way} {length}");
        }
    }
}

#[test]
fn a_viewer_opens_again_after_an_end_for_age_for_a_handover_and_for_a_faulty_frame() {
    let reasons = [
        (EndReason::WindowLeft, "window left", false),
        (EndReason::Age, "age", true),
        (EndReason::HandedOver, "handed over", true),
        (EndReason::FrameNotAuthentic, "frame not authentic", true),
        (EndReason::FrameTooLarge, "frame too large", true),
        (EndReason::TurnedOff, "turned off", false),
        (EndReason::TakenOffTheList, "taken off the list", false),
        (EndReason::NotAMember, "not a member", false),
        (
            EndReason::EndedAtTheComputer,
            "ended at the computer",
            false,
        ),
        (EndReason::NewerVersionNeeded, "newer version needed", false),
    ];
    for (reason, words, opens_again) in reasons {
        assert_eq!(reason.to_string(), words);
        assert_eq!(reason.opens_again(), opens_again, "{words}");
        let is_of_a_faulty_frame = words.starts_with("frame");
        assert_eq!(reason.is_as_a_cut(), is_of_a_faulty_frame, "{words}");
    }
}
