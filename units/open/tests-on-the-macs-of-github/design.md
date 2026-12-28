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

### The helper closes each descriptor but the three of the terminal before it becomes the program

The helper lists the folder `/dev/fd` and closes each number above 2. A number that is closed already, as the one of the listing itself is, counts as closed. A name of that folder that is no number, a listing that fails and a close that fails for another reason are failures, and the program is not started.

Reason: the spec `holder` promises a program three descriptors. The holder cannot know which descriptors the program that started it left open, and which ones a library of the system opened in the holder or in the helper. The helper is the last code of hanji before the program.

Rejected: closing the descriptors in the step of the workflow, before the tests. It leaves the fault in the program, and one test still failed with it. Rejected: marking each descriptor to be closed at the start of the holder. It does not reach a descriptor that is opened later, in the holder or in the helper. Rejected: leaving the two tests out on the Macs of GitHub. The promise would be checked on no computer that hands descriptors down.

Cost: a helper that cannot list or close its descriptors starts no program. It ends as a helper does whose program cannot be run, after it told the holder that the program runs.

### The name of the login in a tab is compared with the name of the login outside it

Reason: `logname` prints the name of the login of the session, which only the superuser sets. In a session that another user started for the user, as the runner of GitHub and a service of remote logins do, it is not the name of the user. The holder sets the variable `LOGNAME` from the user database, which another test shows.

Rejected: leaving the test out on the Macs of GitHub. It would also be left out for a start of the helper that loses the name of the login.

### The test of a long name collects the fitting beginnings in a loop

Reason: the loop compiles with Swift 6.3 and with Swift 6.4, and collects the same beginnings.

Rejected: choosing a newer Xcode in the workflow. The Macs of GitHub hold none with Swift 6.4. Rejected: leaving the lint of the Swift tests out there.

## Details that the trial settled

- The tests of the crates need the limit of open files raised to 10,240, the path of `quint` in `QUINT` and the reference that `fetch-the-reference.ts` fetches. The fetched library holds both processors.
- The tests of the web need the headless shell of Chromium, which the step installs.
- The Rust tools are the release that `windows.yml` names.

## The questions of the design levels

This unit touches the levels code and architecture. It changes no screen.

| Level | Question | Answer | Where it is checked |
| --- | --- | --- | --- |
| Code | Is the responsibility clear? | `become_the_program` of the system crate leaves the terminal alone among the descriptors and then starts the program. It changes nothing else of the helper | `holder`: "A holder that was started with other descriptors" |
| Code | Are external values kept apart? | The names of `/dev/fd` are read once, into numbers. A name that is no number is a failure and no descriptor | The decision on the helper. No test makes such a name |
| Code | Does success also hold on the combined path? | The test starts the real holder from a shell that holds two descriptors, and reads the descriptors of the real program of a tab | `holder`: "A holder that was started with other descriptors" |
| Architecture | Who owns the data and the rules? | The spec `holder` owns what a program gets. The workflow closes nothing for it | `macos`: "A run of the workflow" |
| Architecture | What is compatible? | A program that got three descriptors gets the same three. One that got more gets three | `holder`: "A program looks at what it has" |
| Architecture | How far does a failure reach? | A step that fails leaves the later steps and the other Mac running. A helper that cannot close its descriptors fails its own tab alone | `macos`: "A test of a crate that fails", "A Mac that fails alone" |
| Architecture | Does a later step put right in silence what the product itself sent unfinished? | No. The step of the trial that closed the descriptors before the tests is not in the workflow | `macos`: "A run of the workflow" |

## Risks

- A test that waits a bounded time can fail on the Mac with an Intel processor, which is the slower one. In the first run of the trial `large_states::a_state_of_a_gibibyte_is_handed_over` and `late_confirmations::an_approval_that_is_confirmed_too_late_is_kept_and_given_nowhere` failed there on a time, and passed in the second run.
- More than two pull requests at once wait for a Mac, since 5 jobs on macOS run at once.
- An image of the runner with another Swift or another macOS can fail a step that passed before, without a change of the repository.

## Not verified

| What is not known | What shows it |
| --- | --- |
| Where the two sockets and the control socket of the network came from that the program of a tab held on the Macs of GitHub. The same test passed on a Mac with macOS 26.7.3 that is reached over a network, alone and beside the other tests of its program | A listing of the descriptors of the holder and of the helper on a runner |
| Why `kills::a_holder_that_is_killed_at_a_hundred_moments_leaves_the_tabs_of_one_change` failed once on Apple silicon | A later unit |
| Whether a program on Windows inherits a handle that the holder was started with. The crate that starts it there was not read to the end | A test on Windows like the one of this unit |
| Whether the later steps run after a step was stopped for its time. No step of the trial reached its time | A run with such a step |
| Whether GitHub keeps the storage of artifacts free for a public repository. This workflow keeps none | The pages of GitHub |

## Domains read

No subject is new to the repository: it has workflows of GitHub, and the Rust and Swift code of this unit is of crates and tests that exist.

## Scenario review

One run searched the 4 requirements and 8 scenarios of the deltas `macos` and `holder`. It returned 14 clauses, 5 of them shown in part and none without a scenario, and 6 behaviors. The deltas hold 6 requirements and 15 scenarios now.

Ended: 2026-12-28T04:41:52Z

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

Asked:

- A commit is pushed to a pull request whose run still goes on. No team member was asked: the decision "A newer commit of a pull request stops the run of the older one, and a push to `develop` stops none" answers it as the workflow for Windows does, and the requirement of that name holds it.
- A test does not end. No team member was asked: the decision "A step of tests is stopped after its time" answers it, and the requirement of that name holds it.

Dropped:

- A helper that cannot list or close its descriptors starts no program, and the tab does not say that its program was not started. The sentence of the proposal that spoke of the tab was wrong about the helper, which tells the holder that the program runs before it becomes the program. It says now that such a helper ends as one whose program cannot be run, which allows the behavior. No test can make the listing or a close fail.

Not searched: the requirements "A step of tests is stopped after its time" and "A newer commit of a pull request stops the run of the older one", and each sentence and scenario that the table above names.
