#![cfg(test)]

use hanji_protocol::answer::{Outcome, Records};
use hanji_protocol::holder::FromHolder;
use hanji_protocol::numbers::{Size, TerminalNumber};
use hanji_protocol::terminal::{End, State};
use hanji_protocol::viewer::FromViewer;

use super::opened::{
    MILLISECONDS_AFTER_WHICH_A_START_HAS_NOT_FAILED, SHELL, end, hidden, hide,
    holder_that_starts_the_shell, is_to_be_hidden, requests, show, shown,
};
use crate::drawn::pictures;
use crate::holder_of_a_test::HolderOfATest;
use crate::pressed_keys::{ENTER, named};
use crate::world::World;

const FAILED_AT_ITS_START: &str = "셸이 시작하자마자 끝났어요. Enter를 누르면 다시 시작해요";

fn whose_shell_runs_for_long() -> World {
    let mut world = shown();
    world.wait(MILLISECONDS_AFTER_WHICH_A_START_HAS_NOT_FAILED);
    world.forget();
    world
}

fn whose_shell_failed_at_its_start_by(fault: End) -> World {
    let mut world = shown();
    world.show(SHELL, &["bad option"]);
    end(&mut world, fault);
    world
}

fn each_fault() -> [End; 2] {
    [End::Status(1), End::Signal(9)]
}

#[test]
fn a_notice_leaves_the_text_of_a_shell_that_failed_at_its_start_to_be_read() {
    let mut world = whose_shell_failed_at_its_start_by(End::Status(1));
    assert!(world.labels().contains(&FAILED_AT_ITS_START));
    let records = FromHolder::Records(Records::NotSaved);
    world.holder.tell(&records);
    world.settle();
    assert_eq!(world.area_of_the_notice().map(|area| area.y), Some(8.0));
}

#[test]
fn no_shell_is_asked_for_before_the_first_showing() {
    let mut world = hidden(holder_that_starts_the_shell(), "");
    world.wait(MILLISECONDS_AFTER_WHICH_A_START_HAS_NOT_FAILED);

    assert_eq!(requests(&world), []);
}

#[test]
fn the_first_showing_asks_once_for_the_shell_with_the_room_of_the_whole_window() {
    let mut world = hidden(holder_that_starts_the_shell(), "");

    show(&mut world);
    hide(&mut world);
    show(&mut world);

    let rooms: Vec<Size> = world
        .holder
        .heard
        .iter()
        .filter_map(|message| {
            if let FromViewer::OpenQuickTerminal(open) = message {
                Some(open.room.size)
            } else {
                None
            }
        })
        .collect();
    let whole = Size {
        columns: 58,
        rows: 28,
    };
    assert_eq!(rooms, [whole]);
}

#[test]
fn the_terminal_is_empty_until_the_shell_writes() {
    let mut world = hidden(HolderOfATest::with(Vec::new()), "");

    show(&mut world);
    world.wait(8_000);

    assert_ne!(pictures(&world).len(), 0);
    assert_eq!(world.labels(), [""; 0]);
    assert_eq!(world.notice(), None);

    let request = requests(&world)[0];
    world.holder.set_the_state_of(SHELL, State::Running);
    let started = Outcome::AcceptedWithTerminal(TerminalNumber(SHELL));
    world.holder.answer(request, started);
    world.settle();
    world.show(SHELL, &["$ "]);

    assert_eq!(world.rows_shown(0)[0], "$");
}

#[test]
fn what_is_typed_goes_to_the_shell() {
    let mut world = shown();

    world.type_text("ls");
    world.press_and_let_go(named(ENTER));

    assert_eq!(world.typed(SHELL), "ls\r");
}

#[test]
fn the_first_picture_of_the_second_showing_holds_what_the_shell_wrote_meanwhile() {
    let mut world = shown();
    hide(&mut world);
    world.show(SHELL, &["$", "done"]);
    world.forget();
    world.draws = false;

    show(&mut world);

    assert_eq!(pictures(&world).len(), 1);
    assert_eq!(world.rows_shown(0)[1], "done");
    assert!(!world.session.app.scene.terminals[0].is_lost);
    assert_eq!(requests(&world), []);
}

#[test]
fn a_shell_of_before_is_shown_with_what_it_holds() {
    let mut holder = holder_that_starts_the_shell();
    holder.set_the_state_of(SHELL, State::Running);
    let mut world = hidden(holder, "");
    world.show(SHELL, &["before", "later"]);

    show(&mut world);

    assert_eq!(world.rows_shown(0)[..2], ["before", "later"]);
}

#[test]
fn the_end_of_the_shell_hides_the_quick_terminal_and_draws_nothing_of_it() {
    for (is_young, end_of_the_shell) in [
        (true, End::Status(0)),
        (false, End::Status(0)),
        (false, End::Status(1)),
        (false, End::Signal(15)),
    ] {
        let mut world = if is_young {
            shown()
        } else {
            whose_shell_runs_for_long()
        };

        end(&mut world, end_of_the_shell);

        assert!(is_to_be_hidden(&world), "{end_of_the_shell:?}");
        assert!(pictures(&world).is_empty(), "{end_of_the_shell:?}");
    }
}

#[test]
fn the_next_showing_after_the_end_has_a_new_shell_and_nothing_of_the_one_before() {
    let mut world = whose_shell_runs_for_long();
    world.show(SHELL, &["of before"]);
    end(&mut world, End::Status(0));
    hide(&mut world);
    world.forget();

    show(&mut world);

    assert_eq!(requests(&world).len(), 1);
    assert_eq!(world.rows_shown(0)[0], "");
    world.type_text("a");
    assert_eq!(world.typed(SHELL), "a");
}

#[test]
fn a_shell_that_ends_while_the_quick_terminal_is_hidden_is_followed_by_a_new_one() {
    for end_of_the_shell in [End::Status(1), End::Signal(9)] {
        let mut world = shown();
        world.show(SHELL, &["of before"]);
        hide(&mut world);
        end(&mut world, end_of_the_shell);
        assert_eq!(requests(&world), []);

        show(&mut world);

        assert_eq!(requests(&world).len(), 1);
        assert_eq!(world.rows_shown(0)[0], "");
        assert_eq!(world.labels(), [""; 0]);
    }
}

#[test]
fn a_shell_that_fails_at_its_start_leaves_its_output_and_a_box() {
    for fault in each_fault() {
        let world = whose_shell_failed_at_its_start_by(fault);

        assert!(!is_to_be_hidden(&world), "{fault:?}");
        assert_eq!(world.rows_shown(0)[0], "bad option", "{fault:?}");
        assert_eq!(world.labels(), [FAILED_AT_ITS_START], "{fault:?}");
    }
}

#[test]
fn a_shell_that_ran_before_hanji_and_fails_soon_after_its_first_showing_hides_it() {
    for fault in each_fault() {
        let mut holder = holder_that_starts_the_shell();
        holder.set_the_state_of(SHELL, State::Running);
        let mut world = hidden(holder, "");
        show(&mut world);
        world.forget();

        end(&mut world, fault);

        assert!(is_to_be_hidden(&world), "{fault:?}");
        assert_eq!(world.labels(), [""; 0], "{fault:?}");
    }
}

#[test]
fn enter_starts_a_new_shell_after_a_failure() {
    for fault in each_fault() {
        let mut world = whose_shell_failed_at_its_start_by(fault);

        world.press_and_let_go(named(ENTER));
        world.show(SHELL, &["$"]);

        assert_eq!(requests(&world).len(), 1);
        assert_eq!(world.labels(), [""; 0]);
        assert_eq!(world.rows_shown(0)[..2], ["$", ""]);
        world.type_text("a");
        assert_eq!(world.typed(SHELL), "a");
    }
}

#[test]
fn hiding_after_a_failure_drops_the_output_and_the_next_showing_starts_a_new_shell() {
    let mut world = whose_shell_failed_at_its_start_by(End::Status(1));

    hide(&mut world);
    assert_eq!(requests(&world), []);
    show(&mut world);

    assert_eq!(requests(&world).len(), 1);
    assert_eq!(world.labels(), [""; 0]);
    assert_eq!(world.rows_shown(0)[0], "");
}

#[test]
fn a_second_shell_that_fails_at_its_start_is_told_too() {
    let mut world = whose_shell_runs_for_long();
    end(&mut world, End::Status(0));
    hide(&mut world);
    show(&mut world);

    end(&mut world, End::Status(1));

    assert_eq!(world.labels(), [FAILED_AT_ITS_START]);
}
