#![cfg(test)]

use hanji_configuration::pipe::told::{Clipboard, Modifier, Told};

use super::world_with_others::{AT_WORK, WorldWithOthers};
use crate::pressed_keys::{ENTER, command, named, with};

const QUESTION: &str = "3줄을 붙여넣을까요? 줄마다 바로 실행될 수 있어요";
const NUMBER_OF_THE_BUTTON_THAT_PASTES: u32 = 7;
const TERMINALS: [u64; 2] = [10, 20];

fn asks(others: &WorldWithOthers) -> bool {
    others.world.session.app.a_question_or_field_takes_the_keys
}

fn no_program_of_the_other_one_got_input(others: &WorldWithOthers) -> bool {
    let holder = &others.computer(AT_WORK).holder;
    TERMINALS
        .iter()
        .all(|terminal| holder.typed_into(*terminal).is_empty())
}

fn changes_to_the_other_one(others: &mut WorldWithOthers) {
    others.puts_a_screen(AT_WORK, (10, &[AT_WORK]));
    others.wait_until("the other computer", |others| others.shows(AT_WORK));
}

#[test]
fn a_key_before_the_channel_is_open_goes_to_the_shown_program_alone() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    others.world.forget();
    others.choose(AT_WORK);
    others.world.type_text("a");
    assert_eq!(others.computer(AT_WORK).count_of_the_openings, 0);
    assert_eq!(others.world.typed(10), "a");
    changes_to_the_other_one(&mut others);
    others.steps(50);
    assert!(no_program_of_the_other_one_got_input(&others));
}

#[test]
fn a_question_about_a_paste_closes_when_the_chosen_computer_is_there() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    others.choose(AT_WORK);
    others.wait_until("the tabs of the other computer", |others| {
        others.computer(AT_WORK).holder.count_of_the_attached == 1
    });
    others.world.forget();
    others.world.press_and_let_go(command("v"));
    let lines = Clipboard::Text("하나\n둘\n셋".to_owned());
    others.world.give_the_clipboard(lines);
    assert!(!others.shows(AT_WORK));
    assert!(asks(&others));
    assert!(others.world.labels().contains(&QUESTION));
    changes_to_the_other_one(&mut others);
    assert!(!asks(&others));
    assert!(!others.world.labels().contains(&QUESTION));
    let answer = with(named(ENTER), &[Modifier::Command]);
    others.world.press_and_let_go(answer);
    let button = Told::Pressed(NUMBER_OF_THE_BUTTON_THAT_PASTES);
    others.world.tell(button);
    others.steps(50);
    assert!(no_program_of_the_other_one_got_input(&others));
    for terminal in TERMINALS {
        assert_eq!(others.world.holder.typed_into(terminal), b"");
    }
}
