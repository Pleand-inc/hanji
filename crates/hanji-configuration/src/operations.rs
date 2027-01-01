use std::time::Instant;

use hanji_lisp::{Call, Data, Kind, Place, Reply};
use hanji_protocol::answer::{InputRefusal, Outcome, Refusal};
use hanji_protocol::numbers::{TabNumber, TerminalNumber};
use hanji_protocol::tabs::Command;

use crate::building::value_named_in;
use crate::chosen_options::check_that_the_options_take;
use crate::command::{Running, Waiting};
use crate::command_palette::PaletteOfTheWindow;
use crate::complaint::Complaint;
use crate::definitions::Order;
use crate::loading::{Said, list_of, text_said_in};
use crate::menu::{MenuEntry, entries_in};
use crate::numbers::length_in;
use crate::options::{ResumeCommand, command_in, folder_in, resume_command_in};
use crate::request::{
    Act, CameFrom, Effect, EndOfTheRows, FolderRequest, FolderSource, NotKept, Notice,
    OnceTheFolderIsReady, Request, TabRequest, typed,
};
use crate::runtime::Runtime;
use crate::sentences::{self, DISCONNECTED, OTHER_COMPUTER, QUICK_TERMINAL};
use crate::settings::NEW_TAB_FOLDER;
use crate::view::{Condition, Connection, TerminalOfATab};

const DRAWER_CLOSED: &str = "drawer-closed";
const NO_NAME_SHOWN: &str = "no-name-shown";
const NO_TAB_SHOWN: &str = "no-tab-shown";

const THAT_ONLY_READ: [&str; 5] = [
    "view",
    "value",
    "key-of",
    "claude-command",
    "claude-resume-command",
];
const THAT_NEED_THE_MAIN_WINDOW: [&str; 21] = [
    "open-tab",
    "close-tab",
    "move-tab",
    "name-tab",
    "open-drawer",
    "close-drawer",
    "send-text",
    "select-tab",
    "focus",
    "edit-name",
    "open-settings",
    "close-settings",
    "open-command-palette",
    "show-menu",
    "used-folders",
    "choose-folder",
    "choose-font",
    "save-option",
    "start-in",
    "edit-configuration",
    "open-tab-in-configuration",
];

const SET_IN_A_FILE: &str = "set-in-a-file";
const DEFAULT_CONFIGURATION: &str = "default-configuration";

enum Answer {
    Gives(Data),
    Refuses(String),
    Asks(TabRequest),
    AsksTheFolder(FolderRequest),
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

fn symbol_at(call: &Call, place: usize) -> String {
    if let Some(Data::Symbol(word)) = data_at(call, place) {
        word.clone()
    } else {
        String::new()
    }
}

fn tab_in_a(
    ((folder, folder_source), start, resume): ((String, FolderSource), Command, Option<Command>),
) -> TabRequest {
    TabRequest::Open {
        folder,
        folder_source,
        start,
        resume,
    }
}

pub(super) fn terminal_at(call: &Call, place: usize) -> TerminalOfATab {
    let drawer = TerminalOfATab::Drawer;
    if is_the_word_at(call, place, drawer.word()) {
        drawer
    } else {
        TerminalOfATab::Agent
    }
}

pub(super) fn tab_in(call: &Call) -> Option<TabNumber> {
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
        let place = running.place_of(&self.layers, call.span);
        running.has_acted |= !THAT_ONLY_READ.contains(&call.name.as_str());
        let kept_back = running.moment.and(self.what_keeps_a_moment_from(call));
        let answer = match kept_back {
            Some(reason) => Ok(Answer::Refuses(reason.to_owned())),
            None => self.answer_to(call, (running, &place)),
        };
        let reply = match answer {
            Err(complaint) => Reply::Fails(complaint.into()),
            Ok(Answer::Gives(data)) => Reply::Value(data),
            Ok(Answer::Refuses(reason)) => {
                self.log(format!("{place}: {} was refused: {reason}", call.name));
                let text = sentences::of_a_refused_call(&call.name, &reason);
                running.refuse(&reason, text.map(Notice::Happened))
            }
            Ok(Answer::Asks(request)) => {
                let question = self.commands.next_question();
                self.effects.push(Effect::Ask {
                    question,
                    request: request.clone(),
                });
                running.wait_for((question, Request::OfTheHolder(request)), (place, now));
                return;
            }
            Ok(Answer::AsksTheFolder(request)) => {
                let question = self.commands.next_question();
                self.effects.push(Effect::AskTheFolder {
                    question,
                    request: request.clone(),
                });
                running.wait_for((question, Request::OfTheFolder(request)), (place, now));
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
            name if self.view.is_the_quick_terminal
                && THAT_NEED_THE_MAIN_WINDOW.contains(&name) =>
            {
                Ok(Answer::Refuses(QUICK_TERMINAL.to_owned()))
            }
            "view" => Ok(Answer::Gives(self.view.data())),
            "value" => value_named_in(call, &self.layers).map(Answer::Gives),
            "key-of" => (self.layers.text_of_the_key_named_in(call)).map(Answer::Gives),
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
            "used-folders" | "choose-folder" | "open-tab-in-configuration"
                if self.view.shows_another_computer =>
            {
                Ok(Answer::Refuses(OTHER_COMPUTER.to_owned()))
            }
            "used-folders" => Ok(Answer::Gives(list_of(&self.view.used_folders))),
            "open-command-palette" => Ok(self.open_the_command_palette(running.closed_the_palette)),
            "choose-folder" => self.let_a_folder_be_chosen(call),
            "choose-font" => self.let_a_font_be_chosen(call, running.came_from),
            "save-option" => self.save_an_option(call),
            "start-in" => self.start_in(call),
            "edit-configuration" => Ok(Answer::AsksTheFolder(FolderRequest::MakeReady(
                OnceTheFolderIsReady::OpensTheFirstFile,
            ))),
            "open-tab-in-configuration" if self.view.connection == Connection::Lost => {
                Ok(Answer::Refuses(DISCONNECTED.to_owned()))
            }
            "open-tab-in-configuration" => {
                let folder = (
                    self.view.folder_of_the_configuration.clone(),
                    FolderSource::TheCall,
                );
                let (start, resume) = self.commands_of_a_new_tab((None, None))?;
                let request = tab_in_a((folder, start, resume));
                Ok(Answer::AsksTheFolder(FolderRequest::MakeReady(
                    OnceTheFolderIsReady::AsksForATab(request),
                )))
            }
            _ => Ok(self.act_on_the_window(call, running)),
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

    fn open_the_command_palette(&mut self, was_just_closed: bool) -> Answer {
        let something_waits = self.palette == PaletteOfTheWindow::CannotOpen
            || self.effects.iter().any(Effect::waits_for_the_person);
        if was_just_closed {
            return accepted();
        }
        if something_waits {
            return Answer::Gives(Data::Boolean(false));
        }
        let act = Act::OpenOrCloseTheCommandPalette;
        self.effects.push(Effect::Do(act));
        accepted()
    }

    fn show_a_menu(&mut self, call: &Call, came_from: CameFrom) -> Result<Answer, Complaint> {
        let entries = entries_in(data_at(call, 0).unwrap_or(&Data::Boolean(false)))?;
        for entry in &entries {
            match entry {
                MenuEntry::Item { order, .. } => self.layers.check_an_order(order)?,
                MenuEntry::Title(_) | MenuEntry::Line => {}
            }
        }
        self.effects.push(Effect::OpenAMenu { entries, came_from });
        Ok(accepted())
    }

    fn order_that_takes_what_is_chosen(
        &self,
        call: &Call,
        place: usize,
    ) -> Result<Order, Complaint> {
        let given = call.arguments.iter().skip(place + 1);
        let order = Order {
            command: symbol_at(call, place),
            arguments: given.map(|argument| argument.data.clone()).collect(),
        };
        self.layers
            .check_an_order(&order.clone().with(Data::Text(String::new())))?;
        Ok(order)
    }

    fn let_a_folder_be_chosen(&mut self, call: &Call) -> Result<Answer, Complaint> {
        let order = self.order_that_takes_what_is_chosen(call, 1)?;
        self.effects.push(Effect::OpenTheFolderPanel {
            text: text_at(call, 0),
            order,
        });
        Ok(accepted())
    }

    fn let_a_font_be_chosen(
        &mut self,
        call: &Call,
        came_from: CameFrom,
    ) -> Result<Answer, Complaint> {
        let order = self.order_that_takes_what_is_chosen(call, 0)?;
        self.effects
            .push(Effect::OpenTheMenuOfTheFonts { order, came_from });
        Ok(accepted())
    }

    fn save_an_option(&mut self, call: &Call) -> Result<Answer, Complaint> {
        let option = symbol_at(call, 0);
        let value = data_at(call, 1).cloned().unwrap_or(Data::Boolean(false));
        let around = (self.language(), &self.layers.claude);
        check_that_the_options_take((&option, &value), around)?;
        Ok(match self.why_it_cannot_be_kept(&option) {
            Some(reason) => Answer::Refuses(reason.to_owned()),
            None => Answer::AsksTheFolder(FolderRequest::Keep { option, value }),
        })
    }

    fn why_it_cannot_be_kept(&self, option: &str) -> Option<&'static str> {
        if self.is_the_default_chosen() {
            return Some(DEFAULT_CONFIGURATION);
        }
        self.layers
            .file_of_the_person_that_sets(option)
            .map(|_| SET_IN_A_FILE)
    }

    fn start_in(&mut self, call: &Call) -> Result<Answer, Complaint> {
        let value = data_at(call, 0).cloned().unwrap_or(Data::Boolean(false));
        let around = (self.language(), &self.layers.claude);
        check_that_the_options_take((NEW_TAB_FOLDER, &value), around)?;
        let folder = text_at(call, 0);
        Ok(match self.why_it_cannot_be_kept(NEW_TAB_FOLDER) {
            Some(reason) => {
                self.start_the_first_tab_in(folder, false);
                Answer::Refuses(reason.to_owned())
            }
            None => Answer::AsksTheFolder(FolderRequest::StartIn(folder)),
        })
    }

    fn start_the_first_tab_in(&mut self, folder: String, is_kept: bool) {
        self.effects
            .push(Effect::Do(Act::StartIn { folder, is_kept }));
    }

    fn commands_of_a_new_tab(
        &self,
        (own_command, own_resume): (Option<Data>, Option<Data>),
    ) -> Result<(Command, Option<Command>), Complaint> {
        let options = &self.layers.options;
        let resume = match own_resume {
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
        Ok((start, resume))
    }

    fn request_of_a_tab(&self, call: &Call) -> Result<TabRequest, Complaint> {
        let options = &self.layers.options;
        let folder = match property(call, ":folder") {
            Some(folder) => (folder_in(&folder)?, FolderSource::TheCall),
            None => (
                options
                    .new_tab_folder
                    .clone()
                    .ok_or_else(|| not_set(":new-tab-folder"))?,
                FolderSource::TheConfiguration,
            ),
        };
        let own = (
            property(call, ":command"),
            property(call, ":resume-command"),
        );
        let (start, resume) = self.commands_of_a_new_tab(own)?;
        Ok(tab_in_a((folder, start, resume)))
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

    fn act_on_the_window(&mut self, call: &Call, running: &Running) -> Answer {
        let shows_no_terminal = self.view.shown_tab().is_none() && !self.view.is_the_quick_terminal;
        let act = match call.name.as_str() {
            "select-tab" => {
                let Some(tab) = tab_in(call).filter(|tab| self.view.tab(*tab).is_some()) else {
                    return no_such_tab();
                };
                self.select_the_tab(tab);
                Act::ShowTheTab(tab)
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
            "toggle-quick-terminal" => Act::ShowOrHideTheQuickTerminal,
            "open-find" if shows_no_terminal => {
                return Answer::Refuses(NO_TAB_SHOWN.to_owned());
            }
            "open-find" => Act::OpenTheFindBar,
            "open-settings" => Act::OpenOrCloseTheSettings,
            "close-settings" => Act::CloseTheSettings,
            _ if shows_no_terminal => return no_such_tab(),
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
        self.act_for(running, act);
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
            Outcome::Accepted | Outcome::AcceptedWithTerminal(_) => {
                Reply::Value(Data::Boolean(true))
            }
            Outcome::AcceptedWithTab(tab) => {
                let is_left_in_the_list = running.moment.is_some() && self.person.is_busy;
                if !is_left_in_the_list {
                    self.view.focus = TerminalOfATab::Agent;
                    self.select_the_tab(tab);
                    self.act_for(running, Act::ShowTheNewTab(tab));
                }
                Reply::Value(Data::Integer(i64::try_from(tab.0).unwrap_or(i64::MAX)))
            }
            Outcome::Refused(refusal) => {
                let reason = refusal.to_string();
                self.log(format!("{place}: the holder refused: {reason}"));
                let text = match &request {
                    Request::OfTheHolder(TabRequest::Open { folder_source, .. }) => {
                        sentences::of_a_new_tab(&refusal, *folder_source)
                    }
                    Request::OfTheHolder(TabRequest::OpenDrawer(_)) => {
                        sentences::of_a_drawer(&refusal)
                    }
                    Request::OfTheHolder(TabRequest::Close { .. }) if running.moment.is_some() => {
                        sentences::of_a_closing_without_a_person(&refusal)
                    }
                    Request::OfTheHolder(TabRequest::Close { tab, .. }) => {
                        self.ask_before_closing(*tab, &refusal);
                        None
                    }
                    Request::OfTheHolder(
                        TabRequest::Move { .. }
                        | TabRequest::Name { .. }
                        | TabRequest::CloseDrawer(_),
                    )
                    | Request::OfTheFolder(_) => None,
                };
                let text = text.or_else(|| sentences::of_a_refusal(&reason));
                let opens_a_tab = matches!(&request, Request::OfTheHolder(TabRequest::Open { .. }));
                let notice = if opens_a_tab {
                    text.map(Notice::NoTabWasOpened)
                } else {
                    text.map(Notice::Happened)
                };
                running.refuse(&reason, notice)
            }
        };
        running.evaluation.reply(reply);
    }

    pub(super) fn go_on_with_the_folder(
        &mut self,
        running: &mut Running,
        ((waiting, done), now): ((Waiting, Result<(), NotKept>), Instant),
    ) {
        let Waiting { request, place, .. } = waiting;
        let reply = match (done, request) {
            (Err(not_kept), request) => {
                if let Request::OfTheFolder(FolderRequest::StartIn(folder)) = request {
                    self.start_the_first_tab_in(folder, false);
                }
                let reason = not_kept.word();
                self.log(format!(
                    "{place}: the folder of the configuration was not written: {reason}"
                ));
                let text = sentences::of_what_was_not_kept(not_kept);
                running.refuse(reason, Some(Notice::Happened(text)))
            }
            (Ok(()), Request::OfTheFolder(FolderRequest::Keep { option, .. })) => {
                self.an_option_was_saved(&option);
                Reply::Value(Data::Boolean(true))
            }
            (Ok(()), Request::OfTheFolder(FolderRequest::StartIn(folder))) => {
                self.an_option_was_saved(NEW_TAB_FOLDER);
                self.start_the_first_tab_in(folder, true);
                Reply::Value(Data::Boolean(true))
            }
            (
                Ok(()),
                Request::OfTheFolder(FolderRequest::MakeReady(OnceTheFolderIsReady::AsksForATab(
                    request,
                ))),
            ) => {
                let question = self.commands.next_question();
                self.effects.push(Effect::Ask {
                    question,
                    request: request.clone(),
                });
                running.wait_for((question, Request::OfTheHolder(request)), (place, now));
                return;
            }
            (
                Ok(()),
                Request::OfTheFolder(FolderRequest::MakeReady(
                    OnceTheFolderIsReady::OpensTheFirstFile,
                )),
            ) => {
                self.effects.push(Effect::Do(Act::OpenTheFirstFile));
                Reply::Value(Data::Boolean(true))
            }
            (Ok(()), Request::OfTheHolder(_)) => Reply::Value(Data::Boolean(true)),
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
