use hanji_configuration::pipe::order::{Menu, MenuEntry, MenuLine};
use winsafe::{BmpPtrStr, HMENU, HWND, IdMenu, SysResult, co};

use crate::choosing::text_of_an_item;
use crate::menus_of_the_app::{number_in_the_menu, text_with_its_key};

#[derive(Default)]
pub struct MenuOfTheWindow {
    waiting: Option<Vec<Menu>>,
    is_a_menu_open: bool,
}

impl MenuOfTheWindow {
    pub fn hold(&mut self, menus: Vec<Menu>, window: &HWND) {
        self.waiting = Some(menus);
        self.write_what_waits(window);
    }

    pub fn a_menu_opened(&mut self) {
        self.is_a_menu_open = true;
    }

    pub fn a_menu_ended(&mut self, window: &HWND) {
        self.is_a_menu_open = false;
        self.write_what_waits(window);
    }

    fn write_what_waits(&mut self, window: &HWND) {
        if !self.is_a_menu_open
            && let Some(menus) = self.waiting.take()
        {
            write(&menus, window).unwrap_or_else(drop);
        }
    }
}

fn write(menus: &[Menu], window: &HWND) -> SysResult<()> {
    let as_windows_gives_it = window
        .GetSystemMenu(true)
        .or_else(|| window.GetSystemMenu(false));
    let Some(of_the_window) = as_windows_gives_it else {
        return Ok(());
    };
    of_the_window.AppendMenu(co::MF::SEPARATOR, IdMenu::None, BmpPtrStr::None)?;
    for menu in menus {
        let of_the_app = HMENU::CreatePopupMenu()?;
        for line in &menu.lines {
            append(line, &of_the_app)?;
        }
        of_the_window.AppendMenu(
            co::MF::POPUP,
            IdMenu::Menu(&of_the_app),
            BmpPtrStr::from_str(&text_of_an_item(&menu.title)),
        )?;
    }
    Ok(())
}

fn append(line: &MenuLine, menu: &HMENU) -> SysResult<()> {
    match line {
        MenuLine::Separator => menu.AppendMenu(co::MF::SEPARATOR, IdMenu::None, BmpPtrStr::None),
        MenuLine::Entry(entry) => number_in_the_menu(entry.number).map_or(Ok(()), |number| {
            menu.AppendMenu(
                state_of(entry),
                IdMenu::Id(number),
                BmpPtrStr::from_str(&text_with_its_key(entry)),
            )
        }),
    }
}

fn state_of(entry: &MenuEntry) -> co::MF {
    let mark = if entry.is_checked {
        co::MF::CHECKED
    } else {
        co::MF::UNCHECKED
    };
    let color = if entry.is_enabled {
        co::MF::ENABLED
    } else {
        co::MF::GRAYED
    };
    co::MF::STRING | mark | color
}
