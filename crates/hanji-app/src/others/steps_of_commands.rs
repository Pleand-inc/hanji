use std::time::{Duration, Instant};

use hanji_channel::{Introduction, Invitation};
use hanji_protocol::command::WayToJoin;
use hanji_trust::{DeviceId, GroupKind, Record};

use crate::others::acting::Done;
use crate::others::adding::{Adding, AddingEnd, ShownAdding};
use crate::others::answers_to_commands::Beginning;
use crate::others::asked_by::AskedBy;
use crate::others::commands::{IT_WAS_DONE, Task, ToldOfTheAdding, ToldOfTheJoining};
use crate::others::joining::{Entering, ShownJoining};
use crate::others::pages::name_of_the_group;
use crate::others::pages_of_a_pairing::{what_invites, why_a_joining_ended, why_an_adding_ended};
use crate::others::press::Press;
use crate::others::refused_groups::{NOT_ADMITTED, as_the_operator_lists_it};
use crate::others::texts::{self, spoken_name};
use crate::others::texts_for_commands as of_commands;
use crate::others::{AfterTheSetUp, Others};

const LONGEST_WAIT_FOR_THE_GROUP: Duration = Duration::from_secs(10);
const LONGEST_WAIT_FOR_NEW_KEYS: Duration = Duration::from_secs(120);

impl Others {
    pub(super) fn task_of(&self, beginning: &Beginning) -> Task {
        match beginning {
            Beginning::Founds => Task::Founds,
            Beginning::Adds => Task::Adds(ToldOfTheAdding::Nothing),
            Beginning::Joins(_, way) => Task::Joins(*way, ToldOfTheJoining::Nothing),
            Beginning::TurnsOn => Task::Changes(of_commands::TURNED_ON),
            Beginning::TurnsOff => Task::Changes(of_commands::TURNED_OFF),
            Beginning::SetsUpAnew(_) => Task::SetsUpAnew {
                before: self.trust.own_device(),
                gives_up_at: self.now + LONGEST_WAIT_FOR_NEW_KEYS,
            },
        }
    }

    pub(super) fn begin(&mut self, beginning: Beginning) {
        match beginning {
            Beginning::Founds => self.found(GroupKind::Personal, String::new()),
            Beginning::Adds => {
                self.keep_what_the_window_shows_of_its_pairings();
                self.add_to(GroupKind::Personal);
            }
            Beginning::Joins(code, _) => {
                self.keep_what_the_window_shows_of_its_pairings();
                self.enter(code);
            }
            Beginning::TurnsOn => {
                self.say(of_commands::ANSWER_AT_THE_COMPUTER);
                self.press_for_an_act(Press::TurnOn);
            }
            Beginning::TurnsOff => self.press_for_an_act(Press::TurnOff),
            Beginning::SetsUpAnew(lines) => {
                for line in lines {
                    self.say(line);
                }
                self.set_up(AfterTheSetUp::Nothing, true);
            }
        }
    }

    pub(super) fn watch_the_command(&mut self) {
        match self.commands.task() {
            Some(Task::Founds | Task::Changes(_)) => {
                if !self.is_done_for_a_command() {
                    self.fail_the_command(texts::NOT_ANSWERED);
                }
            }
            Some(Task::WaitsForTheGroup { gives_up_at }) => self.look_for_the_group(gives_up_at),
            Some(Task::Adds(told)) => self.watch_the_adding(told),
            Some(Task::Joins(way, told)) => self.watch_the_joining((way, told)),
            Some(Task::SetsUpAnew {
                before,
                gives_up_at,
            }) => self.look_for_the_new_keys((before, gives_up_at)),
            None => {}
        }
    }

    pub(super) fn an_act_of_the_command_was_done(&mut self, done: Done) {
        if done == Done::AndNotSaved {
            self.say(texts::NOT_SAVED);
        }
        match self.commands.task() {
            Some(Task::Founds) => self.commands.goes_on_with(Task::WaitsForTheGroup {
                gives_up_at: self.now + LONGEST_WAIT_FOR_THE_GROUP,
            }),
            Some(Task::Changes(text)) => {
                self.say(text);
                self.commands.ends_with(IT_WAS_DONE);
            }
            Some(Task::Joins(..)) => self.commands.ends_with(IT_WAS_DONE),
            Some(Task::WaitsForTheGroup { .. } | Task::Adds(_) | Task::SetsUpAnew { .. })
            | None => {}
        }
    }

    fn look_for_the_group(&mut self, gives_up_at: Instant) {
        let group = self
            .trust
            .record_with_a_place((GroupKind::Personal, self.seconds()))
            .map(Record::group);
        if let Some(group) = group {
            self.say(as_the_operator_lists_it(group));
            self.commands.ends_with(IT_WAS_DONE);
        } else if self.now >= gives_up_at {
            self.fail_the_command(texts::NOT_ANSWERED);
        }
    }

    fn look_for_the_new_keys(&mut self, (before, gives_up_at): (Option<DeviceId>, Instant)) {
        let own = self
            .trust
            .own()
            .filter(|own| self.signer.is_some() && Some(own.identity()) != before);
        if let Some(own) = own {
            self.say(of_commands::SET_UP_ANEW);
            self.say(texts::digits_of_this_computer(&own.digits()));
            self.commands.ends_with(IT_WAS_DONE);
        } else if self.now >= gives_up_at {
            self.fail_the_command(texts::NOT_ANSWERED);
        }
    }

    fn watch_the_adding(&mut self, told: ToldOfTheAdding) {
        let shown = self
            .adding
            .as_ref()
            .filter(|adding| adding.asked_by == AskedBy::ACommand)
            .map(Adding::shown);
        match shown {
            None => self.fail_the_command(texts::NOT_ANSWERED),
            Some(ShownAdding::WaitsForTheRelay) => {}
            Some(ShownAdding::Code {
                digits, is_entered, ..
            }) => {
                if told == ToldOfTheAdding::Nothing {
                    self.say_the_code(&digits);
                } else if is_entered && told == ToldOfTheAdding::TheCode {
                    self.say(texts::CHECKS_THE_DEVICE);
                    self.told_of_the_adding(ToldOfTheAdding::ThatItWasEntered);
                }
            }
            Some(ShownAdding::AsksThePerson(introduction)) => {
                if self.acting.is_at_work() {
                    return;
                }
                if told < ToldOfTheAdding::TheDevice {
                    self.say_what_the_new_device_is(&introduction);
                }
                self.approve();
            }
            Some(ShownAdding::WaitsForTheJoining(name)) => {
                if told < ToldOfTheAdding::TheApproval {
                    self.say(texts::waits_for_the_joining_at(&spoken_name(&name)));
                    self.told_of_the_adding(ToldOfTheAdding::TheApproval);
                }
            }
            Some(ShownAdding::IsOver(end)) => self.say_how_the_adding_ended((end, told)),
        }
    }

    fn told_of_the_adding(&mut self, told: ToldOfTheAdding) {
        self.commands.goes_on_with(Task::Adds(told));
    }

    fn say_the_code(&mut self, digits: &str) {
        let until = texts::holds_until(&self.code_holds_until);
        self.say(digits);
        self.say(texts::GIVE_THE_CODE);
        self.say(of_commands::command_that_joins(digits));
        self.say(until);
        self.told_of_the_adding(ToldOfTheAdding::TheCode);
    }

    fn say_what_the_new_device_is(&mut self, introduction: &Introduction) {
        let name = spoken_name(&introduction.shown_name);
        self.say(format!("{name} ({})", introduction.digits));
        self.say(texts::COMPARE_THE_DIGITS);
        if introduction.is_name_taken {
            self.say(texts::NAME_IS_TAKEN);
        }
        self.say(texts::opens_every_own_computer(&name));
        if !introduction.is_a_member_already {
            self.say(of_commands::ANSWER_AT_THE_COMPUTER);
        }
        self.told_of_the_adding(ToldOfTheAdding::TheDevice);
    }

    fn say_how_the_adding_ended(&mut self, (end, told): (AddingEnd, ToldOfTheAdding)) {
        let refused = self
            .group_that_the_relay_refuses(GroupKind::Personal)
            .filter(|_| end == AddingEnd::RelayDidNotAnswer);
        if end == AddingEnd::Joined {
            self.say(why_an_adding_ended(end));
            self.commands.ends_with(IT_WAS_DONE);
        } else if told == ToldOfTheAdding::TheApproval {
            self.fail_the_command(texts::NOT_JOINED);
        } else if let Some(group) = refused {
            let identity = as_the_operator_lists_it(group);
            self.fail_the_command(format!("{}\n{identity}", NOT_ADMITTED.text("")));
        } else if self.next_code_at.is_empty() {
            self.fail_the_command(why_an_adding_ended(end));
        } else {
            let text = texts::codes_are_stopped_until(&self.next_code_at);
            self.fail_the_command(text);
        }
    }

    fn watch_the_joining(&mut self, (way, told): (WayToJoin, ToldOfTheJoining)) {
        let shown = self
            .entering
            .as_ref()
            .filter(|entering| entering.asked_by == AskedBy::ACommand)
            .map(Entering::shown);
        let Some(shown) = shown else {
            if !self.is_done_for_a_command() {
                self.fail_the_command(texts::NOT_ANSWERED);
            }
            return;
        };
        if told == ToldOfTheJoining::Nothing
            && let Some(own) = self.trust.own()
        {
            self.say(texts::digits_of_this_computer(&own.digits()));
            self.say(texts::WAITS_FOR_THE_APPROVAL);
            self.commands
                .goes_on_with(Task::Joins(way, ToldOfTheJoining::TheDigits));
        }
        match shown {
            ShownJoining::IsAtWork => {}
            ShownJoining::AsksThePerson(invitation) => {
                if told != ToldOfTheJoining::TheInvitation && !self.acting.is_at_work() {
                    self.answer_the_invitation((way, &invitation));
                }
            }
            ShownJoining::IsOver(end) => self.fail_the_command(why_a_joining_ended(end)),
        }
    }

    fn may_take_the_invitation(
        &self,
        (way, invitation): (WayToJoin, &Invitation),
    ) -> Result<bool, String> {
        let kind = invitation.record.kind();
        match kind {
            GroupKind::Personal => {
                self.is_in_no_group((kind, of_commands::JOINED_ALREADY))?;
                if !way.stays_closed {
                    self.the_holder_knows_the_act_that_opens()?;
                }
                Ok(!way.stays_closed)
            }
            GroupKind::Organization => {
                let name = self.trust.record(kind).map_or_default(name_of_the_group);
                self.is_in_no_group((kind, &of_commands::is_in_already(&name)))?;
                Ok(false)
            }
        }
    }

    fn answer_the_invitation(&mut self, (way, invitation): (WayToJoin, &Invitation)) {
        let opens = match self.may_take_the_invitation((way, invitation)) {
            Ok(opens) => opens,
            Err(text) => {
                self.fail_the_command(text);
                return;
            }
        };
        self.say(what_invites(invitation));
        if opens {
            self.say(of_commands::OPENS_FOR_THE_GROUP);
        } else if invitation.record.kind() == GroupKind::Personal {
            self.say(texts::OPENS_WHILE_IT_IS_ON);
        }
        self.say(of_commands::ANSWER_AT_THE_COMPUTER);
        self.commands
            .goes_on_with(Task::Joins(way, ToldOfTheJoining::TheInvitation));
        self.join(opens);
    }
}
