#![cfg(test)]

use std::fs::{self, Permissions};
use std::io::{ErrorKind, Read, Write};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::UnixStream;

use hanji_holder::trusting::OnDisk;
use hanji_protocol::purpose::Purpose;
use hanji_protocol::trust::StandingOfARelay;
use hanji_trust::{DeviceId, GroupId, GroupKind};

use crate::device::Device;
use crate::plan::{NAME_OF_THE_OTHER_RELAY, NAME_OF_THE_RELAY, RELAY_FINDS_NO_ROOM};
use crate::relays::{LONG_ENOUGH_FOR_AN_ATTEMPT, waits_for_the_relay};
use crate::trusted::trusted_by_the_holder_of;
use crate::visited::Visited;
use crate::window::Window;
use crate::world::{PATIENCE, World, wait_until};

struct OpenComputer {
    world: World,
    own: (GroupId, DeviceId),
}

impl OpenComputer {
    fn that_uses_the_relay(name: &str) -> Self {
        let visited = Visited::by_the_personal_group_of(name, &[]);
        Self {
            own: (visited.group, visited.person.id()),
            world: visited.world,
        }
    }

    fn is_told(&self, name: &str) {
        let mut app = self.world.app();
        app.names_the_relay(name);
        app.is_answered();
    }

    fn goes_over_to_the_other_relay(&self) {
        let (group, device) = self.own;
        self.is_told(NAME_OF_THE_OTHER_RELAY);
        self.world.other_relay.takes(group, device);
    }

    fn uses_the_relay_and_no_other(&self) {
        let (group, device) = self.own;
        self.world.relay.takes(group, device);
        assert!(
            self.world
                .other_relay
                .has_no_guest_within(LONG_ENOUGH_FOR_AN_ATTEMPT)
        );
    }

    fn is_taken_over(&self) {
        self.world.a_new_version_lies_ready();
        Window::that_begins_with(&self.world, Purpose::TakeOver).until_it_is_closed();
        wait_until("a new version that took over", || {
            self.world.text_of_the_log().contains("\"took-over\"")
        });
    }
}

#[test]
fn a_relay_is_used_without_a_number_or_a_signature_and_changes_nothing_that_is_trusted() {
    let laptop = Device::named("집 맥북", 210);
    let mut visited = Visited::by_the_personal_group_of("told-another-relay", &[&laptop]);
    let before = trusted_by_the_holder_of(&visited.world);
    let mut another_app = visited.world.app();
    another_app.names_the_relay(NAME_OF_THE_OTHER_RELAY);
    let (group, own) = (visited.group, visited.person.id());
    visited.world.other_relay.takes(group, own);
    assert!(visited.relay.is_gone());
    assert_eq!(another_app.told.numbers, []);
    assert_eq!(trusted_by_the_holder_of(&visited.world), before);
}

#[test]
fn a_relay_with_a_path_closes_its_connection_and_the_computer_stays_at_its_relay() {
    let laptop = Device::named("집 맥북", 211);
    let mut visited = Visited::by_the_personal_group_of("relay-with-a-path", &[&laptop]);
    let mut program = UnixStream::connect(visited.world.socket("trust.sock")).unwrap();
    let name = b"other.example.org/group";
    let message = [&[72, 1, u8::try_from(name.len()).unwrap()], &name[..]].concat();
    let length = u32::try_from(message.len()).unwrap().to_le_bytes();
    program
        .write_all(&[&length[..], &message].concat())
        .unwrap();
    program.set_read_timeout(Some(PATIENCE)).unwrap();
    let ended = program.read_to_end(&mut Vec::new());
    assert!(ended.map_or_else(|cause| cause.kind() != ErrorKind::WouldBlock, |_| true));
    visited.is_asked_by(&laptop).opened();
}

#[test]
fn the_next_holder_uses_the_relay_that_was_told_last_without_an_app() {
    let mut computer = OpenComputer::that_uses_the_relay("next-holder");
    computer.goes_over_to_the_other_relay();
    computer.world.start_again();
    let (group, own) = computer.own;
    computer.world.other_relay.takes(group, own);
    assert!(
        computer
            .world
            .relay
            .has_no_guest_within(LONG_ENOUGH_FOR_AN_ATTEMPT)
    );
}

#[test]
fn the_next_holder_uses_no_relay_after_the_word_that_there_is_none() {
    let mut computer = OpenComputer::that_uses_the_relay("told-none");
    let mut app = computer.world.app();
    app.names_no_relay();
    waits_for_the_relay(&mut app, &StandingOfARelay::NotWanted);
    drop(app);
    computer.world.start_again();
    assert!(
        computer
            .world
            .relay
            .has_no_guest_within(LONG_ENOUGH_FOR_AN_ATTEMPT)
    );
}

#[test]
fn a_new_version_that_takes_over_uses_the_relay_without_being_told() {
    let computer = OpenComputer::that_uses_the_relay("relay-over-a-handover");
    computer.is_taken_over();
    computer.uses_the_relay_and_no_other();
}

#[test]
fn a_relay_that_was_not_written_is_used_until_the_holder_ends() {
    for is_taken_over in [false, true] {
        let name = format!("relay-not-written-{is_taken_over}");
        let mut computer = OpenComputer::that_uses_the_relay(&name);
        computer.world.holds(RELAY_FINDS_NO_ROOM);
        computer.goes_over_to_the_other_relay();
        if is_taken_over {
            computer.is_taken_over();
        } else {
            computer.world.kill();
            computer.world.start();
        }
        computer.uses_the_relay_and_no_other();
        computer.goes_over_to_the_other_relay();
    }
}

#[test]
fn a_file_of_the_relay_that_is_not_read_is_kept_aside_and_costs_the_relay_alone() {
    let cut = r#"{ "form": 1, "relay": "relay.exa"#;
    let of_a_later_version = r#"{ "form": 2, "relays": ["relay.example.org"] }"#;
    let whole = r#"{ "form": 1, "relay": "relay.example.org" }"#;
    for (number, (text, mode)) in [(cut, 0o600), (of_a_later_version, 0o600), (whole, 0o000)]
        .into_iter()
        .enumerate()
    {
        let mut computer = OpenComputer::that_uses_the_relay(&format!("unread-relay-{number}"));
        computer.world.kill();
        computer.world.keeps_the_relay(text);
        let file = computer.world.file_of_the_relay();
        fs::set_permissions(file, Permissions::from_mode(mode)).unwrap();
        fs::write(computer.world.base.join(".zshrc"), "").unwrap();
        computer.world.start();
        let mut window = Window::attached_to(&computer.world);
        let terminal = window.opens_lines("echo ready; exec cat");
        window.shows(terminal);
        window.until_it_shows(terminal, "ready");
        let relay = &computer.world.relay;
        assert!(relay.has_no_guest_within(LONG_ENOUGH_FOR_AN_ATTEMPT));
        computer.is_told(NAME_OF_THE_RELAY);
        let (group, own) = computer.own;
        relay.takes(group, own);
        let aside = computer.world.plan.folder.join("relay-set-aside-1.json");
        fs::set_permissions(&aside, Permissions::from_mode(0o600)).unwrap();
        assert_eq!(fs::read_to_string(aside).unwrap(), text);
        window.types(terminal, "after the relay\n");
        window.until_it_shows(terminal, "after the relay");
        assert!(!window.was_told_of_the_records());
    }
}

fn on_disk_with_one_removal((form, mark): (u8, &[u8])) -> OnDisk {
    let removal = [&[7; 32], mark, &1_u16.to_be_bytes(), &[9; 32]].concat();
    let length = u32::try_from(removal.len()).unwrap().to_be_bytes();
    let no_group_and_no_list = [0; 12];
    let bytes = [&[form], &no_group_and_no_list[..], &length, &removal].concat();
    OnDisk::read(&bytes).unwrap()
}

#[test]
fn a_removal_that_a_relay_without_a_name_took_is_read_as_one_that_no_relay_has() {
    let from_before = on_disk_with_one_removal((1, &[1]));
    assert_eq!(from_before, on_disk_with_one_removal((2, &[0, 0])));
    let at_a_relay = on_disk_with_one_removal((2, b"\0\x11relay.example.org"));
    assert_ne!(from_before, at_a_relay);
    let written = at_a_relay.to_bytes().unwrap();
    assert_eq!(OnDisk::read(&written).unwrap(), at_a_relay);
}

#[test]
fn the_records_of_the_groups_from_before_the_named_relay_are_read() {
    let mut computer = OpenComputer::that_uses_the_relay("form-of-before");
    computer.world.kill();
    let file = computer.world.file_of_the_trust("trust");
    let mut bytes = fs::read(&file).unwrap();
    assert_eq!(bytes[0], 2);
    bytes[0] = 1;
    fs::write(&file, bytes).unwrap();
    computer.world.start();
    let (group, own) = computer.own;
    computer.world.relay.takes(group, own);
    let mut app = computer.world.app();
    app.waits_for_the_record(GroupKind::Personal, |record| record.group() == group);
}
