#![cfg(test)]

use std::env::consts::EXE_SUFFIX;
use std::fs;
use std::io::{Read, Write};
use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::thread;

use hanji_trust::Keys;
use p256::ecdsa::SigningKey;
use p256::ecdsa::signature::Signer;

use crate::device::{public_part, signing_key};

const PROGRAM: &str = env!("CARGO_BIN_EXE_hanji-enclave-of-a-test");
const MAKE_A_KEY: u8 = 1;
const PUBLIC_KEY: u8 = 2;
const SIGN: u8 = 3;
const IS_THERE: u8 = 5;
const MOST_KEYS_OF_A_TEST: u8 = 20;

#[derive(Debug)]
pub struct EnclaveOfATest {
    pub program: PathBuf,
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

fn answer(stream: &mut TcpStream, keys_made: &mut u8) -> Vec<u8> {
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
            let signature: p256::ecdsa::Signature = key.sign(&field_in(stream));
            signature.to_bytes().to_vec()
        }
        IS_THERE => vec![1],
        other => panic!("the enclave of a test was asked for {other}"),
    }
}

impl EnclaveOfATest {
    pub fn in_folder(folder: &Path) -> Self {
        let program = folder.join(format!("enclave{EXE_SUFFIX}"));
        fs::copy(PROGRAM, &program).unwrap();
        let asked = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let port = asked.local_addr().unwrap().port();
        fs::write(program.with_extension("port"), port.to_string()).unwrap();
        thread::spawn(move || {
            let mut keys_made = 0;
            for stream in asked.incoming() {
                let mut stream = stream.unwrap();
                let answer = answer(&mut stream, &mut keys_made);
                stream.write_all(&answer).unwrap();
            }
        });
        Self { program }
    }

    pub fn ends_with(&self, status: &str) {
        fs::write(self.program.with_extension("status"), status).unwrap();
    }

    pub fn answers_no_more(&self) {
        fs::remove_file(self.program.with_extension("process")).unwrap();
        fs::write(self.program.with_extension("seconds"), "60").unwrap();
        self.ends_with("0");
    }

    pub fn was_asked(&self) -> bool {
        self.program.with_extension("process").exists()
    }

    pub fn answers_again(&self) {
        fs::remove_file(self.program.with_extension("status")).unwrap();
    }
}

pub fn approval_key_of(keys: &Keys) -> SigningKey {
    (1..=MOST_KEYS_OF_A_TEST)
        .map(|number| signing_key(number, 2))
        .find(|key| public_part(key) == *keys.approval())
        .unwrap()
}
