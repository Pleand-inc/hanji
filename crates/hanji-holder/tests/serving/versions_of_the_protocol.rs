#![cfg(test)]

use std::collections::BTreeSet;

use hanji_protocol::answer::{InputRefusal, Outcome, Refusal};
use hanji_protocol::closing::Reason;
use hanji_protocol::first::FirstMessage;
use hanji_protocol::holder::FromHolder;
use hanji_protocol::numbers::{RequestNumber, TabNumber};
use hanji_protocol::purpose::Purpose;
use hanji_protocol::tabs::{Tab, TabChange};
use hanji_protocol::terminal::Status;
use hanji_protocol::versions::Versions;
use hanji_protocol::viewer::{
    Colours, FromViewer, Rgb, Secret, Session, StartReport, StartResult, Tell,
};

use crate::agents::{Agent, IS_IDLE};
use crate::commands_of_an_agent::{ASKED, PLACE, opens_with_its_secret_in};
use crate::newer::a_new_version_takes_over;
use crate::plan::RECORDS_FIND_NO_ROOM;
use crate::viewer::{ROOM, Viewer, first_message, room};
use crate::world::{World, sending};

const THE_VERSION_WITHOUT_A_SENT_TEXT: Versions = Versions {
    lowest: 2,
    highest: 2,
};
const THE_VERSIONS_WITHOUT_A_NAMED_RELAY: Versions = Versions {
    lowest: 2,
    highest: 3,
};
const THOSE_OF_BEFORE: [Versions; 2] = [
    THE_VERSION_WITHOUT_A_SENT_TEXT,
    THE_VERSIONS_WITHOUT_A_NAMED_RELAY,
];
const EACH_KIND_FROM_THE_HOLDER: [&str; 12] = [
    "first answer",
    "tabs",
    "terminal",
    "bell",
    "clipboard",
    "screen",
    "history",
    "answer",
    "input refused",
    "size refused",
    "records",
    "closing",
];

const fn kind_of(message: &FromHolder) -> &'static str {
    match message {
        FromHolder::FirstAnswer(_) => "first answer",
        FromHolder::Tabs(_) => "tabs",
        FromHolder::Terminal(_) => "terminal",
        FromHolder::Bell(_) => "bell",
        FromHolder::Clipboard(_) => "clipboard",
        FromHolder::Screen(_) => "screen",
        FromHolder::History(_) => "history",
        FromHolder::Answer(_) => "answer",
        FromHolder::InputRefused(_) => "input refused",
        FromHolder::SizeRefused(_) => "size refused",
        FromHolder::Records(_) => "records",
        FromHolder::Closing(_) => "closing",
    }
}

fn agreed_version_of(viewer: &mut Viewer) -> u16 {
    viewer.until("the first answer", |viewer| viewer.greeting.is_some());
    viewer.greeting.as_ref().unwrap().agreed_version
}

fn viewer_that_speaks(versions: Versions, world: &World) -> Viewer {
    let mut viewer = Viewer::that_speaks(world.connection(), versions);
    assert_eq!(agreed_version_of(&mut viewer), versions.highest);
    viewer
}

fn reporter_that_speaks(versions: Versions, world: &World) -> Viewer {
    let first = FirstMessage {
        versions,
        ..first_message(Purpose::Report)
    };
    let mut reporter = Viewer::that_begins_with(world.connection(), &first);
    assert_eq!(agreed_version_of(&mut reporter), versions.highest);
    reporter
}

const fn each_change_of(tab: &Tab, other: TabNumber) -> [TabChange; 4] {
    [
        TabChange::Move {
            tab: other,
            place_from_1: 1,
        },
        TabChange::OpenDrawer {
            tab: tab.number,
            room: ROOM,
        },
        TabChange::CloseDrawer { tab: tab.number },
        TabChange::Close {
            tab: other,
            is_confirmed: true,
        },
    ]
}

#[test]
fn a_viewer_of_this_build_attaches_under_the_version_that_brings_the_relay() {
    let world = World::named("this-build");
    assert_eq!(agreed_version_of(&mut world.viewer()), 4);
}

#[test]
fn a_program_that_speaks_the_versions_2_and_3_sends_a_text_under_the_version_3() {
    let world = World::named("both-versions");
    let mut viewer = world.viewer();
    let agent = Agent::that_says((&world, &mut viewer), "s1", IS_IDLE);
    let mut reporter = reporter_that_speaks(THE_VERSIONS_WITHOUT_A_NAMED_RELAY, &world);
    assert_eq!(reporter.ask(sending("s1", "ls")), Outcome::Accepted);
    agent.has_read_only((&world, &mut viewer), "ls\r");
}

#[test]
fn each_message_of_a_viewer_of_a_version_before_is_carried_out() {
    for versions in THOSE_OF_BEFORE {
        each_message_of_a_viewer_is_carried_out_under(versions);
    }
}

fn each_message_of_a_viewer_is_carried_out_under(versions: Versions) {
    let world = World::named(&format!("viewer-of-{}", versions.highest));
    let mut viewer = viewer_that_speaks(versions, &world);
    let tab = viewer.opens_lines("read line; echo read $line; exit 3");
    let other = viewer.opens_lines("exec cat").number;
    viewer.shows(&[tab.agent]);
    viewer.looks_at(Some(tab.number), true);
    let wider = room(100, 30);
    viewer.has_room(tab.agent, wider);
    viewer.until_its_size_is(tab.agent, wider.size);
    let colour = Rgb {
        red: 0,
        green: 0,
        blue: 0,
    };
    viewer.send(&FromViewer::Colours(Colours {
        text: colour,
        background: colour,
    }));
    viewer.types(tab.agent, "typed\n");
    viewer.until_it_shows(tab.agent, "read typed");
    viewer.until_it_ended(tab.agent);
    assert!(viewer.reads_history(tab.agent, (0, 1)).is_ok());
    assert_eq!(viewer.starts(tab.agent), Outcome::Accepted);
    let name = TabChange::Name {
        tab: tab.number,
        name: "named".to_owned(),
    };
    for change in [name].into_iter().chain(each_change_of(&tab, other)) {
        assert_eq!(
            viewer.changes(change.clone()),
            Outcome::Accepted,
            "{change:?}"
        );
    }
    let left = viewer.tabs.iter().map(|tab| tab.name.as_str());
    assert_eq!(left.collect::<Vec<_>>(), ["named"]);
    assert_eq!(viewer.closing, None);
}

#[test]
fn each_message_of_a_program_of_a_version_before_is_answered() {
    for versions in THOSE_OF_BEFORE {
        each_message_of_a_program_is_answered_under(versions);
    }
}

fn each_message_of_a_program_is_answered_under(versions: Versions) {
    let world = World::named(&format!("program-of-{}", versions.highest));
    let mut viewer = world.viewer();
    let tab = opens_with_its_secret_in(&world, &mut viewer, "secret");
    let secret = Secret::new(world.secret_in("secret"));
    let mut reporter = reporter_that_speaks(versions, &world);
    let named = reporter.ask(|request| {
        FromViewer::Session(Session {
            request,
            secret: secret.clone(),
            session: "s1".to_owned(),
            prompt: None,
        })
    });
    let told = reporter.ask(|request| {
        FromViewer::Tell(Tell {
            request,
            secret,
            asked: Some(ASKED.to_owned()),
            place: Some(PLACE.to_owned()),
        })
    });
    let started = reporter.ask(|request| {
        FromViewer::StartReport(StartReport {
            request,
            secret: Secret::new("the secret of no start".to_owned()),
            result: StartResult::Runs,
        })
    });
    assert_eq!(
        [named, told, started],
        [
            Outcome::Accepted,
            Outcome::Accepted,
            Outcome::Refused(Refusal::TerminalUnknown)
        ]
    );
    viewer.until_the_texts_are(tab, [ASKED, PLACE]);
}

#[test]
fn a_viewer_of_the_version_before_gets_each_kind_of_message() {
    let world = World::named("told-under-before");
    let mut viewer = viewer_that_speaks(THE_VERSION_WITHOUT_A_SENT_TEXT, &world);
    let tab = viewer.opens_lines(&format!(
        "read line; printf 'a line\\033]2;a title\\007{IS_IDLE}\\007\\033]52;c;YWJj\\033\\\\'
         read line; exit 0"
    ));
    viewer.opens_a_drawer_in(tab.number);
    viewer.shows(&[tab.agent]);
    viewer.types(tab.agent, "\n");
    viewer.until("the text to copy", |viewer| {
        viewer
            .got
            .iter()
            .any(|message| matches!(message, FromHolder::Clipboard(_)))
    });
    viewer.until_it_shows(tab.agent, "a line");
    viewer.until_it_reports(tab.agent, Status::Idle);
    let title = viewer.terminals[&tab.agent].title.as_deref();
    assert_eq!(title, Some("a title"));
    assert!(viewer.reads_history(tab.agent, (0, 1)).is_ok());
    viewer.types(tab.agent, "\n");
    viewer.until_it_ended(tab.agent);
    viewer.types(tab.agent, "too late");
    viewer.has_room(tab.agent, room(0, ROOM.size.rows));
    world.holds(RECORDS_FIND_NO_ROOM);
    viewer.changes(TabChange::Name {
        tab: tab.number,
        name: "named".to_owned(),
    });
    viewer.until("word of the records", |viewer| !viewer.records.is_empty());
    world.holds_no_more(RECORDS_FIND_NO_ROOM);
    a_new_version_takes_over(&world);
    assert_eq!(viewer.until_it_is_closed(), Some(Reason::HandedOver));
    assert_eq!(
        viewer.input_refusals,
        [(tab.agent, InputRefusal::NotRunning)]
    );
    assert_eq!(viewer.size_refusals, [tab.agent]);
    assert_eq!(
        viewer.got.iter().map(kind_of).collect::<BTreeSet<_>>(),
        BTreeSet::from(EACH_KIND_FROM_THE_HOLDER)
    );
}

#[test]
fn a_text_under_the_version_before_is_malformed_and_reaches_no_program() {
    let world = World::named("text-under-before");
    let mut viewer = world.viewer();
    let agent = Agent::that_says((&world, &mut viewer), "s1", IS_IDLE);
    let mut reporter = reporter_that_speaks(THE_VERSION_WITHOUT_A_SENT_TEXT, &world);
    reporter.send(&sending("s1", "ls")(RequestNumber(1)));
    assert_eq!(
        reporter.until_it_is_closed(),
        Some(Reason::MessageMalformed)
    );
    agent.has_read_only((&world, &mut viewer), "");
}
