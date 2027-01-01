use hanji_configuration::definitions::Order as Command;
use hanji_configuration::folders::THE_HOME;
use hanji_configuration::menu::MenuEntry;
use hanji_configuration::pipe::order::{FolderPanel, LineToChoose, Order};
use hanji_configuration::pipe::shape::{Area, Point};
use hanji_configuration::request::CameFrom;
use hanji_lisp::Data;
use hanji_protocol::numbers::TerminalNumber;

use crate::menus::{ITEMS_FOR_THE_TEXT, MenuItem};
use crate::session::Session;
use crate::used_folders::{named_from_the_home, path_of};

const OPEN: &str = "열기";

#[derive(Clone, PartialEq, Debug)]
enum WhatIsOpen {
    AMenu(Vec<MenuEntry>),
    AMenuForTheTextOf(TerminalNumber, Vec<MenuItem>),
    TheFolderPanel(Command),
}

#[derive(Clone, PartialEq, Debug)]
pub(super) struct Opened {
    number: u32,
    what: WhatIsOpen,
}

#[derive(Clone, PartialEq, Debug)]
pub(super) struct WaitsForTheFonts {
    command: Command,
    came_from: CameFrom,
}

fn line_of(entry: &MenuEntry) -> LineToChoose {
    match entry {
        MenuEntry::Item { text, .. } => LineToChoose::Item(text.clone()),
        MenuEntry::Title(text) => LineToChoose::Title(text.clone()),
        MenuEntry::Line => LineToChoose::Separator,
    }
}

impl Session {
    pub(super) fn is_a_menu_open_or_asked_for(&self) -> bool {
        self.opened.is_some() || self.waits_for_the_fonts.is_some()
    }

    fn number_of_what_opens(&mut self, what: WhatIsOpen) -> u32 {
        self.close_what_is_open();
        self.end_the_composition();
        self.release_every_key();
        self.pointing.lose_the_releases_to_what_opens();
        let number = self.next_number_for_the_window();
        self.opened = Some(Opened { number, what });
        number
    }

    pub(super) fn open_a_menu(&mut self, entries: Vec<MenuEntry>, came_from: CameFrom) {
        if self.has_a_question() {
            return;
        }
        let at_the_pointer = match came_from {
            CameFrom::AClick => self.pointing.point,
            CameFrom::TheMenuBar | CameFrom::Elsewhere => None,
        };
        let corner_of = |area: Area| Point {
            x: area.x,
            y: area.y,
        };
        let under_the_reached_place = || {
            let area = self.place_reached_by_the_keys()?.area;
            Some(Point {
                x: area.x,
                y: area.y + area.height,
            })
        };
        let point = at_the_pointer
            .or_else(under_the_reached_place)
            .or_else(|| self.app.place_of_the_terminals.map(corner_of))
            .unwrap_or_default();
        let lines = entries.iter().map(line_of).collect();
        let number = self.number_of_what_opens(WhatIsOpen::AMenu(entries));
        self.orders.push(Order::OpenAMenu {
            number,
            point,
            lines,
        });
    }

    pub(super) fn open_a_menu_for_the_text_of(&mut self, terminal: TerminalNumber) {
        let is_text_selected = self
            .selection
            .is_some_and(|selected| selected.terminal == terminal);
        let items: Vec<MenuItem> = ITEMS_FOR_THE_TEXT
            .into_iter()
            .filter(|item| *item != MenuItem::Copy || is_text_selected)
            .collect();
        let tabs = self.tabs_for_the_menu();
        let lines = items
            .iter()
            .map(|item| LineToChoose::Item(item.title(tabs).to_owned()))
            .collect();
        let point = self.pointing.point.unwrap_or_default();
        let number = self.number_of_what_opens(WhatIsOpen::AMenuForTheTextOf(terminal, items));
        self.orders.push(Order::OpenAMenu {
            number,
            point,
            lines,
        });
    }

    pub(super) fn ask_for_the_fonts(&mut self, command: Command, came_from: CameFrom) {
        self.close_what_is_open();
        self.waits_for_the_fonts = Some(WaitsForTheFonts { command, came_from });
        self.orders.push(Order::AskForTheFontsOfOneWidth);
    }

    pub(super) fn open_the_menu_of_the_fonts(&mut self, families: Vec<String>) {
        let Some(WaitsForTheFonts { command, came_from }) = self.waits_for_the_fonts.take() else {
            return;
        };
        let entries = families.into_iter().map(|family| MenuEntry::Item {
            text: family.clone(),
            order: command.clone().with(Data::Text(family)),
        });
        self.open_a_menu(entries.collect(), came_from);
    }

    pub(super) fn open_the_folder_panel(&mut self, text: String, command: Command) {
        if self.has_a_question() {
            return;
        }
        let folder = self
            .shown
            .and_then(|tab| self.computer.tab(tab))
            .map_or(THE_HOME, |tab| tab.folder.as_str());
        let begins_at = path_of(folder, self.configuration.home());
        let begins_at = begins_at.to_string_lossy().into_owned();
        let number = self.number_of_what_opens(WhatIsOpen::TheFolderPanel(command));
        self.orders.push(Order::OpenTheFolderPanel(FolderPanel {
            number,
            text,
            button: OPEN.to_owned(),
            begins_at,
        }));
    }

    pub(super) fn close_what_is_open(&mut self) {
        self.waits_for_the_fonts = None;
        if let Some(Opened { number, .. }) = self.opened.take() {
            self.orders.push(Order::CloseWhatIsOpen { number });
        }
    }

    fn take_the_end_of(&mut self, number: u32) -> Option<WhatIsOpen> {
        self.opened
            .take_if(|opened| opened.number == number)
            .map(|opened| opened.what)
    }

    pub(super) fn end_the_menu(&mut self, number: u32, chosen_line: Option<u32>) {
        let ended = self.take_the_end_of(number);
        let Some(line) = chosen_line.and_then(|line| usize::try_from(line).ok()) else {
            return;
        };
        match ended {
            Some(WhatIsOpen::AMenu(entries)) => {
                if let Some(MenuEntry::Item { order, .. }) = entries.into_iter().nth(line) {
                    self.configuration.runtime.run_a_click(order);
                }
            }
            Some(WhatIsOpen::AMenuForTheTextOf(terminal, items)) => {
                let has_the_keyboard = self.focused_terminal() == Some(terminal);
                if let Some(item) = items.get(line).filter(|_| has_the_keyboard) {
                    self.choose(*item);
                }
            }
            Some(WhatIsOpen::TheFolderPanel(_)) | None => {}
        }
    }

    pub(super) fn end_the_folder_panel(&mut self, number: u32, folder: Option<String>) {
        let Some(WhatIsOpen::TheFolderPanel(command)) = self.take_the_end_of(number) else {
            return;
        };
        if let Some(folder) = folder {
            let folder = named_from_the_home(&folder, self.configuration.home());
            self.configuration
                .runtime
                .run(command.with(Data::Text(folder)));
        }
    }

    pub(super) fn open_the_menu_of(&mut self, number: u32) {
        if self.app.told_elements_show(self.link.chosen())
            && !self.has_a_question()
            && !self.elsewhere.has_an_open_panel()
            && let Some(command) = self.app.told_menu_of(number)
        {
            self.configuration.runtime.run(command);
        }
    }

    pub(super) fn give_way_to_a_question(&mut self) {
        if self.has_a_question() {
            self.close_what_is_open();
            self.end_the_drag_of_a_tab();
        }
    }
}
