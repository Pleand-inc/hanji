use std::collections::BTreeSet;

use hanji_channel::Code;
use hanji_protocol::command::{DeviceCommand, WayToJoin};
use hanji_protocol::kind::FIRST_VERSION_WITH_THE_ACT_THAT_JOINS_AND_OPENS;
use hanji_trust::{GroupKind, Member, Record};

use crate::others::Others;
use crate::others::adding::Adding;
use crate::others::asked_by::AskedBy;
use crate::others::joining::Entering;
use crate::others::pages::name_of_the_group;
use crate::others::refused_groups::as_the_operator_lists_it;
use crate::others::texts::{self, spoken_name};
use crate::others::texts_for_commands as of_commands;
use crate::others::time_of_day::time_of_day;

const SECONDS_IN_A_MINUTE: u64 = 60;

pub(super) enum Beginning {
    Founds,
    Adds,
    Joins(Code, WayToJoin),
    TurnsOn,
    TurnsOff,
    SetsUpAnew(Vec<String>),
}

pub(super) enum Answer {
    Says(Vec<String>),
    Begins(Beginning),
}

impl Others {
    fn something_goes_on(&self) -> bool {
        let adding = self
            .adding
            .as_ref()
            .filter(|adding| adding.asked_by == AskedBy::TheWindow);
        self.commands.is_one_at_work()
            || self.acting.is_at_work()
            || self.after_the_set_up.is_some()
            || adding.is_some_and(|adding| !Adding::is_over(adding))
            || self
                .entering
                .as_ref()
                .is_some_and(|entering| !Entering::is_over(entering))
    }

    pub(super) fn answer_to(&self, command: &DeviceCommand) -> Result<Answer, String> {
        if *command != DeviceCommand::List && self.something_goes_on() {
            return Err(of_commands::SOMETHING_GOES_ON.to_owned());
        }
        match command {
            DeviceCommand::List => Ok(Answer::Says(self.lines_of_the_list())),
            DeviceCommand::CreateGroup => {
                self.commands_may_ask()?;
                self.is_in_no_group((GroupKind::Personal, of_commands::FOUNDED_ALREADY))?;
                Ok(Answer::Begins(Beginning::Founds))
            }
            DeviceCommand::Add => self.answer_to_an_adding(),
            DeviceCommand::Join(typed, way) => self.answer_to_a_joining((typed, *way)),
            DeviceCommand::TurnOn => self.answer_to_turning_on(),
            DeviceCommand::TurnOff if self.trust.is_open == Some(false) => {
                Ok(Answer::Says(vec![texts::IS_CLOSED.to_owned()]))
            }
            DeviceCommand::TurnOff => Ok(Answer::Begins(Beginning::TurnsOff)),
            DeviceCommand::Reset { loses_its_groups } => self.answer_to_a_set_up(*loses_its_groups),
        }
    }

    fn a_relay_is_used(&self) -> Result<(), String> {
        match self.why_no_relay_is_used() {
            Some(why) => Err(why.text("")),
            None => Ok(()),
        }
    }

    fn commands_may_ask(&self) -> Result<(), String> {
        match self.commands.rest_until {
            Some(until) if self.seconds() < until => {
                let time = time_of_day(until.next_multiple_of(SECONDS_IN_A_MINUTE));
                Err(of_commands::rests_until(&time))
            }
            Some(_) | None => Ok(()),
        }
    }

    pub(super) fn is_in_no_group(&self, (kind, already): (GroupKind, &str)) -> Result<(), String> {
        match self.trust.record(kind) {
            None => Ok(()),
            Some(record) if self.trust.was_removed_from(kind) => {
                Err(of_commands::was_removed_from(&name_of_the_group(record)))
            }
            Some(_) => Err(already.to_owned()),
        }
    }

    fn record_of_a_place_in(&self, kind: GroupKind) -> Option<&Record> {
        self.trust.record_with_a_place((kind, self.seconds()))
    }

    fn records_of_its_places(&self) -> Vec<&Record> {
        [GroupKind::Personal, GroupKind::Organization]
            .into_iter()
            .filter_map(|kind| self.record_of_a_place_in(kind))
            .collect()
    }

    fn answer_to_an_adding(&self) -> Result<Answer, String> {
        self.a_relay_is_used()?;
        self.commands_may_ask()?;
        if self.record_of_a_place_in(GroupKind::Personal).is_none() {
            self.is_in_no_group((GroupKind::Personal, of_commands::NO_OWN_GROUP))?;
            return Err(of_commands::NO_OWN_GROUP.to_owned());
        }
        match self.kept_pairings.next_code_at(self.seconds()) {
            Some(at) => Err(texts::codes_are_stopped_until(&time_of_day(at))),
            None => Ok(Answer::Begins(Beginning::Adds)),
        }
    }

    fn answer_to_a_joining(&self, (typed, way): (&str, WayToJoin)) -> Result<Answer, String> {
        self.a_relay_is_used()?;
        let code = Code::typed(typed).map_err(|cause| {
            eprintln!("hanji-app: the code of a command was not taken: {cause}");
            texts::CODE_IS_WRONG.to_owned()
        })?;
        self.commands_may_ask()?;
        if !way.is_of_an_organization {
            self.is_in_no_group((GroupKind::Personal, of_commands::JOINED_ALREADY))?;
        }
        if !way.stays_closed && !way.is_of_an_organization {
            self.the_holder_knows_the_act_that_opens()?;
        }
        Ok(Answer::Begins(Beginning::Joins(code, way)))
    }

    pub(super) fn the_holder_knows_the_act_that_opens(&self) -> Result<(), String> {
        let knows_it = self
            .version_of_the_holder
            .is_some_and(|version| version >= FIRST_VERSION_WITH_THE_ACT_THAT_JOINS_AND_OPENS);
        if knows_it {
            Ok(())
        } else {
            Err(texts::HOLDER_IS_OLDER.to_owned())
        }
    }

    fn answer_to_turning_on(&self) -> Result<Answer, String> {
        self.a_relay_is_used()?;
        if self.trust.is_open == Some(true) {
            return Ok(Answer::Says(vec![texts::IS_OPEN.to_owned()]));
        }
        self.commands_may_ask()?;
        if self.records_of_its_places().is_empty() {
            return Err(of_commands::CLOSED_WITHOUT_A_GROUP.to_owned());
        }
        Ok(Answer::Begins(Beginning::TurnsOn))
    }

    fn answer_to_a_set_up(&self, loses_its_groups: bool) -> Result<Answer, String> {
        let groups = self.records_of_its_places().into_iter();
        let groups = groups.map(name_of_the_group).collect::<Vec<_>>().join(", ");
        if !loses_its_groups {
            return Err(if groups.is_empty() {
                of_commands::RESET_WITHOUT_A_GROUP.to_owned()
            } else {
                of_commands::reset_needs_its_option(&groups)
            });
        }
        if cfg!(windows) {
            self.commands_may_ask()?;
        }
        if self.holder_is_too_old_for_keys() {
            return Err(texts::HOLDER_IS_OLDER.to_owned());
        }
        let lines = (!groups.is_empty()).then(|| of_commands::leaves(&groups));
        Ok(Answer::Begins(Beginning::SetsUpAnew(
            lines.into_iter().collect(),
        )))
    }

    fn lines_of_the_list(&self) -> Vec<String> {
        let mut lines = vec![spoken_name(&self.name_of_this_computer)];
        if let Some(own) = self.trust.own() {
            lines.push(texts::digits_of_this_computer(&own.digits()));
            lines.push(if self.trust.is_open == Some(true) {
                texts::IS_OPEN.to_owned()
            } else {
                texts::IS_CLOSED.to_owned()
            });
        }
        let records = self.records_of_its_places();
        if records.is_empty() {
            lines.push(of_commands::IN_NO_GROUP.to_owned());
        }
        for record in records {
            lines.push(format!(
                "{}: {}",
                name_of_the_group(record),
                as_the_operator_lists_it(record.group())
            ));
            let members = self.members_to_list(record, &BTreeSet::new());
            lines.extend(members.into_iter().map(|member| self.line_of(member)));
        }
        lines
    }

    fn line_of(&self, member: Member) -> String {
        let device = member.device;
        let line = format!("- {} ({})", self.name_of(device), self.digits_of(device));
        if self.kept_pairings.waits_for_the_joining_of(device) {
            format!("{line}. {}", texts::NOT_JOINED)
        } else {
            line
        }
    }
}
