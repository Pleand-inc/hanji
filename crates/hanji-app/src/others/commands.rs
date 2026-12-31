use std::path::Path;
use std::time::{Duration, Instant};

use hanji_protocol::command::{DeviceCommand, ToCommand, WayToJoin};
use hanji_system::Interests;
use hanji_trust::DeviceId;

use crate::holder::wire::Wire;
use crate::others::Others;
use crate::others::adding::Adding;
use crate::others::answers_to_commands::Answer;
use crate::others::asked_by::AskedBy;
use crate::others::door::{Door, has_left};
use crate::others::news::News;
use crate::others::texts::NOT_ANSWERED;
use crate::others::texts_for_commands as texts;

pub const IT_WAS_DONE: u8 = 0;
pub const IT_WAS_NOT_DONE: u8 = 1;
pub const SECONDS_WITHOUT_A_QUESTION: u64 = 300;
const LONGEST_WAIT_FOR_THE_TRUST: Duration = Duration::from_secs(10);
const LONGEST_WAIT_FOR_THE_PERSON: Duration = Duration::from_secs(60);

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub(super) enum ToldOfTheAdding {
    Nothing,
    TheCode,
    ThatItWasEntered,
    TheDevice,
    TheApproval,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum ToldOfTheJoining {
    Nothing,
    TheDigits,
    TheInvitation,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Task {
    Founds,
    WaitsForTheGroup {
        gives_up_at: Instant,
    },
    Adds(ToldOfTheAdding),
    Joins(WayToJoin, ToldOfTheJoining),
    Changes(&'static str),
    SetsUpAnew {
        before: Option<DeviceId>,
        gives_up_at: Instant,
    },
}

#[derive(Debug)]
struct Asked {
    command: DeviceCommand,
    caller: Wire,
    gives_up_at: Instant,
}

#[derive(Debug)]
struct AtWork {
    caller: Wire,
    task: Task,
    status: Option<u8>,
    waits_since: Option<Instant>,
}

#[derive(Debug)]
pub(super) struct Commands {
    door: Door,
    asked: Vec<Asked>,
    at_work: Option<AtWork>,
    pub(super) rest_until: Option<u64>,
    goes_on_at_once: bool,
}

fn put(caller: &mut Wire, message: &ToCommand) {
    match message.to_bytes() {
        Ok(bytes) => caller.put(&bytes),
        Err(cause) => eprintln!("hanji-app: a line of a command was not written: {cause}"),
    }
    caller.move_until_more_came_than(0);
}

impl Commands {
    pub(super) fn in_the_folder(folder: &Path) -> Self {
        Self {
            door: Door::in_the_folder(folder),
            asked: Vec::new(),
            at_work: None,
            rest_until: None,
            goes_on_at_once: false,
        }
    }

    pub(super) fn are_taken(&mut self) {
        self.door.open();
    }

    pub(super) const fn is_one_at_work(&self) -> bool {
        self.at_work.is_some()
    }

    fn put(&mut self, message: &ToCommand) {
        if let Some(at_work) = self.at_work.as_mut().filter(|one| one.status.is_none()) {
            put(&mut at_work.caller, message);
        }
    }

    pub(super) fn ends_with(&mut self, status: u8) {
        if let Some(at_work) = &mut self.at_work {
            at_work.status.get_or_insert(status);
        }
    }

    pub(super) fn task(&self) -> Option<Task> {
        self.at_work
            .as_ref()
            .filter(|at_work| at_work.status.is_none())
            .map(|at_work| at_work.task)
    }

    pub(super) fn goes_on_with(&mut self, task: Task) {
        if let Some(at_work) = &mut self.at_work
            && at_work.task != task
        {
            at_work.task = task;
            self.goes_on_at_once = true;
        }
    }

    fn see_off(&mut self, (mut caller, status): (Wire, u8), now: Instant) {
        put(&mut caller, &ToCommand::End(status));
        self.door.see_off(caller, now);
    }

    fn take_what_is_over(&mut self) -> Option<AtWork> {
        self.at_work
            .take_if(|at_work| at_work.status.is_some() || has_left(&mut at_work.caller))
    }

    pub(super) fn interests(&self) -> Interests {
        let mut interests = self.door.interests();
        let callers = self.asked.iter().map(|asked| &asked.caller);
        for caller in callers.chain(self.at_work.iter().map(|at_work| &at_work.caller)) {
            interests.extend(caller.interests());
        }
        interests
    }

    pub(super) fn next_change(&self, now: Instant) -> Option<Instant> {
        let of_the_asked = self.asked.iter().map(|asked| asked.gives_up_at);
        let of_the_question = self
            .at_work
            .iter()
            .filter_map(|at_work| at_work.waits_since)
            .map(|since| since + LONGEST_WAIT_FOR_THE_PERSON);
        let of_the_task =
            self.at_work
                .iter()
                .filter_map(|at_work| match at_work.task {
                    Task::WaitsForTheGroup { gives_up_at }
                    | Task::SetsUpAnew { gives_up_at, .. } => Some(gives_up_at),
                    Task::Founds | Task::Adds(_) | Task::Joins(..) | Task::Changes(_) => None,
                });
        of_the_asked
            .chain(of_the_question)
            .chain(of_the_task)
            .chain(self.door.next_change())
            .chain(self.goes_on_at_once.then_some(now))
            .min()
    }
}

impl Others {
    pub(super) fn say(&mut self, text: impl Into<String>) {
        self.commands.put(&ToCommand::Line(text.into()));
    }

    pub(super) fn fail_the_command(&mut self, text: impl Into<String>) {
        self.commands.put(&ToCommand::Problem(text.into()));
        self.commands.ends_with(IT_WAS_NOT_DONE);
    }

    pub(super) fn tell(&mut self, text: impl Into<String>) {
        let text = text.into();
        if self.asked_by == AskedBy::ACommand {
            self.say(text.clone());
        }
        self.news.push(News::Happened(text));
    }

    pub(super) fn complain(&mut self, text: impl Into<String>) {
        let text = text.into();
        if self.asked_by == AskedBy::ACommand {
            self.fail_the_command(text.clone());
        }
        self.news.push(News::Happened(text));
    }

    pub(super) fn advance_the_commands(&mut self) {
        self.commands.goes_on_at_once = false;
        self.end_the_command_that_is_over();
        let gives_up_at = self.now + LONGEST_WAIT_FOR_THE_TRUST;
        let came = self.commands.door.advance(self.now);
        let came = came.into_iter().map(|(command, caller)| Asked {
            command,
            caller,
            gives_up_at,
        });
        self.commands.asked.extend(came);
        for asked in std::mem::take(&mut self.commands.asked) {
            self.look_at(asked);
        }
        self.on_behalf_of(AskedBy::ACommand, |others| {
            others.watch_the_command();
            others.look_whether_the_person_answers();
        });
        self.end_the_command_that_is_over();
        self.forget_the_pairing_that_outlived_its_command();
    }

    fn forget_the_pairing_that_outlived_its_command(&mut self) {
        if !self.commands.is_one_at_work() {
            let is_left = |adding: &mut Adding| {
                adding.asked_by == AskedBy::ACommand && Adding::is_over(adding)
            };
            self.adding.take_if(is_left);
        }
    }

    fn is_the_trust_known(&self) -> bool {
        self.trust.is_told() && self.trust.is_open.is_some() && self.version_of_the_holder.is_some()
    }

    fn look_at(&mut self, mut asked: Asked) {
        if has_left(&mut asked.caller) {
            return;
        }
        let answer = if self.is_the_trust_known() {
            self.answer_to(&asked.command)
        } else if self.now < asked.gives_up_at {
            self.commands.asked.push(asked);
            return;
        } else {
            Err(texts::TRUST_IS_NOT_KNOWN.to_owned())
        };
        let mut caller = asked.caller;
        match answer {
            Ok(Answer::Says(lines)) => {
                for line in lines {
                    put(&mut caller, &ToCommand::Line(line));
                }
                self.commands.see_off((caller, IT_WAS_DONE), self.now);
            }
            Ok(Answer::Begins(beginning)) => {
                self.commands.at_work = Some(AtWork {
                    caller,
                    task: self.task_of(&beginning),
                    status: None,
                    waits_since: None,
                });
                self.commands.goes_on_at_once = true;
                self.on_behalf_of(AskedBy::ACommand, |others| others.begin(beginning));
            }
            Err(text) => {
                put(&mut caller, &ToCommand::Problem(text));
                self.commands.see_off((caller, IT_WAS_NOT_DONE), self.now);
            }
        }
    }

    fn keys_are_made_for_a_command(&self) -> bool {
        self.sets_up_for == AskedBy::ACommand && self.after_the_set_up.is_some()
    }

    fn a_question_of_a_command_stands(&self) -> bool {
        let of_an_act =
            self.acts_for == AskedBy::ACommand && self.acting.question_to_the_person().is_some();
        of_an_act || (cfg!(windows) && self.keys_are_made_for_a_command())
    }

    pub(super) fn is_done_for_a_command(&self) -> bool {
        let is_acting = self.acts_for == AskedBy::ACommand && self.acting.is_at_work();
        is_acting || self.keys_are_made_for_a_command()
    }

    fn look_whether_the_person_answers(&mut self) {
        let asks = self.a_question_of_a_command_stands();
        let stands = asks || self.keys_are_made_for_a_command();
        let now = self.now;
        let Some(at_work) = &mut self.commands.at_work else {
            return;
        };
        at_work.waits_since = stands.then(|| at_work.waits_since.unwrap_or(now));
        let is_not_answered = at_work
            .waits_since
            .is_some_and(|since| now >= since + LONGEST_WAIT_FOR_THE_PERSON);
        if is_not_answered && asks {
            self.nobody_confirmed();
        } else if is_not_answered {
            self.fail_the_command(NOT_ANSWERED);
        }
    }

    pub(super) fn nobody_confirmed(&mut self) {
        self.fail_the_command(texts::NOT_CONFIRMED);
        self.commands_rest();
    }

    fn commands_rest(&mut self) {
        self.commands.rest_until = Some(self.seconds().saturating_add(SECONDS_WITHOUT_A_QUESTION));
    }

    fn end_the_command_that_is_over(&mut self) {
        let Some(at_work) = self.commands.take_what_is_over() else {
            return;
        };
        if let Some(status) = at_work.status {
            self.commands.see_off((at_work.caller, status), self.now);
        }
        if self.a_question_of_a_command_stands() {
            self.commands_rest();
        }
        self.take_back_what_a_command_began();
    }

    fn take_back_what_a_command_began(&mut self) {
        if self.sets_up_for == AskedBy::ACommand {
            self.after_the_set_up = None;
        }
        if self.acts_for == AskedBy::ACommand {
            if self.acting.waits_for_the_answer() {
                return;
            }
            self.drop_the_act();
        }
        self.stop_the_pairings_of(AskedBy::ACommand);
    }

    pub(super) fn the_window_takes_over(&mut self) {
        let goes_through_a_pairing = match self.commands.task() {
            Some(Task::Adds(_) | Task::Joins(..)) => true,
            Some(
                Task::Founds
                | Task::WaitsForTheGroup { .. }
                | Task::Changes(_)
                | Task::SetsUpAnew { .. },
            )
            | None => false,
        };
        if goes_through_a_pairing {
            self.fail_the_command(texts::TAKEN_OVER);
            self.end_the_command_that_is_over();
        }
    }
}
