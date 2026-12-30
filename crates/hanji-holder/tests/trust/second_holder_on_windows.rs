#![cfg(test)]

use std::process::Stdio;

use crate::desk::{Desk, opening};
use crate::device::Device;
use crate::visited::Visited;

#[test]
fn a_second_holder_ends_and_the_channel_of_a_device_goes_on() {
    let laptop = Device::named("집 맥북", 149);
    let mut visited = Visited::by_the_personal_group_of("second-beside-a-device", &[&laptop]);
    let visit = visited.is_asked_by(&laptop).opened();
    let mut desk = Desk::elsewhere(visit, visited.relay);
    let agent = desk.opens(opening("echo ready; exec cat")).agent;
    desk.looks_at(&[agent]);
    desk.until_it_shows(agent, "ready");

    let second = visited
        .world
        .holder_of_its_plan()
        .stderr(Stdio::piped())
        .output()
        .unwrap();
    assert_eq!(second.status.code(), Some(1));
    let said = String::from_utf8(second.stderr).unwrap();
    assert!(said.contains("another holder runs"), "{said:?}");

    desk.types(agent, "still here\r");
    desk.until_it_shows(agent, "still here");
}
