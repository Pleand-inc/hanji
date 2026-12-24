#![cfg(test)]

use std::time::Duration;

use hanji_protocol::answer::{Outcome, Refusal};
use hanji_protocol::holder::FromHolder;
use hanji_protocol::numbers::TerminalNumber;

use crate::connections::begins_to_read_wide_rows;
use crate::viewer::{Viewer, room};
use crate::world::World;

const MOST_REQUESTS: usize = 128;
const MOST_BYTES_THAT_WAIT: usize = 2 * 1_024 * 1_024;
const LINES_THAT_PRINT_WITHOUT_END: &str =
    "awk 'BEGIN { for (n = 0; n < 2000; n++) printf \"%079d\\n\", n; print \"printed\" }'
     while :; do echo goes on; sleep 0.02; done";

fn prints_on(viewer: &mut Viewer, terminal: TerminalNumber) {
    let first = viewer.picture_after_it_is_shown(terminal);
    viewer.until("more output", |viewer| {
        viewer.picture(terminal).first_row() > first
    });
}

fn is_a_reading_that_came_too_late(message: &FromHolder) -> bool {
    matches!(
        message,
        FromHolder::Answer(answer)
            if matches!(answer.outcome, Outcome::Refused(Refusal::HistoryChanged(_)))
    )
}

#[test]
fn at_most_2_mib_wait_for_a_viewer_of_8_terminals_that_reads_nothing_for_50_seconds() {
    let mut world = World::named("two-mebibytes");
    let mut silent = world.viewer();
    let terminals = (0..8)
        .map(|_| silent.opens_lines(LINES_THAT_PRINT_WITHOUT_END).agent)
        .collect::<Vec<_>>();
    silent.shows(&terminals);
    for terminal in &terminals {
        silent.until_it_shows(*terminal, "goes on");
    }
    silent.ping();
    silent.forgets();
    let asked = terminals[0];
    begins_to_read_wide_rows(&mut silent, (asked, MOST_REQUESTS));
    world.viewer().ping();
    world.time_passes(Duration::from_secs(50));
    let mut other = world.viewer();
    for terminal in &terminals {
        other.shows(&[*terminal]);
        prints_on(&mut other, *terminal);
    }
    let wider = room(100, 24);
    other.shows_in(wider, &[asked]);
    other.types(asked, "x");
    other.until_its_size_is(asked, wider.size);
    silent.until("a reading that was not made while it waited", |silent| {
        silent
            .got
            .last()
            .is_some_and(is_a_reading_that_came_too_late)
    });
    let waited = silent
        .got
        .iter()
        .map(|message| message.to_bytes().unwrap().len())
        .sum::<usize>();
    assert!(waited <= MOST_BYTES_THAT_WAIT, "{waited} bytes waited");
}
