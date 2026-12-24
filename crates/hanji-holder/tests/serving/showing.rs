#![cfg(test)]

use hanji_protocol::answer::{Outcome, Refusal};
use hanji_protocol::holder::FromHolder;
use hanji_protocol::numbers::{SequenceNumber, TerminalNumber};
use hanji_protocol::screen::Mode;
use hanji_protocol::tabs::TabChange;
use hanji_protocol::viewer::Shown;

use crate::viewer::{NO_SCREEN, ROOM, Viewer};
use crate::world::World;

const fn shown_since(terminal: TerminalNumber, since: SequenceNumber) -> Shown {
    Shown {
        terminal,
        room: ROOM,
        since: Some(since),
    }
}

fn viewer_of(world: &World, lines: &str) -> (Viewer, TerminalNumber) {
    let mut viewer = world.viewer();
    let agent = viewer.opens_lines(lines).agent;
    viewer.shows(&[agent]);
    viewer.until_it_shows(agent, "ready");
    viewer.ping();
    (viewer, agent)
}

fn comes_back(world: &World, left: Viewer, agent: TerminalNumber) -> Viewer {
    let picture = left.picture(agent).clone();
    drop(left);
    let mut viewer = world.viewer();
    viewer.pictures.insert(agent, picture.clone());
    let since = shown_since(agent, picture.sequence);
    assert_eq!(viewer.asks_to_show(&[since]), Outcome::Accepted);
    viewer
}

fn rows_that_it_got(viewer: &Viewer, agent: TerminalNumber) -> usize {
    let screens = viewer.screens_of(agent);
    screens.iter().map(|screen| screen.rows.len()).sum()
}

#[test]
fn a_viewer_that_attaches_gets_the_list_and_each_terminal_and_no_screen() {
    let world = World::named("attaches");
    let mut first = world.viewer();
    let tab = first.opens_lines("exec cat");
    first.opens_a_drawer_in(tab.number);
    first.opens_lines("exec cat");
    let viewer = world.viewer();
    assert!(matches!(
        viewer.got.as_slice(),
        [
            FromHolder::FirstAnswer(_),
            FromHolder::Tabs(_),
            FromHolder::Terminal(_),
            FromHolder::Terminal(_),
            FromHolder::Terminal(_),
            FromHolder::Answer(_),
        ]
    ));
    assert_eq!(viewer.tabs, first.tabs);
    assert_eq!(viewer.terminals.len(), 3);
}

#[test]
fn a_viewer_that_comes_late_gets_the_present_screen() {
    let world = World::named("comes-late");
    let (first, agent) = viewer_of(
        &world,
        "yes some output | head -n 5000; printf '\\033[?2004hready\\033[3;5H'; exec cat",
    );
    let mut viewer = world.viewer();
    viewer.shows(&[agent]);
    viewer.until_it_shows(agent, "ready");
    let picture = viewer.picture(agent);
    assert_eq!((picture.cursor.row, picture.cursor.column), (2, 4));
    assert!(picture.modes.set.hold(Mode::PasteIsMarked));
    assert_eq!(picture.rows, first.picture(agent).rows);
}

#[test]
fn a_viewer_that_shows_another_terminal_gets_no_screen_of_the_one_before() {
    let world = World::named("changes-the-tab");
    let (mut viewer, before) = viewer_of(&world, "echo ready; exec cat");
    let after = viewer.opens_lines("echo the other; exec cat").agent;
    viewer.shows(&[after]);
    viewer.until_it_shows(after, "the other");
    viewer.ping();
    viewer.forgets();
    let mut other = world.viewer();
    other.shows(&[before]);
    viewer.types(before, "a new line");
    other.until_it_shows(before, "a new line");
    viewer.types(after, "a line of the other");
    viewer.until_it_shows(after, "a line of the other");
    assert_eq!(viewer.screens_of(before), NO_SCREEN);
}

#[test]
fn a_viewer_that_names_a_closed_terminal_goes_on_showing_what_it_showed() {
    let world = World::named("one-is-gone");
    let (mut viewer, shown) = viewer_of(&world, "echo ready; exec cat");
    let other = viewer.opens_lines("exec cat").agent;
    let closed = viewer.opens_lines("exec cat");
    viewer.changes(TabChange::Close {
        tab: closed.number,
        is_confirmed: true,
    });
    let asked = [other, closed.agent].map(|terminal| Shown {
        terminal,
        room: ROOM,
        since: None,
    });
    assert_eq!(
        viewer.asks_to_show(&asked),
        Outcome::Refused(Refusal::TerminalUnknown)
    );
    viewer.types(other, "not shown");
    viewer.types(shown, "still shown");
    viewer.until_it_shows(shown, "still shown");
    viewer.ping();
    assert_eq!(viewer.screens_of(other), NO_SCREEN);
}

#[test]
fn a_viewer_shows_eight_terminals_and_not_nine() {
    let world = World::named("nine");
    let mut viewer = world.viewer();
    let agents = (0..9)
        .map(|number| {
            viewer
                .opens_lines(&format!("echo number {number}; exec cat"))
                .agent
        })
        .collect::<Vec<_>>();
    viewer.shows(&agents[..8]);
    for (number, agent) in agents[..8].iter().enumerate() {
        viewer.until_it_shows(*agent, &format!("number {number}"));
    }
    let all = agents
        .iter()
        .map(|terminal| Shown {
            terminal: *terminal,
            room: ROOM,
            since: None,
        })
        .collect::<Vec<_>>();
    assert_eq!(
        viewer.asks_to_show(&all),
        Outcome::Refused(Refusal::TooManyShown)
    );
    for agent in &agents[..8] {
        viewer.types(*agent, "still shown");
        viewer.until_it_shows(*agent, "still shown");
    }
    assert_eq!(viewer.screens_of(agents[8]), NO_SCREEN);
}

#[test]
fn a_viewer_that_comes_back_gets_the_cursor_and_the_modes_when_no_row_changed() {
    let world = World::named("no-row");
    let file = world.path("moved");
    let (viewer, agent) = viewer_of(
        &world,
        &format!(
            "stty -echo; echo ready; read line; printf '\\033[?2004h\\033[7;9H'; echo > {file}
             exec cat > /dev/null"
        ),
    );
    world.viewer().types(agent, "\n");
    world.wait_for_the_file("moved", "\n");
    let mut viewer = comes_back(&world, viewer, agent);
    viewer.until("the mode", |viewer| {
        viewer.picture(agent).modes.set.hold(Mode::PasteIsMarked)
    });
    let cursor = viewer.picture(agent).cursor;
    assert_eq!((cursor.row, cursor.column), (6, 8));
    assert_eq!(rows_that_it_got(&viewer, agent), 0);
}

#[test]
fn a_viewer_that_comes_back_gets_the_two_rows_that_changed() {
    let world = World::named("two-rows");
    let (viewer, agent) = viewer_of(
        &world,
        "stty -echo; echo ready; read line; printf '\\033[5;1Hfifth\\033[8;1Heighth'
         exec cat > /dev/null",
    );
    let mut other = world.viewer();
    other.shows(&[agent]);
    other.types(agent, "\n");
    other.until_it_shows(agent, "eighth");
    let mut viewer = comes_back(&world, viewer, agent);
    viewer.until_it_shows(agent, "eighth");
    assert_eq!(rows_that_it_got(&viewer, agent), 2);
    assert_eq!(viewer.picture(agent).rows, other.picture(agent).rows);
}

#[test]
fn a_viewer_without_a_sequence_number_gets_every_row() {
    let world = World::named("every-row");
    let (first, agent) = viewer_of(&world, "echo ready; exec cat");
    drop(first);
    let mut viewer = world.viewer();
    viewer.shows(&[agent]);
    viewer.until_it_shows(agent, "ready");
    assert_eq!(
        rows_that_it_got(&viewer, agent),
        usize::from(ROOM.size.rows)
    );
}

#[test]
fn a_viewer_with_a_number_of_an_earlier_engine_gets_the_whole_screen() {
    let mut world = World::named("earlier-engine");
    let go = world.path("go");
    let (viewer, agent) = viewer_of(
        &world,
        &format!(
            "if [ -e {go} ]; then yes again | head -n 5000; echo ready again; exec cat; fi
             echo of the program before; echo ready; read line; exit 0"
        ),
    );
    world.holds("go");
    let mut starter = world.viewer();
    starter.types(agent, "\n");
    starter.until_it_ended(agent);
    assert_eq!(starter.starts(agent), Outcome::Accepted);
    let mut viewer = comes_back(&world, viewer, agent);
    viewer.until_it_shows(agent, "ready again");
    assert!(!viewer.picture(agent).text().contains("before"));
    world.start_again();
    assert_eq!(world.viewer().starts(agent), Outcome::Accepted);
    let mut viewer = comes_back(&world, viewer, agent);
    viewer.until("a screen of the next holder", |viewer| {
        !viewer.screens_of(agent).is_empty()
    });
    assert!(rows_that_it_got(&viewer, agent) >= usize::from(ROOM.size.rows));
}
