#![cfg(test)]
#![cfg(windows)]

mod ending;
#[path = "../../../hanji-window/tests/program_on_windows/keyboard.rs"]
mod keyboard;
mod old_names;
mod other_builds;
mod pastes;
mod places;
#[path = "../../../hanji-system/tests/system/room.rs"]
mod room;
mod stage;
mod starting;
mod three_programs;
#[path = "../../../hanji-holder/tests/on_windows/viewer.rs"]
mod viewer;
mod window;
#[path = "../../../hanji-window/tests/program_on_windows/windows_of_a_process.rs"]
mod windows_of_a_process;
