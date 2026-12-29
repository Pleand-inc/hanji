# macos

## Purpose

What the repository runs on a Mac of GitHub: the tests and the checks of a pull request and of a push to `develop`, on a Mac with Apple silicon.

What the programs do on macOS is in the specs `tabs`, `engine`, `holder` and `window`, and what the repository runs on Windows is in the spec `windows`.

## Requirements

### Requirement: Each pull request is tested on a Mac with Apple silicon

A workflow of the repository runs for each pull request and each push to `develop`, whatever files it changes, on one Mac of GitHub, which has Apple silicon, in one job with the name `macos-26`. It runs the tests of the crates, of the web, of the relay and of the bundle, the checks of the types, the lints of TypeScript, of Swift and of Rust, the checks of the format, the check of the comments and the check of the specs. The tests of the crates are those of every crate of the workspace, without the ones that their source marks as ignored, and a test program of a crate runs as many of its tests at a time as it chooses by itself. It compiles the tests of the Swift programs for their lint and runs none of them. The run fails when one of these tests or checks fails.

#### Scenario: A run of the workflow

- **WHEN** a pull request is opened, and when a commit is pushed to `develop`, each in turn
- **THEN** the workflow runs on the Mac, and shows the tests of the crates, of the web, of the relay and of the bundle, the checks of the types, the lints of TypeScript, of Swift and of Rust, the checks of the format, the check of the comments and the check of the specs with their results

#### Scenario: What starts the workflow

- **WHEN** the file of the workflow is read
- **THEN** it names pull requests and pushes to `develop`, and no path

#### Scenario: The Mac and the crates

- **WHEN** the file of the workflow is read
- **THEN** it holds one job, which has the name `macos-26` and runs on `macos-26`, and the step of the tests of the crates runs over the whole workspace, leaves out no crate and no test by its name, and gives no number of tests at once

#### Scenario: A run that fails

- **WHEN** a pull request holds a test of a crate, of the web, of the relay or of the bundle that fails on macOS, or a file that a check of the types, a lint, a check of the format, the check of the comments or the check of the specs refuses, each in turn
- **THEN** each run of the workflow fails

#### Scenario: The tests that are marked as ignored

- **WHEN** the file of the workflow is read
- **THEN** the step of the tests of the crates asks for no test that is marked as ignored

#### Scenario: The tests of the Swift programs

- **WHEN** the file of the workflow is read
- **THEN** no step runs a test of `swift/hanji` or of `swift/hanji-enclave`, and the lint of Swift is the only step that reads them

#### Scenario: The lint of the tests of the window program

- **WHEN** the scripts of the repository are read
- **THEN** the script `lint:swift` runs `swift/hanji/lint-tests.ts`, which gives the tests of `swift/hanji` to the lint

### Requirement: A failure keeps nothing else from running

A test of a crate that fails does not keep the other tests of the crates from running. A step of tests or of checks that fails does not keep the later steps from running. Inside one step, a check that fails ends the step. When the tools of the Mac cannot be installed, none of the tests and checks runs, and the run fails.

#### Scenario: A test of a crate that fails

- **WHEN** a pull request holds a test of a crate that fails on macOS
- **THEN** the run still shows the results of the other tests of that crate and of the crates after it, and the tests of the web, of the relay and of the bundle, the checks of the types, the lints, the checks of the format, the check of the comments and the check of the specs with their results

#### Scenario: A check that fails

- **WHEN** a pull request holds a file that the lint of Swift refuses
- **THEN** the run still shows the check of the comments and the check of the specs with their results

#### Scenario: A step after one that failed

- **WHEN** the file of the workflow is read
- **THEN** each step of a test or of a check runs when the tools were installed and the run was not cancelled, whatever the steps before it gave

#### Scenario: A Mac that fails alone

- **WHEN** a test of the web fails on the Mac, and every other test and check passes
- **THEN** the Mac runs each of its other tests and checks to the end, and its run fails

#### Scenario: Tools that cannot be installed

- **WHEN** the step that installs the packages, and the step that installs the Rust tools, fails, each in turn
- **THEN** no test and no check runs, and the run fails

### Requirement: A step of tests is stopped after its time

The tests of the crates are stopped after 75 minutes, those of the web after 20, those of the relay after 10 and those of the bundle after 20, and the whole of a Mac after 120 minutes.

#### Scenario: The times of the steps

- **WHEN** the file of the workflow is read
- **THEN** the step of the tests of the crates names 75 minutes, that of the web 20, that of the relay 10, that of the bundle 20, and the job 120

### Requirement: A newer commit of a pull request stops the run of the older one

A run for a pull request is stopped when a newer commit of that pull request starts one. A pull request loses its run to a newer commit of its own alone: the runs are grouped by their ref. A run in progress for a push to `develop` is not stopped by a later push. A run that waits behind it gives way to a newer one, as GitHub does it for a group.

#### Scenario: Two commits of a pull request

- **WHEN** a commit is pushed to a pull request whose run still goes on
- **THEN** that run is cancelled, and a run of the new commit starts

#### Scenario: Two pushes to develop

- **WHEN** the file of the workflow is read
- **THEN** it stops a run in progress for a pull request alone

#### Scenario: Two pull requests

- **WHEN** the file of the workflow is read
- **THEN** the group of a run is named by its ref, so that a commit of one pull request stops no run of another
