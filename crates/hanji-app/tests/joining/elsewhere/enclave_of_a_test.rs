#![cfg(test)]

use std::env::consts::EXE_SUFFIX;
use std::fs;
use std::io::{Read, Write};
use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread;
use std::time::Duration;

use hanji_trust::{Card, Keys};
use p256::ecdsa::SigningKey;
use p256::ecdsa::signature::Signer;

use super::device::{Person, public_part, signing_key};

const PROGRAM: &str = env!("CARGO_BIN_EXE_hanji-enclave-of-the-tests-of-the-app");
const MAKE_A_KEY: u8 = 1;
const PUBLIC_KEY: u8 = 2;
const SIGN: u8 = 3;
const SIGN_AFTER_ASKING: u8 = 4;
const IS_THERE: u8 = 5;
const KIND_OF_AN_APPROVAL_KEY: u8 = 2;
const MOST_KEYS_OF_A_TEST: u8 = 20;
const NOT_RESTORED: &str = "13";
const NOBODY_CONFIRMED: &str = "14";
const PAUSE: Duration = Duration::from_millis(1);

#[derive(Debug)]
pub struct EnclaveOfATest {
    pub program: PathBuf,
    questions: Receiver<String>,
}

fn read_exactly(stream: &mut TcpStream, count: usize) -> Vec<u8> {
    let mut bytes = vec![0; count];
    stream.read_exact(&mut bytes).unwrap();
    bytes
}

fn field_in(stream: &mut TcpStream) -> Vec<u8> {
    let length = read_exactly(stream, 4).try_into().unwrap();
    read_exactly(stream, u32::from_be_bytes(length).try_into().unwrap())
}

fn key_wrapped_in(wrapped: &[u8]) -> SigningKey {
    signing_key(wrapped[1], wrapped[0])
}

fn signature_of(key: &SigningKey, message: &[u8]) -> Vec<u8> {
    let signature: p256::ecdsa::Signature = key.sign(message);
    signature.to_bytes().to_vec()
}

struct Asked {
    questions: Sender<String>,
    nobody_answers_yet: PathBuf,
}

fn answer(stream: &mut TcpStream, (keys_made, asked): (&mut u8, &Asked)) -> Vec<u8> {
    match read_exactly(stream, 1)[0] {
        MAKE_A_KEY => {
            *keys_made += 1;
            [field_in(stream), vec![*keys_made]].concat()
        }
        PUBLIC_KEY => {
            let key = key_wrapped_in(&field_in(stream));
            public_part(&key).bytes().to_vec()
        }
        SIGN => {
            let key = key_wrapped_in(&field_in(stream));
            signature_of(&key, &field_in(stream))
        }
        SIGN_AFTER_ASKING => {
            let key = key_wrapped_in(&field_in(stream));
            let question = String::from_utf8(field_in(stream)).unwrap();
            asked.questions.send(question).unwrap_or_default();
            while asked.nobody_answers_yet.exists() {
                thread::sleep(PAUSE);
            }
            signature_of(&key, &field_in(stream))
        }
        IS_THERE => vec![1],
        other => panic!("the enclave of a test was asked for {other}"),
    }
}

impl EnclaveOfATest {
    pub fn in_folder(folder: &Path) -> Self {
        let program = folder.join(format!("e{EXE_SUFFIX}"));
        fs::copy(PROGRAM, &program).unwrap();
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let port = listener.local_addr().unwrap().port();
        fs::write(program.with_extension("port"), port.to_string()).unwrap();
        let (asked, questions) = channel();
        let asked = Asked {
            questions: asked,
            nobody_answers_yet: file_while_nobody_answers(&program),
        };
        thread::spawn(move || {
            let mut keys_made = 0;
            for stream in listener.incoming() {
                let mut stream = stream.unwrap();
                let answer = answer(&mut stream, (&mut keys_made, &asked));
                stream.write_all(&answer).unwrap();
            }
        });
        Self { program, questions }
    }

    pub fn questions(&self) -> Vec<String> {
        self.questions.try_iter().collect()
    }

    pub fn nobody_confirms(&self) {
        fs::write(self.program.with_extension("status"), NOBODY_CONFIRMED).unwrap();
    }

    pub fn holds_the_keys_no_more(&self) {
        fs::write(self.program.with_extension("status"), NOT_RESTORED).unwrap();
    }

    pub fn the_person_confirms_again(&self) {
        fs::remove_file(self.program.with_extension("status")).unwrap();
    }

    pub fn nobody_answers_yet(&self) {
        fs::write(file_while_nobody_answers(&self.program), "").unwrap();
    }

    pub fn the_person_answers(&self) {
        fs::remove_file(file_while_nobody_answers(&self.program)).unwrap();
    }
}

fn file_while_nobody_answers(program: &Path) -> PathBuf {
    program.with_extension("waits")
}

pub fn person_with(keys: Keys, name: &str) -> Person {
    let approval = (1..=MOST_KEYS_OF_A_TEST)
        .map(|number| signing_key(number, KIND_OF_AN_APPROVAL_KEY))
        .find(|key| public_part(key) == *keys.approval())
        .unwrap();
    Person {
        card: Card::new(keys, name.to_owned()).unwrap(),
        approval,
    }
}
