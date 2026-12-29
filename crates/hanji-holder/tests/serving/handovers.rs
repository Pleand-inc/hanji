#![cfg(test)]

use std::thread;
use std::time::Duration;

use hanji_protocol::answer::Outcome;
use hanji_protocol::numbers::{Room, Size, TerminalNumber};
use hanji_protocol::screen::{Mode, MouseReports, ScreenInUse};
use hanji_protocol::tabs::{Opening, TabChange};
use hanji_protocol::terminal::{End, Status};
use hanji_protocol::versions::{SPOKEN, Versions};
use hanji_protocol::viewer::{Colours, FromViewer, Rgb, Shown};

use crate::newer::{
    a_new_version_takes_over, begins_to_count, counted_without_a_gap, lies_ready,
    lies_ready_and_acts, quiet_program, rows_of_all, steps_in_the_log, takes_over,
};
use crate::plan::PLAN;
use crate::viewer::{ROOM, Viewer, command, opening, room};
use crate::world::{HandoverStep, World, is_there, wait_until};

const OTHER_TERMINALS: usize = 16;
const TERMINALS_SHOWN_AT_ONCE: usize = 8;
const BYTES_THAT_WAIT: usize = 100 * 1024;
const HANDOVERS_IN_A_ROW: usize = 10;
const WIDE: Room = room(200, 50);
const NARROW: Room = room(100, 30);

fn program_that_reads_later(world: &World, viewer: &mut Viewer) -> TerminalNumber {
    let agent = viewer
        .opens_lines(&format!(
            "stty raw -echo; echo ready; until [ -e {} ]; do sleep 0.02; done; exec cat > {}",
            world.path("reads"),
            world.path("read")
        ))
        .agent;
    viewer.shows(&[agent]);
    viewer.until_it_shows(agent, "ready");
    for _ in 0..BYTES_THAT_WAIT / 1024 {
        viewer.types(agent, &"a".repeat(1024));
    }
    viewer.ping();
    agent
}

fn opens_the_others(viewer: &mut Viewer) -> Vec<(TerminalNumber, Room)> {
    (1..OTHER_TERMINALS)
        .map(|number| {
            let room = room(80 + u16::try_from(number).unwrap(), 30);
            let lines = format!("echo terminal {number}.; exec cat");
            (viewer.opens_lines_in(room, &lines).agent, room)
        })
        .collect()
}

fn pictures_of(viewer: &mut Viewer, shown: &[(TerminalNumber, Room)]) -> Vec<(Size, Vec<String>)> {
    for some in shown.chunks(TERMINALS_SHOWN_AT_ONCE) {
        let some = some
            .iter()
            .map(|(terminal, room)| Shown {
                terminal: *terminal,
                room: *room,
                since: None,
            })
            .collect::<Vec<_>>();
        assert_eq!(viewer.asks_to_show(&some), Outcome::Accepted);
        for shown in some {
            viewer.until_it_shows(shown.terminal, "terminal");
        }
    }
    shown
        .iter()
        .map(|(terminal, _)| viewer.picture(*terminal))
        .map(|picture| (picture.size, picture.rows.clone()))
        .collect()
}

fn sizes_told_to(viewer: &Viewer) -> Vec<(TerminalNumber, Option<Size>)> {
    viewer
        .terminals
        .values()
        .map(|terminal| (terminal.number, terminal.size))
        .collect()
}

fn settled(count: impl Fn() -> usize) -> usize {
    let mut last = count();
    wait_until("the same count twice", || {
        thread::sleep(Duration::from_millis(200));
        let next = count();
        std::mem::replace(&mut last, next) == next
    });
    last
}

#[test]
fn a_new_version_goes_on_with_each_program_and_screen_in_the_same_process() {
    let world = World::named("at-work");
    let mut viewer = world.viewer();
    let full_screen = viewer
        .opens_lines("printf '\\033[?1049h\\033[Hfull screen'; exec cat")
        .agent;
    let in_a_sequence = viewer
        .opens_lines("stty -echo; printf 'plain\\033[3'; read go; printf '1mred'; exec cat")
        .agent;
    let reads_later = program_that_reads_later(&world, &mut viewer);
    let above = viewer
        .opens_lines("n=0; while [ $n -lt 60 ]; do echo \"row $n\"; n=$((n+1)); done; exec cat")
        .agent;
    let others = opens_the_others(&mut viewer);
    let others_before = pictures_of(&mut viewer, &others);
    let counts = begins_to_count(&world, &mut viewer);
    viewer.shows(&[full_screen, in_a_sequence, above]);
    viewer.until_it_shows(full_screen, "full screen");
    viewer.until_it_shows(in_a_sequence, "plain");
    viewer.until_it_shows(above, "row 59");
    viewer.ping();
    let rows_before = rows_of_all(&mut viewer, above);
    assert_eq!(viewer.terminals.len(), 20);
    let sizes_before = sizes_told_to(&viewer);
    let (process, programs) = (world.holder(), world.programs_that_ran());
    a_new_version_takes_over(&world);
    let mut later = world.viewer();
    assert_eq!(world.holder(), process);
    assert_eq!(
        later.greeting.as_ref().unwrap().version_of_the_holder,
        env!("CARGO_PKG_VERSION")
    );
    assert_eq!(sizes_told_to(&later), sizes_before);
    assert_eq!(pictures_of(&mut later, &others), others_before);
    later.shows(&[full_screen, in_a_sequence, reads_later, above, counts]);
    later.until_it_shows(full_screen, "full screen");
    assert_eq!(later.picture(full_screen).in_use, ScreenInUse::Alternate);
    assert_eq!(
        later.picture(full_screen).rows,
        viewer.picture(full_screen).rows
    );
    later.types(in_a_sequence, "\n");
    later.until_it_shows(in_a_sequence, "plainred");
    later.until_it_shows(above, "row 59");
    assert_eq!(rows_of_all(&mut later, above), rows_before);
    counted_without_a_gap(&world, &mut later, counts);
    world.holds("reads");
    wait_until("all that waited", || {
        world.file("read").len() >= BYTES_THAT_WAIT
    });
    later.types(reads_later, "the end");
    world.wait_for_the_file("read", "the end");
    assert_eq!(world.file("read"), "a".repeat(BYTES_THAT_WAIT) + "the end");
    assert!(programs.into_iter().all(is_there));
}

#[test]
fn a_quiet_program_gets_nothing_and_its_viewer_no_row_that_it_has() {
    let world = World::named("quiet");
    let mut viewer = world.viewer();
    let agent = quiet_program(&world, &mut viewer);
    let since = Some(viewer.picture(agent).sequence);
    a_new_version_takes_over(&world);
    let mut later = world.viewer();
    later.asks_to_show(&[Shown {
        terminal: agent,
        room: ROOM,
        since,
    }]);
    later.until("a screen", |viewer| !viewer.screens_of(agent).is_empty());
    let screen = later.screens_of(agent)[0];
    assert_eq!(screen.rows, []);
    assert!(screen.modes.set.hold(Mode::PasteIsMarked));
    assert_eq!(screen.modes.mouse, MouseReports::AllMotion);
    assert_eq!(world.file("quiet"), "");
}

#[test]
fn the_title_and_the_record_of_an_agent_that_waits_are_told_after_a_handover() {
    let world = World::named("waits");
    let mut viewer = world.viewer();
    let agent = viewer
        .opens_lines("printf '\\033]2;a question\\007\\033]7501;state=blocked\\033\\\\'; exec cat")
        .agent;
    viewer.until_it_reports(agent, Status::Blocked);
    a_new_version_takes_over(&world);
    let mut later = world.viewer();
    later.until_it_reports(agent, Status::Blocked);
    assert_eq!(later.terminals[&agent].title.as_deref(), Some("a question"));
}

#[test]
fn an_agent_reports_its_session_after_a_handover_with_the_secret_of_before() {
    let world = World::named("secret-stays");
    let mut viewer = world.viewer();
    let lines = format!(
        "echo $HANJI_AGENT_SECRET > {}; read line; exit 1",
        world.path("secret")
    );
    let request = viewer.begins_to_open(Opening {
        resume: Some(command(&["/bin/echo", "resumed", "{session}"])),
        ..opening(&["/bin/sh", "-c", &lines])
    });
    let agent = viewer.tab_of(request).agent;
    world.wait_for_the_file("secret", "\n");
    a_new_version_takes_over(&world);
    world.agent_reports_the_session("secret", "s1");
    let mut later = world.viewer();
    later.types(agent, "\n");
    later.until_it_ended(agent);
    later.shows(&[agent]);
    assert_eq!(later.starts(agent), Outcome::Accepted);
    later.until_it_shows(agent, "resumed s1");
}

#[test]
fn an_agent_that_the_person_left_before_a_handover_is_not_continued_by_a_report_after_it() {
    let world = World::named("left-before");
    let mut viewer = world.viewer();
    let lines = format!(
        "[ -e {secret} ] && echo began anew
         echo $HANJI_AGENT_SECRET > {secret}; read line; exit 0",
        secret = world.path("secret")
    );
    let request = viewer.begins_to_open(Opening {
        resume: Some(command(&["/bin/echo", "resumed", "{session}"])),
        ..opening(&["/bin/sh", "-c", &lines])
    });
    let agent = viewer.tab_of(request).agent;
    world.wait_for_the_file("secret", "\n");
    viewer.types(agent, "\n");
    assert_eq!(viewer.until_it_ended(agent), End::Status(0));
    a_new_version_takes_over(&world);
    world.agent_reports_the_session("secret", "s1");
    let mut later = world.viewer();
    assert_eq!(later.starts(agent), Outcome::Accepted);
    later.shows(&[agent]);
    later.until_it_shows(agent, "began anew");
}

#[test]
fn a_program_that_ends_while_neither_version_reads_is_told_with_its_last_output() {
    let world = World::named("ends-meanwhile");
    let mut viewer = world.viewer();
    let agent = viewer
        .opens_lines(&format!(
            "until [ -e {} ]; do sleep 0.02; done; echo last; exit 3",
            world.path("ends")
        ))
        .agent;
    let program = world.programs_that_ran()[0];
    let ends = world.path("ends");
    lies_ready_and_acts(&world, ":", &format!("touch {ends}; sleep 1"));
    takes_over(&world);
    let mut later = world.viewer();
    assert_eq!(later.until_it_ended(agent), End::Status(3));
    later.shows(&[agent]);
    later.until_it_shows(agent, "last");
    assert!(!is_there(program));
}

#[test]
fn a_program_that_ends_after_a_handover_is_told_with_its_status() {
    let mut world = World::named("ends-later");
    let agent = world.viewer().opens_lines("read go; exit 4").agent;
    a_new_version_takes_over(&world);
    world.time_passes(Duration::from_mins(1));
    let mut later = world.viewer();
    later.types(agent, "\n");
    assert_eq!(later.until_it_ended(agent), End::Status(4));
}

#[test]
fn ten_handovers_leave_no_descriptor_and_no_child_behind() {
    let world = World::named("ten");
    let mut viewer = world.viewer();
    for _ in 0..OTHER_TERMINALS + 4 {
        viewer.opens_lines("exec cat");
    }
    drop(viewer);
    let descriptors = || settled(|| world.descriptors_that_it_holds());
    let children = || settled(|| world.children_that_it_has());
    a_new_version_takes_over(&world);
    let first = (descriptors(), children());
    for _ in 1..HANDOVERS_IN_A_ROW {
        a_new_version_takes_over(&world);
    }
    assert_eq!((descriptors(), children()), first);
}

#[test]
fn a_handover_keeps_the_number_of_the_holder_and_gives_no_number_of_a_tab_again() {
    let world = World::named("same-number");
    let mut viewer = world.viewer();
    let kept = viewer.opens_lines("exec cat").number;
    let closed = viewer.opens_lines("exec cat").number;
    viewer.changes(TabChange::Close {
        tab: closed,
        is_confirmed: true,
    });
    wait_until("the end of the closed program", || {
        !is_there(world.programs_that_ran()[1])
    });
    viewer.ping();
    a_new_version_takes_over(&world);
    let mut later = world.viewer();
    let number_in = |viewer: &Viewer| viewer.greeting.as_ref().unwrap().number_of_the_holder;
    assert_eq!(number_in(&later), number_in(&viewer));
    assert_eq!(later.tab(kept).number, kept);
    let new = later.opens_lines("exec cat").number;
    assert!(![kept, closed].contains(&new));
}

#[test]
fn a_handover_needs_no_common_version() {
    let mut world = World::planned("no-common");
    let later = SPOKEN.highest + 1;
    (world.plan.lowest_version, world.plan.highest_version) = (later, later + 1);
    world.start();
    let speaks_a_later_one = Versions {
        lowest: later,
        highest: later,
    };
    let mut viewer = Viewer::that_speaks(world.connection(), speaks_a_later_one);
    viewer.ping();
    viewer.opens_lines("exec cat");
    a_new_version_takes_over(&world);
    assert!(is_there(world.programs_that_ran()[0]));
}

fn a_version_that_speaks_every_protocol_takes_over(world: &World) {
    let mut plan = world.plan.clone();
    (plan.lowest_version, plan.highest_version) = (SPOKEN.lowest, SPOKEN.highest);
    let plan = serde_json::to_string(&plan).unwrap();
    lies_ready_and_acts(world, ":", &format!("export {PLAN}='{plan}'"));
    takes_over(world);
}

#[test]
fn the_holder_of_this_version_keeps_the_tabs_of_one_that_speaks_the_first_protocol_alone() {
    let mut world = World::planned("first-protocol");
    (world.plan.lowest_version, world.plan.highest_version) = (1, 1);
    world.start();
    let speaks_the_first = Versions {
        lowest: 1,
        highest: 1,
    };
    let mut before = Viewer::that_speaks(world.connection(), speaks_the_first);
    before.ping();
    let kept = before.opens_lines("echo kept; exec cat");
    a_version_that_speaks_every_protocol_takes_over(&world);
    let mut viewer = world.viewer();
    assert_eq!(viewer.tab(kept.number).number, kept.number);
    viewer.shows(&[kept.agent]);
    viewer.until_it_shows(kept.agent, "kept");
    viewer.types(kept.agent, "goes on\n");
    viewer.until_it_shows(kept.agent, "goes on");
    assert!(is_there(world.programs_that_ran()[0]));
}

#[test]
fn a_handover_goes_on_beside_sixteen_viewers() {
    let world = World::named("beside-sixteen");
    let _viewers = (0..16).map(|_| world.viewer()).collect::<Vec<_>>();
    a_new_version_takes_over(&world);
    world.viewer().ping();
}

#[test]
fn a_terminal_keeps_its_size_when_the_viewers_come_back_in_another_order() {
    let world = World::named("sizes-stay");
    let mut first = world.viewer();
    let request = first.begins_to_open(Opening {
        room: WIDE,
        ..opening(&[
            "/bin/sh",
            "-c",
            "trap 'stty size >> $0' WINCH; stty -echo; echo ready
             while :; do sleep 0.02; done",
            &world.path("sizes"),
        ])
    });
    let agent = first.tab_of(request).agent;
    first.shows_in(WIDE, &[agent]);
    first.until_it_shows(agent, "ready");
    first.types(agent, "1");
    let mut second = world.viewer();
    second.shows_in(NARROW, &[agent]);
    second.ping();
    a_new_version_takes_over(&world);
    let mut second = world.viewer();
    second.shows_in(NARROW, &[agent]);
    second.until_it_shows(agent, "ready");
    let mut first = world.viewer();
    first.shows_in(WIDE, &[agent]);
    first.until_it_shows(agent, "ready");
    for viewer in [&mut first, &mut second] {
        viewer.ping();
        assert_eq!(viewer.picture(agent).size, WIDE.size);
    }
    assert_eq!(world.file("sizes"), "");
    second.types(agent, "2");
    second.until_its_size_is(agent, NARROW.size);
    world.wait_for_the_file("sizes", "30 100\n");
}

#[test]
fn a_program_gets_the_colour_of_before_the_handover_without_a_viewer() {
    let world = World::named("colour-stays");
    let mut viewer = world.viewer();
    let color = Rgb {
        red: 0x10,
        green: 0x20,
        blue: 0x30,
    };
    viewer.send(&FromViewer::Colours(Colours {
        text: color,
        background: color,
    }));
    viewer.opens_lines(&format!(
        "stty raw -echo; until [ -e {} ]; do sleep 0.02; done
         printf '\\033]11;?\\033\\\\'; exec cat > {}",
        world.path("asks"),
        world.path("answer")
    ));
    a_new_version_takes_over(&world);
    world.holds("asks");
    world.wait_for_the_file("answer", "\u{1b}]11;rgb:1010/2020/3030");
}

#[test]
fn each_step_of_a_handover_is_in_the_log() {
    let world = World::named("steps");
    lies_ready(&world);
    takes_over(&world);
    assert_eq!(
        steps_in_the_log(&world),
        [
            HandoverStep::Asked,
            HandoverStep::StateWritten,
            HandoverStep::TrialSucceeded,
            HandoverStep::PlaceGivenUp,
            HandoverStep::TookOver,
        ]
    );
}
