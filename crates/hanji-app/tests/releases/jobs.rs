#![cfg(test)]

use crate::workflow::{
    RELEASE, VERSION, WINDOWS, between, commands_of, job, jobs_of, place_of, step, steps_of,
};

const LOOK_AT_THE_VERSION: &str = "Fail when the version is not new";
const FLAGS_OF_THE_COMPILER: &str =
    "      CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_RUSTFLAGS: -C target-feature=+crt-static\n";
const SCRIPT_OF_THE_CONSOLE_HOST: &str = "crates/hanji-system/console-host-for-windows.ts";
const SCRIPT_OF_THE_INSTALLER: &str = "crates/hanji-window/installer/make-the-installer.ts";
const TEST_OF_THE_INSTALLER: &str = "        env:
          HANJI_INSTALLER_OF_THE_TEST: ${{ github.workspace }}\\target\\installer
        run: >-
          cargo test --locked -p hanji-app --test on_windows
          -- --ignored --test-threads=1 installer::";
const ACTIONS_THAT_WRITE_NOTHING_TO_THE_REPOSITORY: [&str; 5] = [
    "pnpm/action-setup@",
    "actions/checkout@",
    "actions/setup-node@",
    "actions/upload-artifact@",
    "actions/download-artifact@",
];

fn holds_no_condition(workflow: &str) -> bool {
    workflow.lines().all(|line| {
        let entry = line.trim_start().trim_start_matches("- ");
        !entry.starts_with("if:") && !entry.starts_with("continue-on-error:")
    })
}

#[test]
fn a_push_to_main_alone_starts_a_release_whatever_it_changes() {
    assert_eq!(
        between(RELEASE, "\non:\n", "\npermissions:"),
        "  push:\n    branches:\n      - main\n"
    );
}

#[test]
fn the_step_that_publishes_makes_the_tag_and_alone_writes_to_the_repository() {
    assert!(RELEASE.contains("\npermissions:\n  contents: read\n\n"));
    assert!(!RELEASE.contains("write-all"));
    let rights_to_write = RELEASE.lines().filter(|line| line.ends_with(": write"));
    assert_eq!(rights_to_write.count(), 1);
    let publish = job(RELEASE, "publish");
    assert!(publish.contains("    permissions:\n      contents: write\n    steps:\n"));
    let mut actions = RELEASE.lines().filter_map(|line| line.split_once("uses: "));
    assert!(actions.all(|(_, action)| {
        let mut known = ACTIONS_THAT_WRITE_NOTHING_TO_THE_REPOSITORY.iter();
        known.any(|start| action.starts_with(start))
    }));
    for command in ["git push", "git tag", "gh api", "curl"] {
        assert!(!RELEASE.contains(command), "{command}");
    }
    assert_eq!(RELEASE.matches("gh ").count(), 1);
    let comparison = step(
        job(RELEASE, "macos"),
        "Compare the certificate with that of the release before",
    );
    for reader in [comparison, publish] {
        assert_eq!(reader.matches("github.token").count(), 1);
    }
    assert_eq!(RELEASE.matches("github.token").count(), 2);
    let last = steps_of(publish).pop().unwrap();
    let commands = commands_of(last);
    assert!(commands.contains("gh release create \"v$version\" \\\n"));
    assert!(commands.contains("  --target \"$GITHUB_SHA\" \\\n"));
}

#[test]
fn both_builds_wait_for_the_look_at_the_version_and_the_publishing_for_both_builds() {
    assert_eq!(jobs_of(RELEASE).len(), 4);
    let look = job(RELEASE, "look");
    assert!(!look.contains("    needs:"));
    assert_eq!(
        place_of(look, LOOK_AT_THE_VERSION),
        steps_of(look).len() - 1
    );
    for build in ["windows", "macos"] {
        assert!(job(RELEASE, build).contains("\n    needs: look\n"));
    }
    assert!(job(RELEASE, "publish").contains("\n    needs: [windows, macos]\n"));
    assert!(holds_no_condition(RELEASE));
}

#[test]
fn the_publishing_looks_at_the_version_once_more_before_anything_else() {
    let publish = job(RELEASE, "publish");
    assert!(steps_of(publish)[0].starts_with("uses: actions/checkout@"));
    assert_eq!(place_of(publish, LOOK_AT_THE_VERSION), 1);
    assert_eq!(
        commands_of(step(publish, LOOK_AT_THE_VERSION)),
        commands_of(step(job(RELEASE, "look"), LOOK_AT_THE_VERSION))
    );
}

#[test]
fn the_releases_are_of_one_group_and_none_is_cancelled() {
    assert!(RELEASE.contains("\nconcurrency:\n  group: release\n  cancel-in-progress: false\n\n"));
    assert_eq!(RELEASE.matches("concurrency:").count(), 1);
}

#[test]
fn a_pull_request_into_main_is_looked_at_with_the_step_of_the_release() {
    assert_eq!(
        between(VERSION, "\non:\n", "\npermissions:"),
        "  pull_request:\n    branches:\n      - main\n"
    );
    assert_eq!(jobs_of(VERSION).len(), 1);
    assert!(holds_no_condition(VERSION));
    let of_a_pull_request = step(job(VERSION, "look"), LOOK_AT_THE_VERSION);
    let of_a_release = step(job(RELEASE, "look"), LOOK_AT_THE_VERSION);
    assert_eq!(commands_of(of_a_pull_request), commands_of(of_a_release));
}

#[test]
fn the_released_programs_are_built_as_the_workflow_for_windows_builds_and_tested_before_the_installer()
 {
    let build = job(RELEASE, "windows");
    assert!(build.contains("\n    runs-on: windows-latest\n"));
    assert!(WINDOWS.contains(FLAGS_OF_THE_COMPILER));
    assert!(build.contains(FLAGS_OF_THE_COMPILER));
    assert!(build.contains("\n      HANJI_COMMIT: ${{ github.sha }}\n"));
    assert!(WINDOWS.contains("\n  RUST_RELEASE: "));
    let rust = step(
        build,
        "Install the release of Rust that the workflow for Windows names",
    );
    assert_eq!(
        commands_of(rust),
        "release=$(sed -n 's/^  RUST_RELEASE: //p' .github/workflows/windows.yml)
rustup toolchain install \"$release\" --profile minimal
rustup default \"$release\""
    );
    let in_this_order = [
        "rustup default",
        "cargo build --locked --release -p hanji-holder -p hanji-app -p hanji-window",
        &format!("node {SCRIPT_OF_THE_CONSOLE_HOST} target/release"),
        "[ \"$said\" = \"$program $version $GITHUB_SHA\" ]",
        "-- libraries",
        SCRIPT_OF_THE_INSTALLER,
        "installer::",
        "actions/upload-artifact@",
    ]
    .map(|held| place_of(build, held));
    assert!(in_this_order.is_sorted_by(|before, after| before < after));
    let libraries = step(
        build,
        "Test the libraries that the programs and the console host load",
    );
    assert!(
        libraries
            .contains("HANJI_PROGRAMS_OF_THE_TEST: ${{ github.workspace }}\\target\\release\n")
    );
}

#[test]
fn both_workflows_make_the_installer_with_the_one_script_and_run_the_same_tests_with_it() {
    let of_each = [
        (job(WINDOWS, "windows"), "target/debug"),
        (job(RELEASE, "windows"), "target/release"),
    ];
    for (job, programs) in of_each {
        let make = step(job, "Make the installer");
        assert!(make.contains(&format!(
            "        run: node {SCRIPT_OF_THE_INSTALLER} {programs} target/installer"
        )));
        assert_eq!(job.matches(SCRIPT_OF_THE_INSTALLER).count(), 1);
        assert!(!job.to_lowercase().contains("iscc"));
        let test = step(job, "Test the installer");
        assert!(test.ends_with(TEST_OF_THE_INSTALLER), "{test}");
        assert!(!make.contains("github.event_name") && !test.contains("github.event_name"));
        assert!(!job.contains("continue-on-error"));
    }
    let handed = step(
        job(RELEASE, "windows"),
        "Hand the installer to the publishing",
    );
    assert!(handed.contains("          path: target/installer/hanji-setup-*.exe\n"));
}
