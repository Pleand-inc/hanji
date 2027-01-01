use std::time::{Duration, Instant};

use hanji_configuration::pipe::shape::Point;
use hanji_configuration::pipe::told::{Button, Modifier, Mouse, MousePhase};
use hanji_protocol::numbers::TerminalNumber;

use crate::contents::Contents;
use crate::contents::beyond::Run;
use crate::selecting::run_selected_by;
use crate::session::Session;
use crate::session::pointing::reaching::ReachedTerminal;
use crate::session::pointing::{HeldBy, Pointing};

const LONGEST_WAIT_FOR_ROWS: Duration = Duration::from_secs(5);
const NOT_SELECTED: &str = "글을 모두 불러오지 못해서 선택하지 못했어요. 다시 시도해 주세요";
const NOT_OPENED: &str = "주소를 모두 불러오지 못해서 열지 못했어요. 다시 시도해 주세요";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum RowsOfARun {
    Held,
    OnTheirWay,
    NotToGet(Run),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
struct Reach {
    of_an_address: Option<TerminalNumber>,
    of_a_selection: Option<(TerminalNumber, Run)>,
}

impl Reach {
    fn runs(self) -> impl Iterator<Item = (TerminalNumber, Run)> {
        let of_an_address = self.of_an_address.map(|terminal| (terminal, Run::Address));
        of_an_address.into_iter().chain(self.of_a_selection)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct WaitForRows {
    terminal: TerminalNumber,
    pub(super) ends_at: Instant,
}

impl WaitForRows {
    fn from(now: Instant, terminal: TerminalNumber) -> Self {
        Self {
            terminal,
            ends_at: now + LONGEST_WAIT_FOR_ROWS,
        }
    }
}

impl Pointing {
    pub(in crate::session) fn drop_what_waits(&mut self) {
        self.wait_for_rows = None;
        for mouse in std::mem::take(&mut self.waiting) {
            self.give_up(mouse);
        }
    }

    pub(super) fn note_that_rows_were_asked(&mut self, terminal: TerminalNumber, now: Instant) {
        if self.waits_for_rows_of(terminal) {
            self.wait_for_rows = Some(WaitForRows::from(now, terminal));
        }
    }

    fn waits_for_rows_of(&self, terminal: TerminalNumber) -> bool {
        self.wait_for_rows
            .is_some_and(|wait| wait.terminal == terminal)
    }

    fn may_wait_for_rows_of(&mut self, terminal: TerminalNumber, now: Instant) -> bool {
        if !self.waits_for_rows_of(terminal) {
            self.wait_for_rows = Some(WaitForRows::from(now, terminal));
        }
        self.wait_for_rows.is_some_and(|wait| now < wait.ends_at)
    }

    fn give_up(&mut self, mouse: Mouse) {
        match mouse.phase {
            MousePhase::Press => self.hold(mouse.button, HeldBy::App),
            MousePhase::Release => {
                self.let_go(mouse.button);
                self.drag_goes_on_at = None;
            }
            MousePhase::Drag | MousePhase::Motion | MousePhase::PressThatActivates => {}
        }
    }

    fn looks_at_nothing(&self) -> bool {
        self.held.is_empty() && self.waiting.is_empty()
    }
}

impl Session {
    pub(in crate::session) fn take_the_mouse(&mut self, mouse: Mouse) {
        if mouse.phase == MousePhase::Press {
            self.pointing.drop_what_waits();
        }
        if mouse.phase == MousePhase::Motion && self.pointing.point != Some(mouse.point) {
            self.choose_the_command_under(mouse);
        }
        self.pointing.follow(mouse);
        self.pointing.waiting.push_back(mouse);
        self.act_on_the_mouse_that_waits();
    }

    pub(in crate::session) fn act_on_the_mouse_that_waits(&mut self) {
        while let Some(mouse) = self.pointing.waiting.front().copied() {
            let rows = self.rows_for(mouse);
            if rows == RowsOfARun::OnTheirWay {
                return;
            }
            self.pointing.waiting.pop_front();
            if let RowsOfARun::NotToGet(run) = rows {
                self.pointing.give_up(mouse);
                self.tell_what_misses_its_rows(run);
            } else {
                self.pointing.wait_for_rows = None;
                self.act_on_the_mouse(mouse);
            }
        }
        self.pointing.wait_for_rows = None;
    }

    fn tell_what_misses_its_rows(&mut self, run: Run) {
        let sentence = match run {
            Run::Word | Run::Line => {
                self.selection = None;
                NOT_SELECTED
            }
            Run::Address => NOT_OPENED,
        };
        self.app
            .notices
            .tell_what_happened(sentence.to_owned(), self.now);
    }

    fn rows_for(&mut self, mouse: Mouse) -> RowsOfARun {
        for (terminal, run) in self.reach_of(mouse).runs() {
            if self.misses_rows_at(mouse.point, (terminal, run)) {
                let is_on_its_way = self.link.takes_input()
                    && self
                        .contents_of(terminal)
                        .is_some_and(Contents::may_still_get_rows)
                    && self.pointing.may_wait_for_rows_of(terminal, self.now);
                return if is_on_its_way {
                    RowsOfARun::OnTheirWay
                } else {
                    RowsOfARun::NotToGet(run)
                };
            }
        }
        RowsOfARun::Held
    }

    pub(super) fn misses_rows_at(
        &mut self,
        point: Point,
        (terminal, run): (TerminalNumber, Run),
    ) -> bool {
        let Some(position) = self.position_nearest_to(point, terminal) else {
            return false;
        };
        self.computer
            .terminal_mut(terminal)
            .is_some_and(|known| known.contents.misses_rows_of(run, position))
    }

    fn reach_of(&self, mouse: Mouse) -> Reach {
        match mouse.phase {
            MousePhase::Press => self.reach_of_a_press(mouse),
            MousePhase::Drag | MousePhase::Release => match self.pointing.held_by(mouse.button) {
                Some(HeldBy::Selecting(selecting)) => Reach {
                    of_a_selection: selecting.run().map(|run| (selecting.terminal, run)),
                    ..Reach::default()
                },
                Some(HeldBy::Link(terminal, _)) if mouse.phase == MousePhase::Release => Reach {
                    of_an_address: Some(*terminal),
                    ..Reach::default()
                },
                Some(
                    HeldBy::App
                    | HeldBy::TryAgain
                    | HeldBy::Button(_)
                    | HeldBy::Panel(_)
                    | HeldBy::Program(_)
                    | HeldBy::Link(..)
                    | HeldBy::Node(_)
                    | HeldBy::Tab(_),
                )
                | None => Reach::default(),
            },
            MousePhase::Motion | MousePhase::PressThatActivates => Reach::default(),
        }
    }

    fn reach_of_a_press(&self, mouse: Mouse) -> Reach {
        let may_look_for_rows = self.app.takes_input()
            && mouse.button == Button::Left
            && !self.pointing.goes_on_with_what_closed_the_palette(mouse);
        let under = self
            .reached_below_the_app_at((mouse.point, mouse.modifiers))
            .terminal()
            .filter(|_| may_look_for_rows);
        let Some(ReachedTerminal { terminal, .. }) = under else {
            return Reach::default();
        };
        let run = run_selected_by(mouse.clicks)
            .filter(|_| !self.has_the_mouse(terminal, mouse.modifiers));
        Reach {
            of_an_address: mouse.modifiers.hold(Modifier::Command).then_some(terminal),
            of_a_selection: run.map(|run| (terminal, run)),
        }
    }

    pub(super) fn forget_the_runs_that_nothing_looks_at(&mut self) {
        if !self.pointing.looks_at_nothing() {
            return;
        }
        for (_, known) in self.computer.terminals_mut() {
            known.contents.looks_at_no_run();
        }
    }
}
