#![cfg(test)]

use std::io::{ErrorKind, Read, Write};
use std::os::unix::net::UnixStream;
use std::time::Duration;

use hanji_protocol::closing::Reason;
use hanji_protocol::relay::RelayHost;
use hanji_protocol::trust::FromApp;

use crate::viewer::Viewer;
use crate::world::World;

const LONG_ENOUGH: Duration = Duration::from_secs(20);
const SHORT_LOOK: Duration = Duration::from_millis(20);
const MOST_CONNECTIONS: usize = 8;

pub fn is_closed(stream: &mut UnixStream, within: Duration) -> bool {
    stream.set_read_timeout(Some(within)).unwrap();
    match stream.read_to_end(&mut Vec::new()) {
        Ok(_) => true,
        Err(cause) => cause.kind() != ErrorKind::WouldBlock,
    }
}

fn app_of(world: &World) -> UnixStream {
    UnixStream::connect(world.socket_for_acts()).unwrap()
}

#[test]
fn a_faulty_act_closes_its_connection() {
    let world = World::named("faulty-act");
    for bytes in [&[0xFF, 0xFF, 0xFF, 0xFF][..], &[2, 0, 0, 0, 65, 0]] {
        let mut app = app_of(&world);
        app.write_all(bytes).unwrap();
        assert!(is_closed(&mut app, LONG_ENOUGH), "{bytes:?}");
    }
}

#[test]
fn a_ninth_connection_for_acts_is_closed_and_takes_no_place_of_a_viewer() {
    let mut world = World::named("ninth");
    let mut apps = (0..MOST_CONNECTIONS)
        .map(|_| app_of(&world))
        .collect::<Vec<_>>();
    world.viewer().ping();
    assert!(is_closed(&mut app_of(&world), LONG_ENOUGH));
    world.time_passes(Duration::from_mins(10));
    world.viewer().ping();
    assert!(apps.iter_mut().all(|app| !is_closed(app, SHORT_LOOK)));
}

#[test]
fn an_act_and_a_relay_that_a_viewer_sends_are_malformed() {
    let world = World::named("viewer-act");
    let relay = RelayHost::named_by("other.example.org");
    for sent in [FromApp::Act(vec![1, 2, 3]), FromApp::Relay(relay)] {
        for mut viewer in [world.viewer(), world.device()] {
            viewer.send_bytes(&sent.to_bytes().unwrap());
            assert_eq!(viewer.until_it_is_closed(), Some(Reason::MessageMalformed));
        }
    }
    assert!(!world.plan.folder.join("relay.json").exists());
}

#[test]
fn a_device_that_begins_with_an_act_is_closed_without_an_answer() {
    let world = World::named("device-act");
    for message in [FromApp::RequestForANumber, FromApp::Act(vec![1])] {
        let mut channel = Viewer::silent_over(world.channel());
        channel.send_bytes(&message.to_bytes().unwrap());
        assert_eq!(channel.until_it_is_closed(), None);
        assert_eq!(channel.got, []);
    }
}
