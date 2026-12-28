# Design: the tests on the Macs of GitHub

## Context

The repository has two workflows. `windows.yml` builds and tests on Windows, and `proofs.yml` checks the proofs on Linux. Every other test and check runs on a Mac where a person or a session starts it.

The standard runners of GitHub are free for a public repository. Two of them are Macs: `macos-26` with Apple silicon and 3 cores, and `macos-26-intel` with 4 cores. At most 5 jobs on macOS run at once for an organization.

Two runs of a trial of the workflow, each of every test on both Macs, showed what this design answers:

- On Apple silicon the tests of the crates took 24 and 27 minutes. On the Intel processor they took 54 minutes, 19 of them the comparison with the reference, and 29 minutes without it.
- The program of a tab held descriptors beside its terminal. Four of them were ones that the runner had handed to each of its commands. After the step closed those before the tests, the test `what_a_program_has` still found three: two sockets and a control socket of the network.
- `/usr/bin/logname` in a tab printed `root` and `/usr/bin/id -un` printed `runner`.
- The newest Xcode that the Macs hold, Xcode 26.6, has Swift 6.3.3, as the one that they use by default. `filter` with a closure that throws one type compiles with the standard library of Swift 6.4 alone.

## Decisions

### The workflow runs for each pull request and each push to `develop`, whatever files they change

Reason: its checks read every kind of file, such as the comments and the specs of a document. A list of paths would let a change of the others in without them.

Rejected: the paths of `windows.yml`. A change of `web/`, of `relay/`, of `bundle/`, of `swift/` or of a spec would start nothing.

Cost: two jobs on a Mac for each push of a pull request, also for a change of a document.

### One job a Mac holds every test and every check, and a step that failed does not stop the later ones

Reason: the tests of the crates, the lint of Rust and the check of the specs build with the same tools, which a job installs once. A run that stops at the first failure hides the results after it, and the first run of the trial showed the Swift lint only because the later steps ran.

Rejected: a second job for the checks that are quick. It would install the tools a second time, and four jobs of one push would leave room for one more job on macOS in the organization.

### A newer commit of a pull request stops the run of the older one, and a push to `develop` stops none

Reason: the run of a commit that was replaced holds two of the five Macs for up to two hours, and its result is of no commit that is merged. Each commit of `develop` keeps its run, so that a failure is found at the commit that brought it. The workflow for Windows does the same.

Rejected: every run to its end. Three pushes to one pull request would hold every Mac of the organization.

### A step of tests is stopped after its time

The tests of the crates are stopped after 75 minutes, those of the web after 20, those of the relay after 10 and those of the bundle after 20, and a Mac after 120 minutes.

Reason: a test that does not end would hold a Mac for the six hours that GitHub gives a job. The longest step of the trial took 54 minutes.

### The Mac with an Intel processor leaves the comparison with the reference out

Reason: the comparison took 19 of the 54 minutes there. It compares the screens of the engine with those of the reference, and the engine is the same safe Rust code on both processors. The Mac with Apple silicon runs it.

Rejected: the comparison on both Macs. The job with the Intel processor took 64 minutes with it.

Cost: a difference of the engine that shows on an Intel processor alone is not found by the workflow.

### The Mac with an Intel processor leaves the test of a state of a gibibyte out

Reason: the scenario of that test is given terminals whose state of 1 GiB is written and tried in less than 10 seconds. The Mac of GitHub with an Intel processor did not do so in two of three runs, and a Mac with an Intel processor that is reached over a network did not either. The handover then ends with `handover-timed-out`, as the spec `holder` says of a handover that takes longer.

Rejected: the test on both Macs. The job of that Mac would fail for the speed of the Mac in most runs. Rejected: a smaller state for that Mac. The requirement names 1 GiB.

Cost: no computer of GitHub shows that a holder on an Intel processor hands a large state over.

### The Mac with an Intel processor runs two tests of a crate at once

Reason: with four tests of the holder at once, which is what a test program chooses on that Mac of four processors, a save of the holder waited longer than the second that the holder gives it, and the holder answered `Refused(NotSaved)` where the test expects `Accepted`. That showed in 3 of 6 jobs with four at once (five of the trials and the job of run 52261421781), in tests of the program `trust` that stand side by side. With two at once it showed in none of 6 jobs of the trials. A save flushes its file and its folder to the disk, and the longest single flush that a watcher beside the tests measured was 247 to 478 ms.

Rejected: a longer wait of the holder for its tests. The second is what the spec `holder` promises a person, and the tests are there to hold it. Rejected: running the tests of `trust` alone one at a time. The other test programs save too.

Cost: the tests of the crates on that Mac take longer. The tests of the holder took 11, 12 and 17 minutes in three jobs with two at once, and 8, 8 and 11 minutes in three with four at once (run 52261421747).

### The Mac with an Intel processor runs the tests of the holder too

Reason: the tests of the holder are where a fault of that processor would show, since they start real programs in real terminals and save to the disk. The workflow is no condition of a merge, so a job of that Mac that fails for no fault of the change holds no pull request back. With two tests at once the whole workflow ran three times on that Mac: one run failed in one test of the holder (52272546112), and the two after it passed every test (52279901193, and 52296459649 with 4,230 tests).

Rejected: leaving the tests of the holder out on that Mac until the failures without a cause are explained. 957 of its 4,231 tests would not run there, and a fault that shows on that Mac alone would reach a person first. Rejected: no workflow for the Macs until then. The Mac with Apple silicon passed each of its last five runs, and would guard no pull request meanwhile.

Cost: a job of that Mac can fail without a fault of the change, and the log of the failed test says whether it is one of the failures that the section Risks names.

### The helper closes each descriptor but the three of the terminal while it holds none of its own

The helper lists the folder `/dev/fd` and closes each number above 2. A number that is closed already, as the one of the listing itself is, counts as closed. It does so at two moments, at which the helper has opened nothing itself: for a shell right after it looked the user up, and for a command at its start. Each is before the helper catches the signals and before it tells the holder. A name of that folder that is no number, a listing that fails and a close that fails for another reason are failures, and the program is not started.

Reason: the spec `holder` promises a program three descriptors. The holder cannot know which descriptors the program that started it left open, and which ones a library of the system opened in the holder or in the helper. The helper is the last code of hanji before the program, and the lookup of the user is its last call into a library that opens descriptors.

Rejected: closing the descriptors in the step of the workflow, before the tests. It leaves the fault in the program, and one test still failed with it. Rejected: marking each descriptor to be closed at the start of the holder. It does not reach a descriptor that is opened later, in the holder or in the helper. Rejected: leaving the two tests out on the Macs of GitHub. The promise would be checked on no computer that hands descriptors down.

Rejected: closing right before the helper becomes the program. In the third run of the trial a program that the system refused to start ended with the signal 6 and not with the status 1: the helper had closed the descriptors that its own values still held, and went on after the refusal.

Cost: a helper that cannot list or close its descriptors starts no program. It tells the holder so, with the reason of a shell that was not started.

### The name of the login in a tab is compared with the name of the login outside it

Reason: `logname` prints the name of the login of the session, which only the superuser sets. In a session that another user started for the user, as the runner of GitHub and a service of remote logins do, it is not the name of the user. The holder sets the variable `LOGNAME` from the user database, which another test shows.

Rejected: leaving the test out on the Macs of GitHub. It would also be left out for a start of the helper that loses the name of the login.

### The test of a long name collects the fitting beginnings in a loop

Reason: the loop compiles with Swift 6.3 and with Swift 6.4, and collects the same beginnings.

Rejected: choosing a newer Xcode in the workflow. The Macs of GitHub hold none with Swift 6.4. Rejected: leaving the lint of the Swift tests out there.

### The test of a hundred kills starts at a change that no tab is numbered above

The holder saves the highest tab number before the records. The test names the tabs of a change by the numbers 1 to 5 and gives the change as the highest tab number, so in the changes 1 to 4 a tab has a number above it. A holder that was killed between the two saves of the change 2, 3 or 4 left the tabs of the change before and a number two above it, which the test refuses. A disk that refuses the write of the records showed those numbers on the Mac of the session: 3 after the change 1, 4 after 2, 5 after 3. On the Mac of GitHub with Apple silicon the test failed in two of four runs of the trial. The first change of a process of the test is now 5 at least.

Reason: the fault is in what the test saves, and not in the holder: a number above the tabs keeps no number from being given twice.

Rejected: a wider range in the assertion. It would also pass a holder that saves a number far above its tabs. Rejected: leaving the test out on the Macs of GitHub.

### The clock of a test that stands still is read from the clock of an instant alone

A test of the holder stops the clock of its holder and moves it by an exact time. The holder of a test made that clock as `Instant::now()` less the time of the wall since the file `clock-stands-still` was written. On a Mac of GitHub whose clock of the wall is being corrected, the wall runs 0.5 ms a second ahead of `Instant`, so the clock of the test ran back, a time that the test moved it by never came, and the test waited two minutes for an answer.

The test now writes the reading of the clock that `Instant` uses (`CLOCK_UPTIME_RAW` on macOS, `CLOCK_MONOTONIC` elsewhere, read with `nix`) into the file, and the holder of a test takes the time that the clock stood from that same clock.

Reason: the fault is in the clock of the test, which joined two clocks of the system. The holder that is shipped reads one.

Rejected: keeping the moment of the stop in a `static` of the holder of a test. The lint of the repository refuses the shared state. Rejected: running fewer tests at once, leaving the tests out, and running them again. The fault does not depend on the load.

## What the failing starts on the Macs of GitHub showed

Each entry is a premise that the fixes before it took as given, the observation that would differ if it were false, and what the observation showed.

| The premise | The observation | What it showed |
| --- | --- | --- |
| With the faults mended and one slow test left out, every test of the crates passes on the Mac with an Intel processor as it does on the Mac of a session | The failures of that Mac in four runs that were no mended fault, and the times of the test programs of the holder there | It does not hold. Three runs failed in three different tests, each of which measures real time, and the programs of the holder took 226 to 292 seconds there against 138 to 165 on Apple silicon |
| With two tests of the holder at once, they pass on that Mac | Three jobs on that Mac with `--test-threads=2` (run 52237336345) | It does not hold. Two of the three failed, in two tests of the still clock alone, each after it had waited over two minutes for an answer that did not come |
| On that Mac the clock of the wall and `Instant` run apart, and the failures are in the tests whose clock joins the two | A test program that sets three clocks against `Instant` for 600 seconds, on both kinds of Mac (run 52245636273) | The second half holds, the first does not: on both kinds the wall ran 300 ms ahead in 600 seconds on some jobs, and the two tests failed on Apple silicon too. After the fix above, four jobs passed the two tests, two of them with the wall ahead (run 52250045782) |
| On the Mac with an Intel processor, with four tests of the holder at once a save takes over a second and the holder refuses with `NotSaved`, and with fewer at once it does not | Six jobs on that Mac after the fix of the clock, three with `--test-threads=2` and three with 4 (run 52261421747), beside the two jobs with 4 of run 52250045782 and the three with 2 of run 52237336345 | It holds as far as the jobs show: `NotSaved` in 3 of the 5 jobs with four at once, in one to three tests of `trust` each, and in none of the 6 with two at once. That a save took over a second is a reading of `records/keeper.rs`, and no run measured a save |

## Details that the trial settled

- The tests of the crates need the limit of open files raised to 10,240, the path of `quint` in `QUINT` and the reference that `fetch-the-reference.ts` fetches. The fetched library holds both processors.
- The tests of the web need the headless shell of Chromium, which the step installs. They build `web/out`, which the check of the types and the lint of TypeScript read, so those two come after them.
- The Rust tools are the release that `windows.yml` names.

## The questions of the design levels

This unit touches the levels code and architecture. It changes no screen.

| Level | Question | Answer | Where it is checked |
| --- | --- | --- | --- |
| Code | Is the responsibility clear? | `close_what_this_program_did_not_open` of the system crate closes each descriptor above the terminal. The helper calls it where it holds none of its own, and nothing else of the helper changes | `holder`: "A holder that was started with other descriptors" |
| Code | Are external values kept apart? | The names of `/dev/fd` are read once, into numbers. A name that is no number is a failure and no descriptor | The decision on the helper. No test makes such a name |
| Code | Does success also hold on the combined path? | The test starts the real holder from a shell that holds two descriptors, and reads the descriptors of the real program of a tab | `holder`: "A holder that was started with other descriptors" |
| Architecture | Who owns the data and the rules? | The spec `holder` owns what a program gets. The workflow closes nothing for it | `macos`: "A run of the workflow" |
| Architecture | What is compatible? | A program that got three descriptors gets the same three. One that got more gets three | `holder`: "A program looks at what it has" |
| Architecture | How far does a failure reach? | A step that fails leaves the later steps and the other Mac running. A helper that cannot close its descriptors fails its own tab alone | `macos`: "A test of a crate that fails", "A Mac that fails alone" |
| Architecture | Does a later step put right in silence what the product itself sent unfinished? | No. The step of the trial that closed the descriptors before the tests is not in the workflow | `macos`: "A run of the workflow" |

## Risks

- A test that waits a bounded time can fail on the Mac with an Intel processor, which is the slower one. With two tests at once the refusals for a save that took too long did not show in 6 jobs, and that is no promise for a slower day of that Mac.
- Three failures of that Mac have no cause yet. In one run (52261421781, four at once) `most_terminals::a_holder_from_a_low_limit_of_open_files_serves_the_most_terminals_and_refuses_one_more` got `Refused(NoTerminal)` for a tab that it expected to open. The six jobs of run 52261421747 passed that test. In one run (52272546112, two at once) `faults::a_program_whose_drawing_breaks_each_engine_is_told_to_draw_once` of the test program `serving` ended with "nothing more came before typed after the faults: None". In one run (52250045778) the job stood in the tests of the crates for 63 minutes and ended with "The hosted runner lost communication with the server", and GitHub kept no log of it.
- Over the seven runs of the whole workflow that Mac passed three, the last two among them.
- More than two pull requests at once wait for a Mac, since 5 jobs on macOS run at once.
- An image of the runner with another Swift or another macOS can fail a step that passed before, without a change of the repository.

## Not verified

| What is not known | What shows it |
| --- | --- |
| Where the two sockets and the control socket of the network came from that the program of a tab held on the Macs of GitHub. The same test passed on a Mac with macOS 26.7.3 that is reached over a network, alone and beside the other tests of its program | A listing of the descriptors of the holder and of the helper on a runner |
| Whether a program on Windows inherits a handle that the holder was started with. The crate that starts it there was not read to the end | A test on Windows like the one of this unit |
| How large a state a holder on a Mac with an Intel processor hands over within 10 seconds | A measurement on such a Mac |
| Whether the later steps run after a step was stopped for its time. No step of the trial reached its time | A run with such a step |
| Whether GitHub keeps the storage of artifacts free for a public repository. This workflow keeps none | The pages of GitHub |

## Domains read

No subject is new to the repository: it has workflows of GitHub, and the Rust and Swift code of this unit is of crates and tests that exist.

## Scenario review

One run searched the 4 requirements and 8 scenarios of the deltas `macos` and `holder`. It returned 14 clauses, 5 of them shown in part and none without a scenario, and 6 behaviors. A second run searched the requirement "The Mac with an Intel processor leaves two things out" with its 2 scenarios, after the third run of the trial brought the test of a state of a gibibyte into it. It returned 3 clauses, 1 of them shown in part, and 1 behavior. The deltas hold 6 requirements and 17 scenarios now.

A third run searched the requirement "The Mac with an Intel processor runs two tests of a crate at once" with its 1 scenario, which the unit got after the trial of two and of four tests at once. It returned 2 clauses, each of them shown, and no behavior.

Ended: 2026-12-28T04:41:52Z

Ended: 2026-12-28T05:23:29Z

Ended: 2026-12-28T10:09:11Z

Cut:

- Nothing was split, taken out or reworded.
- Kept under its name: the scenario "A program looks at what it has" of "A program gets nothing of the holder but its terminal", which the delta `holder` modifies.
- Written: the scenario "A holder that was started with other descriptors", for the sentence that the delta adds to that requirement.

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| Both Macs, and each test and check, were shown for a pull request and not for a push to `develop` | | `macos`: "A run of the workflow" names both |
| No scenario named the checks of the format | | `macos`: "A run of the workflow" |
| A run that fails was shown for a test of a crate alone | | `macos`: "A run that fails" names each kind of test and of check |
| What a failure leaves running was shown for a test of a crate alone, and not for the other tests of the crates | "A test of a crate that fails does not keep the other tests of the crates from running" | `macos`: "A test of a crate that fails", "A check that fails", "A step after one that failed" |
| A Mac that fails alone was shown for the Mac with an Intel processor | | `macos`: "A Mac that fails alone" names either |
| The tests of the bundle also run the Swift tests that open a window | The proposal leaves those tests out. "It compiles the tests of the Swift programs for their lint and runs none of them" | `macos`: "The tests of the Swift programs" |
| The tests of the crates include the two tests of `hanji-enclave` that ask for a finger | The same sentences. Those tests are tests of `swift/hanji-enclave` | `macos`: "The tests of the Swift programs" |
| A step that installs a tool fails, and the later tests and checks do not run | The proposal said that a step that fails keeps no later one from running, which was wider than the workflow. It names a test or a check now. "When the tools of a Mac cannot be installed, none of its tests and checks runs, and its run fails" | `macos`: "Tools that cannot be installed" |
| On the Mac with an Intel processor no scenario said that no other test is left out | | `macos`: "The test of a state of a gibibyte" names no other test |

Asked:

- A commit is pushed to a pull request whose run still goes on. No team member was asked: the decision "A newer commit of a pull request stops the run of the older one, and a push to `develop` stops none" answers it as the workflow for Windows does, and the requirement of that name holds it.
- A test of a crate is marked as ignored in its source, and neither Mac runs it. No team member was asked: the tests of the crates on a Mac of the team leave those tests out too, so the sentence "Of the tests of the crates it runs those that their source does not mark as ignored" and the scenario "The tests that are marked as ignored" say so, and the proposal names them among what stays out.
- A test does not end. No team member was asked: the decision "A step of tests is stopped after its time" answers it, and the requirement of that name holds it.

Dropped:

- A helper that cannot list or close its descriptors starts no program, and the tab does not say that its program was not started. The helper tells the holder of that failure as it tells of a shell that cannot be run, before it tells that a program runs, which the requirement "A start that fails names its reason" of the spec `holder` holds. No test can make the listing or a close fail, so no scenario was added.

Not searched: the requirements "A step of tests is stopped after its time" and "A newer commit of a pull request stops the run of the older one", and each sentence and scenario that the table and the list above name.
