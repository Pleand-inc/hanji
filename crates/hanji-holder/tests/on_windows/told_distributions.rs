#![cfg(test)]

use std::fs;

use hanji_protocol::answer::Outcome;
use hanji_protocol::numbers::{Size, TerminalNumber};
use hanji_protocol::terminal::{End, State, Status, Terminal};
use hanji_protocol::viewer::{FromViewer, Show, Shown};

use crate::programs::command_interpreter;
use crate::quick_terminal::TITLE;
use crate::viewer::{Viewer, room};
use crate::world::World;

const IN_DEV: [&str; 3] = ["wsl.exe", "-d", "dev"];
const VERSIONS_BEFORE: [u16; 4] = [5, 4, 3, 2];

impl Viewer {
    pub fn told_with_the_distributions_of(
        &self,
        terminal: TerminalNumber,
    ) -> Vec<(&Terminal, Option<&str>)> {
        let told = self.terminals_and_distributions.iter();
        told.filter(|(told, _)| told.number == terminal)
            .map(|(told, distribution)| (told, distribution.as_deref()))
            .collect()
    }

    pub fn was_told_no_distribution_of(&self, terminal: TerminalNumber) -> bool {
        let told = self.told_with_the_distributions_of(terminal);
        !told.is_empty() && told.iter().all(|(_, distribution)| distribution.is_none())
    }

    fn until_the_state_is(&mut self, terminal: TerminalNumber, state: State) {
        self.until("the state of the terminal", |viewer| {
            viewer
                .told_of(terminal)
                .is_some_and(|told| told.state == state)
        });
    }

    fn shows_in_a_room_of(&mut self, terminal: TerminalNumber, size: Size) {
        let shown = Shown {
            terminal,
            room: room(size.columns, size.rows),
            since: None,
        };
        let outcome = self.ask(|request| {
            FromViewer::Show(Show {
                request,
                terminals: vec![shown],
            })
        });
        assert_eq!(outcome, Outcome::Accepted);
        self.until("the size of the terminal", |viewer| {
            viewer
                .told_of(terminal)
                .is_some_and(|told| told.size == Some(size))
        });
    }

    fn has_a_title_and_works(&mut self, terminal: TerminalNumber) {
        self.until("the title and the state", |viewer| {
            viewer
                .told_of(terminal)
                .is_some_and(|told| has_the_title(told) && works(told))
        });
    }

    fn runs_what_tells_a_title_and_waits(&mut self, terminal: TerminalNumber) {
        self.types(terminal, "tells\r");
        self.has_a_title_and_works(terminal);
    }
}

fn tells_a_title_and_a_state_and_waits_for_a_line() -> String {
    format!("@echo \x1b]2;{TITLE}\x1b\\\x1b]7501;state=working\x1b\\\r\n@set /p line=\r\n")
}

fn world_whose_wsl_is_the_command_interpreter(name: &str) -> World {
    let mut world = World::whose_path_is_one_folder(name, |folder| {
        fs::copy(command_interpreter(), folder.join("wsl.exe")).unwrap();
        let tells = tells_a_title_and_a_state_and_waits_for_a_line();
        fs::write(folder.join("tells.cmd"), tells).unwrap();
        fs::write(folder.join("enters.cmd"), "@wsl.exe -d dev\r\n").unwrap();
    });
    world.start();
    world
}

fn has_the_title(told: &Terminal) -> bool {
    let title = told.title.as_deref();
    title.is_some_and(|title| title.contains(TITLE))
}

fn works(told: &Terminal) -> bool {
    let mut records = told.records.iter();
    records.any(|record| record.status == Status::Working)
}

#[test]
fn a_terminal_is_told_with_its_distribution_while_its_program_runs_and_at_no_other_time() {
    let size = Size {
        columns: 100,
        rows: 30,
    };
    let mut world = world_whose_wsl_is_the_command_interpreter("distribution-of-a-run");
    let terminal = world.viewer().opens(&IN_DEV);
    world.end();
    world.start();
    let mut viewer = world.viewer();
    viewer.until_the_state_is(terminal, State::NotStarted);

    assert_eq!(viewer.starts_again(terminal), Outcome::Accepted);
    viewer.until_the_state_is(terminal, State::Running);
    viewer.shows_in_a_room_of(terminal, size);
    viewer.runs_what_tells_a_title_and_waits(terminal);
    viewer.types(terminal, "\rexit 3\r");
    assert_eq!(viewer.until_it_ended(terminal), End::Status(3));

    let told = viewer.told_with_the_distributions_of(terminal);
    for (told, distribution) in &told {
        let expected = (told.state == State::Running).then_some("dev");
        assert_eq!(*distribution, expected, "{told:?}");
    }
    let with_dev = || {
        let named = told.iter().filter(|(_, name)| *name == Some("dev"));
        named.map(|(told, _)| *told)
    };
    assert!(with_dev().any(|told| told.size == Some(size)));
    assert!(with_dev().any(has_the_title));
    assert!(with_dev().any(works));
}

#[test]
fn a_terminal_in_a_distribution_carries_what_a_terminal_carries_and_the_name() {
    let world = world_whose_wsl_is_the_command_interpreter("distribution-and-the-rest");
    let mut viewer = world.viewer();
    let terminal = viewer.opens(&IN_DEV);

    viewer.runs_what_tells_a_title_and_waits(terminal);

    let told = viewer.told_with_the_distributions_of(terminal);
    let (told, distribution) = *told.last().unwrap();
    assert_eq!(distribution, Some("dev"));
    assert_eq!(told.state, State::Running);
    assert_eq!(told.size, Some(room(80, 24).size));
    assert!(has_the_title(told), "{told:?}");
    assert!(works(told), "{told:?}");
}

#[test]
fn the_drawer_beside_a_terminal_in_a_distribution_is_told_without_one() {
    let world = world_whose_wsl_is_the_command_interpreter("distribution-and-a-drawer");
    let mut viewer = world.viewer();
    let agent = viewer.opens(&IN_DEV);
    let drawer = viewer.opens_the_drawer_of(agent);
    viewer.until_the_state_is(drawer, State::Running);

    let mut later = world.viewer();
    later.until_the_state_is(agent, State::Running);
    later.until_the_state_is(drawer, State::Running);

    let of_the_agent = later.told_with_the_distributions_of(agent);
    assert!(of_the_agent.iter().all(|(_, name)| *name == Some("dev")));
    assert!(later.was_told_no_distribution_of(drawer));
    assert!(viewer.was_told_no_distribution_of(drawer));
}

#[test]
fn a_viewer_of_each_version_before_is_told_of_a_plain_terminal() {
    let world = world_whose_wsl_is_the_command_interpreter("distribution-before-6");
    let mut viewer = world.viewer();
    let terminal = viewer.opens(&IN_DEV);
    let mut before = VERSIONS_BEFORE.map(|version| world.viewer_that_speaks_alone(version));
    for viewer in &mut before {
        viewer.until_the_state_is(terminal, State::Running);
    }

    viewer.runs_what_tells_a_title_and_waits(terminal);
    for viewer in &mut before {
        viewer.has_a_title_and_works(terminal);
    }
    viewer.types(terminal, "\rexit\r");

    for viewer in &mut before {
        viewer.until_it_ended(terminal);
        assert!(viewer.was_told_no_distribution_of(terminal));
    }
}

#[test]
fn a_program_of_windows_has_no_distribution_also_when_it_starts_wsl() {
    let world = world_whose_wsl_is_the_command_interpreter("distribution-of-windows");
    let interpreter = command_interpreter();
    for program in [interpreter.to_str().unwrap(), "enters.cmd"] {
        let mut viewer = world.viewer();
        let terminal = viewer.opens(&[program]);
        viewer.types(terminal, "echo inside-%OS%\r");
        viewer.until_it_has_the_line(terminal, "inside-Windows_NT");
        viewer.runs_what_tells_a_title_and_waits(terminal);
        assert!(viewer.was_told_no_distribution_of(terminal), "{program}");
    }
}
