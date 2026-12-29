#![cfg(test)]

use std::io::ErrorKind;
use std::net::{TcpListener, TcpStream};
use std::sync::mpsc::{Receiver, Sender, TryRecvError, channel};
use std::thread;
use std::time::Duration;

use hanji_channel::Envelope;
use hanji_trust::{
    BYTES_OF_A_CHALLENGE, Connection, ConnectionKind, GroupId, Keys, Signature, text_of_a_challenge,
};
use rustls::{ServerConfig, ServerConnection, StreamOwned};
use tungstenite::handshake::server::{Request, Response};
use tungstenite::protocol::CloseFrame;
use tungstenite::protocol::frame::coding::CloseCode;
use tungstenite::{Error, Message, WebSocket};

const PAUSE: Duration = Duration::from_millis(1);
const CHALLENGE: [u8; BYTES_OF_A_CHALLENGE] = [7; BYTES_OF_A_CHALLENGE];
const KIND_OF_A_CHALLENGE: [u8; 2] = [0, 6];
const KIND_OF_AN_ANSWER: [u8; 2] = [0, 7];
const IS_TAKEN: [u8; 3] = [0, 8, 1];
const REQUEST_FOR_A_ROOM: [u8; 2] = [0, 9];
const KIND_OF_AN_OPENED_ROOM: [u8; 2] = [0, 10];
const TICKET: [u8; 32] = [5; 32];
const PATH_OF_A_ROOM: &str = "/room";

pub const DIGITS_OF_THE_ROOM: &str = "0412";

type Socket = WebSocket<StreamOwned<ServerConnection, TcpStream>>;

enum Told {
    Say(Message),
    CloseWith(&'static str),
    TellThatAllIsSaid(Sender<()>),
}

struct Guest {
    is_in_the_room: bool,
    asked: String,
    tells: Sender<Told>,
    frames: Receiver<Vec<u8>>,
}

pub struct RelayOfATest {
    pub port: u16,
    pub is_away: bool,
    pub refuses_with: Option<&'static str>,
    pub count_of_the_guests: usize,
    pub count_of_the_rooms: usize,
    pub received: Vec<u8>,
    group: GroupId,
    guests: Receiver<Guest>,
    member: Option<Guest>,
    is_proven: bool,
    room: Option<Guest>,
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
            Ok(Told::Say(message)) => {
                if socket.send(message).is_err() {
                    return false;
                }
            }
            Ok(Told::CloseWith(words)) => close(socket, words),
            Ok(Told::TellThatAllIsSaid(is_said)) => is_said.send(()).unwrap_or_default(),
            Err(TryRecvError::Empty) => return true,
            Err(TryRecvError::Disconnected) => return false,
        }
    }
}

fn serve(mut socket: Socket, (told, frames): (&Receiver<Told>, &Sender<Vec<u8>>)) {
    while does_what_it_is_told(&mut socket, told) {
        match socket.read() {
            Ok(Message::Binary(frame)) => {
                if frames.send(frame.to_vec()).is_err() {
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

fn welcome(stream: TcpStream, (server, guests): (ServerConfig, &Sender<Guest>)) {
    let tls = ServerConnection::new(server.into()).unwrap();
    let mut is_in_the_room = false;
    let mut asked = String::new();
    let looks_at_the_request = |request: &Request, response: Response| {
        is_in_the_room = request.uri().path() == PATH_OF_A_ROOM;
        asked = format!("{} {:?}", request.uri(), request.headers());
        Ok(response)
    };
    let accepted = tungstenite::accept_hdr(StreamOwned::new(tls, stream), looks_at_the_request);
    let Ok(socket) = accepted else {
        return;
    };
    socket.get_ref().sock.set_read_timeout(Some(PAUSE)).unwrap();
    let (tells, told) = channel();
    let (heard, frames) = channel();
    let guest = Guest {
        is_in_the_room,
        asked,
        tells,
        frames,
    };
    if guests.send(guest).is_ok() {
        serve(socket, (&told, &heard));
    }
}

impl Guest {
    fn tell(&self, frame: Vec<u8>) {
        self.tells
            .send(Told::Say(Message::binary(frame)))
            .unwrap_or_default();
    }

    fn frames(&self) -> Vec<Vec<u8>> {
        self.frames.try_iter().collect()
    }

    fn has_left(&self) -> bool {
        matches!(self.frames.try_recv(), Err(TryRecvError::Disconnected))
    }

    fn waits_until_all_is_said(&self) {
        let (tells, is_said) = channel();
        self.tells
            .send(Told::TellThatAllIsSaid(tells))
            .unwrap_or_default();
        is_said.recv().unwrap_or_default();
    }
}

impl RelayOfATest {
    pub fn for_the_group(group: GroupId, server: ServerConfig) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let (comes, guests) = channel();
        thread::spawn(move || {
            for stream in listener.incoming() {
                let (server, comes) = (server.clone(), comes.clone());
                thread::spawn(move || welcome(stream.unwrap(), (server, &comes)));
            }
        });
        Self {
            port,
            is_away: false,
            refuses_with: None,
            count_of_the_guests: 0,
            count_of_the_rooms: 0,
            received: Vec::new(),
            group,
            guests,
            member: None,
            is_proven: false,
            room: None,
        }
    }

    pub fn cuts_everything(&mut self) {
        self.member = None;
        self.room = None;
    }

    fn welcome(&mut self, guest: Guest) {
        self.count_of_the_guests += 1;
        self.received.extend(guest.asked.as_bytes());
        if self.is_away {
            return;
        }
        if guest.is_in_the_room {
            self.count_of_the_rooms += 1;
            self.room = Some(guest);
            return;
        }
        if let Some(words) = self.refuses_with {
            guest.tells.send(Told::CloseWith(words)).unwrap_or_default();
        } else {
            guest.tell([KIND_OF_A_CHALLENGE.as_slice(), &CHALLENGE].concat());
        }
        self.is_proven = false;
        self.member = Some(guest);
    }

    fn checks_the_proof(&self, frame: &[u8]) {
        let content = frame.strip_prefix(&KIND_OF_AN_ANSWER).unwrap();
        let (keys, signature) = Keys::at_the_start(content).unwrap();
        let connection = Connection {
            group: self.group,
            device: keys.identity(),
            kind: ConnectionKind::Viewer,
        };
        let text = text_of_a_challenge(&CHALLENGE, &connection);
        let signature = Signature::from_bytes(signature.try_into().unwrap());
        assert!(keys.device().signed(&text, &signature));
    }

    pub fn advance(&mut self) -> Vec<Envelope> {
        let mut came = Vec::new();
        while let Ok(guest) = self.guests.try_recv() {
            came.extend(self.came_from_the_member());
            self.welcome(guest);
        }
        came.extend(self.came_from_the_member());
        came
    }

    fn came_from_the_member(&mut self) -> Vec<Envelope> {
        let Some(member) = self.member.take() else {
            return Vec::new();
        };
        let mut came = Vec::new();
        for frame in member.frames() {
            self.received.extend(&frame);
            if frame == REQUEST_FOR_A_ROOM {
                let digits = DIGITS_OF_THE_ROOM.as_bytes();
                member.tell([KIND_OF_AN_OPENED_ROOM.as_slice(), digits, &TICKET].concat());
            } else if self.is_proven {
                came.push(Envelope::read(&frame).unwrap());
            } else {
                self.checks_the_proof(&frame);
                self.is_proven = true;
                member.tell(IS_TAKEN.to_vec());
                member.tell(Envelope::Statements(Vec::new()).to_bytes());
            }
        }
        self.member = Some(member);
        came
    }

    pub fn says(&self, envelope: &Envelope) {
        if let Some(member) = &self.member {
            member.tell(envelope.to_bytes());
        }
    }

    pub fn has_a_guest_in_the_room(&self) -> bool {
        self.room.is_some()
    }

    pub fn tells_that_the_other_end_entered(&self) {
        let words = Message::text("other end entered");
        let room = self.room.as_ref().unwrap();
        room.tells.send(Told::Say(words)).unwrap_or_default();
    }

    pub fn puts_into_the_room(&self, frame: Vec<u8>) {
        if let Some(room) = &self.room {
            room.tell(frame);
        }
    }

    pub fn came_from_the_room(&mut self) -> Vec<Vec<u8>> {
        let frames = self.room.as_ref().map_or_default(Guest::frames);
        self.received.extend(frames.concat());
        frames
    }

    pub const fn serves_the_group(&mut self, group: GroupId) {
        self.group = group;
    }

    pub fn closes_the_room(&mut self) {
        self.room = None;
    }

    pub fn closes_the_member_with(&self, words: &'static str) {
        let member = self.member.as_ref().unwrap();
        member
            .tells
            .send(Told::CloseWith(words))
            .unwrap_or_default();
    }

    pub fn cuts_the_member(&mut self) {
        self.member = None;
    }

    pub fn has_a_member(&self) -> bool {
        self.is_proven
            && self
                .member
                .as_ref()
                .is_some_and(|member| !member.has_left())
    }

    pub fn the_room_was_left(&self) -> bool {
        self.room.as_ref().is_some_and(Guest::has_left)
    }

    pub fn closes_the_room_with(&self, words: &'static str) {
        let room = self.room.as_ref().unwrap();
        room.tells.send(Told::CloseWith(words)).unwrap_or_default();
    }

    pub fn tells_that_the_other_end_left(&self) {
        self.closes_the_room_with("other end left");
    }

    fn every_guest(&self) -> impl Iterator<Item = &Guest> {
        self.member.iter().chain(&self.room)
    }

    pub fn pings_every_guest(&self) {
        for guest in self.every_guest() {
            let ping = Message::Ping(Vec::new().into());
            guest.tells.send(Told::Say(ping)).unwrap_or_default();
        }
    }

    pub fn waits_until_all_is_said(&self) {
        for guest in self.every_guest() {
            guest.waits_until_all_is_said();
        }
    }
}
