#![cfg(test)]

use std::fs;
use std::io::{ErrorKind, Read, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};

use hanji_holder::serving::socket_for_acts_in;
use hanji_protocol::frame::message_at_the_start;
use hanji_protocol::trust::{
    ActNumber as ToldNumber, AnswerToAnAct, DeviceIdentity, FromApp, GroupKind as ToldKind,
    LogOfAccess, OpenRemoval, OpenRemovals, OwnKeys, RecordOfAGroup, RelayOfAGroup,
    StandingOfARelay, ToApp, TrustOnDisk,
};
use hanji_trust::{Act, DeviceId, GroupKind, Narrowing, Record, Statement, Widening};

use super::device::Person;

const BYTES_READ_AT_ONCE: usize = 65_536;

pub struct TrustOfATest {
    pub own: Person,
    pub personal: Option<Record>,
    pub organization: Option<Record>,
    pub keys: OwnKeys,
    pub is_open: bool,
    pub let_in: Vec<DeviceId>,
    pub attached: Vec<DeviceId>,
    pub removals: Vec<OpenRemoval>,
    pub on_disk: TrustOnDisk,
    pub log_of_access: LogOfAccess,
    pub answers_with: Option<AnswerToAnAct>,
    pub acts: Vec<Act>,
    pub heard: Vec<FromApp>,
    pub gives_a_number: bool,
    pub numbers_asked_for: u8,
    pub numbers_given: u8,
    socket: PathBuf,
    listener: Option<UnixListener>,
    stream: Option<UnixStream>,
    came: Vec<u8>,
}

pub fn identity(device: DeviceId) -> DeviceIdentity {
    DeviceIdentity(*device.bytes())
}

fn identities(devices: &[DeviceId]) -> Vec<DeviceIdentity> {
    devices.iter().copied().map(identity).collect()
}

const fn told_kind(kind: GroupKind) -> ToldKind {
    match kind {
        GroupKind::Personal => ToldKind::Personal,
        GroupKind::Organization => ToldKind::Organization,
    }
}

impl TrustOfATest {
    pub fn in_the_folder(folder: &Path, own: Person) -> Self {
        let keys = OwnKeys::Made(own.card.keys().to_bytes());
        Self {
            own,
            personal: None,
            organization: None,
            keys,
            is_open: false,
            let_in: Vec::new(),
            attached: Vec::new(),
            removals: Vec::new(),
            on_disk: TrustOnDisk::Saved,
            log_of_access: LogOfAccess::Written,
            answers_with: Some(AnswerToAnAct::Accepted),
            acts: Vec::new(),
            heard: Vec::new(),
            gives_a_number: true,
            numbers_asked_for: 0,
            numbers_given: 0,
            socket: socket_for_acts_in(folder),
            listener: None,
            stream: None,
            came: Vec::new(),
        }
    }

    pub fn begin(&mut self) {
        let listener = UnixListener::bind(&self.socket).unwrap();
        listener.set_nonblocking(true).unwrap();
        self.listener = Some(listener);
    }

    pub fn end(&mut self) {
        self.listener = None;
        self.stream = None;
        self.came.clear();
        fs::remove_file(&self.socket).unwrap();
    }

    pub fn loses_the_app(&mut self) {
        self.stream = None;
        self.came.clear();
    }

    pub fn is_reached(&self) -> bool {
        self.stream.is_some()
    }

    pub const fn record(&mut self, kind: GroupKind) -> &mut Option<Record> {
        match kind {
            GroupKind::Personal => &mut self.personal,
            GroupKind::Organization => &mut self.organization,
        }
    }

    pub fn tell(&mut self, told: &ToApp) {
        if let Some(stream) = &mut self.stream {
            stream.write_all(&told.to_bytes().unwrap()).unwrap();
        }
    }

    pub fn tell_everything(&mut self) {
        let records = [GroupKind::Personal, GroupKind::Organization].map(|kind| {
            let record = self.record(kind).as_ref().map(Record::to_bytes);
            RecordOfAGroup::in_parts(told_kind(kind), &record.unwrap_or_default())
        });
        let mut told = vec![ToApp::OwnKeys(self.keys.clone())];
        told.extend(records.concat().into_iter().map(ToApp::RecordOfAGroup));
        told.extend([
            ToApp::LetIn(identities(&self.let_in)),
            ToApp::IsOpenToOthers(self.is_open),
            ToApp::Attached(identities(&self.attached)),
            ToApp::OpenRemovals(OpenRemovals {
                removals: self.removals.clone(),
                more_follows: false,
            }),
            ToApp::TrustOnDisk(self.on_disk),
            ToApp::LogOfAccess(self.log_of_access),
        ]);
        for one in &told {
            self.tell(one);
        }
    }

    pub fn tell_of_the_relay(&mut self, kind: GroupKind, standing: StandingOfARelay) {
        let group = told_kind(kind);
        self.tell(&ToApp::RelayOfAGroup(RelayOfAGroup { group, standing }));
    }

    pub fn advance(&mut self) {
        let accepted = self.listener.as_ref().map(UnixListener::accept);
        if let Some(Ok((stream, _))) = accepted {
            stream.set_nonblocking(true).unwrap();
            self.stream = Some(stream);
            self.tell_everything();
        }
        let Some(stream) = &mut self.stream else {
            return;
        };
        let mut bytes = vec![0; BYTES_READ_AT_ONCE];
        loop {
            match stream.read(&mut bytes) {
                Ok(0) => break,
                Ok(count) => self.came.extend(&bytes[..count]),
                Err(cause) if cause.kind() == ErrorKind::WouldBlock => break,
                Err(cause) => panic!("the second socket of the holder: {cause}"),
            }
        }
        while let Some((message, rest)) = message_at_the_start(&self.came).unwrap() {
            let (message, rest) = (FromApp::read(message).unwrap(), rest.to_vec());
            self.came = rest;
            self.take(message);
        }
    }

    fn take(&mut self, message: FromApp) {
        match message {
            FromApp::RequestForANumber => {
                self.numbers_asked_for += 1;
                if !self.gives_a_number {
                    return;
                }
                self.numbers_given += 1;
                let number = ToldNumber([self.numbers_given; 16]);
                self.tell(&ToApp::NumberForAnAct(number));
            }
            FromApp::Act(act) => self.take_an_act(Act::read(&act).unwrap()),
            FromApp::Pairing(_)
            | FromApp::SetUp(_)
            | FromApp::StatementsOfAMember(_)
            | FromApp::ConnectAgain
            | FromApp::Relay(_)
            | FromApp::ChangeOfTheComputer(_) => self.heard.push(message),
        }
    }

    fn take_an_act(&mut self, act: Act) {
        self.acts.push(act.clone());
        let Some(answer) = self.answers_with else {
            return;
        };
        self.tell(&ToApp::AnswerToAnAct(answer));
        if matches!(answer, AnswerToAnAct::Refused(_)) {
            return;
        }
        self.carry_out(act);
        self.tell_everything();
    }

    fn carry_out(&mut self, act: Act) {
        match act {
            Act::State(statement) => self.take_the_statement(*statement),
            Act::Widen(signed) => match signed.widening {
                Widening::TurnOn => self.is_open = true,
                Widening::LetIn(device) => self.let_in.push(device),
                Widening::Join(record) => {
                    let record = Record::read(&record).unwrap();
                    self.is_open &= record.kind() == GroupKind::Organization;
                    self.keep(record);
                }
                Widening::JoinAndTurnOn(record) => {
                    self.keep(Record::read(&record).unwrap());
                    self.is_open = true;
                }
            },
            Act::Narrow(narrowing) => match narrowing {
                Narrowing::TurnOff => self.is_open = false,
                Narrowing::TakeOff(device) => self.let_in.retain(|held| *held != device),
                Narrowing::EndChannel(device) => self.attached.retain(|held| *held != device),
            },
        }
    }

    fn take_the_statement(&mut self, statement: Statement) {
        for kind in [GroupKind::Personal, GroupKind::Organization] {
            if let Some(record) = self.record(kind)
                && record.group() == statement.group()
            {
                record.take(vec![statement]);
                return;
            }
        }
        self.keep(Record::founded_by(statement).unwrap());
    }

    fn keep(&mut self, record: Record) {
        let place = self.record(record.kind());
        *place = Some(record);
    }

    pub fn last_act(&self) -> &Act {
        self.acts.last().unwrap()
    }
}
