#![cfg(test)]

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;
use std::time::Duration;

use hanji_holder::carrier::{Carrier, Cut, Happened, Place, Relay};
use hanji_system::{Interests, Waiting};
use hanji_trust::{Connection, ConnectionKind, DeviceId, GroupId};
use rustls::{ClientConfig, ServerConnection, StreamOwned};
use tungstenite::protocol::CloseFrame;
use tungstenite::protocol::frame::coding::CloseCode;
use tungstenite::{Message, WebSocket};

use crate::certificates::{Certificates, certificates_for};

pub const HOLDER: Place = Place::Group(Connection {
    group: GroupId::from_bytes([0xab; 32]),
    device: DeviceId::from_bytes([0x0c; 32]),
    kind: ConnectionKind::Holder,
});
pub const START: u64 = 1_000_000;

const LONGEST_TEST_WAIT: Duration = Duration::from_secs(20);

pub type Guest = StreamOwned<ServerConnection, TcpStream>;
pub type Host = WebSocket<Guest>;

pub struct Driven {
    pub carrier: Carrier,
    pub now: u64,
}

pub fn relay_with(
    certificates: &Certificates,
    mut serve: impl FnMut(Guest) + Send + 'static,
) -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let server = certificates.server.clone();
    thread::spawn(move || {
        for stream in listener.incoming() {
            let tls = ServerConnection::new(server.clone().into()).unwrap();
            serve(StreamOwned::new(tls, stream.unwrap()));
        }
    });
    port
}

pub fn carrier_to(port: u16, trust: ClientConfig) -> Driven {
    carrier_at(HOLDER, port, trust)
}

pub fn carrier_at(place: Place, port: u16, trust: ClientConfig) -> Driven {
    let relay = Relay::at("localhost", port).unwrap();
    Driven {
        carrier: Carrier::at_rest(relay, place, trust),
        now: START,
    }
}

pub fn carrier_to_a_relay_that(serve: impl FnMut(Guest) + Send + 'static) -> Driven {
    let certificates = certificates_for("localhost");
    let port = relay_with(&certificates, serve);
    carrier_to(port, certificates.trust)
}

pub fn carrier_to_nobody() -> Driven {
    let port = TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    carrier_to(port, certificates_for("localhost").trust)
}

pub fn welcome(guest: Guest) -> Host {
    tungstenite::accept(guest).unwrap()
}

pub fn read_to_the_end(host: &mut Host) -> Vec<Message> {
    std::iter::from_fn(|| host.read().ok()).collect()
}

pub fn close_with(mut host: Host, words: &'static str) {
    let close = CloseFrame {
        code: CloseCode::Library(4000),
        reason: words.into(),
    };
    host.close(Some(close)).unwrap();
    read_to_the_end(&mut host);
}

pub fn answer_in_http(mut guest: Guest, answer: &str) {
    let mut request = [0; 4096];
    assert!(guest.read(&mut request).unwrap() > 0);
    guest.write_all(answer.as_bytes()).unwrap();
    guest.flush().unwrap();
    while guest.read(&mut request).is_ok_and(|length| length > 0) {}
}

impl Driven {
    fn wait_for_the_source(&self) {
        let source = self.carrier.source().expect("a source to wait on");
        let mut interests = Interests::default();
        interests.wait_to_read(&source);
        if self.carrier.waits_for_room() {
            interests.wait_to_write(&source);
        }
        let ready = Waiting::new()
            .unwrap()
            .until_one_is_ready(&interests, Some(LONGEST_TEST_WAIT))
            .unwrap();
        assert!(
            ready.reads(&source) || ready.writes(&source),
            "nothing came"
        );
    }

    pub fn next(&mut self) -> Vec<Happened> {
        loop {
            let happened = self.carrier.turn(self.now);
            if !happened.is_empty() {
                return happened;
            }
            if self.carrier.wakes_at().unwrap() > self.now {
                self.wait_for_the_source();
            }
        }
    }

    pub fn frames(&mut self, count: usize) -> Vec<Vec<u8>> {
        let mut frames = Vec::new();
        while frames.len() < count {
            for happened in self.next() {
                match happened {
                    Happened::Came(frame) => frames.push(frame),
                    Happened::AttemptBegan
                    | Happened::Connected
                    | Happened::Said(_)
                    | Happened::Cut { .. } => {
                        panic!("{happened:?} in place of a frame")
                    }
                }
            }
        }
        frames
    }

    pub fn is_connected_next(&mut self) {
        while !self.carrier.is_connected() {
            for happened in self.next() {
                assert!(
                    matches!(happened, Happened::AttemptBegan | Happened::Connected),
                    "{happened:?}"
                );
            }
        }
    }

    pub fn connect(&mut self) {
        let happened = self.carrier.connect(self.now);
        assert!(matches!(happened[..], [Happened::AttemptBegan]));
        self.is_connected_next();
    }

    pub fn cut(&mut self) -> (Cut, Option<u64>) {
        loop {
            for happened in self.next() {
                if let Happened::Cut {
                    why,
                    next_attempt_at,
                } = happened
                {
                    return (why, next_attempt_at);
                }
            }
        }
    }

    pub fn fails(&mut self) -> (Cut, u64) {
        let (why, next_attempt_at) = self.cut();
        (why, next_attempt_at.unwrap() - self.now)
    }

    pub fn wait_for_the_next_attempt(&mut self) {
        self.now = self.carrier.wakes_at().unwrap();
        let happened = self.carrier.turn(self.now);
        assert!(matches!(happened[..], [Happened::AttemptBegan]));
    }

    pub fn fail_until_the_wait_is_the_longest(&mut self) {
        self.carrier.connect(self.now);
        while self.fails().1 < 30_000 {
            self.wait_for_the_next_attempt();
        }
    }
}

pub fn for_a_moment() {
    thread::sleep(Duration::from_millis(50));
}
