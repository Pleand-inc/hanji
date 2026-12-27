use hanji_protocol::closing::{Reason, SpokenByTheHolder};
use hanji_protocol::first::{FirstAnswer, FirstFault, FirstMessage};
use hanji_protocol::frame::message_at_the_start;
use hanji_protocol::holder::FromHolder;
use hanji_protocol::purpose::Purpose;
use hanji_protocol::viewer::FromViewer;
use hanji_system::{Endpoint, Ready};

use super::awake::Want;
use super::beginning::VERSION;
use super::connection::{Connection, Origin, Stand};
use super::doors::Entered;
use super::engine::Engine;
use super::holder::Holder;
use super::limits::MOST_UNANSWERED_REQUESTS;
use super::pending::MadeBy;
use crate::log::Event;
use crate::records::{Kept, Standing};
use crate::tabs::ConnectionNumber;

impl<E: Engine> Holder<E> {
    pub(super) fn let_connections_in(&mut self, ready: &Ready) {
        if ready.reads(&self.door_for_viewers) || self.door_for_viewers.rests_until().is_some() {
            let entered = self.door_for_viewers.let_in(self.now);
            for endpoint in self.endpoints_of(entered) {
                self.connection_opened(endpoint, Origin::ThisComputer);
            }
        }
        if ready.reads(&self.door_for_acts) || self.door_for_acts.rests_until().is_some() {
            let entered = self.door_for_acts.let_in(self.now);
            for endpoint in self.endpoints_of(entered) {
                self.app_connected(endpoint);
            }
        }
    }

    fn endpoints_of(&mut self, entered: Entered) -> Vec<Endpoint> {
        if let Some(cause) = &entered.refused {
            self.log.write(Event::RequestFailed {
                result: "connection-not-taken",
                error: cause.of_the_system().map(Into::into),
            });
        }
        entered.endpoints
    }

    pub fn channel_opened(&mut self, endpoint: Endpoint) -> Option<ConnectionNumber> {
        self.connection_opened(endpoint, Origin::AnotherDevice)
    }

    fn connection_opened(
        &mut self,
        endpoint: Endpoint,
        origin: Origin,
    ) -> Option<ConnectionNumber> {
        let beside_the_viewers = self
            .connections
            .values()
            .filter(|connection| !connection.is_attached())
            .count();
        if beside_the_viewers >= self.limits.connections_beside_the_viewers {
            self.log.write(Event::LimitReached {
                limit: "connections-beside-the-viewers",
            });
            return None;
        }
        self.connections_made += 1;
        let number = ConnectionNumber(self.connections_made);
        self.connections
            .insert(number, Connection::over(endpoint, origin, self.now));
        Some(number)
    }

    pub(super) fn hear_the_connections(&mut self, ready: &Ready) {
        let heard = self
            .connections
            .iter()
            .filter(|(_, connection)| {
                connection.is_heard()
                    && (connection.has_unread_messages || ready.reads(&connection.line))
            })
            .map(|(number, _)| *number)
            .collect::<Vec<_>>();
        for number in heard {
            self.hear(number, ready);
        }
    }

    fn hear(&mut self, number: ConnectionNumber, ready: &Ready) {
        let Some(connection) = self.connections.get_mut(&number) else {
            return;
        };
        if ready.reads(&connection.line) {
            connection.line.receive();
        }
        let mut came = connection.line.hand_out_what_came();
        let left = self.take_the_messages_in(&came, number);
        came.drain(..came.len().saturating_sub(left));
        let Some(connection) = self.connections.get_mut(&number) else {
            return;
        };
        connection.has_unread_messages = !connection.is_heard();
        connection.line.keep_for_later(came);
        if connection.line.is_over() && !connection.has_unread_messages {
            self.connection_ended(number);
        }
    }

    fn take_the_messages_in(&mut self, came: &[u8], from: ConnectionNumber) -> usize {
        let mut rest = came;
        while let Some(left) = self.take_the_message_at_the_start_of(rest, from) {
            rest = rest
                .get(rest.len().saturating_sub(left)..)
                .unwrap_or_default();
        }
        rest.len()
    }

    fn take_the_message_at_the_start_of(
        &mut self,
        came: &[u8],
        from: ConnectionNumber,
    ) -> Option<usize> {
        let connection = self
            .connections
            .get(&from)
            .filter(|connection| connection.is_heard())?;
        match connection.stand {
            Stand::BeforeItsFirstMessage { .. } => self.take_a_first_message_of(came, from),
            Stand::Reporting { version, .. } => {
                let left = self.take_a_message_of(came, (from, Purpose::Report, version))?;
                if let Some(connection) = self.connections.get_mut(&from) {
                    connection.stand = Stand::reports_from(self.now, version);
                }
                Some(left)
            }
            Stand::Attached { version } => {
                self.take_a_message_of(came, (from, Purpose::Attach, version))
            }
        }
    }

    fn take_a_first_message_of(&mut self, came: &[u8], from: ConnectionNumber) -> Option<usize> {
        match FirstMessage::at_the_start(came) {
            Ok(None) => None,
            Ok(Some((first, rest))) => {
                self.welcome(from, &first);
                Some(rest.len())
            }
            Err(FirstFault::NotHanji) => {
                self.connection_ended(from);
                None
            }
            Err(FirstFault::Faulty(fault)) => {
                self.close(from, fault.reason());
                None
            }
        }
    }

    fn take_a_message_of(
        &mut self,
        came: &[u8],
        sender: (ConnectionNumber, Purpose, u16),
    ) -> Option<usize> {
        let (from, purpose, version) = sender;
        let read = message_at_the_start(came).and_then(|found| {
            found
                .map(|(message, rest)| {
                    FromViewer::read(message, purpose)
                        .and_then(|message| message.under(version))
                        .map(|message| (message, rest.len()))
                })
                .transpose()
        });
        match read {
            Ok(None) => None,
            Ok(Some((message, left))) => {
                self.take_counted(message, from);
                Some(left)
            }
            Err(fault) => {
                self.close(from, fault.reason());
                None
            }
        }
    }

    pub fn take_counted(&mut self, message: FromViewer, from: ConnectionNumber) {
        let Some(connection) = self.connections.get_mut(&from) else {
            return;
        };
        if message.request().is_some() {
            if connection.unanswered_requests >= MOST_UNANSWERED_REQUESTS {
                self.close(from, Reason::TooManyRequests);
                return;
            }
            connection.unanswered_requests += 1;
        }
        connection.handled_messages += 1;
        self.take_a_message(message, from);
    }

    pub fn welcome(&mut self, number: ConnectionNumber, first: &FirstMessage) {
        let Some(connection) = self.connections.get(&number) else {
            return;
        };
        let common = self.spoken.highest_common_with(first.versions);
        match (first.purpose, connection.origin) {
            (Purpose::TakeOver | Purpose::Report, Origin::AnotherDevice) => {
                self.close(number, Reason::OnlyOnThisComputer);
            }
            (Purpose::TakeOver, Origin::ThisComputer) => self.hand_over_for(number),
            (Purpose::Report | Purpose::Attach, Origin::ThisComputer | Origin::AnotherDevice) => {
                match common {
                    None => {
                        let spoken = SpokenByTheHolder {
                            versions: self.spoken,
                            version_of_the_holder: VERSION.to_owned(),
                        };
                        self.close(number, Reason::VersionNotCommon(spoken));
                    }
                    Some(version) if first.purpose == Purpose::Attach => {
                        self.attach(number, version);
                    }
                    Some(version) => {
                        self.greet(number, version);
                        if let Some(connection) = self.connections.get_mut(&number) {
                            connection.stand = Stand::reports_from(self.now, version);
                        }
                    }
                }
            }
        }
    }

    fn greet(&mut self, number: ConnectionNumber, agreed_version: u16) {
        let answer = FromHolder::FirstAnswer(FirstAnswer {
            agreed_version,
            number_of_the_holder: self.number,
            version_of_the_holder: VERSION.to_owned(),
        });
        if let (Some(connection), Ok(bytes)) =
            (self.connections.get_mut(&number), answer.to_bytes())
        {
            connection.line.put(bytes);
        }
    }

    fn attach(&mut self, number: ConnectionNumber, version: u16) {
        let attached = self
            .connections
            .values()
            .filter(|connection| connection.is_attached())
            .count();
        if attached >= self.limits.viewers {
            self.close(number, Reason::TooManyViewers);
            return;
        }
        self.greet(number, version);
        let terminals = self.tabs.terminals();
        let is_not_saved = self.keeping.standing_of(Kept::Tabs) == Standing::NotSaved;
        let was_set_aside = self.keeping.set_aside().is_some();
        let Some(connection) = self.connections.get_mut(&number) else {
            return;
        };
        connection.stand = Stand::Attached { version };
        connection.pending.list(MadeBy::TheHolder);
        for (terminal, _) in terminals {
            connection.pending.terminal(terminal, MadeBy::TheHolder);
        }
        connection.pending.standing_of_the_records = is_not_saved;
        connection.pending.records_set_aside = was_set_aside;
        self.log.write(Event::ViewerAttached { viewer: number.0 });
        self.another_device_may_be_attached();
    }

    pub(super) fn another_device_may_be_attached(&mut self) {
        let is_attached = self.connections.values().any(|connection| {
            connection.is_attached() && connection.origin == Origin::AnotherDevice
        });
        self.keeps_awake(Want::ADeviceIsAttached, is_attached);
    }
}
