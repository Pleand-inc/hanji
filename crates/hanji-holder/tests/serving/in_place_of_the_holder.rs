#![cfg(test)]

use std::fs;
use std::io::{Read, Write};
use std::os::unix::net::{UnixListener, UnixStream};

use hanji_protocol::answer::{Answer, Outcome};
use hanji_protocol::closing::{Closing, Reason};
use hanji_protocol::first::{BYTES_OF_THE_NUMBER_OF_A_HOLDER, FirstAnswer, HolderNumber};
use hanji_protocol::frame::{BYTES_OF_THE_LENGTH, length_in};
use hanji_protocol::holder::FromHolder;
use hanji_protocol::purpose::Purpose;
use hanji_protocol::viewer::{FromViewer, SendText};

use crate::world::{PATIENCE, World, wait_until};

pub struct InPlaceOfTheHolder {
    door: UnixListener,
}

pub struct Line {
    stream: UnixStream,
}

impl InPlaceOfTheHolder {
    pub fn of(world: &World) -> Self {
        fs::create_dir_all(&world.plan.folder).unwrap();
        let door = UnixListener::bind(world.socket()).unwrap();
        door.set_nonblocking(true).unwrap();
        Self { door }
    }

    pub fn takes_a_connection(&self) -> Line {
        let mut taken = None;
        wait_until("a connection", || {
            taken = self.door.accept().ok();
            taken.is_some()
        });
        let (stream, _) = taken.unwrap();
        stream.set_nonblocking(false).unwrap();
        Line::over(stream)
    }

    pub fn has_a_further_connection(&self) -> bool {
        self.door.accept().is_ok()
    }
}

impl Line {
    pub fn over(stream: UnixStream) -> Self {
        stream.set_read_timeout(Some(PATIENCE)).unwrap();
        stream.set_write_timeout(Some(PATIENCE)).unwrap();
        Self { stream }
    }

    pub fn next_message_with_its_length(&mut self) -> Option<Vec<u8>> {
        let mut length = [0; BYTES_OF_THE_LENGTH];
        self.stream.read_exact(&mut length).ok()?;
        let mut message = vec![0; length_in(length).unwrap()];
        self.stream.read_exact(&mut message).unwrap();
        Some([length.as_slice(), &message].concat())
    }

    pub fn writes(&mut self, bytes: &[u8]) {
        self.stream.write_all(bytes).unwrap();
    }

    pub fn passes_a_message_to(&mut self, other: &mut Self) -> Vec<u8> {
        let message = self.next_message_with_its_length().unwrap();
        other.writes(&message);
        message
    }

    fn says(&mut self, message: &FromHolder) {
        self.writes(&message.to_bytes().unwrap());
    }

    pub fn answers_the_first_message(&mut self) {
        self.next_message_with_its_length().unwrap();
        self.says(&FromHolder::FirstAnswer(FirstAnswer {
            agreed_version: 5,
            number_of_the_holder: HolderNumber([7; BYTES_OF_THE_NUMBER_OF_A_HOLDER]),
            version_of_the_holder: "0.5.0".to_owned(),
        }));
    }

    pub fn reads_a_text(&mut self) -> SendText {
        let message = self.next_message_with_its_length().unwrap();
        let read = FromViewer::read(&message[BYTES_OF_THE_LENGTH..], Purpose::Report).unwrap();
        let FromViewer::SendText(text) = read else {
            panic!("no text was sent: {read:?}");
        };
        text
    }

    pub fn accepts(&mut self, text: &SendText) {
        self.says(&FromHolder::Answer(Answer {
            request: text.request,
            outcome: Outcome::Accepted,
        }));
    }

    pub fn closes_with(mut self, reason: Reason, handled_messages: u64) {
        self.says(&FromHolder::Closing(Closing {
            reason,
            handled_messages,
        }));
    }
}
