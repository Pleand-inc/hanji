#![cfg(test)]

use std::fs;

use hanji_protocol::answer::Outcome;

use crate::agents::{HOLDER, SAYS_ITS_SECRET, secrets_in};
use crate::world::World;

const NEITHER_VARIABLE: &str = "[%HANJI_AGENT_SECRET%][%HANJI_HOLDER%]";

fn an_agent_has_both_variables_and_its_drawer_neither(world: &World) {
    let mut viewer = world.viewer();
    let agent = viewer.opens_an_agent_that_reads();
    viewer.types(agent.terminal, "echo holder=%HANJI_HOLDER%\r");
    viewer.until_it_shows_in_one_line(agent.terminal, &format!("holder={HOLDER}"));

    let drawer = viewer.opens_the_drawer_of(agent.terminal);
    viewer.types(drawer, &format!("echo {NEITHER_VARIABLE}\r"));
    viewer.until_it_has_the_line(drawer, NEITHER_VARIABLE);
}

#[test]
fn an_agent_terminal_has_its_secret_and_the_path_of_its_holder_and_a_drawer_has_neither() {
    an_agent_has_both_variables_and_its_drawer_neither(&World::named("both-variables"));
}

#[test]
fn the_values_that_the_holder_was_given_reach_neither_an_agent_nor_a_drawer() {
    let mut world = World::planned("of-another-holder");
    world.has("HANJI_AGENT_SECRET", "of-another-holder");
    world.has("HANJI_HOLDER", r"C:\another\hanji-holder.exe");
    world.start();
    an_agent_has_both_variables_and_its_drawer_neither(&world);
}

#[test]
fn an_agent_that_is_started_again_has_another_secret() {
    let world = World::named("another-secret");
    let mut viewer = world.viewer();
    let terminal = viewer.opens(&["cmd.exe", "/c", SAYS_ITS_SECRET]);
    let first = viewer.until_it_tells_a_secret(terminal);
    viewer.until_it_ended(terminal);

    assert_eq!(viewer.starts_again(terminal), Outcome::Accepted);

    viewer.until("the secret of the second start", |viewer| {
        secrets_in(&viewer.lines(terminal))
            .iter()
            .any(|secret| *secret != first)
    });
}

#[test]
fn a_telling_with_the_secret_of_a_terminal_changes_the_tab_of_that_terminal_alone() {
    let world = World::named("secret-of-a-tab");
    let mut viewer = world.viewer();
    let first = viewer.opens_an_agent_that_reads();
    let second = viewer.opens_an_agent_that_reads();
    viewer.shows_each(&[first.terminal, second.terminal]);
    let input = world.room.at("telling.json");
    fs::write(&input, r#"{"place": "shop"}"#).unwrap();
    let line = format!(
        "\"%HANJI_HOLDER%\" tell --folder \"{}\" < \"{}\" && echo it-was-told\r",
        world.folder.display(),
        input.display()
    );

    viewer.types(first.terminal, &line);

    viewer.until_it_has_the_line(first.terminal, "it-was-told");
    viewer.until("the place of the first tab", |viewer| {
        viewer.tab_of(first.terminal).place == "shop"
    });
    assert_ne!(first.secret, second.secret);
    assert_eq!(viewer.tab_of(second.terminal).place, "Windows");
}
