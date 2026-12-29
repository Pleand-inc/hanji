# Design

## Context

hanji is three programs. The window program (`swift/hanji`, AppKit) starts `hanji-app` and talks to it over standard input and output: 23 kinds of message go to the window and 24 come back, and a picture is a list of 11 kinds of item. `hanji-app` attaches to `hanji-holder` over a Unix socket. The holder holds each program in a pseudo-terminal.

A reading of `develop` found where the two Rust programs call the system:

- In the holder 49 of 143 files name a Unix interface, and without remote access and the handover 23 files (3,346 lines) call it. In the app 22 of 114 files name one, and 9 files (1,311 lines) call it.
- Each program waits in one `kevent`: the holder in `serving/waiting.rs` on signals, terminals, doors, connections, channels, the disk thread and timers, and the app in `pipe/waiting.rs` on the window, the holder and timers. The holder then asks for each source whether it is ready, in 14 places.
- `hanji-protocol`, `hanji-engine`, `hanji-lisp`, `hanji-configuration`, `hanji-trust` and `hanji-channel` compile for `x86_64-pc-windows-msvc` as they are.
- The holder and the app do not compile for Windows on a Mac while they depend on `aws-lc-sys`, which remote access brings and which needs the C headers of Windows.

A trial on a Windows computer of GitHub, with crates that hold no `unsafe`, showed: a pseudo console whose output is read (`conpty-oxide`), a named pipe whose server reads the process of its client (`interprocess`), a job that ends a process with it (`win32job`), and a window that draws Latin, Hangul and emoji and takes keys and the syllables of the Korean input method (`windows-window`, `windows-canvas`, `windows-text`).

The path of this unit, on Windows:

1. `hanji.exe` opens a window, starts `hanji-app.exe` and reads its messages.
2. `hanji-app.exe` looks for the pipe of the holder of its folder, starts `hanji-holder.exe` when there is none, and attaches.
3. The holder starts the program of the first tab in a pseudo console, inside a job.
4. Output goes from the pseudo console through the engine of the holder to the app, which sends a picture, which the window draws. Keys go the other way.

## Decisions

### The first unit on Windows is the thin path through all three programs

The unit ends with a window that shows a shell and takes keys, and leaves most features of each program for later units.

Reason: what was asked for is hanji on Windows, and a path that runs from end to end shows early whether the parts fit: the messages, the picture, the keys and the waiting. A fault of the seam is found while little is built on it.

Rejected: carrying the holder over whole first, with its 45 requirements that name the system, and the window after it. Nothing could be seen or typed until the second unit ended, and the seam between app and window would be tried last.

Cost: the unit touches three programs and adds two crates.

### The calls of the system are in one crate, `hanji-system`

The crate gives the same types on both systems: an endpoint that does not block, a listener, the wait, the pair that wakes a loop, a pseudo-terminal with its program, the folders of hanji and the user. Inside, a module for Unix and a module for Windows are chosen by the target. `hanji-holder` and `hanji-app` name no system.

Reason: the two programs need the same things twice today: two files for `kevent`, two for the changes of the network, and the pair that wakes a loop in five places. One crate holds each once, and it is the one place where a call of a system is read and tested. The tests of the two programs then use its types and run on both systems.

Rejected: modules chosen by the target inside each of the two crates. The shared things stay twice, and 75 test files of the holder and 21 of the app that name Unix each need a twin. A trait with an implementation for each system: it puts a type parameter through `Holder`, `Programs` and `Line`, and nothing chooses between the two while a program runs.

Cost: the files of the holder and of the app that call the system change on macOS too. The tests of macOS have to pass as before.

### The interface is the one that the loops use today: ask without blocking, wait once

An endpoint gives the bytes that are there and takes the bytes that fit, without waiting. The wait returns when a source is ready or a time has come. The loops of the holder and of the app, and the 14 places that ask a source, stay as they are.

On Unix this is what the code does now, with `kevent`. On Windows each endpoint and each pseudo console has a thread that reads and a thread that writes, with a queue for each. An endpoint is ready when its queue of read bytes holds something, and has room while its queue of bytes to write is under its limit. A thread that put something into a queue wakes the wait through one channel.

Reason: Windows has no call without `unsafe` that tells which of many pipes and consoles is ready. `polling` needs `unsafe` to add a source, and Tokio needs `async`, which the Rust code of hanji does not write. Threads with queues give the same answers to the same questions, so the logic above them is one for both systems.

Rejected: a second loop for Windows that takes events with their bytes. The 14 places and what they decide would exist twice, and the two would drift apart. Changing the loop of macOS to events too: it rewrites the centre of a program that works, for no gain on macOS.

Cost: two threads for each connection and each pseudo console on Windows, with their memory. A queue of read bytes has a limit, and a reader that reaches it waits, which holds the program back as a full pseudo-terminal does on Unix.

### The program of a tab is started by the holder itself, in a pseudo console and a job

On Windows no helper process stands between the holder and the program. The holder starts the command of the terminal in a pseudo console, with the environment of the holder and the variables that hanji adds, and puts it into a job that ends its processes when the holder ends.

Reason: the helper of Unix exists to make a session, take the controlling terminal and `exec`. A pseudo console of Windows starts its program itself. A user of Windows has no login shell whose `PATH` differs from that of their programs, so the `PATH` of the holder is the one that the user finds programs with.

Rejected: programs that outlive the holder. They need a process that only holds the consoles, which is the unit of the upgrade that keeps the tabs. Until then a holder that ends takes its programs with it, where otherwise they would go on with nobody to show them.

Cost: on Windows a crash of the holder ends the programs of the tabs.

### The holder is reached by a named pipe, and the app starts it

The holder makes the name of its pipe from random bytes at each start and writes it to a file of its folder, which only the user, the system and administrators may read. The app reads the name there. The security descriptor of the pipe names the user and the system, and the pipe refuses clients of another computer. One holder for a folder is kept by a file of the folder that the holder holds locked while it runs. The app starts the holder as a process that is no child of its job and that has no console window, and attaches to a holder that runs, of whatever build, when it speaks its protocol.

Reason: a named pipe leaves no file behind after a crash, takes a security descriptor, and tells who connected. The Unix sockets of Windows give no user of the peer in a documented way, and the standard library has them from Rust 1.102 on, while hanji builds with 1.100.1. Every user of a computer can list the names of its pipes and make a pipe of a name that is free. A name that changes with each start and is told in a folder of the user alone leaves no name to take before the holder has it. The lock is in the folder itself, so every spelling of its path meets the same lock. On macOS launchd starts the holder. On Windows the start at sign-in belongs to installing, so until then the app starts it. An app that ended an older holder would end the programs of its tabs, which nobody asked for.

Rejected: a name made from the path of the folder, with the pipe itself as the lock. Another user could listen on that name while no holder runs, and the app would send it what the person types. Asking the pipe for the user of its server: no way to it without `unsafe` was found.

### The window program is a Rust program of its own crate, `hanji-window`

It uses `windows-window` for the window and its messages, `windows-canvas` to paint and `windows-text` for text, in the versions of the trial. It decodes every kind of message and every kind of item, acts on those that this unit needs, and reads past the others.

Reason: the layer that calls the system is a program of its own on macOS too, and these crates are the ones that drew text and took keys without `unsafe` in the trial. An item of a picture carries no length, so a reader that does not know all 11 kinds cannot find the next one. A message carries its length and can be passed over.

Rejected: `winit` with a painter of another crate. Its open faults with Hangul are in the domain of Home on a window on Windows. C# or Swift for this program: the trial showed that Rust reaches what is needed, so no second language comes in.

Cost: the three crates are previews of Microsoft at 0.101.0, and their interfaces may change.

### The numbers of the keys stay, and Windows maps its keys to them

A message of a key holds the number that the key at that place has in the messages of hanji today, and the bits of shift, control and option. `hanji-window` maps the scan code of Windows to that number. Shift, Control and Alt give the three bits. Nothing gives the bit of `cmd` in this unit.

Reason: the numbers are those of the virtual keys of macOS, and the tables of `hanji-app` and `hanji-configuration` and the configuration of a person rest on them. A number names a place on the keyboard, whatever system gave it.

Rejected: the numbers of USB for every program. The window of macOS, the app, the configuration and the build for the web would change, and no person would see a difference. What gives the keys of `cmd` on Windows is decided with those keys, in the unit that brings them.

Cost: names in the code say macOS for a table that Windows uses too, until that unit.

### The default family on Windows is Cascadia Mono, then Consolas

Reason: Cascadia Mono is the font that Windows Terminal ships and uses by default, and Consolas is on every Windows. Menlo and Apple SD Gothic Neo are not on Windows. Hangul comes from the font that Windows falls back to.

### Remote access, the handover, reports and keeping awake are built for Unix alone

Their modules and their dependencies are compiled where the target is Unix. Where the loop of the holder calls them, it calls a form for Windows that does nothing.

Reason: each is a later unit, and remote access brings `aws-lc-sys`, which needs tools on Windows that the thin path does not. Without it the holder and the app can be checked for Windows on a Mac.

Cost: `holder.rs` holds the acts and the channels of remote access as fields, so the cut goes through the centre of the holder.

### The checks for Windows run on a Windows computer of GitHub

A workflow builds, checks with Clippy for the target of Windows, tests, and runs `hanji.exe` once with typed keys and a kept picture.

Reason: no test of hanji ran on Windows before, and code for a system is unchecked until something compiles it for that system. The only workflow of the repository runs on Ubuntu. Standard computers of GitHub are free for a public repository.

Rejected: a computer of a person for each check. None is reachable for a run that a pull request starts.

Cost: a computer of GitHub has no graphics card. The picture shows what is drawn and not how fast.

## Details that this design settles

- The folder of the holder on Windows is under `%LOCALAPPDATA%`, which does not move with a roaming profile: the records name processes and pipes of one computer. The configuration of the user is under `%APPDATA%\hanji`, the place that Windows has for the settings of a user, which Alacritty uses in the same way.
- The app looks for `hanji-holder.exe` beside its own file, and the window program for `hanji-app.exe` beside its own.
- The workflow is started by changes under `crates/`, of `Cargo.toml`, of `Cargo.lock` and of the workflow file.
- The run of `hanji.exe` in the workflow uses a folder and a configuration of its own, with `cmd.exe` as the command of a new tab.

## Details that the review of the scenarios settled

- None of the three programs opens a console window, as none opens a second window on macOS.
- A command is looked for with the endings of `PATHEXT`, and a `.cmd` or `.bat` file is started through `cmd.exe`: Claude Code is installed as such a file by npm. A program that is not found fails the start with its reason, as on macOS.
- The default commands of a tab on Windows are `claude` and `claude --resume {session}` without the settings of the reports. The settings name `hanji-holder report`, which Windows gets with the unit of the reports, and Claude Code would tell a failed hook at every prompt.
- When the program of a terminal ends, the holder closes its pseudo console after the output that is left, which ends what is still attached to it. On Unix the end of the session does the same to the group in the foreground.
- An ended tab is started again with Enter as the spec `tabs` says. Nothing of that is tied to a system.
- The window program and `hanji-app.exe` end together within 1 s, and a missing `hanji-app.exe` is told in the words of macOS, as the spec `window` says.
- A cell is drawn with its colours and its faces, a described family and size are used, a held key repeats, and a syllable that a key finishes goes before that key, each as the specs `window` and `holder` say of macOS.
- A display with a scale other than 100% is out of this unit, and the proposal says so.

## The questions of the design levels

This unit touches the levels code and architecture. The picture that the window of Windows draws is the one that `hanji-app` sends on macOS, so the levels screen, layout, content and catalog decide nothing new here, and the level web is not touched.

| Level | Question | Answer | Where it is checked |
| --- | --- | --- | --- |
| Code | Is the responsibility clear? | `hanji-system` calls the system, the holder and the app decide, `hanji-window` draws and reads keys | `windows`: "The code as it stands", "A shell in the window" |
| Code | Are external values kept apart? | The bytes of a pipe and of a console are read in `hanji-system`, a message of the app is decoded once in `hanji-window`, a key of Windows is mapped once | `windows`: "A message that is not drawn yet", "Keys without a letter" |
| Code | Does success also hold on the combined path? | The workflow starts the three real programs together and types into the window | `windows`: "A run of the workflow", "Typing a command" |
| Architecture | Who owns the data and the rules? | The holder owns the terminals on both systems. `hanji-system` owns how a system is asked, and no rule of hanji | `windows`: "The window is closed and opened again" |
| Architecture | Do the dependencies point in the intended direction? | The holder and the app depend on `hanji-system`, which depends on no crate of hanji. `hanji-window` depends on the form of the messages alone | `windows`: "The code as it stands" |
| Architecture | What is compatible? | The messages between window and app, and between app and holder, are the same on both systems. macOS keeps its files, its socket and its behavior | The tests of macOS, which this unit does not change in what they ask |
| Architecture | How far does a failure reach? | A holder that ends takes its programs with it. A window that ends leaves the holder. A second holder leaves the first | `windows`: "A holder that is ended", "The window is closed and opened again", "A second holder" |
| Architecture | Does a later step put right in silence what the product itself sent unfinished? | No. A message that the window does not act on is read past and nothing is drawn for it, which this spec says by name | `windows`: "A message that is not drawn yet" |

## Risks

- Moving the system calls of macOS into a crate may change a behavior that no test of macOS holds. The move changes where the calls stand and not what they do, and the whole tests of the holder and of the app run on macOS before the merge.
- `windows-window` may give no way to wake its loop from the thread that reads `hanji-app`. The trial did not show one. If there is none, the window asks its queue at each frame.
- `conpty-oxide` is a young crate with few users. Its faults would be met in the holder. The domain of Home names what the other crates for a console leave out.
- The end of a program and its last output come apart on Windows: the output of a pseudo console does not end with its program. The holder takes the state `ended` after the reader of the pseudo console saw its end, so the screen of the terminal holds the last output when the terminal has ended.
- The job of `conpty-oxide` belongs to one pseudo console, so the end of the program of a tab ends everything that it started, also a program that it started in a window of its own with `start`. The requirement on the end says so. It is stricter than Windows Terminal, where such a program goes on. It stays in this unit: the other way is a job of our own for the whole holder, which belongs with the process that keeps the consoles in the unit of the upgrade.
- A viewer can get the end of a program before the screen with its last output, on Windows as on macOS: the spec `holder` sends changes before screens. The requirement on the end first asked for the output before the end at each viewer, which a run on Windows broke in one run of two. The requirement now promises what macOS promises, and the holder is the same on both systems. Rejected: holding the end back on Windows until each viewer took its last screen, which makes the tab count as running for up to a second longer on one system alone.
- The tests that play keys send them to the window that is in front, and the desktop of a run of the workflow also holds the console of the program that runs the workflow. One run, in which these tests ran beside the other tests of their crate, never ended and left no log. The cause was not found. Since then the workflow runs them in steps of their own, one test at a time, and a test looks at the window in front before each key. A key that reaches another window between that look and the key is still possible.
- Nothing asks a running holder of Windows to end by itself. Windows tells a process without a console nothing when the user signs out, and the holder is ended from outside, with its programs. A word that asks it to end over its pipe belongs to the units of installing and of the upgrade, which are the first to end a holder on purpose.
- The threads of Windows cost memory that macOS does not spend. The promises of memory in the specs name macOS, and nothing here measures Windows.

## Not verified

What rests on runs is the workflow on a Windows computer of GitHub: the build, the check, the tests of the crates without system calls, the tests written for Windows, the three programs started together with played keys, and the kept picture, which shows the tab, the shell, the typed command, Korean letters and the notice that text is in Cascadia Mono. No person has looked at hanji on a Windows computer of their own.

| What is not known | What shows it |
| --- | --- |
| How hanji looks and feels on a Windows computer in use: the picture of the workflow is drawn without a graphics card | A look at such a computer |
| The time of a frame on Windows | A Windows computer with a graphics card, in a later unit |
| The memory of the holder and of the window on Windows | A measurement on such a computer |
| Whether threads with queues answer as `kevent` does under the load of use. The tests of the holder pass on Windows, one of them with a program that prints without end for 40 seconds | Use on a Windows computer |
| How hanji looks on a display with a scale other than 100% | A look at such a display |
| Why one run of the workflow never ended, which the risks tell | Not known |
| Four of the five ways of the scenario "A run that fails": the steps of the workflow were read. The way with `unsafe` was run, with each of its four forms in a file of `hanji-system` and of `hanji-window` | A pull request that breaks each |
| What the picture shows beside the tab: the default configuration names fonts of macOS, so the notice of the font is there from the first start, and the notice covers half of the words under the list | The unit of the configuration on Windows |

## Domains read

In Home: `domains/pty` (the files on Windows: creating, reading, writing and size, the end, between two processes, outliving a process, the crates, the defects), `domains/windows-app-windows` (ways to a window, drawing text, keys and Korean input, presenting, memory), and `domains/wsl`. None was written for this unit.

## Scenario review

One run searched the 15 requirements and 36 scenarios of the delta `windows`. It returned 56 clauses, 27 of them not shown (8 with no scenario, 19 in part), and 14 behaviors. The delta holds 18 requirements and 55 scenarios now.

A second run searched the requirement "The end of a program is told on Windows" alone, after the build changed its sentence. It returned 8 clauses, 4 of them not shown (3 with no scenario, 1 in part), and 2 behaviors. The delta holds 18 requirements and 57 scenarios now.

Ended: 2026-12-27T07:49:36Z

Ended: 2026-12-27T12:06:15Z

Cut:

- Split: the requirement "An app reaches the holder over a named pipe of the user" stated two behaviors, who reaches the pipe and how many holders run for a folder. The second is now the requirement "One holder runs for a folder on Windows", with the scenarios "A second holder" and "Two folders" under it.
- Split: the requirement "The window program of Windows draws the picture that hanji-app sends" stated three behaviors. The messages are now the requirement "The window program of Windows speaks the messages of the window program of macOS", and the default font is the requirement "Text without a described font on Windows is in Cascadia Mono". The scenario "A message that is not drawn yet" moved under the first as "A message that is not acted on yet", and "Hangul and Latin" under the second as "No family is described".
- Written: the scenario "A client of another computer", for the alternative of the pipe that refuses such a client.
- Written: the scenario "The rights of the folder", for the clause on the rights of the folder of the holder.
- Written: the scenarios "The first picture", "An item of another kind" and "Cascadia Mono is not installed", for alternatives of the three requirements that the split made.
- Written: the scenario "The three bits", for the bits of shift, control and option, of which the scenarios showed control alone.
- Reworded: the scenario "Output" names the size of the terminal and a command without a path, for the clauses on the size at the start and on the `PATH`.

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| "built from the crates that give `hanji-app` and `hanji-holder` on macOS": no scenario | | The scenario "The crates of the two programs" |
| Console windows open beside the window, and closing that of the holder ends the tab | The spec `window`: the app is the window program and `hanji-app` together, with one window | The requirement "hanji opens one window on Windows" with "A start from the Explorer" |
| The check of `unsafe`: `hanji-system` and the forms other than a block were not named | | "A form of unsafe" names both crates and the four forms |
| "as they are written": no scenario | | "The tests on Windows" compares the count of tests with macOS |
| The size of the terminal: rows were not read back, at the start and after a change | | "The size at the start" and "A new size" read width and height |
| "found by the `PATH`": `cmd.exe` is found without it, and a `.cmd` file was not named | | The requirement "A command is found on Windows as the user finds it" with its three scenarios |
| Input complete and in order: one short line alone | | "A long input" |
| The default command `claude` is not found and no program runs | The proposal: "The program of the tab runs" | "No such program", and the requirement "The start command on Windows is claude without the settings of the reports" |
| "after the last output": the scenario named no order | | "A program that ends" named the order at each viewer. The build showed that this is more than the spec `holder` promises, and the requirement and the scenario were reworded after the review: see the second line `Ended:` |
| A program that the program of the tab left runs on unseen | The spec `holder`: closing a terminal ends its program | The sentence on the closed pseudo console, and "A program that is left in the console" |
| "in whatever way": an end from outside alone | | The sentence names the end from outside without a chance to act, the hardest of the ways, and the scenario shows it |
| "each program that those started": none with a console of its own | | "A holder that is ended" names one started with `start` |
| The name of the pipe made from the folder: no scenario; and a pipe of that name that another user made first | The proposal: "a named pipe that lets in the user alone" | The name is random at each start and told in the folder: "A new name at each start", "A pipe of the old name" |
| A second holder for another spelling of the folder; "without touching the first" named the tab alone | | "A second holder" names both spellings, the records and the attached app |
| "that stands beside it", for the holder and for the app: no scenario | | "The first start" and "The first pictures" put another file of the name on the `PATH` |
| "goes on when the app and the window end": a closed window alone | | "The window is closed and opened again" names an app that is ended from outside too |
| An ended tab shows nothing to start it with | The spec `tabs`: Enter starts an ended tab again | "An ended tab is started again" |
| A holder of an older build is ended by a newer app | The design: the app ends no holder | The sentence of "An app without a holder starts one on Windows", and "A holder of another build" |
| The rights of a folder that `--folder` names | | "A named folder" reads its rights |
| The place of the configuration of the user | The design: `%APPDATA%\hanji` | The sentence of "The files of hanji have their places on Windows", and "The configuration of the user" |
| "each picture that it drew": the first alone | | "The first pictures" names a second one |
| `hanji-app.exe` ends and the window stays with its last picture | The spec `window`: when one of the two ends, the other ends within 1 s | "One of the two ends", "A missing app" |
| Coloured, bold or underlined text is drawn in one colour and one face | The spec `window`: the styles of a cell can be told apart | The sentence on the colours and faces of a cell, and "Colours and faces" |
| A described family that is installed is not used; a described family that is missing; a glyph other than Hangul | The spec `window`: the description names the fonts | The requirement is now "Text on Windows is in the described font, and in Cascadia Mono without one", with "A described family", "A family that is missing" and an emoji in "No family is described" |
| The keys other than those of the scenarios, and a layout that moves a letter | | "Keys without a letter", "Another layout" |
| Enter reaches the program before the syllable that it finished | The spec `holder`: input reaches the program complete and in order | The sentence on the order, and "Enter finishes a syllable" |
| A held key is sent once | The spec `window`: a held key repeats | The sentence on a held key, and "A held key" |
| A narrower window and another height | | "A window of another size" |
| What starts the workflow, and that it runs the check and the tests: no scenario | | "What starts the workflow", and "A run of the workflow" names the check and the tests |
| A broken test of `hanji-engine` on Windows lets the run pass | The proposal: "checks it, tests it" | The sentence names the tests of the crates without system calls, and "A run that fails" names each way to fail |
| Second run. The order of taking the output and giving the state `ended`: no scenario, and no viewer sees it | | The sentence names no order: the output is taken into the screen, which "A program that ends" shows |
| Second run. "closes the pseudo console": no scenario | | The sentence names what a person sees, the end of each program that still runs, which "A program that is left in the console" shows. That the job of the pseudo console ends them is in the risks |
| Second run. The order in which a viewer gets the end and the screen: no scenario | | The sentence is taken out. The risks say that the spec `holder` gives that order, on Windows as on macOS |
| Second run. A program that is left prints without a pause, and the end is told when it pauses or never | The spec `holder`: "for 200 ms at most after the end" | The sentence gives 10 seconds for Windows, and "A program that is left prints without end" |
| Second run. A program that was started with a window of its own ends with the program of the tab | | The risks accept it. The sentence says it, and "A program with a window of its own" shows it |

Asked:

- none

Dropped:

- Second run. "An ended tab is started again as the spec `tabs` says" names neither the folder of the tab nor the other keys. The scenarios "Enter is pressed" and "A letter is pressed" of the spec `tabs` show them.

- A display at 150% is drawn for 100%. The proposal now says under What stays out that a display with a scale other than 100% is a later unit, so the requirement promises nothing for it.

Not searched: the requirements "hanji opens one window on Windows", "A command is found on Windows as the user finds it" and "The start command on Windows is claude without the settings of the reports", and each sentence and scenario that the rows above added or changed.
