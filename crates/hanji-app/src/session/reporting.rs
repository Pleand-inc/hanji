use std::time::{Duration, Instant};

use hanji_configuration::options::OptionKey;
use hanji_configuration::pipe::order::{BoundTo, KeyRules, Menu, Order};
use hanji_configuration::terminal::colors::{Colors, Rgb};
use hanji_protocol::numbers::{SequenceNumber, TerminalNumber};
use hanji_protocol::screen::Mode;
use hanji_protocol::viewer::{
    Colours, FromViewer, InputSource, Looking, Rgb as ToldRgb, Show, Shown, Taken,
};

use crate::keys::CSI;
use crate::menus::{TabsForTheMenu, WhatIsThere, menus};
use crate::rooms::{RoomOfATerminal, Rooms};
use crate::session::{Asked, Session};

const LONGEST_WAIT_FOR_THE_FIRST_ROWS: Duration = Duration::from_millis(100);

#[derive(Clone, PartialEq, Debug, Default)]
pub(super) struct Reported {
    menus: Option<Vec<Menu>>,
    key_rules: Option<KeyRules>,
    colours: Option<Colours>,
    shown: Option<(Vec<TerminalNumber>, Instant)>,
    rooms: Rooms,
    looking: Option<Looking>,
    terminal_with_the_focus: Option<TerminalNumber>,
    has_to_take: Vec<Taken>,
}

fn told(color: Rgb) -> ToldRgb {
    ToldRgb {
        red: color.red,
        green: color.green,
        blue: color.blue,
    }
}

pub(super) fn colours_of(colors: &Colors) -> Colours {
    Colours {
        text: told(colors.text),
        background: told(colors.background),
    }
}

impl Reported {
    pub(super) fn shows_what_arrived(
        &mut self,
        (rooms, colours): (Vec<RoomOfATerminal>, Option<Colours>),
        (has_to_take, now): (Vec<Taken>, Instant),
    ) {
        self.forget_the_holder();
        self.colours = colours;
        self.shown = Some((rooms.iter().map(|(terminal, _)| *terminal).collect(), now));
        self.rooms.note_what_is_shown(rooms);
        self.has_to_take = has_to_take;
        self.terminal_with_the_focus = None;
    }

    pub(super) fn forget_the_holder(&mut self) {
        self.colours = None;
        self.shown = None;
        self.rooms = Rooms::default();
        self.looking = None;
        self.has_to_take.clear();
    }

    pub(super) fn is_shown(&self, terminal: TerminalNumber) -> bool {
        self.shown
            .as_ref()
            .is_some_and(|(shown, _)| shown.contains(&terminal))
    }

    pub(super) fn has_to_take(&mut self, terminal: TerminalNumber, sequence: SequenceNumber) {
        self.has_to_take.push(Taken { terminal, sequence });
    }

    pub(super) fn next_change(&self) -> Option<Instant> {
        self.rooms.next_change()
    }
}

impl Session {
    pub(super) fn tell_the_holder(&mut self) {
        if self.link.is_attached() {
            self.tell_the_colours();
            if self.computer.has_told_its_tabs() {
                self.tell_what_is_shown();
                self.tell_where_the_user_looks();
            }
            self.tell_what_was_taken();
        }
        self.tell_the_programs_of_the_focus();
    }

    fn tell_the_colours(&mut self) {
        let Some(colours) = self.app.colors().as_ref().map(colours_of) else {
            return;
        };
        if self.reported.colours != Some(colours) {
            self.reported.colours = Some(colours);
            self.link.send(FromViewer::Colours(colours));
        }
    }

    fn tell_what_is_shown(&mut self) {
        let Some(window) = self.app.window() else {
            return;
        };
        let rooms = if window.is_visible {
            let Some(rooms) = self.rooms_in_the_window() else {
                return;
            };
            rooms
        } else {
            Vec::new()
        };
        let numbers: Vec<TerminalNumber> = rooms.iter().map(|(terminal, _)| *terminal).collect();
        let is_shown_already = self
            .reported
            .shown
            .as_ref()
            .map_or(numbers.is_empty(), |(shown, _)| *shown == numbers);
        if is_shown_already {
            let moment = (window.is_moving, self.now);
            for room in self.reported.rooms.new_rooms(&rooms, moment) {
                self.link.send(FromViewer::Size(room));
            }
            return;
        }
        for (number, known) in self.computer.terminals_mut() {
            if !numbers.contains(&number) {
                known.contents.forget_the_rows();
            }
        }
        let terminals = rooms.iter().map(|(terminal, room)| Shown {
            terminal: *terminal,
            room: *room,
            since: self
                .computer
                .terminal(*terminal)
                .and_then(|known| known.contents.since()),
        });
        let request = self.link.next_request();
        let show = Show {
            request,
            terminals: terminals.collect(),
        };
        self.asked.insert(request, Asked::ToShow);
        self.link.send(FromViewer::Show(show));
        self.reported.has_to_take.clear();
        self.reported.rooms.note_what_is_shown(rooms);
        self.reported.shown = Some((numbers, self.now));
    }

    fn tell_where_the_user_looks(&mut self) {
        if self.app.window().is_none() {
            return;
        }
        let looking = Looking {
            tab: self.shown,
            is_in_front: self.may_look_at_the_shown_tab(),
        };
        if self.reported.looking != Some(looking) {
            self.reported.looking = Some(looking);
            self.link.send(FromViewer::Looking(looking));
        }
    }

    fn tell_what_was_taken(&mut self) {
        if self.app.waits_until_its_picture_is_drawn() {
            return;
        }
        for taken in std::mem::take(&mut self.reported.has_to_take) {
            self.link.send(FromViewer::Taken(taken));
        }
    }

    fn tell_the_programs_of_the_focus(&mut self) {
        let knows_its_modes = |terminal: &TerminalNumber| {
            self.computer
                .terminal(*terminal)
                .is_some_and(|known| known.contents.since().is_some())
        };
        let now = self
            .focused_terminal()
            .filter(|terminal| self.may_look_at_the_shown_tab() && knows_its_modes(terminal));
        self.move_the_focus_of_the_programs(now);
    }

    pub(super) fn take_the_focus_from_the_programs(&mut self) {
        self.move_the_focus_of_the_programs(None);
    }

    fn move_the_focus_of_the_programs(&mut self, now: Option<TerminalNumber>) {
        let before = self.reported.terminal_with_the_focus;
        if before == now {
            return;
        }
        self.reported.terminal_with_the_focus = now;
        for (terminal, letter) in [(before, 'O'), (now, 'I')] {
            let asks = terminal.filter(|terminal| {
                let modes = self.forms_of(*terminal).modes;
                modes.set.hold(Mode::FocusIsReported)
            });
            if let Some(terminal) = asks {
                let bytes = format!("{CSI}{letter}").into_bytes();
                self.send_input(terminal, (InputSource::Report, bytes));
            }
        }
    }

    pub(super) fn end_of_the_wait_for_the_first_rows(&self) -> Option<Instant> {
        let (shown, since) = self.reported.shown.as_ref()?;
        let end = *since + LONGEST_WAIT_FOR_THE_FIRST_ROWS;
        let lacks_its_rows = |terminal: &TerminalNumber| {
            self.computer
                .terminal(*terminal)
                .is_some_and(|known| known.runs() && known.contents.since().is_none())
        };
        (self.link.is_attached() && self.now < end && shown.iter().any(lacks_its_rows))
            .then_some(end)
    }

    pub(super) fn tabs_for_the_menu(&self) -> TabsForTheMenu {
        let are_the_keys_taken = self.has_a_question()
            || self.elsewhere.has_an_open_panel()
            || self.opened.is_some()
            || self.field.is_some()
            || self.the_first_start_stands();
        let there_is = if are_the_keys_taken {
            WhatIsThere::NothingForAKey
        } else if !self.is_the_window_visible() {
            WhatIsThere::AWindowOutOfSight
        } else if self.shown.is_none() {
            WhatIsThere::AWindowWithoutATab
        } else {
            WhatIsThere::AShownTab
        };
        TabsForTheMenu {
            there_is,
            is_the_drawer_open: self.is_the_drawer_open(),
        }
    }

    pub(super) fn tell_the_window(&mut self) {
        let runtime = &self.configuration.runtime;
        let layers = runtime.layers();
        let menus = menus(
            runtime.is_the_default_chosen(),
            self.tabs_for_the_menu(),
            layers,
        );
        let has_a_panel = self.elsewhere.has_an_open_panel();
        let stands_the_first_start = self.the_first_start_stands();
        let takes_every_key = self.has_a_question()
            || stands_the_first_start
            || has_a_panel && !self.elsewhere.has_a_field()
            || self.are_the_settings_open
                && !has_a_panel
                && self.field.is_none()
                && self.command_palette.is_none();
        let option_is_alt = layers.options.option_key != Some(OptionKey::Characters);
        let mut bound = if self.field.is_some() || has_a_panel || stands_the_first_start {
            Vec::new()
        } else {
            layers.keys_for_the_window()
        };
        let writes_in_a_field = self.find_bar.is_some() || self.command_palette.is_some();
        if writes_in_a_field && !option_is_alt {
            bound.retain(|key| !(key.is_with_option && matches!(key.key, BoundTo::Sign(_))));
        }
        let rules = KeyRules {
            every_key_goes_to_the_app: takes_every_key,
            option_is_alt,
            bound,
        };
        if self.reported.menus.as_ref() != Some(&menus) {
            self.orders.push(Order::ShowMenus(menus.clone()));
            self.reported.menus = Some(menus);
        }
        if self.reported.key_rules.as_ref() != Some(&rules) {
            self.orders.push(Order::UseKeyRules(rules.clone()));
            self.reported.key_rules = Some(rules);
        }
    }
}
