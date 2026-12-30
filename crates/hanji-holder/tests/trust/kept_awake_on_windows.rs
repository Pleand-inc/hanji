#![cfg(test)]

use std::fs;
use std::process::Command;
use std::time::{Duration, Instant};

use hanji_protocol::trust::AnswerToAnAct;
use hanji_trust::{Act, Narrowing};

use crate::device::Device;
use crate::visited::Visited;
use crate::window::Window;
use crate::world::{World, wait_until};

const LONGEST_WAIT_FOR_THE_SLEEP: Duration = Duration::from_secs(1);

fn is_named_among_what_keeps_on(world: &World, heading: &str) -> bool {
    let told = Command::new("powercfg").arg("/requests").output().unwrap();
    assert!(told.status.success(), "{told:?}");
    let text = String::from_utf8_lossy(&told.stdout).into_owned();
    let name = world.program.file_name().unwrap().to_str().unwrap();
    text.lines()
        .skip_while(|line| line.trim_end() != heading)
        .take_while(|line| !line.trim().is_empty())
        .any(|line| line.contains(name))
}

fn is_kept_awake(world: &World) -> bool {
    is_named_among_what_keeps_on(world, "SYSTEM:")
}

fn world_whose_holder_is_called(name: &str) -> World {
    let mut world = World::planned(name);
    let program = world.base.join(format!("holder-that-is-{name}.exe"));
    fs::copy(&world.program, &program).unwrap();
    world.program = program;
    world.start();
    world
}

#[test]
fn being_open_to_other_devices_keeps_the_computer_awake_until_it_is_turned_off() {
    let world = world_whose_holder_is_called("open");
    let _window = Window::attached_to(&world);
    assert!(!is_kept_awake(&world));
    let laptop = Device::named("집 맥북", 148);
    let mut visited = Visited::in_the_world_of_an_app(world, &[&laptop]);
    wait_until("a computer that is kept awake", || {
        is_kept_awake(&visited.world)
    });
    let mut visit = visited.is_asked_by(&laptop).opened();
    visit.is_greeted(&mut visited.relay);
    visited.app.waits_for("the attached device", |told| {
        told.attached
            .as_ref()
            .is_some_and(|devices| !devices.is_empty())
    });
    assert!(is_kept_awake(&visited.world));
    assert!(!is_named_among_what_keeps_on(&visited.world, "DISPLAY:"));
    let turns_off = Act::Narrow(Narrowing::TurnOff);
    assert_eq!(visited.app.does(&turns_off), AnswerToAnAct::Accepted);
    let turned_off = Instant::now();
    wait_until("a computer that may sleep", || {
        !is_kept_awake(&visited.world)
    });
    assert!(turned_off.elapsed() < LONGEST_WAIT_FOR_THE_SLEEP);
}

#[test]
fn a_holder_that_was_killed_keeps_the_computer_awake_no_longer() {
    let world = world_whose_holder_is_called("killed");
    let mut visited = Visited::in_the_world_of_an_app(world, &[]);
    wait_until("a computer that is kept awake", || {
        is_kept_awake(&visited.world)
    });
    visited.world.kill();
    assert!(!is_kept_awake(&visited.world));
}
