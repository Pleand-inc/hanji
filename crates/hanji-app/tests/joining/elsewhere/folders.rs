#![cfg(test)]

use std::fs;

use hanji_app::others::press::Chosen;
use hanji_configuration::pipe::picture::Item;
use hanji_protocol::tabs::TabChange;
use hanji_protocol::viewer::FromViewer;

use super::world_with_others::{AT_WORK, WorldWithOthers};
use crate::drawn::last_picture;
use crate::menus_of_commands::{
    closed, last_menu, last_panel, runs_nothing_when_a_late_choice_comes,
};
use crate::pressed_keys::command;
use crate::world::{row_of_the_list, tabs};

const COMMANDS: &str = r#"
(set-options! :relay "relay.example.org")
(define-command 'close (lambda (id) (close-tab id)))
(define-command 'open-in (lambda (folder) (open-tab :folder folder)))
(define-command 'folders
  (lambda ()
    (let ((folders (used-folders)))
      (if (refused? folders)
          folders
          (show-menu (append (map (lambda (folder) (list folder 'open-in folder)) folders)
                             (list (list "탭 닫기" 'close 1))))))))
(define-command 'choose-one (lambda () (choose-folder "폴더를 골라 주세요" 'open-in)))
(bind-key "cmd+o" 'folders)
(bind-key "cmd+p" 'choose-one)
(bind-key "cmd+y" 'open-in "~/shop")
(bind-key "cmd+u" 'open-in "~/blog")
(define-part :agent-list
  (lambda (view)
    (scroll
      (map (lambda (tab)
             (row :height 20 :on-click (list 'show (get tab :id)) :moves-tab (get tab :id)
               (text (get tab :name))))
           (get view :tabs)))))"#;
pub const FOLDERS_ARE_OF_THIS_COMPUTER: &str =
    "다른 폴더는 이 컴퓨터에서만 고를 수 있어요. 이 컴퓨터를 고르고 다시 시도해 주세요";
const STEPS_OF_AN_ACT: usize = 50;

fn with_the_commands() -> WorldWithOthers {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    others.world.write_the_configuration_of_the_user(COMMANDS);
    others.start_the_app_again();
    others.world.forget();
    others
}

pub fn changes_to_the_computer_at_work(others: &mut WorldWithOthers) {
    others.puts_a_screen(AT_WORK, (10, &[AT_WORK]));
    let at_work = Chosen::Another(others.device(AT_WORK));
    others.world.session.choose_the_computer(at_work);
    others.wait_until("the other computer", |others| {
        others.shows(AT_WORK) && others.world.labels().contains(&"회사 맥 1")
    });
}

fn count_of_the_changes(others: &WorldWithOthers) -> usize {
    let at_work = &others.computer(AT_WORK).holder.heard;
    let heard = others.world.holder.heard.iter().chain(at_work);
    heard
        .filter(|message| matches!(message, FromViewer::ChangeTabs(_)))
        .count()
}

pub fn no_computer_is_asked_for_a_change(others: &mut WorldWithOthers) {
    others.steps(STEPS_OF_AN_ACT);
    assert_eq!(count_of_the_changes(others), 0);
}

#[test]
fn neither_a_menu_nor_a_panel_of_folders_opens_for_another_computer() {
    let mut others = with_the_commands();
    changes_to_the_computer_at_work(&mut others);
    for key in ["o", "p"] {
        others.world.press_and_let_go(command(key));
        others.wait_for_the_notice(FOLDERS_ARE_OF_THIS_COMPUTER);
        others.world.click_the_notice();
        assert_eq!(others.world.notice(), None);
    }
    assert_eq!(last_menu(&others.world), None);
    assert_eq!(last_panel(&others.world), None);
    no_computer_is_asked_for_a_change(&mut others);
}

#[test]
fn a_menu_or_a_panel_closes_when_the_window_changes_to_another_computer() {
    for key in ["o", "p"] {
        let mut others = with_the_commands();
        others.world.press_and_let_go(command(key));
        assert_eq!(closed(&others.world).len(), 0);

        changes_to_the_computer_at_work(&mut others);

        assert_eq!(closed(&others.world).len(), 1, "{key}");
        runs_nothing_when_a_late_choice_comes(&mut others.world);
        no_computer_is_asked_for_a_change(&mut others);
    }
}

#[test]
fn the_folder_of_a_tab_of_another_computer_is_not_kept() {
    let mut others = with_the_commands();
    others.world.press_and_let_go(command("y"));
    others.world.tell_the_tabs(tabs(3));
    others.world.holder.accept_the_last_with(3);
    others.world.settle();

    changes_to_the_computer_at_work(&mut others);
    others.world.press_and_let_go(command("u"));
    others.wait_until("a request at the other computer", |others| {
        let mut heard = others.computer(AT_WORK).holder.heard.iter();
        heard.any(|message| {
            matches!(message, FromViewer::ChangeTabs(asked)
                if matches!(asked.change, TabChange::Open(_)))
        })
    });
    let at_work = &mut others.computer_mut(AT_WORK).holder;
    at_work.take_the_tabs(tabs(3));
    at_work.accept_the_last_with(3);
    others.wait_until("the new tab", |others| others.world.shown_tab() == Some(3));
    others.puts_a_screen(AT_WORK, (30, &["~/blog"]));
    others.wait_until("the rows of the new tab", |others| {
        others.world.rows_shown(0).iter().any(|row| row == "~/blog")
    });

    let kept = fs::read_to_string(others.world.folder.join("h/folders")).unwrap();
    assert_eq!(kept, r#"["~/shop"]"#);
    others.choose_this_computer();
    others.wait_until("this computer", |others| !others.shows(AT_WORK));
    others.world.forget();
    others.world.press_and_let_go(command("o"));
    assert_eq!(last_menu(&others.world), Some(vec!["~/shop", "탭 닫기"]));
}

fn has_a_line(others: &WorldWithOthers) -> bool {
    let mut items = last_picture(&others.world).items.iter();
    items.any(|item| matches!(item, Item::Fill { area, .. } if area.height <= 2.0))
}

#[test]
fn a_drag_ends_when_the_window_changes_to_another_computer() {
    let mut others = with_the_commands();
    others.world.tell_the_tabs(tabs(3));
    let mut above_the_second = row_of_the_list(1);
    above_the_second.y -= 5.0;
    others.world.press_at(1, (row_of_the_list(0), &[]));
    others.world.drag_to((row_of_the_list(2), &[]));
    assert!(has_a_line(&others));

    changes_to_the_computer_at_work(&mut others);

    assert!(!has_a_line(&others));
    let shown = others.world.shown_tab();
    others.world.let_go_at(1, (above_the_second, &[]));
    no_computer_is_asked_for_a_change(&mut others);
    assert_eq!(others.world.shown_tab(), shown);
    assert_eq!(others.world.notice(), None);
}
