#![cfg(test)]

use hanji_app::menus::MenuItem;
use hanji_configuration::pipe::order::Order;
use hanji_configuration::pipe::shape::Point;
use hanji_configuration::pipe::told::{
    Button, Clipboard, Modifier, Modifiers, Mouse, MousePhase, Told,
};
use hanji_protocol::screen::{Mode, Modes, MouseReports};
use hanji_protocol::tabs::Tab;

use crate::finding::searched::{bar, over_the_first_rows_of};
use crate::holder_of_a_test::HolderOfATest;
use crate::links::linked;
use crate::menus_of_commands::{
    choose, click_secondarily, closed, last_menu, leave_the_menu, point_of_the_last_menu,
};
use crate::pressed_keys::{ENTER, command, named};
use crate::world::{World, cell, modes, tab, tabs, with_a_drawer};

const DOWN: u16 = 0x7D;
const THREE_LINES: &str = "하나\n둘\n셋";
const WITHOUT_A_SELECTION: [&str; 2] = ["붙여넣기", "찾기"];
const WITH_A_SELECTION: [&str; 3] = ["복사", "붙여넣기", "찾기"];

fn press(world: &mut World, (point, held): (Point, &[Modifier])) {
    let mouse = world.mouse((MousePhase::Press, 1), point);
    world.tell(Told::Mouse(Mouse {
        button: Button::Right,
        modifiers: Modifiers::of(held),
        ..mouse
    }));
}

fn with_an_open_drawer() -> World {
    let mut world = World::of(vec![with_a_drawer(tab(1))]);
    world.show(10, &["agent"]);
    world.show(11, &["drawer"]);
    world.forget();
    world
}

fn with_the_mouse() -> Modes {
    Modes {
        mouse: MouseReports::Presses,
        ..modes(&[Mode::MouseInTheSgrForm])
    }
}

fn has_a_selection(world: &World) -> bool {
    world.session.app.scene.terminals[0].selection.is_some()
}

fn reads_the_clipboard(world: &World) -> bool {
    world
        .orders
        .iter()
        .any(|order| matches!(order, Order::ReadTheClipboard { .. }))
}

fn ask_about_a_paste(world: &mut World) {
    world.give_the_clipboard(Clipboard::Text(THREE_LINES.to_owned()));
}

#[test]
fn a_press_over_the_drawer_opens_the_menu_at_the_pointer_and_gives_it_the_keyboard() {
    let mut world = with_an_open_drawer();
    let in_the_drawer = world.in_the_drawer(3, 0);

    press(&mut world, (in_the_drawer, &[]));

    assert_eq!(last_menu(&world), Some(WITHOUT_A_SELECTION.to_vec()));
    assert_eq!(point_of_the_last_menu(&world), Some(in_the_drawer));
    leave_the_menu(&mut world);
    world.type_text("a");
    assert_eq!(world.typed(11), "a");
}

#[test]
fn a_selected_word_is_copied_from_the_menu_and_stays_selected() {
    let mut world = World::of(tabs(1));
    world.show(10, &["word beside"]);
    world.click(2, (cell(1, 0), &[]));
    world.forget();

    press(&mut world, (cell(8, 0), &[]));
    assert_eq!(last_menu(&world), Some(WITH_A_SELECTION.to_vec()));
    assert_eq!(world.copied(), Vec::<&str>::new());
    choose(&mut world, "복사");

    assert_eq!(world.copied(), ["word"]);
    assert!(has_a_selection(&world));
}

#[test]
fn a_word_of_the_other_terminal_is_not_offered_for_a_copy() {
    let mut world = with_an_open_drawer();
    world.click(2, (cell(1, 0), &[]));
    assert!(has_a_selection(&world));
    let in_the_drawer = world.in_the_drawer(3, 0);

    press(&mut world, (in_the_drawer, &[]));

    assert_eq!(last_menu(&world), Some(WITHOUT_A_SELECTION.to_vec()));
    assert!(has_a_selection(&world));
}

#[test]
fn a_paste_and_a_search_from_the_menu_go_to_the_terminal_under_the_pointer() {
    let mut world = with_an_open_drawer();
    let in_the_drawer = world.in_the_drawer(3, 0);

    click_secondarily(&mut world, in_the_drawer);
    choose(&mut world, "붙여넣기");
    world.give_the_clipboard(Clipboard::Text("ls".to_owned()));
    assert_eq!(world.typed(11), "ls");
    assert_eq!(world.typed(10), "");

    click_secondarily(&mut world, in_the_drawer);
    choose(&mut world, "찾기");
    let of_the_drawer = world.area_of_the_terminal(1);
    assert_eq!(bar(&world), Some(over_the_first_rows_of(of_the_drawer)));
}

#[test]
fn a_program_with_the_mouse_gets_the_press_unless_shift_is_held() {
    const SHIFT: &[Modifier] = &[Modifier::Shift];
    let mut world = World::of(tabs(1));
    world.use_modes(10, with_the_mouse());
    world.forget();

    click_secondarily(&mut world, cell(1, 4));
    assert_eq!(world.typed(10), "\u{1B}[<2;2;5M\u{1B}[<2;2;5m");
    assert_eq!(last_menu(&world), None);

    press(&mut world, (cell(1, 4), SHIFT));
    assert_eq!(world.typed(10), "");
    assert_eq!(last_menu(&world), Some(WITHOUT_A_SELECTION.to_vec()));
}

#[test]
fn a_press_that_gives_a_program_with_the_mouse_the_keyboard_opens_no_menu() {
    let mut world = World::of(vec![with_a_drawer(tab(1))]);
    world.use_modes(11, with_the_mouse());
    world.forget();
    let in_the_drawer = world.in_the_drawer(3, 0);

    click_secondarily(&mut world, in_the_drawer);

    assert_eq!(last_menu(&world), None);
    assert_eq!(world.typed(11), "");
    world.type_text("a");
    assert_eq!(world.typed(11), "a");
}

#[test]
fn a_press_over_the_history_opens_the_menu_also_for_a_program_with_the_mouse() {
    let mut world = World::of(tabs(1));
    world.modes = with_the_mouse();
    world.write_numbered_rows(10, 200);
    world.turn_the_wheel(5.0, (cell(1, 4), &[Modifier::Shift]));
    world.forget();

    click_secondarily(&mut world, cell(1, 4));

    assert_eq!(last_menu(&world), Some(WITHOUT_A_SELECTION.to_vec()));
    assert_eq!(world.typed(10), "");
}

#[test]
fn a_click_with_control_opens_no_menu() {
    let mut world = World::of(tabs(1));
    world.click(1, (cell(1, 4), &[Modifier::Control]));
    assert_eq!(last_menu(&world), None);
}

#[test]
fn no_program_gets_a_key_and_the_agent_prints_under_the_menu_of_a_terminal() {
    let mut world = World::of(tabs(1));
    press(&mut world, (cell(8, 0), &[]));

    world.type_text("a");
    for key in [DOWN, ENTER] {
        world.press_and_let_go(named(key));
    }
    world.show(10, &["printed"]);

    assert_eq!(world.typed(10), "");
    assert_eq!(world.rows_shown(0)[0], "printed");
    assert_eq!(closed(&world).len(), 0);
}

#[test]
fn another_holder_and_a_new_configuration_close_the_menu_of_a_terminal() {
    let changes: [fn(&mut World); 2] = [
        |world| {
            world.holder.number = 2;
            world.end_the_holder();
            world.begin_the_holder();
            world.wait(100);
        },
        |world| world.tell(Told::Chosen(MenuItem::UseTheDefaultConfiguration.number())),
    ];
    for change in changes {
        let mut world = World::with(HolderOfATest::with(tabs(1)), "(define-value 'mine #t)");
        press(&mut world, (cell(8, 0), &[]));

        change(&mut world);

        assert_eq!(closed(&world).len(), 1);
        world.forget_the_messages();
        choose(&mut world, "붙여넣기");
        assert!(!reads_the_clipboard(&world));
    }
}

#[test]
fn a_menu_that_is_left_without_a_release_does_nothing_and_leaves_the_links() {
    let mut world = World::of(tabs(1));
    world.show_rows(10, vec![linked("a link", "https://example.org/a")]);
    world.forget();

    press(&mut world, (cell(30, 3), &[]));
    leave_the_menu(&mut world);
    assert!(!reads_the_clipboard(&world));
    assert_eq!(world.typed(10), "");

    world.move_to((cell(3, 0), &[Modifier::Command]));
    assert_eq!(bar(&world), None);
    assert_eq!(
        world.address_under_the_pointer(),
        Some("https://example.org/a")
    );
}

#[test]
fn a_question_closes_the_menu_of_a_terminal() {
    let mut world = World::of(tabs(1));
    world.press_and_let_go(command("v"));
    press(&mut world, (cell(8, 0), &[]));
    assert_eq!(closed(&world).len(), 0);

    ask_about_a_paste(&mut world);

    assert_eq!(closed(&world).len(), 1);
    assert!(world.labels().contains(&"붙여넣기"));
    world.forget_the_messages();
    choose(&mut world, "찾기");
    assert_eq!(bar(&world), None);
}

#[test]
fn a_press_under_a_question_opens_no_menu() {
    let mut world = World::of(tabs(1));
    world.press_and_let_go(command("v"));
    ask_about_a_paste(&mut world);

    press(&mut world, (cell(8, 0), &[]));

    assert_eq!(last_menu(&world), None);
    assert!(world.labels().contains(&"붙여넣기"));
}

#[test]
fn an_item_does_nothing_after_its_terminal_lost_the_keyboard() {
    let mut world = with_an_open_drawer();
    let in_the_drawer = world.in_the_drawer(3, 0);
    press(&mut world, (in_the_drawer, &[]));

    world.tell_the_tabs(vec![Tab {
        drawer_is_open: false,
        ..with_a_drawer(tab(1))
    }]);
    choose(&mut world, "붙여넣기");

    assert!(!reads_the_clipboard(&world));
}
