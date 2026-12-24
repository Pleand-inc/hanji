#![cfg(test)]

use std::time::Duration;

use hanji_protocol::screen::ScreenInUse;

use crate::plan::{A_SCREEN_GOT_NO_MEMORY, CLOCK_STANDS_STILL, NO_MEMORY_FOR_A_SCREEN};
use crate::viewer::{ROOM, Viewer, room, text_of};
use crate::world::{PATIENCE, World, is_there, wait_until};

#[test]
fn a_row_that_left_the_screen_is_found_in_the_history_by_its_number() {
    let world = World::named("row-leaves");
    let mut viewer = world.viewer();
    let agent = viewer
        .opens_lines(
            "stty -echo; n=0; while [ $n -lt 120 ]; do echo row $n; n=$((n+1)); done
             echo the word
             n=1; while [ $n -lt 23 ]; do echo below; n=$((n+1)); done
             printf ready; read line; printf '\\r'
             n=0; while [ $n -lt 10 ]; do echo more; n=$((n+1)); done; printf done; exec cat",
        )
        .agent;
    viewer.shows(&[agent]);
    viewer.until_it_shows(agent, "ready");
    assert_eq!(viewer.picture(agent).first_row(), 120);
    assert_eq!(viewer.picture(agent).rows[0], "the word");
    viewer.types(agent, "\n");
    viewer.until_it_shows(agent, "done");
    assert_eq!(viewer.picture(agent).first_row(), 130);
    let parts = viewer.reads_history(agent, (120, 1)).unwrap();
    assert_eq!(text_of(&parts[0].rows[0]), "the word");
}

#[test]
fn each_screen_names_the_number_of_its_first_row_while_the_program_prints() {
    let world = World::named("numbers-its-rows");
    let mut viewer = world.viewer();
    let agent = viewer
        .opens_lines("awk 'BEGIN { for (n = 0; ; n++) print n }'")
        .agent;
    viewer.shows(&[agent]);
    let mut seen = 0;
    while seen < 1_000 {
        viewer.forgets();
        viewer.takes_a_message();
        if viewer.screens_of(agent).is_empty() {
            continue;
        }
        seen += 1;
        let picture = viewer.picture(agent);
        let first = picture.first_row();
        assert!(
            picture.rows[0] == first.to_string() || (first == 0 && picture.rows[0].is_empty()),
            "{first} is not the number of {}",
            picture.rows[0]
        );
    }
}

#[test]
fn the_screens_of_a_full_history_keep_their_numbering_and_name_rows_that_are_kept() {
    let world = World::named("full-history");
    let mut viewer = world.viewer();
    let agent = viewer
        .opens_lines(
            "stty -echo; awk 'BEGIN { for (n = 0; ; n++) print n }' &
             read line; kill $!; wait $!; echo the end",
        )
        .agent;
    viewer.shows(&[agent]);
    viewer.until("a full history", |viewer| {
        viewer
            .pictures
            .get(&agent)
            .is_some_and(|picture| picture.oldest_row() > 0)
    });
    let mut before = viewer.picture(agent).clone();
    let mut seen = 0;
    while seen < 1_000 {
        viewer.forgets();
        viewer.takes_a_message();
        if viewer.screens_of(agent).is_empty() {
            continue;
        }
        seen += 1;
        let picture = viewer.picture(agent).clone();
        assert_eq!(picture.numbering, before.numbering);
        assert!(picture.oldest_row() >= before.oldest_row());
        before = picture;
    }
    viewer.types(agent, "\n");
    viewer.until_it_shows(agent, "the end");
    viewer.until_it_ended(agent);
    let oldest = viewer.picture(agent).oldest_row();
    let parts = viewer.reads_history(agent, (oldest, 1)).unwrap();
    assert_eq!(parts[0].number_of_the_oldest_row, oldest);
    assert_eq!(text_of(&parts[0].rows[0]), oldest.to_string());
}

#[test]
fn other_columns_begin_another_numbering() {
    let world = World::named("numbering");
    let mut viewer = world.viewer();
    let agent = viewer.opens_lines("echo ready; exec cat").agent;
    viewer.shows(&[agent]);
    viewer.until_it_shows(agent, "ready");
    let before = viewer.picture(agent).numbering;
    let wider = room(ROOM.size.columns + 20, ROOM.size.rows);
    viewer.has_room(agent, wider);
    viewer.until_its_size_is(agent, wider.size);
    assert_ne!(viewer.picture(agent).numbering, before);
}

#[test]
fn a_program_that_enters_the_alternate_screen_is_told_without_a_number_of_a_row() {
    let world = World::named("alternate");
    let mut viewer = world.viewer();
    let agent = viewer
        .opens_lines("echo ready; read line; printf '\\033[?1049hother'; exec cat")
        .agent;
    viewer.shows(&[agent]);
    viewer.until_it_shows(agent, "ready");
    let numbering = viewer.picture(agent).numbering;
    viewer.types(agent, "\n");
    viewer.until_it_shows(agent, "other");
    assert_eq!(viewer.picture(agent).in_use, ScreenInUse::Alternate);
    assert_eq!(viewer.picture(agent).numbering, numbering);
}

#[test]
fn a_picture_that_is_not_finished_is_shown_after_a_second() {
    let mut world = World::named("half");
    let mut viewer = world.viewer();
    let file = world.path("written");
    let agent = viewer
        .opens_lines(&format!(
            "echo ready; read line; printf '\\033[?2026hhalf\\033[6n'
             read -r answer < /dev/tty; echo > {file}; exec cat"
        ))
        .agent;
    viewer.shows(&[agent]);
    viewer.until_it_shows(agent, "ready");
    viewer.types(agent, "\n");
    viewer.types(agent, "\n");
    world.wait_for_the_file("written", "\n");
    viewer.ping();
    assert!(!viewer.picture(agent).text().contains("half"));
    world.time_passes(Duration::from_secs(1));
    viewer.until_it_shows(agent, "half");
}

#[test]
fn a_picture_that_is_completed_is_never_shown_in_part() {
    let world = World::named("completed");
    let mut viewer = world.viewer();
    let agent = viewer
        .opens_lines(
            "echo ready; read line
             printf '\\033[?2026hfirst part'; sleep 0.2; printf ', second part\\033[?2026l'
             exec cat",
        )
        .agent;
    viewer.shows(&[agent]);
    viewer.until_it_shows(agent, "ready");
    viewer.forgets();
    viewer.types(agent, "\n");
    viewer.until_it_shows(agent, "second part");
    let parts = viewer
        .screens_of(agent)
        .iter()
        .flat_map(|screen| &screen.rows)
        .map(|changed| text_of(&changed.row))
        .filter(|text| text.contains("first part"))
        .collect::<Vec<_>>();
    assert!(parts.iter().all(|text| text.contains("second part")));
}

fn gets_nothing_more_for_now(viewer: &mut Viewer) {
    viewer
        .stream
        .set_read_timeout(Some(Duration::from_millis(300)))
        .unwrap();
    while viewer.takes_a_message() {}
    viewer.stream.set_read_timeout(Some(PATIENCE)).unwrap();
}

#[test]
fn a_screen_that_got_no_memory_is_read_again_after_a_second_without_a_request() {
    let mut world = World::named("screen-no-memory");
    let mut viewer = world.viewer();
    let go = world.path("go");
    let agent = viewer
        .opens_lines(&format!(
            "echo before; until [ -e {go} ]; do sleep 0.02; done; echo ready; exec cat"
        ))
        .agent;
    viewer.shows(&[agent]);
    viewer.until_it_shows(agent, "before");
    gets_nothing_more_for_now(&mut viewer);
    world.holds(CLOCK_STANDS_STILL);
    world.time_passes(Duration::from_secs(1));
    world.holds(NO_MEMORY_FOR_A_SCREEN);
    world.holds("go");
    wait_until("a screen that got no memory", || {
        world.base.join(A_SCREEN_GOT_NO_MEMORY).exists()
    });
    world.holds_no_more(NO_MEMORY_FOR_A_SCREEN);
    world.time_passes(Duration::from_millis(999));
    gets_nothing_more_for_now(&mut viewer);
    assert!(!viewer.picture(agent).text().contains("ready"));
    world.time_passes(Duration::from_millis(1));
    viewer.until_it_shows(agent, "ready");
    assert!(world.programs_that_ran().into_iter().all(is_there));
}

#[test]
fn the_last_screen_of_an_output_that_ended_is_the_present_one() {
    let world = World::named("output-ends");
    let mut viewer = world.viewer();
    let agent = viewer
        .opens_lines("yes much output | head -n 20000; echo the last line; exec cat")
        .agent;
    viewer.shows(&[agent]);
    viewer.until_it_shows(agent, "the last line");
    viewer.ping();
    let mut later = world.viewer();
    later.shows(&[agent]);
    later.until_it_shows(agent, "the last line");
    assert_eq!(viewer.picture(agent), later.picture(agent));
}
