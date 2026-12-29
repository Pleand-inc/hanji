#![cfg(test)]

use hanji_app::without_a_holder::NUMBER_OF_THE_REASON;
use hanji_protocol::answer::{Outcome, Refusal};
use hanji_protocol::closing::{Reason, SpokenByTheHolder};
use hanji_protocol::numbers::TerminalNumber;
use hanji_protocol::versions::Versions;

use super::opened::{
    SHELL, hidden, hide, holder_that_starts_the_shell, not_attached, requests, show,
};
use crate::attaching::{
    MILLISECONDS_OF_A_TRY, NOT_STARTED, NUMBER_OF_THE_BUTTON_THAT_TRIES_AGAIN, VERSION_NOT_COMMON,
};
use crate::holder_of_a_test::{HolderOfATest, NEWER_THAN_THE_APP};
use crate::installing::SWITCHED_OFF;
use crate::world::World;

const TRY_AGAIN: &str = "다시 시도";
const NO_TERMINAL: &str = "새 터미널을 만들지 못했어요. 쓰지 않는 터미널을 닫고 다시 시도해 주세요";
const HOLDER_OF_BEFORE: &str =
    "이전 버전의 터미널이 아직 돌고 있어요. hanji를 종료하고 다시 열어 주세요";
const FILE_MISSING: &str = "앱에 필요한 파일이 없어요. hanji를 다시 설치해 주세요";
const TOO_MANY_VIEWERS: &str = "한 번에 16곳에서 볼 수 있어요. 다른 창을 닫고 다시 시도해 주세요";
const MILLISECONDS_UNTIL_THE_ELEMENTS_ARE_TOLD: u64 = 1_000;

fn is_the_reason(world: &World, text: &str) -> bool {
    world.last_elements() == [text, TRY_AGAIN]
}

pub fn assert_shows_the_reason(world: &World, text: &str) {
    assert!(is_the_reason(world, text), "{:?}", world.last_elements());
    assert_eq!(world.notice(), None);
}

fn assert_shows_the_shell(world: &mut World) {
    world.show(SHELL, &["$"]);
    world.wait(MILLISECONDS_UNTIL_THE_ELEMENTS_ARE_TOLD);

    assert!(!world.last_elements().iter().any(|label| label == TRY_AGAIN));
    assert_eq!(world.rows_shown(0)[0], "$");
}

pub fn reasons_that_turn_away() -> [(Reason, &'static str); 2] {
    let version_not_common = Reason::VersionNotCommon(SpokenByTheHolder {
        versions: Versions {
            lowest: 7,
            highest: 9,
        },
        version_of_the_holder: "9.0.0".to_owned(),
    });
    [
        (version_not_common, VERSION_NOT_COMMON),
        (Reason::TooManyViewers, TOO_MANY_VIEWERS),
    ]
}

fn refused_with(refusal: Refusal) -> World {
    let mut world = hidden(HolderOfATest::with(Vec::new()), "");
    show(&mut world);
    let request = requests(&world)[0];
    world.holder.answer(request, Outcome::Refused(refusal));
    world.settle();
    world.wait(MILLISECONDS_UNTIL_THE_ELEMENTS_ARE_TOLD);
    world
}

fn refusals() -> [(Refusal, &'static str); 6] {
    [
        (Refusal::NoTerminal, NO_TERMINAL),
        (
            Refusal::NoMemory,
            "메모리가 모자라서 시작하지 못했어요. 쓰지 않는 앱을 닫고 다시 시도해 주세요",
        ),
        (
            Refusal::ShellNotStarted,
            "셸을 시작하지 못했어요. 사용자 계정의 로그인 셸을 확인해 주세요",
        ),
        (
            Refusal::StartTimedOut,
            "10초 안에 시작하지 못했어요. 셸의 시작 파일을 확인해 주세요",
        ),
        (
            Refusal::FolderMissing {
                folder: "/Users/person".to_owned(),
            },
            "홈 폴더를 열 수 없어요. 폴더가 있는지 확인하고 다시 시도해 주세요",
        ),
        (Refusal::SizeRefused, NOT_STARTED),
    ]
}

#[test]
fn each_refusal_of_the_start_is_told_in_the_place_of_the_terminal() {
    for (refusal, text) in refusals() {
        assert_shows_the_reason(&refused_with(refusal), text);
    }
}

#[test]
fn the_button_asks_for_the_shell_again() {
    let mut world = refused_with(Refusal::NoTerminal);
    world.holder.quick_shell = Some(TerminalNumber(SHELL));

    world.press_an_element(NUMBER_OF_THE_BUTTON_THAT_TRIES_AGAIN);

    assert_eq!(requests(&world).len(), 2);
    assert_shows_the_shell(&mut world);
}

#[test]
fn the_next_showing_asks_for_the_shell_again() {
    let mut world = refused_with(Refusal::NoTerminal);
    world.holder.quick_shell = Some(TerminalNumber(SHELL));

    hide(&mut world);
    assert_eq!(requests(&world).len(), 1);
    show(&mut world);

    assert_shows_the_shell(&mut world);
}

#[test]
fn a_holder_that_turns_the_quick_terminal_away_gives_its_reason() {
    for (reason, text) in reasons_that_turn_away() {
        let mut holder = holder_that_starts_the_shell();
        holder.turns_away_with = Some(reason);
        let mut world = hidden(holder, "");
        show(&mut world);
        assert_shows_the_reason(&world, text);

        world.holder.turns_away_with = None;
        world.press_an_element(NUMBER_OF_THE_BUTTON_THAT_TRIES_AGAIN);

        assert_shows_the_shell(&mut world);
    }
}

#[test]
fn a_holder_that_does_not_come_up_gives_its_reason() {
    for (program, text) in [(None, FILE_MISSING), (Some("hanji-holder"), NOT_STARTED)] {
        let mut world = not_attached(holder_that_starts_the_shell(), "");
        if let Some(name) = program {
            world.put_the_program(name);
        }
        show(&mut world);
        world.wait(MILLISECONDS_OF_A_TRY);
        world.wait(1_000);

        assert_shows_the_reason(&world, text);
    }
}

#[test]
fn a_holder_that_is_switched_off_gives_its_reason() {
    let mut world = not_attached(holder_that_starts_the_shell(), "");
    world.use_the_launchctl("exit 119");
    show(&mut world);
    world.wait_for_another_program(|world| is_the_reason(world, SWITCHED_OFF));

    assert_shows_the_reason(&world, SWITCHED_OFF);
}

#[test]
fn the_try_to_reach_the_holder_leaves_the_terminal_empty() {
    let mut world = not_attached(holder_that_starts_the_shell(), "");
    world.put_the_program("hanji-holder");
    world.holder.answers_a_first_message = false;
    world.begin_the_holder();
    show(&mut world);

    let numbers: Vec<u32> = world.elements().iter().map(|held| held.number).collect();
    assert!(!numbers.contains(&NUMBER_OF_THE_REASON));
    assert_eq!(world.notice(), None);
}

#[test]
fn a_holder_that_does_not_know_the_quick_shell_is_not_asked_for_it() {
    for highest in [2, 3, 4] {
        let mut holder = holder_that_starts_the_shell();
        holder.spoken = Versions { lowest: 2, highest };
        let mut world = hidden(holder, "");
        show(&mut world);
        assert_shows_the_reason(&world, HOLDER_OF_BEFORE);

        world.press_an_element(NUMBER_OF_THE_BUTTON_THAT_TRIES_AGAIN);

        assert_shows_the_reason(&world, HOLDER_OF_BEFORE);
        assert_eq!(requests(&world), []);
    }
}

#[test]
fn a_newer_holder_that_goes_on_gives_no_notice() {
    let mut holder = holder_that_starts_the_shell();
    NEWER_THAN_THE_APP.clone_into(&mut holder.version);
    let mut world = hidden(holder, "");
    show(&mut world);

    assert_eq!(world.notice(), None);
    assert_shows_the_shell(&mut world);
}
