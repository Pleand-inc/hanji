#![cfg(test)]
#![cfg(windows)]

mod asking;
mod commands;
mod console;
mod ends;
mod in_a_distribution;
mod names_for_wsl;
mod one_holder;
mod pipe;
mod places;
mod programs;
#[path = "../../../hanji-system/tests/system/on_windows/rights.rs"]
mod rights;
#[path = "../records/room.rs"]
mod room;
mod states;
#[path = "../serving/the_program.rs"]
mod the_program;
mod viewer;
mod world;
