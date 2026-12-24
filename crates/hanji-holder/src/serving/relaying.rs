use std::collections::VecDeque;

use hanji_channel::{Allowance, Envelope, FramesOnTheWay, MOST_BYTES_OF_AN_ENVELOPE, Pace};
use hanji_protocol::trust::StandingOfARelay;
use hanji_trust::{Connection, ConnectionKind, DeviceId, GroupId, Statement, StatementId, packed};

use super::reach::Reach;
use super::waiting::{Interests, Ready};
use crate::carrier::{
    Aside, Carrier, Cut, Happened, NotSent, Place, Standing, every_statement_was_given,
};
use crate::enclave;
use crate::trusting::removals_in;

const BYTES_OF_THE_KIND: usize = 2;
const LONGEST_FAREWELL: u64 = 1_000;
const NOTHING_ON_THE_WAY: FramesOnTheWay = FramesOnTheWay {
    of_the_channel: 0,
    of_every_channel: 0,
    channels: 1,
};

pub type Signed = Result<[u8; enclave::BYTES_OF_A_SIGNATURE], enclave::Failure>;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Proof {
    NotAsked,
    Signed([u8; enclave::BYTES_OF_A_SIGNATURE]),
    NotMade,
}

#[derive(Debug)]
enum Stage {
    NotConnected,
    Unproven,
    Signing(Aside<Signed>),
    HearingStatements,
    Member,
}

#[derive(Debug)]
struct Ping {
    content: Vec<u8>,
    removals: Vec<StatementId>,
}

#[derive(Debug)]
pub struct Relayed {
    pub connection: Connection,
    pub standing: StandingOfARelay,
    carrier: Carrier,
    stage: Stage,
    pace: Pace,
    unsent: VecDeque<Vec<u8>>,
    pings: Vec<Ping>,
    pings_made: u64,
    ends_at: Option<u64>,
}

fn standing_after(cut: &Cut) -> StandingOfARelay {
    match cut {
        Cut::NotStarted(_) | Cut::NameNotFound(_) | Cut::NotReached(_) | Cut::NotAnswered => {
            StandingOfARelay::NotReached
        }
        Cut::NotVerified(_) => StandingOfARelay::NotVerified,
        Cut::NotAsExpected(_) => StandingOfARelay::NotAsExpected,
        Cut::Refused(refusal) => StandingOfARelay::Refused(refusal.words().to_owned()),
        Cut::Replaced => StandingOfARelay::Replaced,
        Cut::Closed(_) | Cut::Broken(_) | Cut::Silent | Cut::Slept => StandingOfARelay::Cut,
    }
}

impl Relayed {
    pub fn for_the_group(group: GroupId, (own, reach): (DeviceId, &Reach)) -> Self {
        let connection = Connection {
            group,
            device: own,
            kind: ConnectionKind::Holder,
        };
        Self {
            carrier: Carrier::at_rest(
                reach.relay.clone(),
                Place::Group(connection),
                reach.tls.clone(),
            ),
            connection,
            standing: StandingOfARelay::Connecting,
            stage: Stage::NotConnected,
            pace: Pace::of_a_new_connection(),
            unsent: VecDeque::new(),
            pings: Vec::new(),
            pings_made: 0,
            ends_at: None,
        }
    }

    pub fn gather(&self, interests: &mut Interests) {
        if let Some(descriptor) = self.carrier.descriptor() {
            interests.wait_to_read(&descriptor);
            if self.carrier.waits_for_room() {
                interests.wait_to_write(&descriptor);
            }
        }
        if let Stage::Signing(signed) = &self.stage {
            interests.wait_to_read(signed);
        }
    }

    pub fn wakes_at(&self) -> Option<u64> {
        self.carrier
            .wakes_at()
            .into_iter()
            .chain(self.ends_at)
            .min()
    }

    pub fn connect(&mut self, now: u64) -> Vec<Happened> {
        self.carrier.connect(now)
    }

    pub fn the_computer_woke(&mut self, now: u64) -> Vec<Happened> {
        self.carrier.the_computer_woke(now)
    }

    pub fn the_network_changed(&mut self, now: u64) -> Vec<Happened> {
        self.carrier.the_network_changed(now)
    }

    pub fn turn(&mut self, ready: &Ready, now: u64) -> Vec<Happened> {
        let is_ready = self
            .carrier
            .descriptor()
            .is_some_and(|end| ready.reads(&end) || ready.writes(&end));
        if is_ready || self.carrier.wakes_at().is_some_and(|moment| now >= moment) {
            self.carrier.turn(now)
        } else {
            Vec::new()
        }
    }

    pub fn is_connected(&mut self) {
        self.stage = Stage::Unproven;
        self.pace = Pace::of_a_new_connection();
        self.unsent.clear();
        self.pings.clear();
    }

    pub fn is_cut(&mut self, cut: &Cut) {
        self.stage = Stage::NotConnected;
        self.unsent.clear();
        self.pings.clear();
        self.standing = standing_after(cut);
    }

    pub fn signs(&mut self, signed: Aside<Signed>) {
        self.stage = Stage::Signing(signed);
    }

    pub fn proof(&mut self) -> Proof {
        let Stage::Signing(aside) = &self.stage else {
            return Proof::NotAsked;
        };
        let proof = match aside.standing() {
            Standing::Working => return Proof::NotAsked,
            Standing::Done(Ok(signature)) => Proof::Signed(signature),
            Standing::Done(Err(_)) | Standing::Lost => Proof::NotMade,
        };
        self.stage = Stage::Unproven;
        proof
    }

    pub fn answer(&mut self, answer: Vec<u8>) {
        self.unsent.push_back(answer);
    }

    pub fn is_taken(&mut self) {
        self.stage = Stage::HearingStatements;
        self.standing = StandingOfARelay::Connected;
    }

    pub fn has_given_every_statement(&mut self) {
        if matches!(self.stage, Stage::HearingStatements) {
            self.stage = Stage::Member;
        }
    }

    pub fn is_proven(&self) -> bool {
        matches!(self.stage, Stage::HearingStatements | Stage::Member)
    }

    pub fn carries_channels(&self) -> bool {
        matches!(self.stage, Stage::Member)
    }

    pub fn put(&mut self, frame: &Envelope) {
        self.unsent.push_back(frame.to_bytes());
    }

    fn send_the_statements(&mut self, statements: &[Statement]) {
        for pack in packed(statements, MOST_BYTES_OF_AN_ENVELOPE - BYTES_OF_THE_KIND) {
            self.put(&Envelope::Statements(pack));
        }
    }

    pub fn give(&mut self, statements: &[Statement]) {
        self.send_the_statements(statements);
        let removals = removals_in(statements)
            .map(|(statement, _)| statement.identity())
            .collect::<Vec<_>>();
        if !removals.is_empty() {
            self.pings_made += 1;
            let content = self.pings_made.to_be_bytes().to_vec();
            self.put(&Envelope::Ping(content.clone()));
            self.pings.push(Ping { content, removals });
        }
    }

    pub fn bring_the_record(&mut self, statements: &[Statement]) {
        self.send_the_statements(statements);
        self.unsent.push_back(every_statement_was_given());
    }

    pub fn has_stored(&mut self, content: &[u8]) -> Vec<StatementId> {
        self.pings
            .extract_if(.., |ping| ping.content == content)
            .flat_map(|ping| ping.removals)
            .collect()
    }

    pub fn allowance(&mut self, frames: FramesOnTheWay, now: u64) -> Option<Allowance> {
        self.pace.allowance(frames, now)
    }

    pub fn flush(&mut self, now: u64) {
        while !self.unsent.is_empty() && self.allowance(NOTHING_ON_THE_WAY, now).is_some() {
            let Some(frame) = self.unsent.pop_front() else {
                return;
            };
            match self.carrier.send(frame.clone()) {
                Ok(()) => self.pace.sent(now),
                Err(NotSent::NoRoom) => {
                    self.unsent.push_front(frame);
                    return;
                }
                Err(NotSent::NotConnected) => {
                    self.unsent.clear();
                    return;
                }
            }
        }
    }

    pub fn has_unsent(&self) -> bool {
        !self.unsent.is_empty()
    }

    pub fn has_sent_everything(&self) -> bool {
        self.unsent.is_empty() && !self.carrier.waits_for_room()
    }

    pub fn sends_again_at(&self, now: u64) -> Option<u64> {
        let next = self.pace.allows_the_next_at();
        (next > now).then_some(next)
    }

    pub fn is_wanted(&mut self) {
        self.ends_at = None;
    }

    pub fn is_wanted_no_more(&mut self, now: u64) {
        self.ends_at
            .get_or_insert(now.saturating_add(LONGEST_FAREWELL));
    }

    pub fn is_to_be_ended(&self, (has_channels, now): (bool, u64)) -> bool {
        self.ends_at
            .is_some_and(|until| now >= until || (!has_channels && self.unsent.is_empty()))
    }

    pub fn end(mut self) {
        self.carrier.disconnect();
    }
}
