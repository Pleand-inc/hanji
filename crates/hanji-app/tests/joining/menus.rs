#![cfg(test)]

use hanji_app::menus::MenuItem;
use hanji_configuration::pipe::order::{Act, Menu, MenuEntry, MenuLine, Order};
use hanji_configuration::pipe::told::{Modifier, Modifiers, Told};

use crate::holder_of_a_test::HolderOfATest;
use crate::names::field;
use crate::pressed_keys::command;
use crate::world::{World, cell, tabs};

fn menus(world: &World) -> &[Menu] {
    let menus = world.orders.iter().rev().find_map(|order| {
        if let Order::ShowMenus(menus) = order {
            Some(menus)
        } else {
            None
        }
    });
    menus.unwrap()
}

pub fn lines_of_the_menu(world: &World, title: &str) -> Vec<MenuLine> {
    let mut menus = menus(world).iter();
    let found = menus.find(|menu| menu.title == title).unwrap();
    found.lines.clone()
}

fn entries(world: &World) -> Vec<MenuEntry> {
    let lines = menus(world).iter().flat_map(|menu| &menu.lines);
    lines
        .filter_map(|line| {
            if let MenuLine::Entry(entry) = line {
                Some(entry.clone())
            } else {
                None
            }
        })
        .collect()
}

pub fn entry(world: &World, title: &str) -> MenuEntry {
    let mut entries = entries(world).into_iter();
    entries.find(|entry| entry.title == title).unwrap()
}

fn choose(world: &mut World, item: MenuItem) {
    world.tell(Told::Chosen(item.number()));
}

#[test]
fn the_menus_hold_what_the_app_does_itself() {
    let world = World::of(tabs(1));
    let names: Vec<&str> = menus(&world)
        .iter()
        .map(|menu| menu.title.as_str())
        .collect();
    assert_eq!(names, ["hanji", "탭", "편집", "보기", "윈도우"]);
    let titles: Vec<String> = entries(&world).into_iter().map(|held| held.title).collect();
    for title in [
        "설정…",
        "설정 파일 열기",
        "Claude에게 설정 맡기기",
        "종료",
        "복사",
        "붙여넣기",
        "찾기",
        "글자 크게",
        "글자 작게",
        "글자 크기 되돌리기",
        "윈도우 최소화",
        "윈도우 닫기",
        "기본 설정 사용",
        "컴퓨터 선택",
    ] {
        assert!(titles.iter().any(|held| held == title), "{title}");
    }
}

#[test]
fn every_item_of_the_menus_is_in_korean() {
    let world = World::of(Vec::new());
    let entries = entries(&world);
    assert_ne!(entries, []);
    for entry in entries {
        let title = &entry.title;
        assert!(
            title.chars().any(|sign| ('가'..='힣').contains(&sign)),
            "{title}"
        );
    }
}

#[test]
fn an_item_shows_its_key_only_while_that_key_runs_it() {
    let copy = "복사";
    let with_command = Modifiers::of(&[Modifier::Command]);
    let bound_elsewhere = r#"(bind-key "cmd+shift+c" 'copy-again)
        (define-command 'copy-again (lambda () (copy)))"#;
    for (more, key, modifiers) in [
        ("", "c", with_command),
        (r#"(bind-key "cmd+c" 'show 1)"#, "", Modifiers::default()),
        (bound_elsewhere, "c", with_command),
    ] {
        let world = World::with(HolderOfATest::with(tabs(1)), more);
        let shown = entry(&world, copy);
        assert_eq!((shown.key.as_str(), shown.modifiers), (key, modifiers));
    }
}

#[test]
fn the_menu_for_editing_holds_the_item_for_finding() {
    let world = World::of(tabs(1));
    let of_editing = menus(&world).iter().find(|menu| menu.title == "편집");
    let held = MenuLine::Entry(entry(&world, "찾기"));
    assert!(of_editing.unwrap().lines.contains(&held));
}

#[test]
fn the_menu_of_the_app_holds_the_items_for_the_settings() {
    let world = World::of(tabs(1));
    let of_the_app = menus(&world).iter().find(|menu| menu.title == "hanji");
    let with_command = Modifiers::of(&[Modifier::Command]);
    for (title, key, modifiers) in [
        ("설정…", ",", with_command),
        ("설정 파일 열기", "", Modifiers::default()),
        ("Claude에게 설정 맡기기", "", Modifiers::default()),
    ] {
        let held = entry(&world, title);
        assert_eq!((held.key.as_str(), held.modifiers), (key, modifiers));
        assert!(of_the_app.unwrap().lines.contains(&MenuLine::Entry(held)));
    }
}

#[test]
fn the_items_for_the_settings_finding_and_the_size_leave_their_keys_to_the_bindings() {
    let with_command = Modifiers::of(&[Modifier::Command]);
    let of_the_items = [
        ("설정…", ","),
        ("찾기", "f"),
        ("글자 크게", "="),
        ("글자 작게", "-"),
        ("글자 크기 되돌리기", "0"),
    ];
    for (title, key) in of_the_items {
        let bound = format!("(bind-key \"cmd+{key}\" 'show 2)");
        let free = World::with(HolderOfATest::with(tabs(2)), "");
        let mut taken = World::with(HolderOfATest::with(tabs(2)), &bound);
        let size = taken.session.app.fonts.size();

        let shown = [&free, &taken].map(|world| entry(world, title));
        taken.press_and_let_go(command(key));

        let [shown_free, shown_taken] = shown.map(|entry| (entry.key, entry.modifiers));
        assert_eq!(shown_free, (key.to_owned(), with_command));
        assert_eq!(shown_taken, (String::new(), Modifiers::default()));
        assert_eq!(taken.shown_tab(), Some(2), "{title}");
        assert_eq!(field(&taken), None);
        assert!(!taken.session.app.are_the_terminals_covered);
        assert!((taken.session.app.fonts.size() - size).abs() < f32::EPSILON);
    }
}

#[test]
fn an_item_of_each_menu_leaves_its_key_to_the_bindings() {
    let more =
        r#"(bind-key "cmd+," 'show 1) (bind-key "cmd+=" 'show 1) (bind-key "cmd+m" 'show 1)"#;
    let world = World::with(HolderOfATest::with(tabs(1)), more);
    for title in ["설정…", "글자 크게", "윈도우 최소화"] {
        assert_eq!(entry(&world, title).key, "", "{title}");
    }
}

#[test]
fn an_item_without_its_key_still_acts() {
    let more = r#"(bind-key "cmd+c" 'show 1)"#;
    let mut world = World::with(HolderOfATest::with(tabs(1)), more);
    world.show(10, &["word"]);
    world.click(2, (cell(1, 0), &[]));
    world.forget();
    choose(&mut world, MenuItem::Copy);
    assert_eq!(world.copied(), ["word"]);
}

#[test]
fn quitting_ends_the_app_without_a_question() {
    let mut world = World::of(tabs(1));
    world.press_and_let_go(command("q"));
    assert!(world.has_told(&Order::End));
}

#[test]
fn the_items_for_the_window_ask_the_window_program() {
    let cases = [
        (MenuItem::MinimiseTheWindow, Act::MinimiseTheWindow),
        (MenuItem::CloseTheWindow, Act::CloseTheWindow),
        (MenuItem::ListTheEmoji, Act::ListTheEmoji),
    ];
    for (item, act) in cases {
        let mut world = World::of(tabs(1));
        choose(&mut world, item);
        assert!(world.has_told(&Order::Act(act)));
    }
}

#[test]
fn the_keys_for_the_text_change_its_size_and_the_room() {
    let mut world = World::of(tabs(1));
    let size = |world: &World| world.session.app.fonts.size();
    let before = size(&world);
    world.press_and_let_go(command("="));
    assert!(size(&world) > before);
    world.press_and_let_go(command("0"));
    world.press_and_let_go(command("-"));
    assert!(size(&world) < before);
    world.press_and_let_go(command("0"));
    assert!((size(&world) - before).abs() < f32::EPSILON);
}

#[test]
fn the_menu_for_the_view_holds_the_items_for_the_size_of_the_text() {
    let mut world = World::of(tabs(1));
    let size = |world: &World| world.session.app.fonts.size();
    let with_command = Modifiers::of(&[Modifier::Command]);
    let of_the_view = menus(&world).iter().find(|menu| menu.title == "보기");
    let shown: Vec<(&str, &str, Modifiers)> = of_the_view
        .unwrap()
        .lines
        .iter()
        .filter_map(|line| match line {
            MenuLine::Entry(entry) => Some((&*entry.title, &*entry.key, entry.modifiers)),
            MenuLine::Separator => None,
        })
        .collect();
    assert_eq!(
        shown,
        [
            ("명령 찾기", "", Modifiers::default()),
            ("글자 크게", "=", with_command),
            ("글자 작게", "-", with_command),
            ("글자 크기 되돌리기", "0", with_command),
        ]
    );
    let sizes = [
        MenuItem::MakeTheTextLarger,
        MenuItem::MakeTheTextLarger,
        MenuItem::MakeTheTextSmaller,
        MenuItem::GoBackToTheDescribedSize,
    ]
    .map(|item| {
        choose(&mut world, item);
        size(&world)
    });
    assert_eq!(sizes, [15.0, 16.0, 15.0, 14.0]);
}

#[test]
fn an_app_that_starts_with_the_default_configuration_has_a_check_mark_at_its_item() {
    let mut world = World::of(tabs(1));
    world.forget();
    world.start_the_app_again_with_the_default_configuration();
    assert!(entry(&world, "기본 설정 사용").is_checked);
}

#[test]
fn the_item_for_the_default_configuration_keeps_a_check_mark() {
    let title = "기본 설정 사용";
    let mut world = World::of(tabs(1));
    assert!(!entry(&world, title).is_checked);
    choose(&mut world, MenuItem::UseTheDefaultConfiguration);
    assert!(entry(&world, title).is_checked);
    choose(&mut world, MenuItem::UseTheDefaultConfiguration);
    assert!(!entry(&world, title).is_checked);
    world.tell(Told::StartedAgain {
        with_the_default_configuration: true,
    });
    assert!(entry(&world, title).is_checked);
    assert!(world.has_told(&Order::Act(Act::ShowTheWindow)));
}
