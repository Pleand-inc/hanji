use std::time::Instant;

use hanji_lisp::{Call, Data, Kind, Place, Reply};
use hanji_protocol::answer::{InputRefusal, Outcome, Refusal};
use hanji_protocol::numbers::{TabNumber, TerminalNumber};

use crate::configuration::building::value_named_in;
use crate::configuration::command::{Running, Waiting};
use crate::configuration::complaint::Complaint;
use crate::configuration::definitions::Order;
use crate::configuration::loading::{Said, list_of, text_said_in};
use crate::configuration::menu::{MenuEntry, entries_in};
use crate::configuration::numbers::length_in;
use crate::configuration::options::{ResumeCommand, command_in, folder_in, resume_command_in};
use crate::configuration::request::{
    Act, CameFrom, Effect, EndOfTheRows, FolderSource, TabRequest, typed,
};
use crate::configuration::runtime::Runtime;
use crate::configuration::sentences::{self, DISCONNECTED, OTHER_COMPUTER};
use crate::configuration::view::{Condition, Connection, TerminalOfATab};

const DRAWER_CLOSED: &str = "drawer-closed";
const NO_NAME_SHOWN: &str = "no-name-shown";
const NO_TAB_SHOWN: &str = "no-tab-shown";

enum Answer {
    Gives(Data),
    Refuses(String),
    Asks(TabRequest),
}

fn accepted() -> Answer {
    Answer::Gives(Data::Boolean(true))
}

fn no_such_tab() -> Answer {
    Answer::Refuses(Refusal::NoSuchTab.to_string())
}

fn data_at(call: &Call, place: usize) -> Option<&Data> {
    call.arguments.get(place).map(|argument| &argument.data)
}

fn property(call: &Call, name: &str) -> Option<Data> {
    call.properties
        .iter()
        .find(|(held, _)| held == name)
        .map(|(_, argument)| argument.data.clone())
}

fn integer_at(call: &Call, place: usize) -> Option<i64> {
    if let Some(Data::Integer(integer)) = data_at(call, place) {
        Some(*integer)
    } else {
        None
    }
}

fn text_at(call: &Call, place: usize) -> String {
    if let Some(Data::Text(text)) = data_at(call, place) {
        text.clone()
    } else {
        String::new()
    }
}

fn is_the_word_at(call: &Call, place: usize, word: &str) -> bool {
    matches!(data_at(call, place), Some(Data::Symbol(held)) if held == word)
}

fn terminal_at(call: &Call, place: usize) -> TerminalOfATab {
    let drawer = TerminalOfATab::Drawer;
    if is_the_word_at(call, place, drawer.word()) {
        drawer
    } else {
        TerminalOfATab::Agent
    }
}

fn tab_in(call: &Call) -> Option<TabNumber> {
    u64::try_from(integer_at(call, 0)?).ok().map(TabNumber)
}

fn place_from_1_in(call: &Call) -> u32 {
    let place = integer_at(call, 1).unwrap_or_default();
    u32::try_from(place).unwrap_or(u32::MAX)
}

fn not_set(option: &str) -> Complaint {
    Complaint::new(
        Kind::Value,
        format!("no option says what a new tab gets; set `{option}`"),
    )
    .expecting(format!("`{option}` in the options or in the call"))
    .finding("neither")
}

impl Runtime {
    pub(super) fn operate(&mut self, running: &mut Running, (call, now): (&Call, Instant)) {
        let place = self
            .layers
            .layer(running.layer)
            .unwrap_or(&self.layers.default)
            .configuration
            .place_of(call.span);
        let reply = match self.answer_to(call, (running, &place)) {
            Err(complaint) => Reply::Fails(complaint.into()),
            Ok(Answer::Gives(data)) => Reply::Value(data),
            Ok(Answer::Refuses(reason)) => {
                self.log(format!("{place}: {} was refused: {reason}", call.name));
                running.refuse(&reason, sentences::of_a_refused_call(&call.name, &reason))
            }
            Ok(Answer::Asks(request)) => {
                let question = self.commands.next_question();
                self.effects.push(Effect::Ask {
                    question,
                    request: request.clone(),
                });
                running.wait_for((question, request), (place, now));
                return;
            }
        };
        running.evaluation.reply(reply);
    }

    fn answer_to(
        &mut self,
        call: &Call,
        (running, place): (&mut Running, &Place),
    ) -> Result<Answer, Complaint> {
        match call.name.as_str() {
            "view" => Ok(Answer::Gives(self.view.data())),
            "value" => value_named_in(call, &self.layers).map(Answer::Gives),
            "set-value!" => self.set_a_value(call),
            "claude-command" => Ok(Answer::Gives(list_of(&self.layers.claude.start))),
            "claude-resume-command" => Ok(Answer::Gives(list_of(&self.layers.claude.resume))),
            "log-message" => {
                self.log_what_was_said(vec![Said {
                    text: text_said_in(call),
                    place: place.clone(),
                }]);
                Ok(accepted())
            }
            "reload-configuration" => {
                running.reads_the_files_after_it = true;
                Ok(accepted())
            }
            "open-tab" | "close-tab" | "move-tab" | "name-tab" | "open-drawer" | "close-drawer"
            | "send-text"
                if self.view.connection == Connection::Lost =>
            {
                Ok(Answer::Refuses(DISCONNECTED.to_owned()))
            }
            "open-tab" => self.request_of_a_tab(call).map(Answer::Asks),
            "close-tab" | "move-tab" | "name-tab" | "open-drawer" | "close-drawer" => {
                let request = tab_in(call).map(|tab| request_on(tab, call));
                Ok(request.map_or_else(no_such_tab, Answer::Asks))
            }
            "send-text" => Ok(self.send_a_text(call)),
            "show-menu" => self.show_a_menu(call, running.came_from),
            "used-folders" | "choose-folder" if self.view.shows_another_computer => {
                Ok(Answer::Refuses(OTHER_COMPUTER.to_owned()))
            }
            "used-folders" => Ok(Answer::Gives(list_of(&self.view.used_folders))),
            "choose-folder" => self.let_a_folder_be_chosen(call),
            _ => Ok(self.act_on_the_window(call)),
        }
    }

    fn set_a_value(&mut self, call: &Call) -> Result<Answer, Complaint> {
        let before = value_named_in(call, &self.layers)?;
        if let (Some(Data::Symbol(name)), Some(new)) = (data_at(call, 0), data_at(call, 1))
            && *new != before
        {
            self.layers.values.set(name, new.clone());
            self.note_a_change();
        }
        Ok(accepted())
    }

    fn show_a_menu(&mut self, call: &Call, came_from: CameFrom) -> Result<Answer, Complaint> {
        let entries = entries_in(data_at(call, 0).unwrap_or(&Data::Boolean(false)))?;
        for entry in &entries {
            match entry {
                MenuEntry::Item { order, .. } => self.layers.check_an_order(order)?,
                MenuEntry::Line => {}
            }
        }
        self.effects.push(Effect::OpenAMenu { entries, came_from });
        Ok(accepted())
    }

    fn let_a_folder_be_chosen(&mut self, call: &Call) -> Result<Answer, Complaint> {
        let command = match data_at(call, 1) {
            Some(Data::Symbol(command)) => command.clone(),
            Some(_) | None => String::new(),
        };
        let given = call.arguments.iter().skip(2);
        let order = Order {
            command,
            arguments: given.map(|argument| argument.data.clone()).collect(),
        };
        self.layers
            .check_an_order(&order.clone().with(Data::Text(String::new())))?;
        self.effects.push(Effect::OpenTheFolderPanel {
            text: text_at(call, 0),
            order,
        });
        Ok(accepted())
    }

    fn request_of_a_tab(&self, call: &Call) -> Result<TabRequest, Complaint> {
        let options = &self.layers.options;
        let (folder, folder_source) = match property(call, ":folder") {
            Some(folder) => (folder_in(&folder)?, FolderSource::TheCall),
            None => (
                options
                    .new_tab_folder
                    .clone()
                    .ok_or_else(|| not_set(":new-tab-folder"))?,
                FolderSource::TheConfiguration,
            ),
        };
        let own_command = property(call, ":command");
        let resume = match property(call, ":resume-command") {
            Some(resume) => resume_command_in(&resume)?.command(),
            None if own_command.is_some() => None,
            None => options
                .new_tab_resume_command
                .as_ref()
                .and_then(ResumeCommand::command),
        };
        let start = match own_command {
            Some(command) => command_in(&command)?,
            None => options
                .new_tab_command
                .clone()
                .ok_or_else(|| not_set(":new-tab-command"))?,
        };
        Ok(TabRequest::Open {
            folder,
            folder_source,
            start,
            resume,
        })
    }

    fn terminal_that_runs(
        &self,
        tab: TabNumber,
        terminal: TerminalOfATab,
    ) -> Option<TerminalNumber> {
        let held = self.view.tab(tab)?;
        match terminal {
            TerminalOfATab::Agent => {
                (held.condition == Condition::Running).then_some(held.tab.agent)
            }
            TerminalOfATab::Drawer => held.tab.drawer.filter(|_| held.is_the_shell_running),
        }
    }

    fn send_a_text(&mut self, call: &Call) -> Answer {
        let Some(tab) = tab_in(call).filter(|tab| self.view.tab(*tab).is_some()) else {
            return no_such_tab();
        };
        let Some(terminal) = self.terminal_that_runs(tab, terminal_at(call, 1)) else {
            return Answer::Refuses(InputRefusal::NotRunning.to_string());
        };
        self.effects.push(Effect::Do(Act::Type {
            terminal,
            pieces: typed(&text_at(call, 2)),
        }));
        accepted()
    }

    fn act_on_the_window(&mut self, call: &Call) -> Answer {
        let act = match call.name.as_str() {
            "select-tab" => {
                let Some(tab) = tab_in(call).filter(|tab| self.view.tab(*tab).is_some()) else {
                    return no_such_tab();
                };
                self.show_the_tab(tab, Act::ShowTheTab(tab));
                return accepted();
            }
            "edit-name" => {
                let Some(tab) = tab_in(call).filter(|tab| self.view.tab(*tab).is_some()) else {
                    return no_such_tab();
                };
                if !self.trees.shows_the_name_of(tab) {
                    return Answer::Refuses(NO_NAME_SHOWN.to_owned());
                }
                Act::EditTheNameOf(tab)
            }
            "set-font-size!" => {
                let size = data_at(call, 0).and_then(length_in);
                let size = size.unwrap_or(self.view.font_size);
                if size.to_bits() != self.view.font_size.to_bits() {
                    self.view.font_size = size;
                    self.note_a_change();
                }
                Act::SetTheSizeOfTheFont(size)
            }
            "close-window" => Act::CloseTheWindow,
            "open-find" if self.view.shown_tab().is_none() => {
                return Answer::Refuses(NO_TAB_SHOWN.to_owned());
            }
            "open-find" => Act::OpenTheFindBar,
            _ if self.view.shown_tab().is_none() => return no_such_tab(),
            "focus" => {
                let terminal = terminal_at(call, 0);
                if terminal == TerminalOfATab::Drawer && !self.view.is_the_drawer_open() {
                    return Answer::Refuses(DRAWER_CLOSED.to_owned());
                }
                if terminal != self.view.focus {
                    self.view.focus = terminal;
                    self.note_a_change();
                }
                Act::GiveTheKeysTo(terminal)
            }
            "copy" => Act::Copy,
            "paste" => Act::Paste,
            "scroll-by" => Act::ScrollBy(integer_at(call, 0).unwrap_or_default()),
            _ if is_the_word_at(call, 0, ":start") => Act::ScrollTo(EndOfTheRows::Start),
            _ => Act::ScrollTo(EndOfTheRows::End),
        };
        self.effects.push(Effect::Do(act));
        accepted()
    }

    pub(super) fn reply_that_no_answer_comes(&mut self, running: &mut Running, waiting: &Waiting) {
        let place = &waiting.place;
        self.log(format!(
            "{place}: the connection to the holder ended before its answer: {DISCONNECTED}"
        ));
        let reply = running.refuse(DISCONNECTED, None);
        running.evaluation.reply(reply);
    }

    pub(super) fn reply_with_the_outcome(
        &mut self,
        running: &mut Running,
        (waiting, outcome): (Waiting, Outcome),
    ) {
        let Waiting { request, place, .. } = waiting;
        let reply = match outcome {
            Outcome::Accepted => Reply::Value(Data::Boolean(true)),
            Outcome::AcceptedWithTab(tab) => {
                self.view.focus = TerminalOfATab::Agent;
                self.show_the_tab(tab, Act::ShowTheNewTab(tab));
                Reply::Value(Data::Integer(i64::try_from(tab.0).unwrap_or(i64::MAX)))
            }
            Outcome::Refused(refusal) => {
                let reason = refusal.to_string();
                self.log(format!("{place}: the holder refused: {reason}"));
                let text = match &request {
                    TabRequest::Open { folder_source, .. } => {
                        sentences::of_a_new_tab(&refusal, *folder_source)
                    }
                    TabRequest::OpenDrawer(_) => sentences::of_a_drawer(&refusal),
                    TabRequest::Close { tab, .. } => {
                        self.ask_before_closing(*tab, &refusal);
                        None
                    }
                    TabRequest::Move { .. }
                    | TabRequest::Name { .. }
                    | TabRequest::CloseDrawer(_) => None,
                };
                let text = text.or_else(|| sentences::of_a_refusal(&reason));
                running.refuse(&reason, text)
            }
        };
        running.evaluation.reply(reply);
    }
}

fn request_on(tab: TabNumber, call: &Call) -> TabRequest {
    match call.name.as_str() {
        "close-tab" => TabRequest::Close {
            tab,
            is_confirmed: false,
        },
        "move-tab" => TabRequest::Move {
            tab,
            place_from_1: place_from_1_in(call),
        },
        "name-tab" => TabRequest::Name {
            tab,
            name: text_at(call, 1),
        },
        "open-drawer" => TabRequest::OpenDrawer(tab),
        _ => TabRequest::CloseDrawer(tab),
    }
}
