#![cfg(test)]

use super::added::{PAUSE_OF_THE_PERSON, STAND_OF_A_LINE, is_done, send_the_line, that_adds};
use crate::world::{World, cell, tab, with_a_drawer};

const SENDS_A_COMMAND: &str =
    "(add-hook :tab-done (lambda (id) (send-text id :drawer \"git status\\n\")))";
const SENT: &str = "git status\r";
const NOT_SENT: &str = ":tab-done 함수: 서랍에 치던 줄이 있어서 글을 보내지 않았어요";

fn with_a_line_in_the_drawer() -> World {
    let mut world = that_adds(SENDS_A_COMMAND, vec![with_a_drawer(tab(1))]);
    let in_the_drawer = world.in_the_drawer(1, 1);
    world.click(1, (in_the_drawer, &[]));
    world.type_text("rm");
    world
}

fn go_to_the_agent(world: &mut World) {
    world.click(1, (cell(1, 0), &[]));
    world.wait(PAUSE_OF_THE_PERSON);
    world.forget();
}

#[test]
fn a_begun_line_in_the_drawer_gets_no_text_and_a_notice_says_so() {
    let mut world = with_a_line_in_the_drawer();
    go_to_the_agent(&mut world);
    world.wait(8_000);
    is_done(&mut world, 1);
    assert_eq!(world.typed(11), "");
    assert_eq!(world.notice(), Some(NOT_SENT));
}

#[test]
fn a_line_that_was_sent_or_left_lets_the_text_through() {
    let ends: [fn(&mut World); 2] = [send_the_line, |world| world.wait(STAND_OF_A_LINE)];
    for end in ends {
        let mut world = with_a_line_in_the_drawer();
        end(&mut world);
        go_to_the_agent(&mut world);
        is_done(&mut world, 1);
        assert_eq!(world.typed(11), SENT);
        assert_eq!(world.notice(), None);
    }
}
