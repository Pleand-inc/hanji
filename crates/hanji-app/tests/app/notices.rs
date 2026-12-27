use std::time::{Duration, Instant};

use hanji_app::notices::{LastingState, Notices};

const REFUSED: &str = "복사하지 못했어요";
const NOT_SAVED: &str = "탭을 저장하지 못했어요";

fn seconds(count: u64) -> Duration {
    Duration::from_secs(count)
}

fn notices_of_unsaved_tabs() -> Notices {
    let mut notices = Notices::default();
    notices.tell_that_it_lasts(LastingState::TabsNotSaved, NOT_SAVED.to_owned());
    notices
}

#[test]
fn a_notice_of_something_that_happened_leaves_after_6_seconds() {
    let now = Instant::now();
    let mut notices = Notices::default();
    notices.tell_what_happened(REFUSED.to_owned(), now);
    assert_eq!(notices.shown(now + seconds(5)), Some(REFUSED));
    assert_eq!(notices.next_change(now), Some(now + seconds(6)));
    assert_eq!(notices.shown(now + seconds(6)), None);
}

#[test]
fn a_notice_of_a_state_stays_until_the_state_ends() {
    let now = Instant::now();
    let mut notices = notices_of_unsaved_tabs();
    assert_eq!(notices.shown(now + seconds(30)), Some(NOT_SAVED));
    assert_eq!(notices.next_change(now), None);
    notices.tell_that_it_ended(LastingState::TabsNotSaved);
    assert_eq!(notices.shown(now + seconds(30)), None);
}

#[test]
fn the_latest_notice_covers_a_state_that_is_shown_again_after_it() {
    let now = Instant::now();
    let mut notices = notices_of_unsaved_tabs();
    notices.tell_what_happened(REFUSED.to_owned(), now);
    assert_eq!(notices.shown(now), Some(REFUSED));
    assert_eq!(notices.shown(now + seconds(6)), Some(NOT_SAVED));
    notices.tell_that_it_ended(LastingState::TabsNotSaved);
    assert_eq!(notices.shown(now + seconds(6)), None);
}

#[test]
fn a_state_that_was_clicked_away_comes_back_only_when_it_begins_again() {
    let now = Instant::now();
    let mut notices = notices_of_unsaved_tabs();
    notices.click_away(now);
    assert_eq!(notices.shown(now), None);
    notices.tell_that_it_lasts(LastingState::TabsNotSaved, NOT_SAVED.to_owned());
    notices.tell_what_happened(REFUSED.to_owned(), now);
    notices.forget_what_left(now + seconds(6));
    assert_eq!(notices.shown(now + seconds(6)), None);
    notices.tell_that_it_ended(LastingState::TabsNotSaved);
    notices.tell_that_it_lasts(LastingState::TabsNotSaved, NOT_SAVED.to_owned());
    assert_eq!(notices.shown(now + seconds(6)), Some(NOT_SAVED));
}

#[test]
fn a_configuration_that_failed_again_is_told_after_its_notice_was_clicked_away() {
    let now = Instant::now();
    let mut notices = Notices::default();
    for state in [
        LastingState::ConfigurationFailed,
        LastingState::PartFailed,
        LastingState::LinesLeftOut,
    ] {
        notices.tell_that_it_failed_again(state, "first".to_owned());
        notices.click_away(now);
        assert_eq!(notices.shown(now), None);
        notices.tell_that_it_failed_again(state, "second".to_owned());
        assert_eq!(notices.shown(now + seconds(60)), Some("second"));
        notices.tell_that_it_ended(state);
        assert_eq!(notices.shown(now), None);
    }
}

#[test]
fn a_click_takes_only_the_shown_notice_away() {
    let now = Instant::now();
    let mut notices = notices_of_unsaved_tabs();
    notices.tell_what_happened(REFUSED.to_owned(), now);
    notices.click_away(now);
    assert_eq!(notices.shown(now), Some(NOT_SAVED));
}
