use std::collections::{BTreeMap, BTreeSet};
use std::mem;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use hanji_protocol::numbers::TabNumber;
use hanji_system::{Aside, Awaited, Program, Source, Standing};
#[cfg(unix)]
use serde::{Deserialize, Serialize};

use crate::records;

const LONGEST_ASKING: Duration = Duration::from_secs(1);
const LONGEST_END: Duration = Duration::from_secs(2);
const BETWEEN_TWO_LOOKS: Duration = Duration::from_millis(5);
const BETWEEN_TWO_LOOKS_AT_THE_OUTLIVED: Duration = Duration::from_secs(1);

#[derive(Debug, Default)]
struct Process {
    started: Option<String>,
    is_a_program: bool,
    agent_of: Option<u64>,
}

#[cfg(unix)]
#[derive(Debug, Serialize, Deserialize)]
struct WrittenProcess {
    process: i32,
    started: Option<String>,
    is_a_program: bool,
    agent_of: Option<u64>,
}

#[cfg(unix)]
#[derive(Debug, Serialize, Deserialize)]
pub struct WrittenProcesses {
    known: Vec<WrittenProcess>,
    outlived_a_kill: Vec<records::Program>,
}

#[derive(Debug)]
struct Asking {
    aside: Aside<Vec<(i32, String)>>,
    about: BTreeSet<i32>,
    until: Instant,
}

#[derive(Debug, Default)]
pub struct Processes {
    ps: Option<PathBuf>,
    known: BTreeMap<i32, Process>,
    unasked: BTreeSet<i32>,
    asking: Option<Asking>,
    outlived_a_kill: Vec<records::Program>,
    looks_at_the_outlived_at: Option<Instant>,
}

fn starts_told_by(ps: &Path, processes: &BTreeSet<i32>) -> Vec<(i32, String)> {
    let numbers = processes
        .iter()
        .map(i32::to_string)
        .collect::<Vec<_>>()
        .join(",");
    let told = Command::new(ps)
        .args(["-o", "pid=,lstart=", "-p", &numbers])
        .env_clear()
        .envs([("LC_ALL", "C"), ("TZ", "UTC0")])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output();
    told.map_or_default(|told| {
        String::from_utf8_lossy(&told.stdout)
            .lines()
            .filter_map(start_in)
            .collect()
    })
}

fn start_in(line: &str) -> Option<(i32, String)> {
    let (process, started) = line.trim().split_once(' ')?;
    Some((process.parse().ok()?, started.trim().to_owned()))
}

#[cfg(unix)]
fn process_of(program: &records::Program) -> Option<Program> {
    i32::try_from(program.process)
        .ok()
        .and_then(Program::numbered)
}

#[cfg(windows)]
fn process_of(_ended_with_its_holder: &records::Program) -> Option<Program> {
    None
}

fn those_that_still_run(mut programs: Vec<records::Program>, ps: &Path) -> Vec<records::Program> {
    let processes = programs
        .iter()
        .filter_map(process_of)
        .map(|process| process.number())
        .collect::<BTreeSet<_>>();
    if processes.is_empty() {
        return Vec::new();
    }
    let starts = starts_told_by(ps, &processes)
        .into_iter()
        .collect::<BTreeMap<_, _>>();
    programs.retain(|program| {
        process_of(program).and_then(|process| starts.get(&process.number()))
            == Some(&program.started)
    });
    programs
}

fn is_there(program: &records::Program) -> bool {
    process_of(program).is_some_and(|process| process.is_there())
}

fn is_there_after_a_kill_with_its_group(program: &records::Program) -> bool {
    process_of(program).is_some_and(|process| {
        process.kill();
        process.is_there() || !process.group().has_ended()
    })
}

pub fn end_those_that_outlived_their_holder(
    programs: Vec<records::Program>,
    ps: Option<&Path>,
) -> Vec<records::Program> {
    let programs = ps.map_or_default(|ps| those_that_still_run(programs, ps));
    let begun = Instant::now();
    let mut not_gone = programs.iter().collect::<Vec<_>>();
    while !not_gone.is_empty() && begun.elapsed() < LONGEST_END {
        not_gone.retain(|program| is_there_after_a_kill_with_its_group(program));
        thread::sleep(BETWEEN_TWO_LOOKS);
    }
    not_gone
        .into_iter()
        .filter(|program| is_there(program))
        .cloned()
        .collect()
}

impl Processes {
    #[cfg(unix)]
    pub fn written(&self) -> WrittenProcesses {
        let known = self
            .known
            .iter()
            .map(|(process, known)| WrittenProcess {
                process: *process,
                started: known.started.clone(),
                is_a_program: known.is_a_program,
                agent_of: known.agent_of,
            })
            .collect();
        WrittenProcesses {
            known,
            outlived_a_kill: self.outlived_a_kill.clone(),
        }
    }

    pub fn beside(outlived_a_kill: Vec<records::Program>, ps: Option<PathBuf>) -> Self {
        Self {
            ps,
            outlived_a_kill,
            ..Self::default()
        }
    }

    #[cfg(unix)]
    pub fn handed_on(written: WrittenProcesses, ps: Option<PathBuf>) -> Self {
        let mut processes = Self::beside(written.outlived_a_kill, ps);
        for WrittenProcess {
            process,
            started,
            is_a_program,
            agent_of,
        } in written.known
        {
            if started.is_none() {
                processes.unasked.insert(process);
            }
            let known = Process {
                started,
                is_a_program,
                agent_of,
            };
            processes.known.insert(process, known);
        }
        processes
    }

    pub fn an_agent_outlived_a_kill_in(&self, tab: TabNumber) -> bool {
        self.outlived_a_kill
            .iter()
            .any(|program| program.agent_of == Some(tab.0) && is_there(program))
    }

    pub fn forget_the_outlived_that_ended(&mut self, now: Instant) -> bool {
        let before = self.outlived_a_kill.len();
        self.outlived_a_kill.retain(is_there);
        self.looks_at_the_outlived_at =
            (!self.outlived_a_kill.is_empty()).then(|| now + BETWEEN_TWO_LOOKS_AT_THE_OUTLIVED);
        self.outlived_a_kill.len() < before
    }

    pub fn began(&mut self, process: i32, agent_of: Option<TabNumber>) {
        let known = Process {
            agent_of: agent_of.map(|tab| tab.0),
            ..Process::default()
        };
        self.known.insert(process, known);
        if self.ps.is_some() {
            self.unasked.insert(process);
        }
    }

    pub fn stays_out_of_the_records(&mut self, process: i32) {
        self.unasked.remove(&process);
    }

    pub fn became_a_program(&mut self, process: i32) {
        self.known.entry(process).or_default().is_a_program = true;
    }

    pub fn ended(&mut self, process: i32) -> bool {
        self.unasked.remove(&process);
        self.known
            .remove(&process)
            .is_some_and(|known| known.is_a_program)
    }

    pub fn records(&self) -> Vec<records::Program> {
        self.known
            .iter()
            .filter_map(|(process, known)| {
                Some(records::Program {
                    process: u32::try_from(*process).ok()?,
                    started: known.started.clone()?,
                    agent_of: known.agent_of,
                })
            })
            .chain(self.outlived_a_kill.iter().cloned())
            .collect()
    }

    pub fn a_program_has_no_known_start(&self) -> bool {
        let is_a_program = |process: &i32| {
            self.known
                .get(process)
                .is_some_and(|known| known.is_a_program)
        };
        self.unasked.iter().any(is_a_program)
            || self
                .asking
                .as_ref()
                .is_some_and(|asking| asking.about.iter().any(is_a_program))
    }

    pub fn turn(&mut self, now: Instant) {
        if let Some(asking) = self.asking.take() {
            match asking.aside.standing() {
                Standing::Working if now < asking.until => {
                    self.asking = Some(asking);
                    return;
                }
                Standing::Working | Standing::Lost => {}
                Standing::Done(starts) => self.learn(starts),
            }
        }
        if !self.unasked.is_empty() {
            self.ask(now);
        }
    }

    fn learn(&mut self, starts: Vec<(i32, String)>) {
        for (process, started) in starts {
            if let Some(known) = self.known.get_mut(&process) {
                known.started = Some(started);
            }
        }
    }

    fn ask(&mut self, now: Instant) {
        let Some(ps) = self.ps.clone() else {
            return;
        };
        let about = mem::take(&mut self.unasked);
        let asked = about.clone();
        self.asking = Aside::begin("starts", move || starts_told_by(&ps, &asked))
            .ok()
            .map(|aside| Asking {
                aside,
                about,
                until: now + LONGEST_ASKING,
            });
    }

    pub fn source(&self) -> Option<Source> {
        self.asking.as_ref().map(|asking| asking.aside.source())
    }

    pub fn wakes_at(&self) -> Option<Instant> {
        self.asking
            .as_ref()
            .map(|asking| asking.until)
            .into_iter()
            .chain(self.looks_at_the_outlived_at)
            .min()
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::sync::mpsc::channel;
    use std::time::{Duration, Instant};

    use hanji_system::Aside;

    use super::{Asking, LONGEST_ASKING, Processes, start_in};

    #[test]
    fn a_program_whose_start_is_not_told_within_a_second_is_not_in_the_records() {
        let begun = Instant::now();
        let mut processes = Processes::default();
        processes.became_a_program(4321);
        let (tells, told) = channel();
        let aside = Aside::begin("starts", move || told.recv().unwrap_or_default());
        processes.asking = Some(Asking {
            aside: aside.unwrap(),
            about: BTreeSet::from([4321]),
            until: begun + LONGEST_ASKING,
        });
        processes.turn(begun + Duration::from_millis(999));
        assert!(processes.a_program_has_no_known_start());
        processes.turn(begun + Duration::from_secs(1));
        assert!(!processes.a_program_has_no_known_start());
        assert_eq!(processes.records(), []);
        drop(tells);
    }

    #[test]
    fn a_line_of_the_system_names_a_process_and_its_start() {
        assert_eq!(
            start_in("  4321 Tue Dec 22 07:25:11 2026    "),
            Some((4321, "Tue Dec 22 07:25:11 2026".to_owned()))
        );
        assert_eq!(start_in(""), None);
    }
}
