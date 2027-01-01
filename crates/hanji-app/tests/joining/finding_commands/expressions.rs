#![cfg(test)]

use hanji_configuration::pipe::told::Told;
use hanji_protocol::tabs::TabChange;

use super::palette::{
    COUNT_OF_THE_DEFAULT_COMMANDS, NEW_TAB, NOTHING_IS_FOUND, answer, chosen, every_command,
    is_open, opened_over, opened_with, opened_with_the_init, runs, stands_at, text_of_the_field,
    write,
};
use crate::names::field;
use crate::pressed_keys::{BACKSPACE, DOWN, ENTER, ESCAPE, command, named, released, repeated};
use crate::settings::shown::{are_open, started_with};
use crate::typing::{NO_CHANGE, changes};
use crate::world::{World, tab, tabs};

const ENTER_OF_THE_KEYPAD: u16 = 0x4C;
const COUNT_OF_THE_TABS: &str = "(length (get (view) :tabs))";
const OPENS: &str = "(open-tab)";
const PLACE_OF_THE_PALETTE: (f32, f32) = (120.0, 72.0);
const FIELD_ALONE: (f32, f32) = (560.0, 48.0);
const IN_THE_PALETTE_OF_A_COMMAND: &str = "(define-command 'slow
    (lambda () (begin (open-command-palette) (close-tab 1))))
  (bind-key \"cmd+e\" 'slow)";

fn count_of_the_opened(world: &World) -> usize {
    let changes = changes(world).into_iter();
    changes
        .filter(|change| matches!(change, TabChange::Open(_)))
        .count()
}

fn opens_the_tab(world: &mut World, number: u64) {
    world.holder.take_the_tabs(tabs(number));
    world.holder.accept_the_last_with(number);
    world.settle();
}

fn presses_return(world: &mut World) {
    world.press_and_let_go(named(ENTER));
}

#[test]
fn a_parenthesis_leaves_the_field_alone_and_its_end_brings_every_command_back() {
    let mut world = opened_over(tabs(1));

    write(&mut world, "(");

    assert_eq!(answer(&world), [""; 0]);
    assert!(stands_at(&world, PLACE_OF_THE_PALETTE, FIELD_ALONE));
    assert!(field(&world).unwrap().look.is_in_the_font_of_the_terminal);
    world.press_and_let_go(named(BACKSPACE));
    assert!(!field(&world).unwrap().look.is_in_the_font_of_the_terminal);
    assert_eq!(chosen(&world), Some(NEW_TAB));
    let commands = every_command(&mut world);
    assert_eq!(commands.len(), COUNT_OF_THE_DEFAULT_COMMANDS);
}

#[test]
fn spaces_may_stand_before_the_parenthesis_and_letters_may_not() {
    for (text, wanted) in [("  (view)", &[][..]), ("탭 (", &[NOTHING_IS_FOUND])] {
        let mut world = opened_over(tabs(1));

        write(&mut world, text);

        assert_eq!(answer(&world), wanted, "{text}");
    }
}

#[test]
fn an_arrow_does_nothing_at_an_expression() {
    let mut world = opened_over(tabs(1));
    write(&mut world, "(view)");

    world.press_and_let_go(named(DOWN));

    assert_eq!(text_of_the_field(&world), "(view)");
    assert_eq!(answer(&world), [""; 0]);
    assert_eq!(world.typed(10), "");
}

#[test]
fn return_runs_the_expression_and_leaves_the_palette_with_its_text() {
    for code in [ENTER, ENTER_OF_THE_KEYPAD] {
        let mut world = opened_over(tabs(3));
        write(&mut world, COUNT_OF_THE_TABS);

        world.press_and_let_go(named(code));

        assert_eq!(answer(&world), ["3"]);
        let field = field(&world).unwrap();
        assert_eq!((&*field.before, &*field.after), (COUNT_OF_THE_TABS, ""));
        assert_eq!(world.typed(10), "");
    }
}

#[test]
fn a_further_return_runs_it_again() {
    let mut world = opened_over(tabs(3));
    runs(&mut world, COUNT_OF_THE_TABS);

    world.tell_the_tabs(tabs(4));
    presses_return(&mut world);

    assert_eq!(answer(&world), ["4"]);
}

#[test]
fn a_return_that_ends_a_composition_runs_the_text_that_it_ended() {
    let mut world = opened_over(tabs(1));
    write(&mut world, "(string-length \"");
    world.compose("탭");

    world.tell_at_once(vec![
        Told::Text("탭".to_owned()),
        Told::Composition(String::new()),
        Told::Key(named(ENTER)),
    ]);
    world.settle();

    assert_eq!(text_of_the_field(&world), "(string-length \"탭");
    let sentence = "16번째 글자: 쓰는 법에 맞지 않아요";
    assert_eq!(answer(&world)[0], sentence);
}

#[test]
fn a_text_and_its_return_in_one_turn_give_the_answer_to_the_new_text() {
    let mut world = opened_over(tabs(1));
    runs(&mut world, OPENS);
    world.press_and_let_go(command("a"));

    world.tell_at_once(vec![
        Told::Text("(+ 1 2)".to_owned()),
        Told::Key(named(ENTER)),
    ]);
    world.settle();
    opens_the_tab(&mut world, 2);

    assert_eq!(answer(&world), ["3"]);
}

#[test]
fn a_return_that_is_held_or_pressed_again_before_the_answer_runs_it_once() {
    let mut world = opened_over(tabs(1));
    write(&mut world, OPENS);

    world.press(named(ENTER));
    for _ in 0..30 {
        world.press(repeated(named(ENTER)));
    }
    world.press(released(named(ENTER)));
    presses_return(&mut world);
    opens_the_tab(&mut world, 2);

    assert_eq!(count_of_the_opened(&world), 1);
    assert_eq!(answer(&world), ["2"]);
    assert_eq!(world.typed(10), "");
}

#[test]
fn the_repeats_of_a_return_run_nothing_after_the_answer() {
    let init = "(define-value 'count 0)";
    let mut world = opened_with_the_init(tabs(1), init);
    write(&mut world, "(set-value! 'count (+ 1 (value 'count)))");

    world.press(named(ENTER));
    assert_eq!(answer(&world), ["#t"]);
    for _ in 0..60 {
        world.press(repeated(named(ENTER)));
    }
    world.press(released(named(ENTER)));
    runs(&mut world, "(value 'count)");

    assert_eq!(answer(&world), ["1"]);
}

#[test]
fn a_second_return_runs_nothing_while_the_expression_waits_for_its_turn() {
    let files = [("init.scm", IN_THE_PALETTE_OF_A_COMMAND)];
    let mut world = started_with(tabs(2), &files);
    world.press_and_let_go(command("e"));
    write(&mut world, OPENS);
    presses_return(&mut world);
    presses_return(&mut world);
    assert_eq!(count_of_the_opened(&world), 0);

    world.holder.take_the_tabs(vec![tab(2)]);
    world.holder.accept_the_last();
    world.settle();
    world.holder.take_the_tabs(vec![tab(2), tab(3)]);
    world.holder.accept_the_last_with(3);
    world.settle();

    assert_eq!(count_of_the_opened(&world), 1);
    assert_eq!(answer(&world), ["3"]);
}

#[test]
fn another_expression_runs_after_the_one_that_waits_and_gives_the_only_answer() {
    let mut world = opened_over(tabs(1));
    runs(&mut world, OPENS);

    runs(&mut world, "(+ 1 2)");
    assert_eq!(answer(&world), [""; 0]);
    opens_the_tab(&mut world, 2);

    assert_eq!(answer(&world), ["3"]);
    assert_eq!(count_of_the_opened(&world), 1);
}

#[test]
fn what_an_expression_shows_is_shown_under_the_palette() {
    let mut world = opened_over(tabs(2));

    runs(&mut world, "(select-tab 2)");

    assert_eq!(world.shown_tab(), Some(2));
    assert_eq!(answer(&world), ["#t"]);
    world.press_and_let_go(named(ESCAPE));
    world.type_text("a");
    assert_eq!(
        (world.typed(20), world.typed(10)),
        ("a".to_owned(), String::new())
    );
}

#[test]
fn what_an_expression_opens_closes_the_palette() {
    let mut world = opened_over(tabs(1));

    runs(&mut world, "(open-settings)");

    assert!(!is_open(&world) && are_open(&world));
    assert_eq!(world.notice(), None);
}

#[test]
fn a_command_that_comes_by_its_name_runs_as_before() {
    let mut world = opened_with(tabs(1), &[]);
    runs(&mut world, "(+ 1 2)");

    runs(&mut world, NEW_TAB);

    assert!(!is_open(&world));
    assert_eq!(count_of_the_opened(&world), 1);
    assert_ne!(changes(&world), NO_CHANGE);
}
