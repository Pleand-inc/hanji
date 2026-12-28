#![cfg(test)]

use hanji_configuration::pipe::told::Appearance;
use hanji_configuration::view::{
    Condition, Connection, StatusOfATab, TerminalOfATab, View, ViewedTab,
};
use hanji_lisp::Data;
use hanji_protocol::numbers::{TabNumber, TerminalNumber};
use hanji_protocol::tabs::Tab;
use hanji_protocol::terminal::{BlockedBy, End, State, Status, StatusRecord, Terminal};

use crate::world::{
    World, command_with, tab, text, three_tabs, view_of, with_an_open_drawer, word,
};

fn record(status: Status) -> StatusRecord {
    StatusRecord {
        id: None,
        status,
        kind: None,
        progress: None,
        app: None,
        title: None,
        message: None,
        count_at_the_last_report: 1,
        count_at_the_present_status: 1,
    }
}

fn agent(state: State, records: Vec<StatusRecord>) -> Terminal {
    Terminal {
        number: TerminalNumber(10),
        state,
        size: None,
        title: None,
        records,
    }
}

fn tab_with(records: Vec<StatusRecord>) -> ViewedTab {
    ViewedTab::of(tab(1, "하나").tab, &agent(State::Running, records), None)
}

fn first_tab(view: &View) -> Data {
    let data = view.data();
    let Some(Data::List(tabs)) = data.entry(":tabs") else {
        panic!("no list of tabs");
    };
    tabs[0].clone()
}

fn assert_holds(table: &Data, entries: &[(&str, Data)]) {
    for (name, expected) in entries {
        assert_eq!(table.entry(name), Some(expected), "{name}");
    }
}

const NO: Data = Data::Boolean(false);
const YES: Data = Data::Boolean(true);

#[test]
fn each_entry_of_the_view_tells_what_the_window_shows() {
    let seen = Tab {
        last_report_was_seen: true,
        ..tab(1, "하나").tab
    };
    let done = agent(State::Running, vec![record(Status::Done)]);
    let first = ViewedTab::of(seen, &done, None);
    let view = View {
        selected: Some(TabNumber(2)),
        focus: TerminalOfATab::Drawer,
        appearance: Appearance::Dark,
        font_size: 13.0,
        ..view_of(vec![first, with_an_open_drawer(tab(2, "둘"))])
    };

    let data = view.data();
    assert_holds(
        &data,
        &[
            (":selected", Data::Integer(2)),
            (":focus", word(":drawer")),
            (":appearance", word(":dark")),
            (":connection", word(":attached")),
            (":font-size", Data::Integer(13)),
        ],
    );
    assert_holds(
        data.entry(":window").unwrap(),
        &[
            (":width", Data::Integer(1_200)),
            (":height", Data::Integer(800)),
            (":focused", YES),
        ],
    );
    assert_holds(
        &first_tab(&view),
        &[
            (":condition", word(":running")),
            (":status", word(":done")),
            (":kind", NO),
            (":seen", YES),
            (":message", NO),
            (":drawer", NO),
        ],
    );
    let second = view_of(vec![with_an_open_drawer(tab(2, "둘"))]);
    assert_holds(&first_tab(&second), &[(":drawer", YES)]);
}

#[test]
fn the_other_values_of_the_window_are_told_too() {
    let first_file = "~/.config/hanji/init.scm";
    let view = View {
        is_active: false,
        first_file: first_file.to_owned(),
        ..three_tabs()
    };

    let data = view.data();
    assert_holds(data.entry(":window").unwrap(), &[(":focused", NO)]);
    assert_holds(
        &data,
        &[
            (":focus", word(":agent")),
            (":device", text("내 맥")),
            (":appearance", word(":light")),
            (":first-file", text(first_file)),
        ],
    );
}

#[test]
fn a_tab_is_told_with_its_number_its_name_and_its_folder() {
    assert_holds(
        &first_tab(&view_of(vec![tab(7, "결제")])),
        &[
            (":id", Data::Integer(7)),
            (":name", text("결제")),
            (":folder", text("~/work")),
        ],
    );
}

#[test]
fn a_tab_is_told_with_its_place_text_or_with_an_empty_one() {
    for place_text in ["fix-login", ""] {
        let held = tab(1, "하나");
        let told = ViewedTab {
            tab: Tab {
                place: place_text.to_owned(),
                ..held.tab
            },
            ..held
        };
        assert_holds(
            &first_tab(&view_of(vec![told])),
            &[(":place", text(place_text))],
        );
    }
}

#[test]
fn each_other_status_and_kind_has_its_word() {
    let blocked = |kind: BlockedBy| StatusRecord {
        kind: Some(kind),
        ..record(Status::Blocked)
    };
    let cases = [
        (vec![record(Status::Idle)], word(":idle"), NO),
        (vec![record(Status::Working)], word(":working"), NO),
        (vec![record(Status::Done)], word(":done"), NO),
        (vec![record(Status::Error)], word(":error"), NO),
        (
            vec![blocked(BlockedBy::Question)],
            word(":blocked"),
            word(":question"),
        ),
        (
            vec![blocked(BlockedBy::Auth)],
            word(":blocked"),
            word(":auth"),
        ),
        (Vec::new(), NO, NO),
    ];
    for (records, status, kind) in cases {
        assert_holds(
            &first_tab(&view_of(vec![tab_with(records)])),
            &[(":status", status), (":kind", kind), (":seen", NO)],
        );
    }
}

#[test]
fn an_error_is_seen_after_the_end_of_its_agent_alone() {
    let looked_at = Tab {
        last_report_was_seen: true,
        ..tab(1, "하나").tab
    };
    for (state, is_seen) in [(State::Running, NO), (State::Ended(End::Status(1)), YES)] {
        let failed = agent(state, vec![record(Status::Error)]);
        let held = ViewedTab::of(looked_at.clone(), &failed, None);
        assert_holds(&first_tab(&view_of(vec![held])), &[(":seen", is_seen)]);
    }
}

#[test]
fn the_message_is_that_of_the_record_that_decides_the_status() {
    let deciding = StatusRecord {
        id: Some("tests".to_owned()),
        message: Some("테스트 실행".to_owned()),
        ..record(Status::Blocked)
    };
    let main = StatusRecord {
        message: Some("일하는 중".to_owned()),
        ..record(Status::Working)
    };

    assert_eq!(
        StatusOfATab::decided_by(&[main, deciding]).unwrap().message,
        Some("테스트 실행".to_owned())
    );
}

#[test]
fn the_view_without_a_holder_keeps_the_tabs() {
    let before = View {
        selected: Some(TabNumber(2)),
        ..three_tabs()
    };
    let lost = View {
        connection: Connection::Lost,
        ..before.clone()
    };

    let data = lost.data();
    assert_holds(
        &data,
        &[
            (":connection", word(":lost")),
            (":selected", Data::Integer(2)),
            (":tabs", before.data().entry(":tabs").unwrap().clone()),
        ],
    );
}

#[test]
fn an_agent_that_does_not_run_has_ended_or_is_off() {
    let ended = ViewedTab::of(
        tab(1, "하나").tab,
        &agent(State::Ended(End::Status(0)), Vec::new()),
        Some(Condition::Running),
    );
    let off = ViewedTab::of(
        tab(1, "하나").tab,
        &agent(State::NotStarted, Vec::new()),
        None,
    );

    assert_holds(
        &first_tab(&view_of(vec![ended])),
        &[(":condition", word(":ended"))],
    );
    assert_holds(
        &first_tab(&view_of(vec![off])),
        &[(":condition", word(":off"))],
    );
}

#[test]
fn an_agent_that_waits_for_a_permission_is_blocked() {
    let waiting = StatusRecord {
        kind: Some(BlockedBy::Permission),
        ..record(Status::Blocked)
    };

    assert_holds(
        &first_tab(&view_of(vec![tab_with(vec![waiting])])),
        &[
            (":status", word(":blocked")),
            (":kind", word(":permission")),
        ],
    );
}

#[test]
fn another_device_brings_its_own_tabs() {
    let mut world = World::with(&command_with(
        "(set-value! 'seen
           (cons (get (view) :device) (map (lambda (tab) (get tab :id)) (get (view) :tabs))))",
    ));
    let other = View {
        device: "회사 맥".to_owned(),
        ..view_of(vec![tab(8, "여덟")])
    };

    world.runtime.window_changed_the_computer(other);
    world.settle();
    world.run("go");

    assert_eq!(
        world.seen(),
        Data::List(vec![text("회사 맥"), Data::Integer(8)])
    );
}

#[test]
fn without_a_tab_the_list_is_empty_and_nothing_is_selected() {
    let data = view_of(Vec::new()).data();

    assert_holds(
        &data,
        &[(":tabs", Data::List(Vec::new())), (":selected", NO)],
    );
}

#[test]
fn a_view_that_is_kept_in_a_name_does_not_change() {
    let world = World::after(
        "(let ((before (view)))
           (close-tab 3)
           (set-value! 'seen
             (list (length (get before :tabs)) (length (get (view) :tabs)))))",
    );

    assert_eq!(
        world.seen(),
        Data::List(vec![Data::Integer(3), Data::Integer(2)])
    );
}

#[test]
fn a_long_message_is_cut_after_the_last_whole_syllable_that_fits() {
    let long = StatusRecord {
        message: Some("가".repeat(600)),
        ..record(Status::Working)
    };

    assert_holds(
        &first_tab(&view_of(vec![tab_with(vec![long])])),
        &[(":message", text(&"가".repeat(341)))],
    );
}

#[test]
fn the_other_strings_are_cut_at_1024_bytes() {
    let long = tab(1, &"n".repeat(1_024));
    let view = View {
        device: "d".repeat(1_500),
        ..view_of(vec![ViewedTab {
            tab: Tab {
                folder: "f".repeat(1_500),
                ..long.tab
            },
            ..long
        }])
    };

    assert_holds(&view.data(), &[(":device", text(&"d".repeat(1_024)))]);
    assert_holds(
        &first_tab(&view),
        &[
            (":folder", text(&"f".repeat(1_024))),
            (":name", text(&"n".repeat(1_024))),
        ],
    );
}
