#![cfg(test)]

use hanji_configuration::pipe::order::{Act, Order};
use hanji_configuration::pipe::shape::{Point, Size};
use hanji_protocol::numbers::{RequestNumber, TerminalNumber};
use hanji_protocol::terminal::{End, State};
use hanji_protocol::viewer::FromViewer;

use crate::holder_of_a_test::HolderOfATest;
use crate::world::{CELL, World};

pub const SHELL: u64 = 90;
const MARGIN_AS_SHIPPED: f32 = 8.0;
pub const MILLISECONDS_AFTER_WHICH_A_START_HAS_NOT_FAILED: u64 = 2_100;
pub const WHOLE_ROOM: Size = Size {
    width: 600.0,
    height: 560.0,
};

pub fn holder_that_starts_the_shell() -> HolderOfATest {
    let mut holder = HolderOfATest::with(Vec::new());
    holder.quick_shell = Some(TerminalNumber(SHELL));
    holder
}

pub fn not_attached(holder: HolderOfATest, user: &str) -> World {
    let mut world = World::unattached_as_shipped(holder);
    if !user.is_empty() {
        world.write_the_configuration_of_the_user(user);
    }
    world.start_the_app_of_the_quick_terminal();
    world.window.size = WHOLE_ROOM;
    world.window.is_visible = false;
    world.window.is_active = false;
    world
}

pub fn hidden(holder: HolderOfATest, user: &str) -> World {
    let mut world = not_attached(holder, user);
    world.begin_the_holder();
    world.show_the_window();
    world
}

pub fn shown_with(user: &str) -> World {
    let mut world = hidden(holder_that_starts_the_shell(), user);
    show(&mut world);
    world.show(SHELL, &["$"]);
    world.forget();
    world
}

pub fn shown() -> World {
    shown_with("")
}

pub fn show(world: &mut World) {
    world.change_the_window(|window| {
        window.is_visible = true;
        window.is_active = true;
    });
}

pub fn hide(world: &mut World) {
    world.change_the_window(|window| {
        window.is_visible = false;
        window.is_active = false;
    });
}

pub fn requests(world: &World) -> Vec<RequestNumber> {
    world
        .holder
        .heard
        .iter()
        .filter_map(|message| {
            if let FromViewer::OpenQuickTerminal(open) = message {
                Some(open.request)
            } else {
                None
            }
        })
        .collect()
}

pub fn end(world: &mut World, end: End) {
    world.holder.set_the_state_of(SHELL, State::Ended(end));
    world.settle();
}

pub fn is_to_be_hidden(world: &World) -> bool {
    world.has_told(&Order::Act(Act::CloseTheWindow))
}

pub fn in_the_cell(column: u16, row: u16) -> Point {
    Point {
        x: MARGIN_AS_SHIPPED + (f32::from(column) + 0.5) * CELL.width,
        y: (f32::from(row) + 0.5) * CELL.height,
    }
}
