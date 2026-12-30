#![cfg(test)]

use std::fs;
use std::net::TcpListener;
use std::path::PathBuf;

use hanji_protocol::numbers::TerminalNumber;
use hanji_trust::GroupKind;

use crate::window::Window;
use crate::world::{World, wait_until};

struct TerminalInUse {
    window: Window,
    agent: TerminalNumber,
    read: PathBuf,
}

impl TerminalInUse {
    fn of(world: &World) -> Self {
        let mut window = Window::attached_to(world);
        let read = world.base.join("read");
        let agent = window.opens_lines(&format!(
            "(n=0; while :; do echo \"second $n.\"; n=$((n+1)); sleep 1; done) & exec cat > '{}'",
            read.display()
        ));
        window.shows(agent);
        window.until_it_shows(agent, "second 0.");
        Self {
            window,
            agent,
            read,
        }
    }

    fn goes_on(&mut self) {
        for number in 1..=3 {
            self.window
                .until_it_shows(self.agent, &format!("second {number}."));
            let line = format!("typed after {number}\n");
            self.window.types(self.agent, &line);
            wait_until("what was typed", || {
                fs::read_to_string(&self.read).is_ok_and(|text| text.contains(&line))
            });
        }
    }
}

#[test]
fn a_relay_that_does_not_answer_holds_up_no_terminal_and_no_viewer() {
    let relay = TcpListener::bind("localhost:0").unwrap();
    let mut world = World::planned("silent-relay");
    world.plan.port_of_the_relay = relay.local_addr().unwrap().port();
    fs::write(world.base.join(".zshrc"), "").unwrap();
    world.start();
    let mut terminal = TerminalInUse::of(&world);
    let mut app = world.app();
    let person = app.sets_up();
    app.founds(&person, GroupKind::Personal);
    app.turns_it_on(&person);
    let _silent = relay.accept().unwrap();
    let mut other = Window::attached_to(&world);
    terminal.goes_on();
    other.shows(terminal.agent);
    other.until_it_shows(terminal.agent, "second 3.");
    other.reads_the_history(terminal.agent);
}

#[test]
fn a_program_of_the_keys_that_does_not_answer_holds_up_no_terminal_and_is_given_up() {
    let mut world = World::planned("silent-keys");
    fs::write(world.base.join(".zshrc"), "").unwrap();
    world.start();
    let mut terminal = TerminalInUse::of(&world);
    let mut app = world.app();
    let person = app.sets_up();
    let group = app.founds(&person, GroupKind::Personal);
    world.enclave.answers_no_more();
    app.turns_it_on(&person);
    let without_a_proof = world.relay.next_guest();
    without_a_proof.is_asked_for_a_proof();
    wait_until("a request for a proof", || world.enclave.was_asked());
    terminal.goes_on();
    wait_until("a signature that was not made", || {
        world.text_of_the_log().contains("signature-not-made")
    });
    world.enclave.answers_again();
    without_a_proof.closes_with("no proof came in time");
    world.relay.takes(group, person.id());
}
