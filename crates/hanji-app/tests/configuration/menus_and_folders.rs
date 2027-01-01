#![cfg(test)]

use hanji_configuration::definitions::Order;
use hanji_configuration::menu::MenuEntry;
use hanji_configuration::request::{CameFrom, Effect};
use hanji_lisp::Data;

use crate::world::{World, command_with, is_true, text, word};

const COMMANDS: &str = "
(define-command 'rename-tab (lambda (id) (edit-name id)))
(define-command 'close-tab (lambda (id) (close-tab id)))
(define-command 'open-in (lambda (name folder) (open-tab :folder folder)))";
const TEXT: &str = "폴더를 골라 주세요";
const FOLDERS_ARE_OF_THIS_COMPUTER: &str =
    "다른 폴더는 이 컴퓨터에서만 고를 수 있어요. 이 컴퓨터를 고르고 다시 시도해 주세요";

fn after(body: &str) -> World {
    let mut world = World::with(&format!("{COMMANDS} {}", command_with(body)));
    world.run("go");
    world
}

fn after_on_another_computer(body: &str) -> World {
    let mut world = World::with(&format!("{COMMANDS} {}", command_with(body)));
    world.change_the_view(|view| view.shows_another_computer = true);
    world.run("go");
    world
}

fn what_opened(world: &World) -> Vec<&Effect> {
    let opens = |effect: &&Effect| {
        matches!(
            effect,
            Effect::OpenAMenu { .. } | Effect::OpenTheFolderPanel { .. }
        )
    };
    world.effects.iter().filter(opens).collect()
}

fn item(text: &str, (command, tab): (&str, i64)) -> MenuEntry {
    MenuEntry::Item {
        text: text.to_owned(),
        order: Order {
            command: command.to_owned(),
            arguments: vec![Data::Integer(tab)],
        },
    }
}

#[test]
fn a_menu_opens_with_its_items_and_the_command_goes_on_at_once() {
    let world = after(
        "(set-value! 'seen (show-menu (list (list \"이름 바꾸기\" 'rename-tab 3)
                                            :line
                                            (list \"탭 닫기\" 'close-tab 3))))
         (log-message \"열림\")",
    );

    let entries = vec![
        item("이름 바꾸기", ("rename-tab", 3)),
        MenuEntry::Line,
        item("탭 닫기", ("close-tab", 3)),
    ];
    let came_from = CameFrom::Elsewhere;
    assert_eq!(
        what_opened(&world),
        [&Effect::OpenAMenu { entries, came_from }]
    );
    assert!(is_true(&world.seen()));
    assert_eq!(world.count_in_the_log("열림"), 1);
}

#[test]
fn a_menu_holds_a_title_over_its_items() {
    let world = after("(show-menu (list (list :title \"탭\") (list \"탭 닫기\" 'close-tab 3)))");

    let entries = vec![
        MenuEntry::Title("탭".to_owned()),
        item("탭 닫기", ("close-tab", 3)),
    ];
    let came_from = CameFrom::Elsewhere;
    assert_eq!(
        what_opened(&world),
        [&Effect::OpenAMenu { entries, came_from }]
    );
}

#[test]
fn entries_that_are_not_so_open_no_menu() {
    for (entries, words) in [
        ("(list (list :title))", ": type: "),
        ("(list (list :title 3))", ": type: "),
        ("(list (list :title \"탭\" 'close-tab))", ": type: "),
        ("(list \"탭 닫기\")", ": type: "),
        ("(list (list \"탭 닫기\" 'clsoe-tab 3))", "`close-tab`"),
        ("(list (list \"탭 닫기\" 'close-tab))", ": arguments: "),
        ("'()", ": value: "),
        ("(map (lambda (place) :line) (iota 65))", ": value: "),
    ] {
        let world = after(&format!("(show-menu {entries})"));

        let failure = world.failure();
        assert!(failure.contains(words), "{entries}: {failure}");
        assert_eq!(what_opened(&world), Vec::<&Effect>::new(), "{entries}");
    }
}

#[test]
fn a_menu_holds_1_to_64_entries() {
    for count in [1, 64] {
        let world = after(&format!(
            "(set-value! 'seen
               (show-menu (map (lambda (place) (list \"탭 닫기\" 'close-tab place)) (iota {count}))))"
        ));

        let [Effect::OpenAMenu { entries, .. }] = what_opened(&world)[..] else {
            panic!("{count}: {}", world.failure());
        };
        assert_eq!(entries.len(), count);
        assert!(is_true(&world.seen()));
    }
}

#[test]
fn the_folders_used_before_are_given_as_the_app_keeps_them() {
    let mut world = World::with_the_command("(set-value! 'seen (used-folders))");
    world.change_the_view(|view| {
        view.used_folders = ["~/blog", "~/shop"].map(str::to_owned).to_vec();
    });

    world.run("go");

    assert_eq!(
        world.seen(),
        Data::List(vec![text("~/blog"), text("~/shop")])
    );
}

#[test]
fn a_folder_panel_opens_with_its_text_and_the_command_goes_on_at_once() {
    let world = after(&format!(
        "(set-value! 'seen (choose-folder \"{TEXT}\" 'open-in \"검토\"))"
    ));

    let panel = Effect::OpenTheFolderPanel {
        text: TEXT.to_owned(),
        order: Order {
            command: "open-in".to_owned(),
            arguments: vec![text("검토")],
        },
    };
    assert_eq!(what_opened(&world), [&panel]);
    assert!(is_true(&world.seen()));
    assert_eq!(world.requests(), []);
}

#[test]
fn a_folder_panel_for_a_command_that_does_not_exist_does_not_open() {
    let world = after(&format!("(choose-folder \"{TEXT}\" 'opne-in \"검토\")"));

    let failure = world.failure();
    assert!(failure.contains("`open-in`"), "{failure}");
    assert_eq!(what_opened(&world), Vec::<&Effect>::new());
}

#[test]
fn the_folders_of_another_computer_are_refused_with_a_reason_and_a_notice() {
    let choosing = format!("(choose-folder \"{TEXT}\" 'open-in \"검토\")");
    for call in ["(used-folders)", &choosing] {
        let reason = format!("(set-value! 'seen (refusal-reason {call}))");
        let world = after_on_another_computer(&reason);
        assert_eq!(world.seen(), word("other-computer"), "{call}");
        assert_eq!(what_opened(&world), Vec::<&Effect>::new());

        let world = after_on_another_computer(call);
        assert_eq!(world.notices(), [FOLDERS_ARE_OF_THIS_COMPUTER], "{call}");
    }
}
