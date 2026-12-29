#![cfg(test)]

use hanji_configuration::pipe::shape::Size;
use hanji_protocol::numbers::{Room, Size as SizeOfATerminal};
use hanji_protocol::tabs::TabChange;
use hanji_protocol::terminal::State;
use hanji_protocol::viewer::FromViewer;

use crate::holder_of_a_test::HolderOfATest;
use crate::pressed_keys::command;
use crate::world::{COLUMNS, ROWS, World, tab, tabs, with_a_drawer};

const ROWS_OF_THE_DRAWER: u16 = 11;

type RoomOfATest = (u64, u16, u16);

fn room_of(columns: u16, rows: u16) -> Room {
    Room {
        size: SizeOfATerminal { columns, rows },
        width_of_a_cell: 20,
        height_of_a_cell: 40,
    }
}

pub fn new_rooms(world: &World) -> Vec<RoomOfATest> {
    world
        .holder
        .heard
        .iter()
        .filter_map(|message| {
            if let FromViewer::Size(new) = message {
                let size = new.room.size;
                Some((new.terminal.0, size.columns, size.rows))
            } else {
                None
            }
        })
        .collect()
}

pub fn rooms_of_the_shown(world: &World) -> Vec<RoomOfATest> {
    world
        .holder
        .heard
        .iter()
        .filter_map(|message| {
            if let FromViewer::Show(show) = message {
                Some(show.terminals.iter().map(|shown| {
                    let size = shown.room.size;
                    (shown.terminal.0, size.columns, size.rows)
                }))
            } else {
                None
            }
        })
        .flatten()
        .collect()
}

fn asked_with_a_room(world: &World) -> Vec<Room> {
    world
        .holder
        .heard
        .iter()
        .filter_map(|message| {
            if let FromViewer::ChangeTabs(asked) = message {
                if let TabChange::Open(opening) = &asked.change {
                    return Some(opening.room);
                }
                if let TabChange::OpenDrawer { room, .. } = &asked.change {
                    return Some(*room);
                }
            }
            if let FromViewer::Start(start) = message {
                return Some(start.room);
            }
            None
        })
        .collect()
}

fn drag_the_edge(world: &mut World, columns: u8) {
    for _ in 0..columns {
        world.change_the_window(|window| {
            window.is_moving = true;
            window.size.width += 10.0;
        });
        world.wait(20);
    }
}

#[test]
fn the_room_of_a_shown_terminal_alone_is_told_when_the_window_changes() {
    let mut world = World::of(tabs(2));
    world.forget();
    world.change_the_window(|window| window.size.width += 20.0);
    assert_eq!(new_rooms(&world), [(10, COLUMNS + 2, ROWS)]);
    world.forget();
    world.press_and_let_go(command("2"));
    assert_eq!(rooms_of_the_shown(&world), [(20, COLUMNS + 2, ROWS)]);
}

#[test]
fn a_taller_window_has_more_rows_and_less_than_a_cell_changes_nothing() {
    let mut world = World::of(tabs(1));
    world.forget();
    world.change_the_window(|window| window.size.height += 60.0);
    assert_eq!(new_rooms(&world), [(10, COLUMNS, ROWS + 3)]);
    world.forget();
    world.change_the_window(|window| window.size.width += 5.0);
    assert_eq!(new_rooms(&world), []);
}

#[test]
fn a_new_size_of_the_cells_in_pixels_is_told() {
    let mut world = World::of(tabs(1));
    world.forget();
    world.change_the_window(|window| window.scale = 1.0);
    let rooms: Vec<Room> = world
        .holder
        .heard
        .iter()
        .filter_map(|message| {
            if let FromViewer::Size(new) = message {
                Some(new.room)
            } else {
                None
            }
        })
        .collect();
    let room = Room {
        width_of_a_cell: 10,
        height_of_a_cell: 20,
        ..room_of(COLUMNS, ROWS)
    };
    assert_eq!(rooms, [room]);
}

#[test]
fn a_new_tab_has_the_room_of_an_agent_terminal_without_a_drawer() {
    let mut world = World::of(vec![with_a_drawer(tab(1))]);
    world.forget();
    world.press_and_let_go(command("t"));
    assert_eq!(asked_with_a_room(&world), [room_of(COLUMNS, ROWS)]);
}

#[test]
fn the_agents_that_start_at_once_have_the_room_of_the_shown_one() {
    let mut holder = HolderOfATest::with(tabs(3));
    for number in [10, 20, 30] {
        holder.set_the_state_of(number, State::NotStarted);
    }
    let world = World::with(holder, "(set-options! :start-agents :at-once)");
    let rooms = [room_of(COLUMNS, ROWS); 3];
    assert_eq!(asked_with_a_room(&world), rooms);
}

#[test]
fn a_drawer_in_the_background_has_the_room_that_it_would_have() {
    let mut world = World::of(tabs(2));
    world.forget();
    world.press_and_let_go(command("b"));
    let room = room_of(COLUMNS, ROWS_OF_THE_DRAWER);
    assert_eq!(asked_with_a_room(&world), [room]);
}

#[test]
fn a_drag_without_a_pause_tells_one_room_at_its_end() {
    let mut world = World::of(tabs(1));
    world.forget();
    drag_the_edge(&mut world, 30);
    assert_eq!(new_rooms(&world), []);
    world.change_the_window(|window| window.is_moving = false);
    assert_eq!(new_rooms(&world), [(10, COLUMNS + 30, ROWS)]);
}

#[test]
fn a_pause_in_a_drag_tells_a_room_of_its_own() {
    let mut world = World::of(tabs(1));
    world.forget();
    drag_the_edge(&mut world, 10);
    world.wait(100);
    drag_the_edge(&mut world, 10);
    world.change_the_window(|window| window.is_moving = false);
    let expected = [(10, COLUMNS + 10, ROWS), (10, COLUMNS + 20, ROWS)];
    assert_eq!(new_rooms(&world), expected);
}

#[test]
fn the_rooms_of_an_opened_drawer_are_told_without_a_wait() {
    let mut world = World::of(tabs(1));
    world.forget();
    world.press_and_let_go(command("j"));
    world.tell_the_tabs(vec![with_a_drawer(tab(1))]);
    let expected = [
        (10, COLUMNS, ROWS - ROWS_OF_THE_DRAWER),
        (11, COLUMNS, ROWS_OF_THE_DRAWER),
    ];
    assert_eq!(rooms_of_the_shown(&world), expected);
    assert_eq!(new_rooms(&world), []);
}

#[test]
fn a_room_has_at_most_1000_columns_and_500_rows() {
    let mut world = World::of(tabs(1));
    world.forget();
    world.change_the_window(|window| {
        window.size = Size {
            width: 11_200.0,
            height: 11_030.0,
        };
    });
    assert_eq!(new_rooms(&world), [(10, 1_000, 500)]);
}
