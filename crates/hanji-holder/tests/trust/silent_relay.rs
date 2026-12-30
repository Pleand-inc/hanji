#![cfg(test)]

use std::fs;
use std::net::TcpListener;

use hanji_trust::GroupKind;

use crate::window::Window;
use crate::world::{World, wait_until};

#[test]
fn a_relay_that_does_not_answer_holds_up_no_terminal_and_no_viewer() {
    let relay = TcpListener::bind("127.0.0.1:0").unwrap();
    let mut world = World::planned("silent-relay");
    world.plan.port_of_the_relay = relay.local_addr().unwrap().port();
    fs::write(world.base.join(".zshrc"), "").unwrap();
    world.start();
    let mut window = Window::attached_to(&world);
    let read = world.base.join("read");
    let agent = window.opens_lines(&format!(
        "(n=0; while :; do echo \"second $n.\"; n=$((n+1)); sleep 1; done) & exec cat > '{}'",
        read.display()
    ));
    window.shows(agent);
    window.until_it_shows(agent, "second 0.");
    let mut app = world.app();
    let person = app.sets_up();
    app.founds(&person, GroupKind::Personal);
    app.turns_it_on(&person);
    let _silent = relay.accept().unwrap();
    let mut other = Window::attached_to(&world);
    for number in 1..=3 {
        window.until_it_shows(agent, &format!("second {number}."));
        let line = format!("typed after {number}\n");
        window.types(agent, &line);
        wait_until("what was typed", || {
            fs::read_to_string(&read).is_ok_and(|text| text.contains(&line))
        });
    }
    other.shows(agent);
    other.until_it_shows(agent, "second 3.");
    other.reads_the_history(agent);
}
