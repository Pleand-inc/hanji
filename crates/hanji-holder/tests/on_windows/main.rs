#![cfg(test)]
#![cfg(windows)]

mod agents;
mod asking;
mod commands;
mod commands_of_an_agent;
mod console;
mod ends;
mod in_a_distribution;
mod in_place_of_the_holder;
mod names_for_wsl;
mod one_holder;
mod pipe;
mod places;
mod programs;
mod quick_terminal;
#[path = "../../../hanji-system/tests/system/on_windows/rights.rs"]
mod rights;
#[path = "../records/room.rs"]
mod room;
mod setting_up;
mod states;
#[path = "../serving/the_program.rs"]
mod the_program;
mod told_distributions;
mod variables_of_an_agent;
mod viewer;
#[path = "../trust/way.rs"]
mod way;
mod world;
