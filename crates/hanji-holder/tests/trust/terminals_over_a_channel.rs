#![cfg(test)]

use std::fs;

use hanji_protocol::answer::{Outcome, Refusal};
use hanji_protocol::numbers::{Numbering, RequestNumber, Room, Size, TabNumber, TerminalNumber};
use hanji_protocol::tabs::{ChangeTabs, Opening, TabChange};
use hanji_protocol::versions::{SPOKEN, Versions};
use hanji_protocol::viewer::{FromViewer, ReadHistory, Show, Shown};

use crate::desk::{Desk, Line, OverAChannel, ROOM, opening};
use crate::device::Device;
use crate::on_this_system::line_that_prints_ran_42_and_writes_it_into;
use crate::visited::Visited;
use crate::world::{World, wait_until};

const NO_TAB: TabNumber = TabNumber(9_999);
const NO_TERMINAL: TerminalNumber = TerminalNumber(9_999);

fn attached_from_elsewhere(name: &str, laptop: &Device) -> (World, Desk<OverAChannel>) {
    attached_from_elsewhere_that_speaks(SPOKEN, name, laptop)
}

fn attached_from_elsewhere_that_speaks(
    versions: Versions,
    name: &str,
    laptop: &Device,
) -> (World, Desk<OverAChannel>) {
    let mut world = World::planned(name);
    fs::write(world.base.join(".zshrc"), "").unwrap();
    world.start();
    let mut visited = Visited::in_the_world_of_an_app(world, &[laptop]);
    let visit = visited.is_asked_by(laptop).opened();
    let desk = Desk::elsewhere_that_speaks(versions, visit, visited.relay);
    (visited.world, desk)
}

#[test]
fn a_viewer_of_a_version_before_opens_a_tab_over_a_channel() {
    let laptop = Device::named("집 맥북", 182);
    for version in [2, 3, 4, 5] {
        let alone = Versions {
            lowest: version,
            highest: version,
        };
        let name = format!("version-{version}-from-elsewhere");
        let (_world, mut elsewhere) = attached_from_elsewhere_that_speaks(alone, &name, &laptop);
        assert_eq!(elsewhere.agreed_version, Some(version));
        let tab = elsewhere.opens(opening("read line; echo got $line; exec cat"));
        elsewhere.looks_at(&[tab.agent]);
        elsewhere.types(tab.agent, "a line\n");
        elsewhere.until_it_shows(tab.agent, "got a line");
        assert_eq!(elsewhere.closing, None);
    }
}

#[test]
fn a_tab_and_its_drawer_that_are_opened_from_elsewhere_run_here_and_are_shown_at_both() {
    let laptop = Device::named("집 맥북", 180);
    let (world, mut elsewhere) = attached_from_elsewhere("tab-from-elsewhere", &laptop);
    let mut here = Desk::at_the_computer(&world);
    let tab = elsewhere.opens(opening("echo the agent is here; exec cat"));
    let opens_the_drawer = TabChange::OpenDrawer {
        tab: tab.number,
        room: ROOM,
    };
    assert_eq!(elsewhere.changes(opens_the_drawer), Outcome::Accepted);
    let drawer = elsewhere.tab(tab.number).drawer.unwrap();
    here.until("the tab with its drawer", |desk| {
        let mut tabs = desk.tabs.iter().flatten();
        tabs.any(|shown| shown.number == tab.number && shown.drawer == Some(drawer))
    });
    elsewhere.looks_at(&[tab.agent, drawer]);
    here.looks_at(&[tab.agent, drawer]);
    let ran = world.base.join("ran");
    elsewhere.types(drawer, &line_that_prints_ran_42_and_writes_it_into(&ran));
    wait_until("the command that ran at the computer", || {
        fs::read_to_string(&ran).is_ok_and(|text| text.trim_end() == "ran 42")
    });
    for text in [(tab.agent, "the agent is here"), (drawer, "ran 42")] {
        elsewhere.until_it_shows(text.0, text.1);
        here.until_it_shows(text.0, text.1);
    }
}

fn opens_in_no_folder(request: RequestNumber) -> FromViewer {
    FromViewer::ChangeTabs(ChangeTabs {
        request,
        change: TabChange::Open(Opening {
            folder: "/no/such/folder".to_owned(),
            ..opening("exec cat")
        }),
    })
}

fn opens_a_drawer_of_no_tab(request: RequestNumber) -> FromViewer {
    FromViewer::ChangeTabs(ChangeTabs {
        request,
        change: TabChange::OpenDrawer {
            tab: NO_TAB,
            room: ROOM,
        },
    })
}

fn shows_no_terminal_in(room: Room) -> impl Fn(RequestNumber) -> FromViewer {
    move |request| {
        FromViewer::Show(Show {
            request,
            terminals: vec![Shown {
                terminal: NO_TERMINAL,
                room,
                since: None,
            }],
        })
    }
}

fn reads_no_row(request: RequestNumber) -> FromViewer {
    FromViewer::ReadHistory(ReadHistory {
        request,
        terminal: NO_TERMINAL,
        numbering: Numbering(0),
        first_row: 0,
        count: 0,
    })
}

fn refusals_at<L: Line>(desk: &mut Desk<L>) -> Vec<Outcome> {
    let too_narrow = Room {
        size: Size {
            columns: 1,
            rows: 24,
        },
        ..ROOM
    };
    vec![
        desk.asks(opens_in_no_folder),
        desk.asks(opens_a_drawer_of_no_tab),
        desk.asks(shows_no_terminal_in(ROOM)),
        desk.asks(shows_no_terminal_in(too_narrow)),
        desk.asks(reads_no_row),
    ]
}

#[test]
fn a_request_that_the_holder_refuses_gets_the_same_error_over_a_channel_as_at_the_computer() {
    let laptop = Device::named("집 맥북", 181);
    let (world, mut elsewhere) = attached_from_elsewhere("refused-elsewhere", &laptop);
    let from_elsewhere = refusals_at(&mut elsewhere);
    assert_eq!(
        from_elsewhere[..3],
        [
            Outcome::Refused(Refusal::FolderMissing {
                folder: "/no/such/folder".to_owned()
            }),
            Outcome::Refused(Refusal::NoSuchTab),
            Outcome::Refused(Refusal::TerminalUnknown),
        ]
    );
    assert!(
        from_elsewhere
            .iter()
            .all(|outcome| matches!(outcome, Outcome::Refused(_)))
    );
    let at_the_computer = refusals_at(&mut Desk::at_the_computer(&world));
    assert_eq!(from_elsewhere, at_the_computer);
}
