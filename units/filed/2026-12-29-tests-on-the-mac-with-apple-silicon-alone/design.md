# Design: the tests on the Mac with Apple silicon alone

## Context

`.github/workflows/macos.yml` had one job with a matrix of two Macs of GitHub: `macos-26` with Apple silicon, and `macos-26-intel`. The second one left out the crate `hanji-engine-reference` and the test `a_state_of_a_gibibyte_is_handed_over`, and ran two tests of a crate at once. The unit `2026-12-28-tests-on-the-macs-of-github` holds the reasons for these.

The jobs that started between 2026-12-28T10:07Z, when the workflow began to run two tests at once on the Intel Mac, and 2026-12-29T10:06Z were read from GitHub:

| The Mac | Passed | Failed | Cancelled |
| --- | --- | --- | --- |
| `macos-26` | 38 | 3 | 21 |
| `macos-26-intel` | 20 | 4 | 38 |

The four failures of the Intel Mac, by their logs:

| Run | What failed |
| --- | --- |
| 52272546112 | `faults::a_program_whose_drawing_breaks_each_engine_is_told_to_draw_once` |
| 52310012956 | `starting::a_viewer_that_finds_no_descriptor_waits_and_costs_nothing` |
| 52420839229 | `acts::joining_a_personal_group_closes_an_open_computer` of the test program `trust`, with `Refused(NotSaved)` |
| 52440515771 | The memory test of the engine, which runs on one thread since the commit `dca774e` |

`Refused(NotSaved)` also showed in 3 of 6 earlier jobs, with four tests at once. Two tests at once were chosen against it, and it came back once.

## Decisions

### The workflow runs on the Mac with Apple silicon alone

Reason: hanji is finished for Windows and for Macs with Apple silicon. The Intel Mac fails now and then for no fault of the change, among others in a test of trust with `Refused(NotSaved)`, and each such failure holds a merge back until someone read its log or ran it again.

Rejected: the Intel Mac without the tests of the holder. The refusal would go, and with it most of what that Mac could show: the holder is where real programs, terminals and the disk are used. Rejected: the Intel Mac for a push to `develop` alone. Its failures would still have to be read, for a computer that hanji is not finished for. Rejected: a longer wait of the holder for a save. The spec `holder` promises a person the second that it waits.

Cost: the section "What tests hanji on an Intel processor" says what is no longer shown.

### The bundle stays built for both processors

Reason: which Macs the bundle is made for is a promise of the spec `window`, and this unit changes only where the tests run. The build reads the processors of each program before it puts the bundle in place, on whichever Mac it runs.

Accepted: the requirement "One bundle runs on a Mac of either processor" keeps its scenario "A Mac with an Intel processor", and no test of the repository shows it. No test did before either: the workflow built no bundle and opened none.

### The job has no matrix and keeps the name `macos-26`

Reason: a matrix of one Mac says nothing that the job does not. The checks of a pull request show the name of the job, so what goes by that name still finds it.

Rejected: a name without the version of macOS, such as `macos`. A rule that asks for the check `macos-26` would wait for a check that never comes.

### The requirements of the Intel Mac go, and what they said of the other one moves

"The Mac with an Intel processor leaves two things out" also said that the Mac with Apple silicon runs the tests of every crate. "Each pull request is tested on a Mac with Apple silicon" says that now, with the scenario "The Mac and the crates".

"The Mac with an Intel processor runs two tests of a crate at once" also said that the other Mac runs as many at once as the test program chooses. That is what a test program does when nobody gives it a number, so no requirement holds it.

### A Mac that fails alone is one whose other tests and checks pass

The scenario "A Mac that fails alone" said that the other Mac runs to its end. With one Mac it shows what is left of it: one failure, of a test that is no test of a crate, keeps none of the other tests and checks of that Mac from running.

### The times of the steps stay

Reason: they stop a test that does not end. The tests of the crates have 75 minutes, and the whole job on Apple silicon took 23 to 32 minutes in the last 7 runs that passed. A shorter time would be a change of its own.

### Two sentences are narrowed to what the workflow does

The spec said that a check that fails keeps no later check from running, and that a run for a push to `develop` is not stopped by a later push. By a reading of the workflow and of the documents of GitHub, neither holds as widely: a step with several checks ends at the first that fails, and a run for `develop` that waits behind one in progress is cancelled when a newer one comes. The sentences now say what the scenarios showed already, the steps and the run in progress.

Reason: the run fails in both cases, so nothing that a check refuses is merged for it; what is lost is the result of a later check of the same step, and the run of a commit of `develop` that a newer commit follows at once. The workflow for Windows has the same form. A step for each check and a group for each push are a change of both workflows, and no part of this unit.

## What tests hanji on an Intel processor

By a reading of the three workflows and of the tests of `bundle/`. The workflow for Windows tests the programs for Windows, and the one for the proofs proves functions on Linux; neither runs a program for macOS.

| What | Before | After |
| --- | --- | --- |
| The programs for macOS, on an Intel processor | The tests of the crates but two things, on `macos-26-intel` | Nothing |
| The bundle, opened on a Mac with an Intel processor | Nothing | Nothing |
| That each program of the bundle names both processors | The build of a bundle itself. The tests of `bundle/` show with stand-ins for the compilers and for `lipo` that it asks | The same |

The first line is an accepted limit: a person can start the bundle on a Mac with an Intel processor, and nothing has tried that code there.

## Where the repository named the Intel Mac

A search of the repository, without the filed units, for `intel`, `macos-26`, `macos.yml`, `x86_64-apple`, "two Macs", "both processors" and "each processor" found these:

| Place | What this unit does |
| --- | --- |
| `specs/macos/spec.md` | Changes it, by the delta |
| `.github/workflows/macos.yml` | Changes it |
| `crates/hanji-app/tests/workflow_for_macos.rs` | Changes it. It is the only file that reads the workflow |
| `README.md`, `specs/window/spec.md` and `bundle/` | Leaves them. They speak of the bundle, and none says where the tests run |

## Which test shows what

`crates/hanji-app/tests/workflow_for_macos.rs` reads the file of the workflow and shows each scenario that starts with that reading, "The Mac and the crates" with the test `its_one_job_runs_on_a_mac_with_apple_silicon` and with the command of the step "Test the crates". It also shows what "A Mac that fails alone" rests on: the condition of each step. The test that a Mac goes on after the other one failed goes with the matrix.

The scenarios of a run are shown by the runs of the workflow on GitHub.

## The questions of the design levels

This unit touches the level architecture. It changes no code of a program and no screen.

| Question | Answer | Where it is checked |
| --- | --- | --- |
| What is compatible? | The check `macos-26` of a pull request keeps its name and what it runs. The check `macos-26-intel` is gone. On 2026-12-29 neither the rules of the branches nor the protection of `develop` asked for a check | "The Mac and the crates" |
| How far does a failure reach? | A step that fails leaves the later steps running, as before | "A step after one that failed" |

## Risks

- The Mac with Apple silicon fails now and then too. Of its three failures one was a file in the wrong format. The other two were tests, by their logs: run 52418702082 failed in the test `faults::a_program_whose_drawing_breaks_each_engine_is_told_to_draw_once`, which also failed on the Intel Mac, and run 52486525597 in `closing::a_program_that_left_its_terminal_runs_on`. This unit mends neither.
- A pull request that was opened before this unit runs the workflow of its own merge with `develop`, and shows one check from its next run on.

## Not verified

| What is not known | What shows it |
| --- | --- |
| That the changed workflow runs on GitHub | The run of the pull request of this unit |
| Why the save of the holder took longer than its second in run 52420839229 | A measurement of the disk of that Mac beside the tests |

## Domains read

No subject is new to the repository.

## Scenario review

One run searched the 3 modified requirements with 13 scenarios, by reading alone. It returned 15 clauses, 5 of them not shown (each in part), and 3 behaviors.

Ended: 2026-12-29T10:26:04Z

Cut:

- Nothing was cut. The scenario "A Mac that fails alone" of "A failure keeps nothing else from running" keeps its name, as a scenario of a modified requirement does, and now shows a test of the web that fails alone.

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| The check of a pull request appears under another name than `macos-26` | "Its job keeps the name `macos-26`" of the proposal, and the requirement, which now names the job | "The Mac and the crates" |
| The tests of the crates still run two at a time | "What the workflow did for the Mac with an Intel processor alone goes: … and the two tests at once" of the proposal, and the requirement, which now says that a test program chooses by itself | "The Mac and the crates" |
| "It compiles the tests of the Swift programs for their lint", as to whether the lint is given the tests | The clause itself | "The lint of the tests of the window program" |
| "When the tools of the Mac cannot be installed, none of the tests and checks runs, and the run fails", for the tools before those of Rust | The clause itself | "Tools that cannot be installed", which now names the step of the packages too |
| A commit of one pull request stops the run of another | The requirement, which now says that the runs are grouped by their ref | "Two pull requests" |

Asked:

- none

Dropped:

- "A test or a check that fails does not keep the later tests and checks from running", for a later check of the same step: the sentence now says that a check that fails ends its step, as the decision "Two sentences are narrowed to what the workflow does" says.
- "A run for a push to `develop` is not stopped by a later push", for a run that waits: the sentence now says that it gives way to a newer one, by the same decision.

Not searched: the sentences and the scenarios "The lint of the tests of the window program" and "Two pull requests" that this review added, and the scenarios that it reworded.
