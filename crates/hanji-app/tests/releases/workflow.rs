#![cfg(test)]

#[cfg(unix)]
use std::path::Path;
#[cfg(unix)]
use std::process::Command;

pub const MACOS: &str = include_str!("../../../../.github/workflows/installer-for-macos.yml");
pub const RELEASE: &str = include_str!("../../../../.github/workflows/release.yml");
pub const VERSION: &str = include_str!("../../../../.github/workflows/version.yml");
pub const WINDOWS: &str = include_str!("../../../../.github/workflows/windows.yml");

const START_OF_A_STEP: &str = "\n      - ";
const START_OF_THE_COMMANDS: &str = "\n        run: |\n";
const SPACES_BEFORE_A_COMMAND: &str = "          ";

pub fn between(text: &'static str, start: &str, end: &str) -> &'static str {
    let (_, from_the_start) = text.split_once(start).unwrap();
    let (part, _) = from_the_start.split_once(end).unwrap();
    part
}

pub fn jobs_of(workflow: &'static str) -> Vec<&'static str> {
    let (_, jobs) = workflow.split_once("\njobs:\n").unwrap();
    jobs.split("\n\n").collect()
}

pub fn job(workflow: &'static str, name: &str) -> &'static str {
    let start = format!("  {name}:\n");
    let mut jobs = jobs_of(workflow).into_iter();
    jobs.find(|job| job.starts_with(&start)).unwrap()
}

pub fn steps_of(job: &'static str) -> Vec<&'static str> {
    job.split(START_OF_A_STEP).skip(1).collect()
}

pub fn place_of(job: &'static str, held: &str) -> usize {
    let steps = steps_of(job);
    let places: Vec<usize> = (0..steps.len())
        .filter(|place| steps[*place].contains(held))
        .collect();
    let [place] = places.as_slice() else {
        panic!("{held} is in the steps {places:?}");
    };
    *place
}

pub fn step(job: &'static str, name: &str) -> &'static str {
    steps_of(job)[place_of(job, &format!("name: {name}\n"))]
}

pub fn commands_of(step: &str) -> String {
    let (_, commands) = step.split_once(START_OF_THE_COMMANDS).unwrap();
    let lines = commands.trim_end().split_inclusive('\n');
    lines
        .map(|line| line.strip_prefix(SPACES_BEFORE_A_COMMAND).unwrap())
        .collect()
}

#[cfg(unix)]
pub fn bash_as_github_starts_it(step: &str, folder: &Path) -> Command {
    let mut bash = Command::new("bash");
    bash.args(["--noprofile", "--norc", "-e", "-o", "pipefail", "-c"])
        .arg(commands_of(step))
        .current_dir(folder);
    bash
}
