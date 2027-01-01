#![cfg(test)]

use hanji_configuration::pipe::order::{Order, ShapeOfTheMouse};
use winsafe::prelude::Handle;
use winsafe::{GetCursorPos, HINSTANCE, HWND, IdIdcStr, co};

use super::stage::wait_until;

#[derive(Clone, Copy, Debug)]
pub struct Shape {
    given: ShapeOfTheMouse,
    pub cursor: co::IDC,
}

pub const ARROW: Shape = Shape {
    given: ShapeOfTheMouse::Arrow,
    cursor: co::IDC::ARROW,
};
pub const HAND: Shape = Shape {
    given: ShapeOfTheMouse::Hand,
    cursor: co::IDC::HAND,
};
pub const TEXT: Shape = Shape {
    given: ShapeOfTheMouse::Text,
    cursor: co::IDC::IBEAM,
};

pub fn order_to_show(shape: Shape) -> Vec<u8> {
    Order::ShowTheMouseAs(shape.given).message().unwrap()
}

pub fn address_of(cursor: co::IDC) -> usize {
    let mut of_windows = HINSTANCE::NULL.LoadCursor(IdIdcStr::Idc(cursor)).unwrap();
    of_windows.leak().ptr().addr()
}

pub fn window_under_the_pointer() -> Option<HWND> {
    HWND::WindowFromPoint(GetCursorPos().unwrap())
}

pub fn until_it_stands_under_the_pointer(shape: Shape) {
    let awaited = address_of(shape.cursor);
    let stands_there = wait_until(|| {
        window_under_the_pointer()
            .is_some_and(|window| window.GetClassLongPtr(co::GCLP::HCURSOR) == awaited)
    });
    assert!(stands_there, "{shape:?} never stood under the pointer");
}
