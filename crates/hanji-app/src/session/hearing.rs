use hanji_configuration::pipe::order::Order;
use hanji_configuration::request::{FolderSource, QuestionNumber, TabRequest};
use hanji_configuration::sentences;
use hanji_configuration::view::TerminalOfATab;
use hanji_protocol::answer::{Answer, InputRefusal, InputRefused, Outcome, Records, Refusal};
use hanji_protocol::holder::{Clipboard, FromHolder};
use hanji_protocol::numbers::{RequestNumber, TerminalNumber};
use hanji_protocol::screen::{History, Screen};
use hanji_protocol::tabs::Tab;
use hanji_protocol::terminal::Terminal;

use crate::announcing::Announcing;
use crate::contents::copying;
use crate::holder::link::Happened;
use crate::notices::LastingState;
use crate::session::{Asked, Session};

const THE_HOLDER_IS_LOST: &str = "터미널과 연결이 끊겼어요. 다시 연결하고 있어요";
const THE_TABS_ARE_NOT_SAVED: &str =
    "탭을 저장하지 못하고 있어요. 디스크의 남은 공간을 확인해 주세요";
const THE_OLD_VERSION_GOES_ON: &str =
    "새 버전으로 바꾸지 못했어요. 지금 버전으로 계속 쓸 수 있어요";

impl Session {
    pub(super) fn take_what_happened(&mut self, happened: Happened) {
        match happened {
            Happened::Attached {
                is_another_holder, ..
            } => self.begin_with_the_holder(is_another_holder),
            Happened::Told(told) => self.hear(told),
            Happened::Lost => {
                self.is_lost = true;
                if self.shows_this_computer() {
                    self.app.notices.tell_that_it_lasts(
                        LastingState::HolderLost,
                        THE_HOLDER_IS_LOST.to_owned(),
                    );
                }
                self.typing.forget_what_was_on_its_way();
                self.give_up_what_gets_no_answer();
            }
            Happened::HandedOver => self.give_up_what_gets_no_answer(),
            Happened::CannotBeUsed(reason) => {
                self.app
                    .notices
                    .tell_that_it_ended(LastingState::HolderLost);
                self.app.holder_was_not_reached(reason);
                self.begin_the_quick_terminal_with_the_holder();
            }
            Happened::TheOldVersionGoesOn if self.is_the_quick_terminal() => {}
            Happened::TheOldVersionGoesOn => self
                .app
                .notices
                .tell_what_happened(THE_OLD_VERSION_GOES_ON.to_owned(), self.now),
        }
    }

    fn give_up_what_gets_no_answer(&mut self) {
        let link = &self.link;
        let without_an_answer = self
            .asked
            .extract_if(.., |request, _| !link.sends_later(*request))
            .filter_map(|(_, asked)| {
                if let Asked::ByACommand(question, _) = asked {
                    Some(question)
                } else {
                    None
                }
            });
        let never_asked = self
            .waits_for_a_room
            .drain(..)
            .map(|(question, _)| question);
        for question in without_an_answer.chain(never_asked) {
            self.configuration
                .runtime
                .no_answer_comes_to(question, self.now);
        }
        for (_, known) in self.computer.terminals_mut() {
            known
                .contents
                .keep_what_is_sent_later(|request| link.sends_later(request));
        }
        self.ask_anew_for_what_is_searched();
        let link = &self.link;
        let given_up = self
            .copying
            .take_if(|copying| !copying.is_sent_later(|request| link.sends_later(request)));
        if given_up.is_some() {
            self.tell_that_the_copy_failed(copying::Failure::RowsMissing);
        }
    }

    fn begin_with_the_holder(&mut self, is_another_holder: bool) {
        self.is_lost = false;
        self.app.holder_was_reached();
        self.app
            .notices
            .tell_that_it_ended(LastingState::HolderLost);
        self.reported.forget_the_holder();
        self.moments.begin_with_what_asks_already();
        self.give_up_what_gets_no_answer();
        self.begin_the_quick_terminal_with_the_holder();
        if is_another_holder {
            self.forget_the_quick_shell();
            self.close_the_find_bar();
            self.computer.is_another_one();
            self.close_every_question();
            self.close_what_is_open();
            self.end_the_drag_of_a_tab();
            self.selection = None;
            self.announcing = Announcing::default();
            self.attention.begin_with_other_tabs();
            self.agents_started_as_shown.clear();
            self.left_to_begin.starts_every_agent = self.shows_this_computer();
        } else {
            self.computer.waits_for_its_tabs();
        }
        self.tell_the_holder();
        self.link.send_what_waits();
        self.is_attached_again();
    }

    fn hear(&mut self, told: FromHolder) {
        match told {
            FromHolder::Tabs(tabs) => self.hear_the_tabs(tabs),
            FromHolder::Terminal(terminal) => self.hear_of_a_terminal(terminal, None),
            FromHolder::TerminalInADistribution(told) => {
                self.hear_of_a_terminal(told.terminal, Some(told.distribution));
            }
            FromHolder::Clipboard(Clipboard { terminal, text }) => {
                if self.app.takes_input() && self.focused_terminal() == Some(terminal) {
                    self.write_the_clipboard(text);
                }
            }
            FromHolder::Screen(screen) => self.hear_a_screen(screen),
            FromHolder::History(history) => self.hear_the_history(&history),
            FromHolder::Answer(answer) => self.hear_an_answer(answer),
            FromHolder::InputRefused(refused) => self.hear_of_refused_input(refused),
            FromHolder::Records(records) => self.hear_of_the_records(records),
            FromHolder::Bell(_)
            | FromHolder::SizeRefused(_)
            | FromHolder::FirstAnswer(_)
            | FromHolder::Closing(_) => {}
        }
    }

    fn hear_of_a_terminal(&mut self, terminal: Terminal, distribution: Option<String>) {
        self.computer.take_the_terminal(terminal, distribution);
        self.follow_the_quick_shell();
        self.show_the_view_to_the_configuration();
    }

    pub(super) fn write_the_clipboard(&mut self, text: String) {
        let number = self.next_number_for_the_window();
        self.orders.push(Order::WriteTheClipboard { number, text });
    }

    fn hear_the_tabs(&mut self, tabs: Vec<Tab>) {
        if self.is_the_quick_terminal() {
            self.computer.take_the_tabs(Vec::new());
            self.forget_the_terminals_beside_the_quick_one();
            return;
        }
        let before = self.has_the_keys();
        self.computer.take_the_tabs(tabs);
        self.tabs_with_the_keys_in_the_drawer.retain(|tab| {
            self.computer
                .tab(*tab)
                .is_some_and(|held| held.drawer_is_open)
        });
        self.keep_a_tab_shown();
        self.note_what_a_moment_closed(before);
        self.show_the_view_to_the_configuration();
    }

    fn hear_a_screen(&mut self, screen: Screen) {
        let terminal = screen.terminal;
        if !self.reported.is_shown(terminal) {
            return;
        }
        let Some(known) = self.computer.terminal_mut(terminal) else {
            return;
        };
        let Some(taken) = known.contents.take(screen) else {
            return;
        };
        let is_dragged = self.pointing.held_selecting_in(terminal).is_some();
        self.selection = self.selection.filter(|selected| {
            selected.terminal != terminal
                || selected.keeps_its_rows_after(&taken, &known.contents)
                    && (is_dragged || selected.keeps_its_text_after(&taken))
        });
        self.go_on_with_a_held_drag(terminal, &taken);
        self.reported.has_to_take(terminal, taken.sequence);
        if self.focused_terminal() == Some(terminal) {
            self.app.motion.wake(self.now);
        }
    }

    fn hear_the_history(&mut self, history: &History) {
        let copying = self
            .copying
            .as_mut()
            .filter(|copying| copying.waits_for(history.request));
        if let Some(copying) = copying {
            copying.take(history);
            self.advance_the_copy();
            return;
        }
        if self.hear_what_is_searched(history) {
            return;
        }
        let taken = self.computer.terminals_mut().find_map(|(number, known)| {
            known
                .contents
                .take_the_history(history)
                .then_some((number, known))
        });
        let Some((terminal, known)) = taken else {
            return;
        };
        let left_the_history = self.selection.is_some_and(|selected| {
            selected.terminal == terminal
                && !known
                    .contents
                    .holds_the_row_in_its_history(selected.span.start.row)
        });
        if left_the_history {
            self.selection = None;
        }
    }

    fn hear_of_a_refused_read(&mut self, request: RequestNumber) {
        let is_of_the_copy = self
            .copying
            .as_ref()
            .is_some_and(|copying| copying.waits_for(request));
        if is_of_the_copy {
            self.copying = None;
            self.tell_that_the_copy_failed(copying::Failure::RowsMissing);
            return;
        }
        for (_, known) in self.computer.terminals_mut() {
            if known.contents.take_a_refusal(request) {
                return;
            }
        }
    }

    fn hear_an_answer(&mut self, answer: Answer) {
        let Answer { request, outcome } = answer;
        let Some(asked) = self.asked.remove(&request) else {
            self.hear_of_a_refused_read(request);
            return;
        };
        match (asked, outcome) {
            (Asked::ByACommand(question, request), outcome) => {
                if outcome == Outcome::Accepted {
                    self.move_the_keys_as_asked(question, &request);
                }
                if let TabRequest::Open { folder, .. } = &request {
                    self.keep_the_folder(folder, &outcome);
                }
                self.show_the_view_to_the_configuration();
                self.configuration
                    .runtime
                    .take_the_answer((question, outcome), self.now);
            }
            (Asked::ForANewTab(folder), Outcome::AcceptedWithTab(tab)) => {
                self.keep_the_folder(&folder, &Outcome::AcceptedWithTab(tab));
                self.show_the_tab_that_the_person_opened(tab);
            }
            (Asked::ForTheFirstTab(folder) | Asked::ForANewTab(folder), outcome) => {
                self.keep_the_folder(&folder, &outcome);
                self.hear_of_the_new_tab(outcome);
            }
            (Asked::ForTheQuickShell, outcome) => {
                self.hear_what_was_done_for_the_quick_shell(&outcome);
            }
            (Asked::ToStart(terminal), Outcome::Refused(refusal)) => {
                self.hear_that_a_start_failed(terminal, &refusal);
            }
            (Asked::ToShow | Asked::ForAName | Asked::ForAPlace, Outcome::Refused(refusal)) => {
                eprintln!("hanji-app: the holder refused: {refusal}");
            }
            (
                Asked::ToStart(_) | Asked::ToShow | Asked::ForAName | Asked::ForAPlace,
                Outcome::Accepted | Outcome::AcceptedWithTab(_) | Outcome::AcceptedWithTerminal(_),
            ) => {}
        }
    }

    fn hear_of_the_new_tab(&mut self, outcome: Outcome) {
        match outcome {
            Outcome::AcceptedWithTab(tab) => self.show_the_new_tab(tab),
            Outcome::Refused(refusal) => {
                let text = sentences::of_a_new_tab(&refusal, FolderSource::TheConfiguration)
                    .or_else(|| sentences::of_a_refusal(&refusal.to_string()));
                if let Some(text) = text {
                    self.tell_that_no_tab_was_opened(text);
                }
            }
            Outcome::Accepted | Outcome::AcceptedWithTerminal(_) => {}
        }
    }

    fn keep_the_folder(&mut self, folder: &str, outcome: &Outcome) {
        if !self.shows_this_computer() {
            return;
        }
        let kept = match outcome {
            Outcome::AcceptedWithTab(_) => self.used_folders.note_a_tab_in(folder),
            Outcome::Refused(Refusal::FolderMissing { .. }) => self.used_folders.forget(folder),
            Outcome::Accepted | Outcome::AcceptedWithTerminal(_) | Outcome::Refused(_) => Ok(()),
        };
        if let Err(cause) = kept {
            eprintln!("hanji-app: the folders used before were not kept: {cause}");
        }
    }

    fn hear_that_a_start_failed(&mut self, terminal: TerminalNumber, refusal: &Refusal) {
        if let Some(known) = self.computer.terminal_mut(terminal) {
            known.note_that_it_did_not_start(refusal);
        }
    }

    fn move_the_keys_as_asked(&mut self, question: QuestionNumber, request: &TabRequest) {
        let Some(of) = self.configuration.runtime.moment_that_asked(question) else {
            self.move_the_keys_after(request);
            return;
        };
        let opens_a_drawer = matches!(request, TabRequest::OpenDrawer(_));
        if !(opens_a_drawer && self.is_kept_from(of.tab)) {
            let before = self.has_the_keys();
            self.move_the_keys_after(request);
            self.note_what_a_moment_changed(before);
        }
    }

    fn move_the_keys_after(&mut self, request: &TabRequest) {
        let (tab, which) = match request {
            TabRequest::OpenDrawer(tab) => (*tab, TerminalOfATab::Drawer),
            TabRequest::CloseDrawer(tab) => (*tab, TerminalOfATab::Agent),
            TabRequest::Open { .. }
            | TabRequest::Close { .. }
            | TabRequest::Move { .. }
            | TabRequest::Name { .. } => return,
        };
        if self.shown == Some(tab) {
            self.end_the_composition();
        }
        self.note_which_has_the_keys(tab, which);
    }

    fn hear_of_refused_input(&mut self, refused: InputRefused) {
        match refused.refusal {
            InputRefusal::InputFull => {
                if let Some(known) = self.computer.terminal_mut(refused.terminal) {
                    known.refusals_with_input_full += 1;
                }
                self.app
                    .notices
                    .tell_that_input_was_refused(refused.terminal, self.now);
            }
            InputRefusal::NotRunning => {}
        }
    }

    fn hear_of_the_records(&mut self, records: Records) {
        let notices = &mut self.app.notices;
        match records {
            Records::Saved => notices.tell_that_it_ended(LastingState::TabsNotSaved),
            Records::NotSaved => notices.tell_that_it_lasts(
                LastingState::TabsNotSaved,
                THE_TABS_ARE_NOT_SAVED.to_owned(),
            ),
            Records::SetAside { file } => {
                let text = format!("저장된 탭을 읽지 못했어요. 파일은 {file}로 남겨 두었어요");
                notices.tell_what_happened(text, self.now);
            }
        }
    }
}
