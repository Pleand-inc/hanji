# macos

## Purpose

What the repository runs on the Macs of GitHub: the tests and the checks of a pull request and of a push to `develop`, on a Mac of each processor that the bundle is built for.

What the programs do on macOS is in the specs `tabs`, `engine`, `holder` and `window`, and what the repository runs on Windows is in the spec `windows`.

## Requirements

### Requirement: Each pull request is tested on a Mac of each processor

A workflow of the repository runs for each pull request and each push to `develop`, whatever files it changes, once on a Mac of GitHub with Apple silicon and once on one with an Intel processor. On each of the two it runs the tests of the crates, of the web, of the relay and of the bundle, the checks of the types, the lints of TypeScript, of Swift and of Rust, the checks of the format, the check of the comments and the check of the specs. Of the tests of the crates it runs those that their source does not mark as ignored. It compiles the tests of the Swift programs for their lint and runs none of them. The run fails when one of these tests or checks fails.

#### Scenario: A run of the workflow

- **WHEN** a pull request is opened, and when a commit is pushed to `develop`, each in turn
- **THEN** the workflow runs on both Macs, and each of the two shows the tests of the crates, of the web, of the relay and of the bundle, the checks of the types, the lints of TypeScript, of Swift and of Rust, the checks of the format, the check of the comments and the check of the specs with their results

#### Scenario: What starts the workflow

- **WHEN** the file of the workflow is read
- **THEN** it names pull requests and pushes to `develop`, and no path

#### Scenario: A run that fails

- **WHEN** a pull request holds a test of a crate, of the web, of the relay or of the bundle that fails on macOS, or a file that a check of the types, a lint, a check of the format, the check of the comments or the check of the specs refuses, each in turn
- **THEN** each run of the workflow fails on both Macs

#### Scenario: The tests that are marked as ignored

- **WHEN** the file of the workflow is read
- **THEN** the step of the tests of the crates asks for no test that is marked as ignored

#### Scenario: The tests of the Swift programs

- **WHEN** the file of the workflow is read
- **THEN** no step runs a test of `swift/hanji` or of `swift/hanji-enclave`, and the lint of Swift is the only step that reads them

### Requirement: The Mac with an Intel processor leaves two things out

On the Mac with Apple silicon the tests of the crates are those of every crate of the workspace. On the Mac with an Intel processor they are those of every crate but `hanji-engine-reference`, which compares the engine with the reference, and among them the test `a_state_of_a_gibibyte_is_handed_over` does not run: its scenario is given a computer that writes and tries a state of 1 GiB in less than 10 seconds.

#### Scenario: The crates of each Mac

- **WHEN** the file of the workflow is read
- **THEN** the tests of the crates run over the whole workspace on `macos-26`, and over the workspace without `hanji-engine-reference` on `macos-26-intel`

#### Scenario: The test of a state of a gibibyte

- **WHEN** the file of the workflow is read
- **THEN** the tests of the crates leave out `a_state_of_a_gibibyte_is_handed_over` and no other test on `macos-26-intel`, and no test on `macos-26`

### Requirement: The Mac with an Intel processor runs two tests of a crate at once

On the Mac with an Intel processor a test program of a crate runs two of its tests at a time. On the Mac with Apple silicon it runs as many at a time as the test program chooses by itself.

#### Scenario: The tests at once on each Mac

- **WHEN** the file of the workflow is read
- **THEN** the tests of the crates are given `--test-threads=2` on `macos-26-intel`, and no number of tests at once on `macos-26`

### Requirement: A failure keeps nothing else from running

A test of a crate that fails does not keep the other tests of the crates from running. A test or a check that fails on a Mac does not keep the later tests and checks of that Mac from running, and a Mac that fails does not stop the other one. When the tools of a Mac cannot be installed, none of its tests and checks runs, and its run fails.

#### Scenario: A test of a crate that fails

- **WHEN** a pull request holds a test of a crate that fails on macOS
- **THEN** each Mac still shows the results of the other tests of that crate and of the crates after it, and the tests of the web, of the relay and of the bundle, the checks of the types, the lints, the checks of the format, the check of the comments and the check of the specs with their results

#### Scenario: A check that fails

- **WHEN** a pull request holds a file that the lint of Swift refuses
- **THEN** each Mac still shows the check of the comments and the check of the specs with their results

#### Scenario: A step after one that failed

- **WHEN** the file of the workflow is read
- **THEN** each step of a test or of a check runs when the tools were installed and the run was not cancelled, whatever the steps before it gave

#### Scenario: A Mac that fails alone

- **WHEN** a test fails on one of the two Macs and not on the other
- **THEN** the other Mac runs each of its tests and checks to the end

#### Scenario: Tools that cannot be installed

- **WHEN** the step that installs the Rust tools fails on a Mac
- **THEN** no test and no check runs on that Mac, and its run fails

### Requirement: A step of tests is stopped after its time

The tests of the crates are stopped after 75 minutes, those of the web after 20, those of the relay after 10 and those of the bundle after 20, and the whole of a Mac after 120 minutes.

#### Scenario: The times of the steps

- **WHEN** the file of the workflow is read
- **THEN** the step of the tests of the crates names 75 minutes, that of the web 20, that of the relay 10, that of the bundle 20, and the job 120

### Requirement: A newer commit of a pull request stops the run of the older one

A run for a pull request is stopped when a newer commit of that pull request starts one. A run for a push to `develop` is not stopped by a later push.

#### Scenario: Two commits of a pull request

- **WHEN** a commit is pushed to a pull request whose run still goes on
- **THEN** that run is cancelled, and a run of the new commit starts on both Macs

#### Scenario: Two pushes to develop

- **WHEN** the file of the workflow is read
- **THEN** it stops a run in progress for a pull request alone
