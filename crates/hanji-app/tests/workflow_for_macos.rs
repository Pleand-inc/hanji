#![cfg(test)]

const WORKFLOW: &str = include_str!("../../../.github/workflows/macos.yml");
const START_OF_A_STEP: &str = "\n      - ";
const RUNS_AFTER_A_FAILED_STEP: &str =
    "        if: ${{ !cancelled() && steps.tools.outcome == 'success' }}\n";
const STEP_OF_THE_TOOLS: &str = "Install Rust with Clippy and the target of the web";
const TIMES_OF_THE_TESTS: [(&str, u8); 4] = [
    ("Test the crates", 75),
    ("Test the web", 20),
    ("Test the relay", 10),
    ("Test the bundle", 20),
];
const TESTS_AND_CHECKS: [(&str, &[&str]); 8] = [
    (
        "Fetch the reference",
        &["node crates/hanji-engine-reference/fetch-the-reference.ts"],
    ),
    (
        "Test the crates",
        &["cargo test --locked --no-fail-fast ${{ matrix.tests }}"],
    ),
    ("Test the web", &["pnpm run web:test"]),
    ("Test the relay", &["pnpm --filter hanji-relay run test"]),
    ("Test the bundle", &["pnpm --filter hanji-bundle run test"]),
    (
        "Check the types",
        &[
            "pnpm run typecheck",
            "pnpm --filter hanji-relay run typecheck",
            "pnpm --filter hanji-bundle run typecheck",
            "pnpm --filter hanji-web run typecheck",
        ],
    ),
    (
        "Lint",
        &[
            "pnpm run lint",
            "pnpm run format:check",
            "pnpm run lint:swift",
            "cargo fmt --check",
            "node code-checks/scripts/lint-rust.ts --manifest-path Cargo.toml",
        ],
    ),
    (
        "Check the comments and the specs",
        &["pnpm run comments:check", "pnpm run specs:check"],
    ),
];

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

fn lines_of(step: &str) -> Vec<&str> {
    step.lines().map(str::trim_start).collect()
}

#[test]
fn each_pull_request_and_each_push_to_develop_start_it_whatever_they_change() {
    assert_eq!(
        between("\non:\n", "\npermissions:"),
        "  push:
    branches:
      - develop
  pull_request:
"
    );
}

#[test]
fn it_runs_on_a_mac_of_each_processor_and_on_intel_alone_leaves_two_things_out_and_runs_two_tests_at_once() {
    assert_eq!(
        between("      matrix:\n", "    name: ${{ matrix.machine }}\n"),
        "        include:
          - machine: macos-26
            tests: --workspace
          - machine: macos-26-intel
            tests: >-
              --workspace --exclude hanji-engine-reference
              -- --test-threads=2 --skip a_state_of_a_gibibyte_is_handed_over
"
    );
}

#[test]
fn a_newer_commit_stops_the_run_of_a_pull_request_alone() {
    assert_eq!(
        between("\nconcurrency:\n", "\nenv:"),
        "  group: macos-${{ github.ref }}
  cancel-in-progress: ${{ github.event_name == 'pull_request' }}
"
    );
}

#[test]
fn the_job_and_each_step_of_tests_name_their_time() {
    assert!(WORKFLOW.contains("    runs-on: ${{ matrix.machine }}\n    timeout-minutes: 120\n"));
    let steps = steps();
    for (name, minutes) in TIMES_OF_THE_TESTS {
        let step = steps.iter().find(|step| name_of(step) == name).unwrap();
        let time = format!("        timeout-minutes: {minutes}\n");
        assert!(step.contains(&time), "{name}");
    }
}

#[test]
fn the_lint_alone_reads_the_swift_programs_and_no_step_runs_their_tests() {
    for step in steps() {
        assert!(!step.contains("swift/"), "{step}");
        assert!(!step.contains("swift test"), "{step}");
        assert_eq!(step.contains(":swift"), name_of(step) == "Lint", "{step}");
    }
}

#[test]
fn no_step_asks_for_a_test_that_is_marked_as_ignored() {
    assert!(!WORKFLOW.contains("ignored"));
}

#[test]
fn a_mac_goes_on_after_the_other_one_failed() {
    assert!(WORKFLOW.contains("    strategy:\n      fail-fast: false\n"));
}

#[test]
fn each_test_and_each_check_has_a_step_that_runs_also_after_a_step_that_failed() {
    let after_the_tools = steps()
        .into_iter()
        .skip_while(|step| name_of(step) != STEP_OF_THE_TOOLS)
        .skip(1)
        .collect::<Vec<_>>();
    let names = after_the_tools
        .iter()
        .map(|step| name_of(step))
        .collect::<Vec<_>>();
    assert_eq!(names, TESTS_AND_CHECKS.map(|(name, _)| name));
    for (step, (_, commands)) in after_the_tools.iter().zip(TESTS_AND_CHECKS) {
        assert!(step.contains(RUNS_AFTER_A_FAILED_STEP), "{step}");
        let lines = lines_of(step);
        for command in commands {
            assert!(
                lines
                    .iter()
                    .any(|line| line.trim_start_matches("run: ") == *command),
                "{command}"
            );
        }
    }
}
