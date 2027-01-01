#![cfg(test)]

use hanji_app::menus::MenuItem;
use hanji_configuration::pipe::order::{Act, Order};
use hanji_configuration::pipe::told::{Clipboard, Modifier, Told};
use hanji_protocol::answer::{Refusal, WouldStop};
use hanji_protocol::screen::Modes;
use hanji_protocol::tabs::TabChange;

use crate::elsewhere::world_with_others::WorldWithOthers;
use crate::finding::searched::find;
use crate::finding_commands::palette::{
    CLOSES, DRAWER, NEW_TAB, TAB_AFTER, click_the_row, is_open, opened_over,
    press_the_key_of_the_palette, text_of_the_field,
};
use crate::finding_commands::pressing::on_the_terminal_under_the_palette;
use crate::holder_of_a_test::HolderOfATest;
use crate::keys_of_the_fields::{in_each_field, shown, write};
use crate::names::{field, names_asked_for};
use crate::pressed_keys::{BACKSPACE, ENTER, ESCAPE, LEFT, command, letter, named, released, with};
use crate::renaming::double_click_at;
use crate::typing::{NO_CHANGE, changes};
use crate::world::{World, cell, no_modes, row_of_the_list, tabs};

const RENAMES: &str = "탭 이름 바꾸기";
const OTHER: &str = "맥 스튜디오";

fn text(holds: &str) -> Clipboard {
    Clipboard::Text(holds.to_owned())
}

fn that_names_the_first_of(count: u64, name: &str) -> World {
    let mut world = World::of(tabs(count));
    world.press_and_let_go(command("r"));
    write(&mut world, name);
    world
}

fn choose_to_paste(world: &mut World) {
    world.tell(Told::Chosen(MenuItem::Paste.number()));
}

fn click_beside_the_palette(world: &mut World) {
    let point = on_the_terminal_under_the_palette(world);
    world.click(1, (point, &[]));
}

fn paste_and_press_enter(world: &mut World) {
    world.press_and_let_go(command("v"));
    world.press_and_let_go(named(ENTER));
}

#[test]
fn letters_and_keys_act_behind_the_pasted_text_in_each_field() {
    in_each_field("", |name, world| {
        write(world, "1");
        world.press_and_let_go(command("v"));
        world.type_text("2");
        world.confirm("3");
        world.press_and_let_go(named(LEFT));
        world.press_and_let_go(named(LEFT));
        world.press_and_let_go(named(BACKSPACE));
        world.give_the_clipboard(text("ab"));
        assert_eq!(shown(world), "1a[]23", "{name}");
        assert_eq!(world.typed(10), "", "{name}");
    });
}

#[test]
fn enter_right_after_a_paste_keeps_the_name_with_the_pasted_text() {
    let mut world = that_names_the_first_of(1, "fix ");
    paste_and_press_enter(&mut world);
    assert_eq!(changes(&world), NO_CHANGE);
    world.give_the_clipboard(text("the login"));
    assert_eq!(names_asked_for(&world), ["fix the login"]);
    assert_eq!(field(&world), None);
}

#[test]
fn a_key_that_the_field_does_not_take_waits_as_the_others_do() {
    let mut world = opened_over(tabs(1));
    paste_and_press_enter(&mut world);
    world.press_and_let_go(command("t"));
    assert_eq!(changes(&world), NO_CHANGE);
    world.give_the_clipboard(text(DRAWER));
    world.holder.accept_the_last();
    world.settle();
    assert!(matches!(
        changes(&world)[..],
        [TabChange::OpenDrawer { .. }, TabChange::Open(_)]
    ));
}

#[test]
fn what_follows_the_enter_of_a_pasted_command_goes_to_the_program() {
    let mut world = opened_over(tabs(1));
    paste_and_press_enter(&mut world);
    world.type_text("ls");
    paste_and_press_enter(&mut world);
    world.give_the_clipboard(text(TAB_AFTER));
    world.give_the_clipboard(text(" -la"));
    assert_eq!(world.typed(10), "ls -la\r");
}

#[test]
fn a_field_that_a_pasted_command_opens_takes_what_follows() {
    let mut world = opened_over(tabs(1));
    paste_and_press_enter(&mut world);
    world.type_text("ab");
    world.press_and_let_go(named(ENTER));
    world.give_the_clipboard(text(RENAMES));
    assert_eq!(names_asked_for(&world), ["ab"]);
    assert_eq!(world.typed(10), "");
}

#[test]
fn two_pastes_stand_in_their_order_in_each_field() {
    in_each_field("", |name, world| {
        write(world, "");
        world.press_and_let_go(command("v"));
        world.confirm("-");
        choose_to_paste(world);
        world.confirm("+");
        world.give_the_clipboard(text("a"));
        world.type_text("1");
        world.give_the_clipboard(text("b"));
        assert_eq!(shown(world), "a-b+1[]", "{name}");
    });
}

#[test]
fn a_cut_between_two_pastes_gives_the_second_what_it_cut() {
    let mut world = World::of(tabs(1));
    find(&mut world, "1");
    world.forget();
    for key in ["v", "a", "x", "v"] {
        world.press_and_let_go(command(key));
    }
    world.give_the_clipboard(text("a"));
    assert_eq!(shown(&world), "[]");
    let at_the_clipboard: Vec<&str> = world
        .orders
        .iter()
        .filter_map(|order| {
            if let Order::WriteTheClipboard { text, .. } = order {
                Some(text.as_str())
            } else if let Order::ReadTheClipboard { .. } = order {
                Some("asks")
            } else {
                None
            }
        })
        .collect();
    assert_eq!(at_the_clipboard, ["asks", "1a", "asks"]);
}

#[test]
fn what_is_chosen_in_the_menu_after_a_paste_waits_for_it() {
    let mut world = World::of(tabs(1));
    find(&mut world, "1");
    world.forget();
    for key in ["v", "a"] {
        world.press_and_let_go(command(key));
    }
    for item in [MenuItem::Copy, MenuItem::ListTheEmoji] {
        world.tell(Told::Chosen(item.number()));
    }
    let lists = Order::Act(Act::ListTheEmoji);
    assert!(!world.has_told(&lists));
    world.give_the_clipboard(text("a"));
    assert_eq!(world.copied(), ["1a"]);
    assert!(world.has_told(&lists));
}

#[test]
fn enter_does_nothing_behind_a_paste_that_brought_no_text() {
    for nothing in [
        Clipboard::NeitherTextNorFiles,
        Clipboard::MoreThanAskedFor,
        text("\nls"),
    ] {
        let mut world = that_names_the_first_of(1, "a");
        paste_and_press_enter(&mut world);
        world.type_text("b");
        world.give_the_clipboard(nothing.clone());
        assert_eq!(shown(&world), "ab[]");
        assert_eq!(changes(&world), NO_CHANGE);

        let mut world = opened_over(tabs(1));
        paste_and_press_enter(&mut world);
        world.type_text("b");
        world.give_the_clipboard(nothing);
        assert_eq!(text_of_the_field(&world), "b");
        assert_eq!(changes(&world), NO_CHANGE);
    }
}

#[test]
fn a_notice_says_that_the_clipboard_gave_no_text() {
    let in_a_terminal: fn() -> World = || World::of(tabs(1));
    let in_a_field = || opened_over(tabs(1));
    for (opened, holds) in [
        (in_a_terminal, Clipboard::NeitherTextNorFiles),
        (in_a_field, Clipboard::NeitherTextNorFiles),
        (in_a_field, text("\nls")),
    ] {
        let mut world = opened();
        world.press_and_let_go(command("v"));
        assert_eq!(world.notice(), None);
        world.give_the_clipboard(holds);
        assert_eq!(
            world.notice(),
            Some("클립보드에서 붙여넣을 글을 찾지 못했어요. 글을 복사하고 다시 붙여넣어 주세요")
        );
    }
}

#[test]
fn a_syllable_goes_on_behind_the_pasted_text() {
    let mut world = World::of(tabs(1));
    find(&mut world, "");
    world.press_and_let_go(command("v"));
    world.compose("ㅎ");
    world.compose("하");
    world.give_the_clipboard(text("a"));
    assert_eq!(text_of_the_field(&world), "a하");
    world.compose("한");
    world.confirm("한");
    assert_eq!(shown(&world), "a한[]");
}

#[test]
fn a_syllable_goes_on_in_the_program_behind_a_key_that_closes_the_field() {
    let mut world = opened_over(tabs(1));
    paste_and_press_enter(&mut world);
    world.compose("ㅎ");
    world.compose("하");
    world.give_the_clipboard(text(TAB_AFTER));
    assert!(!is_open(&world));
    world.compose("한");
    world.confirm("한");
    assert_eq!(world.typed(10), "한");
}

fn that_finds_a_and_asks_after(keys: impl FnOnce(&mut World)) -> World {
    let closes = "(define-command 'close-the-tab-beside (lambda () (close-tab 2)))
(bind-key \"cmd+e\" 'close-the-tab-beside)";
    let mut world = World::with(HolderOfATest::with(tabs(2)), closes);
    find(&mut world, "a");
    world.press_and_let_go(command("e"));
    keys(&mut world);
    let needs_an_answer = Refusal::NeedsConfirmation(WouldStop::TheAgent);
    world.holder.refuse_the_last(needs_an_answer);
    world.settle();
    world.holder.heard.clear();
    world
}

fn asks_a_question(world: &World) -> bool {
    world.labels().contains(&"취소")
}

#[test]
fn what_waited_does_nothing_where_a_question_stands_when_the_clipboard_is_told() {
    let mut world = that_finds_a_and_asks_after(|world| {
        world.press_and_let_go(command("v"));
        world.press_and_let_go(with(named(ENTER), &[Modifier::Command]));
        world.confirm("c");
    });
    assert!(asks_a_question(&world));

    world.give_the_clipboard(text("b"));

    assert!(asks_a_question(&world));
    assert_eq!(changes(&world), NO_CHANGE);
    assert_eq!(shown(&world), "ab[]");
}

#[test]
fn a_key_that_is_pressed_at_a_question_goes_to_it_at_once() {
    let mut world = that_finds_a_and_asks_after(|world| {
        world.press_and_let_go(command("v"));
    });
    world.press_and_let_go(letter("n"));
    world.press_and_let_go(named(ESCAPE));
    assert!(!asks_a_question(&world));

    world.give_the_clipboard(text("b"));

    assert_eq!(shown(&world), "ab[]");
}

#[test]
fn a_syllable_that_a_question_ended_behind_a_paste_keeps_nothing_from_the_next() {
    let mut world = that_finds_a_and_asks_after(|world| {
        world.press_and_let_go(command("v"));
        world.compose("하");
    });
    world.confirm("하");
    world.give_the_clipboard(text("b"));
    world.press_and_let_go(named(ESCAPE));
    world.compose("한");
    world.confirm("한");
    assert_eq!(shown(&world), "ab한[]");
}

#[test]
fn a_syllable_after_a_click_goes_to_the_program_while_the_clipboard_is_read() {
    let mut world = opened_over(tabs(1));
    world.press_and_let_go(command("v"));
    world.compose("하");
    click_beside_the_palette(&mut world);
    world.confirm("하");
    world.compose("한");
    world.confirm("한");
    assert_eq!(world.typed(10), "한");
}

#[test]
fn the_name_is_kept_after_the_person_went_to_another_app() {
    let mut world = that_names_the_first_of(1, "a");
    paste_and_press_enter(&mut world);
    world.change_the_window(|window| window.is_active = false);
    world.give_the_clipboard(text("b"));
    assert_eq!(names_asked_for(&world), ["ab"]);
}

#[test]
fn a_click_runs_the_command_under_it_and_the_pasted_one_does_not_run() {
    let mut world = opened_over(tabs(1));
    paste_and_press_enter(&mut world);
    click_the_row(&mut world, DRAWER);
    assert!(matches!(
        changes(&world)[..],
        [TabChange::OpenDrawer { .. }]
    ));
    world.give_the_clipboard(text(NEW_TAB));
    assert_eq!(changes(&world).len(), 1);
}

#[test]
fn a_paste_goes_into_no_field_that_was_opened_after_it() {
    for row in [1, 0] {
        let mut world = that_names_the_first_of(2, "a");
        world.press_and_let_go(command("v"));
        world.type_text("b");
        world.click(1, (cell(1, 0), &[]));
        double_click_at(&mut world, row_of_the_list(row));
        let before = shown(&world);
        world.give_the_clipboard(text("a"));
        assert_eq!(shown(&world), before);
        assert_eq!(
            (world.typed(10), world.typed(20)),
            (String::new(), String::new())
        );
    }
}

#[test]
fn a_paste_for_the_name_of_an_organization_does_not_go_into_the_code() {
    let mut others = WorldWithOthers::of(&[]);
    others.open_the_list();
    others.press("조직 만들기");
    others.world.press_and_let_go(command("v"));
    others.world.type_text("b");
    others.press("취소");
    others.open_the_list();
    others.press("코드 입력");
    others.world.give_the_clipboard(text("a"));
    assert_eq!(shown(&others.world), "[]");
}

#[test]
fn letters_after_a_click_beside_the_palette_go_to_the_program_at_once() {
    let mut world = opened_over(tabs(1));
    world.press_and_let_go(command("v"));
    world.type_text("a");
    click_beside_the_palette(&mut world);
    assert!(!is_open(&world));
    world.type_text("c");
    assert_eq!(world.typed(10), "c");
    world.give_the_clipboard(text("b"));
    assert_eq!(world.typed(10), "");
}

#[test]
fn a_syllable_that_was_begun_behind_a_paste_ends_with_its_field() {
    let mut world = opened_over(tabs(1));
    world.press_and_let_go(command("v"));
    world.compose("하");
    world.forget();
    click_beside_the_palette(&mut world);
    assert!(world.has_told(&Order::EndTheComposition));
    world.confirm("하");
    assert_eq!(world.typed(10), "");
}

#[test]
fn a_pasted_command_does_not_run_on_another_computer() {
    let mut others = WorldWithOthers::as_shipped(&[OTHER]);
    others.puts_a_screen(OTHER, (10, &[OTHER]));
    others.choose(OTHER);
    press_the_key_of_the_palette(&mut others.world);
    assert!(is_open(&others.world));
    paste_and_press_enter(&mut others.world);
    others.wait_until("the other computer", |others| others.shows(OTHER));
    others.world.give_the_clipboard(text(CLOSES));
    assert!(is_open(&others.world));
    assert_eq!(text_of_the_field(&others.world), "");
}

#[test]
fn a_paste_stays_while_the_holder_is_lost() {
    let mut world = opened_over(tabs(1));
    world.press_and_let_go(command("v"));
    world.type_text("b");
    world.end_the_holder();
    world.give_the_clipboard(text("a"));
    assert_eq!(text_of_the_field(&world), "ab");
}

fn that_hears_each_phase_of_a_key(mut world: World) -> World {
    let modes = Modes {
        keyboard_flags: 11,
        ..no_modes()
    };
    world.use_modes(10, modes);
    world
}

fn press_two_keys_and_go_to_another_app(world: &mut World) {
    world.press_and_let_go(letter("a"));
    world.press(letter("b"));
    world.change_the_window(|window| window.is_active = false);
}

#[test]
fn keys_that_waited_are_let_go_as_they_are_without_a_paste() {
    let mut without = that_hears_each_phase_of_a_key(World::of(tabs(1)));
    press_two_keys_and_go_to_another_app(&mut without);

    let mut world = that_hears_each_phase_of_a_key(opened_over(tabs(1)));
    paste_and_press_enter(&mut world);
    press_two_keys_and_go_to_another_app(&mut world);
    world.give_the_clipboard(text(TAB_AFTER));

    let typed = world.typed(10);
    assert_eq!(typed, without.typed(10));
    assert_eq!(typed.matches("\u{1b}[").count(), 4, "{typed:?}");
}

#[test]
fn a_key_that_was_pressed_before_the_paste_is_let_go_at_once() {
    let mut world = that_hears_each_phase_of_a_key(World::of(tabs(1)));
    world.press(letter("a"));
    find(&mut world, "");
    world.press_and_let_go(command("v"));
    world.forget_the_messages();
    world.press(released(letter("a")));
    assert_ne!(world.typed(10), "");
}
