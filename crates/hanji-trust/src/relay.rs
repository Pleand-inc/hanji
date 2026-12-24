use crate::keys::DeviceId;
use crate::statement::GroupId;
use crate::texts::{Purpose, text_for};

pub const BYTES_OF_A_CHALLENGE: usize = 32;

const HOLDER: u8 = 1;
const VIEWER: u8 = 2;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ConnectionKind {
    Holder,
    Viewer,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Connection {
    pub group: GroupId,
    pub device: DeviceId,
    pub kind: ConnectionKind,
}

#[must_use]
pub fn text_of_a_challenge(
    challenge: &[u8; BYTES_OF_A_CHALLENGE],
    connection: &Connection,
) -> Vec<u8> {
    let kind = match connection.kind {
        ConnectionKind::Holder => HOLDER,
        ConnectionKind::Viewer => VIEWER,
    };
    text_for(
        Purpose::ChallengeOfTheRelay,
        &[
            challenge.as_slice(),
            connection.group.bytes(),
            connection.device.bytes(),
            &[kind],
        ]
        .concat(),
    )
}
