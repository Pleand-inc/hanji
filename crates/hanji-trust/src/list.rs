use crate::act::{Act, Opening, SignedAct, Widening, bytes_of_a_signed_act};
use crate::bytes::{counted_at_the_start, with_its_length};
use crate::keys::{DeviceId, SigningKey};
use crate::statement::{ActNumber, BYTES_OF_A_NUMBER};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, Default)]
pub struct List {
    opened: Option<Opening>,
    let_in: BTreeMap<DeviceId, SignedAct>,
    ended: BTreeSet<ActNumber>,
}

impl List {
    #[must_use]
    pub fn read(bytes: &[u8], approval_key: &SigningKey) -> Self {
        let mut openings = Vec::new();
        let mut signed = Vec::new();
        let mut list = Self::default();
        let mut rest = bytes;
        while let Ok((entry, after)) = counted_at_the_start(rest) {
            if let Ok(number) = <[u8; BYTES_OF_A_NUMBER]>::try_from(entry) {
                list.ended.insert(ActNumber::from_bytes(number));
            } else if let Ok(opening) = Opening::read(entry) {
                openings.push(opening);
            } else if let Ok(Act::Widen(act)) = Act::read(entry) {
                signed.push(act);
            }
            rest = after;
        }
        for opening in openings {
            if !list.ended.contains(&opening.number) && opening.is_signed_by(approval_key) {
                list.open(opening);
            }
        }
        for act in signed {
            if !list.ended.contains(&act.number) && act.is_signed_by(approval_key) {
                list.add(act);
            }
        }
        list
    }

    #[must_use]
    pub fn to_bytes(&self) -> Vec<u8> {
        self.ended
            .iter()
            .map(|number| number.bytes().to_vec())
            .chain(self.opened.iter().map(Opening::to_bytes))
            .chain(self.let_in.values().map(bytes_of_a_signed_act))
            .filter_map(|entry| with_its_length(&entry).ok())
            .flatten()
            .collect()
    }

    #[must_use]
    pub const fn is_open_to_others(&self) -> bool {
        self.opened.is_some()
    }

    #[must_use]
    pub fn holds(&self, device: DeviceId) -> bool {
        self.let_in.contains_key(&device)
    }

    #[must_use]
    pub fn devices(&self) -> Vec<DeviceId> {
        self.let_in.keys().copied().collect()
    }

    pub(crate) fn add(&mut self, act: SignedAct) {
        match act.widening {
            Widening::Join(_) => {}
            Widening::LetIn(device) => {
                let before = self.let_in.insert(device, act);
                self.ended.extend(before.map(|act| act.number));
            }
            Widening::TurnOn | Widening::JoinAndTurnOn(_) => {
                if let Some(opening) = Opening::by_the_act(&act) {
                    self.open(opening);
                }
            }
        }
    }

    fn open(&mut self, opening: Opening) {
        let before = self.opened.replace(opening);
        self.ended.extend(before.map(|opening| opening.number));
    }

    pub(crate) fn take_off(&mut self, device: DeviceId) {
        let before = self.let_in.remove(&device);
        self.ended.extend(before.map(|act| act.number));
    }

    pub(crate) fn turn_off(&mut self) {
        let before = self.opened.take();
        self.ended.extend(before.map(|opening| opening.number));
    }
}
