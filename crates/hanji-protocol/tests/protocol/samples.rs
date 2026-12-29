#![cfg(test)]

use hanji_protocol::frame::message_at_the_start;
use hanji_protocol::numbers::{
    Numbering, RequestNumber, Room, SequenceNumber, Size, TabNumber, TerminalNumber,
};
use hanji_protocol::tabs::{ChangeTabs, Command, Opening, TabChange};
use hanji_protocol::viewer::{
    Colours, FromViewer, Input, InputSource, Looking, NewRoom, OpenQuickTerminal, Prompt,
    ReadHistory, Rgb, Secret, SendText, Session, Show, Shown, Start, StartReport, StartResult,
    Taken, Tell,
};

pub const REQUEST: RequestNumber = RequestNumber(7);
pub const TERMINAL: TerminalNumber = TerminalNumber(3);
pub const TAB: TabNumber = TabNumber(5);
pub const SEQUENCE: SequenceNumber = SequenceNumber {
    engine: 2,
    change: 500,
};
pub const SIZE: Size = Size {
    columns: 80,
    rows: 24,
};
pub const ROOM: Room = Room {
    size: SIZE,
    width_of_a_cell: 8,
    height_of_a_cell: 16,
};

pub fn message(kind: u8, body: &[u8]) -> Vec<u8> {
    let length = u32::try_from(body.len() + 1).unwrap();
    [length.to_le_bytes().as_slice(), &[kind], body].concat()
}

pub fn without_its_length(bytes: &[u8]) -> &[u8] {
    let (message, rest) = message_at_the_start(bytes).unwrap().unwrap();
    assert_eq!(rest, []);
    message
}

pub fn input(bytes: &[u8]) -> FromViewer {
    FromViewer::Input(Input {
        terminal: TERMINAL,
        source: InputSource::Typed,
        known_refusals_with_input_full: 1,
        bytes: bytes.to_vec(),
    })
}

fn command(program: &str, arguments: &[&str]) -> Command {
    Command {
        program: program.to_owned(),
        arguments: arguments
            .iter()
            .map(|argument| (*argument).to_owned())
            .collect(),
    }
}

fn change(change: TabChange) -> FromViewer {
    FromViewer::ChangeTabs(ChangeTabs {
        request: REQUEST,
        change,
    })
}

pub fn changes_of_the_tabs() -> Vec<(FromViewer, u8, &'static [u8])> {
    vec![
        (
            change(TabChange::Open(Opening {
                folder: "~/work".to_owned(),
                start: command("claude", &["--model", "x y"]),
                resume: Some(command("claude", &["--resume"])),
                room: ROOM,
                only_when_there_is_none: true,
            })),
            2,
            b"\x07\x00\x06~/work\x06claude\x02\x07--model\x03x y\
              \x01\x06claude\x01\x08--resume\x50\x18\x08\x10\x01",
        ),
        (
            change(TabChange::Open(Opening {
                folder: "/".to_owned(),
                start: command("claude", &[]),
                resume: None,
                room: ROOM,
                only_when_there_is_none: false,
            })),
            2,
            b"\x07\x00\x01/\x06claude\x00\x00\x50\x18\x08\x10\x00",
        ),
        (
            change(TabChange::Close {
                tab: TAB,
                is_confirmed: true,
            }),
            2,
            b"\x07\x01\x05\x01",
        ),
        (
            change(TabChange::Move {
                tab: TAB,
                place_from_1: 2,
            }),
            2,
            b"\x07\x02\x05\x02",
        ),
        (
            change(TabChange::Name {
                tab: TAB,
                name: "결제".to_owned(),
            }),
            2,
            b"\x07\x03\x05\x06\xEA\xB2\xB0\xEC\xA0\x9C",
        ),
        (
            change(TabChange::OpenDrawer {
                tab: TAB,
                room: ROOM,
            }),
            2,
            b"\x07\x04\x05\x50\x18\x08\x10",
        ),
        (
            change(TabChange::CloseDrawer { tab: TAB }),
            2,
            b"\x07\x05\x05",
        ),
    ]
}

pub fn what_an_attached_viewer_sends_of_terminals() -> Vec<(FromViewer, u8, &'static [u8])> {
    vec![
        (
            FromViewer::Start(Start {
                request: REQUEST,
                terminal: TERMINAL,
                room: ROOM,
            }),
            3,
            b"\x07\x03\x50\x18\x08\x10",
        ),
        (
            FromViewer::Show(Show {
                request: REQUEST,
                terminals: vec![
                    Shown {
                        terminal: TERMINAL,
                        room: ROOM,
                        since: Some(SEQUENCE),
                    },
                    Shown {
                        terminal: TerminalNumber(4),
                        room: ROOM,
                        since: None,
                    },
                ],
            }),
            4,
            b"\x07\x02\x03\x50\x18\x08\x10\x01\x02\xF4\x03\x04\x50\x18\x08\x10\x00",
        ),
        (
            FromViewer::Looking(Looking {
                tab: Some(TAB),
                is_in_front: true,
            }),
            5,
            b"\x01\x05\x01",
        ),
        (
            FromViewer::Looking(Looking {
                tab: None,
                is_in_front: false,
            }),
            5,
            b"\x00\x00",
        ),
        (
            FromViewer::Size(NewRoom {
                terminal: TERMINAL,
                room: ROOM,
            }),
            6,
            b"\x03\x50\x18\x08\x10",
        ),
        (input(b"ls\r"), 7, b"\x03\x00\x01\x03ls\r"),
        (
            FromViewer::Input(Input {
                terminal: TERMINAL,
                source: InputSource::Report,
                known_refusals_with_input_full: 0,
                bytes: b"\x1b[I".to_vec(),
            }),
            7,
            b"\x03\x01\x00\x03\x1b[I",
        ),
        (
            FromViewer::Taken(Taken {
                terminal: TERMINAL,
                sequence: SEQUENCE,
            }),
            8,
            b"\x03\x02\xF4\x03",
        ),
        (
            FromViewer::ReadHistory(ReadHistory {
                request: REQUEST,
                terminal: TERMINAL,
                numbering: Numbering(2),
                first_row: 4_950,
                count: 100,
            }),
            9,
            b"\x07\x03\x02\xD6\x26\x64",
        ),
        (colours(), 10, b"\xFF\xFE\xFD\x10\x20\x30"),
        (
            FromViewer::OpenQuickTerminal(OpenQuickTerminal {
                request: REQUEST,
                room: ROOM,
            }),
            15,
            b"\x07\x50\x18\x08\x10",
        ),
    ]
}

fn colours() -> FromViewer {
    FromViewer::Colours(Colours {
        text: Rgb {
            red: 0xFF,
            green: 0xFE,
            blue: 0xFD,
        },
        background: Rgb {
            red: 0x10,
            green: 0x20,
            blue: 0x30,
        },
    })
}

fn start_report(result: StartResult) -> FromViewer {
    FromViewer::StartReport(StartReport {
        request: REQUEST,
        secret: Secret::new("k9".to_owned()),
        result,
    })
}

fn session(prompt: Option<Prompt>) -> FromViewer {
    FromViewer::Session(Session {
        request: REQUEST,
        secret: Secret::new("k9".to_owned()),
        session: "s1".to_owned(),
        prompt,
    })
}

fn tell(asked: Option<&str>, place: Option<&str>) -> FromViewer {
    FromViewer::Tell(Tell {
        request: REQUEST,
        secret: Secret::new("k9".to_owned()),
        asked: asked.map(str::to_owned),
        place: place.map(str::to_owned),
    })
}

pub fn reports() -> Vec<(FromViewer, u8, &'static [u8])> {
    vec![
        (session(None), 11, b"\x07\x02k9\x02s1\x00"),
        (
            session(Some(Prompt {
                text: "fix".to_owned(),
                folder: None,
            })),
            11,
            b"\x07\x02k9\x02s1\x01\x03fix\x00",
        ),
        (
            session(Some(Prompt {
                text: "fix".to_owned(),
                folder: Some("/work".to_owned()),
            })),
            11,
            b"\x07\x02k9\x02s1\x01\x03fix\x01\x05/work",
        ),
        (
            tell(Some("fix"), Some("shop")),
            13,
            b"\x07\x02k9\x01\x03fix\x01\x04shop",
        ),
        (tell(None, None), 13, b"\x07\x02k9\x00\x00"),
        (
            FromViewer::SendText(SendText {
                request: REQUEST,
                session: "s1".to_owned(),
                text: "fix\n".to_owned(),
            }),
            14,
            b"\x07\x02s1\x04fix\n",
        ),
        (start_report(StartResult::Runs), 12, b"\x07\x02k9\x00"),
        (
            start_report(StartResult::FolderMissing),
            12,
            b"\x07\x02k9\x01",
        ),
        (
            start_report(StartResult::CommandMissing),
            12,
            b"\x07\x02k9\x02",
        ),
        (
            start_report(StartResult::ShellNotStarted),
            12,
            b"\x07\x02k9\x03",
        ),
    ]
}

pub fn what_an_attached_viewer_sends() -> Vec<(FromViewer, u8, &'static [u8])> {
    [
        changes_of_the_tabs(),
        what_an_attached_viewer_sends_of_terminals(),
    ]
    .concat()
}
