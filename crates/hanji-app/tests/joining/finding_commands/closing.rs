#![cfg(test)]

use hanji_app::menus::{CommandForTabs, MenuItem};
use hanji_configuration::pipe::order::{Act, Order};
use hanji_configuration::pipe::told::{Clipboard, Told};
use hanji_protocol::answer::{Refusal, WouldStop};
use hanji_protocol::tabs::TabChange;

use super::palette::{
    is_open, key_of_the_palette, opened_over, opened_with_the_init, press_the_key_of_the_palette,
    text_of_the_field, write,
};
use crate::attention::{click_the_notification, permission};
use crate::menus_of_commands::{last_menu, last_panel};
use crate::names::field;
use crate::pressed_keys::{ESCAPE, TAB, command, control, named};
use crate::settings::shown::{are_open, started_with};
use crate::typing::{NO_CHANGE, changes};
use crate::world::{World, tab, tabs, with_a_drawer};

fn asks_for_one_tab(world: &World) -> bool {
    matches!(changes(world)[..], [TabChange::Open(_)])
}

fn that_goes_on_with(after_the_opening: &str) -> World {
    let init = format!(
        "(define-command 'slow (lambda () (begin (open-command-palette) {after_the_opening})))
         (bind-key \"cmd+e\" 'slow)"
    );
    let mut world = started_with(tabs(1), &[("init.scm", &init)]);
    world.press_and_let_go(command("e"));
    assert!(is_open(&world));
    world
}

fn with_an_opening_that_comes_after_the_palette(opens: &str) -> World {
    let mut world = that_goes_on_with(&format!("(name-tab 1 \"결제\") {opens}"));
    world.holder.accept_the_last();
    world.settle();
    world
}

#[test]
fn escape_and_the_key_that_opened_it_close_the_palette_and_run_nothing() {
    for key in [named(ESCAPE), key_of_the_palette()] {
        let mut world = opened_over(tabs(1));
        write(&mut world, "탭");

        world.press_and_let_go(key);

        assert!(!is_open(&world));
        assert_eq!(changes(&world), NO_CHANGE);
        assert_eq!(world.typed(10), "");
        press_the_key_of_the_palette(&mut world);
        assert_eq!(text_of_the_field(&world), "");
    }
}

#[test]
fn a_key_of_the_configuration_or_of_the_menu_closes_the_palette_and_does_what_it_does() {
    let mut bound = opened_over(tabs(1));
    bound.press_and_let_go(command("t"));
    assert!(!is_open(&bound) && asks_for_one_tab(&bound));

    let mut of_the_menu = opened_over(tabs(1));
    of_the_menu.press_and_let_go(command("f"));
    of_the_menu.type_text("error");
    assert!(!is_open(&of_the_menu));
    assert_eq!(text_of_the_field(&of_the_menu), "error");
}

#[test]
fn what_a_command_of_before_opens_takes_the_place_of_the_palette() {
    let opens = with_an_opening_that_comes_after_the_palette;
    let menu = opens("(show-menu (list (list \"새 탭\" 'new-tab)))");
    let panel = opens("(choose-folder \"폴더\" 'open-tab-in)");
    let find_bar = opens("(open-find)");
    let settings = opens("(open-settings)");
    let name = opens("(edit-name 1)");

    assert!(last_menu(&menu).is_some());
    assert!(last_panel(&panel).is_some());
    assert!(field(&find_bar).is_some());
    assert!(are_open(&settings));
    assert!(field(&name).is_some());
    for world in [&menu, &panel, &find_bar, &settings, &name] {
        assert!(!is_open(world));
    }
}

#[test]
fn a_question_that_comes_closes_the_palette_and_takes_the_keys() {
    let mut world = that_goes_on_with("(close-tab 1)");

    world
        .holder
        .refuse_the_last(Refusal::NeedsConfirmation(WouldStop::TheAgent));
    world.settle();
    world.type_text("a");

    assert!(!is_open(&world));
    assert!(world.labels().contains(&"취소"));
    assert_eq!(world.typed(10), "");
}

#[test]
fn the_items_for_a_field_act_on_the_palette_and_another_item_closes_it() {
    let mut world = opened_over(tabs(1));
    let choose = |world: &mut World, item: MenuItem| world.tell(Told::Chosen(item.number()));

    choose(&mut world, MenuItem::Paste);
    world.give_the_clipboard(Clipboard::Text("탭".to_owned()));
    assert_eq!(text_of_the_field(&world), "탭");
    world.type_text("a");
    world.press_and_let_go(command("a"));
    choose(&mut world, MenuItem::Copy);
    assert_eq!(world.copied(), ["탭a"]);
    choose(&mut world, MenuItem::ListTheEmoji);
    assert!(world.has_told(&Order::Act(Act::ListTheEmoji)));
    assert!(is_open(&world));
    choose(&mut world, MenuItem::ForTabs(CommandForTabs::OpenOne));

    assert!(!is_open(&world) && asks_for_one_tab(&world));
}

#[test]
fn what_opens_the_palette_closes_an_open_one_by_the_item_and_by_another_key() {
    let another_key = "(define-command 'mine (lambda () (open-command-palette)))
        (bind-key \"cmd+e\" 'mine)";
    let by_the_item = |world: &mut World| {
        world.tell(Told::Chosen(MenuItem::FindACommand.number()));
    };
    let by_another_key = |world: &mut World| world.press_and_let_go(command("e"));
    let ways: [fn(&mut World); 2] = [by_the_item, by_another_key];
    for closes in ways {
        let mut world = opened_with_the_init(tabs(1), another_key);

        closes(&mut world);
        assert!(!is_open(&world));
        closes(&mut world);
        assert!(is_open(&world));
    }
}

#[test]
fn the_drawer_has_the_keyboard_again_after_the_palette() {
    let mut world = started_with(vec![with_a_drawer(tab(1))], &[]);
    let in_the_drawer = world.in_the_drawer(1, 1);
    world.click(1, (in_the_drawer, &[]));

    press_the_key_of_the_palette(&mut world);
    assert!(is_open(&world));
    world.press_and_let_go(named(ESCAPE));
    world.type_text("a");

    assert_eq!(world.holder.typed_into(10), b"");
    assert_eq!(world.typed(11), "a");
}

#[test]
fn a_click_on_a_notification_closes_the_palette_and_shows_its_tab() {
    let mut world = started_with(tabs(2), &[]);
    world.report(20, permission());
    press_the_key_of_the_palette(&mut world);
    assert!(is_open(&world));

    click_the_notification(&mut world);
    world.type_text("y");

    assert!(!is_open(&world));
    assert_eq!(world.shown_tab(), Some(2));
    assert_eq!(world.typed(20), "y");
}

#[test]
fn a_key_that_nothing_takes_changes_nothing() {
    let mut world = opened_over(tabs(1));
    write(&mut world, "탭");
    let before = world.labels().join(", ");

    for key in [control("c"), named(TAB)] {
        world.press_and_let_go(key);
    }

    assert_eq!(world.labels().join(", "), before);
    assert_eq!(text_of_the_field(&world), "탭");
    assert_eq!(world.typed(10), "");
}
