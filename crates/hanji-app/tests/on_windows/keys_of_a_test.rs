#![cfg(test)]

use std::fs;
use std::io::{Read, Write};
use std::net::{Ipv4Addr, TcpListener};
use std::path::Path;
use std::sync::mpsc::{Receiver, channel};
use std::thread;
use std::time::Duration;

use hanji_enclave::answering::answer;
use hanji_enclave::request::Request;

use crate::computer_of_a_person::Computer;

const PROGRAM: &str = env!("CARGO_BIN_EXE_hanji-enclave-of-the-tests-of-the-app");

const TIME_THAT_A_PERSON_TAKES: Duration = Duration::from_millis(500);

pub struct KeysOfATest {
    questions: Receiver<u32>,
}

impl KeysOfATest {
    pub fn in_place_of((program, number): (&Path, u8)) -> Self {
        fs::copy(PROGRAM, program).unwrap();
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let port = listener.local_addr().unwrap().port();
        fs::write(program.with_extension("port"), port.to_string()).unwrap();
        let (tell, questions) = channel();
        thread::spawn(move || {
            let mut computer = Computer::of_a_person_who_confirms();
            computer.secret_of_the_person = number;
            for stream in listener.incoming() {
                let mut stream = stream.unwrap();
                let mut request = Vec::new();
                stream.read_to_end(&mut request).unwrap();
                let asked = computer.questions;
                let answer = answer(&mut computer, &Request::read(&request).unwrap()).unwrap();
                if computer.questions > asked {
                    thread::sleep(TIME_THAT_A_PERSON_TAKES);
                }
                tell.send(computer.questions).unwrap_or_default();
                stream.write_all(&answer).unwrap();
            }
        });
        Self { questions }
    }

    pub fn count_of_the_questions(&self) -> u32 {
        self.questions.try_iter().last().unwrap_or_default()
    }
}
