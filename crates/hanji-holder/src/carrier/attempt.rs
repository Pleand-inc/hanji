use std::io;
use std::net::{TcpStream, ToSocketAddrs};
use std::os::fd::{AsFd, BorrowedFd};
use std::time::{Duration, Instant};

use hanji_channel::MOST_BYTES_OF_AN_ENVELOPE;
use rustls::{ClientConfig, ClientConnection};
use tungstenite::client::client_with_config;
use tungstenite::protocol::WebSocketConfig;
use tungstenite::{HandshakeError, WebSocket};

use super::aside::{Aside, Standing};
use super::cut::Cut;
use super::line::Line;
use super::place::{Place, Relay};

pub const MILLISECONDS_OF_AN_ATTEMPT: u64 = 10_000;

const BYTES_READ_AT_ONCE: usize = 64 * 1024;
const MOST_BYTES_THAT_WAIT: usize = 1024 * 1024;

pub(super) type Socket = WebSocket<Line>;

#[derive(Clone, Debug)]
pub(super) struct Way {
    pub relay: Relay,
    pub place: Place,
    pub trust: ClientConfig,
}

fn stream_to(relay: &Relay, last: Instant) -> Result<TcpStream, Cut> {
    let addresses = relay
        .host_and_port()
        .to_socket_addrs()
        .map_err(Cut::NameNotFound)?
        .collect::<Vec<_>>();
    let count = u32::try_from(addresses.len()).unwrap_or(u32::MAX);
    let mut cut = Cut::NotAnswered;
    for (address, left_to_try) in addresses.iter().zip((1..=count).rev()) {
        let share = last.saturating_duration_since(Instant::now()) / left_to_try;
        if share.is_zero() {
            return Err(Cut::NotAnswered);
        }
        match TcpStream::connect_timeout(address, share) {
            Ok(stream) => return Ok(stream),
            Err(cause) if cause.kind() == io::ErrorKind::TimedOut => cut = Cut::NotAnswered,
            Err(cause) => cut = Cut::NotReached(cause),
        }
    }
    Err(cut)
}

fn bounds_of_a_socket() -> WebSocketConfig {
    WebSocketConfig::default()
        .read_buffer_size(BYTES_READ_AT_ONCE)
        .max_write_buffer_size(MOST_BYTES_THAT_WAIT)
        .max_message_size(Some(MOST_BYTES_OF_AN_ENVELOPE))
        .max_frame_size(Some(MOST_BYTES_OF_AN_ENVELOPE))
}

impl Way {
    fn line(&self, last: Instant) -> Result<Line, Cut> {
        let stream = stream_to(&self.relay, last)?;
        stream.set_nodelay(true).map_err(Cut::NotReached)?;
        let tls = ClientConnection::new(self.trust.clone().into(), self.relay.name())
            .map_err(Cut::NotVerified)?;
        let mut line = Line::over(stream, tls, last);
        line.shake_hands()?;
        Ok(line)
    }

    fn socket(&self, last: Instant) -> Result<Socket, Cut> {
        let line = self.line(last)?;
        let request = self
            .place
            .request_to(&self.relay)
            .map_err(Cut::of_the_upgrade)?;
        match client_with_config(request, line, Some(bounds_of_a_socket())) {
            Ok((mut socket, _)) => {
                socket.get_mut().waits_no_more().map_err(Cut::of_the_line)?;
                Ok(socket)
            }
            Err(HandshakeError::Interrupted(_)) => Err(Cut::NotAnswered),
            Err(HandshakeError::Failure(cause)) => Err(Cut::of_the_upgrade(cause)),
        }
    }
}

#[derive(Debug)]
pub(super) struct Attempt {
    outcome: Aside<Result<Socket, Cut>>,
    until: u64,
}

impl Attempt {
    pub(super) fn on(way: &Way, now: u64) -> io::Result<Self> {
        let way = way.clone();
        let last = Instant::now() + Duration::from_millis(MILLISECONDS_OF_AN_ATTEMPT);
        Ok(Self {
            outcome: Aside::begin("relay", move || way.socket(last))?,
            until: now.saturating_add(MILLISECONDS_OF_AN_ATTEMPT),
        })
    }

    pub(super) fn until(&self) -> u64 {
        self.until
    }

    pub(super) fn standing(&self) -> Standing<Result<Socket, Cut>> {
        self.outcome.standing()
    }
}

impl AsFd for Attempt {
    fn as_fd(&self) -> BorrowedFd<'_> {
        self.outcome.as_fd()
    }
}
