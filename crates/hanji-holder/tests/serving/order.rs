#![cfg(test)]

use hanji_protocol::numbers::TerminalNumber;
use hanji_protocol::terminal::{End, State};
use hanji_protocol::viewer::{Colours, FromViewer, InputSource, Rgb};

use crate::plan::HOLDER_RESTS;
use crate::viewer::Viewer;
use crate::world::World;

const LINES_WITHOUT_END: &str = "while :; do echo prints without end; done";
const LINES_WITH_TITLES_WITHOUT_END: &str =
    "n=0; while :; do n=$((n+1)); printf '\\033]2;title %d\\007line %d\\n' $n $n; done";
const INTERRUPTED: i32 = 2;

const fn both(shade: u8) -> FromViewer {
    let color = Rgb {
        red: shade,
        green: shade,
        blue: shade,
    };
    FromViewer::Colours(Colours {
        text: color,
        background: color,
    })
}

fn goes_on_printing(viewer: &mut Viewer, terminal: TerminalNumber) {
    let first = viewer.picture_after_it_is_shown(terminal);
    viewer.until("more output", |viewer| {
        viewer.picture(terminal).first_row() > first
    });
}

#[test]
fn a_key_stops_one_of_ten_programs_that_print_without_end() {
    let world = World::named("ctrl-c");
    let mut viewer = world.viewer();
    let agents = (0..10)
        .map(|_| viewer.opens_lines(LINES_WITHOUT_END).agent)
        .collect::<Vec<_>>();
    viewer.shows(&agents[..2]);
    goes_on_printing(&mut viewer, agents[0]);
    viewer.types(agents[0], "\u{3}");
    assert_eq!(viewer.until_it_ended(agents[0]), End::Signal(INTERRUPTED));
    for pair in agents[1..].chunks(8) {
        viewer.shows(pair);
        for agent in pair {
            goes_on_printing(&mut viewer, *agent);
            assert_eq!(viewer.state_of(*agent), Some(State::Running));
        }
    }
}

#[test]
fn a_key_of_one_viewer_passes_the_input_that_another_sends_without_end() {
    let world = World::named("sends-without-end");
    let mut viewer = world.viewer();
    let busy = viewer
        .opens_lines("stty raw -echo; exec cat > /dev/null")
        .agent;
    let quiet = viewer.opens_lines("exec cat").agent;
    let mut sender = world.viewer();
    viewer.shows(&[quiet]);
    let sending = std::thread::spawn(move || {
        let text = vec![b'a'; 60_000];
        for _ in 0..200 {
            sender.gives(busy, (InputSource::Typed, &text));
        }
        sender
    });
    viewer.types(quiet, "a key");
    viewer.until_it_shows(quiet, "a key");
    assert!(!sending.is_finished());
    sending.join().unwrap().ping();
}

#[test]
fn a_message_that_waits_is_taken_before_the_output_that_waits() {
    let world = World::named("message-first");
    let mut viewer = world.viewer();
    viewer.send(&both(0x10));
    viewer.ping();
    let file = world.path("answer");
    let go = world.path("go");
    let asked = world.path("asked");
    let agent = viewer
        .opens_lines(&format!(
            "stty raw -echo; printf ready; until [ -e {go} ]; do sleep 0.02; done
             printf '\\033]11;?\\033\\\\'; echo > {asked}; exec cat > {file}"
        ))
        .agent;
    viewer.shows(&[agent]);
    viewer.until_it_shows(agent, "ready");
    viewer.ping();
    world.lets_the_holder_rest();
    std::fs::write(&go, "").unwrap();
    world.wait_for_the_file("asked", "\n");
    viewer.send(&both(0xFF));
    world.holds_no_more(HOLDER_RESTS);
    world.wait_for_the_file("answer", "rgb:");
    world.wait_for_the_file("answer", "rgb:ffff/ffff/ffff");
}

#[test]
fn titles_without_end_hold_back_no_screen_and_are_told_too() {
    let world = World::named("titles");
    let mut viewer = world.viewer();
    let titled = viewer.opens_lines(LINES_WITH_TITLES_WITHOUT_END).agent;
    let other = viewer.opens_lines(LINES_WITHOUT_END).agent;
    viewer.shows(&[titled, other]);
    for _ in 0..20 {
        goes_on_printing(&mut viewer, titled);
        goes_on_printing(&mut viewer, other);
        let title = viewer.terminals[&titled].title.clone();
        viewer.until("another title", |viewer| {
            viewer.terminals[&titled].title != title
        });
    }
}
