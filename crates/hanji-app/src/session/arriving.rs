use std::time::{Duration, Instant};

use hanji_configuration::view::TerminalOfATab;
use hanji_protocol::answer::{Answer, Outcome};
use hanji_protocol::holder::FromHolder;
use hanji_protocol::numbers::{Room, TabNumber, TerminalNumber};
use hanji_protocol::screen::Screen;
use hanji_protocol::viewer::{Colours, FromViewer, Show, Shown, Taken};

use crate::computer::Computer;
use crate::holder::link::Happened;
use crate::holder::shown::ShownHolder;
use crate::rooms::RoomOfATerminal;
use crate::session::laying_out::EACH_TERMINAL_OF_A_TAB;

const LONGEST_WAIT_FOR_ANOTHER_HOLDER: Duration = Duration::from_secs(20);

#[derive(Clone, PartialEq, Eq, Debug)]
pub(super) enum NotArrived {
    WasCut,
    CannotBeUsed(String),
}

#[derive(Debug)]
pub(super) struct Arriving {
    pub(super) link: ShownHolder,
    pub(super) computer: Computer,
    pub(super) shown: Option<TabNumber>,
    pub(super) rooms: Option<Vec<RoomOfATerminal>>,
    pub(super) colours: Option<Colours>,
    pub(super) has_to_take: Vec<Taken>,
    pub(super) told_beside: Vec<FromHolder>,
    pub(super) gives_up_at: Instant,
}

impl Arriving {
    pub(super) fn over(link: ShownHolder, now: Instant) -> Self {
        Self {
            link,
            computer: Computer::default(),
            shown: None,
            rooms: None,
            colours: None,
            has_to_take: Vec::new(),
            told_beside: Vec::new(),
            gives_up_at: now + LONGEST_WAIT_FOR_ANOTHER_HOLDER,
        }
    }

    pub(super) fn take(&mut self, happened: Happened) -> Result<(), NotArrived> {
        match happened {
            Happened::Attached { .. } => {
                self.computer = Computer::default();
                self.rooms = None;
                self.colours = None;
                self.has_to_take.clear();
            }
            Happened::Told(told) => self.hear(told),
            Happened::Lost => return Err(NotArrived::WasCut),
            Happened::CannotBeUsed(reason) => {
                return Err(NotArrived::CannotBeUsed(reason.text().to_owned()));
            }
            Happened::HandedOver | Happened::TheOldVersionGoesOn => {}
        }
        Ok(())
    }

    fn hear(&mut self, told: FromHolder) {
        match told {
            FromHolder::Tabs(tabs) => {
                self.computer.take_the_tabs(tabs);
                self.shown = self
                    .shown
                    .filter(|tab| self.computer.tab(*tab).is_some())
                    .or_else(|| self.computer.neighbour_of(0));
            }
            FromHolder::Terminal(terminal) => self.computer.take_the_terminal(terminal, None),
            FromHolder::TerminalInADistribution(told) => self
                .computer
                .take_the_terminal(told.terminal, Some(told.distribution)),
            FromHolder::Screen(screen) => self.hear_a_screen(screen),
            FromHolder::Answer(Answer {
                outcome: Outcome::Refused(refusal),
                ..
            }) => {
                eprintln!("hanji-app: the holder refused: {refusal}");
                self.rooms = None;
            }
            FromHolder::Records(_) => self.told_beside.push(told),
            FromHolder::Answer(_)
            | FromHolder::Clipboard(_)
            | FromHolder::History(_)
            | FromHolder::InputRefused(_)
            | FromHolder::Bell(_)
            | FromHolder::SizeRefused(_)
            | FromHolder::FirstAnswer(_)
            | FromHolder::Closing(_) => {}
        }
    }

    fn hear_a_screen(&mut self, screen: Screen) {
        let terminal = screen.terminal;
        let taken = self
            .computer
            .terminal_mut(terminal)
            .and_then(|known| known.contents.take(screen));
        if let Some(taken) = taken {
            self.has_to_take.push(Taken {
                terminal,
                sequence: taken.sequence,
            });
        }
    }

    pub(super) fn prefers(&mut self, tab: Option<TabNumber>) {
        if self.rooms.is_none()
            && let Some(tab) = tab.filter(|tab| self.computer.tab(*tab).is_some())
        {
            self.shown = Some(tab);
        }
    }

    pub(super) fn terminals_to_show(&self) -> Option<Vec<(TerminalOfATab, TerminalNumber)>> {
        if !self.link.is_attached() || !self.computer.has_told_its_tabs() {
            return None;
        }
        let Some(tab) = self.shown else {
            return Some(Vec::new());
        };
        let terminals: Vec<_> = EACH_TERMINAL_OF_A_TAB
            .into_iter()
            .filter_map(|which| Some((which, self.computer.terminal_of(tab, which)?)))
            .collect();
        terminals
            .iter()
            .all(|(_, terminal)| self.computer.terminal(*terminal).is_some())
            .then_some(terminals)
    }

    pub(super) fn ask_for_the_screens(
        &mut self,
        (rooms, colours): (Vec<RoomOfATerminal>, Colours),
    ) {
        let holds_the_same = |before: &Vec<RoomOfATerminal>| {
            let numbers = |rooms: &[(TerminalNumber, Room)]| -> Vec<TerminalNumber> {
                rooms.iter().map(|(terminal, _)| *terminal).collect()
            };
            numbers(before) == numbers(&rooms)
        };
        if self.rooms.as_ref().is_some_and(holds_the_same) {
            return;
        }
        self.colours = Some(colours);
        self.link.send(FromViewer::Colours(colours));
        let request = self.link.next_request();
        self.link.send(FromViewer::Show(Show {
            request,
            terminals: rooms
                .iter()
                .map(|(terminal, room)| Shown {
                    terminal: *terminal,
                    room: *room,
                    since: None,
                })
                .collect(),
        }));
        self.rooms = Some(rooms);
    }

    pub(super) fn is_there(&self) -> bool {
        let has_its_rows = |(terminal, _): &RoomOfATerminal| {
            self.computer
                .terminal(*terminal)
                .is_some_and(|known| !known.runs() || known.contents.since().is_some())
        };
        self.link.is_attached()
            && self
                .rooms
                .as_ref()
                .is_some_and(|rooms| rooms.iter().all(has_its_rows))
    }
}
