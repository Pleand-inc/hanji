#![cfg(test)]

use hanji_configuration::complaint::Complaint;
use hanji_configuration::lines::left_out::LeftOut;
use hanji_configuration::lines::meaning::Act;
use hanji_lisp::{Data, Kind, Place};

use crate::world::{FILE, alone, applied, faults, lines, lines_with_a_look, option, points, token};

fn assert_the_second_gives_way(text: &str, places: [&str; 2]) {
    let lines = lines(text);
    assert_eq!(applied(&lines).len(), 1, "{text}");
    let [first, second] = places;
    assert_eq!(
        faults(&lines),
        [(second.to_owned(), Kind::Duplicate)],
        "{text}"
    );
    let failure = &lines.left_out().next().unwrap().failure;
    let first_set_at = failure.first_set_at.as_ref().map(Place::to_string);
    assert_eq!(first_set_at.as_deref(), Some(first), "{text}");
    for place in places {
        assert!(failure.message.contains(place), "{failure}");
    }
}

#[test]
fn the_second_line_for_one_thing_is_left_out_with_both_places() {
    for (text, places) in [
        (
            "\nset font-size 15\n\n\n\n\nset font-size 16",
            ["hanjirc:2:5", "hanjirc:7:5"],
        ),
        (
            "set terminal-cursor #ff8800\nset terminal-cursor #00ff00",
            ["hanjirc:1:5", "hanjirc:2:5"],
        ),
        (
            "set size-row 54\nset size-row 54",
            ["hanjirc:1:5", "hanjirc:2:5"],
        ),
        (
            "bind cmd+t review\nunbind cmd+t",
            ["hanjirc:1:6", "hanjirc:2:8"],
        ),
        (
            "bind cmd+shift+t review\nbind shift+cmd+T new-tab",
            ["hanjirc:1:6", "hanjirc:2:6"],
        ),
    ] {
        assert_the_second_gives_way(text, places);
    }
}

#[test]
fn lines_for_different_things_stand_beside_each_other() {
    let lines = lines(
        "set font-size 15\nset color-text-primary #000000\nset terminal-color-1 #000000\n\
         set terminal-color-11 #000000\nbind cmd+t review\nbind cmd+shift+t review",
    );

    assert_eq!(faults(&lines), []);
    assert_eq!(applied(&lines).len(), 6);
}

#[test]
fn a_line_that_was_left_out_sets_nothing() {
    let lines = lines("\nset font-size 5\n\n\n\n\nset font-size 15");

    assert_eq!(applied(&lines), [option("font-size", Data::Integer(15))]);
    assert_eq!(faults(&lines), [("hanjirc:2:15".to_owned(), Kind::Value)]);
}

#[test]
fn a_line_that_the_caller_leaves_out_sets_nothing() {
    let lines = alone(FILE, "bind cmd+r reveiw\nbind cmd+r review").together(|line| {
        if let Act::Binds { command, .. } = &line.act
            && command.text == "reveiw"
        {
            let complaint = Complaint::new(Kind::UnknownName, "no command");
            return Err(LeftOut::at(&command.place, complaint));
        }
        Ok(())
    });

    assert_eq!(
        faults(&lines),
        [("hanjirc:1:12".to_owned(), Kind::UnknownName)]
    );
    assert_eq!(applied(&lines).len(), 1);
}

#[test]
fn the_second_line_of_a_look_for_one_token_is_left_out() {
    let lines = lines_with_a_look("look paper", "set size-row 50\nset size-row 54");

    assert_eq!(applied(&lines)[1..], [token("size-row", points(50))]);
    assert_eq!(
        faults(&lines),
        [("looks/paper:2:5".to_owned(), Kind::Duplicate)]
    );
}

#[test]
fn two_lines_of_a_look_under_a_line_of_the_file_are_no_fault() {
    let lines = lines_with_a_look(
        "look paper\nset size-row 60",
        "set size-row 50\nset size-row 54",
    );

    assert_eq!(faults(&lines), []);
}
