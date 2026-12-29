#![cfg(test)]

use std::fs;
use std::process::Command;
use std::time::Duration;

use hanji_holder::serving::socket_for_viewers_in;

use crate::agents::{
    Agent, Ran, SECRET, command_of_the_holder, run_with_an_input_that_stays_open,
    run_with_the_input,
};
use crate::in_place_of_the_holder::{InPlaceOfTheHolder, ListenerAtAnOldName, Way};
use crate::viewer::Viewer;
use crate::world::World;

const SESSION: &str = "5f1c7a52-8d0e-4b7e-9a63-2f0d4c1b6e98";
const SESSION_OF_A_START: &str = "0b9e3c11-4a7d-4f02-8c55-9d1e6a2b7f40";
const PROMPT: &str = "로그인을 고쳐 줘";
const TEXT_FROM_OUTSIDE: &str = "버튼을 왼쪽으로 옮겨 줘";
const TELLING_OF_A_PLACE: &str = r#"{"place": "shop"}"#;
const SECRET_OF_NO_TERMINAL: &str =
    "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
const LONGEST_COMMAND: Duration = Duration::from_secs(10);
const SHORTEST_WAIT_FOR_AN_ANSWER: Duration = Duration::from_secs(8);
const LETTERS_THAT_ARE_KEPT: usize = 80;
const BYTES_OF_A_LONG_PROMPT: usize = 2 * 1024 * 1024;

#[derive(Clone, Copy)]
enum Folder {
    Named,
    OfTheUser,
}

struct Stage {
    world: World,
    viewer: Viewer,
    agent: Agent,
    folder: Folder,
}

fn report_of_a_prompt() -> String {
    format!(r#"{{"session_id": "{SESSION}", "prompt": "{PROMPT}"}}"#)
}

fn for_the_folder_of(world: &World, words: &[&str]) -> Command {
    let mut command = command_of_the_holder(words);
    command.arg("--folder").arg(&world.folder);
    command
}

fn with_a_secret(mut command: Command) -> Command {
    command.env(SECRET, SECRET_OF_NO_TERMINAL);
    command
}

fn each_command_for(world: &World) -> [(Command, String); 3] {
    [
        (
            with_a_secret(for_the_folder_of(world, &["report"])),
            report_of_a_prompt(),
        ),
        (
            with_a_secret(for_the_folder_of(world, &["tell"])),
            TELLING_OF_A_PLACE.to_owned(),
        ),
        (
            for_the_folder_of(world, &["send-text", "--session", SESSION]),
            "a".to_owned(),
        ),
    ]
}

fn each_command_ran_for(world: &World) -> [Ran; 3] {
    each_command_for(world).map(|(command, input)| run_with_the_input(command, input.as_bytes()))
}

impl Stage {
    fn with(world: World, folder: Folder) -> Self {
        let mut viewer = world.viewer();
        let agent = viewer.opens_an_agent_that_reads();
        Self {
            world,
            viewer,
            agent,
            folder,
        }
    }

    fn named(name: &str) -> Self {
        Self::with(World::named(name), Folder::Named)
    }

    fn for_its_folder(&self, words: &[&str]) -> Command {
        match self.folder {
            Folder::Named => for_the_folder_of(&self.world, words),
            Folder::OfTheUser => {
                let mut command = command_of_the_holder(words);
                command.env("LOCALAPPDATA", self.world.room.path());
                command
            }
        }
    }

    fn of_the_agent(&self, words: &[&str]) -> Command {
        let mut command = self.for_its_folder(words);
        command.env(SECRET, &self.agent.secret);
        command
    }

    fn agent_runs(&self, word: &str, input: &str) -> Ran {
        run_with_the_input(self.of_the_agent(&[word]), input.as_bytes())
    }

    fn sends(&self, session: &str, text: &[u8]) -> Ran {
        let command = self.for_its_folder(&["send-text", "--session", session]);
        run_with_the_input(command, text)
    }

    fn texts(&self) -> (String, String) {
        self.viewer.texts_of_the_tab_of(self.agent.terminal)
    }

    fn reports_a_prompt_in_a_folder(&mut self) {
        let input = format!(
            r#"{{"session_id": "{SESSION}", "cwd": "C:\\work\\fix-login", "prompt": "{PROMPT}"}}"#
        );
        let ran = self.agent_runs("report", &input);
        assert!(ran.is_accepted_in_silence(), "{:?}", ran.output);
        self.viewer
            .until_its_tab_has(self.agent.terminal, (PROMPT, "fix-login"));
    }
}

#[test]
fn a_report_of_a_prompt_gives_the_tab_the_prompt_and_the_last_part_of_its_folder() {
    let mut stage = Stage::named("report");

    stage.reports_a_prompt_in_a_folder();
}

#[test]
fn a_report_from_the_home_folder_as_a_distribution_names_it_empties_the_place_text() {
    let mut world = World::planned("home-in-a-distribution");
    world.has("USERPROFILE", r"C:\Users\person");
    world.start();
    let mut stage = Stage::with(world, Folder::Named);
    stage.reports_a_prompt_in_a_folder();
    let input = format!(
        r#"{{"session_id": "{SESSION}", "cwd": "/mnt/c/Users/person", "prompt": "{PROMPT}"}}"#
    );
    let mut report = stage.of_the_agent(&["report"]);
    report.env("USERPROFILE", r"C:\Users\person");

    let ran = run_with_the_input(report, input.as_bytes());

    assert!(ran.is_accepted_in_silence(), "{:?}", ran.output);
    stage
        .viewer
        .until_its_tab_has(stage.agent.terminal, (PROMPT, ""));
}

#[test]
fn a_report_of_the_start_of_a_session_gives_the_tab_the_session_and_leaves_its_texts() {
    let mut stage = Stage::named("start-of-a-session");
    stage.reports_a_prompt_in_a_folder();
    let input = format!(
        r#"{{"session_id": "{SESSION_OF_A_START}", "cwd": "C:\\work\\shop", "hook_event_name": "SessionStart"}}"#
    );

    let ran = stage.agent_runs("report", &input);

    assert!(ran.is_accepted_in_silence(), "{:?}", ran.output);
    let sent = stage.sends(SESSION_OF_A_START, b"echo of-the-new-session");
    assert!(sent.is_accepted_in_silence(), "{:?}", sent.output);
    stage
        .viewer
        .until_it_has_the_line(stage.agent.terminal, "of-the-new-session");
    assert_eq!(stage.texts(), (PROMPT.to_owned(), "fix-login".to_owned()));
}

#[test]
fn a_telling_gives_the_tab_both_texts() {
    let mut stage = Stage::named("telling");

    let ran = stage.agent_runs("tell", r#"{"asked": "로그인 고치기", "place": "shop"}"#);

    assert!(ran.is_accepted_in_silence(), "{:?}", ran.output);
    stage
        .viewer
        .until_its_tab_has(stage.agent.terminal, ("로그인 고치기", "shop"));
}

#[test]
fn a_prompt_that_is_longer_than_a_message_is_reported_with_its_start() {
    let mut stage = Stage::named("long-prompt");
    let rest = "b".repeat(BYTES_OF_A_LONG_PROMPT - 200);
    let prompt = "a".repeat(200) + &rest;
    let input = format!(r#"{{"session_id": "{SESSION}", "prompt": "{prompt}"}}"#);
    let kept = "a".repeat(LETTERS_THAT_ARE_KEPT);

    let ran = stage.agent_runs("report", &input);

    assert_eq!(ran.status(), Some(0), "{}", ran.errors());
    let agent = stage.agent.terminal;
    stage.viewer.until("the start of the prompt", |viewer| {
        viewer.tab_of(agent).name == kept
    });
}

#[test]
fn a_text_for_a_reported_session_is_read_by_the_program_of_its_agent_terminal() {
    let mut stage = Stage::named("text");
    stage.reports_a_prompt_in_a_folder();

    let sent = stage.sends(SESSION, TEXT_FROM_OUTSIDE.as_bytes());

    assert!(sent.is_accepted_in_silence(), "{:?}", sent.output);
    let agent = stage.agent.terminal;
    let read = TEXT_FROM_OUTSIDE.replace(' ', "");
    stage.viewer.until("the text from outside", |viewer| {
        viewer.text(agent).replace([' ', '\n'], "").contains(&read)
    });
}

#[test]
fn a_text_for_a_session_that_no_tab_has_is_refused_as_unknown() {
    let stage = Stage::named("session-unknown");

    let sent = stage.sends(SESSION, b"a");

    assert!(sent.failed_with_one_line(), "{:?}", sent.output);
    assert_eq!(sent.last_word(), "session-unknown");
}

#[test]
fn a_report_and_a_telling_without_the_secret_name_the_variable_and_change_no_text() {
    let stage = Stage::named("no-secret");
    let before = stage.texts();
    for (word, input) in [
        ("report", report_of_a_prompt()),
        ("tell", TELLING_OF_A_PLACE.to_owned()),
    ] {
        let ran = run_with_the_input(stage.for_its_folder(&[word]), input.as_bytes());

        assert!(ran.failed_with_one_line(), "{:?}", ran.output);
        assert!(ran.errors().contains(SECRET), "{}", ran.errors());
    }
    assert_eq!(stage.texts(), before);
}

#[test]
fn an_input_that_a_command_does_not_take_changes_no_text_and_reaches_no_program() {
    let mut stage = Stage::named("inputs");
    let agent = stage.agent.terminal;
    let told = stage.agent_runs(
        "tell",
        r#"{"asked": "로그인 고치기", "place": "fix-login"}"#,
    );
    let started = stage.agent_runs("report", &format!(r#"{{"session_id": "{SESSION}"}}"#));
    assert!(told.is_accepted_in_silence(), "{:?}", told.output);
    assert!(started.is_accepted_in_silence(), "{:?}", started.output);
    stage
        .viewer
        .until_its_tab_has(agent, ("로그인 고치기", "fix-login"));
    let before = stage.texts();

    let report = stage.agent_runs("report", "로그인");
    let telling = stage.agent_runs("tell", r#"{"asked": 3}"#);
    let not_a_text = stage.sends(SESSION, &[0x61, 0xFF, 0x62]);
    let without_a_session = run_with_the_input(stage.for_its_folder(&["send-text"]), b"a");

    for ran in [&report, &telling, &not_a_text, &without_a_session] {
        assert!(ran.failed_with_one_line(), "{:?}", ran.output);
    }
    assert_eq!(not_a_text.last_word(), "text-not-read");
    let said = without_a_session.errors();
    assert!(said.contains("--session"), "{said}");
    let next = stage.sends(SESSION, b"echo the-next-text");
    assert!(next.is_accepted_in_silence(), "{:?}", next.output);
    stage.viewer.until_it_has_the_line(agent, "the-next-text");
    assert_eq!(stage.texts(), before);
    let screen = stage.viewer.text(agent);
    assert!(!screen.contains("is not recognized"), "{screen}");
}

#[test]
fn a_text_whose_input_does_not_end_is_not_read_and_the_command_ends_in_time() {
    let world = World::named("open-input");
    let command = for_the_folder_of(&world, &["send-text", "--session", SESSION]);

    let ran = run_with_an_input_that_stays_open(command, b"a");

    assert!(ran.failed_with_one_line(), "{:?}", ran.output);
    assert_eq!(ran.last_word(), "text-not-read");
    assert!(ran.took < LONGEST_COMMAND, "{:?}", ran.took);
}

#[test]
fn each_command_ends_in_time_when_the_pipe_takes_it_and_answers_nothing() {
    let world = World::planned("silent");
    let in_place = InPlaceOfTheHolder::of(&world.folder, Way::AnswersNothing);

    let [report, telling, text] = each_command_ran_for(&world);

    for ran in [&report, &telling, &text] {
        assert_eq!(ran.status(), Some(1), "{:?}", ran.output);
        assert!(ran.took < LONGEST_COMMAND, "{:?}", ran.took);
    }
    assert_eq!(text.last_word(), "holder-not-reached");
    let callers = in_place.callers_it_took();
    assert!(callers >= 3, "{callers}");
}

#[test]
fn a_text_that_a_holder_takes_up_and_does_not_answer_is_told_as_one_without_an_answer() {
    let world = World::planned("greets");
    let way = Way::AnswersTheFirstMessageAlone;
    let in_place = InPlaceOfTheHolder::of(&world.folder, way);
    let command = for_the_folder_of(&world, &["send-text", "--session", SESSION]);

    let ran = run_with_the_input(command, b"a");

    assert!(ran.failed_with_one_line(), "{:?}", ran.output);
    assert_eq!(ran.last_word(), "answer-missing");
    assert!(ran.took >= SHORTEST_WAIT_FOR_AN_ANSWER, "{:?}", ran.took);
    assert!(ran.took < LONGEST_COMMAND, "{:?}", ran.took);
    assert_eq!(in_place.callers_it_took(), 1);
}

#[test]
fn a_text_for_a_holder_of_an_old_version_is_told_with_the_reason_of_the_closing() {
    let world = World::planned("old-version");
    let way = Way::SpeaksAnOldVersionAlone;
    let in_place = InPlaceOfTheHolder::of(&world.folder, way);
    let command = for_the_folder_of(&world, &["send-text", "--session", SESSION]);

    let ran = run_with_the_input(command, b"a");

    assert!(ran.failed_with_one_line(), "{:?}", ran.output);
    assert_eq!(ran.last_word(), "version-not-common");
    assert_eq!(in_place.callers_it_took(), 1);
}

fn the_three_commands_reach_the_holder_of(mut stage: Stage) {
    let report = stage.agent_runs("report", &report_of_a_prompt());
    let telling = stage.agent_runs("tell", TELLING_OF_A_PLACE);
    let text = stage.sends(SESSION, b"a");

    for ran in [&report, &telling, &text] {
        assert!(ran.is_accepted_in_silence(), "{:?}", ran.output);
    }
    let agent = stage.agent.terminal;
    stage.viewer.until_its_tab_has(agent, (PROMPT, "shop"));
    stage.viewer.until("a prompt that read the text", |viewer| {
        let lines = viewer.lines(agent);
        lines.iter().any(|line| line.ends_with(">a"))
    });
}

#[test]
fn the_three_commands_reach_the_holder_of_the_folder_that_they_name() {
    the_three_commands_reach_the_holder_of(Stage::named("commands-for-a-folder"));
}

#[test]
fn the_three_commands_reach_the_holder_of_the_folder_of_the_user_without_a_folder() {
    let world = World::in_the_folder_of_the_user("folder-of-the-user");
    the_three_commands_reach_the_holder_of(Stage::with(world, Folder::OfTheUser));
}

fn each_command_fails_without_a_holder_in(world: &World) {
    let [report, telling, text] = each_command_ran_for(world);

    for ran in [&report, &telling, &text] {
        assert!(ran.failed_with_one_line(), "{:?}", ran.output);
        assert!(ran.took < LONGEST_COMMAND, "{:?}", ran.took);
    }
    assert_eq!(text.last_word(), "holder-not-reached");
}

#[test]
fn each_command_fails_for_a_folder_that_names_no_pipe() {
    each_command_fails_without_a_holder_in(&World::planned("no-pipe"));
}

#[test]
fn each_command_fails_for_a_folder_whose_holder_has_ended() {
    let mut world = World::named("ended-holder");
    world.kill();

    each_command_fails_without_a_holder_in(&world);
}

#[test]
fn a_process_that_listens_at_the_name_of_an_ended_holder_gets_no_byte_of_a_command() {
    let mut world = World::named("commands-at-an-old-name");
    let name = world.name_of_the_pipe();
    let ended_holder = world.number_of_the_holder();
    world.kill();
    let named = format!("{name}\n{ended_holder}\n");
    fs::write(socket_for_viewers_in(&world.folder), named).unwrap();
    let of_another = ListenerAtAnOldName::listening_at(&name);

    let ran = each_command_ran_for(&world);

    for ran in &ran {
        assert_eq!(ran.status(), Some(1), "{:?}", ran.output);
        assert!(ran.took < LONGEST_COMMAND, "{:?}", ran.took);
    }
    let sent = of_another.bytes_of_each_caller();
    assert!(sent.len() >= ran.len(), "{sent:?}");
    assert!(sent.iter().all(Vec::is_empty), "{sent:?}");
}
