#![cfg(test)]

use hanji_configuration::pipe::shape::Size;
use hanji_configuration::pipe::told::Told;
use hanji_protocol::numbers::TerminalNumber;
use hanji_protocol::screen::Screen;
use hanji_protocol::tabs::Tab;
use hanji_protocol::terminal::{End, State};
use hanji_protocol::viewer::FromViewer;

use crate::drawn::has_a_text_in_a_box_at_the_end_of_the_terminal;
use crate::pressed_keys::{ENTER, command, named};
use crate::typing::{NO_CHANGE, changes};
use crate::world::{World, row_of, tab, tabs, with_a_drawer};

const AGENT_ENDED: &str = "에이전트가 끝났어요. Enter를 누르면 다시 시작해요";
const ENDED_AT_THE_START: &str = "셸이 시작하자마자 끝났어요. Enter를 누르면 다시 시작해요";

fn with_the_drawer_closed(tab: Tab) -> Tab {
    Tab {
        drawer_is_open: false,
        ..tab
    }
}

fn click_in_the_drawer(world: &mut World) {
    let in_the_drawer = world.in_the_drawer(1, 1);
    world.click(1, (in_the_drawer, &[]));
}

fn starts(world: &World) -> Vec<TerminalNumber> {
    let heard = world.holder.heard.iter();
    heard
        .filter_map(|message| {
            if let FromViewer::Start(start) = message {
                Some(start.terminal)
            } else {
                None
            }
        })
        .collect()
}

fn count_of_the_shown_terminals(world: &World) -> usize {
    world.session.app.scene.terminals.len()
}

#[test]
fn a_drawer_that_was_closed_while_another_tab_was_shown_leaves_the_keyboard_to_the_agent() {
    let mut world = World::of(vec![with_a_drawer(tab(1)), tab(2)]);
    click_in_the_drawer(&mut world);
    world.forget();
    world.type_text("a");
    assert_eq!(world.typed(11), "a");
    world.press_and_let_go(command("2"));
    world.tell_the_tabs(vec![with_the_drawer_closed(with_a_drawer(tab(1))), tab(2)]);
    world.press_and_let_go(command("1"));
    world.type_text("b");
    assert_eq!(world.holder.typed_into(11), b"");
    assert_eq!(world.typed(10), "b");
}

#[test]
fn a_drawer_that_one_viewer_opens_is_open_in_both_and_moves_the_keyboard_of_that_one() {
    let mut opener = World::of(tabs(1));
    let mut other = World::of(tabs(1));
    for viewer in [&mut opener, &mut other] {
        viewer.forget();
    }
    opener.press_and_let_go(command("j"));
    for viewer in [&mut opener, &mut other] {
        viewer.tell_the_tabs(vec![with_a_drawer(tab(1))]);
    }
    opener.holder.accept_the_last();
    opener.settle();
    for (viewer, terminal) in [(&mut opener, 11), (&mut other, 10)] {
        assert_eq!(count_of_the_shown_terminals(viewer), 2);
        viewer.type_text("a");
        assert_eq!(viewer.typed(terminal), "a");
    }
}

#[test]
fn a_drawer_whose_shell_failed_shows_its_output_and_starts_a_new_one_with_enter() {
    for end in [End::Status(1), End::Signal(9)] {
        let mut world = World::of(vec![with_a_drawer(tab(1))]);
        click_in_the_drawer(&mut world);
        world.show(11, &["bad option"]);
        world.holder.set_the_state_of(11, State::Ended(end));
        world.settle();
        world.forget();
        world.type_text("a");
        assert_eq!(starts(&world), []);
        assert_eq!(count_of_the_shown_terminals(&world), 2);
        assert_eq!(world.rows_shown(1)[0], "bad option");
        assert!(world.labels().contains(&ENDED_AT_THE_START));
        world.press_and_let_go(named(ENTER));
        assert_eq!(starts(&world), [TerminalNumber(11)]);
        assert_eq!(world.typed(11), "");
    }
}

#[test]
fn the_box_of_a_shell_that_failed_leaves_the_rest_of_a_full_drawer_in_view() {
    let rows: Vec<String> = (1..=20).map(|number| format!("row {number}")).collect();
    for (width, height_of_a_row) in [(1_000.0, 20.0), (500.0, 16.0)] {
        let mut world = World::of(vec![with_a_drawer(tab(1))]);
        world.cell_of_the_font.height = height_of_a_row;
        let height = height_of_a_row * 20.0;
        world.change_the_window(|window| {
            window.size = Size {
                width: 200.0 + width,
                height: 30.0 + height / 0.4,
            };
        });
        let screen = world.screen_of(11, rows.iter().map(|row| row_of(row)).collect());
        world.show_the_screen(Screen {
            size: hanji_protocol::numbers::Size {
                rows: 20,
                ..screen.size
            },
            ..screen
        });
        world
            .holder
            .set_the_state_of(11, State::Ended(End::Status(1)));
        world.settle();
        let drawer = world.area_of_the_terminal(1);
        assert_eq!((drawer.width, drawer.height), (width, height));
        assert!(world.labels().contains(&ENDED_AT_THE_START));
        assert!(has_a_text_in_a_box_at_the_end_of_the_terminal(&world, 1));
        assert_eq!(world.rows_shown(1), rows);
    }
}

#[test]
fn both_boxes_of_a_low_tab_stay_in_their_terminals() {
    let mut world = World::of(vec![with_a_drawer(tab(1))]);
    world.cell_of_the_font.height = 12.0;
    world.change_the_window(|window| {
        window.size = Size {
            width: 200.0 + 400.0,
            height: 30.0 + 10.0 * 12.0,
        };
    });
    for (terminal, end) in [(10, End::Status(0)), (11, End::Status(1))] {
        world.holder.set_the_state_of(terminal, State::Ended(end));
    }
    world.settle();
    for (place, text) in [(0, AGENT_ENDED), (1, ENDED_AT_THE_START)] {
        let terminal = world.area_of_the_terminal(place);
        assert_eq!((terminal.width, terminal.height), (400.0, 60.0));
        assert!(world.labels().contains(&text));
        assert!(has_a_text_in_a_box_at_the_end_of_the_terminal(
            &world, place
        ));
    }
}

#[test]
fn a_window_that_was_closed_on_the_third_tab_shows_it_when_it_is_opened_again() {
    let mut world = World::of(tabs(3));
    world.show(30, &["third"]);
    world.press_and_let_go(command("3"));
    world.forget();
    world.change_the_window(|window| window.is_visible = false);
    world.tell(Told::TheWindowWasClosed);
    world.change_the_window(|window| window.is_visible = true);
    assert_eq!(world.shown_tab(), Some(3));
    assert_eq!(world.rows_shown(0)[0], "third");
    assert_eq!(changes(&world), NO_CHANGE);
    world.type_text("a");
    assert_eq!(world.typed(30), "a");
}
