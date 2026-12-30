#![cfg(test)]

use std::fs;
use std::path::Path;

#[cfg(unix)]
use crate::room::{Room, mode_of, set_mode};
#[cfg(unix)]
use crate::workflow::bash_as_github_starts_it;
use crate::workflow::{MACOS, RELEASE, between, job, jobs_of, place_of, step, steps_of};

const TAKES_THE_CERTIFICATE_IN: &str = "Take the certificate into a keychain of the run";
const COMPARES_THE_COMMIT: &str =
    "Compare the version and the commit that each program of the app prints";
const BUILDS: &str = "\n        run: pnpm run bundle";
const SECRETS: [&str; 2] = [
    "HANJI_BUILD_CERTIFICATE",
    "HANJI_BUILD_CERTIFICATE_PASSWORD",
];
const STEPS_OF_A_PULL_REQUEST_ALONE: [&str; 1] = ["Make a certificate for this run"];
const STEPS_OF_A_RELEASE_ALONE: [&str; 3] = [
    COMPARES_THE_COMMIT,
    "Compare the certificate with that of the release before",
    "Hand the package to the publishing",
];
#[cfg(unix)]
const PLACES_OF_THE_PROGRAMS: [&str; 5] = [
    "MacOS/hanji",
    "MacOS/hanji-app",
    "MacOS/hanji-holder",
    "MacOS/hanji-enclave",
    "Helpers/hanji-service.app/Contents/MacOS/hanji-service",
];

fn steps_but(workflow: &'static str, left_out: &[&str]) -> Vec<String> {
    let places: Vec<usize> = left_out
        .iter()
        .map(|name| place_of(job(workflow, "macos"), &format!("name: {name}\n")))
        .collect();
    let steps = steps_of(job(workflow, "macos")).into_iter().enumerate();
    steps
        .filter(|(place, _)| !places.contains(place))
        .map(|(_, step)| step.trim_end().to_owned())
        .collect()
}

fn values_of_the_certificate() -> String {
    let lines = SECRETS.map(|name| format!("          {name}: ${{{{ secrets.{name} }}}}\n"));
    format!("        env:\n{}", lines.concat())
}

#[test]
fn a_pull_request_that_changes_a_part_of_the_package_starts_its_trial() {
    assert_eq!(
        between(MACOS, "\non:\n", "\npermissions:"),
        "  pull_request:
    paths:
      - bundle/**
      - swift/**
      - crates/hanji-window/installer/**
      - Cargo.toml
      - Cargo.lock
      - .github/workflows/installer-for-macos.yml
      - .github/workflows/release.yml
"
    );
    assert_eq!(jobs_of(MACOS).len(), 1);
}

#[test]
fn a_pull_request_goes_the_way_of_the_release_with_a_certificate_of_its_own() {
    let of_a_pull_request = steps_but(MACOS, &STEPS_OF_A_PULL_REQUEST_ALONE);
    let of_a_release: Vec<String> = steps_but(RELEASE, &STEPS_OF_A_RELEASE_ALONE)
        .into_iter()
        .map(|step| step.replace(&values_of_the_certificate(), ""))
        .collect();
    assert_eq!(of_a_pull_request, of_a_release);
    for workflow in [MACOS, RELEASE] {
        assert!(job(workflow, "macos").contains("\n    runs-on: macos-26\n"));
    }
    let made = place_of(job(MACOS, "macos"), "--make-certificate-of-the-releases");
    assert_eq!(
        made + 1,
        place_of(job(MACOS, "macos"), TAKES_THE_CERTIFICATE_IN)
    );
}

#[test]
fn the_workflow_of_a_pull_request_names_no_secret_and_no_environment() {
    assert!(!MACOS.contains("secrets"));
    assert!(!MACOS.contains("environment"));
}

#[test]
fn the_certificate_is_gone_before_the_package_is_tried() {
    for workflow in [MACOS, RELEASE] {
        let job = job(workflow, "macos");
        let in_this_order = [
            "node bundle/take-the-certificate-in.ts",
            BUILDS,
            "node bundle/look-at-the-signature.ts",
            "node bundle/make-the-package.ts",
            "node bundle/make-the-other-versions.ts",
            "node bundle/take-the-keychain-away.ts",
            "node bundle/try-the-package.ts",
        ]
        .map(|held| place_of(job, held));
        assert!(in_this_order.is_sorted_by(|before, after| before < after));
        let after_the_trial = &steps_of(job)[in_this_order[6] + 1..];
        for step in after_the_trial {
            assert!(step.contains("uses: actions/upload-artifact@"), "{step}");
        }
    }
}

#[test]
fn the_app_of_a_release_is_built_at_the_pushed_commit_with_the_one_build() {
    let job = job(RELEASE, "macos");
    let checkout = steps_of(job)[0];
    assert!(checkout.starts_with("uses: actions/checkout@"));
    assert!(!checkout.contains("ref:"));
    assert!(job.contains("\n    needs: look\n"));
    for command in ["cargo ", "swiftc", "codesign", "pkgbuild", "productbuild"] {
        assert!(!job.contains(command), "{command}");
        assert!(!MACOS.contains(command), "{command}");
    }
}

#[test]
fn the_package_that_was_tried_is_the_one_that_is_handed_on() {
    let job = job(RELEASE, "macos");
    let app = "target/bundle/Hanji.app";
    for commands in [
        format!("node bundle/make-the-package.ts {app} target/package"),
        format!("node bundle/make-the-other-versions.ts {app} target/other-versions"),
        format!("node bundle/try-the-package.ts {app} target/package target/other-versions"),
    ] {
        place_of(job, &format!("\n        run: {commands}"));
    }
    let handed = step(job, "Hand the package to the publishing");
    assert!(handed.contains("\n          path: target/package/hanji-setup-*.pkg\n"));
    assert_eq!(job.matches("actions/upload-artifact@").count(), 1);
}

#[test]
fn one_step_of_one_job_of_all_workflows_reads_the_secrets_of_the_one_environment() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.github/workflows");
    let workflows: String = fs::read_dir(folder)
        .unwrap()
        .map(|entry| fs::read_to_string(entry.unwrap().path()).unwrap())
        .collect();
    assert_eq!(workflows.matches("environment:").count(), 1);
    let job = job(RELEASE, "macos");
    assert!(job.contains("\n    environment: release\n"));
    assert_eq!(workflows.matches("secrets").count(), SECRETS.len());
    assert!(step(job, TAKES_THE_CERTIFICATE_IN).contains(&values_of_the_certificate()));
}

#[cfg(unix)]
fn compares_an_app_whose_holder_says(room: &Room, words: &str) -> bool {
    let contents = room.at("target/bundle/Hanji.app/Contents");
    fs::write(room.at("Cargo.toml"), "version = \"1.2.3\"\n").unwrap();
    for in_the_app in PLACES_OF_THE_PROGRAMS {
        let place = contents.join(in_the_app);
        fs::create_dir_all(place.parent().unwrap()).unwrap();
        let program = place.file_name().unwrap().to_string_lossy();
        let said = if program == "hanji-holder" {
            words.to_owned()
        } else {
            format!("{program} 1.2.3 0123456789ab")
        };
        fs::write(&place, format!("#!/bin/sh\necho '{said}'\n")).unwrap();
        set_mode(&place, mode_of(&place) | 0o100);
    }
    let step = step(job(RELEASE, "macos"), COMPARES_THE_COMMIT);
    let ran = bash_as_github_starts_it(step, room.path())
        .env("GITHUB_SHA", "0123456789abcdef0123456789abcdef01234567")
        .output()
        .unwrap();
    ran.status.success()
}

#[cfg(unix)]
#[test]
fn an_app_with_a_program_of_another_version_or_commit_ends_the_release() {
    let room = Room::for_the_test("programs-of-the-app");
    assert!(compares_an_app_whose_holder_says(
        &room,
        "hanji-holder 1.2.3 0123456789ab"
    ));
    for words in [
        "hanji-holder 1.2.2 0123456789ab",
        "hanji-holder 1.2.3 ba9876543210",
        "hanji-holder 1.2.3 0123456789ab-dirty",
    ] {
        assert!(!compares_an_app_whose_holder_says(&room, words), "{words}");
    }
}
