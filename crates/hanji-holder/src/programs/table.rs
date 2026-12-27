use std::collections::BTreeMap;
use std::mem;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use hanji_system::{
    Awaited, Change, End, Group, Invocation, OpenFiles, Program, PseudoTerminal, Source, Waker,
};

use super::environment::Variables;
use super::failure::{Failure, Reason};
use super::helper::Step;
use super::order::{ORDER, Outcome, Report, ShellOrder, WayBack};
use super::run::{Run, Stage};
use super::secret;
use super::waiting_input::WaitingInput;
use super::wanted::{Room, StartRequest, TerminalNumber, Wanted};

pub const MOST_OPEN_FILES: u64 = 1_024;
const LONGEST_START: Duration = Duration::from_secs(10);
const FOR_THE_LAST_OUTPUT: Duration = Duration::from_millis(200);

#[derive(Debug)]
pub struct Settings {
    pub helper: PathBuf,
    pub socket: PathBuf,
    pub environment: Variables,
    pub open_files: OpenFiles,
    pub most_terminals: usize,
    pub at_the_end_of_a_program: Waker,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct RunNumber(pub u64);

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Begun {
    pub run: RunNumber,
    pub agent_secret: Option<String>,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Answer {
    Begun(Begun),
    AlreadyStarting,
    AlreadyRunning,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum InputRefusal {
    NotRunning,
    Full,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Happened {
    Runs {
        terminal: TerminalNumber,
        process: i32,
    },
    NotStarted {
        terminal: TerminalNumber,
        reason: Reason,
    },
    Printed {
        terminal: TerminalNumber,
        bytes: Vec<u8>,
    },
    Ended {
        terminal: TerminalNumber,
        end: End,
    },
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Wait {
    pub run: RunNumber,
    pub for_output: bool,
    pub for_room: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct EndedProcess {
    pub process: i32,
    pub end: End,
}

#[derive(Debug)]
struct GroupLeftBehind {
    group: Group,
    until: Instant,
}

#[derive(Debug)]
pub struct Programs {
    pub(super) settings: Settings,
    pub(super) runs: BTreeMap<RunNumber, Run>,
    left_behind: Vec<GroupLeftBehind>,
    ended: Vec<EndedProcess>,
    pub(super) runs_begun: u64,
}

fn drawn_secret() -> Result<String, Failure> {
    secret::draw().map_err(|cause| Failure::NoSecret(cause.into()))
}

fn secret_of(wanted: &Wanted) -> Result<Option<String>, Failure> {
    match wanted {
        Wanted::Agent(_) => drawn_secret().map(Some),
        Wanted::DrawerShell => Ok(None),
    }
}

impl Programs {
    #[must_use]
    pub fn new(settings: Settings) -> Self {
        Self {
            settings,
            runs: BTreeMap::new(),
            left_behind: Vec::new(),
            ended: Vec::new(),
            runs_begun: 0,
        }
    }

    fn run_of(&self, terminal: TerminalNumber) -> Option<&Run> {
        self.runs
            .values()
            .find(|run| run.terminal == Some(terminal))
    }

    fn run_of_mut(&mut self, terminal: TerminalNumber) -> Option<&mut Run> {
        self.runs
            .values_mut()
            .find(|run| run.terminal == Some(terminal))
    }

    fn numbers(&self) -> Vec<RunNumber> {
        self.runs.keys().copied().collect()
    }

    fn start_the_helper(
        &self,
        order: &ShellOrder,
        pair: &mut PseudoTerminal,
    ) -> Result<Program, Failure> {
        let text = serde_json::to_string(order).map_err(Failure::NoOrder)?;
        let mut environment = self.settings.environment.clone();
        environment.insert(ORDER.into(), text.into());
        let helper = Invocation {
            program: self.settings.helper.clone(),
            arguments: vec![Step::Shell.word().into()],
            environment,
            folder: None,
        };
        pair.start(&helper, &self.settings.at_the_end_of_a_program)
            .map_err(Failure::NoHelper)
    }

    fn begin(&mut self, request: StartRequest, now: Instant) -> Result<Begun, Failure> {
        let mut pair = PseudoTerminal::open(request.room.into()).map_err(Failure::NoPair)?;
        let secret = drawn_secret()?;
        let agent_secret = secret_of(&request.wanted)?;
        let is_a_command = agent_secret.is_some();
        let order = ShellOrder {
            way_back: WayBack {
                socket: self.settings.socket.clone(),
                secret: secret.clone(),
            },
            helper: self.settings.helper.clone(),
            open_files: self.settings.open_files,
            folder: request.folder,
            wanted: request.wanted,
            agent_secret: agent_secret.clone(),
        };
        let program = self.start_the_helper(&order, &mut pair)?;
        let run = RunNumber(self.runs_begun);
        self.runs_begun += 1;
        self.runs.insert(
            run,
            Run {
                terminal: Some(request.terminal),
                stage: Stage::Starting {
                    secret,
                    until: now + LONGEST_START,
                },
                program,
                pair,
                input: WaitingInput::default(),
                is_a_command,
                output_is_over: false,
            },
        );
        Ok(Begun { run, agent_secret })
    }

    pub fn start(&mut self, request: StartRequest, now: Instant) -> Result<Answer, Failure> {
        if let Some(run) = self.run_of(request.terminal) {
            return Ok(match run.stage {
                Stage::Starting { .. } => Answer::AlreadyStarting,
                Stage::Running | Stage::Ended { .. } | Stage::Leaving { .. } => {
                    Answer::AlreadyRunning
                }
            });
        }
        if self.runs.len() >= self.settings.most_terminals {
            return Err(Failure::TooManyTerminals);
        }
        self.begin(request, now).map(Answer::Begun)
    }

    fn start_with(&self, secret: &str) -> Option<RunNumber> {
        self.runs
            .iter()
            .find(|(_, run)| match &run.stage {
                Stage::Starting { secret: own, .. } => own == secret,
                Stage::Running | Stage::Ended { .. } | Stage::Leaving { .. } => false,
            })
            .map(|(number, _)| *number)
    }

    fn fail(&mut self, number: RunNumber, reason: Reason) -> Option<Happened> {
        let run = self.runs.get_mut(&number)?;
        run.kill();
        run.terminal
            .take()
            .map(|terminal| Happened::NotStarted { terminal, reason })
    }

    fn runs_from_now_on(&mut self, number: RunNumber) -> Option<Happened> {
        let run = self.runs.get_mut(&number)?;
        run.stage = Stage::Running;
        run.terminal.map(|terminal| Happened::Runs {
            terminal,
            process: run.program.number(),
        })
    }

    pub fn told(&mut self, report: &Report) -> Option<Happened> {
        let number = self.start_with(&report.secret)?;
        match report.outcome {
            Outcome::Runs => self.runs_from_now_on(number),
            Outcome::Fails(reason) => self.fail(number, reason),
        }
    }

    #[must_use]
    pub fn waits(&self) -> Vec<Wait> {
        self.runs
            .iter()
            .map(|(number, run)| Wait {
                run: *number,
                for_output: !run.output_is_over,
                for_room: !run.output_is_over && run.input.length() > 0,
            })
            .collect()
    }

    #[must_use]
    pub fn source_of(&self, run: RunNumber) -> Option<Source> {
        self.runs.get(&run).map(|run| run.pair.source())
    }

    fn give_back_when_ended(&mut self, number: RunNumber, now: Instant) -> Option<Happened> {
        let run = self.runs.get(&number)?;
        let (terminal, end) = match run.stage {
            Stage::Ended { end, until } if run.output_is_over || now >= until => {
                (run.terminal, end)
            }
            Stage::Starting { .. }
            | Stage::Running
            | Stage::Ended { .. }
            | Stage::Leaving { .. } => return None,
        };
        self.runs.remove(&number);
        terminal.map(|terminal| Happened::Ended { terminal, end })
    }

    fn read(&mut self, number: RunNumber) -> Option<Happened> {
        let run = self.runs.get_mut(&number)?;
        let bytes = run.read();
        run.write();
        run.terminal
            .filter(|_| !bytes.is_empty())
            .map(|terminal| Happened::Printed { terminal, bytes })
    }

    pub fn output_is_ready(&mut self, run: RunNumber, now: Instant) -> Vec<Happened> {
        if let Some(ended) = self.give_back_when_ended(run, now) {
            return vec![ended];
        }
        let printed = self.read(run);
        let ended = self.give_back_when_ended(run, now);
        printed.into_iter().chain(ended).collect()
    }

    pub fn room_is_ready(&mut self, run: RunNumber) -> bool {
        self.runs.get_mut(&run).is_some_and(|run| {
            let waited = run.input.length();
            run.write();
            run.input.length() < waited
        })
    }

    fn end_a_start(&mut self, number: RunNumber) -> Option<Happened> {
        let run = self.runs.remove(&number)?;
        run.program.group().kill();
        run.terminal.map(|terminal| Happened::NotStarted {
            terminal,
            reason: Reason::ShellNotStarted,
        })
    }

    fn let_go(&mut self, number: RunNumber) {
        let Some(run) = self.runs.remove(&number) else {
            return;
        };
        if let Stage::Leaving {
            until: Some(until),
            foreground: Some(group),
        } = run.stage
            && group.is_there()
        {
            self.left_behind.push(GroupLeftBehind { group, until });
        }
    }

    fn child_ended(&mut self, number: RunNumber, ended: Stage) -> Option<Happened> {
        let run = self.runs.get_mut(&number)?;
        match run.stage {
            Stage::Starting { .. } => self.end_a_start(number),
            Stage::Running => {
                run.stage = ended;
                None
            }
            Stage::Ended { .. } => None,
            Stage::Leaving { .. } => {
                self.let_go(number);
                None
            }
        }
    }

    fn child_changed(&mut self, number: RunNumber, now: Instant) -> Option<Happened> {
        while let Some(change) = self.runs.get(&number)?.program.change() {
            match change {
                Change::Stopped(stop) => self.runs.get(&number)?.goes_on_after(stop),
                Change::Ended(end) => {
                    let process = self.runs.get(&number)?.program.number();
                    self.ended.push(EndedProcess { process, end });
                    let until = now + FOR_THE_LAST_OUTPUT;
                    return self
                        .child_ended(number, Stage::Ended { end, until })
                        .or_else(|| self.give_back_when_ended(number, now));
                }
            }
        }
        None
    }

    pub fn children_changed(&mut self, now: Instant) -> Vec<Happened> {
        self.numbers()
            .into_iter()
            .filter_map(|number| self.child_changed(number, now))
            .collect()
    }

    pub fn take_the_ended_processes(&mut self) -> Vec<EndedProcess> {
        mem::take(&mut self.ended)
    }

    #[must_use]
    pub fn wakes_at(&self) -> Option<Instant> {
        self.runs
            .values()
            .filter_map(|run| run.stage.until())
            .chain(self.left_behind.iter().map(|left| left.until))
            .min()
    }

    fn time_passed_for(&mut self, number: RunNumber, now: Instant) -> Option<Happened> {
        let run = self.runs.get_mut(&number)?;
        if run.stage.until().is_none_or(|until| now < until) {
            return None;
        }
        match run.stage {
            Stage::Starting { .. } => self.fail(number, Reason::StartTimedOut),
            Stage::Running => None,
            Stage::Ended { .. } => self.give_back_when_ended(number, now),
            Stage::Leaving { .. } => {
                run.kill_what_ignored_the_hang_up();
                None
            }
        }
    }

    pub fn time_passed(&mut self, now: Instant) -> Vec<Happened> {
        for left in self.left_behind.extract_if(.., |left| now >= left.until) {
            left.group.kill();
        }
        self.numbers()
            .into_iter()
            .filter_map(|number| self.time_passed_for(number, now))
            .collect()
    }

    pub fn input(&mut self, terminal: TerminalNumber, message: &[u8]) -> Result<(), InputRefusal> {
        let run = self
            .run_of_mut(terminal)
            .filter(|run| run.stage == Stage::Running)
            .ok_or(InputRefusal::NotRunning)?;
        if !run.input.takes(message) {
            return Err(InputRefusal::Full);
        }
        run.write();
        Ok(())
    }

    pub fn reply(&mut self, terminal: TerminalNumber, reply: &[u8]) -> Result<(), InputRefusal> {
        let run = self.run_of_mut(terminal).ok_or(InputRefusal::NotRunning)?;
        if !run.input.takes(reply) {
            return Err(InputRefusal::Full);
        }
        run.write();
        Ok(())
    }

    #[must_use]
    pub fn waiting_input(&self, terminal: TerminalNumber) -> usize {
        self.run_of(terminal).map_or(0, |run| run.input.length())
    }

    pub fn resize(
        &mut self,
        terminal: TerminalNumber,
        room: Room,
    ) -> Result<(), hanji_system::Failure> {
        self.run_of_mut(terminal)
            .map_or(Ok(()), |run| run.pair.resize(room.into()))
    }

    #[must_use]
    pub fn works_in_the_foreground(&self, terminal: TerminalNumber) -> bool {
        self.run_of(terminal)
            .is_some_and(Run::works_in_the_foreground)
    }

    #[must_use]
    pub fn process_of(&self, terminal: TerminalNumber) -> Option<i32> {
        self.run_of(terminal).map(|run| run.program.number())
    }

    pub fn close(&mut self, terminal: TerminalNumber, now: Instant) -> bool {
        let Some(run) = self.run_of_mut(terminal) else {
            return false;
        };
        run.terminal = None;
        match run.stage {
            Stage::Starting { .. } | Stage::Running => run.hang_up(now),
            Stage::Ended { .. } | Stage::Leaving { .. } => {}
        }
        true
    }

    pub fn close_all(&mut self, now: Instant) {
        let terminals = self
            .runs
            .values()
            .filter_map(|run| run.terminal)
            .collect::<Vec<_>>();
        for terminal in terminals {
            self.close(terminal, now);
        }
    }

    #[must_use]
    pub fn pseudo_terminals(&self) -> usize {
        self.runs.len()
    }

    #[must_use]
    pub fn is_settled(&self) -> bool {
        self.left_behind.is_empty()
            && self.runs.values().all(|run| match run.stage {
                Stage::Running | Stage::Ended { .. } => true,
                Stage::Starting { .. } | Stage::Leaving { .. } => false,
            })
    }
}
