#![cfg(test)]

use std::os::unix::fs::symlink;

use hanji_app::menus::MenuItem;
use hanji_configuration::pipe::order::{Act, Order};
use hanji_configuration::pipe::shape::Size;
use hanji_configuration::pipe::told::{Clipboard, Told};
use hanji_configuration::view::{Connection, View};
use hanji_protocol::closing::Reason;
use hanji_protocol::numbers::TabNumber;
use hanji_protocol::screen::Mode;
use hanji_protocol::tabs::{Tab, TabChange};
use hanji_protocol::terminal::{Status, StatusRecord};
use hanji_protocol::viewer::FromViewer;

use crate::holder_of_a_test::HolderOfATest;
use crate::pressed_keys::command;
use crate::typing::{NO_CHANGE, changes};
use crate::world::{COLUMNS, World, cell, modes, tab, tabs, with_a_drawer};

const TURNS_OF_TWO_WINDOWS: usize = 50;

fn with_the_commands(tabs: Vec<Tab>, [first, second]: [&str; 2]) -> World {
    let commands = format!(
        "(define-command 'first (lambda () {first}))
         (define-command 'second (lambda () {second}))
         (bind-key \"cmd+g\" 'first)
         (bind-key \"cmd+e\" 'second)"
    );
    let mut world = World::with(HolderOfATest::with(tabs), &commands);
    world.forget();
    world
}

fn run_the_first(world: &mut World) {
    world.press_and_let_go(command("g"));
}

fn run_the_second(world: &mut World) {
    world.press_and_let_go(command("e"));
}

fn with_the_command(tabs: Vec<Tab>, call: &str) -> World {
    with_the_commands(tabs, [call, "#t"])
}

pub fn sizes_of_the_font(world: &World) -> Vec<f32> {
    world
        .orders
        .iter()
        .filter_map(|order| {
            if let Order::UseFonts(fonts) = order {
                Some(fonts.size)
            } else {
                None
            }
        })
        .collect()
}

fn is_drawn_after_its_font_changed(world: &World) -> bool {
    let place_of_the_last = |is_it: fn(&Order) -> bool| world.orders.iter().rposition(is_it);
    let of_the_font = place_of_the_last(|order| matches!(order, Order::UseFonts(_)));
    let of_the_picture = place_of_the_last(|order| matches!(order, Order::Draw { .. }));
    of_the_font.is_some() && of_the_font < of_the_picture
}

#[test]
fn the_view_after_the_holder_is_lost_keeps_the_tabs_and_the_shown_one() {
    let mut world = World::of(tabs(3));
    world.press_and_let_go(command("2"));
    let before = world.session.view();
    assert_eq!(before.tabs.len(), 3);

    world.end_the_holder();

    let lost = View {
        selected: Some(TabNumber(2)),
        connection: Connection::Lost,
        ..before
    };
    assert_eq!(world.session.view(), lost);
}

#[test]
fn a_line_for_the_shell_reaches_the_drawer_with_the_key_enter() {
    let mut world = with_the_command(
        vec![with_a_drawer(tab(1))],
        "(send-text 1 :drawer \"ls\\n\")",
    );

    run_the_first(&mut world);

    assert_eq!(world.holder.typed_into(10), b"");
    assert_eq!(world.typed(11), "ls\r");
}

#[test]
fn the_wheel_a_selection_and_the_menu_work_while_a_command_waits() {
    let mut world = World::of(tabs(1));
    world.write_numbered_rows(10, 200);
    world.forget();
    world.press_and_let_go(command("t"));

    world.turn_the_wheel(50.0, (cell(1, 1), &[]));
    assert_eq!(world.rows_shown(0)[0], "row 150");
    world.click(2, (cell(1, 0), &[]));
    assert_eq!(world.copied(), ["row"]);
    world.tell(Told::Chosen(MenuItem::Copy.number()));
    assert_eq!(world.copied(), ["row", "row"]);
    assert_eq!(world.shown_tab(), Some(1));

    world.tell_the_tabs(tabs(2));
    world.holder.accept_the_last_with(2);
    world.settle();
    assert_eq!(world.shown_tab(), Some(2));
}

fn let_both_go_on([one, other]: [&mut World; 2]) {
    for _ in 0..TURNS_OF_TWO_WINDOWS {
        one.turn();
        other.turn();
    }
}

#[test]
fn a_command_that_shows_a_tab_leaves_the_tab_of_another_viewer() {
    let mut this = with_the_command(tabs(2), "(select-tab 2)");
    let mut second = World::unattached(HolderOfATest::with(Vec::new()), "");
    symlink(this.socket(), second.socket()).unwrap();
    second.show_the_window();
    let_both_go_on([&mut this, &mut second]);
    assert_eq!(this.holder.count_of_the_attached, 2);
    assert_eq!([&this, &second].map(World::shown_tab), [Some(1), Some(1)]);

    run_the_first(&mut this);
    let_both_go_on([&mut this, &mut second]);

    assert_eq!([&this, &second].map(World::shown_tab), [Some(2), Some(1)]);
}

#[test]
fn the_next_key_goes_to_the_terminal_that_a_command_focused() {
    let told = |terminal: &str| {
        format!("(log-message (if (eq? (focus {terminal}) #t) \"it is given\" \"it is not\"))")
    };
    let mut world = with_the_commands(
        vec![with_a_drawer(tab(1))],
        [&told(":drawer"), &told(":agent")],
    );

    run_the_first(&mut world);
    world.type_text("a");
    assert_eq!(world.holder.typed_into(10), b"");
    assert_eq!(world.typed(11), "a");

    run_the_second(&mut world);
    world.type_text("b");
    assert_eq!(world.holder.typed_into(11), b"");
    assert_eq!(world.typed(10), "b");

    let log = world.log_of_the_configuration();
    assert_eq!(log.matches("it is given").count(), 2, "{log}");
}

const TELLS_HOW_IT_WENT_ON: &str = "
(let ((result (open-tab)))
  (log-message (if (refused? result)
                   (if (eq? (refusal-reason result) 'disconnected) \"it is cut off\" \"it is refused\")
                   \"it has a tab\")))";

fn hands_over_after(world: &mut World, messages_that_were_not_handled: u64) {
    let handled = world.holder.count_of_the_messages - messages_that_were_not_handled;
    world.holder.close_with(Reason::HandedOver, handled);
    world.settle();
}

#[test]
fn a_command_whose_answer_does_not_come_by_the_closing_goes_on_with_a_refusal_at_once() {
    let mut world = with_the_command(tabs(1), TELLS_HOW_IT_WENT_ON);
    run_the_first(&mut world);
    assert_eq!(changes(&world).len(), 1);

    hands_over_after(&mut world, 0);

    let log = world.log_of_the_configuration();
    assert!(log.contains("it is cut off"), "{log}");
    assert_eq!(changes(&world).len(), 1);
    assert_eq!(world.notice(), None);
}

#[test]
fn a_command_that_waits_when_the_holder_is_lost_goes_on_with_a_refusal_at_once() {
    let mut world = with_the_command(tabs(1), TELLS_HOW_IT_WENT_ON);
    run_the_first(&mut world);

    world.end_the_holder();

    let log = world.log_of_the_configuration();
    assert!(log.contains("it is cut off"), "{log}");
}

#[test]
fn a_command_whose_request_is_sent_again_after_the_handover_gets_its_answer() {
    let mut world = with_the_command(tabs(1), TELLS_HOW_IT_WENT_ON);
    run_the_first(&mut world);

    hands_over_after(&mut world, 1);
    assert_eq!(changes(&world).len(), 2);
    world.tell_the_tabs(tabs(2));
    world.holder.accept_the_last_with(2);
    world.settle();

    let log = world.log_of_the_configuration();
    assert!(log.contains("it has a tab"), "{log}");
}

#[test]
fn a_command_copies_the_selection_and_another_pastes_it() {
    let mut world = with_the_commands(tabs(1), ["(copy)", "(paste)"]);
    world.use_modes(10, modes(&[Mode::PasteIsMarked]));
    world.show(10, &["ls"]);
    world.click(2, (cell(0, 0), &[]));
    world.forget();

    run_the_first(&mut world);
    assert_eq!(world.copied(), ["ls"]);

    run_the_second(&mut world);
    world.give_the_clipboard(Clipboard::Text("ls".to_owned()));
    assert_eq!(world.typed(10), "\u{1B}[200~ls\u{1B}[201~");
}

#[test]
fn a_command_moves_the_shown_rows_to_an_end_and_by_a_count() {
    for (calls, first_rows) in [
        (
            ["(scroll-to :start)", "(scroll-to :end)"],
            ["row 0", "row 200"],
        ),
        (["(scroll-by -5)", "(scroll-by 2)"], ["row 195", "row 197"]),
    ] {
        let mut world = with_the_commands(tabs(1), calls);
        world.write_numbered_rows(10, 200);
        assert_eq!(world.rows_shown(0)[0], "row 200");

        run_the_first(&mut world);
        assert_eq!(world.rows_shown(0)[0], first_rows[0], "{calls:?}");

        run_the_second(&mut world);
        assert_eq!(world.rows_shown(0)[0], first_rows[1], "{calls:?}");
    }
}

#[test]
fn a_tab_that_a_command_opens_after_a_new_size_is_asked_for_with_the_room_at_that_size() {
    let mut world = with_the_command(
        tabs(1),
        "(begin (set-font-size! 28) (open-tab :folder \"~/work\"))",
    );
    world.cell_of_the_font = Size {
        width: 20.0,
        height: 40.0,
    };

    run_the_first(&mut world);

    let asked = changes(&world);
    let [TabChange::Open(opening)] = asked.as_slice() else {
        panic!("{asked:?}; {}", world.log_of_the_configuration());
    };
    assert_eq!(opening.folder, "~/work");
    assert_eq!(opening.room.size.columns, COLUMNS / 2);
}

#[test]
fn a_new_start_of_the_app_draws_at_the_size_of_the_option() {
    let mut world = with_the_command(tabs(1), "(set-font-size! 16)");
    run_the_first(&mut world);
    assert_eq!(sizes_of_the_font(&world), [16.0]);
    world.press_and_let_go(command("q"));
    assert!(world.has_told(&Order::End));
    world.forget();

    world.start_the_app_again();

    assert_eq!(sizes_of_the_font(&world).last(), Some(&14.0));
    assert!(is_drawn_after_its_font_changed(&world));
}

#[test]
fn the_terminals_are_drawn_at_the_size_that_was_set_last() {
    let mut world = with_the_commands(tabs(1), ["(set-font-size! 16)", "(reload-configuration)"]);
    world.cell_of_the_font = Size {
        width: 12.0,
        height: 24.0,
    };
    run_the_first(&mut world);
    assert_eq!(sizes_of_the_font(&world), [16.0]);
    assert!(is_drawn_after_its_font_changed(&world));

    world.write_the_configuration_of_the_user("(set-options! :font-size 18)");
    world.cell_of_the_font = Size {
        width: 15.0,
        height: 30.0,
    };
    world.forget();
    run_the_second(&mut world);

    assert_eq!(sizes_of_the_font(&world).last(), Some(&18.0));
    assert!(is_drawn_after_its_font_changed(&world));
}

#[test]
fn a_command_closes_the_window_and_the_agent_works_on() {
    let mut world = with_the_command(tabs(1), "(close-window)");
    let works = StatusRecord {
        status: Status::Working,
        ..World::record()
    };
    world.report(10, works);
    world.forget();

    run_the_first(&mut world);
    assert!(world.has_told(&Order::Act(Act::CloseTheWindow)));
    world.tell(Told::TheWindowWasClosed);

    assert_eq!(changes(&world), NO_CHANGE);
    let is_an_input = |message: &FromViewer| matches!(message, FromViewer::Input(_));
    assert!(!world.holder.heard.iter().any(is_an_input));
}
