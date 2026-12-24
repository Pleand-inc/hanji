#![cfg(test)]

use std::fs;
use std::path::PathBuf;

use hanji_trust::DeviceId;
use serde::Deserialize;

use crate::world::{World, wait_until};

pub const NO_RECORD_HOLDS_IT: &str = "no record holds this device";

#[derive(Clone, PartialEq, Eq, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LineOfAccess {
    pub time: String,
    pub event: String,
    pub device: Option<String>,
    pub name: Option<String>,
    pub unknown: Option<String>,
    pub reason: String,
    pub count: u64,
    pub dropped_before: Option<u64>,
}

pub fn in_hexadecimal(bytes: &[u8]) -> String {
    bytes
        .iter()
        .flat_map(|byte| [byte >> 4, byte & 0xF])
        .map(|digit| char::from_digit(digit.into(), 16).unwrap())
        .collect()
}

pub fn file_of(world: &World) -> PathBuf {
    world.plan.log.with_file_name("access.log")
}

pub fn lines_of(world: &World) -> Vec<LineOfAccess> {
    fs::read_to_string(file_of(world))
        .unwrap_or_default()
        .lines()
        .filter(|line| !line.is_empty())
        .map(|line| serde_json::from_str(line).unwrap())
        .collect()
}

pub fn waits_for_a_line(world: &World, event: &str) -> LineOfAccess {
    wait_until(event, || {
        lines_of(world).iter().any(|line| line.event == event)
    });
    let mut lines = lines_of(world).into_iter().rev();
    lines.find(|line| line.event == event).unwrap()
}

impl LineOfAccess {
    pub fn is_about(&self, device: DeviceId) -> bool {
        self.device.as_deref() == Some(in_hexadecimal(device.bytes()).as_str())
    }

    pub fn has_the_time_of_a_clock(&self) -> bool {
        let form = "0000-00-00T00:00:00.000Z";
        self.time.len() == form.len()
            && self.time.bytes().zip(form.bytes()).all(|(byte, of_form)| {
                if of_form == b'0' {
                    byte.is_ascii_digit()
                } else {
                    byte == of_form
                }
            })
    }
}
