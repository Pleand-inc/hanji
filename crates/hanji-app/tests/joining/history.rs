#![cfg(test)]

use hanji_configuration::pipe::elements::ElementKind;
use hanji_configuration::pipe::order::Order;
use hanji_configuration::pipe::picture::Clusters;
use hanji_configuration::pipe::told::{Clipboard, Told};
use hanji_protocol::numbers::Size;
use hanji_protocol::screen::Screen;
use hanji_protocol::tabs::Tab;

use crate::pressed_keys::{command, letter};
use crate::world::{ROWS, World, cell, modes, row_of, tab, tabs, with_a_drawer};

const NUMBER_OF_THE_ITEM_THAT_PASTES: u32 = 5;

fn scrolled_back_by_50_rows(count_of_tabs: u64) -> World {
    let mut world = World::of(tabs(count_of_tabs));
    world.write_numbered_rows(10, 200);
    world.turn_the_wheel(50.0, (cell(1, 1), &[]));
    assert_eq!(world.rows_shown(0)[0], "row 150");
    world.forget();
    world
}

#[test]
fn output_does_not_move_the_rows_in_view() {
    let mut world = scrolled_back_by_50_rows(1);
    let before = world.rows_shown(0);
    world.write_numbered_rows(10, 210);
    assert_eq!(world.rows_shown(0), before);
}

#[test]
fn the_view_is_the_same_after_another_tab_was_shown() {
    let mut world = scrolled_back_by_50_rows(2);
    let before = world.rows_shown(0);
    world.press_and_let_go(command("2"));
    world.write_numbered_rows(10, 210);
    world.press_and_let_go(command("1"));
    assert_eq!(world.rows_shown(0), before);
}

#[test]
fn the_view_shows_the_oldest_rows_that_are_left() {
    let mut world = scrolled_back_by_50_rows(1);
    world.holder.number_of_the_oldest_row = 170;
    world.write_numbered_rows(10, 400);
    assert_eq!(world.rows_shown(0)[0], "row 170");
}

#[test]
fn each_text_for_the_program_brings_the_view_back() {
    type Gives = fn(&mut World);
    let cases: [(Gives, &str); 3] = [
        (|world| world.press_and_let_go(letter("a")), "a"),
        (
            |world| {
                world.tell(Told::Chosen(NUMBER_OF_THE_ITEM_THAT_PASTES));
                world.give_the_clipboard(Clipboard::Text("글".to_owned()));
            },
            "글",
        ),
        (|world| world.tell(Told::Text("😀".to_owned())), "😀"),
    ];
    for (give, sent) in cases {
        let mut world = scrolled_back_by_50_rows(1);
        give(&mut world);
        assert_eq!(world.rows_shown(0)[0], "row 200");
        assert_eq!(world.typed(10), sent);
    }
}

fn first_row_read_aloud(world: &World) -> &Clusters {
    let told = world.orders.iter().rev().find_map(|order| {
        if let Order::ShowElements(elements) = order {
            elements.iter().find_map(|element| {
                if let ElementKind::Terminal(text) = &element.kind {
                    text.rows.first()
                } else {
                    None
                }
            })
        } else {
            None
        }
    });
    told.unwrap()
}

fn cells_of(text: &str) -> Clusters {
    let mut clusters = Clusters::default();
    for (column, letter) in (0..).zip(text.chars()) {
        clusters.push((column, 1), &letter.to_string());
    }
    clusters
}

#[test]
fn the_history_of_a_terminal_wider_than_the_region_is_shown_from_its_first_column() {
    let [digits, letters] = ["0123456789", "abcdefghij"];
    let text = digits.repeat(10) + &letters.repeat(10);
    let around_the_middle = digits.repeat(5) + &letters.repeat(5);
    let mut world = World::of(tabs(1));
    world.change_the_window(|window| window.size.width = 1_200.0);
    world.holder.history = vec![row_of(&text); 100];
    world.first_row = 100;
    world.cursor = (0, 149);
    let screen = world.screen_of(10, vec![row_of(&text); usize::from(ROWS)]);
    world.show_the_screen(Screen {
        size: Size {
            columns: 200,
            ..screen.size
        },
        ..screen
    });
    world.wait(1_000);
    assert_eq!(first_row_read_aloud(&world), &cells_of(&around_the_middle));
    world.turn_the_wheel(50.0, (cell(1, 1), &[]));
    world.wait(1_000);
    assert_eq!(first_row_read_aloud(&world), &cells_of(&digits.repeat(10)));
}

#[test]
fn the_beginning_of_a_composition_brings_the_view_back() {
    let mut world = scrolled_back_by_50_rows(1);
    world.compose("ㅎ");
    assert_eq!(world.rows_shown(0)[0], "row 200");
    assert_eq!(world.typed(10), "");
}

#[test]
fn the_alternate_screen_and_another_numbering_bring_the_view_back() {
    let mut world = scrolled_back_by_50_rows(1);
    world.use_the_alternate_screen(10, (modes(&[]), &["alternate"]));
    assert_eq!(world.rows_shown(0)[0], "alternate");

    let mut world = scrolled_back_by_50_rows(1);
    world.numbering = 2;
    world.write_numbered_rows(10, 300);
    assert_eq!(world.rows_shown(0)[0], "row 300");
}

#[test]
fn the_app_holds_at_most_three_times_the_shown_rows() {
    let mut world = World::of(tabs(2));
    world.write_numbered_rows(10, 10_000);
    for _ in 0..100 {
        world.turn_the_wheel(100.0, (cell(1, 1), &[]));
        assert!(world.session.count_of_kept_rows() <= 3 * usize::from(ROWS));
    }
    assert_eq!(world.rows_shown(0)[0], "row 0");
    world.press_and_let_go(command("2"));
    assert_eq!(world.session.count_of_kept_rows(), 0);
}

#[test]
fn the_app_holds_no_row_of_a_drawer_that_was_closed() {
    let mut world = World::of(vec![with_a_drawer(tab(1))]);
    world.show(10, &["of the agent"]);
    let of_the_agent = world.session.count_of_kept_rows();
    world.show(11, &["of", "the drawer"]);
    assert!(world.session.count_of_kept_rows() > of_the_agent);
    world.tell_the_tabs(vec![Tab {
        drawer_is_open: false,
        ..with_a_drawer(tab(1))
    }]);
    assert_eq!(world.session.count_of_kept_rows(), of_the_agent);
}

#[test]
fn a_row_that_did_not_come_is_empty_and_the_keys_go_on() {
    let mut world = World::of(tabs(1));
    world.write_numbered_rows(10, 200);
    world.holder.answers_a_read = false;
    world.forget();
    world.turn_the_wheel(150.0, (cell(1, 1), &[]));
    assert_eq!(world.rows_shown(0)[0], "");
    world.press_and_let_go(letter("a"));
    assert_eq!(world.holder.typed_into(10), b"a");
}
