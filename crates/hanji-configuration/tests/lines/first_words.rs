#![cfg(test)]

use hanji_configuration::lines::meaning::Act;
use hanji_lisp::{Data, Kind};

use crate::world::{
    act, acts, applied, assert_the_fault, colors, fault, faults, lines_with_a_look, option, points,
    text, token,
};

fn font_size(points: i64) -> Act {
    option("font-size", Data::Integer(points))
}

#[test]
fn each_of_the_four_words_does_its_own() {
    let lines = lines_with_a_look(
        "set font-size 15\nbind cmd+k new-tab\nunbind cmd+o\nlook paper",
        "set size-row 54",
    );

    assert_eq!(faults(&lines), []);
    let acts = applied(&lines);
    let [set, bind, unbind, look, of_the_look] = acts.as_slice() else {
        panic!("{acts:?}");
    };
    assert_eq!(*set, font_size(15));
    assert!(
        matches!(bind, Act::Binds { key, command, .. }
            if key.text == "cmd+k" && command.text == "new-tab"),
        "{bind:?}"
    );
    assert!(
        matches!(unbind, Act::Unbinds { key } if key.text == "cmd+o"),
        "{unbind:?}"
    );
    assert_eq!(
        *look,
        Act::NamesALook {
            name: "paper".to_owned()
        }
    );
    assert_eq!(*of_the_look, token("size-row", points(54)));
}

#[test]
fn a_line_without_a_word_and_a_note_do_nothing() {
    let file = "\n \t \n# my terminal\n  # keys\n\t# look\n#set font-size 20\nset font-size 15\n";

    assert_eq!(acts(file), [font_size(15)]);
}

#[test]
fn a_quote_in_a_note_is_not_read() {
    assert_eq!(acts("# the \"small\nset font-size 15"), [font_size(15)]);
}

#[test]
fn a_number_sign_inside_a_line_belongs_to_its_word() {
    assert_eq!(
        act("set color-background-shown #d2e3ff"),
        token("color-background-shown", colors("#d2e3ff", "#d2e3ff"))
    );
    assert_eq!(
        act("set new-tab-folder ~/a#b"),
        option("new-tab-folder", text("~/a#b"))
    );
}

#[test]
fn a_note_after_a_value_is_a_fault_at_its_number_sign() {
    assert_the_fault("set font-size 15 # larger", Kind::Arguments, "#");
}

#[test]
fn another_first_word_is_answered_with_the_four() {
    for (line, first) in [
        ("sett font-size 15", "sett"),
        ("font-size 15", "font-size"),
        ("export EDITOR=vi", "export"),
    ] {
        assert_the_fault(line, Kind::UnknownName, first);
        let failure = fault(line).failure;
        for word in ["`set`", "`bind`", "`unbind`", "`look`"] {
            assert!(failure.expected.contains(word), "{failure}");
        }
    }
}

#[test]
fn a_carriage_return_at_the_end_does_not_belong_to_a_line() {
    let file = "# keys\r\n\r\nset cursor-shape bar\r\nset font-families \"Hack\"\r\n";

    assert_eq!(
        acts(file),
        [
            option("cursor-shape", Data::Symbol(":bar".to_owned())),
            option("font-families", Data::List(vec![text("Hack")])),
        ]
    );
}

#[test]
fn a_byte_order_mark_does_not_belong_to_the_first_line() {
    assert_eq!(acts("\u{feff}set font-size 15"), [font_size(15)]);
    assert_eq!(fault("\u{feff}sett").failure.place.column, 1);
}

#[test]
fn a_place_counts_lines_and_unicode_scalar_values_from_one() {
    let left_out = fault("\n\t# 한지\n\tset font-families \"한지\u{1f600}\" b\"");

    let place = left_out.failure.place;
    assert_eq!(place.to_string(), "hanjirc:3:27");
    assert_eq!((place.end_line, place.end_column), (3, 28));
}
