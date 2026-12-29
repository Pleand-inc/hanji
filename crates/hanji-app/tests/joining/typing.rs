#![cfg(test)]

use hanji_configuration::pipe::order::Order;
use hanji_configuration::pipe::shape::Point;
use hanji_configuration::pipe::told::{Clipboard, Key, Modifier, Told};
use hanji_protocol::answer::Refusal;
use hanji_protocol::numbers::TabNumber;
use hanji_protocol::screen::{Modes, MouseReports, Screen, ScreenInUse};
use hanji_protocol::tabs::TabChange;
use hanji_protocol::viewer::FromViewer;

use crate::holder_of_a_test::HolderOfATest;
use crate::pressed_keys::{
    ENTER, ESCAPE, LEFT, UP, command, control, letter, letter_key, named, released, repeated, with,
};
use crate::world::{World, cell, no_modes, tab, tabs, with_a_drawer};

const CSI: &str = "\u{1B}[";

fn text(text: &str) -> Clipboard {
    Clipboard::Text(text.to_owned())
}

pub const NO_CHANGE: [&TabChange; 0] = [];

pub fn changes(world: &World) -> Vec<&TabChange> {
    world
        .holder
        .heard
        .iter()
        .filter_map(|message| {
            if let FromViewer::ChangeTabs(asked) = message {
                Some(&asked.change)
            } else {
                None
            }
        })
        .collect()
}

fn with_a_question() -> World {
    let mut world = World::of(tabs(1));
    world.forget();
    world.press_and_let_go(command("v"));
    world.give_the_clipboard(text("하나\n둘\n셋"));
    world
}

fn flags(keyboard_flags: u8) -> Modes {
    Modes {
        keyboard_flags,
        ..no_modes()
    }
}

#[test]
fn escape_closes_a_question_as_its_button_for_nothing_does() {
    let mut world = with_a_question();
    world.press_and_let_go(named(ESCAPE));
    assert_eq!(world.typed(10), "");
    world.type_text("a");
    assert_eq!(world.typed(10), "a");
}

#[test]
fn a_question_stays_open_at_a_letter_a_command_and_the_key_that_quits() {
    let mut world = with_a_question();
    for key in [letter("y"), named(ENTER), command("t"), command("q")] {
        world.press_and_let_go(key);
    }
    assert_eq!(changes(&world), NO_CHANGE);
    assert!(!world.has_told(&Order::End));
    assert!(world.labels().contains(&"붙여넣기"));
    world.press_and_let_go(with(named(ENTER), &[Modifier::Command]));
    assert!(!world.labels().contains(&"붙여넣기"));
    assert_eq!(world.typed(10), "하나\r둘\r셋");
}

#[test]
fn a_question_closes_when_the_window_changes_to_another_holder() {
    let mut world = with_a_question();
    world.holder.number = 2;
    world.end_the_holder();
    world.begin_the_holder();
    world.wait(100);
    world.press_and_let_go(with(named(ENTER), &[Modifier::Command]));
    world.type_text("a");
    assert_eq!(world.typed(10), "a");
}

#[test]
fn an_open_field_takes_a_letter_and_a_bound_key_that_it_uses() {
    let holder = HolderOfATest::with(tabs(1));
    let mut world = World::with(holder, r#"(bind-key "opt+left" 'new-tab)"#);
    world.forget();
    world.press_and_let_go(command("r"));
    world.type_text("ab c");
    world.press_and_let_go(with(named(LEFT), &[Modifier::Option]));
    world.type_text("u");
    world.press_and_let_go(named(ENTER));
    assert_eq!(world.holder.typed_into(10), b"");
    assert_eq!(
        changes(&world),
        [&TabChange::Name {
            tab: TabNumber(1),
            name: "ab uc".to_owned(),
        }]
    );
}

#[test]
fn a_binding_goes_before_the_menu_and_the_program() {
    let holder = HolderOfATest::with(tabs(2));
    let more = r#"(bind-key "cmd+c" 'show 2) (bind-key "ctrl+g" 'show 1)"#;
    let mut world = World::with(holder, more);
    world.show(10, &["word"]);
    world.click(2, (cell(1, 0), &[]));
    world.forget();
    world.press_and_let_go(command("c"));
    assert_eq!(world.shown_tab(), Some(2));
    assert_eq!(world.copied(), [""; 0]);
    world.press_and_let_go(control("g"));
    assert_eq!(world.shown_tab(), Some(1));
    assert_eq!(world.typed(20), "");
}

#[test]
fn a_bound_key_with_option_ends_the_composition_and_runs_its_command() {
    let holder = HolderOfATest::with(tabs(2));
    let mut world = World::with(holder, r#"(bind-key "opt+enter" 'show 2)"#);
    world.forget();
    world.compose("한");
    world.tell_at_once(vec![
        Told::Text("한".to_owned()),
        Told::Composition(String::new()),
        Told::Key(with(named(ENTER), &[Modifier::Option])),
    ]);
    assert_eq!(world.shown_tab(), Some(2));
    assert_eq!(world.typed(10), "한");
}

#[test]
fn a_key_with_command_that_nothing_takes_reaches_no_program() {
    let mut world = World::of(tabs(1));
    world.use_modes(10, flags(31));
    world.forget();
    world.press_and_let_go(command("u"));
    assert_eq!(world.typed(10), "");
}

#[test]
fn a_key_with_control_in_korean_and_an_arrow_reach_the_program_once() {
    let mut world = World::of(tabs(1));
    world.forget();
    world.press_and_let_go(with(letter_key(8, ("ㅊ", "c")), &[Modifier::Control]));
    world.press_and_let_go(named(UP));
    assert_eq!(world.typed(10), format!("\u{3}{CSI}A"));
}

#[test]
fn a_shortcut_is_matched_by_the_latin_letter_of_its_key() {
    let holder = HolderOfATest::with(tabs(2));
    let mut world = World::with(holder, r#"(bind-key "cmd+`" 'show 2)"#);
    world.show(10, &["word"]);
    world.forget();
    for key in [letter_key(17, ("ㅅ", "t")), letter_key(40, ("ㅏ", "t"))] {
        world.press_and_let_go(with(key, &[Modifier::Command]));
        world.holder.refuse_the_last(Refusal::TooManyTabs);
        world.settle();
    }
    assert_eq!(changes(&world).len(), 2);
    world.click(2, (cell(1, 0), &[]));
    world.forget();
    world.press_and_let_go(with(letter_key(8, ("ㅊ", "c")), &[Modifier::Command]));
    assert_eq!(world.copied(), ["word"]);
    world.press_and_let_go(with(letter_key(50, ("₩", "`")), &[Modifier::Command]));
    assert_eq!(world.shown_tab(), Some(2));
}

#[test]
fn a_bound_digit_is_matched_under_each_korean_input_source() {
    for without_a_modifier in ["2", "ㅆ"] {
        let mut world = World::of(tabs(2));
        let two = letter_key(19, (without_a_modifier, "2"));
        world.press_and_let_go(with(two, &[Modifier::Command]));
        assert_eq!(world.shown_tab(), Some(2), "{without_a_modifier}");
    }
}

#[test]
fn caps_lock_changes_no_shortcut() {
    let held = &[Modifier::Command, Modifier::CapsLock];
    let mut world = World::of(tabs(1));
    world.show(10, &["word"]);
    world.click(2, (cell(1, 0), &[]));
    world.forget();
    world.press_and_let_go(with(letter_key(8, ("C", "C")), held));
    assert_eq!(world.copied(), ["word"]);
    world.press_and_let_go(with(letter_key(17, ("T", "T")), held));
    assert!(matches!(changes(&world)[..], [TabChange::Open(_)]));
}

#[test]
fn a_composition_and_the_key_after_it_keep_their_order() {
    let mut world = World::of(tabs(1));
    world.forget();
    world.tell_at_once(vec![
        Told::Composition("ㅎ".to_owned()),
        Told::Composition("하".to_owned()),
        Told::Composition("한".to_owned()),
        Told::Text("한".to_owned()),
        Told::Composition(String::new()),
        Told::Key(named(ENTER)),
    ]);
    assert_eq!(world.typed(10), "한\r");
}

#[test]
fn a_paste_stands_between_the_letters_around_it() {
    let mut world = World::of(tabs(1));
    world.forget();
    world.tell_at_once(vec![
        Told::Key(letter("a")),
        Told::Key(command("v")),
        Told::Key(letter("c")),
    ]);
    assert_eq!(world.holder.typed_into(10), b"a");
    world.give_the_clipboard(text("b"));
    assert_eq!(world.typed(10), "abc");
}

#[test]
fn a_click_comes_after_the_letter_before_it() {
    let mut world = World::of(tabs(1));
    world.use_modes(
        10,
        Modes {
            mouse: MouseReports::Presses,
            ..no_modes()
        },
    );
    world.forget();
    world.press(letter("a"));
    world.click(1, (cell(1, 4), &[]));
    assert_eq!(world.typed(10), format!("a{CSI}M \"%{CSI}M#\"%"));
}

#[test]
fn letters_and_a_paste_during_a_command_go_to_the_terminal_focused_then() {
    let mut world = World::of(tabs(1));
    world.forget();
    world.press_and_let_go(command("t"));
    world.type_text("a");
    world.press_and_let_go(command("v"));
    world.give_the_clipboard(text("ls"));
    assert_eq!(world.holder.typed_into(10), b"als");
    world.press_and_let_go(command("w"));
    assert_eq!(changes(&world).len(), 1);
    world.holder.refuse_the_last(Refusal::TooManyTabs);
    world.settle();
    assert_eq!(changes(&world).len(), 2);
    assert_eq!(world.typed(10), "als");
}

#[test]
fn letters_during_a_command_without_an_end_reach_the_program() {
    let holder = HolderOfATest::with(tabs(1));
    let more = "(define-command 'endless (lambda () (let loop () (loop))))
                (bind-key \"cmd+e\" 'endless)";
    let mut world = World::with(holder, more);
    world.forget();
    world.session.take(Told::Key(command("e")), world.now);
    world.session.take(Told::Key(letter("a")), world.now);
    world.turn();
    world.turn();
    assert_eq!(world.holder.typed_into(10), b"a");
}

#[test]
fn an_inactive_and_a_hidden_window_take_no_key() {
    let mut world = World::of(tabs(1));
    world.forget();
    world.change_the_window(|window| window.is_active = false);
    world.type_text("a");
    world.press_and_let_go(command("t"));
    world.change_the_window(|window| {
        window.is_active = true;
        window.is_visible = false;
    });
    world.type_text("a");
    world.press_and_let_go(named(ENTER));
    world.change_the_window(|window| window.is_visible = true);
    assert_eq!(changes(&world), NO_CHANGE);
    assert_eq!(world.typed(10), "");
}

#[test]
fn repeats_and_the_release_go_to_the_terminal_of_the_press() {
    let mut world = World::of(vec![with_a_drawer(tab(1))]);
    world.use_modes(10, flags(3));
    world.use_modes(11, flags(3));
    world.forget();
    let escape = named(ESCAPE);
    world.press(escape.clone());
    let below = world.session.app.scene.terminals[1].area;
    world.click(1, (cell(1, 0), &[]));
    let in_the_drawer = Point {
        x: below.x + 5.0,
        y: below.y + 5.0,
    };
    world.click(1, (in_the_drawer, &[]));
    world.press(repeated(escape.clone()));
    world.press(released(escape));
    assert_eq!(world.holder.typed_into(11), b"");
    assert_eq!(world.typed(10), format!("{CSI}27u{CSI}27;1:2u{CSI}27;1:3u"));
}

#[test]
fn a_key_that_the_app_took_gives_the_program_neither_a_repeat_nor_a_release() {
    let mut world = World::of(tabs(1));
    world.use_modes(10, flags(3));
    world.forget();
    let hold = |world: &mut World, key: Key| {
        world.press(key.clone());
        world.press(repeated(key.clone()));
        world.press(released(key));
    };
    hold(&mut world, command("t"));
    assert_eq!(changes(&world).len(), 1);
    hold(&mut world, command("0"));
    world.press_and_let_go(command("v"));
    world.give_the_clipboard(text("하나\n둘"));
    hold(&mut world, named(ESCAPE));
    world.holder.refuse_the_last(Refusal::TooManyTabs);
    world.settle();
    hold(&mut world, command("r"));
    hold(&mut world, named(ESCAPE));
    assert_eq!(world.typed(10), "");
}

#[test]
fn the_release_of_a_held_key_is_sent_once_when_another_app_becomes_active() {
    let mut world = World::of(tabs(1));
    world.use_modes(10, flags(3));
    world.forget();
    let escape = named(ESCAPE);
    world.press(escape.clone());
    world.change_the_window(|window| window.is_active = false);
    world.press(repeated(escape.clone()));
    world.press(released(escape));
    assert_eq!(world.typed(10), format!("{CSI}27u{CSI}27;1:3u"));
}

#[test]
fn a_held_letter_is_sent_for_each_repeat() {
    let mut world = World::of(tabs(1));
    world.forget();
    world.press(letter("e"));
    for _ in 0..3 {
        world.press(repeated(letter("e")));
    }
    world.press(released(letter("e")));
    assert_eq!(world.typed(10), "eeee");
}

#[test]
fn a_key_follows_the_flags_of_the_screen_in_use() {
    let mut world = World::of(tabs(1));
    let with_shift = with(named(ENTER), &[Modifier::Shift]);
    world.modes = flags(1);
    let alternate = Screen {
        in_use: ScreenInUse::Alternate,
        ..world.screen_of(10, Vec::new())
    };
    world.show_the_screen(alternate);
    world.forget();
    world.press_and_let_go(with_shift.clone());
    assert_eq!(world.typed(10), format!("{CSI}13;2u"));
    world.use_modes(10, no_modes());
    world.press_and_let_go(with_shift);
    assert_eq!(world.typed(10), "\r");
}

#[test]
fn a_text_without_a_key_goes_to_the_program_or_the_open_field() {
    let mut world = World::of(tabs(1));
    world.forget();
    world.tell(Told::Text("😀".to_owned()));
    world.tell(Told::Text("안녕하세요".to_owned()));
    assert_eq!(world.typed(10), "😀안녕하세요");
    world.press_and_let_go(command("r"));
    world.tell(Told::Text("😀".to_owned()));
    world.press_and_let_go(named(ENTER));
    assert_eq!(world.holder.typed_into(10), b"");
    assert_eq!(
        changes(&world),
        [&TabChange::Name {
            tab: TabNumber(1),
            name: "😀".to_owned(),
        }]
    );
}
