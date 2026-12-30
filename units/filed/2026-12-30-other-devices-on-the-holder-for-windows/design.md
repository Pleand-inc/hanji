# Design: the holder on Windows serves other devices

## Context

The part of the holder that serves other devices was built for Unix alone: `carrier` (the connection to the relay), `enclave` (the requests to the program of the keys), `trusting`, and the modules of `serving` for acts, channels and the relay. Few of these files call the system. The connection waits for a file descriptor, the program of the keys is read with `poll`, the change of the network comes from a socket of macOS, and `caffeinate` keeps the Mac awake.

The loop of the holder on Windows waits for channels of `crossbeam-channel` (`crates/hanji-system/src/windows/waiting.rs`), and not for handles of the system. hanji holds no `unsafe` code, so a call of Windows comes from a crate with a safe interface.

## Decisions

### Two threads carry the connection to the relay

`Wire` of `hanji-system` is a TCP connection that a loop can wait for. On Unix it is the socket. On Windows one thread reads the socket into a queue and one writes a queue to it, each queue of at most 16 pieces of 16 KiB, as the pipes of the viewers do. During the handshake of TLS, which happens beside the loop, `Wire` reads and writes the socket itself.

Reason: the loop then waits for the relay as it waits for everything else, and a relay that takes nothing fills a queue and holds up nobody.

A `Wire` that was dropped leaves two threads for a while. The reader looks once a second whether the `Wire` is still held. The writer sends what is in its queue, and 5 seconds later the socket is closed for both. One piece that the other end does not take ends the writer after a minute. So a relay that hangs keeps no thread for good.

Rejected: a socket that does not wait, asked again after a pause. It costs a wake of the processor for each look, or a delay for each frame.

### Acts on trust have a pipe of their own

The holder opens a second pipe and writes its name to `trust.pipe`, as it does with `holder.pipe` for the viewers. On macOS the second door is the socket `trust.sock`.

Reason: the spec `remote` lets trust be changed at the computer alone, and a channel of another device ends at the door of the viewers. With two doors no message that comes over a channel can reach the code that takes acts.

Rejected: one pipe, on which the first message says what the connection is for. A fault in one reader would then reach the other.

### The program of the keys is started with three pipes and no console

Each request starts the program, gives it the request on its standard input, and reads its standard output and error to the end, each on a thread of its own, up to the time that the request may take.

Reason: a pipe of a child cannot be waited for with a limit without `unsafe` code, and a thread for each end keeps a full pipe from holding up another one.

### `keepawake` keeps Windows awake

The holder asks through the crate `keepawake` 0.6.1, for the system alone and not for the display. The request belongs to the process, so it ends with the holder in whatever way that ends.

Rejected: a program of the system that is started for this, as `caffeinate` on macOS. Windows has none.

`caffeinate -s` holds on the power adapter alone. Windows has no such request, so the holder reads the state of the power every 10 seconds while the computer is open to other devices. A computer without a battery counts as one on its adapter.

Reason for a look and no event: a look needs no handler that lives beside the loop, and Windows waits minutes before it sleeps for want of use.

On a laptop with Modern Standby the request does not hold on the battery as `caffeinate` does on a Mac. Microsoft writes of `PowerSetRequest` that Windows ends a request for the system 5 minutes after the time at which it would have slept, and its page on `SetThreadExecutionState`, which `keepawake` calls, does not speak of the case. So the spec promises what the holder asks for, and names that end.

After a refusal the holder tries again at the next look, or when the next device attaches, and logs `not-kept-awake` once until it was kept awake or needs it no longer.

### A change of the network is told by Windows

The holder registers for `NetworkStatusChanged` of `Windows.Networking.Connectivity`. The handler wakes the loop, and the loop does what it does on macOS.

### `hanji-holder.exe` gets no keys and no relay

`crates/hanji-holder/src/main/on_windows.rs` hands the holder neither. The tests give both.

Reason: without a program of the keys nobody can set the computer up, and the requirement "hanji on Windows connects to no relay" holds until that program and its screens are there.

## Limits

- The handover of a running holder to a newer one is not on Windows, and so neither is its farewell to other devices.
- A laptop with Modern Standby on its battery can go to sleep while a device is attached, as the decision on `keepawake` says. No run showed it.
- Nothing told the holder of a change of the network on a real computer with Windows. The tests give the change themselves.
- In a distribution of WSL 1 that had stopped and was started anew, a start can end with `Wsl/Service/0xd0000225` within a second after a holder was killed whose tab had run a program of that distribution and had taken a new size. On a computer of GitHub it came in 4 of 6 such starts, in none of 24 that came a second later or more, and in none of 114 that came after a tab that was closed while its holder ran on. The 19 tests of a distribution failed for it in 6 of 8 runs after a rest of 25 seconds, and in none of 24 runs of the same tests while a program kept the distribution running. The import of the distributions for the tests starts such a program for that reason. WSL 2 was not tried.
- The library for TLS needs a C compiler. A check of the code for Windows on a Mac needs the headers of that library and links nothing.

## The questions of the design levels

| Level | Question | Answer | Where it is checked |
| --- | --- | --- | --- |
| Code | Is the responsibility of each function clear? | What differs between the systems stands in files whose names end with `on_unix` and `on_windows`. What decides is written once | A reading of the change |
| Code | What happens on a value that fails? | A refusal to stay awake is logged and tried again. A state of the power that cannot be read counts as a refusal | The unit tests of `keeping_awake_on_windows.rs` |
| Code | Does success also hold on the combined path? | The tests of `trust` run a whole holder with a relay, a device and a program of the keys as processes of Windows | `windows`: "Another device works in a terminal" |
| Architecture | Who owns each rule? | The spec `remote` owns the rules of trust and of channels on both systems. `windows` holds what differs | A reading of the delta |
| Architecture | Do the dependencies point in the intended direction? | `hanji-holder` uses `hanji-system`, as now. `keepawake` is new, for Windows alone | A reading of the files `Cargo.toml` |
| Architecture | What is compatible? | No message changes, and no file of macOS | The tests of `serving` and `trust` on macOS |
| Architecture | How far does a partial failure reach? | A relay that hangs holds up its own two threads. A program of the keys that hangs is ended at its limit | `hanji-system`: `wire.rs`. `hanji-holder`: the tests of `enclave` |

The other levels are not touched: no screen and no text for a person changes.

## Which test shows what

Each test runs on a computer of GitHub with Windows, and those without a note on macOS too.

| Scenario | Test |
| --- | --- |
| Another device works in a terminal | `trust`: `a_tab_and_its_drawer_that_are_opened_from_elsewhere_run_here_and_are_shown_at_both` |
| The person changes whom the computer trusts | `trust`: `the_log_of_access_names_each_event_with_its_device`, `an_act_that_another_key_signed_is_refused_and_leaves_its_number_to_the_genuine_one`, `a_signed_act_is_taken_once` |
| A device that nobody approved | `trust`: `the_log_of_access_names_each_event_with_its_device`, `a_device_of_no_organisation_is_not_let_in` |
| The device is removed | `trust`: `a_removal_ends_the_channel_of_the_device_and_refuses_the_next_one` |
| The connection to the relay is cut | `trust`: `what_a_program_printed_during_a_cut_is_shown_and_can_be_read_after_it` |
| The network of the computer changes | `trust`: `a_change_of_the_network_starts_an_attempt_while_the_computer_waits`, `a_change_of_the_network_starts_an_attempt_while_no_app_is_open`. The change is told by the test and not by Windows |
| A device on a slow line | `trust`: `a_slow_viewer_of_50_mib_holds_up_nobody_and_shows_the_present_screen_after_them` |
| The program of the keys does not answer | `trust`: `a_program_of_the_keys_that_does_not_answer_holds_up_no_terminal_and_is_given_up`. `enclave`: `a_program_that_does_not_answer_a_signature_without_a_question_is_ended_after_ten_seconds` |
| A second holder is started beside an open channel | `trust`: `a_second_holder_ends_and_the_channel_of_a_device_goes_on` (Windows alone) |
| The computer is asked to set up its keys | `on_windows`: `the_holder_that_a_person_starts_makes_no_keys_and_serves_its_window` (Windows alone) |
| Who may connect to the pipe for acts | `on_windows`: `both_pipes_are_for_the_user_and_the_system_and_no_socket_file_is_made`, `a_client_of_another_computer_is_refused` (Windows alone) |
| An act over the pipe for acts | `trust`: `a_signed_act_is_taken_once`, whose app reads the name of the pipe from the file |
| An act over the pipe of the viewers | `trust`: `an_act_over_the_door_of_the_viewers_is_malformed_and_changes_no_trust`, `an_act_that_comes_over_a_channel_is_malformed` |
| The name of the pipe for acts | `on_windows`: `each_start_has_a_new_name_after_an_end_and_after_a_kill` (Windows alone) |
| Devices on a computer on its battery | `keeping_awake_on_windows.rs`: the unit tests on what is wanted and what is asked (Windows alone). When the last device is gone is decided by code that both systems share, which `serving` shows on macOS: `two_devices_keep_the_mac_awake_with_one_program_until_the_last_leaves`. No test ran on a battery |
| Windows refuses | `keeping_awake_on_windows.rs`: `a_refusal_is_told_once_and_the_next_look_tries_again` (Windows alone, with a refusal that the test gives) |
| Only this computer is attached, The screen of the computer, The person opens the computer and closes it again | `trust`: `being_open_to_other_devices_keeps_the_computer_awake_until_it_is_turned_off` (Windows alone) |
| The power adapter is pulled out | `keeping_awake_on_windows.rs`: `an_open_computer_follows_its_power_adapter_within_ten_seconds` (Windows alone, with a state of the power that the test gives) |
| The holder is killed | `trust`: `a_holder_that_was_killed_keeps_the_computer_awake_no_longer` (Windows alone) |

## Domains

Read: `rust`. Written: none.

## Scenario review

One run searched the 4 requirements of the delta, which held 13 scenarios, by reading alone. It returned 22 clauses, 13 of them not shown or shown in part, and 6 behaviors. The delta holds 5 requirements since.

Ended: 2026-12-30T03:48:20Z

Cut:

- Reworded, "A device that nobody approved": a line of the log of access has no name of its own.
- Reworded, "The connection to the relay is cut": the holder keeps a bounded number of lines.
- Reworded, "The network of the computer changes": the spec `remote` starts no attempt within 10 seconds after the last one.
- Taken out, "The relay takes nothing": it promised a bound of memory that no sentence holds.
- Written, "A device on a slow line".

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| The acts on trust and their lines in the log, of which a removal and a refusal alone were named | | "The person changes whom the computer trusts" |
| The holder asks the program that it was given | | "The person changes whom the computer trusts", "The program of the keys does not answer" |
| `hanji-holder.exe` is given neither the program nor the name | | A requirement of its own, with "The computer is asked to set up its keys" |
| The holder waits for the program of the keys and serves nobody meanwhile | "serves every viewer while it waits for the answer", as on macOS | "The program of the keys does not answer" |
| A newer holder takes the programs and the devices over | "a holder hands nothing to a newer one", from the proposal | "A second holder is started beside an open channel" |
| The holder takes acts from the second pipe, whose name `trust.pipe` holds | | "An act over the pipe for acts" |
| Acts are taken from that pipe alone, also not from a channel | | "An act over the pipe of the viewers" names the channel |
| Two devices of which the first leaves | | "Devices on a computer on its battery" |
| Windows stays awake on the battery, while the holder can only ask for it | The requirement promises the request, and names the end that Windows gives it | "Devices on a computer on its battery" |
| The end of the holder ends the request | | "The holder is killed" |
| A refusal is logged and the viewer is served | "logs `not-kept-awake` once, serves the viewer all the same, and asks again" | "Windows refuses" |
| The holder keeps Windows awake for the window of the computer alone | "at no other time" | "Only this computer is attached" |
| A device is attached to an open computer | | "The person opens the computer and closes it again" names one |
| An open computer keeps its display on | "The screen may go off", as on macOS | "The person opens the computer and closes it again" |
| A refusal on an open computer is not told | "A refusal of Windows is treated as while a device is attached", as on macOS | "Windows refuses" |

Asked:

- none

Dropped:

- `hanji-holder.exe` opens the second pipe although it has no keys: the requirement says "Each holder on Windows", and the proposal says so since.

Not searched: the requirement "The holder that a person starts on Windows has no keys and no relay" and the scenarios and sentences of the table above.
