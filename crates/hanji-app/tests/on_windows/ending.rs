#![cfg(test)]

use hanji_system::Endpoint;

use crate::stage::Stage;

#[test]
fn the_app_ends_with_its_input_and_leaves_neither_its_holder_nor_its_output_open() {
    let stage = Stage::named("ends");
    let mut window = stage.opens_a_window();
    window.until_it_shows_a_prompt();

    assert!(window.closes().unwrap().success());

    assert!(window.hears_the_end_within_the_time());
    Endpoint::connect(&stage.file_of_the_pipe()).unwrap();
}

#[test]
fn the_output_ends_with_an_app_that_is_ended_from_outside() {
    let stage = Stage::named("ended");
    let mut window = stage.opens_a_window();
    window.until_it_shows_a_prompt();

    window.loses_its_app();

    assert!(window.hears_the_end_within_the_time());
    Endpoint::connect(&stage.file_of_the_pipe()).unwrap();
}
