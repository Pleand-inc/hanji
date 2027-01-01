#![cfg(test)]

use std::fs;

use hanji_configuration::pipe::picture::Item;
use hanji_configuration::pipe::shape::{Area, Point};
use hanji_configuration::terminal::colors::Rgb;
use hanji_protocol::answer::Refusal;
use hanji_protocol::tabs::{Opening, Tab, TabChange};
use hanji_protocol::terminal::StatusRecord;
use hanji_protocol::viewer::FromViewer;

use crate::configured_looks::last_picture;
use crate::holder_of_a_test::HolderOfATest;
use crate::pressed_keys::command;
use crate::typing::{NO_CHANGE, changes};
use crate::world::{CONFIGURATION, ROWS, World, cell, row_of_the_list, tab, tabs, with_a_drawer};

const READS_AGAIN: &str = "(define-command 'read-again (lambda () (reload-configuration)))
                           (bind-key \"cmd+u\" 'read-again)";
const FAILS: &str = "(car '())";
const CODE: &str = "(close-tab 1)";
const LINES_PRINTED: u64 = 100_000;
const LINES_IN_ONE_CHANGE: usize = 1_000;
const BUTTON_FOR_A_NEW_TAB: Point = Point { x: 50.0, y: 15.0 };

pub fn that_reads_again(tabs: Vec<Tab>) -> World {
    World::with(HolderOfATest::with(tabs), READS_AGAIN)
}

pub fn save(world: &mut World, user: &str) {
    world.write_the_configuration_of_the_user(user);
    world.press_and_let_go(command("u"));
}

fn opening(world: &World) -> Opening {
    let [TabChange::Open(opening)] = changes(world)[..] else {
        panic!("{:?}", changes(world));
    };
    opening.clone()
}

fn count_of_the_builds(world: &World) -> usize {
    let log = world.folder.join("Library/Logs/hanji/configuration.log");
    let text = fs::read_to_string(log).unwrap();
    text.lines().filter(|line| line.contains("built")).count()
}

#[test]
fn a_hundred_thousand_printed_lines_build_no_part() {
    let mut world = that_reads_again(tabs(1));
    save(
        &mut world,
        "(define-part :agent-list (lambda (view) (begin (log-message \"built\") (row))))",
    );
    let before = count_of_the_builds(&world);
    assert!(before > 0);

    for printed in (0..=LINES_PRINTED).step_by(LINES_IN_ONE_CHANGE) {
        world.write_numbered_rows(10, printed);
    }

    assert_eq!(world.rows_shown(0)[0], format!("row {LINES_PRINTED}"));
    assert_eq!(count_of_the_builds(&world), before);
}

#[test]
fn the_agent_terminal_takes_the_window_and_the_keys_when_the_default_window_fails() {
    let mut world = World::with_the_window(HolderOfATest::with(tabs(1)), FAILS);

    assert_eq!(
        world.area_of_the_terminal(0),
        Area::at_the_origin(world.window.size)
    );
    world.type_text("a");
    assert_eq!(world.typed(10), "a");
}

fn with_a_default_that_fails_in(part: &str) -> World {
    let configuration = CONFIGURATION.replace(part, FAILS);
    assert_ne!(configuration, CONFIGURATION);
    let tabs = vec![with_a_drawer(tab(1)), tab(2)];
    let mut world = World::with_the_default(HolderOfATest::with(tabs), &configuration);
    world.forget_the_messages();
    world
}

fn labels_drawn(world: &World) -> Vec<&str> {
    let items = last_picture(world).items.iter();
    items
        .filter_map(|item| {
            if let Item::Label { text, .. } = item {
                Some(text.as_str())
            } else {
                None
            }
        })
        .collect()
}

fn click_and_type_in_both_terminals(world: &mut World) {
    let in_the_drawer = world.in_the_drawer(1, 1);
    for (point, terminal) in [(in_the_drawer, 11), (cell(1, 1), 10)] {
        world.click(1, (point, &[]));
        world.type_text("a");
        assert_eq!(world.typed(terminal), "a");
    }
}

#[test]
fn a_default_agent_list_that_fails_leaves_the_tab_bar_and_the_terminals_in_use() {
    let mut world = with_a_default_that_fails_in("(scroll (map row-of (get view :tabs)))");

    let drawn = labels_drawn(&world);
    assert!(drawn.contains(&"더하기"), "{drawn:?}");
    assert!(!drawn.contains(&"탭 1"), "{drawn:?}");
    click_and_type_in_both_terminals(&mut world);
    world.click(1, (BUTTON_FOR_A_NEW_TAB, &[]));
    assert_eq!(opening(&world).start.program, "claude");
}

#[test]
fn a_default_tab_bar_that_fails_leaves_the_agent_list_and_the_terminals_in_use() {
    let mut world = with_a_default_that_fails_in(
        "(row (row :width 100 :on-click '(new-tab) (text \"더하기\")))",
    );

    let drawn = labels_drawn(&world);
    assert!(!drawn.contains(&"더하기"), "{drawn:?}");
    assert!(drawn.contains(&"탭 1"), "{drawn:?}");
    click_and_type_in_both_terminals(&mut world);
    world.click(1, (row_of_the_list(1), &[]));
    assert_eq!(world.shown_tab(), Some(2));
}

#[test]
fn the_letters_go_on_to_the_terminal_after_a_reload_that_failed() {
    let mut world = that_reads_again(tabs(1));

    save(&mut world, &format!("{}    frobnicate", "\n".repeat(11)));

    let notice = world.notice().unwrap();
    for part in [
        "설정을 적용하지 못했어요. 앞의 설정을 그대로 써요",
        "init.scm:12:5",
        "모르는 이름이에요",
    ] {
        assert!(notice.contains(part), "{notice}");
    }
    world.forget_the_messages();
    world.type_text("abc");
    assert_eq!(world.typed(10), "abc");
}

#[test]
fn a_click_on_the_notice_of_the_tenth_failure_shows_none_of_the_other_nine() {
    let mut world = that_reads_again(tabs(1));

    for lines_before in 0..10 {
        save(&mut world, &format!("{}{FAILS}", "\n".repeat(lines_before)));
    }

    let of_the_tenth = |notice: &str| notice.contains("init.scm:10:1");
    assert!(world.notice().is_some_and(of_the_tenth));
    world.click_the_notice();
    assert_eq!(world.notice(), None);
    world.wait(60_000);
    assert!(world.notice().is_none_or(of_the_tenth));
}

fn starts_a_program(world: &World) -> bool {
    let mut heard = world.holder.heard.iter();
    heard.any(|message| matches!(message, FromViewer::Start(_)))
}

#[test]
fn an_agent_that_prints_keeps_its_process_and_its_output_over_a_reload() {
    let mut world = that_reads_again(tabs(1));
    world.write_numbered_rows(10, 50);
    world.forget();

    save(
        &mut world,
        "(set-options! :new-tab-command '(\"codex\")
                       :light-colors (table :background \"#303030\"))",
    );
    world.write_numbered_rows(10, 100);

    let base = last_picture(&world).base;
    assert_eq!(base, Rgb::new(0x30, 0x30, 0x30).opaque());
    assert!(changes(&world).is_empty() && !starts_a_program(&world));
    assert_eq!(world.holder.count_of_the_attached, 1);
    world.turn_the_wheel(60.0, (cell(1, 1), &[]));
    let around_the_reload: Vec<String> = (40..)
        .take(usize::from(ROWS))
        .map(|number| format!("row {number}"))
        .collect();
    assert_eq!(world.rows_shown(0), around_the_reload);

    world.press_and_let_go(command("t"));
    assert_eq!(opening(&world).start.program, "codex");
}

fn assert_shows_the_second_tab_with_the_keys_in_its_drawer(world: &mut World) {
    assert_eq!(world.shown_tab(), Some(2));
    assert_eq!(world.session.app.scene.terminals.len(), 2);
    assert_eq!(world.rows_shown(0)[0], "row 40");
    world.type_text("a");
    assert_eq!(world.typed(21), "a");
}

#[test]
fn a_reload_leaves_the_shown_tab_its_drawer_the_keys_and_the_scrolling() {
    let mut world = that_reads_again(vec![tab(1), with_a_drawer(tab(2))]);
    world.press_and_let_go(command("2"));
    world.write_numbered_rows(20, 50);
    let in_the_drawer = world.in_the_drawer(1, 1);
    world.click(1, (in_the_drawer, &[]));
    world.turn_the_wheel(10.0, (cell(1, 1), &[]));
    world.forget();
    assert_shows_the_second_tab_with_the_keys_in_its_drawer(&mut world);

    world.take_the_chosen_folder_away();
    save(&mut world, "(set-options! :new-tab-folder \"~/b\")");

    assert_eq!(changes(&world), NO_CHANGE);
    assert_shows_the_second_tab_with_the_keys_in_its_drawer(&mut world);
    world.press_and_let_go(command("t"));
    assert_eq!(opening(&world).folder, "~/b");
}

#[test]
fn code_in_the_texts_of_a_program_a_report_and_a_refusal_closes_no_tab() {
    let mut world = that_reads_again(tabs(1));
    save(
        &mut world,
        "(define-part :agent-list
           (lambda (view)
             (let ((message (get (car (get view :tabs)) :message)))
               (text (if (string? message) (string-append \"message: \" message) \"no string\")))))",
    );
    world.forget_the_messages();

    world.show(10, &[CODE]);
    world.report(
        10,
        StatusRecord {
            message: Some(CODE.to_owned()),
            ..World::record()
        },
    );
    world.press_and_let_go(command("t"));
    world.holder.refuse_the_last(Refusal::CommandMissing {
        program: CODE.to_owned(),
    });
    world.settle();

    assert_eq!(world.rows_shown(0)[0], CODE);
    assert!(world.notice().is_some_and(|notice| notice.contains(CODE)));
    let drawn = labels_drawn(&world);
    assert!(drawn.contains(&"message: (close-tab 1)"), "{drawn:?}");
    assert_eq!(opening(&world).start.program, "claude");
    assert_eq!(world.shown_tab(), Some(1));
}
