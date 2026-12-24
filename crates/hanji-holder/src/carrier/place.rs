use hanji_trust::{Connection, ConnectionKind};
use rustls::pki_types::{InvalidDnsNameError, ServerName};
use tungstenite::client::IntoClientRequest;
use tungstenite::handshake::client::Request;

pub const HEADER_OF_A_REFUSAL: &str = "hanji-refusal";

const HEADER_OF_THE_GROUP: &str = "hanji-group";
const HEADER_OF_THE_DEVICE: &str = "hanji-device";
const HEADER_OF_THE_KIND: &str = "hanji-connection";
const HEADER_OF_THE_ROOM: &str = "hanji-room";
const HEADER_OF_THE_TICKET: &str = "hanji-ticket";

pub(super) const BYTES_OF_A_TICKET: usize = 32;

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Relay {
    name: ServerName<'static>,
    host: String,
    port: u16,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Room {
    pub digits: String,
    pub ticket: Option<[u8; BYTES_OF_A_TICKET]>,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Place {
    Group(Connection),
    Room(Room),
}

impl Relay {
    pub fn at(host: &str, port: u16) -> Result<Self, InvalidDnsNameError> {
        Ok(Self {
            name: ServerName::try_from(host.to_owned())?,
            host: host.to_owned(),
            port,
        })
    }

    pub(super) fn name(&self) -> ServerName<'static> {
        self.name.clone()
    }

    pub(super) fn host_and_port(&self) -> (&str, u16) {
        (&self.host, self.port)
    }
}

fn in_hexadecimal(bytes: &[u8]) -> String {
    bytes
        .iter()
        .flat_map(|byte| [byte >> 4, byte & 0xF])
        .filter_map(|digit| char::from_digit(digit.into(), 16))
        .collect()
}

impl Place {
    const fn path(&self) -> &'static str {
        match self {
            Self::Group(_) => "/group",
            Self::Room(_) => "/room",
        }
    }

    fn headers(&self) -> Vec<(&'static str, String)> {
        match self {
            Self::Group(connection) => {
                let kind = match connection.kind {
                    ConnectionKind::Holder => "holder",
                    ConnectionKind::Viewer => "viewer",
                };
                vec![
                    (
                        HEADER_OF_THE_GROUP,
                        in_hexadecimal(connection.group.bytes()),
                    ),
                    (
                        HEADER_OF_THE_DEVICE,
                        in_hexadecimal(connection.device.bytes()),
                    ),
                    (HEADER_OF_THE_KIND, kind.to_owned()),
                ]
            }
            Self::Room(Room { digits, ticket }) => {
                let mut headers = vec![(HEADER_OF_THE_ROOM, digits.clone())];
                headers
                    .extend(ticket.map(|ticket| (HEADER_OF_THE_TICKET, in_hexadecimal(&ticket))));
                headers
            }
        }
    }

    pub(super) fn request_to(&self, relay: &Relay) -> tungstenite::Result<Request> {
        let (host, port) = relay.host_and_port();
        let address = format!("wss://{host}:{port}{}", self.path());
        let mut request = address.into_client_request()?;
        for (name, value) in self.headers() {
            request.headers_mut().insert(name, value.parse()?);
        }
        Ok(request)
    }
}
