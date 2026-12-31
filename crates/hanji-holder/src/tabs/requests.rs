use std::path::Path;

use hanji_protocol::answer::{Outcome, Refusal};
use hanji_protocol::numbers::{Room, TabNumber, TerminalNumber};
use hanji_protocol::tabs::{ChangeTabs, Opening, TabChange};
use hanji_protocol::viewer::Start;

use super::commands::{Plan, shell_in};
use super::names::name_from_a_person;
use super::reaction::{Act, Asker, Reaction, Saving, Sent};
use super::tab::{Drawer, Tab};
use super::table::Tabs;
use super::terminal::{Starting, Terminal};
use crate::records::Texts;
use crate::rules::is_a_place;

const MOST_TABS: usize = 64;

fn closing(terminals: impl Iterator<Item = Terminal>) -> Reaction {
    terminals.fold(Reaction::default(), |mut reaction, terminal| {
        reaction.acts.push(Act::Close(terminal.number));
        reaction.answering(
            &terminal.starting.unwrap_or_default().askers,
            &Outcome::Refused(Refusal::TerminalUnknown),
        )
    })
}

fn place_among(tabs: usize, place_from_1: u32) -> Result<usize, Refusal> {
    match usize::try_from(place_from_1) {
        Ok(place) if is_a_place(place, tabs) => Ok(place - 1),
        Ok(_) | Err(_) => Err(Refusal::NoSuchPlace),
    }
}

impl Plan {
    fn open_the_drawer(&self, drawer: &mut Drawer, start: (Asker, Room)) -> Reaction {
        let (asker, _) = start;
        if drawer.terminal.lets_wait_for_its_start(asker) {
            return Reaction::default();
        }
        let was_open = drawer.is_open;
        drawer.is_open = true;
        if drawer.terminal.ran_before() {
            return Reaction {
                list_changed: !was_open,
                ..Reaction::default()
            }
            .answering(&[asker], &Outcome::Accepted);
        }
        self.start_the_shell(drawer, start)
    }

    fn start_the_shell(&self, drawer: &mut Drawer, start: (Asker, Room)) -> Reaction {
        let (asker, room) = start;
        drawer.terminal.starting = Some(Starting {
            askers: vec![asker],
            ..Starting::default()
        });
        Reaction {
            acts: vec![Act::Start(shell_in(
                &self.folder,
                drawer.terminal.number,
                room,
            ))],
            ..Reaction::default()
        }
    }
}

impl Tabs {
    #[must_use]
    pub fn change(
        &mut self,
        (sent, home): (Sent<ChangeTabs>, &Path),
        runs_a_command: impl Fn(TerminalNumber) -> bool,
    ) -> Reaction {
        let asker = Asker {
            by: sent.by,
            request: sent.message.request,
        };
        let result = match sent.message.change {
            TabChange::Open(opening) => return self.open(asker, (opening, home)),
            TabChange::OpenDrawer { tab, room } => return self.open_drawer(tab, (asker, room)),
            TabChange::Close { tab, is_confirmed } => {
                let would_stop = self
                    .tab(tab)
                    .filter(|_| !is_confirmed)
                    .and_then(|tab| tab.would_stop(runs_a_command));
                match would_stop {
                    Some(work) => Err(Refusal::NeedsConfirmation(work)),
                    None => self.close(tab),
                }
            }
            TabChange::Move { tab, place_from_1 } => self.move_to(tab, place_from_1),
            TabChange::Name { tab, name } => self.name(tab, &name),
            TabChange::CloseDrawer { tab } => self.close_drawer(tab),
        };
        Reaction::answering_the_result(asker, result)
    }

    #[must_use]
    pub fn start(&mut self, sent: Sent<Start>) -> Reaction {
        let Start {
            request,
            terminal,
            room,
        } = sent.message;
        let asker = Asker {
            by: sent.by,
            request,
        };
        let Some(tab) = self
            .in_order
            .iter_mut()
            .find(|tab| tab.shown_terminals().any(|known| known.number == terminal))
        else {
            return Reaction::refusing(asker, Refusal::TerminalUnknown);
        };
        let known = match &mut tab.drawer {
            Some(drawer) if drawer.terminal.number == terminal => &mut drawer.terminal,
            Some(_) | None => &mut tab.agent.terminal,
        };
        if known.is_running() {
            return Reaction::refusing(asker, Refusal::AlreadyRunning);
        }
        if known.lets_wait_for_its_start(asker) {
            return Reaction::default();
        }
        let reaction = match &mut tab.drawer {
            Some(drawer) if drawer.terminal.number == terminal => {
                tab.plan.start_the_shell(drawer, (asker, room))
            }
            Some(_) | None => Reaction {
                acts: vec![Act::Start(tab.begin_the_agent(asker, room))],
                ..Reaction::default()
            },
        };
        Reaction {
            terminals_changed: vec![terminal],
            ..reaction
        }
    }

    fn open(&mut self, asker: Asker, (opening, home): (Opening, &Path)) -> Reaction {
        if opening.only_when_there_is_none {
            if let Some(first) = self.in_order.first() {
                let outcome = Outcome::AcceptedWithTab(first.number);
                return Reaction::default().answering(&[asker], &outcome);
            }
            if let Some(opened) = self.openings.first_mut()
                && opened.agent.terminal.lets_wait_for_its_start(asker)
            {
                return Reaction::default();
            }
        }
        if self.in_order.len() + self.openings.len() >= MOST_TABS {
            return Reaction::refusing(asker, Refusal::TooManyTabs);
        }
        let texts = Texts::of_a_new_tab_in(&opening.folder, home);
        let plan = Plan {
            folder: opening.folder,
            start: opening.start,
            resume: opening.resume,
        };
        let mut tab = Tab {
            texts,
            ..Tab::new(self.numbers.next_tab(), self.numbers.next_terminal(), plan)
        };
        let start = tab.begin_the_agent(asker, opening.room);
        self.openings.push(tab);
        Reaction {
            acts: vec![Act::Start(start)],
            ..Reaction::default()
        }
    }

    fn open_drawer(&mut self, tab: TabNumber, asked: (Asker, Room)) -> Reaction {
        let Some(tab) = self.in_order.iter_mut().find(|known| known.number == tab) else {
            return Reaction::refusing(asked.0, Refusal::NoSuchTab);
        };
        let drawer = tab
            .drawer
            .get_or_insert_with(|| Drawer::in_terminal(self.numbers.next_terminal()));
        tab.plan.open_the_drawer(drawer, asked)
    }

    fn close_drawer(&mut self, tab: TabNumber) -> Result<Reaction, Refusal> {
        let tab = self.tab_mut(tab).ok_or(Refusal::NoSuchTab)?;
        let Some(drawer) = tab
            .drawer
            .as_mut()
            .filter(|drawer| drawer.is_open && drawer.terminal.ran_before())
        else {
            return Ok(Reaction::default());
        };
        drawer.is_open = false;
        let reaction = if drawer.terminal.is_running() {
            Reaction::default()
        } else {
            closing(tab.drawer.take().map(|drawer| drawer.terminal).into_iter())
        };
        Ok(Reaction {
            list_changed: true,
            ..reaction
        })
    }

    fn close(&mut self, tab: TabNumber) -> Result<Reaction, Refusal> {
        let place = self.place_of(tab)?;
        Ok(Reaction {
            list_changed: true,
            saving: Some(Saving::BeforeTheAnswers),
            ..closing(self.in_order.remove(place).into_terminals())
        })
    }

    fn move_to(&mut self, tab: TabNumber, place_from_1: u32) -> Result<Reaction, Refusal> {
        let from = self.place_of(tab)?;
        let to = place_among(self.in_order.len(), place_from_1)?;
        if from == to {
            return Ok(Reaction::default());
        }
        let moved = self.in_order.remove(from);
        self.in_order.insert(to, moved);
        Ok(Reaction {
            list_changed: true,
            saving: Some(Saving::BeforeTheAnswers),
            ..Reaction::default()
        })
    }

    fn name(&mut self, tab: TabNumber, name: &str) -> Result<Reaction, Refusal> {
        let tab = self.tab_mut(tab).ok_or(Refusal::NoSuchTab)?;
        let given_name = name_from_a_person(name)?;
        if tab.given_name == given_name {
            return Ok(Reaction::default());
        }
        let name_before = tab.name();
        tab.given_name = given_name;
        Ok(Reaction {
            list_changed: tab.name() != name_before,
            saving: Some(Saving::BeforeTheAnswers),
            ..Reaction::default()
        })
    }

    fn place_of(&self, tab: TabNumber) -> Result<usize, Refusal> {
        self.in_order
            .iter()
            .position(|known| known.number == tab)
            .ok_or(Refusal::NoSuchTab)
    }
}
