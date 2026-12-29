#![cfg(test)]

mod app_for_macos;
mod installer_script;
mod jobs;
#[cfg(unix)]
mod publishing;
mod readme;
#[path = "../../../hanji-system/tests/system/room.rs"]
mod room;
#[cfg(unix)]
mod version;
mod workflow;
