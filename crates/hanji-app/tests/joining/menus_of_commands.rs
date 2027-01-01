#![cfg(test)]

use hanji_configuration::pipe::order::{FolderPanel, LineToChoose, Order};
use hanji_configuration::pipe::shape::Point;
use hanji_configuration::pipe::told::{Button, Clipboard, Mouse, MousePhase, Told};
use hanji_protocol::numbers::TabNumber;
use hanji_protocol::tabs::{Tab, TabChange};
use hanji_protocol::terminal::{BlockedBy, Status, StatusRecord};

use crate::as_shipped::{FOLDERS, click_the_button};
use crate::attention::blocked_by;
use crate::drawn::{PLAIN_WINDOW, described};
use crate::holder_of_a_test::HolderOfATest;
use crate::pressed_keys::{ENTER, command, named};
use crate::typing::{NO_CHANGE, changes};
use crate::world::{
    CORNER_OF_THE_TERMINALS, LONGEST_WAIT_FOR_THE_ELEMENTS, World, row_of_the_list, tabs,
};

pub const SEPARATOR: &str = "—";
const DOWN: u16 = 0x7D;
const ON_THE_TAB_BAR: Point = Point { x: 50.0, y: 15.0 };
const LINES_PRINTED_UNDER_THE_MENU: usize = 10;
const COMMANDS: &str = r#"
(define-command 'close (lambda (id) (close-tab id)))
(define-command 'open-in (lambda (folder) (open-tab :folder folder)))
(define (offer)
  (show-menu (list (list "이름 바꾸기" 'rename 2) :line (list "탭 닫기" 'close 2))))
(define (choose-one) (choose-folder "폴더를 골라 주세요" 'open-in))
(define-command 'offer offer)
(define-command 'offer-under-a-title
  (lambda () (show-menu (list (list :title "다른 폴더에서 새 탭") (list "탭 닫기" 'close 2)))))
(define-command 'choose-one choose-one)
(define-command 'offer-and-read (lambda () (begin (offer) (reload-configuration))))
(define-command 'choose-and-read (lambda () (begin (choose-one) (reload-configuration))))
(bind-key "cmd+o" 'offer)
(bind-key "cmd+e" 'offer-under-a-title)
(bind-key "cmd+p" 'choose-one)
(bind-key "cmd+y" 'offer-and-read)
(bind-key "cmd+u" 'choose-and-read)"#;
const BUTTON_THAT_OFFERS: &str = "(row (row :width 100 :on-click '(offer) (text \"열기\")))";
const ROWS_THAT_OFFER: &str = "
(scroll (map (lambda (tab)
               (row :height 20 :label (get tab :name) :on-secondary-click '(offer)
                 (text (get tab :name))))
             (get view :tabs)))";

fn number_and_lines(world: &World) -> Option<(u32, &[LineToChoose])> {
    world.orders.iter().rev().find_map(|order| {
        if let Order::OpenAMenu { number, lines, .. } = order {
            Some((*number, lines.as_slice()))
        } else {
            None
        }
    })
}

pub fn last_menu(world: &World) -> Option<Vec<&str>> {
    let (_, lines) = number_and_lines(world)?;
    let texts = lines.iter().map(|line| match line {
        LineToChoose::Separator => SEPARATOR,
        LineToChoose::Item(text) | LineToChoose::Title(text) => text,
    });
    Some(texts.collect())
}

pub fn point_of_the_last_menu(world: &World) -> Option<Point> {
    world.orders.iter().rev().find_map(|order| {
        if let Order::OpenAMenu { point, .. } = order {
            Some(*point)
        } else {
            None
        }
    })
}

pub fn choose(world: &mut World, text: &str) {
    let (number, _) = number_and_lines(world).unwrap();
    let place = last_menu(world)
        .unwrap()
        .iter()
        .position(|line| *line == text);
    world.tell(Told::TheMenuEnded {
        number,
        chosen_line: Some(u32::try_from(place.unwrap()).unwrap()),
    });
}

pub fn leave_the_menu(world: &mut World) {
    if let Some((number, _)) = number_and_lines(world) {
        world.tell(Told::TheMenuEnded {
            number,
            chosen_line: None,
        });
    }
}

pub fn last_panel(world: &World) -> Option<&FolderPanel> {
    world.orders.iter().rev().find_map(|order| {
        if let Order::OpenTheFolderPanel(panel) = order {
            Some(panel)
        } else {
            None
        }
    })
}

pub fn end_the_panel(world: &mut World, folder: Option<&str>) {
    let number = last_panel(world).unwrap().number;
    world.tell(Told::TheFolderPanelEnded {
        number,
        folder: folder.map(str::to_owned),
    });
}

pub fn closed(world: &World) -> Vec<u32> {
    world
        .orders
        .iter()
        .filter_map(|order| {
            if let Order::CloseWhatIsOpen { number } = order {
                Some(*number)
            } else {
                None
            }
        })
        .collect()
}

pub fn click_secondarily(world: &mut World, point: Point) {
    for phase in [MousePhase::Press, MousePhase::Release] {
        let mouse = world.mouse((phase, 1), point);
        world.tell(Told::Mouse(Mouse {
            button: Button::Right,
            ..mouse
        }));
    }
}

fn that_offers(tabs: Vec<Tab>) -> World {
    let mut world = described(
        (tabs, COMMANDS),
        [PLAIN_WINDOW, BUTTON_THAT_OFFERS, ROWS_THAT_OFFER],
    );
    world.forget();
    world
}

fn after_the_key(key: &str) -> World {
    let mut world = that_offers(tabs(2));
    world.press_and_let_go(command(key));
    world
}

#[test]
fn a_menu_of_a_click_stands_at_the_pointer() {
    let mut world = that_offers(tabs(3));
    world.click(1, (ON_THE_TAB_BAR, &[]));
    assert_eq!(point_of_the_last_menu(&world), Some(ON_THE_TAB_BAR));
    leave_the_menu(&mut world);
    click_secondarily(&mut world, row_of_the_list(2));
    assert_eq!(point_of_the_last_menu(&world), Some(row_of_the_list(2)));
}

#[test]
fn a_menu_of_a_key_or_of_voice_over_stands_at_the_corner_of_the_terminals() {
    let mut world = that_offers(tabs(3));
    world.wait(LONGEST_WAIT_FOR_THE_ELEMENTS);
    let row = world.told_number_of("탭 3");
    world.move_to((row_of_the_list(0), &[]));

    world.press_and_let_go(command("o"));
    assert_eq!(
        point_of_the_last_menu(&world),
        Some(CORNER_OF_THE_TERMINALS)
    );
    leave_the_menu(&mut world);
    world.forget();
    world.tell(Told::AskedForTheMenuOf(row));
    assert_eq!(
        point_of_the_last_menu(&world),
        Some(CORNER_OF_THE_TERMINALS)
    );
}

#[test]
fn a_title_stands_in_the_menu_and_runs_no_command() {
    let mut world = after_the_key("e");
    let (_, lines) = number_and_lines(&world).unwrap();
    assert_eq!(
        lines,
        [
            LineToChoose::Title("다른 폴더에서 새 탭".to_owned()),
            LineToChoose::Item("탭 닫기".to_owned()),
        ]
    );

    choose(&mut world, "다른 폴더에서 새 탭");

    assert_eq!(changes(&world), NO_CHANGE);
}

#[test]
fn the_chosen_item_alone_runs_its_command() {
    let mut world = after_the_key("o");
    assert_eq!(
        last_menu(&world),
        Some(vec!["이름 바꾸기", SEPARATOR, "탭 닫기"])
    );
    assert_eq!(changes(&world), NO_CHANGE);

    choose(&mut world, "탭 닫기");

    let closes_the_second = TabChange::Close {
        tab: TabNumber(2),
        is_confirmed: false,
    };
    assert_eq!(changes(&world), [&closes_the_second]);
}

#[test]
fn a_menu_that_is_left_runs_nothing_and_the_next_key_runs_its_command() {
    let mut world = after_the_key("o");
    leave_the_menu(&mut world);
    assert_eq!(changes(&world), NO_CHANGE);
    world.forget();
    world.press_and_let_go(command("p"));
    assert!(last_panel(&world).is_some());
}

#[test]
fn no_program_gets_a_key_under_an_open_menu() {
    let mut world = after_the_key("o");
    world.type_text("a");
    world.press_and_let_go(named(DOWN));
    world.press_and_let_go(named(ENTER));
    assert_eq!(world.typed(10), "");
    leave_the_menu(&mut world);
    world.type_text("b");
    assert_eq!(world.typed(10), "b");
}

#[test]
fn an_agent_prints_and_a_row_gets_its_mark_under_an_open_menu() {
    let mut world = World::as_shipped(HolderOfATest::with(tabs(2)));
    world.wait(6_000);
    click_the_button(&mut world, FOLDERS);
    assert!(last_menu(&world).is_some());

    let lines: Vec<String> = (0..LINES_PRINTED_UNDER_THE_MENU)
        .map(|number| format!("line {number}"))
        .collect();
    for printed in 1..=lines.len() {
        let printed: Vec<&str> = lines[..printed].iter().map(String::as_str).collect();
        world.show(10, &printed);
        world.wait(1_000);
        assert_eq!(world.rows_shown(0)[..printed.len()], printed);
    }
    world.report(
        20,
        StatusRecord {
            status: Status::Blocked,
            kind: Some(BlockedBy::Permission),
            ..World::record()
        },
    );

    assert!(world.labels().contains(&"탭 2, 허락 필요"));
    assert_eq!(closed(&world).len(), 0);
}

#[test]
fn a_tab_begins_to_call_under_an_open_menu() {
    let mut world = after_the_key("o");
    world.wait(6_000);
    world.report(20, blocked_by(BlockedBy::Permission));
    world.wait(4_000);
    assert_eq!(world.macos.texts(), [("탭 2", "허락 필요")]);
    assert_eq!(world.macos.mark, 1);
    assert_eq!(closed(&world).len(), 0);
}

#[test]
fn a_question_closes_the_menu_or_the_panel_and_is_shown() {
    for key in ["o", "p"] {
        let mut world = that_offers(tabs(2));
        world.press_and_let_go(command("v"));
        world.press_and_let_go(command(key));
        assert_eq!(closed(&world).len(), 0);

        world.give_the_clipboard(Clipboard::Text("하나\n둘\n셋".to_owned()));

        assert_eq!(closed(&world).len(), 1, "{key}");
        assert!(world.labels().contains(&"붙여넣기"), "{key}");
        runs_nothing_when_a_late_choice_comes(&mut world);
    }
}

#[test]
fn a_configuration_that_comes_into_force_closes_the_menu_or_the_panel() {
    for key in ["y", "u"] {
        let mut world = World::with(HolderOfATest::with(tabs(2)), COMMANDS);
        world.write_the_configuration_of_the_user("(define-value 'saved #t)");
        world.press_and_let_go(command(key));

        assert_eq!(closed(&world).len(), 1, "{key}");
        runs_nothing_when_a_late_choice_comes(&mut world);
    }
}

pub fn runs_nothing_when_a_late_choice_comes(world: &mut World) {
    world.forget_the_messages();
    if last_panel(world).is_some() {
        end_the_panel(world, Some("/usr/share"));
    } else {
        choose(world, "탭 닫기");
    }
    assert_eq!(changes(world), NO_CHANGE);
}

#[test]
fn the_window_names_the_folder_of_the_panel_as_the_command_gets_it() {
    for (chosen, folder) in [("work", "~/work"), ("", "~/"), ("/usr/share", "/usr/share")] {
        let mut world = after_the_key("p");
        assert_eq!(last_panel(&world).unwrap().text, "폴더를 골라 주세요");
        let path = world.folder.join(chosen);

        end_the_panel(&mut world, path.to_str());

        let [TabChange::Open(opening)] = changes(&world)[..] else {
            panic!("{chosen}: {:?}", changes(&world));
        };
        assert_eq!(opening.folder, folder);
    }
}

#[test]
fn a_panel_that_is_cancelled_runs_nothing() {
    let mut world = after_the_key("p");
    end_the_panel(&mut world, None);
    assert_eq!(changes(&world), NO_CHANGE);
}
