#![cfg(test)]

use hanji_configuration::pipe::told::{Modifier, MousePhase, Told};
use hanji_protocol::answer::{Refusal, WouldStop};
use hanji_protocol::tabs::TabChange;

use super::added::{
    AN_HOUR, GOES_TO_WHAT_IS_BLOCKED, NOTES, NOTES_WHAT_IS_DONE, PAUSE_OF_THE_PERSON,
    STAND_OF_A_LINE, is_blocked, is_done, noted, send_the_line, that_adds, that_notes_what_is_done,
};
use crate::elsewhere::world_with_others::{AT_WORK, WorldWithOthers};
use crate::finding_commands::palette::{is_open, paste, press_the_key_of_the_palette};
use crate::menus_of_commands::{last_menu, last_panel, leave_the_menu};
use crate::names::field;
use crate::pressed_keys::{ENTER, ESCAPE, UP, command, control, letter, named, with};
use crate::settings::shown::{are_open, press_the_key_of_the_settings, started_with};
use crate::typing::changes;
use crate::world::{World, cell, row_of_the_list, tab, tabs, with_a_drawer};

const NOTHING: [&str; 0] = [];
const ONCE: [&str; 1] = ["done 2"];
const HALF_A_SECOND: u64 = 500;

fn that_goes_there() -> World {
    that_adds(GOES_TO_WHAT_IS_BLOCKED, tabs(2))
}

fn goes_there_two_seconds_after(world: &mut World) {
    world.wait_as_the_app_does(PAUSE_OF_THE_PERSON - 1);
    assert_eq!(world.shown_tab(), Some(1));
    world.wait_as_the_app_does(1);
    assert_eq!(world.shown_tab(), Some(2));
}

#[test]
fn each_letter_reaches_the_program_and_the_window_goes_two_seconds_after_the_return() {
    let mut world = that_goes_there();
    world.type_text("a");
    is_blocked(&mut world, 2);
    for _ in 0..20 {
        world.wait_as_the_app_does(HALF_A_SECOND);
        world.type_text("a");
    }
    send_the_line(&mut world);
    assert_eq!(world.typed(10), format!("{}\r", "a".repeat(21)));
    goes_there_two_seconds_after(&mut world);
}

#[test]
fn a_pause_in_the_middle_of_a_line_keeps_the_window_where_it_is() {
    let mut world = that_goes_there();
    world.type_text("fix");
    is_blocked(&mut world, 2);
    world.wait_as_the_app_does(20_000);
    world.type_text("bug");
    send_the_line(&mut world);
    assert_eq!(world.typed(10), "fixbug\r");
    goes_there_two_seconds_after(&mut world);
}

#[test]
fn a_line_that_is_left_holds_the_function_back_for_a_minute() {
    let mut world = that_goes_there();
    world.type_text("fix");
    is_blocked(&mut world, 2);
    world.wait_as_the_app_does(STAND_OF_A_LINE - 1);
    assert_eq!(world.shown_tab(), Some(1));
    world.wait_as_the_app_does(1);
    assert_eq!(world.shown_tab(), Some(2));
}

fn types_a_line_that_goes_on(world: &mut World) {
    world.type_text("fix");
    world.press_and_let_go(with(named(ENTER), &[Modifier::Shift]));
}

fn composes_a_syllable(world: &mut World) {
    world.compose("고");
    world.confirm("고");
}

#[test]
fn a_line_that_is_pasted_composed_brought_back_or_goes_on_holds_the_function_back() {
    let begins: [fn(&mut World); 4] = [
        |world| paste(world, "fix the bug"),
        |world| world.press_and_let_go(named(UP)),
        composes_a_syllable,
        types_a_line_that_goes_on,
    ];
    for begin in begins {
        let mut world = that_goes_there();
        begin(&mut world);
        is_blocked(&mut world, 2);
        world.wait_as_the_app_does(20_000);
        assert_eq!(world.shown_tab(), Some(1));
        send_the_line(&mut world);
        goes_there_two_seconds_after(&mut world);
    }
}

#[test]
fn escape_and_control_c_begin_no_line() {
    for key in [named(ESCAPE), control("c")] {
        let mut world = that_notes_what_is_done(2);
        world.press_and_let_go(key);
        assert_ne!(world.typed(10), "");
        world.wait(3_000);
        is_done(&mut world, 2);
        assert_eq!(noted(&world), ONCE);
    }
}

#[test]
fn a_line_in_the_drawer_that_has_the_keyboard_holds_the_function_back_for_a_minute() {
    let mut world = that_adds(NOTES_WHAT_IS_DONE, vec![with_a_drawer(tab(1)), tab(2)]);
    let in_the_drawer = world.in_the_drawer(1, 1);
    world.click(1, (in_the_drawer, &[]));
    world.type_text("git");
    world.wait(3_000);
    is_done(&mut world, 2);
    is_noted_after(&mut world, STAND_OF_A_LINE - 3_000);
}

#[test]
fn a_line_in_a_terminal_without_the_keyboard_holds_nothing_back() {
    let mut world = that_adds(NOTES_WHAT_IS_DONE, vec![with_a_drawer(tab(1)), tab(2)]);
    let in_the_drawer = world.in_the_drawer(1, 1);
    world.click(1, (in_the_drawer, &[]));
    world.type_text("git");
    world.click(1, (cell(1, 0), &[]));
    world.wait(3_000);
    is_done(&mut world, 2);
    assert_eq!(noted(&world), ONCE);
}

fn clicks(world: &mut World) {
    world.click(1, (cell(1, 1), &[]));
}

fn turns_the_wheel(world: &mut World) {
    world.turn_the_wheel(1.0, (cell(1, 1), &[]));
}

fn is_noted_after(world: &mut World, milliseconds: u64) {
    world.wait_as_the_app_does(milliseconds - 1);
    assert_eq!(noted(world), NOTHING);
    world.wait_as_the_app_does(1);
    assert_eq!(noted(world), ONCE);
}

#[test]
fn a_click_and_a_turn_of_the_wheel_hold_the_function_back_for_two_seconds() {
    for act in [clicks, turns_the_wheel] {
        let mut world = that_notes_what_is_done(2);
        world.wait(AN_HOUR);
        act(&mut world);
        world.wait(1_000);
        is_done(&mut world, 2);
        is_noted_after(&mut world, PAUSE_OF_THE_PERSON - 1_000);
    }
}

#[test]
fn a_drag_and_a_held_button_hold_the_function_back_until_two_seconds_after_the_release() {
    let on_the_way: [fn(&mut World); 2] = [|world| world.drag_to((cell(8, 1), &[])), |_| ()];
    for goes_on in on_the_way {
        let mut world = that_notes_what_is_done(2);
        world.wait(AN_HOUR);
        world.press_at(1, (cell(1, 1), &[]));
        goes_on(&mut world);
        is_done(&mut world, 2);
        world.wait(5_000);
        assert_eq!(noted(&world), NOTHING);
        world.let_go_at(1, (cell(8, 1), &[]));
        is_noted_after(&mut world, PAUSE_OF_THE_PERSON);
    }
}

#[test]
fn a_pointer_that_only_moves_holds_nothing_back() {
    let mut world = that_notes_what_is_done(2);
    world.wait(AN_HOUR);
    world.move_to((cell(5, 5), &[]));
    let moved = world.mouse((MousePhase::Motion, 0), cell(6, 6));
    world.tell(Told::Mouse(moved));
    is_done(&mut world, 2);
    assert_eq!(noted(&world), ONCE);
}

const OPENS_EACH: &str = "
(define-command 'name-it (lambda () (edit-name 1)))
(define-command 'offer (lambda () (show-menu (list (list \"새 탭\" 'new-tab)))))
(define-command 'ask-a-folder (lambda () (choose-folder \"폴더\" 'open-tab-in)))
(bind-key \"cmd+y\" 'name-it)
(bind-key \"cmd+e\" 'offer)
(bind-key \"cmd+u\" 'ask-a-folder)";

fn as_shipped_that_notes() -> World {
    let init = format!("{NOTES}\n{NOTES_WHAT_IS_DONE}\n{OPENS_EACH}");
    started_with(tabs(2), &[("init.scm", &init)])
}

fn leave(world: &mut World) {
    world.press_and_let_go(named(ESCAPE));
}

fn open_the_palette(world: &mut World) {
    press_the_key_of_the_palette(world);
    assert!(is_open(world));
}

fn open_the_find_bar(world: &mut World) {
    world.press_and_let_go(command("f"));
    assert!(field(world).is_some());
}

fn open_the_field_of_the_name(world: &mut World) {
    world.press_and_let_go(command("y"));
    assert!(field(world).is_some());
}

fn open_the_menu(world: &mut World) {
    world.press_and_let_go(command("e"));
    assert!(last_menu(world).is_some());
}

fn open_the_folder_panel(world: &mut World) {
    world.press_and_let_go(command("u"));
    assert!(last_panel(world).is_some());
}

fn open_the_settings(world: &mut World) {
    press_the_key_of_the_settings(world);
    assert!(are_open(world));
}

fn open_the_question(world: &mut World) {
    world.press_and_let_go(command("w"));
    world
        .holder
        .refuse_the_last(Refusal::NeedsConfirmation(WouldStop::TheAgent));
    world.settle();
    assert!(world.labels().contains(&"취소"));
}

#[test]
fn each_thing_that_is_open_holds_the_function_back_until_it_is_closed() {
    type Act = fn(&mut World);
    let cases: [(Act, Act); 7] = [
        (|world| world.compose("ㅎ"), |world| world.compose("")),
        (open_the_palette, leave),
        (open_the_find_bar, leave),
        (open_the_field_of_the_name, leave),
        (open_the_menu, leave_the_menu),
        (open_the_question, leave),
        (open_the_settings, leave),
    ];
    for (open, close) in cases {
        let mut world = as_shipped_that_notes();
        open(&mut world);
        is_done(&mut world, 2);
        world.wait(AN_HOUR);
        assert_eq!(noted(&world), NOTHING);
        close(&mut world);
        world.wait(PAUSE_OF_THE_PERSON);
        world.wait(AN_HOUR);
        assert_eq!(noted(&world), ONCE);
    }
}

fn with_the_panel_of_the_computers() -> WorldWithOthers {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    let functions =
        format!("{NOTES}\n{NOTES_WHAT_IS_DONE}\n(set-options! :relay \"relay.example.org\")");
    others.world.write_the_configuration_of_the_user(&functions);
    others.start_the_app_again();
    others.open_the_list();
    others
}

#[test]
fn the_panel_of_the_computers_in_a_window_behind_another_app_holds_nothing_back() {
    let mut others = with_the_panel_of_the_computers();
    others
        .world
        .change_the_window(|window| window.is_active = false);
    is_done(&mut others.world, 2);
    assert_eq!(noted(&others.world), ONCE);
}

#[test]
fn a_function_that_waits_runs_when_the_person_goes_to_another_app() {
    let mut world = that_notes_what_is_done(2);
    world.type_text("a");
    is_done(&mut world, 2);
    world.wait(3_000);
    assert_eq!(noted(&world), NOTHING);
    world.change_the_window(|window| window.is_active = false);
    assert_eq!(noted(&world), ONCE);
}

#[test]
fn the_panel_of_the_computers_holds_the_function_back_until_it_is_closed() {
    let mut others = with_the_panel_of_the_computers();
    is_done(&mut others.world, 2);
    others.world.wait(STAND_OF_A_LINE);
    assert_eq!(noted(&others.world), NOTHING);

    leave(&mut others.world);
    others.world.wait(PAUSE_OF_THE_PERSON);
    assert_eq!(noted(&others.world), ONCE);
}

#[test]
fn a_window_behind_another_app_waits_for_nothing_that_the_person_left() {
    let opened: [fn(&mut World); 8] = [
        open_the_palette,
        open_the_find_bar,
        open_the_field_of_the_name,
        open_the_folder_panel,
        open_the_settings,
        open_the_menu,
        |world| world.compose("ㅎ"),
        |world| world.press_at(1, (cell(1, 1), &[])),
    ];
    for open in opened {
        let mut world = as_shipped_that_notes();
        world.type_text("a");
        open(&mut world);
        world.change_the_window(|window| window.is_active = false);
        is_done(&mut world, 2);
        assert_eq!(noted(&world), ONCE);
    }
}

#[test]
fn a_question_in_a_window_behind_another_app_is_answered_first() {
    let mut world = as_shipped_that_notes();
    open_the_question(&mut world);
    world.change_the_window(|window| window.is_active = false);
    is_done(&mut world, 2);
    world.wait(AN_HOUR);
    assert_eq!(noted(&world), NOTHING);

    world.change_the_window(|window| window.is_active = true);
    leave(&mut world);
    world.change_the_window(|window| window.is_active = false);
    assert_eq!(noted(&world), ONCE);
}

#[test]
fn a_function_that_waits_keeps_no_key_and_no_click_from_what_it_does() {
    let mut world = that_notes_what_is_done(2);
    world.press_and_let_go(letter("a"));
    is_done(&mut world, 2);

    world.press_and_let_go(command("t"));
    assert!(matches!(changes(&world)[..], [TabChange::Open(_)]));
    world.holder.accept_the_last_with(1);
    world.click(1, (row_of_the_list(1), &[]));
    assert_eq!(world.shown_tab(), Some(2));
    assert_eq!(noted(&world), NOTHING);
}
