#![cfg(test)]

use hanji_configuration::pipe::shape::Area;

use super::searched::{bar, find, word};
use crate::drawn::{labels, last_picture, opaque};
use crate::holder_of_a_test::HolderOfATest;
use crate::names::field;
use crate::pressed_keys::command;
use crate::world::{World, tabs};

const BAR_OF_THE_USER: &str = r##"
(define-part :find-bar
  (lambda (view search)
    (row :height 50 :background "#abcdef"
      (text :width 100 :find-field #t :size 20 :color "#ff0000" "")
      (text :find-field #f "2/3"))))"##;
const BESIDE_THE_FIELD: &str = "2/3";

fn with_the_bar_of_the_user() -> World {
    with_the_bar(BAR_OF_THE_USER)
}

fn with_the_bar(bar: &str) -> World {
    let mut world = World::as_shipped(HolderOfATest::with(tabs(1)));
    world.write_the_configuration_of_the_user(bar);
    world.start_the_app_again();
    world
}

fn area_beside_the_field(world: &World) -> Area {
    let labels = labels(last_picture(world));
    let beside = labels.iter().find(|(_, text)| *text == BESIDE_THE_FIELD);
    beside.unwrap().0
}

#[test]
fn the_bar_of_the_user_stands_as_high_as_its_node_in_the_default_window() {
    let mut world = with_the_bar_of_the_user();
    let before = world.area_of_the_terminal(0);

    world.press_and_let_go(command("f"));

    let as_high_as_the_node = Area {
        height: 50.0,
        ..before
    };
    assert_eq!(bar(&world), Some(as_high_as_the_node));
    assert_eq!(world.area_of_the_terminal(0), before);
    assert!(world.labels().contains(&"새 탭"));
}

#[test]
fn the_field_has_the_place_and_the_look_of_its_text_and_moves_nothing() {
    let mut world = with_the_bar_of_the_user();
    world.press_and_let_go(command("f"));
    let beside = area_beside_the_field(&world);

    find(&mut world, "error");

    assert_eq!(word(&world), "error");
    assert_eq!(area_beside_the_field(&world), beside);
    let bar = bar(&world).unwrap();
    let field = field(&world).unwrap();
    assert_eq!((field.area.x, field.area.width), (bar.x, 100.0));
    assert_eq!(field.look.size.to_string(), "20");
    assert_eq!(field.color, opaque(0xff, 0, 0));
}

#[test]
fn the_field_over_a_centred_text_is_the_one_over_a_text_at_the_left() {
    let centred = BAR_OF_THE_USER.replace(":find-field #t", ":find-field #t :text-align :center");
    let [over_a_centred_text, over_a_text_at_the_left] =
        [centred.as_str(), BAR_OF_THE_USER].map(|bar| {
            let mut world = with_the_bar(bar);
            find(&mut world, "error");
            field(&world).unwrap().clone()
        });

    assert_eq!(over_a_centred_text.before, "error");
    assert_eq!(over_a_centred_text, over_a_text_at_the_left);
}
