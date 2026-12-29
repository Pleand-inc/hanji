# The tests on the Mac with Apple silicon alone

## Why

The workflow for macOS runs every test and check of a pull request and of a push to `develop` on two Macs of GitHub: one with Apple silicon and one with an Intel processor.

hanji is finished for Windows and for Macs with Apple silicon. The job of the Mac with an Intel processor guards a computer that is not among them, and it holds merges back:

- It fails now and then without a fault of the change. One such failure is a test of trust in which the holder answers `Refused(NotSaved)` where the test expects `Accepted`.
- A pull request waits for it. In each of the last 7 runs that passed, up to 2026-12-29, it ended after the other job, by 4 to 33 minutes.

## What Changes

- **The workflow for macOS runs on the Mac with Apple silicon alone**, with the tests of every crate of the workspace and each other test and check that it ran there before. Its job keeps the name `macos-26`.
- **Two sentences of the spec say what the workflow does**: a check that fails ends its step, and the later steps run; a run for `develop` that waits behind one in progress gives way to a newer one. The workflow does not change for them.
- **What the workflow did for the Mac with an Intel processor alone goes**: the crate and the test that it left out there, and the two tests at once.

## What it costs

- No test runs the programs for macOS on an Intel processor any more. A fault that shows there alone is found by a person who runs hanji on such a Mac.

## What stays out

- The bundle. It is still built for both processors, and its requirements in the spec `window` stay as they are.
- The failures of the tests on the Mac with Apple silicon.
- The times after which a step or the job is stopped.
- The workflows for Windows and for the proofs.

## Capabilities

### Modified Capabilities

- `macos`

## Impact

- `.github/workflows/macos.yml`: one job without a matrix.
- `crates/hanji-app/tests/workflow_for_macos.rs`, which reads it.
- No code of a program changes, and no setting of GitHub.
