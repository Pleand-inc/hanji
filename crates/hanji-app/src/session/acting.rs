use std::mem;

use hanji_configuration::pipe::configuration::ConfigurationOfAWindow;
use hanji_configuration::pipe::order::{Act as ActOfTheWindow, OpeningOfTheWindow, Order};
use hanji_configuration::pipe::told::{Key, KeyPhase, Letters, Modifiers};
use hanji_configuration::request::{
    Act, Effect, EndOfTheRows, LastingNotice, Notice, QuestionNumber, TabRequest, Typed,
};
use hanji_configuration::view::TerminalOfATab;
use hanji_protocol::answer::{Outcome, Refusal};
use hanji_protocol::numbers::{TabNumber, TerminalNumber};
use hanji_protocol::tabs::{Opening, TabChange};
use hanji_protocol::viewer::InputSource;

use crate::contents::{Contents, Edge};
use crate::keys::table::CODE_OF_ENTER;
use crate::keys::{bytes_of, bytes_of_a_text};
use crate::name_field::NameField;
use crate::notices::LastingState;
use crate::session::{Asked, Session};

const LETTER_OF_ENTER: &str = "\r";

fn state_of(notice: LastingNotice) -> LastingState {
    match notice {
        LastingNotice::ConfigurationFailed => LastingState::ConfigurationFailed,
        LastingNotice::PartFailed => LastingState::PartFailed,
        LastingNotice::LinesLeftOut => LastingState::LinesLeftOut,
    }
}

fn enter() -> Key {
    let letter = || LETTER_OF_ENTER.to_owned();
    Key {
        phase: KeyPhase::Press,
        code: CODE_OF_ENTER,
        modifiers: Modifiers::default(),
        text: String::new(),
        letters: Letters {
            given: letter(),
            without_modifiers: letter(),
            with_shift: letter(),
            with_command: letter(),
        },
    }
}

impl Session {
    pub(super) fn carry_out(&mut self, effect: Effect) {
        match effect {
            Effect::Ask { question, request } => self.ask_the_holder(question, request),
            Effect::Do(act) => self.act(act),
            Effect::DoInAMoment(act) => {
                let before = self.has_the_keys();
                self.act(act);
                self.note_what_a_moment_changed(before);
            }
            Effect::OpenAMenu { entries, came_from } => self.open_a_menu(entries, came_from),
            Effect::OpenTheFolderPanel { text, order } => self.open_the_folder_panel(text, order),
            Effect::OpenTheMenuOfTheFonts { order, came_from } => {
                self.ask_for_the_fonts(order, came_from);
            }
            Effect::Tell(notice) => self.tell_of(notice),
            Effect::TheExpressionEnded(ended) => self.take_the_end_of_an_expression(*ended),
            Effect::CameIntoForce { origin, .. } => {
                if origin.is_of_the_person() {
                    self.go_over_the_relay_of_the_person();
                }
                self.close_what_is_open();
                self.moments.drop_what_waits();
                self.ask_by_the_configuration_in_force();
                let options = &self.configuration.runtime.layers().options;
                let opening = OpeningOfTheWindow {
                    fills_its_screen: options.start_maximised == Some(true),
                };
                self.app.describe(options.description());
                self.app.motion.wake(self.now);
                let had_one_before = mem::replace(&mut self.has_a_configuration, true);
                if !had_one_before {
                    self.orders.push(Order::OpenTheWindow(opening));
                }
                self.have_the_quick_terminal_use_its_options();
                self.have_the_keys_taken_from_every_app();
            }
            Effect::LetTheOtherWindowReadIt => {
                self.tell_the_other_window(ConfigurationOfAWindow::ReadsTheFilesAgain);
            }
            Effect::Log(_) | Effect::ReadTheConfigurationAgain | Effect::AskTheFolder { .. } => {}
        }
    }

    pub(super) fn tell_that_no_tab_was_opened(&mut self, why: String) {
        let shows_no_tab = self.shown.is_none() && !self.is_the_quick_terminal();
        if shows_no_tab {
            self.why_no_tab_was_opened = Some(why.clone());
        }
        if !shows_no_tab || self.are_the_terminals_covered() {
            self.app.notices.tell_what_happened(why, self.now);
        }
    }

    pub(super) fn tell_of(&mut self, notice: Notice) {
        let notices = &mut self.app.notices;
        match notice {
            Notice::Happened(text) => notices.tell_what_happened(text, self.now),
            Notice::NoTabWasOpened(text) => self.tell_that_no_tab_was_opened(text),
            Notice::Lasts(state, text) => notices.tell_that_it_failed_again(state_of(state), text),
            Notice::Ended(state) => notices.tell_that_it_ended(state_of(state)),
        }
    }

    pub(super) fn change_for(&self, request: &TabRequest) -> Option<TabChange> {
        Some(match request.clone() {
            TabRequest::Open {
                folder,
                folder_source: _,
                start,
                resume,
            } => TabChange::Open(Opening {
                folder,
                start,
                resume,
                room: self.room_for(TerminalOfATab::Agent, false)?,
                only_when_there_is_none: false,
            }),
            TabRequest::Close { tab, is_confirmed } => TabChange::Close { tab, is_confirmed },
            TabRequest::Move { tab, place_from_1 } => TabChange::Move { tab, place_from_1 },
            TabRequest::Name { tab, name } => TabChange::Name { tab, name },
            TabRequest::OpenDrawer(tab) => TabChange::OpenDrawer {
                tab,
                room: self.room_for(TerminalOfATab::Drawer, true)?,
            },
            TabRequest::CloseDrawer(tab) => TabChange::CloseDrawer { tab },
        })
    }

    fn ask_the_holder(&mut self, question: QuestionNumber, request: TabRequest) {
        if let Some(change) = self.change_for(&request) {
            self.ask_for_a_change(change, Asked::ByACommand(question, request));
            return;
        }
        if self.app.window().is_some() && !self.app.fonts.are_measured() {
            self.waits_for_a_room.push((question, request));
            return;
        }
        let refused = Outcome::Refused(Refusal::SizeRefused);
        self.configuration
            .runtime
            .take_the_answer((question, refused), self.now);
    }

    pub(super) fn ask_what_waited_for_a_room(&mut self) {
        for (question, request) in mem::take(&mut self.waits_for_a_room) {
            self.ask_the_holder(question, request);
        }
    }

    fn act(&mut self, act: Act) {
        match act {
            Act::ShowTheTab(tab) => self.go_to_the_tab(tab),
            Act::ShowTheNewTab(tab) => self.show_the_tab_that_the_person_opened(tab),
            Act::StartIn { folder, is_kept } => self.start_in(folder, is_kept),
            Act::GiveTheKeysTo(which) => self.give_the_keys_to(which),
            Act::Copy => self.copy(),
            Act::Paste => self.paste(),
            Act::ScrollBy(rows) => self.scroll(|contents| contents.scroll_by(rows)),
            Act::ScrollTo(EndOfTheRows::Start) => {
                self.scroll(|contents| contents.scroll_to(Edge::Start));
            }
            Act::ScrollTo(EndOfTheRows::End) => {
                self.scroll(|contents| contents.scroll_to(Edge::End));
            }
            Act::SetTheSizeOfTheFont(size) => self.app.fonts.set_the_size(size),
            Act::GoBackToTheDescribedSize => self.app.fonts.go_back_to_the_described_size(),
            Act::EditTheNameOf(tab) => self.edit_the_name_of(tab),
            Act::OpenTheFindBar => self.open_the_find_bar(),
            Act::OpenOrCloseTheCommandPalette => self.open_or_close_the_command_palette(),
            Act::OpenOrCloseTheSettings => self.open_or_close_the_settings(),
            Act::CloseTheSettings => self.close_the_settings(),
            Act::OpenTheFirstFile => {
                let path = self.configuration.path_of_the_first_file();
                let path = path.to_string_lossy().into_owned();
                self.orders.push(Order::OpenAsPlainText(path));
            }
            Act::CloseTheWindow => self.orders.push(Order::Act(ActOfTheWindow::CloseTheWindow)),
            Act::ShowOrHideTheQuickTerminal => self.show_or_hide_the_quick_terminal(),
            Act::Type { terminal, pieces } => self.type_the_pieces(terminal, pieces),
        }
    }

    fn scroll(&mut self, scroll: impl FnOnce(&mut Contents) -> bool) {
        let focused = self
            .focused_terminal()
            .filter(|_| !self.are_the_settings_open && !self.the_first_start_stands());
        if let Some(known) = focused.and_then(|number| self.computer.terminal_mut(number)) {
            scroll(&mut known.contents);
        }
    }

    fn type_the_pieces(&mut self, terminal: TerminalNumber, pieces: Vec<Typed>) {
        let forms = self.forms_of(terminal);
        for piece in pieces {
            let bytes = match piece {
                Typed::Text(text) => bytes_of_a_text(&text, forms.modes),
                Typed::Enter => bytes_of(&enter(), forms),
            };
            self.send_input(terminal, (InputSource::Typed, bytes));
        }
        self.bring_the_view_back(terminal);
    }

    fn edit_the_name_of(&mut self, tab: TabNumber) {
        let Some(name) = self.computer.tab(tab).map(|held| held.name.clone()) else {
            return;
        };
        self.close_the_command_palette();
        self.close_the_find_bar();
        self.end_the_composition();
        self.field = Some(NameField::of(tab, &name));
        self.laid_out.show_the_field();
    }
}
