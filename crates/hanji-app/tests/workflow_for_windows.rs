#![cfg(test)]

const WORKFLOW: &str = include_str!("../../../.github/workflows/windows.yml");
const IMPORT: &str =
    include_str!("../../hanji-holder/tests/on_windows/import-the-distributions.ts");
const TESTS_IN_A_DISTRIBUTION: &str =
    include_str!("../../hanji-holder/tests/on_windows/in_a_distribution.rs");
const CONSOLE_HOST: &str = include_str!("../../hanji-system/console-host-for-windows.ts");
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
    assert!(WORKFLOW.contains("\n    runs-on: windows-latest\n"));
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

fn place_of(name: &str) -> usize {
    let steps = steps();
    steps.iter().position(|step| name_of(step) == name).unwrap()
}

#[test]
fn the_distributions_are_imported_after_each_test_that_needs_none_and_by_the_hash_of_their_file() {
    let import = place_of("Import two distributions of WSL");
    assert!(place_of("Keep the picture") < import);
    let steps = steps();
    let (before, from_the_import) = steps.split_at(import);
    assert!(from_the_import[0].ends_with(
        "        run: node crates/hanji-holder/tests/on_windows/import-the-distributions.ts"
    ));
    assert!(!before.concat().contains("in_a_distribution"));
    let of_each_run = from_the_import
        .iter()
        .filter(|step| !step.contains(CONDITION_OF_A_PUSH));
    for step in of_each_run {
        assert!(!step.contains("cargo test") || step.contains("in_a_distribution"));
    }
    assert!(IMPORT.contains("refuseAnotherFile(fetched);\n  const file"));
    assert!(IMPORT.contains("\"--version\", \"1\""));
    assert!(IMPORT.contains("wsl([\"--set-default\", DEFAULT]);"));
}

#[test]
fn a_program_keeps_each_distribution_running_so_that_no_test_starts_one_that_stopped() {
    assert!(IMPORT.contains("const SECONDS_THAT_OUTLAST_THE_TESTS = \"3600\";"));
    assert!(IMPORT.contains("\n  keepRunning(FIRST);\n  keepRunning(DEFAULT);\n"));
    let steps = steps();
    let tests = &steps[place_of("Test a program that runs in a distribution")];
    assert!(tests.contains("        timeout-minutes: 15\n"));
}

#[test]
fn the_tests_of_a_program_in_a_distribution_are_those_of_the_holder_and_run_after_the_import() {
    let steps = steps();
    let tests = &steps[place_of("Test a program that runs in a distribution")];
    assert!(place_of("Import two distributions of WSL") < place_of(name_of(tests)));
    assert!(
        tests.contains(
            "        if: ${{ !cancelled() && steps.distributions.outcome == 'success' }}\n"
        )
    );
    assert!(tests.ends_with(
        "        run: >-
          cargo test --locked -p hanji-holder --test on_windows
          -- --ignored --test-threads=1 in_a_distribution"
    ));
    assert!(
        TESTS_IN_A_DISTRIBUTION
            .contains("fn a_program_inside_has_the_variables_that_hanji_gives()")
    );
}

#[test]
fn each_test_that_needs_the_keyboard_for_itself_runs_one_at_a_time_in_a_step_of_its_own() {
    let steps = steps();
    let test = steps[place_of("Test")];
    for (tests, step) in [
        (
            "three_programs",
            "Test the three programs together, with nothing else at the keyboard",
        ),
        (
            "quick_terminal_at_the_keyboard",
            "Test the quick terminal, with nothing else at the keyboard",
        ),
    ] {
        assert!(test.contains(&format!(" --skip {tests}")), "{tests}");
        let alone = steps[place_of(step)];
        assert!(
            alone.ends_with(&format!("-- --test-threads=1 {tests}")),
            "{tests}"
        );
    }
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
            target/release/hanji-enclave.exe
            target/release/conpty.dll
            target/release/OpenConsole.exe
            target/release/LICENSE-of-the-console-host.txt
"
    ));
}

#[test]
fn the_console_host_is_beside_the_holder_before_each_test_and_is_taken_by_the_hash_of_its_package()
{
    let steps = steps();
    let put = place_of("Put the console host beside the holder");
    assert_eq!(put, place_of("Build") + 1);
    assert!(steps[put].ends_with(
        "        run: node crates/hanji-system/console-host-for-windows.ts target/debug"
    ));
    assert!(!steps[..put].concat().contains("cargo test"));
    assert!(CONSOLE_HOST.contains("refuseAnotherFile(fetched);\n  mkdirSync"));
    assert_eq!(CONSOLE_HOST.matches("const RELEASE = ").count(), 1);
    assert_eq!(CONSOLE_HOST.matches("const SHA_256 =").count(), 1);
    assert!(CONSOLE_HOST.contains("join(\"runtimes\", \"win-x64\", \"native\")"));
    assert!(CONSOLE_HOST.contains("join(\"build\", \"native\", \"runtimes\", \"x64\")"));
}

#[test]
fn the_console_host_is_beside_the_programs_to_download_before_they_are_tested_and_kept() {
    let steps = steps();
    let put = place_of("Put the console host beside the programs to download");
    assert_eq!(put, place_of(FIRST_STEP_OF_A_PUSH) + 1);
    assert!(steps[put].ends_with(
        "        run: node crates/hanji-system/console-host-for-windows.ts target/release"
    ));
}
