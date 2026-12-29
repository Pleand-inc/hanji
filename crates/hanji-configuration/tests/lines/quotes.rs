#![cfg(test)]

use hanji_configuration::lines::meaning::Act;
use hanji_lisp::{Data, Kind};

use crate::world::{act, applied, assert_the_fault, faults, lines, option, text, texts};

#[test]
fn a_text_with_a_space_is_one_word() {
    assert_eq!(
        act("set font-families Hack \"Apple SD Gothic Neo\""),
        option("font-families", texts(&["Hack", "Apple SD Gothic Neo"]))
    );
}

#[test]
fn a_folder_and_an_argument_of_a_key_may_stand_in_quotes() {
    assert_eq!(
        act("set new-tab-folder \"~/my work\""),
        option("new-tab-folder", text("~/my work"))
    );
    let bound = act("bind cmd+opt+w open-tab-in \"~/my work\"");
    let Act::Binds { arguments, .. } = bound else {
        panic!("{bound:?}");
    };
    let arguments: Vec<Data> = arguments.into_iter().map(|one| one.data).collect();
    assert_eq!(arguments, [text("~/my work")]);
}

#[test]
fn a_tab_inside_quotes_belongs_to_the_word() {
    assert_eq!(
        act("set new-tab-command printf \"a\tb\""),
        option("new-tab-command", texts(&["printf", "a\tb"]))
    );
}

#[test]
fn a_backslash_writes_a_quote_and_a_backslash() {
    assert_eq!(
        act(r#"set new-tab-command sh -c "echo \"hi\" \\ done""#),
        option(
            "new-tab-command",
            texts(&["sh", "-c", r#"echo "hi" \ done"#])
        )
    );
}

#[test]
fn a_backslash_outside_quotes_is_a_character_of_its_word() {
    assert_eq!(
        act(r"set new-tab-command printf a\nb"),
        option("new-tab-command", texts(&["printf", r"a\nb"]))
    );
}

#[test]
fn a_backslash_before_another_character_is_a_fault() {
    assert_the_fault(
        r#"set new-tab-command sh -c "printf 'a\nb'""#,
        Kind::Read,
        r"\n",
    );
}

#[test]
fn a_program_may_have_the_name_of_a_word_of_the_setting() {
    assert_eq!(
        act("set new-tab-resume-command \"off\""),
        option("new-tab-resume-command", texts(&["off"]))
    );
}

#[test]
fn the_host_of_a_relay_may_stand_in_quotes_and_have_the_name_off() {
    for host in ["relay.example.org", "off"] {
        assert_eq!(
            act(&format!("set relay \"{host}\"")),
            option("relay", text(host))
        );
    }
}

#[test]
fn quotes_around_what_is_no_text_are_a_fault() {
    for (line, quoted) in [
        ("set font-size \"15\"", "\"15\""),
        ("set color-text-primary \"#000000\"", "\"#000000\""),
        ("set terminal-cursor \"#000000\"", "\"#000000\""),
        ("set size-row \"54\"", "\"54\""),
        ("set size-drawer \"50%\"", "\"50%\""),
        ("set notifications \"on\"", "\"on\""),
        ("set cursor-shape \"bar\"", "\"bar\""),
        ("set \"font-size\" 15", "\"font-size\""),
        ("bind \"cmd+k\" new-tab", "\"cmd+k\""),
        ("bind cmd+k \"new-tab\"", "\"new-tab\""),
        ("unbind \"cmd+o\"", "\"cmd+o\""),
        ("\"set\" font-size 15", "\"set\""),
    ] {
        assert_the_fault(line, Kind::Type, quoted);
    }
}

#[test]
fn quotes_that_do_not_close_cost_their_line_alone() {
    let lines = lines("set new-tab-folder \"~/my work\nset font-size 15");

    assert_eq!(faults(&lines), [("hanjirc:1:20".to_owned(), Kind::Read)]);
    assert_eq!(applied(&lines), [option("font-size", Data::Integer(15))]);
}

#[test]
fn an_escaped_quote_does_not_close() {
    assert_the_fault(r#"set new-tab-folder "~/a\""#, Kind::Read, "\"");
}

#[test]
fn a_quote_in_the_middle_of_a_word_is_a_fault() {
    assert_the_fault("set new-tab-folder ~/my\" work\"", Kind::Read, "\"");
    assert_the_fault("set new-tab-folder \"~/my work\"s", Kind::Read, "s");
}
