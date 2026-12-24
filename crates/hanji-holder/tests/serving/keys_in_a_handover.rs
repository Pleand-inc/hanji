#![cfg(test)]

use std::io::{ErrorKind, Read, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::sync::mpsc::{TryRecvError, channel};
use std::thread;
use std::time::Duration;

use hanji_protocol::answer::Outcome;
use hanji_protocol::closing::Reason;
use hanji_protocol::frame::{BYTES_OF_THE_LENGTH, length_in};
use hanji_protocol::numbers::{RequestNumber, TabNumber, TerminalNumber};
use hanji_protocol::purpose::Purpose;
use hanji_protocol::tabs::TabChange;
use hanji_protocol::trust::{FromApp, ToApp};
use hanji_protocol::viewer::{FromViewer, Input, InputSource};

use crate::connections::{
    READINGS_AFTER_WHICH_NOTHING_MORE_FITS, begins_to_read_wide_rows, viewer_that_showed_wide_rows,
};
use crate::newer::{
    a_new_version_takes_over, asks_for_a_handover, lies_ready, lies_ready_and_acts,
    wait_for_the_step,
};
use crate::plan::CLOCK_STANDS_STILL;
use crate::viewer::Viewer;
use crate::world::{HandoverStep, PATIENCE, World};

const NUMBERS: u64 = 10_000;
const NUMBERS_BEFORE_THE_REQUEST: u64 = 3_000;

fn message_with(terminal: TerminalNumber, number: u64) -> Vec<u8> {
    let input = FromViewer::Input(Input {
        terminal,
        source: InputSource::Typed,
        known_refusals_with_input_full: 0,
        bytes: format!("{number}\n").into_bytes(),
    });
    input.to_bytes().unwrap()
}

fn gets_a_number_for_an_act(app: &mut UnixStream) {
    loop {
        let mut length = [0; BYTES_OF_THE_LENGTH];
        app.read_exact(&mut length).unwrap();
        let mut message = vec![0; length_in(length).unwrap()];
        app.read_exact(&mut message).unwrap();
        if let ToApp::NumberForAnAct(_) = ToApp::read(&message).unwrap() {
            return;
        }
    }
}

#[test]
fn a_viewer_that_goes_on_after_the_count_loses_and_doubles_no_key() {
    let world = World::named("keys");
    let mut viewer = world.viewer();
    let agent = viewer
        .opens_lines(&format!(
            "stty raw -echo; echo ready; exec cat > {}",
            world.path("numbers")
        ))
        .agent;
    viewer.shows(&[agent]);
    viewer.until_it_shows(agent, "ready");
    let mut viewer = world.viewer();
    let sent_before = viewer.sent;
    lies_ready(&world);
    for number in 1..=NUMBERS_BEFORE_THE_REQUEST {
        viewer.send_bytes(&message_with(agent, number));
    }
    let mut asker = asks_for_a_handover(&world);
    for number in NUMBERS_BEFORE_THE_REQUEST + 1..=NUMBERS {
        if viewer
            .stream
            .write_all(&message_with(agent, number))
            .is_err()
        {
            break;
        }
    }
    assert_eq!(asker.until_it_is_closed(), Some(Reason::HandedOver));
    let last = viewer.last_word_of_the_holder().unwrap();
    assert_eq!(last.reason, Reason::HandedOver);
    let mut later = world.viewer();
    for number in last.handled_messages - sent_before + 1..=NUMBERS {
        later.send_bytes(&message_with(agent, number));
    }
    world.wait_for_the_file("numbers", &format!("\n{NUMBERS}\n"));
    let numbers = (1..=NUMBERS)
        .map(|number| number.to_string() + "\n")
        .collect::<String>();
    assert_eq!(world.file("numbers"), numbers);
}

#[test]
fn each_viewer_is_told_how_many_of_its_messages_were_handled() {
    let world = World::named("handled");
    let mut viewers = [world.viewer(), world.viewer()];
    for (viewer, count) in viewers.iter_mut().zip([3, 5]) {
        for _ in 0..count {
            viewer.looks_at(None, true);
        }
        viewer.ping();
    }
    a_new_version_takes_over(&world);
    for viewer in &mut viewers {
        let last = viewer.last_word_of_the_holder().unwrap();
        assert_eq!(last.reason, Reason::HandedOver);
        assert_eq!(last.handled_messages, viewer.sent);
    }
    assert_eq!(viewers[1].sent - viewers[0].sent, 2);
}

struct NamedBehindWhatWaits {
    viewer: Viewer,
    tab: TabNumber,
    requests: Vec<RequestNumber>,
}

fn viewer_that_names_a_tab_while_nothing_more_fits(
    world: &World,
    names: &[&str],
) -> NamedBehindWhatWaits {
    let (mut viewer, wide) = viewer_that_showed_wide_rows(world);
    let tab = viewer.tabs[0].number;
    begins_to_read_wide_rows(&mut viewer, (wide, READINGS_AFTER_WHICH_NOTHING_MORE_FITS));
    let requests = names
        .iter()
        .map(|name| {
            viewer.begins_to_change(TabChange::Name {
                tab,
                name: (*name).to_owned(),
            })
        })
        .collect();
    let mut other = world.viewer();
    other.until("the last name", |other| {
        other.tab(tab).name == names[names.len() - 1]
    });
    NamedBehindWhatWaits {
        viewer,
        tab,
        requests,
    }
}

fn passes_its_trial_while_the_clock_stands_still(world: &World) -> Viewer {
    world.holds(CLOCK_STANDS_STILL);
    lies_ready(world);
    let asker = asks_for_a_handover(world);
    wait_for_the_step(world, &HandoverStep::TrialSucceeded);
    asker
}

#[test]
fn answers_that_wait_at_a_handover_come_before_the_closing_to_a_viewer_that_reads() {
    let mut world = World::named("answers-wait");
    let named = viewer_that_names_a_tab_while_nothing_more_fits(&world, &["one", "two", "three"]);
    let mut viewer = named.viewer;
    let mut asker = passes_its_trial_while_the_clock_stands_still(&world);
    world.time_passes(Duration::from_secs(1));
    let last = viewer.last_word_of_the_holder().unwrap();
    assert_eq!(last.reason, Reason::HandedOver);
    assert_eq!(last.handled_messages, viewer.sent);
    for request in named.requests {
        assert_eq!(viewer.outcomes.get(&request), Some(&Outcome::Accepted));
    }
    assert_eq!(asker.until_it_is_closed(), Some(Reason::HandedOver));
}

#[test]
fn an_answer_that_did_not_come_by_the_closing_does_not_come_and_its_change_holds() {
    let mut world = World::named("no-answer");
    let named = viewer_that_names_a_tab_while_nothing_more_fits(&world, &["b"]);
    let mut viewer = named.viewer;
    let mut asker = passes_its_trial_while_the_clock_stands_still(&world);
    world.time_passes(Duration::from_millis(2_500));
    let last = viewer.last_word_of_the_holder().unwrap();
    assert_eq!(last.reason, Reason::HandedOver);
    assert_eq!(last.handled_messages, viewer.sent);
    assert_eq!(viewer.outcomes.get(&named.requests[0]), None);
    assert_eq!(asker.until_it_is_closed(), Some(Reason::HandedOver));
    assert_eq!(world.viewer().tab(named.tab).name, "b");
}

#[test]
fn a_connection_that_is_made_between_the_two_versions_is_answered_by_the_new_one() {
    let world = World::named("in-between");
    let goes_on = world.path("goes-on");
    lies_ready_and_acts(
        &world,
        ":",
        &format!("until [ -e {goes_on} ]; do sleep 0.02; done"),
    );
    let mut asker = asks_for_a_handover(&world);
    assert_eq!(asker.until_it_is_closed(), Some(Reason::HandedOver));
    wait_for_the_step(&world, &HandoverStep::PlaceGivenUp);
    let mut viewer = Viewer::over(world.connection(), Purpose::Attach);
    let mut app = UnixStream::connect(world.socket_for_acts()).unwrap();
    app.set_read_timeout(Some(PATIENCE)).unwrap();
    app.write_all(&FromApp::RequestForANumber.to_bytes().unwrap())
        .unwrap();
    world.holds("goes-on");
    viewer.ping();
    gets_a_number_for_an_act(&mut app);
}

#[test]
fn no_other_program_takes_a_socket_during_a_handover() {
    let world = World::named("no-place-for-others");
    let paths = [world.socket(), world.socket_for_acts()];
    let (stops, stopped) = channel::<()>();
    let tries = thread::spawn(move || {
        let mut taken = 0;
        while stopped.try_recv() == Err(TryRecvError::Empty) {
            for path in &paths {
                match UnixListener::bind(path) {
                    Ok(_) => taken += 1,
                    Err(cause) => assert_eq!(cause.kind(), ErrorKind::AddrInUse),
                }
            }
            thread::sleep(Duration::from_micros(100));
        }
        taken
    });
    a_new_version_takes_over(&world);
    drop(stops);
    assert_eq!(tries.join().unwrap(), 0);
}
