#![cfg(test)]

mod accessibility;
mod app;
#[cfg(unix)]
mod beside_the_running_app;
mod bold_text;
mod character_under_the_cursor;
#[cfg(unix)]
mod commands_and_the_enclave;
mod commands_of_devices;
mod composition;
mod cursor;
mod drawn_by_the_window_program;
mod ends;
mod fonts;
mod frames;
#[path = "../configuration/home_of_a_program.rs"]
mod home_of_a_program;
mod keys_of_a_field;
mod lines_of_an_answer;
mod looks;
mod motion;
mod names_of_folders;
mod notices;
mod orders;
mod own_look;
mod pasting;
mod pictures;
mod places_of_notices;
mod program;
mod sample;
mod screens;
mod selected_text;
mod sizes;
mod told;
mod without_a_holder;
mod world;
