#![cfg(test)]

use std::fs;
use std::io::{ErrorKind, Read, Write};
use std::path::Path;
use std::process;
use std::sync::mpsc::{Receiver, Sender, TryRecvError, channel};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use hanji_holder::serving::socket_for_viewers_in;
use hanji_protocol::closing::{Closing, Reason, SpokenByTheHolder};
use hanji_protocol::first::{BYTES_OF_THE_NUMBER_OF_A_HOLDER, FirstAnswer, HolderNumber};
use hanji_protocol::frame::{BYTES_OF_THE_LENGTH, length_in};
use hanji_protocol::holder::FromHolder;
use hanji_protocol::versions::{SPOKEN, Versions};
use interprocess::os::windows::named_pipe::{
    DuplexPipeStream, PipeListener, PipeListenerOptions, pipe_mode::Bytes,
};

const PAUSE: Duration = Duration::from_millis(1);
const LONGEST_WAIT_FOR_THE_NAME: Duration = Duration::from_secs(60);
const VERSION_OF_AN_OLD_HOLDER: u16 = 2;

type Door = PipeListener<Bytes, Bytes>;
type Caller = DuplexPipeStream<Bytes>;

#[derive(Clone, Copy)]
pub enum Way {
    AnswersNothing,
    AnswersTheFirstMessageAlone,
    SpeaksAnOldVersionAlone,
    ReadsEachByte,
}

pub struct InPlaceOfTheHolder {
    is_over: Sender<()>,
    serving: JoinHandle<Vec<Vec<u8>>>,
}

pub fn name_of_a_pipe_for(test: &str) -> String {
    format!(r"\\.\pipe\hanji-test-{}-{test}", process::id())
}

fn door_at(name: &str) -> Door {
    let begun = Instant::now();
    loop {
        let made = PipeListenerOptions::new()
            .path(name)
            .create_duplex::<Bytes>();
        match made {
            Ok(door) => return door,
            Err(cause) => assert!(begun.elapsed() < LONGEST_WAIT_FOR_THE_NAME, "{cause}"),
        }
        thread::sleep(PAUSE);
    }
}

fn says(caller: &mut Caller, message: &FromHolder) {
    caller.write_all(&message.to_bytes().unwrap()).unwrap();
}

fn reads_the_first_message(caller: &mut Caller) {
    let mut length = [0; BYTES_OF_THE_LENGTH];
    caller.read_exact(&mut length).unwrap();
    let mut message = vec![0; length_in(length).unwrap()];
    caller.read_exact(&mut message).unwrap();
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

fn bytes_that_came_from(mut caller: Caller, way: Way) -> (Vec<u8>, Option<Caller>) {
    caller.set_nonblocking(false).unwrap();
    match way {
        Way::AnswersNothing => (Vec::new(), Some(caller)),
        Way::AnswersTheFirstMessageAlone => {
            reads_the_first_message(&mut caller);
            says(
                &mut caller,
                &FromHolder::FirstAnswer(FirstAnswer {
                    agreed_version: SPOKEN.highest,
                    number_of_the_holder: HolderNumber([7; BYTES_OF_THE_NUMBER_OF_A_HOLDER]),
                    version_of_the_holder: env!("CARGO_PKG_VERSION").to_owned(),
                }),
            );
            (Vec::new(), Some(caller))
        }
        Way::SpeaksAnOldVersionAlone => {
            reads_the_first_message(&mut caller);
            says(&mut caller, &closing_of_an_old_holder());
            (Vec::new(), Some(caller))
        }
        Way::ReadsEachByte => {
            let mut bytes = Vec::new();
            caller.read_to_end(&mut bytes).unwrap_or_default();
            (bytes, None)
        }
    }
}

fn serve(door: &Door, way: Way, is_over: &Receiver<()>) -> Vec<Vec<u8>> {
    let mut sent = Vec::new();
    let mut held = Vec::new();
    while is_over.try_recv() == Err(TryRecvError::Empty) {
        match door.accept() {
            Ok(caller) => {
                let (bytes, kept) = bytes_that_came_from(caller, way);
                sent.push(bytes);
                held.extend(kept);
            }
            Err(cause) => {
                assert_eq!(cause.kind(), ErrorKind::WouldBlock);
                thread::sleep(PAUSE);
            }
        }
    }
    sent
}

impl InPlaceOfTheHolder {
    pub fn listening_at(name: &str, way: Way) -> Self {
        let door = door_at(name);
        door.set_nonblocking(true).unwrap();
        let (over, is_over) = channel();
        let serving = thread::spawn(move || serve(&door, way, &is_over));
        Self {
            is_over: over,
            serving,
        }
    }

    pub fn of(folder: &Path, (test, way): (&str, Way)) -> Self {
        let name = name_of_a_pipe_for(test);
        let in_place = Self::listening_at(&name, way);
        fs::create_dir_all(folder).unwrap();
        let named = format!("{name}\n{}\n", process::id());
        fs::write(socket_for_viewers_in(folder), named).unwrap();
        in_place
    }

    pub fn bytes_of_each_caller(self) -> Vec<Vec<u8>> {
        self.is_over.send(()).unwrap();
        self.serving.join().unwrap()
    }
}
