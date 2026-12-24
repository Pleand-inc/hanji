#![cfg(test)]

use std::process::Command;

use crate::world::{World, wait_until};

const CAFFEINATE: &str = "/usr/bin/caffeinate";

fn said_by(program: &str, words: &[&str]) -> String {
    let told = Command::new(program).args(words).output().unwrap();
    String::from_utf8(told.stdout).unwrap()
}

fn children_of(process: i32) -> Vec<i32> {
    said_by("/usr/bin/pgrep", &["-P", &process.to_string()])
        .lines()
        .map(|line| line.parse().unwrap())
        .collect()
}

fn assertions_of(process: i32) -> Vec<String> {
    said_by("/usr/bin/pmset", &["-g", "assertions"])
        .lines()
        .filter(|line| line.trim_start().starts_with(&format!("pid {process}(")))
        .map(str::to_owned)
        .collect()
}

fn keeps(process: i32, what: &str) -> bool {
    assertions_of(process)
        .iter()
        .any(|line| line.contains(what))
}

#[test]
fn the_system_names_one_caffeinate_for_two_devices_and_nothing_that_keeps_the_screen_on() {
    let mut world = World::planned("real-caffeinate");
    world.plan.caffeinate = CAFFEINATE.into();
    world.start();
    let mut first = world.device();
    let mut second = world.device();
    first.ping();
    second.ping();
    let children = children_of(world.holder());
    let [keeper] = children.as_slice() else {
        panic!("not one program keeps the computer awake: {children:?}");
    };
    let words = said_by("/bin/ps", &["-o", "args=", "-p", &keeper.to_string()]);
    assert_eq!(
        words.trim(),
        format!("{CAFFEINATE} -i -w {}", world.holder())
    );
    wait_until("an assertion of the system", || {
        keeps(*keeper, "PreventUserIdleSystemSleep")
    });
    for process in [world.holder(), *keeper] {
        assert!(!keeps(process, "PreventUserIdleDisplaySleep"));
    }
}
