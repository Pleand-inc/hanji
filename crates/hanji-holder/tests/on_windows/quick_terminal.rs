#![cfg(test)]

use std::fs;

use hanji_protocol::answer::{Outcome, Refusal};
use hanji_protocol::numbers::TerminalNumber;
use hanji_protocol::terminal::{End, State};
use hanji_protocol::viewer::{FromViewer, OpenQuickTerminal};

use crate::viewer::{Viewer, room};
use crate::world::World;

const HOME: &str = "USERPROFILE";
const SAYS_THAT_IT_IS_AT_HOME: &str =
    "mode con & if /i \"%CD%\"==\"%USERPROFILE%\" echo at-home-%OS%\r";
const SAYS_ITS_VARIABLES: &str =
    "echo variables=[%HANJI_AGENT_SECRET%][%HANJI_HOLDER%] & echo said-%OS%\r";
const VARIABLES_THAT_ARE_NOT_SET: &str = "variables=[%HANJI_AGENT_SECRET%][%HANJI_HOLDER%]";
pub const TITLE: &str = "a-title-that-was-typed";

impl Viewer {
    fn asks_for_the_quick_terminal(&mut self) -> Outcome {
        self.ask(|request| {
            FromViewer::OpenQuickTerminal(OpenQuickTerminal {
                request,
                room: room(80, 24),
            })
        })
    }

    fn opens_the_quick_terminal(&mut self) -> TerminalNumber {
        let outcome = self.asks_for_the_quick_terminal();
        let Outcome::AcceptedWithTerminal(terminal) = outcome else {
            panic!("no quick terminal was opened: {outcome:?}");
        };
        self.shows(terminal);
        terminal
    }

    fn opens_the_quick_terminal_that_prints(&mut self, text: &str) -> TerminalNumber {
        let quick = self.opens_the_quick_terminal();
        self.types(quick, &format!("echo {text}-%OS%\r"));
        self.until_it_has_the_line(quick, &format!("{text}-Windows_NT"));
        quick
    }

    pub fn gives_the_title(&mut self, terminal: TerminalNumber) {
        self.types(terminal, &format!("title {TITLE}\r"));
        self.until("the title", |viewer| {
            let told = viewer.told_of(terminal);
            told.and_then(|told| told.title.as_deref())
                .is_some_and(|title| title.contains(TITLE))
        });
    }
}

fn programs_that_ran_before_a_tab(world: &World) -> usize {
    world.viewer().opens(&["cmd.exe"]);
    let log = fs::read_to_string(world.folder.join(r"logs\holder.log")).unwrap();
    log.matches("\"program-started\"").count() - 1
}

fn world_with_the_home(name: &str, home: &str) -> World {
    let mut world = World::planned(name);
    world.has(HOME, world.room.at(home));
    world
}

#[test]
fn the_first_request_starts_the_shell_in_the_home_folder_in_the_room_of_the_viewer() {
    let mut world = world_with_the_home("quick-first", "home");
    fs::create_dir(world.room.at("home")).unwrap();
    world.start();
    let mut viewer = world.viewer();
    let quick = viewer.opens_the_quick_terminal();
    viewer.types(quick, SAYS_THAT_IT_IS_AT_HOME);
    viewer.until_it_has_the_line(quick, "at-home-Windows_NT");
    let printed = viewer.text(quick);
    let mut words = printed.split_whitespace();
    assert!(words.any(|word| word == "24"), "{printed}");
    assert!(words.any(|word| word == "80"), "{printed}");
    assert_eq!(viewer.tabs.as_deref(), Some([].as_slice()));
}

#[test]
fn a_home_folder_that_is_missing_refuses_the_quick_shell() {
    let mut world = world_with_the_home("quick-no-home", "no-home");
    world.start();
    let refusal = Refusal::FolderMissing {
        folder: "~/".to_owned(),
    };
    let mut viewer = world.viewer();
    assert_eq!(
        viewer.asks_for_the_quick_terminal(),
        Outcome::Refused(refusal)
    );
    assert_eq!(programs_that_ran_before_a_tab(&world), 0);
}

#[test]
fn a_later_viewer_gets_the_shell_with_its_screen_after_the_last_one_left() {
    let world = World::named("quick-later");
    let quick = world.viewer().opens_the_quick_terminal_that_prints("kept");
    let mut later = world.viewer();
    assert!(later.told_of(quick).is_none());
    assert_eq!(later.opens_the_quick_terminal(), quick);
    later.until_it_has_the_line(quick, "kept-Windows_NT");
    assert_eq!(programs_that_ran_before_a_tab(&world), 1);
}

#[test]
fn a_request_after_the_shell_ended_starts_another_on_an_empty_screen() {
    let world = World::named("quick-ended");
    let mut viewer = world.viewer();
    let quick = viewer.opens_the_quick_terminal_that_prints("before");
    viewer.types(quick, "exit 3\r");
    assert_eq!(viewer.until_it_ended(quick), End::Status(3));
    let mut later = world.viewer();
    let again = later.opens_the_quick_terminal_that_prints("anew");
    assert!(!later.text(again).contains("before"));
    let state = later.told_of(again).map(|told| told.state);
    assert_eq!(state, Some(State::Running));
    assert_eq!(programs_that_ran_before_a_tab(&world), 2);
}

#[test]
fn the_quick_shell_has_neither_variable_of_an_agent_terminal() {
    let mut world = World::planned("quick-variables");
    world.has("HANJI_AGENT_SECRET", "of-another-holder");
    world.has("HANJI_HOLDER", r"C:\another\hanji-holder.exe");
    world.start();
    let mut viewer = world.viewer();
    let quick = viewer.opens_the_quick_terminal();
    viewer.types(quick, SAYS_ITS_VARIABLES);
    viewer.until_it_has_the_line(quick, "said-Windows_NT");
    let text = viewer.text(quick);
    assert!(
        text.lines()
            .any(|line| line.trim_end() == VARIABLES_THAT_ARE_NOT_SET),
        "{text}"
    );
}

#[test]
fn the_title_and_the_end_are_told_to_the_viewer_that_asked_alone() {
    let world = World::named("quick-told");
    let mut other = world.viewer();
    let mut asker = world.viewer();
    let quick = asker.opens_the_quick_terminal();
    asker.gives_the_title(quick);
    asker.types(quick, "exit\r");
    asker.until_it_ended(quick);
    let agent = other.opens(&["cmd.exe"]);
    assert!(other.told_of(quick).is_none());
    asker.until("the tab", |viewer| viewer.told_of(agent).is_some());
    for viewer in [&asker, &other] {
        let tabs = viewer.tabs.as_deref().unwrap();
        assert_eq!(tabs.len(), 1);
        assert_eq!(tabs[0].agent, agent);
    }
}

fn is_not_there_after(name: &str, ends: impl FnOnce(&mut World)) {
    let mut world = World::named(name);
    let mut viewer = world.viewer();
    let quick = viewer.opens_the_quick_terminal();
    viewer.gives_the_title(quick);
    viewer.opens(&["cmd.exe"]);
    drop(viewer);

    ends(&mut world);
    world.start();

    let mut viewer = world.viewer();
    viewer.until("the terminal of the tab", |viewer| {
        let tabs = viewer.tabs.as_deref().unwrap();
        tabs.len() == 1 && viewer.told_of(tabs[0].agent).is_some()
    });
    let records = fs::read_to_string(world.folder.join("records.json")).unwrap();
    assert!(!records.contains(TITLE), "{records}");
    assert_eq!(programs_that_ran_before_a_tab(&world), 2);
    viewer.opens_the_quick_terminal_that_prints("anew");
    assert_eq!(programs_that_ran_before_a_tab(&world), 4);
}

#[test]
fn a_holder_that_ended_leaves_no_quick_shell_to_the_next() {
    is_not_there_after("quick-restarted", |world| {
        world.end();
    });
}

#[test]
fn a_holder_that_was_killed_leaves_no_quick_shell_to_the_next() {
    is_not_there_after("quick-holder-killed", World::kill);
}
