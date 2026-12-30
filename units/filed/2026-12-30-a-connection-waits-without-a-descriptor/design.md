# Design: a connection waits while the holder has no descriptor left

## The fault

1. **The reason.** The requirement "A want of descriptors refuses one thing and ends nothing" of `holder` says that a connection waits when no descriptor is left. The test of its scenario "The limit cannot be raised" failed in 9 of 105 runs on a Mac with macOS 27.2.1: the holder had closed the connection of the viewer that waited.
2. **The scenario that shows it.** 80 viewers connect to a holder that may open 64 files, 40 of them leave, and each of the other 40 is asked for an answer. It failed in 6 of 6 runs.
3. **The cause at its full width.**
   - The code: `Listener::next_caller` (`crates/hanji-system/src/unix/listener.rs`) calls `accept` and reads from its failure that no descriptor is left. The kernel of macOS takes the connection from the queue before it looks for a descriptor, and closes the connection when it finds none ([`uipc_syscalls.c`](https://github.com/apple-oss-distributions/xnu/blob/f6217f891ac0bb64f3d375211650a4c1ff8ca1ea/bsd/kern/uipc_syscalls.c#L619), read and not run). The door rests for 100 milliseconds after such a failure, so it costs one connection ten times a second.
   - The spec: the sentence says that a connection waits, and the scenario looks at one viewer that waited.
   - The test: it looks at the last of the viewers, which is cut only when the queue comes to it.
4. **The kind.** One act in one state: a connection is taken while no descriptor is free.
5. **The proposition.** A connection that waits at a door of hanji is taken only when a descriptor is free for it.
6. **The places.** Each place of the crates that calls `accept`, by a search:

| The place | Found |
| --- | --- |
| `Listener::next_caller` on macOS, for the door of the viewers and for the door of the acts on trust | Broken, in one function for both |
| `Listener::next_caller` on Windows | Not looked at. A thread takes each caller there and hands it to the holder, and no failure of it was tried |
| `crates/hanji-holder/src/serving/handover/descriptors.rs` | A test |

## Decisions

### The listener asks for a descriptor before it takes a connection

`next_caller` asks the system, in this order: whether somebody waits, with a `poll` that does not wait; whether there is a descriptor, by opening a socket and closing it again; and then for the connection.

Reason: a socket that is opened needs what a taken connection needs, a place in the table of the process and one in that of the system, so its failure tells of both wants. The question whether somebody waits comes first, so that a door at which nobody waits does not rest.

Rejected:

- To keep one descriptor in reserve, and to give it back before each `accept`. The listener would have to hold it, get it anew after each connection, and know what to do when it gets none.
- To raise the limit of open files. The holder does so where the system lets it. The scenario is about a limit that cannot be raised.

### An interrupted question is asked again

The holder hears of the end of a program by a signal, and a signal that arrives during a `poll` breaks it off, also one that does not wait. The question got no answer then, so it is asked again. Taken as a failure of the listener, it lets the door of the holder rest for a tenth of a second and writes a log entry on a connection that was not taken. The holder of the tests ended on it: 12 of its 408 tests failed on a Mac of GitHub, each at the end of a program or at a handover.

### The time for a first message begins when the connection is taken

The holder counts it so already, and no sentence said it. Counted from the moment at which the other side connected, a connection that waited longer than 10 seconds would be closed as soon as it is taken, and the viewer would find it closed without a reason once more.

## Limit

Another thread of the holder can take the last descriptor between the question and the `accept`. The connection is cut then, as before.

## Which test shows what

| Scenario | Test |
| --- | --- |
| "A terminal is started without a descriptor left" | `a_start_without_a_descriptor_is_refused_and_the_programs_go_on` in `crates/hanji-holder/tests/serving/starting.rs`, unchanged |
| "The limit cannot be raised" | `a_viewer_that_finds_no_descriptor_waits_and_costs_nothing` in the same file, which now asks each viewer that stayed |
| "One descriptor comes free at a time" | `each_descriptor_that_comes_free_is_for_the_next_connection_however_long_it_waited` in the same file. It waits 11 real seconds: the clock that the tests can move is read from a file, and a holder without a descriptor reads none |

With the change the second test passed in 40 of 40 runs and the third in 12 of 12. Without it the second failed in 6 of 6 and the third in its one run.

## Domains

No file of a domain was read, and none was written. The records of Rust and of macOS of the harness were searched for `accept` and for descriptors, and the record of the failures of this test was read. It names no cause.

## Scenario review

One run searched the one requirement of the delta, which held 2 scenarios, by reading alone. It returned 4 clauses, 3 of them not shown (each in part), and 2 behaviors.

Ended: 2026-12-30T00:34:15Z

Cut:

- "a connection waits" became "each connection that comes waits", and the sentence that the holder closes no connection for want of a descriptor was written, because the old sentence was read as true of one viewer.
- The scenario "The limit cannot be raised" was reworded: it names the counts of the viewers, and asks each viewer that waited in place of one.

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| "each connection that comes waits", as to one to report and one for acts | The clause itself, which now says "whatever it is for" | "One descriptor comes free at a time" |
| "when one is free again", as to one alone | The clause itself, which now says "when one descriptor is free again" | The same scenario |
| "The holder closes no connection because it has no descriptor for it", as to one that is no viewer and one that was taken | The clause itself, which now says "neither one that waits nor one that it has taken" | The same scenario, and "The limit cannot be raised", which now serves the attached viewers that stayed |
| A connection that waited longer than 10 seconds is closed when it is taken | "Each connection that waits stays open, and is taken when a descriptor is free again", of the proposal, and the new sentence on the 10 seconds | "One descriptor comes free at a time", whose viewer waits for 11 seconds |
| An idle attached viewer is closed for the sake of one that waits | "neither one that waits nor one that it has taken" | "The limit cannot be raised", whose attached viewers are served |

Asked:

- none

Dropped:

- none

Not searched: the scenario "One descriptor comes free at a time" and the reworded sentences.
