use std::sync::mpsc::channel;
use std::time::Duration;

use hanji_holder::carrier::{Place, Room};
use hanji_trust::{Connection, ConnectionKind, DeviceId, GroupId};
use tungstenite::handshake::server::{Request, Response};

use crate::certificates::certificates_for;
use crate::world::{HOLDER, carrier_at, relay_with};

fn headers_at(place: Place) -> (String, Vec<(String, String)>) {
    let (told, tells) = channel();
    let certificates = certificates_for("localhost");
    let mut hosts = Vec::new();
    let port = relay_with(&certificates, move |guest| {
        let look_at = |request: &Request, response: Response| {
            let headers = request
                .headers()
                .iter()
                .filter(|(name, _)| name.as_str().starts_with("hanji-"))
                .map(|(name, value)| (name.to_string(), value.to_str().unwrap().to_owned()))
                .collect::<Vec<_>>();
            told.send((request.uri().to_string(), headers)).unwrap();
            Ok(response)
        };
        hosts.push(tungstenite::accept_hdr(guest, look_at).unwrap());
    });
    let mut driven = carrier_at(place, port, certificates.trust);
    driven.connect();
    let (address, mut headers) = tells.recv_timeout(Duration::from_secs(20)).unwrap();
    headers.sort();
    (address, headers)
}

fn named(headers: &[(&str, &str)]) -> Vec<(String, String)> {
    headers
        .iter()
        .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
        .collect()
}

#[test]
fn a_member_is_named_in_headers_and_not_in_the_address() {
    let viewer = Place::Group(Connection {
        group: GroupId::from_bytes([1; 32]),
        device: DeviceId::from_bytes([2; 32]),
        kind: ConnectionKind::Viewer,
    });
    for (place, expected) in [
        (
            HOLDER,
            ["ab".repeat(32), "0c".repeat(32), "holder".to_owned()],
        ),
        (
            viewer,
            ["01".repeat(32), "02".repeat(32), "viewer".to_owned()],
        ),
    ] {
        let [group, device, kind] = expected;
        let (address, headers) = headers_at(place);
        assert_eq!(address, "/group");
        assert_eq!(
            headers,
            named(&[
                ("hanji-connection", &kind),
                ("hanji-device", &device),
                ("hanji-group", &group),
            ])
        );
    }
}

#[test]
fn a_room_is_named_by_its_digits_and_the_approving_end_by_its_ticket() {
    let room_with = |ticket| {
        Place::Room(Room {
            digits: "0482".to_owned(),
            ticket,
        })
    };
    let (address, headers) = headers_at(room_with(None));
    assert_eq!(address, "/room");
    assert_eq!(headers, named(&[("hanji-room", "0482")]));
    let (_, headers) = headers_at(room_with(Some([0xee; 32])));
    assert_eq!(
        headers,
        named(&[("hanji-room", "0482"), ("hanji-ticket", &"ee".repeat(32)),])
    );
}
