use std::collections::TryReserveError;

use crate::app_name::AppName;
use crate::refusal::Refusal;
use crate::state::{PartOfTheState, StateWriter, count_of_at_most, demand};
use crate::status_reading::{BlockedOn, Report, Request, Status};

const MOST_RECORDS: usize = 64;

#[derive(Debug)]
pub struct StatusRecord {
    report: Report,
    app_is_from_above: bool,
    count_at_the_last_report: u64,
    count_at_the_present_status: u64,
}

impl StatusRecord {
    #[must_use]
    pub fn id(&self) -> Option<&str> {
        Some(self.report.id.as_str()).filter(|id| !id.is_empty())
    }

    #[must_use]
    pub fn status(&self) -> Status {
        self.report.status
    }

    #[must_use]
    pub fn blocked_on(&self) -> Option<BlockedOn> {
        self.report.blocked_on
    }

    #[must_use]
    pub fn progress(&self) -> Option<u8> {
        self.report.progress
    }

    #[must_use]
    pub fn app(&self) -> Option<&str> {
        self.report.app.as_ref().map(AppName::as_str)
    }

    #[must_use]
    pub fn title(&self) -> Option<&str> {
        self.report.title.as_deref()
    }

    #[must_use]
    pub fn message(&self) -> Option<&str> {
        self.report.message.as_deref()
    }

    #[must_use]
    pub fn count_at_the_last_report(&self) -> u64 {
        self.count_at_the_last_report
    }

    #[must_use]
    pub fn count_at_the_present_status(&self) -> u64 {
        self.count_at_the_present_status
    }

    fn is_named(&self, id: &str) -> bool {
        self.report.id == id
    }

    fn is_below(&self, id: &str) -> bool {
        if id.is_empty() {
            return !self.report.id.is_empty();
        }
        self.report
            .id
            .strip_prefix(id)
            .is_some_and(|rest| rest.starts_with('/'))
    }
}

#[derive(Debug, Default)]
pub struct StatusRecords {
    in_the_order_of_their_last_report: Vec<StatusRecord>,
    count_of_reports: u64,
}

impl StatusRecords {
    pub fn all(&self) -> &[StatusRecord] {
        &self.in_the_order_of_their_last_report
    }

    pub fn make_room_for(&mut self, request: &Request) -> Result<(), TryReserveError> {
        match request {
            Request::Clear(_) => Ok(()),
            Request::Keep(_) => self.in_the_order_of_their_last_report.try_reserve(1),
        }
    }

    pub fn obey(&mut self, request: Request) {
        self.count_of_reports += 1;
        match request {
            Request::Clear(id) => {
                self.take_away(|record| record.is_named(&id) || record.is_below(&id));
            }
            Request::Keep(report) => self.keep(report),
        }
    }

    fn keep(&mut self, report: Report) {
        let earlier = self
            .in_the_order_of_their_last_report
            .iter()
            .position(|record| record.is_named(&report.id))
            .map(|place| self.in_the_order_of_their_last_report.remove(place));
        let app_before = earlier.as_ref().and_then(|record| record.report.app);
        let app = report.app.or_else(|| self.app_from_above(&report.id));
        let record = StatusRecord {
            app_is_from_above: report.app.is_none(),
            count_at_the_last_report: self.count_of_reports,
            count_at_the_present_status: earlier
                .filter(|record| record.status() == report.status)
                .map_or(self.count_of_reports, |record| {
                    record.count_at_the_present_status
                }),
            report: Report { app, ..report },
        };
        self.in_the_order_of_their_last_report.push(record);
        if app != app_before {
            self.hand_the_apps_down();
        }
        self.drop_the_one_past_the_limit();
    }

    fn drop_the_one_past_the_limit(&mut self) {
        if self.all().len() > MOST_RECORDS
            && let Some(oldest) = self.all().first()
        {
            let count = oldest.count_at_the_last_report;
            self.take_away(|record| record.count_at_the_last_report == count);
        }
    }

    fn record_above(&self, id: &str) -> Option<&StatusRecord> {
        let mut below = id;
        while !below.is_empty() {
            let above = below.rsplit_once('/').map_or("", |(above, _)| above);
            let record = self.all().iter().find(|record| record.is_named(above));
            if record.is_some() {
                return record;
            }
            below = above;
        }
        None
    }

    fn app_from_above(&self, id: &str) -> Option<AppName> {
        let mut above = self.record_above(id);
        while let Some(record) = above {
            if !record.app_is_from_above {
                return record.report.app;
            }
            above = self.record_above(&record.report.id);
        }
        None
    }

    fn hand_the_apps_down(&mut self) {
        for place in 0..self.all().len() {
            let app = self
                .all()
                .get(place)
                .filter(|record| record.app_is_from_above)
                .map(|record| self.app_from_above(&record.report.id));
            if let Some(app) = app
                && let Some(record) = self.in_the_order_of_their_last_report.get_mut(place)
            {
                record.report.app = app;
            }
        }
    }

    fn take_away(&mut self, goes: impl Fn(&StatusRecord) -> bool) {
        for place in 0..self.all().len() {
            let loses_the_one_above = self
                .all()
                .get(place)
                .and_then(|record| self.record_above(&record.report.id))
                .is_some_and(&goes);
            if loses_the_one_above
                && let Some(record) = self.in_the_order_of_their_last_report.get_mut(place)
                && record.report.app.is_some()
            {
                record.app_is_from_above = false;
            }
        }
        self.in_the_order_of_their_last_report
            .retain(|record| !goes(record));
    }

    pub fn end_those_of_a_running_program(&mut self) {
        self.take_away(|record| match record.status() {
            Status::Idle | Status::Working | Status::Blocked => true,
            Status::Done | Status::Error => false,
        });
    }

    pub fn forget_all(&mut self) {
        *self = Self {
            count_of_reports: self.count_of_reports,
            ..Self::default()
        };
    }

    fn takes_back(&self, record: &StatusRecord) -> bool {
        let count_of_the_last = self
            .all()
            .last()
            .map_or(0, StatusRecord::count_at_the_last_report);
        count_of_the_last < record.count_at_the_last_report
            && record.count_at_the_last_report <= self.count_of_reports
            && record.count_at_the_present_status <= record.count_at_the_last_report
            && !self
                .all()
                .iter()
                .any(|other| other.is_named(&record.report.id))
    }

    fn has_the_right_app(&self, record: &StatusRecord) -> bool {
        if record.app_is_from_above {
            record.report.app == self.app_from_above(&record.report.id)
        } else {
            record.report.app.is_some()
        }
    }
}

impl PartOfTheState for StatusRecord {
    fn write_to(&self, state: &mut StateWriter) {
        self.report.write_to(state);
        self.app_is_from_above.write_to(state);
        self.count_at_the_last_report.write_to(state);
        self.count_at_the_present_status.write_to(state);
    }

    fn read_from(state: &mut &[u8]) -> Result<Self, Refusal> {
        Ok(Self {
            report: Report::read_from(state)?,
            app_is_from_above: bool::read_from(state)?,
            count_at_the_last_report: u64::read_from(state)?,
            count_at_the_present_status: u64::read_from(state)?,
        })
    }
}

impl PartOfTheState for StatusRecords {
    fn write_to(&self, state: &mut StateWriter) {
        self.count_of_reports.write_to(state);
        state.put_a_count(self.all().len());
        for record in self.all() {
            record.write_to(state);
        }
    }

    fn read_from(state: &mut &[u8]) -> Result<Self, Refusal> {
        let mut records = Self {
            count_of_reports: u64::read_from(state)?,
            ..Self::default()
        };
        let count = count_of_at_most(state, MOST_RECORDS)?;
        records
            .in_the_order_of_their_last_report
            .try_reserve_exact(count)?;
        for _ in 0..count {
            let record = StatusRecord::read_from(state)?;
            demand(records.takes_back(&record))?;
            records.in_the_order_of_their_last_report.push(record);
        }
        demand(
            records
                .all()
                .iter()
                .all(|record| records.has_the_right_app(record)),
        )?;
        Ok(records)
    }
}
