#![cfg(test)]

use hanji_configuration::pipe::order::Order;
use hanji_configuration::pipe::told::Told;
use hanji_protocol::tabs::TabChange;

use super::shown::{open_in, opened_with, shown_in, text_of_the_file};
use crate::menus_of_commands::{choose, end_the_panel, last_menu, last_panel, leave_the_menu};
use crate::pressed_keys::command;
use crate::typing::changes;
use crate::world::{CHOSEN_FOLDER, World, tabs};

const FOLDER: &str = "시작 폴더";
const WHAT_THE_FOLDER_IS_FOR: &str = "새 탭이 여기에서 열려요";
const FONTS: &str = "글꼴";
const ARROW: &str = "›";
const BEFORE: [&str; 2] = ["Menlo", ARROW];

fn families_in_use(world: &World) -> Option<&[String]> {
    world.orders.iter().rev().find_map(|order| {
        if let Order::UseFonts(fonts) = order {
            Some(fonts.families.as_slice())
        } else {
            None
        }
    })
}

fn that_offers_two_fonts() -> World {
    let mut world = opened_with(tabs(1), &[]);
    open_in(&mut world, FONTS);
    assert!(world.has_told(&Order::AskForTheFontsOfOneWidth));
    let families = ["Menlo", "Monaco"].map(str::to_owned);
    world.tell(Told::TheFontsOfOneWidth(families.into()));
    world
}

#[test]
fn the_folder_of_the_panel_is_shown_and_the_next_tab_opens_in_it() {
    let mut world = opened_with(tabs(1), &[]);
    open_in(&mut world, FOLDER);
    let work = world.folder.join("work");
    end_the_panel(&mut world, work.to_str());
    assert_eq!(
        shown_in(&world, FOLDER),
        [WHAT_THE_FOLDER_IS_FOR, "~/work", ARROW]
    );

    world.press_and_let_go(command("t"));
    let [TabChange::Open(opening)] = changes(&world)[..] else {
        panic!("{:?}", changes(&world));
    };
    assert_eq!(opening.folder, "~/work");
}

#[test]
fn a_panel_that_is_cancelled_leaves_the_folder_as_it_was() {
    let mut world = opened_with(tabs(1), &[]);
    open_in(&mut world, FOLDER);
    assert!(last_panel(&world).is_some());
    end_the_panel(&mut world, None);
    assert_eq!(
        shown_in(&world, FOLDER),
        [WHAT_THE_FOLDER_IS_FOR, "~/", ARROW]
    );
    assert_eq!(text_of_the_file(&world, "settings.scm"), CHOSEN_FOLDER);
}

#[test]
fn the_menu_holds_the_fonts_that_the_window_names_and_the_chosen_one_is_in_use() {
    let mut world = that_offers_two_fonts();
    assert_eq!(last_menu(&world), Some(vec!["Menlo", "Monaco"]));
    choose(&mut world, "Monaco");
    assert_eq!(shown_in(&world, FONTS), ["Monaco", ARROW]);
    let with_the_font_of_hangul = ["Monaco", "Apple SD Gothic Neo"].map(str::to_owned);
    assert_eq!(
        families_in_use(&world),
        Some(with_the_font_of_hangul.as_slice())
    );
}

#[test]
fn a_menu_of_the_fonts_that_is_left_changes_nothing() {
    let mut world = that_offers_two_fonts();
    leave_the_menu(&mut world);
    assert_eq!(shown_in(&world, FONTS), BEFORE);
    assert_eq!(text_of_the_file(&world, "settings.scm"), CHOSEN_FOLDER);
}

#[test]
fn fonts_that_nobody_waits_for_open_no_menu() {
    let mut world = opened_with(tabs(1), &[]);
    let families = vec!["Monaco".to_owned()];
    world.tell(Told::TheFontsOfOneWidth(families));
    assert_eq!(last_menu(&world), None);
}
