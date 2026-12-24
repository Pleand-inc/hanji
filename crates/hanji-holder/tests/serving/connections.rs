#![cfg(test)]

use std::time::Duration;

use hanji_protocol::answer::{Outcome, Refusal};
use hanji_protocol::closing::Reason;
use hanji_protocol::numbers::{Numbering, RequestNumber, TerminalNumber};
use hanji_protocol::purpose::Purpose;
use hanji_protocol::viewer::ReadHistory;

use crate::ending::opens_with_a_session;
use crate::viewer::Viewer;
use crate::world::{World, is_there};

pub const READINGS_AFTER_WHICH_NOTHING_MORE_FITS: usize = 4;

const MOST_REQUESTS: usize = 128;
const MOST_OTHER_CONNECTIONS: usize = 64;
const LINES_THAT_PRINT_WIDE_ROWS: &str = "awk 'BEGIN { for (n = 0; n < 2000; n++) printf \"%079d\\n\", n; print \"printed\" }'; exec cat";

pub fn reading_of(terminal: TerminalNumber, count: u32) -> ReadHistory {
    ReadHistory {
        request: RequestNumber(0),
        terminal,
        numbering: Numbering(0),
        first_row: 0,
        count,
    }
}

pub fn viewer_that_showed_wide_rows(world: &World) -> (Viewer, TerminalNumber) {
    let mut viewer = world.viewer();
    let agent = viewer.opens_lines(LINES_THAT_PRINT_WIDE_ROWS).agent;
    viewer.shows(&[agent]);
    viewer.until_it_shows(agent, "printed");
    viewer.ping();
    (viewer, agent)
}

pub fn begins_to_read_wide_rows(
    viewer: &mut Viewer,
    asked: (TerminalNumber, usize),
) -> Vec<RequestNumber> {
    let numbering = viewer.picture(asked.0).numbering;
    (0..asked.1)
        .map(|_| {
            viewer.begins_to_read(ReadHistory {
                numbering,
                ..reading_of(asked.0, 1_000)
            })
        })
        .collect()
}

#[test]
fn one_request_more_than_a_viewer_may_have_closes_it_alone() {
    let world = World::named("too-many");
    let (mut viewer, agent) = viewer_that_showed_wide_rows(&world);
    let mut other = world.viewer();
    begins_to_read_wide_rows(&mut viewer, (agent, MOST_REQUESTS + 1));
    assert_eq!(viewer.until_it_is_closed(), Some(Reason::TooManyRequests));
    other.ping();
}

#[test]
fn a_viewer_that_asks_for_as_much_as_it_may_gets_every_answer() {
    let world = World::named("as-many");
    let (mut viewer, agent) = viewer_that_showed_wide_rows(&world);
    for request in begins_to_read_wide_rows(&mut viewer, (agent, MOST_REQUESTS)) {
        let parts = viewer.history_of(request).unwrap();
        assert_eq!(
            parts.iter().map(|part| part.rows.len()).sum::<usize>(),
            1_000
        );
    }
    viewer.ping();
}

#[test]
fn a_viewer_that_takes_nothing_for_a_minute_is_closed_and_its_place_is_free() {
    let mut world = World::planned("silent");
    world.plan.viewers = 1;
    world.start();
    let (mut viewer, agent) = viewer_that_showed_wide_rows(&world);
    begins_to_read_wide_rows(&mut viewer, (agent, MOST_REQUESTS));
    let mut without_a_place = Viewer::over(world.connection(), Purpose::Attach);
    assert_eq!(
        without_a_place.until_it_is_closed(),
        Some(Reason::TooManyViewers)
    );
    world.time_passes(Duration::from_mins(1));
    world.wait_for_the_log("viewer-silent", |line| {
        line.limit.as_deref() == Some("viewer-silent")
    });
    world.viewer().ping();
}

#[test]
fn a_viewer_that_takes_its_bytes_before_the_minute_is_over_stays() {
    let mut world = World::named("slow-taker");
    let (mut viewer, agent) = viewer_that_showed_wide_rows(&world);
    let requests = begins_to_read_wide_rows(&mut viewer, (agent, 20));
    world.viewer().ping();
    for seconds in [30, 10] {
        world.time_passes(Duration::from_secs(seconds));
        world.viewer().ping();
    }
    for request in requests {
        assert!(viewer.history_of(request).is_ok());
    }
    viewer.ping();
}

#[test]
fn a_viewer_for_which_nothing_waits_stays() {
    let mut world = World::named("quiet");
    let mut viewer = world.viewer();
    world.time_passes(Duration::from_mins(10));
    world.viewer().ping();
    viewer.ping();
}

#[test]
fn a_seventeenth_viewer_finds_no_place_until_one_leaves() {
    let world = World::named("seventeen");
    let mut viewers = (0..16).map(|_| world.viewer()).collect::<Vec<_>>();
    let mut one_more = Viewer::over(world.connection(), Purpose::Attach);
    assert_eq!(one_more.until_it_is_closed(), Some(Reason::TooManyViewers));
    for viewer in &mut viewers {
        viewer.ping();
    }
    drop(viewers.pop());
    world.wait_for_the_log("a viewer that left", |line| line.kind == "viewer-left");
    world.viewer().ping();
}

#[test]
fn a_request_for_a_handover_finds_a_place_beside_the_viewers() {
    let mut world = World::planned("beside-viewers");
    world.plan.viewers = 1;
    world.start();
    let _viewer = world.viewer();
    let mut asker = Viewer::over(world.connection(), Purpose::TakeOver);
    assert_eq!(asker.until_it_is_closed(), Some(Reason::NewVersionMissing));
}

#[test]
fn an_agent_reports_its_session_while_every_place_of_a_viewer_is_taken() {
    let mut world = World::planned("no-place");
    world.plan.viewers = 1;
    world.start();
    let (mut viewer, _) = opens_with_a_session(&world, "exec cat");
    viewer.ping();
}

fn world_that_let_go_of_its_first_connection(name: &str) -> World {
    let world = World::named(name);
    world.viewer().ping();
    world
}

#[test]
fn connections_that_say_nothing_after_report_are_closed_after_ten_seconds() {
    let mut world = world_that_let_go_of_its_first_connection("say-nothing");
    let mut reporters = (0..MOST_OTHER_CONNECTIONS)
        .map(|_| world.reporter())
        .collect::<Vec<_>>();
    for reporter in &mut reporters {
        reporter.until("the first answer", |viewer| viewer.greeting.is_some());
    }
    world.time_passes(Duration::from_secs(10));
    for reporter in &mut reporters {
        assert_eq!(reporter.until_it_is_closed(), None);
    }
    world.viewer().ping();
}

#[test]
fn a_connection_beyond_the_sixty_fourth_is_closed_and_the_viewers_are_served() {
    let world = World::named("sixty-five");
    let mut viewer = world.viewer();
    let silent = (0..MOST_OTHER_CONNECTIONS)
        .map(|_| world.connection())
        .collect::<Vec<_>>();
    let mut one_more = Viewer::silent_over(world.connection());
    assert_eq!(one_more.until_it_is_closed(), None);
    viewer.ping();
    drop(silent);
}

#[test]
fn more_programs_start_at_once_than_connections_are_open() {
    let mut world = World::planned("many-starts");
    world.plan.connections_beside_the_viewers = 2;
    world.start();
    let mut viewer = world.viewer();
    let go = world.path("go");
    let agents = (0..12)
        .map(|_| {
            let agent = viewer
                .opens_lines(&format!("[ -e {go} ] || exit 0; exec cat"))
                .agent;
            viewer.until_it_ended(agent);
            agent
        })
        .collect::<Vec<_>>();
    world.holds("go");
    let before = world.programs_that_ran().len();
    let requests = agents
        .iter()
        .map(|agent| viewer.begins_to_start(*agent))
        .collect::<Vec<_>>();
    for request in requests {
        assert_eq!(viewer.outcome_of(request), Outcome::Accepted);
    }
    let programs = world.programs_that_ran().split_off(before);
    assert_eq!(programs.len(), agents.len());
    assert!(programs.into_iter().all(is_there));
}

#[test]
fn a_reading_of_a_terminal_that_is_not_there_is_answered_each_time() {
    let world = World::named("not-there");
    let mut viewer = world.viewer();
    for _ in 0..=MOST_REQUESTS {
        assert_eq!(
            viewer.reads_history(TerminalNumber(9_999), (0, 1)),
            Err(Refusal::TerminalUnknown)
        );
    }
}
