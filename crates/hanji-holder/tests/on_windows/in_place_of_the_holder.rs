#![cfg(test)]

use std::fs;
use std::io::Read;
use std::path::Path;
use std::sync::mpsc::{Receiver, Sender, TryRecvError, channel};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use hanji_holder::serving::socket_for_viewers_in;
use hanji_protocol::closing::{Closing, Reason, SpokenByTheHolder};
use hanji_protocol::first::{BYTES_OF_THE_NUMBER_OF_A_HOLDER, FirstAnswer, HolderNumber};
use hanji_protocol::frame::message_at_the_start;
use hanji_protocol::holder::FromHolder;
use hanji_protocol::versions::{SPOKEN, Versions};
use hanji_system::{Caller, Endpoint, Interests, Listener, Received, User, Waiting};
use interprocess::ConnectWaitMode;
use interprocess::os::windows::named_pipe::{
    DuplexPipeStream, PipeListener, PipeListenerOptions, pipe_mode::Bytes,
};

const PAUSE: Duration = Duration::from_millis(1);
const LONGEST_WAIT: Duration = Duration::from_secs(60);
const BYTES_READ_AT_ONCE: usize = 4_096;
const VERSION_OF_AN_OLD_HOLDER: u16 = 2;

type Door = PipeListener<Bytes, Bytes>;

#[derive(Clone, Copy)]
pub enum Way {
    AnswersNothing,
    AnswersTheFirstMessageAlone,
    SpeaksAnOldVersionAlone,
}

pub struct InPlaceOfTheHolder {
    is_over: Sender<()>,
    serving: JoinHandle<usize>,
}

pub struct ListenerAtAnOldName {
    name: String,
    is_over: Sender<()>,
    serving: JoinHandle<Vec<Vec<u8>>>,
}

fn first_answer() -> FromHolder {
    FromHolder::FirstAnswer(FirstAnswer {
        agreed_version: SPOKEN.highest,
        number_of_the_holder: HolderNumber([7; BYTES_OF_THE_NUMBER_OF_A_HOLDER]),
        version_of_the_holder: env!("CARGO_PKG_VERSION").to_owned(),
    })
}

fn closing_of_an_old_holder() -> FromHolder {
    let versions = Versions {
        lowest: VERSION_OF_AN_OLD_HOLDER,
        highest: VERSION_OF_AN_OLD_HOLDER,
    };
    FromHolder::Closing(Closing {
        reason: Reason::VersionNotCommon(SpokenByTheHolder {
            versions,
            version_of_the_holder: "0.2.0".to_owned(),
        }),
        handled_messages: 0,
    })
}

fn answer_in(way: Way) -> Option<FromHolder> {
    match way {
        Way::AnswersNothing => None,
        Way::AnswersTheFirstMessageAlone => Some(first_answer()),
        Way::SpeaksAnOldVersionAlone => Some(closing_of_an_old_holder()),
    }
}

fn reads_the_first_message(caller: &mut Endpoint, waiting: &Waiting) {
    let mut came = Vec::new();
    let mut bytes = [0; BYTES_READ_AT_ONCE];
    while message_at_the_start(&came).unwrap().is_none() {
        let mut interests = Interests::default();
        interests.wait_to_read(caller);
        let ready = waiting.until_one_is_ready(&interests, Some(LONGEST_WAIT));
        assert!(ready.unwrap().reads(caller));
        match caller.receive(&mut bytes).unwrap() {
            Received::Bytes(count) => came.extend(&bytes[..count]),
            Received::NothingYet => {}
            Received::TheEnd => panic!("the caller left before its first message: {came:?}"),
        }
    }
}

fn says(caller: &mut Endpoint, (message, waiting): (&FromHolder, &Waiting)) {
    let bytes = message.to_bytes().unwrap();
    let mut rest = bytes.as_slice();
    while !rest.is_empty() {
        let mut interests = Interests::default();
        interests.wait_to_write(caller);
        let ready = waiting.until_one_is_ready(&interests, Some(LONGEST_WAIT));
        assert!(ready.unwrap().writes(caller));
        let count = caller.send(rest).unwrap();
        rest = &rest[count..];
    }
}

fn callers_served_at(listener: &Listener, way: Way, is_over: &Receiver<()>) -> usize {
    let waiting = Waiting::new().unwrap();
    let mut held = Vec::new();
    loop {
        let Caller::LetIn(mut caller) = listener.next_caller().unwrap() else {
            if is_over.try_recv() != Err(TryRecvError::Empty) {
                return held.len();
            }
            thread::sleep(PAUSE);
            continue;
        };
        if let Some(answer) = answer_in(way) {
            reads_the_first_message(&mut caller, &waiting);
            says(&mut caller, (&answer, &waiting));
        }
        held.push(caller);
    }
}

impl InPlaceOfTheHolder {
    pub fn of(folder: &Path, way: Way) -> Self {
        fs::create_dir_all(folder).unwrap();
        let place = socket_for_viewers_in(folder);
        let listener = Listener::open(place, User::of_this_program()).unwrap();
        let (over, is_over) = channel();
        let serving = thread::spawn(move || callers_served_at(&listener, way, &is_over));
        Self {
            is_over: over,
            serving,
        }
    }

    pub fn callers_it_took(self) -> usize {
        self.is_over.send(()).unwrap();
        self.serving.join().unwrap()
    }
}

fn door_at(name: &str) -> Door {
    let begun = Instant::now();
    loop {
        let made = PipeListenerOptions::new()
            .path(name)
            .create_duplex::<Bytes>();
        match made {
            Ok(door) => return door,
            Err(cause) => assert!(begun.elapsed() < LONGEST_WAIT, "{cause}"),
        }
        thread::sleep(PAUSE);
    }
}

fn bytes_of_each_caller_at(door: &Door, is_over: &Receiver<()>) -> Vec<Vec<u8>> {
    let mut sent = Vec::new();
    loop {
        let mut caller = door.accept().unwrap();
        if is_over.try_recv() != Err(TryRecvError::Empty) {
            return sent;
        }
        let mut bytes = Vec::new();
        caller.read_to_end(&mut bytes).unwrap_or_default();
        sent.push(bytes);
    }
}

impl ListenerAtAnOldName {
    pub fn listening_at(name: &str) -> Self {
        let door = door_at(name);
        let (over, is_over) = channel();
        let serving = thread::spawn(move || bytes_of_each_caller_at(&door, &is_over));
        Self {
            name: name.to_owned(),
            is_over: over,
            serving,
        }
    }

    pub fn bytes_of_each_caller(self) -> Vec<Vec<u8>> {
        self.is_over.send(()).unwrap();
        let last_caller = DuplexPipeStream::<Bytes>::connect_by_path_with_wait_mode(
            self.name.as_str(),
            ConnectWaitMode::Timeout(LONGEST_WAIT),
        )
        .unwrap();
        let sent = self.serving.join().unwrap();
        drop(last_caller);
        sent
    }
}
