use hanji_protocol::numbers::{TabNumber, TerminalNumber};
use hanji_protocol::tabs::Tab;
use hanji_protocol::terminal::{BlockedBy, Status};

use crate::pipe::shape::Size;
use crate::pipe::told::Appearance;
use crate::view::{Condition, Connection, Shown, StatusOfATab, TerminalOfATab, View, ViewedTab};

const MOST_TABS: u64 = 64;
const BYTES_OF_THE_LONG_NAME: usize = 1_024;
const LETTERS_OF_THE_LONG_NAME: &str = "긴 이름 🦀👩‍💻 ";
const CHARACTERS_OF_THE_LONG_PLACE_TEXT: usize = 80;
const LETTERS_OF_THE_LONG_PLACE_TEXT: &str = "a-long-place-";
const CONDITIONS: [Condition; 3] = [Condition::Running, Condition::Ended, Condition::Off];
const STATUSES: [Option<(Status, Option<BlockedBy>)>; 9] = [
    None,
    Some((Status::Idle, None)),
    Some((Status::Working, None)),
    Some((Status::Done, None)),
    Some((Status::Error, None)),
    Some((Status::Blocked, None)),
    Some((Status::Blocked, Some(BlockedBy::Permission))),
    Some((Status::Blocked, Some(BlockedBy::Question))),
    Some((Status::Blocked, Some(BlockedBy::Auth))),
];

#[derive(Clone, PartialEq, Debug)]
pub struct AwkwardView {
    pub name: &'static str,
    pub view: View,
}

fn tab(number: u64) -> ViewedTab {
    ViewedTab {
        tab: Tab {
            number: TabNumber(number),
            name: format!("tab {number}"),
            place: String::new(),
            folder: "/Users/hanji/work".to_owned(),
            agent: TerminalNumber(number),
            drawer: None,
            drawer_is_open: false,
            last_report_was_seen: number.is_multiple_of(2),
        },
        condition: Condition::Running,
        status: None,
        is_the_shell_running: false,
    }
}

fn view_of(tabs: Vec<ViewedTab>) -> View {
    View {
        selected: tabs.first().map(|held| held.tab.number),
        tabs,
        size: Size {
            width: 1_200.0,
            height: 800.0,
        },
        is_active: true,
        connection: Connection::Attached,
        device: "이 컴퓨터".to_owned(),
        font_size: 14.0,
        ..View::default()
    }
}

fn tabs_of_every_kind() -> Vec<ViewedTab> {
    let conditions = CONDITIONS.iter().cycle();
    let statuses = STATUSES
        .iter()
        .flat_map(|status| [status; CONDITIONS.len()])
        .cycle();
    (1..=MOST_TABS)
        .zip(conditions.zip(statuses))
        .map(|(number, (condition, status))| {
            let has_long_texts = number.is_multiple_of(2);
            let held = tab(number);
            ViewedTab {
                tab: Tab {
                    place: has_long_texts.then(long_place_text).unwrap_or_default(),
                    ..held.tab
                },
                condition: *condition,
                status: status.map(|(status, kind)| StatusOfATab {
                    status,
                    kind,
                    message: has_long_texts.then(|| "파일을 고쳐도 될까요?".to_owned()),
                }),
                ..held
            }
        })
        .collect()
}

fn long_place_text() -> String {
    LETTERS_OF_THE_LONG_PLACE_TEXT
        .chars()
        .cycle()
        .take(CHARACTERS_OF_THE_LONG_PLACE_TEXT)
        .collect()
}

fn with_a_long_name() -> ViewedTab {
    let mut name = LETTERS_OF_THE_LONG_NAME.repeat(BYTES_OF_THE_LONG_NAME);
    name.truncate(name.floor_char_boundary(BYTES_OF_THE_LONG_NAME));
    let held = tab(1);
    ViewedTab {
        tab: Tab { name, ..held.tab },
        ..held
    }
}

fn with_an_open_drawer() -> ViewedTab {
    let held = tab(1);
    ViewedTab {
        tab: Tab {
            drawer: Some(TerminalNumber(MOST_TABS + 1)),
            drawer_is_open: true,
            ..held.tab
        },
        is_the_shell_running: true,
        ..held
    }
}

#[must_use]
pub fn view_with_one_tab() -> View {
    view_of(vec![tab(1)])
}

#[must_use]
pub fn awkward_views() -> [AwkwardView; 9] {
    let with_one_tab = view_with_one_tab();
    [
        AwkwardView {
            name: "the view that has no tab",
            view: view_of(Vec::new()),
        },
        AwkwardView {
            name: "the view with one tab",
            view: with_one_tab.clone(),
        },
        AwkwardView {
            name: "the view with 64 tabs",
            view: view_of(tabs_of_every_kind()),
        },
        AwkwardView {
            name: "the view with a name of 1 KiB",
            view: view_of(vec![with_a_long_name()]),
        },
        AwkwardView {
            name: "the view with an open drawer",
            view: View {
                focus: TerminalOfATab::Drawer,
                ..view_of(vec![with_an_open_drawer()])
            },
        },
        AwkwardView {
            name: "the view with a window of 480 by 320 points",
            view: View {
                size: Size {
                    width: 480.0,
                    height: 320.0,
                },
                ..with_one_tab.clone()
            },
        },
        AwkwardView {
            name: "the view in the dark appearance",
            view: View {
                appearance: Appearance::Dark,
                ..with_one_tab.clone()
            },
        },
        AwkwardView {
            name: "the view with open settings",
            view: View {
                shown: Shown::Settings,
                ..with_one_tab.clone()
            },
        },
        AwkwardView {
            name: "the view with a lost connection",
            view: View {
                connection: Connection::Lost,
                ..with_one_tab
            },
        },
    ]
}
