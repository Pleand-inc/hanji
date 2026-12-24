#![cfg(test)]

use std::collections::BTreeMap;

use hanji_channel::{ChannelNumber, Envelope, Message};

const BYTES_BEFORE_THE_SEALED_CONTENT: usize = 17;
const PLACE_OF_THE_PROOF: usize = 0;
const PLACE_OF_THE_FIRST_FRAME: usize = 1;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Direction {
    Input,
    Output,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Change {
    OneBitIsChanged,
    TheLastByteIsLeftOut,
    ComesTwice,
    ComesAfterTheNextOne,
    IsLeftOut,
}

#[derive(Default)]
pub struct Tampering {
    pub of_the_next_frame: BTreeMap<Direction, Change>,
    pub of_the_first_frame_of_every_channel: Option<Direction>,
    count_of_the_frames: BTreeMap<(Direction, ChannelNumber), usize>,
    held_back: Option<Envelope>,
}

fn content_of(envelope: &mut Envelope) -> Option<&mut Vec<u8>> {
    if let Envelope::ToAMember(_, content) | Envelope::FromAMember(_, content) = envelope {
        Some(content)
    } else {
        None
    }
}

fn channel_of_the_frame(envelope: &mut Envelope) -> Option<ChannelNumber> {
    match Message::read(content_of(envelope)?) {
        Ok(Message::Frame(frame)) => Some(frame.number),
        Ok(_) | Err(_) => None,
    }
}

impl Tampering {
    pub fn pass(&mut self, direction: Direction, sent: Vec<Envelope>) -> Vec<Envelope> {
        sent.into_iter()
            .flat_map(|envelope| self.pass_one(direction, envelope))
            .collect()
    }

    fn pass_one(&mut self, direction: Direction, mut envelope: Envelope) -> Vec<Envelope> {
        let Some(change) = self.change_of(direction, &mut envelope) else {
            let held_back = self.held_back.take();
            return [envelope].into_iter().chain(held_back).collect();
        };
        let content = content_of(&mut envelope).unwrap();
        match change {
            Change::OneBitIsChanged => content[BYTES_BEFORE_THE_SEALED_CONTENT] ^= 1,
            Change::TheLastByteIsLeftOut => drop(content.pop()),
            Change::ComesTwice => return vec![envelope.clone(), envelope],
            Change::ComesAfterTheNextOne => {
                self.held_back = Some(envelope);
                return Vec::new();
            }
            Change::IsLeftOut => return Vec::new(),
        }
        vec![envelope]
    }

    fn change_of(&mut self, direction: Direction, envelope: &mut Envelope) -> Option<Change> {
        let channel = channel_of_the_frame(envelope)?;
        let count = self
            .count_of_the_frames
            .entry((direction, channel))
            .or_default();
        let place = *count;
        *count += 1;
        if place == PLACE_OF_THE_PROOF {
            return None;
        }
        let is_to_be_changed = place == PLACE_OF_THE_FIRST_FRAME
            && self.of_the_first_frame_of_every_channel == Some(direction);
        self.of_the_next_frame
            .remove(&direction)
            .or(is_to_be_changed.then_some(Change::OneBitIsChanged))
    }
}
