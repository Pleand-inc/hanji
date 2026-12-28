# The tests on the Macs of GitHub

## Why

The tests of macOS run on no computer of GitHub. The workflows of the repository run the tests of Windows and the proofs. The tests of the crates on macOS, of the web, of the relay and of the bundle, the checks of the types and the lints run only where a person or a session starts them, on a Mac that does other work at the same time.

- On such a Mac at a load of 42 to 60, 15 tests of 4,451 failed on a time, and no run of every test ended with 0 before the merge of the unit `several-tabs-on-windows`.
- A second Mac that is reached over a network runs a part of the tests alone, and its results come as a second report.
- A pull request shows the result of Windows and nothing of macOS, also not for a Mac with an Intel processor, which the bundle is built for.

The repository is public, and the standard runners of GitHub are free for a public repository, a Mac with Apple silicon and a Mac with an Intel processor among them.

A first run of every test on those two Macs failed for three things that are not of those Macs alone:

- The program of a tab held descriptors that the holder had been started with. The spec `holder` promises a program three open descriptors.
- A test compared the name of the login in a tab with the name of the user, and the two differ in a session that another user started.
- A test of the drawing in Swift needs the standard library of Swift 6.4, and the Macs of GitHub have Swift 6.3.

## What Changes

- **A workflow for macOS.** A workflow runs on a Mac of GitHub with Apple silicon and on one with an Intel processor, for each pull request and each push to `develop`. It runs the tests of the crates, of the web, of the relay and of the bundle, the checks of the types, the lints, the check of the comments and the check of the specs. A test or a check that fails does not keep the later ones from running. A newer commit of a pull request stops the run of the older one, as in the workflow for Windows.
- **The descriptors of a program.** The helper of the holder, which becomes the program of a tab, closes each open descriptor but the three of the terminal while it holds none of its own: for a shell after it looked the user up, and for a command at its start. A program has those three also when the holder was started with other ones.
- **Three tests.** The test of the name of the login compares the name in a tab with the name outside it. The test of a long name in the drawing of Swift collects the fitting beginnings in a loop, which Swift 6.3 compiles too. The test that kills a holder at a hundred moments starts at a change that no tab is numbered above.

## What it costs

- Each pull request and each push to `develop` runs two jobs on a Mac of GitHub, also one that changes a document alone. In the two runs of the trial the job with Apple silicon took 28 and 30 minutes, and the job with an Intel processor 64 minutes with the comparison with the reference and 38 minutes without it.
- On the Mac with an Intel processor the comparison of the engine with the reference does not run. A difference of the engine that shows on that processor alone is not found there.
- On that Mac the test of a state of 1 GiB that is handed over does not run either. It ended with `handover-timed-out` in two of the three runs of the trial there: the Mac did not write and try that state within the 10 seconds of a handover.
- On that Mac a test program of a crate runs two of its tests at a time, so its tests take longer than with the four that it would choose.
- A helper that cannot list or close its descriptors does not start the program, and the start fails with the reason of a shell that was not started.

## What stays out

- The tests of the crates that their source marks as ignored, 13 of them in the runs of the trial on Apple silicon.
- The Swift tests of the window that open a window, and the two tests of `hanji-enclave` that ask for a finger.
- A build of the bundle that the workflow keeps for a download, and its signing.
- The cause of two failures of the Mac with an Intel processor that each showed once: a tab that was refused in the test of the most terminals, and a job that lost its runner.
- A handover of a large state on a Mac with an Intel processor that takes less than its 10 seconds.
- Where the descriptors came from that the program of a tab held in the test `what_a_program_has` beside the ones that the runner handed down. They are closed with the others.

## Capabilities

### New Capabilities

- `macos`: what the repository runs on the Macs of GitHub.

### Modified Capabilities

- `holder`: a program has its three descriptors also when the holder was started with other ones.

## Impact

- `.github/workflows/macos.yml`, and `crates/hanji-app/tests/workflow_for_macos.rs`, which reads it.
- `crates/hanji-system/src/unix/helper.rs` and `crates/hanji-holder/src/programs/helper.rs`: the descriptors are closed before the program is prepared.
- `crates/hanji-holder/tests/`: a test of a holder that was started with other descriptors, the test of the name of the login, and the test of a hundred kills.
- `swift/hanji/Tests/DrawingTests.swift`: one test.
- A branch rule of GitHub that asks for the checks of this workflow before a merge is a setting of GitHub, and no part of this unit.
