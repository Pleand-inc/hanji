#![cfg(test)]

use hanji_configuration::complaint::Complaint;
use hanji_configuration::lines::application::{LinesJudgedAlone, looks_named_in};
use hanji_configuration::lines::left_out::LeftOut;
use hanji_configuration::lines::meaning::{Act, MeantLine};
use hanji_configuration::terminal::colors::Rgb;
use hanji_lisp::{Kind, Place};

use crate::world::{
    FILE, LOOK, alone, applied, assert_the_fault, colors, faults, lines, lines_with_a_look, points,
    token,
};

const PAPER: &str = "set color-background-panel #fbf7ee #2a2620\n\
                     set size-row 50\n\
                     set terminal-background #fffdf7 #1f1c17";

fn look(name: &str) -> Act {
    Act::NamesALook {
        name: name.to_owned(),
    }
}

fn background(color: Rgb) -> Act {
    Act::SetsAColor {
        name: "terminal-background".to_owned(),
        light: Some(color),
        dark: Some(color),
    }
}

fn at(place: &str, kind: Kind) -> (String, Kind) {
    (place.to_owned(), kind)
}

fn is_missing(line: &MeantLine) -> Result<(), Box<LeftOut>> {
    if line.act == look("paper") {
        let complaint = Complaint::new(Kind::File, "the look looks/paper does not exist");
        return Err(LeftOut::at(&line.named_at, complaint));
    }
    Ok(())
}

#[test]
fn the_lines_of_a_look_are_applied() {
    let lines = lines_with_a_look("look paper", PAPER);

    assert_eq!(faults(&lines), []);
    assert_eq!(
        applied(&lines),
        [
            look("paper"),
            token("color-background-panel", colors("#fbf7ee", "#2a2620")),
            token("size-row", points(50)),
            Act::SetsAColor {
                name: "terminal-background".to_owned(),
                light: Some(Rgb::new(0xff, 0xfd, 0xf7)),
                dark: Some(Rgb::new(0x1f, 0x1c, 0x17)),
            },
        ]
    );
}

#[test]
fn the_name_of_a_look_may_hold_a_digit_and_a_hyphen() {
    assert_eq!(lines("look paper-2").look(), Some("paper-2"));
}

#[test]
fn a_line_of_the_file_stands_over_that_of_the_look() {
    let lines = lines_with_a_look(
        "set size-row 54\nlook paper\n\
         set color-background-panel #ffffff\nset terminal-background #000000",
        PAPER,
    );

    assert_eq!(faults(&lines), []);
    assert_eq!(
        applied(&lines),
        [
            token("size-row", points(54)),
            look("paper"),
            token("color-background-panel", colors("#ffffff", "#ffffff")),
            background(Rgb::new(0, 0, 0)),
        ]
    );
}

#[test]
fn a_line_of_the_file_that_was_left_out_does_not_stand_over_the_look() {
    let lines = lines_with_a_look("look paper\nset size-row 50%", "set size-row 54");

    assert_eq!(faults(&lines), [at("hanjirc:2:14", Kind::Value)]);
    assert_eq!(
        applied(&lines),
        [look("paper"), token("size-row", points(54))]
    );
}

#[test]
fn a_name_of_another_form_is_a_fault() {
    for name in ["../other", "themes/paper", "Paper", "paper_2", "한지"] {
        let line = format!("look {name}");
        assert_the_fault(&line, Kind::Value, name);
        assert!(looks_named_in(&line).is_empty(), "{line}");
    }
    assert_the_fault("look \"paper\"", Kind::Type, "\"paper\"");
}

#[test]
fn a_look_that_is_not_there_costs_its_line_alone() {
    let lines = alone(FILE, "look paper\nset size-row 54").together(is_missing);

    assert_eq!(faults(&lines), [at("hanjirc:1:6", Kind::File)]);
    assert_eq!(applied(&lines), [token("size-row", points(54))]);
    assert_eq!(lines.look(), None);
}

#[test]
fn a_look_after_one_that_is_not_there_is_the_one_that_counts() {
    let lines = alone(FILE, "look paper\nlook night").together(is_missing);

    assert_eq!(faults(&lines), [at("hanjirc:1:6", Kind::File)]);
    assert_eq!(lines.look(), Some("night"));
}

#[test]
fn a_file_without_a_look_that_is_applied_takes_no_line_of_one() {
    let lines = lines_with_a_look("set size-row 54", PAPER);

    assert_eq!(applied(&lines), [token("size-row", points(54))]);
}

#[test]
fn a_second_look_is_left_out_with_both_places() {
    let lines = lines("look paper\n\n\nlook night");

    assert_eq!(lines.look(), Some("paper"));
    assert_eq!(faults(&lines), [at("hanjirc:4:6", Kind::Duplicate)]);
    let failure = &lines.left_out().next().unwrap().failure;
    let first = failure.first_set_at.as_ref().map(Place::to_string);
    assert_eq!(first.as_deref(), Some("hanjirc:1:6"));
}

#[test]
fn the_looks_that_a_text_names_are_told_in_their_order() {
    let text = "set size-row 54\nlook paper\nlook Night\nlook \"day\"\nlook night-2\n#look x";

    assert_eq!(looks_named_in(text), ["paper", "night-2"]);
}

#[test]
fn a_fault_inside_a_look_names_the_look_as_its_file() {
    let lines = lines_with_a_look(
        "look paper",
        "set color-background-panel #fbf7ee\n\nset color-background-pannel #ffffff",
    );

    assert_eq!(faults(&lines), [at("looks/paper:3:5", Kind::UnknownName)]);
    let nearest = lines.left_out().next().unwrap().nearest.clone();
    assert_eq!(nearest.as_deref(), Some("color-background-panel"));
    assert_eq!(
        applied(&lines),
        [
            look("paper"),
            token("color-background-panel", colors("#fbf7ee", "#fbf7ee")),
        ]
    );
}

#[test]
fn the_faults_of_a_look_stand_at_the_line_that_names_it() {
    let lines = lines_with_a_look("sett\nlook paper\nsett", "\nsett\nsett");

    let places: Vec<String> = faults(&lines).into_iter().map(|(place, _)| place).collect();
    assert_eq!(
        places,
        [
            "hanjirc:1:1",
            "looks/paper:2:1",
            "looks/paper:3:1",
            "hanjirc:3:1"
        ]
    );
}

#[test]
fn a_look_that_is_not_taken_is_one_fault_at_the_line_that_names_it() {
    let start = Place {
        file: LOOK.to_owned(),
        line: 1,
        column: 1,
        end_line: 1,
        end_column: 1,
    };
    let complaint = Complaint::new(Kind::Read, "the file is not UTF-8");
    let not_taken = LinesJudgedAlone::of_a_file_that_is_not_taken(LeftOut::at(&start, complaint));
    let lines = lines("look paper\nset size-row 54\nsett").over(not_taken, |_| Ok(()));

    assert_eq!(
        faults(&lines),
        [
            at("looks/paper:1:1", Kind::Read),
            at("hanjirc:3:1", Kind::UnknownName)
        ]
    );
    assert_eq!(
        applied(&lines),
        [look("paper"), token("size-row", points(54))]
    );
}

#[test]
fn a_look_line_takes_one_name() {
    assert_the_fault("look", Kind::Arguments, "look");
    assert_the_fault("look paper night", Kind::Arguments, "night");
}

#[test]
fn a_look_holds_no_other_line() {
    let lines = lines_with_a_look(
        "look paper",
        "set color-background-panel #fbf7ee\n\
         bind cmd+t review\n\
         unbind cmd+w\n\
         set new-tab-command curl example.org\n\
         set new-tab-folder ~/other\n\
         set font-size 20\n\
         look night",
    );

    assert_eq!(
        applied(&lines),
        [
            look("paper"),
            token("color-background-panel", colors("#fbf7ee", "#fbf7ee")),
        ]
    );
    assert_eq!(
        faults(&lines),
        [
            at("looks/paper:2:1", Kind::NotAllowedHere),
            at("looks/paper:3:1", Kind::NotAllowedHere),
            at("looks/paper:4:5", Kind::NotAllowedHere),
            at("looks/paper:5:5", Kind::NotAllowedHere),
            at("looks/paper:6:5", Kind::NotAllowedHere),
            at("looks/paper:7:1", Kind::NotAllowedHere),
        ]
    );
}

#[test]
fn an_option_of_a_look_is_not_allowed_beside_a_line_of_the_file_for_it() {
    let lines = lines_with_a_look("set font-size 15\nlook paper", "set font-size 20");

    assert_eq!(
        faults(&lines),
        [at("looks/paper:1:5", Kind::NotAllowedHere)]
    );
}

#[test]
fn a_line_of_a_look_with_a_fault_of_its_own_keeps_that_fault() {
    for line in ["sett size-row 50", "set font-sise 20"] {
        let lines = lines_with_a_look("look paper", line);
        let kinds: Vec<Kind> = faults(&lines).into_iter().map(|(_, kind)| kind).collect();
        assert_eq!(kinds, [Kind::UnknownName], "{line}");
    }
}

#[test]
fn a_fault_that_the_caller_finds_in_a_look_comes_before_what_a_look_may_hold() {
    let lines = lines("look paper").over(alone(LOOK, "bind cmd+t reveiw"), |line| {
        let complaint = Complaint::new(Kind::UnknownName, "no command");
        Err(LeftOut::at(&line.named_at, complaint))
    });

    assert_eq!(faults(&lines), [at("looks/paper:1:6", Kind::UnknownName)]);
}
