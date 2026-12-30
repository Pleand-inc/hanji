#![cfg(test)]

use std::fs;
use std::process::Command;
use std::time::{Duration, Instant};

use hanji_protocol::trust::AnswerToAnAct;
use hanji_trust::{Act, Narrowing};

use crate::visited::Visited;
use crate::world::{World, wait_until};

const LONGEST_WAIT_FOR_THE_SLEEP: Duration = Duration::from_secs(1);

fn is_kept_awake(world: &World) -> bool {
    let told = Command::new("powercfg").arg("/requests").output().unwrap();
    assert!(told.status.success(), "{told:?}");
    let name = world.program.file_name().unwrap().to_str().unwrap();
    String::from_utf8_lossy(&told.stdout).contains(name)
}

#[test]
fn being_open_to_other_devices_keeps_the_computer_awake_until_it_is_turned_off() {
    let mut world = World::planned("open-and-awake");
    let program = world.base.join("holder-that-is-open.exe");
    fs::copy(&world.program, &program).unwrap();
    world.program = program;
    world.start();
    assert!(!is_kept_awake(&world));
    let mut visited = Visited::in_the_world_of_an_app(world, &[]);
    wait_until("a computer that is kept awake", || {
        is_kept_awake(&visited.world)
    });
    let turns_off = Act::Narrow(Narrowing::TurnOff);
    assert_eq!(visited.app.does(&turns_off), AnswerToAnAct::Accepted);
    let turned_off = Instant::now();
    wait_until("a computer that may sleep", || {
        !is_kept_awake(&visited.world)
    });
    assert!(turned_off.elapsed() < LONGEST_WAIT_FOR_THE_SLEEP);
}
