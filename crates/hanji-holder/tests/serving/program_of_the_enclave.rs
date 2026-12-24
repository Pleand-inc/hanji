#![cfg(test)]

use std::fs;
use std::path::PathBuf;
use std::process::Command;

use hanji_protocol::closing::Reason;

use crate::newer::{is_refused_with, lies_ready_and_acts};
use crate::world::{World, wait_until};

const PROGRAM: &str = env!("CARGO_BIN_EXE_hanji-holder");

struct Beside {
    world: World,
    holder: PathBuf,
    enclave: PathBuf,
    next: PathBuf,
}

impl Beside {
    fn named(name: &str) -> Self {
        let world = World::named(name);
        let folder = &world.plan.folder;
        let holder = folder.join("holder-of-the-product");
        fs::copy(PROGRAM, &holder).unwrap();
        let next = folder.join("hanji-enclave.next");
        fs::write(&next, "new").unwrap();
        Self {
            holder,
            enclave: folder.join("hanji-enclave"),
            next,
            world,
        }
    }

    fn the_product_takes_over(&self) {
        let words = format!(
            "exec '{}' \"$@\" --folder '{}' --ends-with-its-input",
            self.holder.display(),
            self.world.plan.folder.display()
        );
        lies_ready_and_acts(&self.world, ":", &words);
        let agent = self.world.viewer().opens_lines("exec cat").agent;
        is_refused_with(&self.world, Reason::HandedOver);
        let mut viewer = self.world.viewer();
        viewer.shows(&[agent]);
        viewer.types(agent, "goes on");
        viewer.until_it_shows(agent, "goes on");
    }

    fn log_of_the_product(&self) -> String {
        fs::read_to_string(self.world.plan.folder.join("holder.log")).unwrap_or_default()
    }
}

#[test]
fn a_new_version_that_takes_over_puts_the_enclave_that_lies_ready_in_its_place() {
    let beside = Beside::named("next-enclave");
    fs::write(&beside.enclave, "old").unwrap();
    beside.the_product_takes_over();
    assert_eq!(fs::read_to_string(&beside.enclave).unwrap(), "new");
    assert!(!beside.next.exists());
}

#[test]
fn a_new_version_that_cannot_place_the_enclave_serves_with_the_one_that_is_there() {
    let beside = Beside::named("next-enclave-refused");
    fs::create_dir_all(beside.enclave.join("in the way")).unwrap();
    beside.the_product_takes_over();
    assert!(beside.next.exists());
    wait_until("the fault in the log", || {
        beside
            .log_of_the_product()
            .contains(r#""result":"enclave-not-replaced""#)
    });
}

#[test]
fn a_trial_leaves_the_enclave_that_lies_ready_where_it_is() {
    let beside = Beside::named("next-enclave-trial");
    fs::write(&beside.enclave, "old").unwrap();
    let tried = Command::new(&beside.holder)
        .arg("--trial")
        .output()
        .unwrap();
    assert!(tried.status.success());
    assert_eq!(fs::read_to_string(&beside.enclave).unwrap(), "old");
    assert!(beside.next.exists());
}
