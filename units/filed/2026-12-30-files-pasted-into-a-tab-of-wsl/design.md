# Design: files pasted into a tab of WSL

## Context

The app asks the window program for the clipboard and makes the text of a paste itself. `take_the_clipboard` (`crates/hanji-app/src/session/typing.rs`) turns files into text with `paths_for_this_system` (`crates/hanji-app/src/pasting.rs`) before it looks at where the paste goes: a terminal, a field, the bar that finds or the panel. On Windows that text is the path of Windows, in double quotes where it holds a sign that a shell reads.

The holder starts the program of a terminal. `command_of` (`crates/hanji-system/src/windows/command.rs`) looks for the program on Windows, and when there is none it reads the name of the default distribution from the registry and starts the command through `wsl.exe`. It uses the name only to learn that there is a distribution, and drops it.

The holder tells a viewer of a terminal with the message `terminal`, which is written whole each time: the number, the state, the size, the title and the status records. A message of a kind that a viewer does not know ends its connection.

## What was measured

A trial asked `wslpath -u`, the program with which WSL itself turns a path of Windows into one of the distribution. It ran on a computer of GitHub with Windows Server 2025 and WSL 3.0.5, in a distribution of version 1, and on a PC with Windows 11, in a distribution of version 2. Both gave the same answers.

| Asked | Answer |
| --- | --- |
| `C:\work\a b.txt`, `C:\work\it's.txt`, `C:\work\한글.txt`, `c:\Work`, `D:\work` | `/mnt/c/` or `/mnt/d/`, and the rest with its letters unchanged and `/` for `\` |
| `\\wsl.localhost\<its own name>\home` | `/home` |
| `\\wsl$\<its own name>\etc\passwd` | `/etc/passwd` |
| The share of its own name without a folder | `/` |
| A path of a share whose name is not that of a distribution | Status 1 and no path |

Not asked: a path of the share of another distribution, and a distribution with another `[automount] root`.

How `wsl.exe` reads its words was read in the source of WSL, `src/windows/common/WslClient.cpp` and `src/windows/inc/wsl.h` at the commit `0629695b0169b6148a5c7213688db8305aadbc83`. No run checked it.

- An identifier of a distribution and then a `~` may stand first. The identifier is 32 digits of base 16 in the groups 8, 4, 4, 4 and 12 with `-` between them, in curly brackets or without them (`ToGuid` of `src/shared/inc/stringshared.h`).
- Options follow until `--`, `-e`, `--exec`, or the first word that does not begin with `-`. What follows is the command for the distribution.
- `-d` and `--distribution`, `--distribution-id`, `-u` and `--user`, `--cd`, `--shell-type` and `--parent-console` take the next word as their value. `--system` takes none.
- The words of the options are compared letter by letter, and a second distribution is refused.

## Decisions

### The holder gives a terminal the name of its distribution

`command_of` gives the name of the distribution beside the command. `PseudoTerminal::start` hands it on with the program that it started, the `Run` of the terminal keeps it, and `Programs` (`crates/hanji-holder/src/programs/table.rs`) gives it for a terminal as long as the program runs. On macOS each `Run` has none.

Reason: the name belongs to one start. The next start of the same terminal can run elsewhere, such as after the person installed the program on Windows, and a name that is kept with the run is never older than the program.

Rejected: a guess of the app from the command of the tab. The app does not know what the `PATH` of the holder holds, nor whether the fall back to WSL happened.

### The words of `wsl.exe` are read as WSL reads them, up to its command

The program that was found on Windows counts as `wsl.exe` when the last part of its path is `wsl.exe`, compared without regard to capitals. So `wsl`, `wsl.exe` and a whole path are one case. Its words are read by the list above: the value of an option is passed over, and reading stops where the command for the distribution begins.

Reason: `wsl -- tool -d dev` gives `-d` to `tool`, and `wsl -u -d …` gives it to `-u`. A search for `-d` among all words would name a wrong distribution, and a file of the share of the right one would then be pasted by a path that opens nothing.

An option that the list does not hold takes no value. The name is kept as the person wrote it: names of distributions are compared without regard to capitals wherever they are used here.

An identifier as the first word, in curly brackets or without them, `--distribution-id` and `--system` choose the distribution by another thing than its name. Such a terminal gets no name, and a file is pasted there as Windows writes it.

Rejected: the name of the default distribution, as without `-d`. A file of its share would get the path of a file that the distribution which runs does not hold. Rejected too: to look up the name of an identifier in the registry, which adds a reading for a form that WSL writes for itself.

`wsl.exe` with a word that runs no command, such as `--list`, prints and ends. Its terminal has a name for as long as it runs, and nothing reads a paste there.

### A new message stands in the place of `terminal`

`terminal in a distribution` carries what `terminal` carries and, after it, the name. Its kind is 45, the next free one of the holder. A viewer that agreed on the version 6 or a later one gets it in the place of `terminal` while the program of the terminal runs in a distribution. Each other viewer, and each other terminal, gets `terminal` with the bytes of before.

`message_of` (`crates/hanji-holder/src/serving/sending.rs`) makes the message when it is sent, and knows the connection and so its version. It is the one place that chooses between the two.

Reason: each of the two messages tells the whole state of a terminal. The order among them is the one that `terminal` has now, a viewer that attaches later needs nothing more, and the end of the program takes the name away by the `terminal` that tells the end. The list of what waits for a viewer (`crates/hanji-holder/src/serving/pending.rs`) and the model `models/viewer.qnt` stay as they are.

Rejected:

- A field at the end of `terminal`. It changes the bytes of the message for each viewer, and the reader of a message does not know the version that was agreed.
- A message with the number and the name alone. It would need an order against `terminal`, a way to say that the name is gone, and one more thing that waits for a slow viewer.
- A field of `tabs`. A tab has two terminals and `tabs` is told when the list changes, while the name changes with a start.

The app keeps what it is told in the place where it keeps the `Terminal` (`crates/hanji-app/src/computer.rs`): the name with the one message, and none with the other.

### The protocol gets the version 6, and the programs 0.6.0

A viewer that does not know the kind 45 would end. So the message needs a version, and by the rule of the spec `holder` a newer version of the programs. Beside a holder of an older version the app is told no name and pastes as before; nothing tells the person of it.

Reason for telling nothing: the paste is what it was in the version before.

### The path is made from the text of the path, in one function for each system

The rule "a path on a drive is `/mnt/`, the letter and the rest" is in `as_a_distribution_names` (`crates/hanji-system/src/windows/places.rs`), which is built on Windows alone. It moves to a module of `hanji-system` that every system builds, and works on the letters of the path. The guide and `report` go on using it. The paste adds the share of the terminal's own distribution.

| The path | The text inside |
| --- | --- |
| A letter, `:` and `\` or `/` | `/mnt/`, the letter in lower case, and the rest with `/` for `\` |
| `\\wsl.localhost\<name>` or `\\wsl$\<name>` with the name of the terminal, alone or with a rest after `\` | `/` and the rest with `/` for `\` |
| Every other one | None: the path stays as Windows writes it |

What `as_a_distribution_names` answers for the callers of now does not change: a drive in the long form, `\\?\C:\`, gives the path on that drive, and `\work`, `C:work` and `work` give none.

Reason: the path of a file is a text of the clipboard, and `std::path` knows the prefixes of Windows on Windows alone. As a function on text it is one rule, and its tests run on each system.

Rejected: starting `wslpath` for each paste. It would start a program in the distribution between the key and the text, and the app would have to wait for it or answer for a distribution that hangs.

The name of the share is compared with the name of the terminal without regard to capitals, for letters outside ASCII too. A path of the share of another distribution stays as Windows writes it: its rest is a path of that other one, and here it would name another file or none.

### The quotes are those of a POSIX shell, for each path

Into a terminal with a distribution each path goes through `paths_in_quotes_of_a_posix_shell`, which macOS uses now and which is built on each system. It writes single quotes around every path and `'\''` for a quote in it.

Reason: the shell or the agent of the distribution reads the text. A path that stays as Windows writes it is quoted in the same way, because `\` between no quotes would be taken out by the shell.

### Only the paste into a terminal changes

`take_the_clipboard` looks at the taker first. For `Taker::Terminal` whose terminal has a distribution it makes the text for that distribution, and for every other taker and terminal it calls `paths_for_this_system` as before. The distribution is the one that the app knows when the clipboard is answered. The limit of 1,000,000 bytes is checked on the text that was made, as now, and the question about a paste of more than one line does not change.

Reason: a field holds text for hanji, which is a program of Windows.

The code is the same on macOS. A path of macOS is on no drive and in no share of a distribution, so also a Mac that shows a terminal of a Windows computer pastes the path that it pasted before.

## What stays as it is

- The messages of a viewer and those of the second socket, and each message of the holder but the new one.
- What a person reads: no notice, no option and no row of the settings.
- The start of a program in WSL, its folder, its environment and its hook.
- The shell of a drawer and the quick shell. On Windows both are `cmd.exe`, so they have no distribution.
- A handover between two holders, which exists on macOS alone and carries no name.
- The workflow `windows.yml`.

## The questions of the design levels

| Level | Question | Answer | Where it is checked |
| --- | --- | --- | --- |
| Code | Is the responsibility of each function clear? | One function reads the name from the words of `wsl.exe`, one makes the path inside from a path and a name, and one puts paths into quotes. None reads or changes a state | `windows`: "A named distribution", "Files of the distribution" |
| Code | Are responsibilities with different reasons to change mixed? | What was started is known by the holder, and how a path is written by the app. The message between them carries a name and no path | `windows`: "Files of other shares" |
| Code | What happens on a value that fails? | A path that the rule does not know stays as Windows writes it. A `wsl.exe` without a named and without a default distribution, and one that chooses its distribution by another thing than a name, give no name | `windows`: "Files of other shares", "A user without a default distribution", "A distribution that is chosen by another thing than its name" |
| Code | Does success also hold on the combined path? | The paste goes through the real session of the app with a holder that names the distribution, and the paths that the function makes open files in a real distribution | `windows`: "Files on drives", "A program of the distribution opens the files" |
| Architecture | Who owns each rule? | The holder owns which distribution a terminal has. WSL owns where a drive is mounted, and hanji writes the usual place down once | `windows`: "The person enters a distribution from a shell of Windows" |
| Architecture | Do the dependencies point in the intended direction? | `hanji-app` and `hanji-holder` use `hanji-system` and `hanji-protocol`, as now. No new dependency | A reading of the files `Cargo.toml` |
| Architecture | What is compatible? | The versions 2 to 5 keep each byte. A viewer of the version 6 beside an older holder pastes as before | `holder`: "A viewer of the version before is told of a terminal in a distribution", "The app attaches to a holder of the version before" |
| Architecture | How far does a partial failure reach? | The name is in no record. A holder that starts anew learns it at the next start of the program | `holder`: "The program of a distribution runs and ends" |
| Architecture | Does a later step put right what the product sent unfinished? | No. The app makes the path before the paste, and nothing after it changes the text | None |

The other levels are not touched: nothing on the screen, no text for a person and nothing on the web changes.

## Which test shows what

A test runs on each system where it can. The computer of GitHub that runs `windows.yml` has no distribution in its step "Test". The step "Import two distributions of WSL" comes later and imports `hanji-first` and `hanji-second`, both of WSL 1, with `hanji-second` as the default one. The last step then runs the tests of `crates/hanji-holder/tests/on_windows/in_a_distribution.rs`, which are ignored elsewhere.

| Scenarios | Test | Where it runs |
| --- | --- | --- |
| `holder`: "The other messages keep their bytes", and the bytes of the new message | `crates/hanji-protocol/tests/protocol/from_holder.rs`, beside the bytes that are held there now, which do not change | Each system |
| `holder`: "The versions as committed" and the others of that requirement | `crates/hanji-protocol/tests/protocol/program_versions.rs`, with the entry of the version 6 | Each system |
| `holder`: "A terminal on macOS" | `crates/hanji-holder/tests/serving/tabs.rs`, with a program that is named `wsl.exe` | macOS |
| `holder`: "Both speak the version 6", the viewer, the program and the holder of the version before, and what the modified requirements say of a version | `crates/hanji-holder/tests/serving/versions_of_the_protocol.rs`, whose present version becomes 6 and whose versions before get 5. The versions 2, 3 and 4 keep the tests of a viewer without a quick terminal, and the version 5 has one of a viewer that gets it. The tab over an encrypted channel is in `crates/hanji-holder/tests/trust/terminals_over_a_channel.rs` | macOS |
| `holder`: "The app attaches to a holder of the version before", "Both speak the version 5" | `crates/hanji-app/tests/joining/newer_holders.rs` | macOS |
| `holder`: "A holder from before the raised version runs" | `newer_holders.rs` too, whose test of a holder of 0.4.0 gets one of 0.5.0 | macOS |
| `windows`: "A named distribution", "No distribution is named", "A word of the command for the distribution", "A user without a default distribution", "A distribution that is chosen by another thing than its name" | Tests in `crates/hanji-system/src/windows/command.rs`, which give the default distribution as a value, as the tests there do now | Windows, step "Test" |
| `holder`: "The program of a distribution runs and ends", "A program in a distribution does what a viewer is told", "A viewer attaches while the program runs", "A viewer of the version before is told of a terminal in a distribution"; `windows`: "A program that Windows holds", "The drawer of a tab in a distribution" | `crates/hanji-holder/tests/on_windows/told_distributions.rs`, with a copy of `cmd.exe` that is named `wsl.exe` in the one folder of the `PATH`, and the words `-d` and `dev`. The user there has no default distribution: that a program of Windows has none beside a default one is in the tests of `command.rs` | Windows, step "Test" |
| `windows`: "Files on drives", "Files of the distribution", "The folder that holds the whole distribution", "Files of other shares" | Tests of the function on text in `crates/hanji-system/tests/system/distributions.rs` and `crates/hanji-app/tests/app/pasting.rs`, and `crates/hanji-app/tests/joining/pastes.rs`, where a played holder names the distribution and reads what the app sends as input | The function on each system, the paste on macOS |
| `windows`: "A text that reads as a path", "Two lines that read as paths", "A holder that names no distribution", "A field over a terminal with a distribution" | `crates/hanji-app/tests/joining/pastes.rs`. On macOS a file is pasted without a distribution as its path in the quotes of macOS, so the last two expect `'C:\work\b.txt'` there | macOS |
| `windows`: "Two files", "A sign that a shell reads", "Signs that stand without quotes", and one paste of a file on a drive and one of the share, from the answer of the window to the program | `crates/hanji-app/tests/on_windows/pastes.rs`, the last one with the copy of `cmd.exe` | Windows, step "Test" |
| `windows`: "Two distributions", "The default distribution changes", "The person enters a distribution from a shell of Windows", "A program of the distribution opens the files" | `in_a_distribution.rs`. The last one makes the two paths with the function that the app uses, and types them after `cat` | Windows, after the import |

`crates/hanji-holder/tests/on_windows/viewer.rs` speaks every version, or one alone where a test names it, as the viewer of `tests/serving` does.

On a PC with Windows 11, a copy of `cmd.exe` with the name `wsl.exe` and the words `-d` and `dev` showed its prompt, ran the `echo` that a pipe gave it, and ended with the status of an `exit`. It did not find the texts of its own messages, so a test reads what the commands print that it types, and no message of `cmd.exe`.

In a pseudo console, on a computer of GitHub, the copy refused the command `title` with "Not enough memory resources are available to process this command". So the tests run a file that tells the title and the state with an `echo` and then waits for a line. On the PC with Windows 11 the copy did both in a pseudo console, and ended with the status of the `exit` that followed the line.

## The order of the build

1. The message, the version and the list in `hanji-protocol`, with the version of the programs in `Cargo.toml` and in each `Cargo.lock`, those of the folders `fuzz` and of `web` included.
2. The function on text in `hanji-system`, and the guide and `report` on it.
3. The name from `command_of` to `Run`, and the message by the version in the holder.
4. The name in the app, and the paste.
5. The tests in a distribution, on the computer of GitHub.

## Limits

- A distribution with another `[automount] root`, a drive that is not mounted, and a distribution that the person typed: as the proposal says.
- A second `wsl.exe` that a program inside starts for another distribution is not known to the holder. The terminal keeps the name of the first.
- A file name with a sign that Windows does not allow, which a file of a distribution can have, comes through the share with another sign in its place. The path inside then names no file. This was not measured.
- Beside a holder of an older version, which on Windows runs on after an update until the person signs out, a file is pasted as Windows writes it.

## Not verified

- No run joins the app, the clipboard of Windows and a real distribution. The tests join the app with the program that plays `wsl.exe`, and the paths with a real distribution.
- The path of the share inside a distribution of WSL 2 rests on the trial. The computer of GitHub runs distributions of WSL 1.

## Domains read

`domains/wsl` of the harness: `README.md`, `files-and-paths.md` and `starting-a-program.md`.

## Scenario review

One run searched the 13 requirements of the two deltas, which held 61 scenarios, by reading alone. Of the four modified requirements of `holder` it searched the sentences and the row that this unit adds. It returned 39 clauses, 17 of them not shown (13 in part), and no behavior.

Ended: 2026-12-29T23:57:58Z

Cut:

- The requirement "The terminal of wsl.exe has the distribution that its words name" (`windows`) was reworded, and the scenario "A distribution that is chosen by another thing than its name" was written, because the first draft gave such a terminal the name of the default distribution.
- Nothing else was cut before the search.

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| "each time that a requirement of this spec has the holder send it a `terminal`", as to the status and the size | The clause itself | "The program of a distribution runs and ends" of `holder` |
| "A terminal whose program does not run has none", as to `not-started` and `starting` | The clause itself | The same scenario, which now begins with a holder that started again |
| "The holder and the app speak the versions 2, 3, 4, 5 and 6 of the protocol", as to the app with 4, 3 and 2 | The clause itself | "The app attaches to a holder of the version before" of the requirement on the version 5, which now names a holder of each |
| "What `terminal` carries" | The clause itself | "A program in a distribution does what a viewer is told" of `holder` |
| "the name of the distribution of WSL in which the program of the terminal runs", as to another default distribution | The clause itself | "The default distribution changes" of `windows` |
| The words of `wsl.exe` up to the command, as to another option with a value and to `--system` after the start of the command | The clause itself | "A named distribution" and "A word of the command for the distribution" of `windows` |
| "by `--distribution-id` or by `--system`", as to one beside a name | The clause itself | "A distribution that is chosen by another thing than its name" of `windows` |
| "also while a program that it started runs in one", as to a `.cmd` file | The clause itself | "A program that Windows holds" of `windows` |
| "the letter case of the share and of the name makes no difference", as to `\\wsl$\` | The clause itself | "Files of the distribution" of `windows` |
| "as the spec `window` says of a paste", as to more than one line | The clause itself | "Two lines that read as paths" of `windows` |
| "into a terminal for which the app was told no distribution", as to a holder of an older version | The clause itself | "A holder that names no distribution" of `windows` |
| "into each place that is no terminal", as to the panel | The clause itself | "A field over a terminal with a distribution" of `windows` |
| "letters, digits and the signs", as to a digit, `/`, `-` and `_` | The clause itself | "Signs that stand without quotes" of `windows` |

Asked:

- none

Dropped:

- "or on a later one", of the version 6: there is no later version to show it with, and the words were taken out.
- "hanji asks no distribution where its drives are …": the sentence was taken out. That a drive is under `/mnt/` is said by the sentence before it, and the proposal names the limit.
- "The holder and the app speak the versions 2, 3, 4, 5 and 6 of the protocol", in the two requirements on the version 4: the scenarios "Both speak the version 6", "A viewer of the version before is told of a terminal in a distribution" and "The app attaches to a holder of the version before" of the requirement on the version 5 show it.
- "as the spec `window` says of a paste", as to the question before several lines, the control characters and the limit: the scenarios of `window` show them, and this unit changes nothing of them.
- "into a terminal for which the app was told no distribution", as to a `wsl.exe` with an identifier or `--system`: such a terminal is told as one of `cmd.exe` is.

Not searched: the scenarios "A program in a distribution does what a viewer is told", "The default distribution changes", "Two lines that read as paths", "Signs that stand without quotes" and "A holder that names no distribution", and the reworded scenarios that the table names.
