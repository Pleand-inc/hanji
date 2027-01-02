# Design: the holder waits for the end of a whole group on a Mac

## The fault

1. **The reason.** The scenario "A program that the agent started ignores the hang-up too" of `holder` says that the agent and the `sleep` beside it had ended when the viewer was attached. Its test, `a_program_beside_an_agent_that_ignores_the_hang_up_as_it_does_is_ended_with_it`, failed once in a run of every test on a Mac with macOS 27.2.1 and passed in each of 60 runs of its own. Which of the two was still there was not read.
2. **The scenario that shows it.** A process that leads a group of its own is ended with SIGKILL, and its parent has not taken its end. Taking each refusal as the end, the new test of the group failed there on that Mac. Taking "no such process" alone as the end, it passed.
3. **The cause at its full width.**
   - The code: `end_those_that_outlived_their_holder` waits with `Group::is_there`, which is `kill(-group, 0)` without a failure. In a trial on that Mac with 200 groups of two processes, each killed as a group, `kill(-group, 0)` failed with `EPERM` after the kill in some rounds while the second process could still be found by its number, and with `ESRCH` at last in all of them.
   - The spec: it says that the group is ended before a viewer is taken, and not when a group counts as ended.
   - The test: it looks once, and the moment in which the answer is wrong is short. The load of the computer makes it longer.
   - The checks: none reads the failure of a call of the system.
4. **The kind.** An order of acts: the viewer is taken between the signal and the end of the processes.
5. **The proposition.** A group of processes counts as ended only when the system lists none of it.
6. **The places.** Each use of a question to a group or a process, by a search of the crates:

| The place | Found |
| --- | --- |
| `end_those_that_outlived_their_holder` in `crates/hanji-holder/src/serving/processes.rs` | Broken |
| `let_go` in `crates/hanji-holder/src/programs/table.rs`, which keeps a group for a later signal when it is there | Held. It asks whether a group can still take a signal, and one that is ending cannot |
| `Program::is_there`, the question by the number of a process | Held. It finds a process until its end was taken |
| `crates/hanji-system/src/windows/process.rs` | Held, by a reading. The holder waits there for no program of the one before, and has the question so that one code of the holder is built for both systems |

## Decisions

### A group is asked two things

`Group::is_there` stays and says whether a group can take a signal. `Group::has_ended` says whether the system lists none of it, which is the failure `ESRCH` and no other.

Reason: the holder asks for both. With one question that takes `EPERM` as "there", `let_go` would keep a group that is ending and send it SIGKILL later, when its number may belong to another group.

A process of another user, such as one under `sudo`, answers `EPERM` for as long as it runs, by the manual of `kill`. The two cases are not told apart: the holder waits its 2 seconds for both. This was read and not run.

Left out: to have the test wait for the end. It would pass while the holder breaks the promise that the test is there for.

### The wait keeps its limit

The loop of the holder is the one that there was, with its pause of 5 milliseconds and its limit of 2 seconds.

## Which test shows what

| Scenario | Test |
| --- | --- |
| "A process of the group is ending" | `a_group_has_ended_when_the_system_lists_no_process_of_it_and_not_before` in `crates/hanji-system/tests/system/programs.rs` |
| "The end of a process of the group is never taken" | `the_next_holder_waits_once_for_all_groups_in_which_an_end_is_never_taken` in `crates/hanji-holder/tests/serving/left_behind.rs`. With the question of before the holder took the viewer after 71 milliseconds and the test failed |
| The other scenarios of the requirement | The other tests in that file, unchanged |

## Scenario review

One run searched what the delta changes in its one requirement, by reading alone. It returned 4 clauses, one of them not shown (in part), and 2 behaviors.

Ended: 2027-01-02T01:59:02Z

Cut:

- The sentence on when a program and its group have ended was written, because the requirement said "ends it and the rest of its process group" and not when a group counts as ended.
- The sentence on the 2 seconds was reworded to name the group beside the program.
- The scenario "A process of the group is ending" was written for the new sentence.

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| The limit of 2 seconds, as to a group whose program has ended | The clause itself | "The end of a process of the group is never taken" |
| The holder waits 2 seconds for each of several programs | "After 2 seconds the holder takes viewers whatever is left", of the proposal, and "once for all of them", which the requirement says now | The same scenario, with five tabs |
| The agent of a tab cannot be started while a process of its group is still listed | "Until that program has ended, a `start` for its terminal gets `already-running`", of the main spec, which names the program alone, and the new sentence that what is left of its group holds no `start` back | The same scenario, whose `start` of each tab gets `accepted` |

Asked:

- none

Dropped:

- none

Not searched: the two sentences "once for all of them" and "What is left of its group holds no `start` back", and the scenario "The end of a process of the group is never taken".

## Use as the user

The unit changes nothing that a user meets, so no run looked at it.
