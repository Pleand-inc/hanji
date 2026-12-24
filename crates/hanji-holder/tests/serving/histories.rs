#![cfg(test)]

use hanji_protocol::answer::Refusal;
use hanji_protocol::numbers::TerminalNumber;
use hanji_protocol::viewer::ReadHistory;

use crate::connections::reading_of;
use crate::plan::NO_MEMORY_FOR_A_HISTORY;
use crate::viewer::{ROOM, Viewer, room, text_of};
use crate::world::{World, is_there};

const LINES_ABOVE_THE_SCREEN: u64 = 23;

fn viewer_of_numbered_rows(world: &World, count: u64) -> (Viewer, TerminalNumber) {
    let mut viewer = world.viewer();
    let agent = viewer
        .opens_lines(&format!(
            "awk 'BEGIN {{ for (n = 0; n < {count}; n++) print \"row \" n \".\" }}'; exec cat"
        ))
        .agent;
    viewer.shows(&[agent]);
    viewer.until_it_shows(agent, &format!("row {}.", count - 1));
    viewer.ping();
    (viewer, agent)
}

fn texts_read(
    viewer: &mut Viewer,
    terminal: TerminalNumber,
    rows: (u64, u32),
) -> (u64, Vec<String>) {
    let parts = viewer.reads_history(terminal, rows).unwrap();
    let texts = parts.iter().flat_map(|part| &part.rows).map(text_of);
    (parts[0].number_of_the_oldest_row, texts.collect())
}

#[test]
fn a_count_at_an_end_of_its_range_gets_as_many_rows_and_one_outside_is_refused() {
    let world = World::named("counts");
    let (mut viewer, agent) = viewer_of_numbered_rows(&world, 2_000 + LINES_ABOVE_THE_SCREEN);
    for count in [1, 1_000] {
        let (oldest, texts) = texts_read(&mut viewer, agent, (0, count));
        assert_eq!(oldest, 0);
        assert_eq!(texts.len(), usize::try_from(count).unwrap());
        assert_eq!(texts.last(), Some(&format!("row {}.", count - 1)));
    }
    for count in [0, 1_001] {
        assert_eq!(
            viewer.reads_history(agent, (0, count)),
            Err(Refusal::CountRefused)
        );
    }
}

#[test]
fn rows_that_are_no_longer_kept_are_left_out_and_the_oldest_is_named() {
    let world = World::named("oldest");
    let (mut viewer, agent) = viewer_of_numbered_rows(&world, 15_000 + LINES_ABOVE_THE_SCREEN);
    let (oldest, _) = texts_read(&mut viewer, agent, (0, 1));
    assert!(oldest > 50);
    let (same, texts) = texts_read(&mut viewer, agent, (oldest - 50, 100));
    assert_eq!(same, oldest);
    assert_eq!(texts.len(), 50);
    assert_eq!(texts[0], format!("row {oldest}."));
    assert_eq!(viewer.picture(agent).oldest_row(), oldest);
}

#[test]
fn a_numbering_that_has_changed_is_answered_with_the_present_one() {
    let world = World::named("new-columns");
    let (mut viewer, agent) = viewer_of_numbered_rows(&world, 100);
    let before = viewer.picture(agent).numbering;
    let wider = room(100, ROOM.size.rows);
    viewer.has_room(agent, wider);
    viewer.until_its_size_is(agent, wider.size);
    let present = viewer.picture(agent).numbering;
    assert_ne!(present, before);
    let request = viewer.begins_to_read(ReadHistory {
        numbering: before,
        ..reading_of(agent, 10)
    });
    assert_eq!(
        viewer.history_of(request),
        Err(Refusal::HistoryChanged(present))
    );
}

#[test]
fn a_reading_that_gets_no_memory_is_refused_and_answered_when_there_is_some() {
    let world = World::named("no-memory");
    let (mut viewer, agent) = viewer_of_numbered_rows(&world, 1_000 + LINES_ABOVE_THE_SCREEN);
    let rows = (0, 1_000);
    world.holds(NO_MEMORY_FOR_A_HISTORY);
    assert_eq!(viewer.reads_history(agent, rows), Err(Refusal::NoMemory));
    world.holds_no_more(NO_MEMORY_FOR_A_HISTORY);
    assert_eq!(texts_read(&mut viewer, agent, rows).1.len(), 1_000);
    assert!(is_there(world.programs_that_ran()[0]));
}
