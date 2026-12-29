#![cfg(test)]

use hanji_configuration::pipe::order::Order;
use hanji_configuration::pipe::picture::{Item, Picture};
use hanji_protocol::terminal::{Status, StatusRecord};

use crate::configured_looks::last_picture;
use crate::holder_of_a_test::HolderOfATest;
use crate::world::{World, row_of, tabs};

const MOST_PICTURES_IN_A_SECOND: usize = 4;

fn with_the_status(status: Status) -> StatusRecord {
    StatusRecord {
        status,
        ..World::record()
    }
}

fn pictures(world: &World) -> Vec<&Picture> {
    let orders = world.orders.iter();
    orders
        .filter_map(|order| {
            if let Order::Draw { picture, .. } = order {
                Some(picture)
            } else {
                None
            }
        })
        .collect()
}

fn steps_of_the_signs(picture: &Picture) -> Vec<u8> {
    let items = picture.items.iter();
    items
        .filter_map(|item| {
            if let Item::TurningSign { step, .. } = item {
                Some(*step)
            } else {
                None
            }
        })
        .collect()
}

fn draws_the_cursor(picture: &Picture) -> bool {
    let is_the_cursor = |item: &Item| matches!(item, Item::Cursor { .. });
    picture.items.iter().any(is_the_cursor)
}

fn texts(picture: &Picture) -> Vec<&str> {
    let items = picture.items.iter();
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

#[test]
fn five_turning_signs_and_the_cursor_share_at_most_four_pictures_a_second() {
    let mut world = World::as_shipped(HolderOfATest::with(tabs(5)));
    for agent in [10, 20, 30, 40, 50] {
        world.report(agent, with_the_status(Status::Working));
    }
    let mut blinking = world.screen_of(10, vec![row_of("text")]);
    blinking.cursor.blinks = Some(true);
    world.show_the_screen(blinking);
    let mut before = last_picture(&world).clone();
    let mut changes_of_the_cursor = 0;
    world.forget();
    for _ in 0..100 {
        world.wait(10);
    }
    let of_a_second = pictures(&world);
    assert!(of_a_second.len() <= MOST_PICTURES_IN_A_SECOND);
    for picture in of_a_second {
        if draws_the_cursor(picture) != draws_the_cursor(&before) {
            changes_of_the_cursor += 1;
            let steps = steps_of_the_signs(picture);
            let steps_before = steps_of_the_signs(&before);
            assert_eq!(steps.len(), 5);
            assert!(
                steps
                    .iter()
                    .zip(&steps_before)
                    .all(|(now, then)| now != then)
            );
        }
        before = picture.clone();
    }
    assert!(changes_of_the_cursor > 0);
}

#[test]
fn an_agent_that_works_again_has_the_turning_sign_in_the_place_of_its_mark() {
    for (status, told) in [(Status::Blocked, "◆"), (Status::Error, "✕")] {
        let mut world = World::as_shipped(HolderOfATest::with(tabs(1)));
        world.report(10, with_the_status(status));
        assert!(texts(last_picture(&world)).contains(&told), "{told}");
        world.report(10, with_the_status(Status::Working));
        world.wait(1_000);
        assert!(!texts(last_picture(&world)).contains(&told), "{told}");
        assert_eq!(steps_of_the_signs(last_picture(&world)).len(), 1);
    }
}

#[test]
fn the_first_picture_of_a_window_that_comes_back_has_the_present_rows_and_statuses() {
    let mut world = World::as_shipped(HolderOfATest::with(tabs(2)));
    world.show(10, &["before"]);
    world.report(20, with_the_status(Status::Working));
    world.change_the_window(|window| window.is_visible = false);
    world.report(20, with_the_status(Status::Error));
    world.show(10, &["written meanwhile"]);
    world.forget();
    world.change_the_window(|window| window.is_visible = true);
    let [first] = pictures(&world)[..] else {
        panic!("{} pictures were made", pictures(&world).len());
    };
    assert!(texts(first).contains(&"✕"));
    assert_eq!(steps_of_the_signs(first), b"");
    assert_eq!(world.rows_shown(0)[0], "written meanwhile");
}
