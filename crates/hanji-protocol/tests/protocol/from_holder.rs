#![cfg(test)]

use hanji_protocol::answer::{
    Answer, InputRefusal, InputRefused, Outcome, Records, Refusal, SizeRefusal, SizeRefused,
    WouldStop,
};
use hanji_protocol::fault::Fault;
use hanji_protocol::holder::{Clipboard, FromHolder};
use hanji_protocol::look::{Attribute, Attributes, Color, Look, Underline};
use hanji_protocol::numbers::{LinkNumber, Numbering, TabNumber, TerminalNumber};
use hanji_protocol::row::{Cell, FurtherPoints, Link, Row, Style};
use hanji_protocol::screen::{
    ChangedRow, Cursor, CursorShape, History, Mode, Modes, MouseReports, Screen, ScreenInUse,
    SetModes,
};
use hanji_protocol::tabs::Tab;
use hanji_protocol::terminal::{
    BlockedBy, End, State, Status, StatusRecord, Terminal, TerminalInADistribution,
};
use serde::Serialize;

use crate::samples::{REQUEST, SEQUENCE, SIZE, TAB, TERMINAL, message, without_its_length};

const BYTES_OF_THE_ROW: &[u8] = b"\x02\
    \x01\x00\x01\x01\x00\x02\xFF\x80\x00\x01\x04\x03\x01\x01a\x02\x03\xED\x95\x9C\x03\
    \x00\x00\x00\x00\x00\x00\x01\x00\
    \x01\x00\x01\x02\xCC\x81\
    \x01\x04\x09https://a\
    \x01";

fn has_its_bytes_and_is_read_from_them(sent: &FromHolder, kind: u8, body: &[u8]) {
    let bytes = message(kind, body);
    assert_eq!(sent.to_bytes().unwrap(), bytes, "{sent:?}");
    assert_eq!(
        FromHolder::read(without_its_length(&bytes)).as_ref(),
        Ok(sent)
    );
}

fn terminal(state: State) -> Terminal {
    Terminal {
        number: TERMINAL,
        state,
        size: None,
        title: None,
        records: Vec::new(),
    }
}

fn row_with_everything() -> Row {
    let red_and_linked = Style {
        look: Look {
            attributes: Attributes::default().with(Attribute::Bold),
            underline: Underline::None,
            text: Color::OfThePalette(1),
            background: Color::Default,
            color_of_the_underline: Color::Direct {
                red: 255,
                green: 128,
                blue: 0,
            },
        },
        link: Some(LinkNumber(4)),
    };
    let mut row = Row {
        further_points: vec![FurtherPoints {
            column: 0,
            points: vec!['\u{301}'],
        }],
        links: vec![Link {
            number: LinkNumber(4),
            address: "https://a".to_owned(),
        }],
        ends_softly: true,
        ..Row::default()
    };
    row.add(Cell::OneCell('a'), red_and_linked);
    row.add(Cell::FirstOfTwo('한'), red_and_linked);
    row.add(Cell::SecondOfTwo, red_and_linked);
    row.add(Cell::Empty, Style::default());
    row
}

fn screen(in_use: ScreenInUse, rows: Vec<ChangedRow>) -> Screen {
    Screen {
        terminal: TERMINAL,
        sequence: SEQUENCE,
        size: SIZE,
        in_use,
        numbering: Numbering(2),
        cursor: Cursor {
            row: 2,
            column: 3,
            is_shown: true,
            shape: CursorShape::OfTheViewer,
            blinks: None,
        },
        modes: Modes {
            set: SetModes::default().with(Mode::PasteIsMarked),
            mouse: MouseReports::Drags,
            level_of_modify_other_keys: 2,
            keyboard_flags: 1,
        },
        rows,
        more_follows: true,
    }
}

#[test]
fn the_tabs_come_in_their_order_with_what_each_has() {
    let tabs = FromHolder::Tabs(vec![
        Tab {
            number: TAB,
            name: "a".to_owned(),
            place: "shop".to_owned(),
            folder: "~".to_owned(),
            agent: TERMINAL,
            drawer: Some(TerminalNumber(4)),
            drawer_is_open: true,
            last_report_was_seen: false,
        },
        Tab {
            number: TabNumber(6),
            name: "b".to_owned(),
            place: String::new(),
            folder: "/".to_owned(),
            agent: TerminalNumber(8),
            drawer: None,
            drawer_is_open: false,
            last_report_was_seen: true,
        },
    ]);
    has_its_bytes_and_is_read_from_them(
        &tabs,
        34,
        b"\x02\x05\x01a\x04shop\x01~\x03\x01\x04\x01\x00\x06\x01b\x00\x01/\x08\x00\x00\x01",
    );
}

#[test]
fn a_terminal_goes_through_its_states() {
    for (state, bytes) in [
        (State::NotStarted, b"\x03\x00\x00\x00\x00".as_slice()),
        (State::Starting, b"\x03\x01\x00\x00\x00"),
        (State::Running, b"\x03\x02\x00\x00\x00"),
        (
            State::Ended(End::Status(3)),
            b"\x03\x03\x00\x06\x00\x00\x00",
        ),
        (
            State::Ended(End::Signal(9)),
            b"\x03\x03\x01\x12\x00\x00\x00",
        ),
    ] {
        has_its_bytes_and_is_read_from_them(&FromHolder::Terminal(terminal(state)), 35, bytes);
    }
}

#[test]
fn a_terminal_carries_its_size_its_title_and_every_status_record() {
    let main = StatusRecord {
        id: None,
        status: Status::Blocked,
        kind: Some(BlockedBy::Permission),
        progress: None,
        app: Some("claude-code".to_owned()),
        title: None,
        message: Some("한".to_owned()),
        count_at_the_last_report: 9,
        count_at_the_present_status: 8,
    };
    let helper = StatusRecord {
        id: Some("task/1".to_owned()),
        status: Status::Working,
        kind: None,
        progress: Some(40),
        app: None,
        title: Some("x".to_owned()),
        message: None,
        count_at_the_last_report: 10,
        count_at_the_present_status: 11,
    };
    let told = FromHolder::Terminal(Terminal {
        size: Some(SIZE),
        title: Some("t".to_owned()),
        records: vec![main, helper],
        ..terminal(State::Running)
    });
    has_its_bytes_and_is_read_from_them(
        &told,
        35,
        b"\x03\x02\x01\x50\x18\x01\x01t\x02\
          \x00\x03\x01\x00\x00\x01\x0Bclaude-code\x00\x01\x03\xED\x95\x9C\x09\x08\
          \x01\x06task/1\x01\x00\x01\x28\x00\x01\x01x\x00\x0A\x0B",
    );
}

#[test]
fn a_terminal_in_a_distribution_carries_the_terminal_and_then_the_name() {
    let told = FromHolder::TerminalInADistribution(TerminalInADistribution {
        terminal: Terminal {
            size: Some(SIZE),
            title: Some("t".to_owned()),
            ..terminal(State::Running)
        },
        distribution: "한 dev".to_owned(),
    });
    has_its_bytes_and_is_read_from_them(
        &told,
        45,
        b"\x03\x02\x01\x50\x18\x01\x01t\x00\x07\xED\x95\x9C dev",
    );
}

#[test]
fn a_bell_and_a_copied_text_name_their_terminal() {
    has_its_bytes_and_is_read_from_them(&FromHolder::Bell(TERMINAL), 36, b"\x03");
    has_its_bytes_and_is_read_from_them(
        &FromHolder::Clipboard(Clipboard {
            terminal: TERMINAL,
            text: "abc".to_owned(),
        }),
        37,
        b"\x03\x03abc",
    );
}

#[test]
fn a_screen_of_the_main_one_names_the_oldest_row_and_its_first_one() {
    let rows = vec![ChangedRow {
        place: 0,
        row: row_with_everything(),
    }];
    let main = ScreenInUse::Main {
        number_of_the_oldest_row: 30,
        number_of_the_first_row: 130,
    };
    let body = [
        b"\x03\x02\xF4\x03\x50\x18\x00\x1E\x82\x01\x02\x02\x03\x01\x00\x00\x20\x02\x02\x01\x01\x00"
            .as_slice(),
        BYTES_OF_THE_ROW,
        b"\x01",
    ]
    .concat();
    has_its_bytes_and_is_read_from_them(&FromHolder::Screen(screen(main, rows)), 38, &body);
}

#[test]
fn a_screen_of_the_alternate_one_names_the_numbering_and_no_row() {
    has_its_bytes_and_is_read_from_them(
        &FromHolder::Screen(screen(ScreenInUse::Alternate, Vec::new())),
        38,
        b"\x03\x02\xF4\x03\x50\x18\x01\x02\x02\x03\x01\x00\x00\x20\x02\x02\x01\x00\x01",
    );
}

#[test]
fn a_history_carries_its_rows_and_the_oldest_one() {
    let history = FromHolder::History(History {
        request: REQUEST,
        numbering: Numbering(2),
        number_of_the_oldest_row: 5_000,
        number_of_the_first_row: 5_001,
        rows: vec![row_with_everything()],
        more_follows: false,
    });
    let body = [
        b"\x07\x02\x88\x27\x89\x27\x01".as_slice(),
        BYTES_OF_THE_ROW,
        b"\x00",
    ]
    .concat();
    has_its_bytes_and_is_read_from_them(&history, 39, &body);
}

#[test]
fn an_accepted_request_is_answered_with_its_number_and_with_what_it_opened() {
    for (outcome, bytes) in [
        (Outcome::Accepted, b"\x07\x00".as_slice()),
        (Outcome::AcceptedWithTab(TAB), b"\x07\x01\x05"),
        (Outcome::AcceptedWithTerminal(TERMINAL), b"\x07\x03\x03"),
    ] {
        let answer = FromHolder::Answer(Answer {
            request: REQUEST,
            outcome,
        });
        has_its_bytes_and_is_read_from_them(&answer, 40, bytes);
    }
}

#[test]
fn each_refusal_has_its_name_and_carries_what_belongs_to_it() {
    let folder = "~/work".to_owned();
    let program = "claude".to_owned();
    for (refusal, bytes, name) in [
        (
            Refusal::TerminalUnknown,
            b"\x00".as_slice(),
            "terminal-unknown",
        ),
        (Refusal::AlreadyRunning, b"\x01", "already-running"),
        (Refusal::TooManyShown, b"\x02", "too-many-shown"),
        (Refusal::SizeRefused, b"\x03", "size-refused"),
        (Refusal::CountRefused, b"\x04", "count-refused"),
        (
            Refusal::HistoryChanged(Numbering(2)),
            b"\x05\x02",
            "history-changed",
        ),
        (
            Refusal::FolderMissing { folder },
            b"\x06\x06~/work",
            "folder-missing",
        ),
        (
            Refusal::CommandMissing { program },
            b"\x07\x06claude",
            "command-missing",
        ),
        (Refusal::ShellNotStarted, b"\x08", "shell-not-started"),
        (Refusal::StartTimedOut, b"\x09", "start-timed-out"),
        (Refusal::NoTerminal, b"\x0A", "no-terminal"),
        (Refusal::NoMemory, b"\x0B", "no-memory"),
        (
            Refusal::NeedsConfirmation(WouldStop::TheAgent),
            b"\x0C\x00",
            "needs-confirmation",
        ),
        (Refusal::NoSuchTab, b"\x0D", "no-such-tab"),
        (Refusal::NoSuchPlace, b"\x0E", "no-such-place"),
        (Refusal::NameTooLong, b"\x0F", "name-too-long"),
        (Refusal::TooManyTabs, b"\x10", "too-many-tabs"),
        (Refusal::SessionRefused, b"\x11", "session-refused"),
        (Refusal::TellRefused, b"\x12", "tell-refused"),
        (Refusal::TextTooLong, b"\x13", "text-too-long"),
        (Refusal::TextEmpty, b"\x14", "text-empty"),
        (Refusal::SessionUnknown, b"\x15", "session-unknown"),
        (Refusal::NotRunning, b"\x16", "not-running"),
        (Refusal::StatusMissing, b"\x17", "status-missing"),
        (Refusal::AgentBlocked, b"\x18", "agent-blocked"),
        (Refusal::PasteNotMarked, b"\x19", "paste-not-marked"),
        (Refusal::InputFull, b"\x1A", "input-full"),
    ] {
        assert_eq!(refusal.to_string(), name);
        let answer = FromHolder::Answer(Answer {
            request: REQUEST,
            outcome: Outcome::Refused(refusal),
        });
        has_its_bytes_and_is_read_from_them(&answer, 40, &[b"\x07\x02", bytes].concat());
    }
}

#[test]
fn an_input_that_was_refused_names_its_terminal_and_the_refusal() {
    for (refusal, bytes, name) in [
        (InputRefusal::InputFull, b"\x03\x00", "input-full"),
        (InputRefusal::NotRunning, b"\x03\x01", "not-running"),
    ] {
        assert_eq!(refusal.to_string(), name);
        let refused = FromHolder::InputRefused(InputRefused {
            terminal: TERMINAL,
            refusal,
        });
        has_its_bytes_and_is_read_from_them(&refused, 41, bytes);
    }
}

#[test]
fn a_size_that_was_refused_names_its_terminal_and_the_refusal() {
    assert_eq!(SizeRefusal::SizeRefused.to_string(), "size-refused");
    let refused = FromHolder::SizeRefused(SizeRefused {
        terminal: TERMINAL,
        refusal: SizeRefusal::SizeRefused,
    });
    has_its_bytes_and_is_read_from_them(&refused, 42, b"\x03\x00");
}

#[test]
fn the_records_are_saved_not_saved_or_set_aside_under_a_name() {
    let file = "a.bak".to_owned();
    for (records, bytes, name) in [
        (Records::Saved, b"\x00".as_slice(), "saved"),
        (Records::NotSaved, b"\x01", "not-saved"),
        (Records::SetAside { file }, b"\x02\x05a.bak", "set-aside"),
    ] {
        assert_eq!(records.to_string(), name);
        has_its_bytes_and_is_read_from_them(&FromHolder::Records(records), 43, bytes);
    }
}

fn has_these_bytes<Value: Serialize>(values: &[(Value, &[u8])]) {
    for (value, bytes) in values {
        assert_eq!(postcard::to_allocvec(value).unwrap(), *bytes);
    }
}

#[test]
fn each_value_of_a_status_record_has_its_byte() {
    has_these_bytes(&[
        (Status::Idle, b"\x00"),
        (Status::Working, b"\x01"),
        (Status::Done, b"\x02"),
        (Status::Blocked, b"\x03"),
        (Status::Error, b"\x04"),
    ]);
    has_these_bytes(&[
        (BlockedBy::Permission, b"\x00"),
        (BlockedBy::Question, b"\x01"),
        (BlockedBy::Auth, b"\x02"),
    ]);
}

#[test]
fn each_thing_that_a_close_would_stop_has_its_byte() {
    has_these_bytes(&[
        (WouldStop::TheAgent, b"\x00"),
        (WouldStop::TheCommandInTheDrawer, b"\x01"),
        (WouldStop::Both, b"\x02"),
    ]);
}

#[test]
fn each_part_of_a_look_has_its_byte() {
    has_these_bytes(&[
        (Underline::None, b"\x00"),
        (Underline::Straight, b"\x01"),
        (Underline::Double, b"\x02"),
        (Underline::Curly, b"\x03"),
        (Underline::Dotted, b"\x04"),
        (Underline::Dashed, b"\x05"),
    ]);
    for (attribute, byte) in [
        (Attribute::Bold, 0x01),
        (Attribute::Faint, 0x02),
        (Attribute::Italic, 0x04),
        (Attribute::Blinking, 0x08),
        (Attribute::Reversed, 0x10),
        (Attribute::Hidden, 0x20),
        (Attribute::StruckOut, 0x40),
        (Attribute::Overlined, 0x80),
    ] {
        let attributes = Attributes::default().with(attribute);
        has_these_bytes(&[(attributes, &[byte])]);
        assert!(attributes.have(attribute), "{attribute:?}");
        assert!(!Attributes::default().have(attribute), "{attribute:?}");
    }
}

#[test]
fn attributes_add_up() {
    let both = Attributes::default()
        .with(Attribute::Bold)
        .with(Attribute::Italic)
        .with(Attribute::Bold);
    has_these_bytes(&[(both, b"\x05")]);
}

#[test]
fn each_mode_and_each_look_of_the_cursor_has_its_byte() {
    has_these_bytes(&[
        (CursorShape::OfTheViewer, b"\x00"),
        (CursorShape::Block, b"\x01"),
        (CursorShape::Underline, b"\x02"),
        (CursorShape::Bar, b"\x03"),
    ]);
    has_these_bytes(&[
        (MouseReports::None, b"\x00"),
        (MouseReports::Presses, b"\x01"),
        (MouseReports::Drags, b"\x02"),
        (MouseReports::AllMotion, b"\x03"),
    ]);
    let mut all = SetModes::default();
    for (mode, byte) in [
        (Mode::CursorKeysInTheApplicationForm, 0x01),
        (Mode::KeypadInTheApplicationForm, 0x02),
        (Mode::MouseInTheSgrForm, 0x04),
        (Mode::WheelSendsCursorKeys, 0x08),
        (Mode::FocusIsReported, 0x10),
        (Mode::PasteIsMarked, 0x20),
    ] {
        has_these_bytes(&[(SetModes::default().with(mode), &[byte])]);
        assert!(!all.hold(mode), "{mode:?}");
        all = all.with(mode);
        assert!(all.hold(mode), "{mode:?}");
    }
    has_these_bytes(&[(all, b"\x3F")]);
}

#[test]
fn a_viewer_reads_no_message_of_a_viewer() {
    assert_eq!(FromHolder::read(&[7, 0]), Err(Fault::UnknownKind(7)));
}
