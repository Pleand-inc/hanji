#![cfg(test)]

use std::time::Duration;

use hanji_holder::programs::Room;

use crate::holder::{Holder, PROBE, Plan, ROOM, command, lines_of};

#[test]
fn a_program_finds_its_columns_and_rows_at_once() {
    let mut holder = Holder::new(&Plan::named("size"));
    let mut request = holder.request(command(&["stty", "size"]), "/usr/share");
    request.room = Room {
        columns: 120,
        rows: 40,
        ..ROOM
    };
    let terminal = request.terminal;
    holder.start(request);
    holder.until_it_ended(terminal);
    assert_eq!(holder.text(terminal).trim(), "40 120");
}

#[test]
fn a_program_finds_the_pixels_of_its_terminal() {
    let mut holder = Holder::new(&Plan::named("pixels"));
    let terminal = holder.begin(command(&[PROBE, "size"]));
    holder.until_it_ended(terminal);
    assert_eq!(
        holder.text(terminal).trim(),
        "80 columns 24 rows 640 by 384 pixels"
    );
}

#[test]
fn a_program_gets_one_signal_for_a_new_size_and_none_for_the_same() {
    let mut holder = Holder::new(&Plan::named("resize"));
    let line = "trap 'stty size' WINCH; echo ready; while :; do sleep 0.05; done";
    let terminal = holder.begin(lines_of(line));
    holder.until_it_shows(terminal, "ready");
    let room = Room {
        columns: 100,
        rows: 30,
        ..ROOM
    };
    holder.programs.resize(terminal, room).unwrap();
    holder.until_it_shows(terminal, "30 100");
    holder.programs.resize(terminal, room).unwrap();
    holder.go_on_for(Duration::from_millis(300));
    assert_eq!(holder.text(terminal).matches("30 100").count(), 1);
}
