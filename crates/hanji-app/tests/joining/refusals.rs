#![cfg(test)]

use hanji_configuration::pipe::told::Clipboard;
use hanji_protocol::answer::{InputRefusal, InputRefused, Records, SizeRefusal, SizeRefused};
use hanji_protocol::holder::FromHolder;
use hanji_protocol::numbers::TerminalNumber;
use hanji_protocol::terminal::{End, State};
use hanji_protocol::viewer::FromViewer;

use crate::holder_of_a_test::HolderOfATest;
use crate::pressed_keys::{ENTER, command, named};
use crate::world::{World, tab, tabs, with_a_drawer};

const INPUT_FULL: &str =
    "프로그램이 입력을 받지 않아서 보내지 못했어요. 잠시 뒤에 다시 시도해 주세요";
const NOT_SAVED: &str = "탭을 저장하지 못하고 있어요. 디스크의 남은 공간을 확인해 주세요";

fn refuse(world: &mut World, refusal: InputRefusal) {
    world.holder.tell(&FromHolder::InputRefused(InputRefused {
        terminal: TerminalNumber(10),
        refusal,
    }));
    world.settle();
}

fn with_a_refused_paste(mut world: World) -> World {
    world.press_and_let_go(command("v"));
    world.give_the_clipboard(Clipboard::Text("long".to_owned()));
    refuse(&mut world, InputRefusal::InputFull);
    world.forget();
    world
}

fn refusals_named(world: &World) -> Vec<u64> {
    world
        .holder
        .heard
        .iter()
        .filter_map(|message| {
            if let FromViewer::Input(input) = message {
                Some(input.known_refusals_with_input_full)
            } else {
                None
            }
        })
        .collect()
}

#[test]
fn an_input_after_a_refused_one_is_dropped_while_the_notice_is_shown() {
    let mut world = with_a_refused_paste(World::of(tabs(1)));
    world.wait(2_000);
    world.press_and_let_go(named(ENTER));
    assert_eq!(world.notice(), Some(INPUT_FULL));
    world.wait(3_999);
    assert_eq!(world.notice(), Some(INPUT_FULL));
    assert_eq!(world.typed(10), "");
    world.wait(1);
    assert_eq!(world.notice(), None);
    world.type_text("a");
    assert_eq!(refusals_named(&world), [1]);
    assert_eq!(world.typed(10), "a");
}

#[test]
fn an_input_after_the_notice_was_clicked_away_is_sent() {
    let mut world = with_a_refused_paste(World::of(tabs(1)));
    world.click_the_notice();
    assert_eq!(world.notice(), None);
    world.type_text("a");
    assert_eq!(world.typed(10), "a");
}

#[test]
fn another_terminal_gets_its_input_meanwhile() {
    let mut world = with_a_refused_paste(World::of(vec![with_a_drawer(tab(1))]));
    let in_the_drawer = world.in_the_drawer(1, 1);
    world.click(1, (in_the_drawer, &[]));
    world.type_text("a");
    assert_eq!(world.typed(11), "a");
    assert_eq!(world.notice(), Some(INPUT_FULL));
}

#[test]
fn a_text_of_a_command_that_is_refused_afterwards_was_accepted_and_is_told() {
    let command_of_the_key = r#"
      (define-command 'send-twice
        (lambda ()
          (when (eq? #t (send-text 1 :agent "ls"))
            (send-text 1 :agent " -a"))))
      (bind-key "cmd+9" 'send-twice)"#;
    let mut world = World::with(HolderOfATest::with(tabs(1)), command_of_the_key);
    world.forget();
    world.press_and_let_go(command("9"));
    assert_eq!(world.typed(10), "ls -a");
    assert_eq!(world.notice(), None);
    refuse(&mut world, InputRefusal::InputFull);
    assert_eq!(world.notice(), Some(INPUT_FULL));
}

#[test]
fn a_refusal_because_the_program_ended_is_not_told() {
    let mut world = World::of(tabs(1));
    world.forget();
    world.type_text("a");
    let ended = State::Ended(End::Status(0));
    world.holder.set_the_state_of(10, ended);
    refuse(&mut world, InputRefusal::NotRunning);
    assert_eq!(world.notice(), None);
    world.forget();
    world.holder.set_the_state_of(10, State::Running);
    world.settle();
    assert_eq!(world.typed(10), "");
}

#[test]
fn a_refused_size_is_not_told() {
    let mut world = World::of(tabs(1));
    world.show(10, &["text"]);
    world.change_the_window(|window| window.size.width += 100.0);
    world.holder.tell(&FromHolder::SizeRefused(SizeRefused {
        terminal: TerminalNumber(10),
        refusal: SizeRefusal::SizeRefused,
    }));
    world.settle();
    assert_eq!(world.notice(), None);
    assert_eq!(world.rows_shown(0)[0], "text");
}

#[test]
fn tabs_that_are_not_saved_are_told_until_they_are() {
    let mut world = World::of(tabs(1));
    world.holder.tell(&FromHolder::Records(Records::NotSaved));
    world.settle();
    world.wait(30_000);
    assert_eq!(world.notice(), Some(NOT_SAVED));
    world.holder.tell(&FromHolder::Records(Records::Saved));
    world.settle();
    assert_eq!(world.notice(), None);
}

#[test]
fn a_file_that_was_set_aside_is_named() {
    let mut world = World::of(tabs(1));
    let file = "tabs.broken-1".to_owned();
    world
        .holder
        .tell(&FromHolder::Records(Records::SetAside { file }));
    world.settle();
    let text = "저장된 탭을 읽지 못했어요. 파일은 tabs.broken-1로 남겨 두었어요";
    assert_eq!(world.notice(), Some(text));
}

#[test]
fn a_click_on_a_notice_gives_the_focus_and_the_program_nothing() {
    let mut world = World::of(vec![with_a_drawer(tab(1))]);
    world.holder.tell(&FromHolder::Records(Records::NotSaved));
    world.settle();
    world.forget();
    world.click_the_notice();
    assert_eq!(world.notice(), None);
    assert!(world.session.app.scene.terminals[0].is_focused);
    assert_eq!(world.typed(11), "");
}

#[test]
fn a_notice_leaves_the_keys_and_the_rooms_as_they_are() {
    let mut world = World::of(tabs(1));
    world.forget();
    world.holder.tell(&FromHolder::Records(Records::NotSaved));
    world.settle();
    world.type_text("a");
    let is_a_size = |message: &FromViewer| matches!(message, FromViewer::Size(_));
    assert!(!world.holder.heard.iter().any(is_a_size));
    assert_eq!(world.typed(10), "a");
}
