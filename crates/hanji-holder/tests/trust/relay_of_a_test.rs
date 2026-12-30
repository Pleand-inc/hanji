#![cfg(test)]

use std::io::ErrorKind;
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, TryRecvError, channel};
use std::thread;
use std::time::{Duration, Instant};

use hanji_channel::{ChannelNumber, Envelope, Message as Carried};
use hanji_trust::{
    BYTES_OF_A_CHALLENGE, Connection, ConnectionKind, DeviceId, GroupId, Keys, Signature,
    Statement, bytes_of_statements, statements_in, text_of_a_challenge,
};
use rustls::{ServerConfig, ServerConnection, StreamOwned};
use tungstenite::handshake::server::{Request, Response};
use tungstenite::http::HeaderValue;
use tungstenite::http::header::DATE;
use tungstenite::protocol::CloseFrame;
use tungstenite::protocol::frame::coding::CloseCode;
use tungstenite::{Error, Message, WebSocket};

use crate::certificates::Certificates;
use crate::world::PATIENCE;

const PAUSE: Duration = Duration::from_millis(5);
const CHALLENGE: [u8; BYTES_OF_A_CHALLENGE] = [7; BYTES_OF_A_CHALLENGE];
const KIND_OF_A_CHALLENGE: [u8; 2] = [0, 6];
const KIND_OF_AN_ANSWER: [u8; 2] = [0, 7];
const IS_TAKEN: [u8; 3] = [0, 8, 1];
const BRING_THE_STATEMENTS: [u8; 3] = [0, 8, 0];

type Socket = WebSocket<StreamOwned<ServerConnection, TcpStream>>;

enum Told {
    Frame(Vec<u8>),
    CloseWith(&'static str),
}

pub struct RelayOfATest {
    pub port: u16,
    pub authority: PathBuf,
    guests: Receiver<Guest>,
}

pub struct Guest {
    tells: Sender<Told>,
    frames: Receiver<Vec<u8>>,
    kept: Vec<Envelope>,
    copies: Sender<Vec<u8>>,
    copied: Receiver<Vec<u8>>,
}

fn close(socket: &mut Socket, words: &'static str) {
    let frame = CloseFrame {
        code: CloseCode::Library(4000),
        reason: words.into(),
    };
    socket.close(Some(frame)).unwrap_or_default();
    socket.flush().unwrap_or_default();
}

fn does_what_it_is_told(socket: &mut Socket, told: &Receiver<Told>) -> bool {
    loop {
        match told.try_recv() {
            Ok(Told::Frame(frame)) => {
                if socket.send(Message::binary(frame)).is_err() {
                    return false;
                }
            }
            Ok(Told::CloseWith(words)) => close(socket, words),
            Err(TryRecvError::Empty) => return true,
            Err(TryRecvError::Disconnected) => return false,
        }
    }
}

#[derive(Clone)]
struct Served {
    server: ServerConfig,
    time: Option<HeaderValue>,
}

struct Hearing {
    frames: Sender<Vec<u8>>,
    copies: Sender<Vec<u8>>,
}

fn serve(mut socket: Socket, (told, hearing): (&Receiver<Told>, &Hearing)) {
    while does_what_it_is_told(&mut socket, told) {
        match socket.read() {
            Ok(Message::Binary(frame)) => {
                hearing.copies.send(frame.to_vec()).unwrap_or_default();
                if hearing.frames.send(frame.to_vec()).is_err() {
                    return;
                }
            }
            Ok(_) => {}
            Err(Error::Io(cause))
                if [ErrorKind::WouldBlock, ErrorKind::TimedOut].contains(&cause.kind()) => {}
            Err(_) => return,
        }
    }
}

fn socket_over(
    stream: StreamOwned<ServerConnection, TcpStream>,
    time: Option<HeaderValue>,
) -> Option<Socket> {
    let answers = |_: &Request, mut response: Response| {
        response.headers_mut().extend(time.map(|time| (DATE, time)));
        Ok(response)
    };
    tungstenite::accept_hdr(stream, answers).ok()
}

fn welcome(stream: TcpStream, (served, guests): (Served, &Sender<Guest>)) {
    let tls = ServerConnection::new(served.server.into()).unwrap();
    let Some(socket) = socket_over(StreamOwned::new(tls, stream), served.time) else {
        return;
    };
    socket.get_ref().sock.set_read_timeout(Some(PAUSE)).unwrap();
    let (tells, told) = channel();
    let (heard, frames) = channel();
    let (gives, taken) = channel();
    let hearing = Hearing {
        frames: heard,
        copies: gives.clone(),
    };
    let guest = Guest {
        tells,
        frames,
        kept: Vec::new(),
        copies: gives,
        copied: taken,
    };
    if guests.send(guest).is_ok() {
        serve(socket, (&told, &hearing));
    }
}

impl RelayOfATest {
    pub fn with(certificates: Certificates) -> Self {
        Self::that_names_the_time(certificates, None)
    }

    pub fn that_names_the_time(certificates: Certificates, time: Option<HeaderValue>) -> Self {
        let Certificates { server, authority } = certificates;
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let (comes, guests) = channel();
        let served = Served { server, time };
        thread::spawn(move || {
            for stream in listener.incoming() {
                let (served, comes) = (served.clone(), comes.clone());
                thread::spawn(move || welcome(stream.unwrap(), (served, &comes)));
            }
        });
        Self {
            port,
            authority,
            guests,
        }
    }

    pub fn next_guest(&self) -> Guest {
        self.guests.recv_timeout(PATIENCE).unwrap()
    }

    pub fn has_no_guest_within(&self, time: Duration) -> bool {
        self.guests.recv_timeout(time).is_err()
    }

    pub fn takes(&self, group: GroupId, device: DeviceId) -> Guest {
        let guest = self.next_guest();
        guest.proves_itself(group, device);
        guest.is_taken_with(&[]);
        guest
    }
}

impl Guest {
    fn tell(&self, frame: Vec<u8>) {
        self.copies.send(frame.clone()).unwrap_or_default();
        self.tells.send(Told::Frame(frame)).unwrap_or_default();
    }

    pub fn copy_of_everything(&self) -> Vec<Vec<u8>> {
        self.copied.try_iter().collect()
    }

    pub fn says(&self, envelope: &Envelope) {
        self.tell(envelope.to_bytes());
    }

    fn next_frame(&self) -> Vec<u8> {
        self.frames.recv_timeout(PATIENCE).unwrap()
    }

    pub fn is_asked_for_a_proof(&self) {
        self.tell([KIND_OF_A_CHALLENGE.as_slice(), &CHALLENGE].concat());
    }

    pub fn proves_itself(&self, group: GroupId, device: DeviceId) {
        self.is_asked_for_a_proof();
        let answer = self.next_frame();
        let content = answer.strip_prefix(&KIND_OF_AN_ANSWER).unwrap();
        let (keys, signature) = Keys::at_the_start(content).unwrap();
        let connection = Connection {
            group,
            device,
            kind: ConnectionKind::Holder,
        };
        let text = text_of_a_challenge(&CHALLENGE, &connection);
        let signature = Signature::from_bytes(signature.try_into().unwrap());
        assert_eq!(keys.identity(), device);
        assert!(keys.device().signed(&text, &signature));
    }

    pub fn asks_for_the_statements(&self) {
        self.tell(BRING_THE_STATEMENTS.to_vec());
    }

    pub fn is_taken_with(&self, statements: &[Statement]) {
        self.tell(IS_TAKEN.to_vec());
        if !statements.is_empty() {
            self.gives(statements);
        }
        self.says(&Envelope::Statements(Vec::new()));
    }

    pub fn gives(&self, statements: &[Statement]) {
        self.says(&Envelope::Statements(bytes_of_statements(statements)));
    }

    pub fn closes_with(&self, words: &'static str) {
        self.tells.send(Told::CloseWith(words)).unwrap_or_default();
    }

    fn next_envelope(&mut self, within: Duration) -> Result<Envelope, RecvTimeoutError> {
        if self.kept.is_empty() {
            let frame = self.frames.recv_timeout(within)?;
            Ok(Envelope::read(&frame).unwrap())
        } else {
            Ok(self.kept.remove(0))
        }
    }

    pub fn statements_until(&mut self, is_the_last: impl Fn(&Statement) -> bool) -> Vec<Statement> {
        let mut statements = Vec::new();
        let mut others = Vec::new();
        while !statements.iter().any(&is_the_last) {
            match self.next_envelope(PATIENCE).unwrap() {
                Envelope::Statements(content) => statements.extend(statements_in(&content)),
                other @ (Envelope::ToAMember(..)
                | Envelope::FromAMember(..)
                | Envelope::NotConnected(_)
                | Envelope::Ping(_)) => others.push(other),
            }
        }
        self.kept.splice(0..0, others);
        statements
    }

    pub fn brought_everything(&mut self) -> Vec<Statement> {
        let mut statements = Vec::new();
        loop {
            match self.next_envelope(PATIENCE).unwrap() {
                Envelope::Statements(content) if content.is_empty() => return statements,
                Envelope::Statements(content) => statements.extend(statements_in(&content)),
                other @ (Envelope::ToAMember(..)
                | Envelope::FromAMember(..)
                | Envelope::NotConnected(_)
                | Envelope::Ping(_)) => panic!("{other:?} came before every statement"),
            }
        }
    }

    pub fn statements_until_it_is_gone(&mut self) -> Vec<Statement> {
        let mut statements = Vec::new();
        loop {
            match self.next_envelope(PATIENCE) {
                Ok(Envelope::Statements(content)) => statements.extend(statements_in(&content)),
                Ok(Envelope::Ping(content)) => self.says(&Envelope::Ping(content)),
                Ok(_) => {}
                Err(RecvTimeoutError::Disconnected) => return statements,
                Err(RecvTimeoutError::Timeout) => panic!("the holder stayed"),
            }
        }
    }

    pub fn answers_the_next_ping(&mut self) {
        loop {
            if let Envelope::Ping(content) = self.next_envelope(PATIENCE).unwrap() {
                self.says(&Envelope::Ping(content));
                return;
            }
        }
    }

    pub fn content_to(&mut self, device: DeviceId, within: Duration) -> Option<Vec<u8>> {
        self.next_content(within, |to, _| to == device)
    }

    pub fn message_in(
        &mut self,
        (device, channel): (DeviceId, ChannelNumber),
        within: Duration,
    ) -> Option<Carried> {
        let content = self.next_content(within, |to, content| {
            to == device && Carried::read(content).unwrap().number() == channel
        })?;
        Some(Carried::read(&content).unwrap())
    }

    fn next_content(
        &mut self,
        within: Duration,
        is_it: impl Fn(DeviceId, &[u8]) -> bool,
    ) -> Option<Vec<u8>> {
        let until = Instant::now() + within;
        let mut others = Vec::new();
        let content = loop {
            let left = until.saturating_duration_since(Instant::now());
            match self.next_envelope(left) {
                Ok(Envelope::ToAMember(to, content)) if is_it(to, &content) => {
                    break Some(content);
                }
                Ok(other) => others.push(other),
                Err(_) => break None,
            }
        };
        self.kept.splice(0..0, others);
        content
    }

    pub fn is_gone(&mut self) -> bool {
        let until = Instant::now() + PATIENCE;
        while Instant::now() < until {
            match self.frames.recv_timeout(PAUSE) {
                Ok(_) | Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => return true,
            }
        }
        false
    }
}
