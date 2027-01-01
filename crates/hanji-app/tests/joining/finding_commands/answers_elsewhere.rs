#![cfg(test)]

use hanji_protocol::answer::Refusal;

use super::palette::{answer, is_open, opened_over, runs};
use crate::pressed_keys::{ESCAPE, named};
use crate::world::{World, tabs};

fn goes_away(world: &mut World) {
    world.press_and_let_go(named(ESCAPE));
    assert!(!is_open(world));
}

fn changes_its_text(world: &mut World) {
    world.type_text(" ");
    assert!(is_open(world));
}

const WAYS: [fn(&mut World); 2] = [goes_away, changes_its_text];

#[test]
fn a_value_whose_palette_is_gone_is_shown_nowhere() {
    for leaves in WAYS {
        let mut world = opened_over(tabs(1));
        runs(&mut world, "(open-tab)");

        leaves(&mut world);
        world.holder.take_the_tabs(tabs(2));
        world.holder.accept_the_last_with(2);
        world.settle();

        assert_eq!(world.shown_tab(), Some(2));
        assert_eq!(world.notice(), None);
        assert_eq!(answer(&world), [""; 0]);
    }
}

#[test]
fn a_refusal_whose_palette_is_gone_comes_as_the_notice_of_a_command() {
    for leaves in WAYS {
        let mut world = opened_over(tabs(1));
        runs(&mut world, "(open-tab :folder \"/none\")");

        leaves(&mut world);
        world.holder.refuse_the_last(Refusal::FolderMissing {
            folder: "/none".to_owned(),
        });
        world.settle();

        let notice = world.notice().unwrap();
        assert!(notice.contains("/none"), "{notice}");
        assert_eq!(answer(&world), [""; 0]);
    }
}

#[test]
fn an_error_whose_palette_is_gone_comes_as_a_notice_with_its_place_in_the_text() {
    for leaves in WAYS {
        let mut world = opened_over(tabs(1));
        runs(&mut world, "(begin (open-tab) (length 3))");

        leaves(&mut world);
        world.holder.accept_the_last_with(2);
        world.settle();

        let notice = world.notice().unwrap();
        assert!(notice.contains("19번째 글자"), "{notice}");
        assert!(notice.contains("값의 종류가 맞지 않아요"), "{notice}");
        assert_eq!(answer(&world), [""; 0]);
    }
}
