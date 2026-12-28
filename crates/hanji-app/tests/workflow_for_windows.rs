#![cfg(test)]

const WORKFLOW: &str = include_str!("../../../.github/workflows/windows.yml");
const FIRST_STEP_OF_A_PUSH: &str = "Build the programs to download";
const CONDITION_OF_A_PUSH: &str = "        if: ${{ github.event_name == 'push' }}\n";
const START_OF_A_STEP: &str = "\n      - ";

fn between(start: &str, end: &str) -> &'static str {
    let (_, from_the_start) = WORKFLOW.split_once(start).unwrap();
    let (part, _) = from_the_start.split_once(end).unwrap();
    part
}

fn steps() -> Vec<&'static str> {
    let (_, steps) = WORKFLOW.split_once("\n    steps:").unwrap();
    steps.split(START_OF_A_STEP).skip(1).collect()
}

fn name_of(step: &str) -> &str {
    let mut lines = step.lines().map(str::trim_start);
    lines
        .find_map(|line| line.strip_prefix("name: "))
        .unwrap_or_default()
}

#[test]
fn a_pull_request_and_a_push_to_develop_that_change_a_program_or_the_configuration_start_it() {
    assert_eq!(
        between("\non:\n", "\npermissions:"),
        "  push:
    branches:
      - develop
    paths: &paths
      - crates/**
      - configuration/**
      - Cargo.toml
      - Cargo.lock
      - .github/workflows/windows.yml
  pull_request:
    paths: *paths
"
    );
}

#[test]
fn the_programs_to_download_are_built_and_kept_last_for_a_push_whose_steps_all_passed() {
    let steps = steps();
    let first = steps
        .iter()
        .position(|step| name_of(step) == FIRST_STEP_OF_A_PUSH)
        .unwrap();
    let (before, of_a_push) = steps.split_at(first);
    for step in of_a_push {
        assert!(step.contains(CONDITION_OF_A_PUSH), "{step}");
    }
    assert!(!before.concat().contains("hanji-for-windows"));
    let last = of_a_push.last().unwrap();
    assert!(last.contains(
        "          name: hanji-for-windows
          path: |
            target/release/hanji.exe
            target/release/hanji-app.exe
            target/release/hanji-holder.exe
"
    ));
}
