mod acting;
mod arriving;
mod asking;
mod attention;
mod command_palette;
mod expressions;
mod finding;
mod first_start;
mod from_every_app;
mod hearing;
mod laying_out;
mod moments;
mod opened;
mod other_computers;
mod other_window;
mod pastes_into_fields;
mod person;
mod picturing;
mod pointing;
mod quick;
mod reached_by_keys;
mod reporting;
mod settings;
mod showing;
mod typing;

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::time::{Duration, Instant};

use hanji_configuration::pipe::order::Order;
use hanji_configuration::pipe::told::{Answer, MousePhase, Told};
use hanji_configuration::quick_terminal::QuickTerminalOptions;
use hanji_configuration::request::{QuestionNumber, TabRequest};
use hanji_configuration::view::{Connection, Shown, TerminalOfATab, View};
use hanji_protocol::numbers::{RequestNumber, TabNumber, TerminalNumber};
use hanji_system::Interests;

use crate::announcing::Announcing;
use crate::app::{App, Deed};
use crate::attention::Attention;
use crate::computer::Computer;
use crate::configuration::on_disk::ConfigurationOnDisk;
use crate::contents::copying::Copying;
use crate::holder::link::Link;
use crate::holder::shown::ShownHolder;
use crate::last_tab::LastTab;
use crate::menus::MenuItem;
use crate::name_field::NameField;
use crate::selecting::Selected;
use crate::session::command_palette::OpenPalette;
use crate::session::finding::FindBar;
use crate::session::first_start::FirstStart;
use crate::session::from_every_app::KeysFromEveryApp;
use crate::session::laying_out::LaidOut;
use crate::session::moments::Moments;
use crate::session::opened::{Opened, WaitsForTheFonts};
use crate::session::other_computers::OtherComputers;
use crate::session::person::Person;
use crate::session::pointing::Pointing;
use crate::session::pointing::reaching::Reached;
use crate::session::quick::QuickTerminal;
use crate::session::reached_by_keys::ReachedPlace;
use crate::session::reporting::Reported;
use crate::session::showing::FirstTab;
use crate::session::typing::Typing;
use crate::used_folders::UsedFolders;

const MOST_SLICES_OF_A_TURN: usize = 20;

#[derive(Clone, PartialEq, Debug)]
enum Asked {
    ByACommand(QuestionNumber, TabRequest),
    ForTheFirstTab(String),
    ForANewTab(String),
    ToStart(TerminalNumber),
    ForAName,
    ForAPlace,
    ForTheQuickShell,
    ToShow,
}

#[derive(Clone, PartialEq, Eq, Debug)]
struct LeftToBegin {
    first_tab: Option<FirstTab>,
    starts_every_agent: bool,
}

#[derive(Debug)]
pub struct Session {
    pub app: App,
    configuration: ConfigurationOnDisk,
    link: ShownHolder,
    elsewhere: OtherComputers,
    computer: Computer,
    last_tab: LastTab,
    used_folders: UsedFolders,
    name_of_this_computer: String,
    now: Instant,
    orders: Vec<Order>,
    asked: BTreeMap<RequestNumber, Asked>,
    waits_for_a_room: Vec<(QuestionNumber, TabRequest)>,
    shown: Option<TabNumber>,
    why_no_tab_was_opened: Option<String>,
    place_of_the_shown: Option<usize>,
    tabs_with_the_keys_in_the_drawer: BTreeSet<TabNumber>,
    agents_started_as_shown: BTreeSet<TerminalNumber>,
    laid_out: LaidOut,
    typing: Typing,
    pointing: Pointing,
    field: Option<NameField>,
    find_bar: Option<FindBar>,
    command_palette: Option<OpenPalette>,
    last_expression: u64,
    are_the_settings_open: bool,
    reached_by_the_keys: Option<ReachedPlace>,
    opened: Option<Opened>,
    waits_for_the_fonts: Option<WaitsForTheFonts>,
    selection: Option<Selected>,
    copying: Option<Copying>,
    reported: Reported,
    announcing: Announcing,
    attention: Attention,
    person: Person,
    moments: Moments,
    last_number_for_the_window: u32,
    is_lost: bool,
    has_a_configuration: bool,
    left_to_begin: LeftToBegin,
    first_start: FirstStart,
    quick: Option<QuickTerminal>,
    options_of_the_quick_terminal: Option<QuickTerminalOptions>,
    keys_from_every_app: KeysFromEveryApp,
}

impl Session {
    #[must_use]
    pub fn of(
        (configuration, link): (ConfigurationOnDisk, Link),
        (folder, name_of_this_computer): (&Path, String),
        now: Instant,
    ) -> Self {
        let mut app = App::from(now);
        app.holder_is_tried_for_the_first_time();
        Self {
            app,
            used_folders: UsedFolders::in_the_folder(folder, configuration.home()),
            configuration,
            elsewhere: OtherComputers::beside(link.anew()),
            link: ShownHolder::OfThisComputer(Box::new(link)),
            computer: Computer::default(),
            last_tab: LastTab::in_the_folder(folder),
            name_of_this_computer,
            now,
            orders: Vec::new(),
            asked: BTreeMap::new(),
            waits_for_a_room: Vec::new(),
            shown: None,
            why_no_tab_was_opened: None,
            place_of_the_shown: None,
            tabs_with_the_keys_in_the_drawer: BTreeSet::new(),
            agents_started_as_shown: BTreeSet::new(),
            laid_out: LaidOut::default(),
            typing: Typing::default(),
            pointing: Pointing::default(),
            field: None,
            find_bar: None,
            command_palette: None,
            last_expression: 0,
            are_the_settings_open: false,
            reached_by_the_keys: None,
            opened: None,
            waits_for_the_fonts: None,
            selection: None,
            copying: None,
            reported: Reported::default(),
            announcing: Announcing::default(),
            attention: Attention::default(),
            person: Person::default(),
            moments: Moments::default(),
            last_number_for_the_window: 0,
            is_lost: false,
            has_a_configuration: false,
            left_to_begin: LeftToBegin {
                first_tab: Some(FirstTab::InTheFolderOfTheOptions),
                starts_every_agent: true,
            },
            first_start: FirstStart::default(),
            quick: None,
            options_of_the_quick_terminal: None,
            keys_from_every_app: KeysFromEveryApp::default(),
        }
    }

    #[must_use]
    pub fn shown_tab(&self) -> Option<TabNumber> {
        self.shown
    }

    #[must_use]
    pub fn count_of_kept_rows(&self) -> usize {
        let searched = self.find_bar.as_ref().map_or(0, FindBar::count_of_rows);
        self.computer.count_of_kept_rows() + searched
    }

    pub fn take(&mut self, told: Told, now: Instant) {
        self.now = now;
        self.person.note(&told, now);
        if !self.loses_what_a_person_gave(&told) && !self.waits_for_its_turn(&told) {
            self.take_at_once(told);
        }
    }

    fn take_at_once(&mut self, told: Told) {
        let took_input = self.app.takes_input();
        let is_kept_from_the_app = matches!(
            &told,
            Told::Mouse(mouse) if self.is_over_why_it_has_no_holder(mouse.point)
                || self.pointing.goes_on_with_what_closed_the_palette(*mouse)
        );
        let mut pressed_in_the_app = None;
        if let Told::Mouse(mouse) = &told {
            self.keep_the_shape_of_a_press(*mouse);
            if mouse.phase == MousePhase::Press {
                self.forget_the_place_of_the_keys();
            }
            if mouse.phase == MousePhase::Press
                && let Reached::InTheApp(reached) =
                    self.reached_by_a_press_at((mouse.point, mouse.modifiers))
            {
                pressed_in_the_app = Some(reached);
            }
        }
        let deeds = if is_kept_from_the_app {
            Vec::new()
        } else {
            self.app.take(told.clone(), self.now)
        };
        for deed in deeds {
            match deed {
                Deed::Tell(order) => self.orders.push(order),
                Deed::TryTheHolder => self.try_the_holder_again(),
            }
        }
        match told {
            Told::Window(_) => {
                match (took_input, self.app.takes_input()) {
                    (true, false) => self.release_every_key(),
                    (false, true) => self.ask_what_macos_allows_for_the_settings(),
                    (true, true) | (false, false) => {}
                }
                self.follow_the_hiding_of_the_quick_terminal();
            }
            Told::Key(key) => self.take_a_key(&key),
            Told::ModifierKey(key) => self.take_a_modifier_key(key),
            Told::Text(text) => self.take_a_text(&text),
            Told::Composition(text) => self.take_a_composition(text),
            Told::Mouse(mouse) => match pressed_in_the_app {
                Some(reached) => self.pointing.let_the_app_have(mouse, reached),
                None => self.take_the_mouse(mouse),
            },
            Told::Wheel(wheel) => self.take_the_wheel(wheel),
            Told::ThePointerLeft => self.pointing.forget_the_pointer(),
            Told::Chosen(number) => {
                if let Some(item) = MenuItem::numbered(number) {
                    self.choose(item);
                }
            }
            Told::Clipboard { question, holds } => self.take_the_clipboard(question, holds),
            Told::StartedAgain {
                with_the_default_configuration: true,
            } => self.choose_the_default_in_both_windows(true),
            Told::OfTheOtherWindow(configuration) => self.follow_the_other_window(configuration),
            Told::TheKeysNotTaken(keys) => self.tell_of_the_keys_not_taken(keys),
            Told::Pressed(number) => self.press_an_element(number),
            Told::Opened(Answer { is_done: false, .. }) => {
                eprintln!("hanji-app: macOS did not open the address");
            }
            Told::ClipboardWritten(Answer { is_done: false, .. }) => {
                eprintln!("hanji-app: the clipboard was not written");
            }
            Told::TheWindowWasClosed => self.end_the_channel_of_the_closed_window(),
            Told::TheMenuEnded {
                number,
                chosen_line,
            } => self.end_the_menu(number, chosen_line),
            Told::TheFolderPanelEnded { number, folder } => {
                self.end_the_folder_panel(number, folder);
            }
            Told::AskedForTheMenuOf(number) => self.open_the_menu_of(number),
            Told::WhatMacosAllows(allowed) => self.attention.take_what_macos_allows(allowed),
            Told::TheFontsOfOneWidth(families) => self.open_the_menu_of_the_fonts(families),
            Told::TheNotificationWasClicked(number) => self.go_to_the_tab_that_called(number),
            Told::TheNotificationWasGiven(Answer { is_done: false, .. }) => {
                eprintln!("hanji-app: macOS did not take a notification");
            }
            Told::StartedAgain {
                with_the_default_configuration: false,
            }
            | Told::Opened(_)
            | Told::ClipboardWritten(_)
            | Told::TheNotificationWasGiven(_)
            | Told::Drawn(_)
            | Told::Metrics(_) => {}
        }
        if self.command_palette.is_none() {
            self.show_the_palette_to_the_configuration();
        }
    }

    pub fn advance(&mut self, now: Instant) {
        self.now = now;
        self.take_what_waited();
        for happened in self.link.advance(now) {
            self.take_what_happened(happened);
        }
        self.advance_the_others();
        self.settle();
        self.advance_the_configuration();
        self.settle();
        self.show_the_shape_of_the_mouse();
        self.give_the_channel_what_is_to_send();
    }

    pub fn leave_once_it_has_sent(self, by: Instant) {
        self.link.leave_once_it_has_sent(by);
    }

    fn may_draw_a_frame(&self) -> bool {
        self.app.takes_a_picture() || self.laid_out.waits_for_the_trees
    }

    fn advance_the_configuration(&mut self) {
        for _ in 0..MOST_SLICES_OF_A_TURN {
            if self.may_draw_a_frame() {
                self.configuration.runtime.a_frame_is_due();
            }
            self.start_a_function_of_a_moment();
            for effect in self.configuration.advance(self.now) {
                self.carry_out(effect);
            }
            self.show_the_view_to_the_configuration();
            let runtime = &self.configuration.runtime;
            let has_work = runtime.has_work() || self.has_a_function_to_start();
            if !has_work || runtime.is_inside_an_evaluation() {
                break;
            }
        }
        for failure in self.configuration.failures() {
            eprintln!("hanji-app: {failure}");
        }
    }

    fn show_the_view_to_the_configuration(&mut self) {
        let view = self.view();
        if view != *self.configuration.runtime.view() {
            self.configuration.runtime.set_the_view(view);
        }
        let search = self.search();
        self.configuration.runtime.set_the_search(search);
        self.show_the_palette_to_the_configuration();
        let notifications = self.notifications_for_the_settings();
        self.configuration.runtime.set_the_settings(notifications);
        let person = self.person_at_the_window();
        self.configuration.runtime.set_the_person(person);
        let folders = self.folders_of_the_first_start();
        self.configuration
            .runtime
            .set_the_folders_to_start_in(folders);
    }

    #[must_use]
    pub fn view(&self) -> View {
        let window = self.app.window();
        let before = self.configuration.runtime.view();
        View {
            tabs: self.computer.viewed_tabs(),
            selected: self.shown,
            focus: self.focus(),
            size: window.map_or(before.size, |window| window.size),
            is_active: window.is_some_and(|window| window.is_active),
            appearance: window.map_or(before.appearance, |window| window.appearance),
            connection: if self.link.takes_input() {
                Connection::Attached
            } else {
                Connection::Lost
            },
            device: self.name_of_the_shown_computer(),
            font_size: self.app.fonts.size(),
            used_folders: self.used_folders.last_first().to_vec(),
            shows_another_computer: !self.shows_this_computer(),
            folder_of_the_configuration: before.folder_of_the_configuration.clone(),
            first_file: before.first_file.clone(),
            is_the_quick_terminal: self.is_the_quick_terminal(),
            shown: if self.are_the_settings_open {
                Shown::Settings
            } else {
                Shown::Terminals
            },
        }
    }

    fn settle(&mut self) {
        self.keep_a_tab_shown();
        self.follow_the_first_start();
        self.close_the_palette_for_what_waits();
        self.close_the_find_bar_of_another_terminal();
        self.advance_the_finding();
        self.show_the_view_to_the_configuration();
        self.lay_out();
        self.keep_the_field();
        self.end_the_composition_before_a_question();
        self.give_way_to_a_question();
        self.ask_what_waited_for_a_room();
        self.start_what_is_due();
        self.act_on_the_mouse_that_waits();
        self.advance_a_held_drag();
        self.move_the_list_under_a_drag();
        self.show_the_address_under_the_pointer();
        self.tell_the_holder();
        self.read_the_history();
        self.tell_the_window();
        self.call_for_the_person();
        self.draw_the_scene();
    }

    fn focus(&self) -> TerminalOfATab {
        let in_the_drawer = self.shown.is_some_and(|tab| {
            self.tabs_with_the_keys_in_the_drawer.contains(&tab)
                && self
                    .computer
                    .terminal_of(tab, TerminalOfATab::Drawer)
                    .is_some()
        });
        if in_the_drawer {
            TerminalOfATab::Drawer
        } else {
            TerminalOfATab::Agent
        }
    }

    #[must_use]
    pub fn focused_terminal(&self) -> Option<TerminalNumber> {
        if self.is_the_quick_terminal() {
            return self.quick_terminal();
        }
        self.computer.terminal_of(self.shown?, self.focus())
    }

    fn next_number_for_the_window(&mut self) -> u32 {
        self.last_number_for_the_window = self.last_number_for_the_window.wrapping_add(1);
        self.last_number_for_the_window
    }

    pub fn orders_due(&mut self, now: Instant) -> Vec<Order> {
        self.now = now;
        let mut orders = std::mem::take(&mut self.orders);
        orders.extend(self.app.orders_due(now));
        orders
    }

    pub fn interests(&self) -> Interests {
        let mut interests = self.link.interests();
        interests.extend(self.elsewhere.interests());
        if let Some(watching) = self.configuration.watching() {
            interests.wait_to_read(watching);
        }
        interests
    }

    fn has_work(&self) -> bool {
        let runtime = &self.configuration.runtime;
        runtime.has_work()
            || runtime.wants_a_frame() && self.may_draw_a_frame()
            || self.has_a_function_to_start()
            || !self.typing.what_waited.is_empty()
    }

    #[must_use]
    pub fn longest_wait(&self, now: Instant) -> Option<Duration> {
        if self.has_work() {
            return Some(Duration::ZERO);
        }
        [
            self.app.next_change(now),
            self.configuration.next_change(),
            self.link.next_change(),
            self.elsewhere.next_change(now),
            self.reported.next_change(),
            self.pointing.next_change(),
            self.attention.next_change(),
            self.end_of_the_wait_for_the_first_rows(),
            self.end_of_the_wait_for_what_is_searched(),
            self.end_of_the_answer_before(now),
            self.end_of_what_holds_a_function_back(),
        ]
        .into_iter()
        .flatten()
        .min()
        .map(|change| change.saturating_duration_since(now))
    }
}
