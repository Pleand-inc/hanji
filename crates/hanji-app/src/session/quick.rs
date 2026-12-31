use std::time::{Duration, Instant};

use hanji_configuration::pipe::order::{Act, Order};
use hanji_configuration::sentences::{NOT_IN_THE_QUICK_TERMINAL, of_the_quick_shell};
use hanji_configuration::view::TerminalOfATab;
use hanji_protocol::answer::Outcome;
use hanji_protocol::numbers::TerminalNumber;
use hanji_protocol::terminal::{End, State};
use hanji_protocol::viewer::{FromViewer, OpenQuickTerminal};

use crate::session::{Asked, Session};
use crate::without_a_holder::Reason;

const LONGEST_LIFE_OF_A_FAILED_START: Duration = Duration::from_secs(2);

#[cfg(not(windows))]
const THE_HOLDER_OF_BEFORE_RUNS_ON: &str =
    "이전 버전의 터미널이 아직 돌고 있어요. hanji를 종료하고 다시 열어 주세요";
#[cfg(windows)]
const THE_HOLDER_OF_BEFORE_RUNS_ON: &str = "이전 버전의 터미널이 아직 돌고 있어요. Windows에서 로그아웃했다가 다시 로그인하면 쓸 수 있어요. 열려 있는 탭은 그때 끝나요";

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
enum Shell {
    #[default]
    IsToBeAskedFor,
    IsAskedFor,
    IsThere,
    FailedAtItsStart,
    WasNotStarted,
    IsGone,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(super) struct QuickTerminal {
    terminal: Option<TerminalNumber>,
    shell: Shell,
    is_known_from_its_start: bool,
    runs_since: Option<Instant>,
}

impl QuickTerminal {
    fn failed_at_its_start(&self, end: End, now: Instant) -> bool {
        let is_young = self.runs_since.is_none_or(|start| {
            now.saturating_duration_since(start) <= LONGEST_LIFE_OF_A_FAILED_START
        });
        self.is_known_from_its_start && is_young && end != End::Status(0)
    }

    fn begin_with_the_holder(&mut self, is_still_asked_for: bool) {
        self.shell = match self.shell {
            Shell::FailedAtItsStart | Shell::IsGone => self.shell,
            Shell::IsAskedFor if is_still_asked_for => self.shell,
            Shell::IsAskedFor | Shell::IsToBeAskedFor | Shell::IsThere | Shell::WasNotStarted => {
                Shell::IsToBeAskedFor
            }
        };
    }
}

impl Session {
    #[must_use]
    pub fn for_the_quick_terminal(mut self) -> Self {
        self.app.holder_was_reached();
        self.quick = Some(QuickTerminal::default());
        self
    }

    pub(super) fn is_the_quick_terminal(&self) -> bool {
        self.quick.is_some()
    }

    pub(super) fn quick_terminal(&self) -> Option<TerminalNumber> {
        self.quick?.terminal
    }

    pub(super) fn quick_shell_failed_at_its_start(&self) -> bool {
        self.quick
            .is_some_and(|quick| quick.shell == Shell::FailedAtItsStart)
    }

    pub(super) fn quick_terminal_has_nothing_to_draw(&self) -> bool {
        self.quick
            .is_some_and(|quick| quick.shell == Shell::IsGone || !self.has_a_configuration)
    }

    pub(super) fn is_the_window_visible(&self) -> bool {
        self.app.window().is_some_and(|window| window.is_visible)
    }

    fn the_quick_shell_becomes(&mut self, shell: Shell) {
        if let Some(quick) = &mut self.quick {
            quick.shell = shell;
        }
    }

    pub(super) fn ask_for_the_quick_shell(&mut self) {
        let is_due = self
            .quick
            .is_some_and(|quick| quick.shell == Shell::IsToBeAskedFor)
            && self.is_the_window_visible()
            && self.link.is_attached()
            && self.computer.has_told_its_tabs()
            && self.has_a_configuration;
        let Some(room) = self
            .room_for(TerminalOfATab::Agent, false)
            .filter(|_| is_due)
        else {
            return;
        };
        if !self.link.knows_the_quick_terminal() {
            if !self.link.brings_a_newer_holder() {
                self.tell_why_there_is_no_quick_shell(THE_HOLDER_OF_BEFORE_RUNS_ON);
            }
            return;
        }
        let request = self.link.next_request();
        self.asked.insert(request, Asked::ForTheQuickShell);
        self.the_quick_shell_becomes(Shell::IsAskedFor);
        self.link
            .send(FromViewer::OpenQuickTerminal(OpenQuickTerminal {
                request,
                room,
            }));
    }

    fn tell_why_there_is_no_quick_shell(&mut self, why: &'static str) {
        self.the_quick_shell_becomes(Shell::WasNotStarted);
        self.app.shell_was_not_started(why);
    }

    pub(super) fn hear_what_was_done_for_the_quick_shell(&mut self, outcome: &Outcome) {
        match outcome {
            Outcome::AcceptedWithTerminal(terminal) => {
                self.app.holder_was_reached();
                self.take_the_quick_shell(*terminal);
            }
            Outcome::Refused(refusal) => {
                let why = of_the_quick_shell(refusal);
                self.tell_why_there_is_no_quick_shell(
                    why.unwrap_or(Reason::HolderNotStarted.text()),
                );
            }
            Outcome::Accepted | Outcome::AcceptedWithTab(_) => {
                self.tell_why_there_is_no_quick_shell(Reason::HolderNotStarted.text());
            }
        }
    }

    fn take_the_quick_shell(&mut self, terminal: TerminalNumber) {
        let before = self.quick_terminal();
        if before != Some(terminal) {
            self.forget_the_quick_shell();
        }
        if let Some(quick) = &mut self.quick {
            quick.terminal = Some(terminal);
            quick.shell = Shell::IsThere;
        }
        self.follow_the_quick_shell();
    }

    pub(super) fn follow_the_quick_shell(&mut self) {
        let (state, has_started) = self
            .quick_terminal()
            .and_then(|terminal| self.computer.terminal_mut(terminal))
            .map_or_default(|known| (known.state(), known.take_the_told_start()));
        let is_visible = self.is_the_window_visible();
        let Some(quick) = &mut self.quick else {
            return;
        };
        if has_started {
            quick.is_known_from_its_start = true;
            quick.runs_since = None;
        }
        if quick.shell != Shell::IsThere {
            return;
        }
        match state {
            Some(State::Running) => {
                quick.runs_since.get_or_insert(self.now);
            }
            Some(State::Ended(_)) if !is_visible => self.forget_the_quick_shell(),
            Some(State::Ended(end)) if quick.failed_at_its_start(end, self.now) => {
                quick.shell = Shell::FailedAtItsStart;
            }
            Some(State::Ended(_)) => {
                quick.shell = Shell::IsGone;
                self.orders.push(Order::Act(Act::CloseTheWindow));
            }
            Some(State::NotStarted | State::Starting) | None => {}
        }
    }

    pub(super) fn forget_the_quick_shell(&mut self) {
        if let Some(terminal) = self.quick_terminal() {
            self.computer.forget_the_terminal(terminal);
        }
        if self.is_the_quick_terminal() {
            self.quick = Some(QuickTerminal::default());
        }
    }

    pub(super) fn follow_the_hiding_of_the_quick_terminal(&mut self) {
        let Some(quick) = self.quick.filter(|_| !self.is_the_window_visible()) else {
            return;
        };
        match quick.shell {
            Shell::WasNotStarted => {
                self.app.holder_was_reached();
                self.forget_the_quick_shell();
            }
            Shell::FailedAtItsStart | Shell::IsGone => self.forget_the_quick_shell(),
            Shell::IsToBeAskedFor | Shell::IsAskedFor | Shell::IsThere => {}
        }
    }

    pub(super) fn begin_the_quick_terminal_with_the_holder(&mut self) {
        let is_still_asked_for = self
            .asked
            .values()
            .any(|asked| *asked == Asked::ForTheQuickShell);
        if let Some(quick) = &mut self.quick {
            quick.begin_with_the_holder(is_still_asked_for);
        }
    }

    pub(super) fn forget_the_terminals_beside_the_quick_one(&mut self) {
        let is_waited_for = self
            .quick
            .is_some_and(|quick| quick.shell == Shell::IsAskedFor);
        if !is_waited_for {
            self.computer.keep_only(self.quick_terminal());
        }
    }

    pub(super) fn try_the_holder_again(&mut self) {
        let was_refused = self
            .quick
            .is_some_and(|quick| quick.shell == Shell::WasNotStarted);
        if was_refused && self.link.is_attached() {
            self.the_quick_shell_becomes(Shell::IsToBeAskedFor);
        } else {
            self.link.try_to_attach(self.now);
        }
    }

    pub(super) fn tell_that_it_needs_the_main_window(&mut self) {
        self.app
            .notices
            .tell_what_happened(NOT_IN_THE_QUICK_TERMINAL.to_owned(), self.now);
    }
}
