#![cfg(test)]

use hanji_configuration::view::Condition;
use hanji_protocol::answer::Refusal;
use hanji_protocol::numbers::TerminalNumber;
use hanji_protocol::tabs::TabChange;
use hanji_protocol::terminal::{End, State};
use hanji_protocol::viewer::FromViewer;

use crate::holder_of_a_test::HolderOfATest;
use crate::pressed_keys::{ENTER, ESCAPE, command, named};
use crate::settings::shown::{press_the_key_of_the_settings, started_with};
use crate::world::{World, tabs};

const WORK: &str = "~/work";
const NEW_TABS_OPEN_IN_WORK: &str = r#"(set-options! :new-tab-folder "~/work")"#;
const ENDED: &str = "에이전트가 끝났어요. Enter를 누르면 다시 시작해요";
const AGENT_OF_BEFORE: &str =
    "이전 에이전트가 아직 끝나지 않아서 시작하지 못했어요. 잠시 뒤에 Enter를 눌러 주세요";

struct OutsideTheTab {
    refusal: Refusal,
    notice: &'static str,
    in_place_of_the_terminal: &'static str,
}

fn reasons_outside_the_tab() -> [OutsideTheTab; 4] {
    [
        OutsideTheTab {
            refusal: Refusal::NoTerminal,
            notice: "새 터미널을 만들지 못했어요. 쓰지 않는 터미널을 닫고 다시 시도해 주세요",
            in_place_of_the_terminal: "새 터미널을 만들지 못했어요. 쓰지 않는 터미널을 닫고 Enter를 눌러 주세요",
        },
        OutsideTheTab {
            refusal: Refusal::NoMemory,
            notice: "메모리가 모자라서 시작하지 못했어요. 쓰지 않는 앱을 닫고 다시 시도해 주세요",
            in_place_of_the_terminal: "메모리가 모자라서 시작하지 못했어요. 쓰지 않는 앱을 닫고 Enter를 눌러 주세요",
        },
        OutsideTheTab {
            refusal: Refusal::ShellNotStarted,
            notice: "셸을 시작하지 못했어요. 사용자 계정의 로그인 셸을 확인해 주세요",
            in_place_of_the_terminal: "셸을 시작하지 못했어요. 사용자 계정의 로그인 셸을 확인한 뒤 Enter를 눌러 주세요",
        },
        OutsideTheTab {
            refusal: Refusal::StartTimedOut,
            notice: "10초 안에 시작하지 못했어요. 셸의 시작 파일을 확인해 주세요",
            in_place_of_the_terminal: "10초 안에 시작하지 못했어요. 셸의 시작 파일을 확인한 뒤 Enter를 눌러 주세요",
        },
    ]
}

fn work_is_missing() -> Refusal {
    Refusal::FolderMissing {
        folder: WORK.to_owned(),
    }
}

fn claude_is_missing() -> Refusal {
    Refusal::CommandMissing {
        program: "claude".to_owned(),
    }
}

fn refusals_with(for_the_folder: &'static str) -> Vec<(Refusal, &'static str)> {
    let of_the_folder = (work_is_missing(), for_the_folder);
    let outside = reasons_outside_the_tab();
    [of_the_folder]
        .into_iter()
        .chain(outside.map(|reason| (reason.refusal, reason.notice)))
        .collect()
}

pub fn folders_of_the_openings(world: &World) -> Vec<&str> {
    world
        .holder
        .heard
        .iter()
        .filter_map(|message| {
            if let FromViewer::ChangeTabs(asked) = message
                && let TabChange::Open(opening) = &asked.change
            {
                Some(opening.folder.as_str())
            } else {
                None
            }
        })
        .collect()
}

fn started(world: &World) -> Vec<TerminalNumber> {
    world
        .holder
        .heard
        .iter()
        .filter_map(|message| {
            if let FromViewer::Start(start) = message {
                Some(start.terminal)
            } else {
                None
            }
        })
        .collect()
}

fn the_start_fails(world: &mut World, before: State, refusal: Refusal) {
    for state in [State::Starting, before] {
        world.holder.set_the_state_of(10, state);
    }
    world.holder.refuse_the_last(refusal);
    world.settle();
}

const CLAUDE_IS_MISSING: &str =
    "명령을 찾지 못했어요: claude. 설치하거나 설정 파일에서 새 탭의 명령을 바꿔 주세요";
const NO_TAB: &str = "열린 탭이 없어요";
const A_MINUTE: u64 = 60_000;

fn condition_of_the_tab(world: &World) -> Condition {
    world.session.view().tabs[0].condition
}

#[test]
fn an_opening_that_fails_is_told_with_the_text_of_its_reason() {
    let of_the_folder = "폴더를 열 수 없어요: ~/work. 설정에서 새 탭의 폴더를 바꿔 주세요";
    for (refusal, text) in refusals_with(of_the_folder) {
        let mut world = World::of(tabs(1));
        world.take_the_chosen_folder_away();
        world.write_the_configuration_of_the_user(NEW_TABS_OPEN_IN_WORK);
        world.start_the_app_again();
        world.forget();
        world.press_and_let_go(command("t"));
        assert_eq!(folders_of_the_openings(&world), [WORK]);
        world.holder.refuse_the_last(refusal);
        world.settle();
        assert_eq!(world.notice(), Some(text));
        assert_eq!(world.shown_tab(), Some(1));
    }
}

#[test]
fn a_first_tab_that_cannot_be_opened_is_told_over_the_button_for_a_new_one() {
    let mut world = World::of(Vec::new());
    world.holder.refuse_the_last(claude_is_missing());
    world.settle();
    world.wait(A_MINUTE);
    assert_eq!(world.notice(), None);
    for label in [CLAUDE_IS_MISSING, "새 탭"] {
        assert!(world.labels().contains(&label), "{label}");
    }
    assert!(!world.labels().contains(&NO_TAB));
    assert_eq!(folders_of_the_openings(&world).len(), 1);
}

#[test]
fn a_window_without_a_tab_tells_the_reason_of_the_latest_opening_alone() {
    let mut world = World::of(Vec::new());
    world.holder.refuse_the_last(claude_is_missing());
    world.settle();
    world.press_and_let_go(command("t"));
    world.holder.refuse_the_last(Refusal::NoMemory);
    world.settle();
    let text = "메모리가 모자라서 시작하지 못했어요. 쓰지 않는 앱을 닫고 다시 시도해 주세요";
    assert!(world.labels().contains(&text));
    assert!(!world.labels().contains(&CLAUDE_IS_MISSING));
    assert_eq!(world.notice(), None);
}

#[test]
fn the_reason_is_told_in_a_notice_too_while_the_settings_cover_its_place() {
    let mut world = started_with(Vec::new(), &[]);
    press_the_key_of_the_settings(&mut world);
    world.press_and_let_go(command("t"));
    world.holder.refuse_the_last(claude_is_missing());
    world.settle();
    assert_eq!(world.notice(), Some(CLAUDE_IS_MISSING));
    world.press_and_let_go(named(ESCAPE));
    assert!(world.labels().contains(&CLAUDE_IS_MISSING));
}

#[test]
fn the_reason_is_gone_after_a_tab_was_shown() {
    let mut world = World::of(Vec::new());
    world.holder.refuse_the_last(claude_is_missing());
    world.settle();
    world.tell_the_tabs(tabs(1));
    assert!(!world.labels().contains(&CLAUDE_IS_MISSING));
    world.tell_the_tabs(Vec::new());
    assert!(world.labels().contains(&NO_TAB));
    assert!(!world.labels().contains(&CLAUDE_IS_MISSING));
}

#[test]
fn an_opening_that_was_refused_beside_a_shown_tab_is_not_told_after_the_tab_closed() {
    let mut world = World::of(tabs(1));
    world.press_and_let_go(command("t"));
    world.holder.refuse_the_last(claude_is_missing());
    world.settle();
    assert_eq!(world.notice(), Some(CLAUDE_IS_MISSING));
    world.tell_the_tabs(Vec::new());
    assert!(world.labels().contains(&NO_TAB));
}

#[test]
fn a_drawer_that_cannot_be_opened_is_told_and_leaves_the_keys_with_the_agent() {
    let of_the_folder = "서랍을 열지 못했어요. 폴더를 열 수 없어요: ~/work";
    for (refusal, text) in refusals_with(of_the_folder) {
        let mut world = World::of(tabs(1));
        world.forget();
        world.press_and_let_go(command("j"));
        world.holder.refuse_the_last(refusal);
        world.settle();
        assert_eq!(world.notice(), Some(text));
        assert_eq!(world.session.app.scene.terminals.len(), 1);
        world.type_text("a");
        assert_eq!(world.typed(10), "a");
    }
}

#[test]
fn an_ended_tab_whose_command_is_gone_says_so_and_stays_ended() {
    let ended = State::Ended(End::Status(0));
    let mut world = World::of(tabs(1));
    world.holder.set_the_state_of(10, ended);
    world.settle();
    world.forget();
    world.press_and_let_go(named(ENTER));
    assert_eq!(started(&world), [TerminalNumber(10)]);
    the_start_fails(&mut world, ended, claude_is_missing());
    let why = "명령을 찾지 못했어요: claude. 설치한 뒤 Enter를 눌러 주세요";
    assert!(world.labels().contains(&why));
    assert!(!world.labels().contains(&ENDED));
    assert_eq!(condition_of_the_tab(&world), Condition::Ended);
}

#[test]
fn a_tab_whose_agent_of_before_has_not_ended_says_so_until_enter_starts_it() {
    let mut holder = HolderOfATest::with(tabs(1));
    holder.set_the_state_of(10, State::NotStarted);
    let mut world = World::with(holder, "");
    world.holder.refuse_the_last(Refusal::AlreadyRunning);
    world.wait(60_000);
    assert!(world.labels().contains(&AGENT_OF_BEFORE));
    assert_eq!(condition_of_the_tab(&world), Condition::Off);
    assert_eq!(started(&world), [TerminalNumber(10)]);
    world.press_and_let_go(named(ENTER));
    assert_eq!(started(&world), [TerminalNumber(10); 2]);
    world.holder.set_the_state_of(10, State::Running);
    world.holder.accept_the_last();
    world.settle();
    assert!(!world.labels().contains(&AGENT_OF_BEFORE));
    assert_eq!(condition_of_the_tab(&world), Condition::Running);
}

#[test]
fn an_enter_after_another_viewer_started_the_agent_leaves_the_running_tab_as_it_is() {
    let mut world = World::of(tabs(1));
    world
        .holder
        .set_the_state_of(10, State::Ended(End::Status(0)));
    world.settle();
    world.press_and_let_go(named(ENTER));
    world.holder.set_the_state_of(10, State::Running);
    world.holder.refuse_the_last(Refusal::AlreadyRunning);
    world.settle();
    assert!(!world.labels().contains(&AGENT_OF_BEFORE));
}

#[test]
fn a_tab_that_is_off_says_why_its_agent_did_not_start_and_stays_off() {
    for reason in reasons_outside_the_tab() {
        let mut holder = HolderOfATest::with(tabs(1));
        holder.set_the_state_of(10, State::NotStarted);
        let mut world = World::with(holder, "");
        the_start_fails(&mut world, State::NotStarted, reason.refusal);
        let why = reason.in_place_of_the_terminal;
        assert!(world.labels().contains(&why), "{why}");
        assert_eq!(world.notice(), None);
        assert_eq!(condition_of_the_tab(&world), Condition::Off);
        assert_eq!(started(&world), [TerminalNumber(10)]);
    }
}
