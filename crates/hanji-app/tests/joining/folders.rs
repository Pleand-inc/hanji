#![cfg(test)]

use std::path::Path;

use hanji_protocol::answer::Refusal;
use hanji_protocol::tabs::{Opening, Tab, TabChange};

use crate::as_shipped::{FOLDERS, click_the_button};
use crate::holder_of_a_test::HolderOfATest;
use crate::menus_of_commands::{
    SEPARATOR, choose, end_the_panel, last_menu, last_panel, leave_the_menu,
};
use crate::pressed_keys::command;
use crate::typing::{NO_CHANGE, changes};
use crate::world::{World, tab, tabs};

const TITLE: &str = "다른 폴더에서 새 탭";
const ANOTHER: &str = "폴더 고르기…";
const TEXT: &str = "새 탭을 열 폴더를 골라 주세요";
const MILLISECONDS_THAT_A_NOTICE_COVERS_THE_BUTTONS: u64 = 6_000;

fn as_shipped() -> World {
    World::as_shipped(HolderOfATest::with(tabs(1)))
}

fn folders_in_the_menu(world: &mut World) -> Vec<String> {
    world.press_and_let_go(command("o"));
    let menu = last_menu(world).unwrap().into_iter();
    let folders = menu
        .filter_map(|line| line.split_once("  "))
        .map(|(_, folder)| folder.to_owned())
        .collect();
    leave_the_menu(world);
    folders
}

fn line_of(folder: &str) -> String {
    let (_, name) = folder.rsplit_once('/').unwrap();
    format!("{name}  {folder}")
}

fn opens_the_panel(world: &mut World) {
    world.press_and_let_go(command("o"));
    choose(world, ANOTHER);
}

fn asks_for_a_tab_in(world: &mut World, folder: &str) {
    opens_the_panel(world);
    let path = folder.strip_prefix("~/").map_or_else(
        || Path::new(folder).to_owned(),
        |below| world.folder.join(below),
    );
    end_the_panel(world, path.to_str());
}

pub fn is_accepted(world: &mut World) {
    let folder = opening(world).folder;
    let mut tabs = world.holder.tabs.clone();
    let number = u64::try_from(tabs.len()).unwrap() + 1;
    tabs.push(Tab {
        folder,
        ..tab(number)
    });
    world.tell_the_tabs(tabs);
    world.holder.accept_the_last_with(number);
    world.settle();
    world.forget();
}

fn with_tabs_opened_in(folders: &[&str]) -> World {
    let mut world = as_shipped();
    for folder in folders {
        world.forget();
        asks_for_a_tab_in(&mut world, folder);
        is_accepted(&mut world);
    }
    world
}

fn opening(world: &World) -> Opening {
    let [TabChange::Open(opening)] = changes(world)[..] else {
        panic!("{:?}", changes(world));
    };
    opening.clone()
}

fn is_refused_after_the_choice_of(world: &mut World, folder: &str, refusal: Refusal) {
    world.press_and_let_go(command("o"));
    choose(world, &line_of(folder));
    assert_eq!(opening(world).folder, folder);
    world.holder.refuse_the_last(refusal);
    world.settle();
    world.forget();
}

#[test]
fn the_button_opens_a_menu_of_the_folders_with_the_last_one_first() {
    for (folders, menu) in [
        (vec![], vec![TITLE, ANOTHER]),
        (
            vec!["~/shop", "~/blog"],
            vec![TITLE, "blog  ~/blog", "shop  ~/shop", SEPARATOR, ANOTHER],
        ),
    ] {
        let mut world = with_tabs_opened_in(&folders);
        world.wait(MILLISECONDS_THAT_A_NOTICE_COVERS_THE_BUTTONS);
        world.forget();
        click_the_button(&mut world, FOLDERS);
        assert_eq!(last_menu(&world), Some(menu));
        assert_eq!(changes(&world), NO_CHANGE);
    }
}

#[test]
fn a_tab_in_a_folder_of_the_menu_has_the_commands_of_one_that_the_key_opens() {
    let mut world = with_tabs_opened_in(&["~/shop"]);
    world.press_and_let_go(command("t"));
    let by_the_key = opening(&world);
    assert_eq!(by_the_key.folder, "~/");
    assert_eq!(by_the_key.start.program, "claude");
    let resume = by_the_key.resume.clone().unwrap();
    assert!(resume.arguments.iter().any(|word| word == "{session}"));
    is_accepted(&mut world);

    world.press_and_let_go(command("o"));
    choose(&mut world, &line_of("~/shop"));
    let of_the_menu = opening(&world);
    is_accepted(&mut world);

    let in_the_shop = Opening {
        folder: "~/shop".to_owned(),
        ..by_the_key.clone()
    };
    assert_eq!(of_the_menu, in_the_shop);
    world.press_and_let_go(command("t"));
    assert_eq!(opening(&world), by_the_key);
}

#[test]
fn a_menu_that_is_left_opens_no_tab() {
    let mut world = as_shipped();
    world.press_and_let_go(command("o"));
    leave_the_menu(&mut world);
    assert_eq!(changes(&world), NO_CHANGE);
}

#[test]
fn the_panel_begins_at_the_folder_of_the_shown_tab_and_opens_a_tab_in_the_chosen_one() {
    let mut world = with_tabs_opened_in(&["~/shop"]);
    opens_the_panel(&mut world);
    let panel = last_panel(&world).unwrap();
    assert_eq!([&*panel.text, &*panel.button], [TEXT, "열기"]);
    let shop = world.folder.join("shop");
    assert_eq!(Path::new(&panel.begins_at), shop);

    end_the_panel(&mut world, shop.join("api").to_str());

    assert_eq!(opening(&world).folder, "~/shop/api");
    is_accepted(&mut world);
    assert_eq!(folders_in_the_menu(&mut world), ["~/shop/api", "~/shop"]);
}

#[test]
fn the_panel_begins_at_the_home_folder_without_a_tab() {
    let mut world = as_shipped();
    world.tell_the_tabs(Vec::new());
    assert_eq!(world.shown_tab(), None);
    opens_the_panel(&mut world);
    let begins_at = &last_panel(&world).unwrap().begins_at;
    assert_eq!(Path::new(begins_at), world.folder);
}

#[test]
fn a_panel_that_is_cancelled_opens_no_tab_and_keeps_the_folders() {
    let mut world = with_tabs_opened_in(&["~/shop"]);
    opens_the_panel(&mut world);
    end_the_panel(&mut world, None);
    assert_eq!(changes(&world), NO_CHANGE);
    assert_eq!(folders_in_the_menu(&mut world), ["~/shop"]);
}

#[test]
fn a_folder_outside_the_home_folder_is_shown_by_its_path() {
    let mut world = as_shipped();
    world.forget();
    asks_for_a_tab_in(&mut world, "/usr/share");
    assert_eq!(opening(&world).folder, "/usr/share");
    is_accepted(&mut world);
    assert_eq!(folders_in_the_menu(&mut world), ["/usr/share"]);
}

#[test]
fn the_menu_holds_each_of_the_last_ten_folders_once() {
    let folders: Vec<String> = (1..=11).map(|number| format!("~/a{number}")).collect();
    let folders: Vec<&str> = folders.iter().map(String::as_str).collect();
    let mut world = with_tabs_opened_in(&folders);
    let last_ten: Vec<&str> = folders[1..].iter().rev().copied().collect();
    assert_eq!(folders_in_the_menu(&mut world), last_ten);

    let mut world = with_tabs_opened_in(&["~/docs", "~/shop", "~/blog", "~/docs"]);
    assert_eq!(
        folders_in_the_menu(&mut world),
        ["~/docs", "~/blog", "~/shop"]
    );
}

#[test]
fn an_app_that_starts_again_has_the_folders_of_closed_tabs_in_the_same_order() {
    let mut world = with_tabs_opened_in(&["~/shop", "~/blog"]);
    world.tell_the_tabs(tabs(1));
    world.start_the_app_again();
    assert_eq!(folders_in_the_menu(&mut world), ["~/blog", "~/shop"]);
}

#[test]
fn a_folder_that_is_gone_leaves_the_menu_and_the_notice_asks_for_another() {
    let mut world = with_tabs_opened_in(&["~/shop", "~/old"]);
    let before = world.holder.tabs.clone();
    world.wait(MILLISECONDS_THAT_A_NOTICE_COVERS_THE_BUTTONS);
    let is_missing = Refusal::FolderMissing {
        folder: "~/old".to_owned(),
    };
    is_refused_after_the_choice_of(&mut world, "~/old", is_missing);
    let text = "폴더를 열 수 없어요: ~/old. 다른 폴더를 골라 주세요";
    assert_eq!(world.notice(), Some(text));
    assert_eq!(world.session.view().tabs.len(), before.len());
    assert_eq!(folders_in_the_menu(&mut world), ["~/shop"]);
}

#[test]
fn a_folder_stays_in_the_menu_when_the_command_is_not_found() {
    let mut world = with_tabs_opened_in(&["~/shop"]);
    let is_missing = Refusal::CommandMissing {
        program: "claud".to_owned(),
    };
    is_refused_after_the_choice_of(&mut world, "~/shop", is_missing);
    assert_eq!(folders_in_the_menu(&mut world), ["~/shop"]);
}

#[test]
fn a_tab_that_another_viewer_opens_leaves_the_menu_as_it_is() {
    let mut world = with_tabs_opened_in(&["~/shop"]);
    let mut tabs = world.holder.tabs.clone();
    tabs.push(Tab {
        folder: "~/docs".to_owned(),
        ..tab(3)
    });
    world.tell_the_tabs(tabs);
    assert_eq!(folders_in_the_menu(&mut world), ["~/shop"]);
}
