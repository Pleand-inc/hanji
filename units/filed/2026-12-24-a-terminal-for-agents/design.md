# Design

## Context

- The team runs its coding agents in a terminal multiplexer inside a terminal emulator. On 2026-12-22, with 11 tabs that each ran one agent in one folder, `footprint` gave 122 MB for the emulator and 53 MB and 27 MB for the two processes of the multiplexer, 202 MB together. `ps` gave 51, 25 and 13 MB for the same processes at the same time, because RSS does not count the surfaces of a window.
- Three other programs were read before this design: a multiplexer with an app of its own, which keeps the screen of a terminal in three processes and is reported at 250 to 285 MB with 17 to 18 terminals; a terminal whose server holds the shells and whose apps are clients; and libghostty-vt, the engine of an emulator, read at commit 8f8705b5. What was read is in the domains below.
- The repository holds no code and no spec before this unit.
- Each number on memory and speed that a spec states is a limit. What was measured on code of this repository is in the parts below, such as the time of an evaluation in `lisp` and the memory of the kept texts in `window`.

## The whole

```
this computer                                        another device
┌──────────────── app ────────────────┐              ┌──── app ────┐
│ window program (Swift): the window, │              │  the same   │
│   keys, Korean input, drawing       │              └──────┬──────┘
│        │ two pipes                  │                     │
│ app program (Rust): the Lisp, the   │                     │
│   layout, the rows it shows         │                     │ Noise channel
└───────┬─────────────────────────────┘                     │ (frames the relay
        │ viewer protocol, Unix socket                      │  cannot read)
┌───────┴──────── holder ─────────────┐   WebSocket   ┌─────┴─────┐
│ tabs, statuses, device list         ├───────────────┤   relay   │
│ one engine a terminal: screen,      │  the same     │ (Worker,  │
│   history, rows changed since N     │  protocol in  │  Durable  │
│ pseudo-terminals and their programs │  the channel  │  Object)  │
└─────────────────────────────────────┘               └───────────┘
```

- The holder is the one process that must not end. It owns each pseudo-terminal, each program and the one copy of each screen and history.
- The app draws and takes input. It holds the Lisp, which describes the look and binds keys to commands, and asks the holder for every change that two viewers must agree on. It is two programs: the window program in Swift calls macOS and decides nothing, and the app program in Rust holds the Lisp and each rule.
- An app on another device speaks the same viewer protocol inside an encrypted channel. The relay passes frames and holds no key that opens a shell.

## Decisions

### hanji is an app with a window of its own

Reason: the multiplexer and the terminal that the team compares it with both moved from a program inside a terminal to an app of their own.

Rejected: a program that runs inside another terminal emulator. It leaves the window, the fonts and the keys to that emulator.

### A holder process without a window owns the shells and the one copy of each screen, and the app attaches to it

Reason: the look is written in a Lisp, so the app can fail, and the agents must live through that. A computer at which nobody has the window open still serves its terminals to another device. What is proven and modelled gathers in one process.

Rejected: one process that starts its programs again when it is started again. The programs end with the window.

Cost: the screen is kept in one place only, or the memory of the program read before this design returns (three copies of a screen, 250 MB and more).

### The terminal engine is written in this repository in Rust, and libghostty-vt is the reference in tests

Reason: what is wanted is an engine in pure Rust that does not end on any input. The two things this design changes, handing several viewers the rows changed since a number and keeping the history as lines, cannot be changed in a borrowed engine.

Rejected: libghostty-vt or `alacritty_terminal` as the engine. The first needs Zig and a C border and releases without safety checks; neither hands out changed rows to several readers.

Cost: every claim against the reference is limited to what the build measures, as the spec `engine` states them. No claim is made on the speed of large plain ASCII beyond the factor in that spec, or on the whole range of terminal features.

### No code of hanji holds `unsafe`, and the part that calls macOS is written in Swift

The checks of Home refuse `unsafe` in every Rust crate and every unsafe construct in Swift, and hanji keeps to them without an exception. The window, the keys, the input method and the drawing are a program in Swift, `hanji`, and the Secure Enclave is reached by a second small one, `hanji-enclave`. Every other program is Rust. A Swift program and a Rust program speak through pipes and are never linked into one.

Reason: Rust reaches AppKit and the enclave only through calls that are marked `unsafe`, and Swift reaches them without. Trials of 2026-12-22 passed the Swift check of Home with a window that takes Korean input and draws text, with that window joined to a Rust program by pipes, and with the five functions of the enclave. Linking the two languages puts `unsafe` at their border.

Rejected: one Rust crate for the window in which the check allows `unsafe`, which keeps one program and one language and opens an exception in the check that every repository of Home could then use. `winit` with `wgpu`, whose lines with `unsafe` are in the dependency, where no check of Home reads them.

Cost: Swift as a second language, two more programs in the bundle, and text drawn with Core Text in place of Metal, which the check refuses in Swift. Painting every cell of a grid of 200 by 60 took 6.1 to 6.3 ms in the trial, against the 8 ms that the spec `window` gives the whole way from a change to its frame. A change of a terminal is told to VoiceOver with the notice that the layout changed, because the notices of a changed value, of the focus and of the selection go through a call that the check of Swift counts as unsafe. The parts `window`, `remote` and `engine` give the trials and what was not tried.

### Tabs without a grouping above them, and a list of the agents at the left

Reason: the present use is one group of 11 tabs, each one agent.

### A tab is one agent terminal with a shell drawer

Reason: a command that asks for input has to work, which a single line for commands does not give, and the shell belongs to the folder of its tab.

Rejected: a line for one command, which runs no program that asks for input. Free splits of the screen, which the present use does not need: each of the 11 tabs holds one pane.

Cost: the memory of a second terminal for each tab whose drawer was opened. Not measured.

### Every new tab opens in a set folder and runs a set command, and the tabs of the last time return

Reason: all 11 present tabs run the same agent in the same folder, and a tab is an agent.

Rejected: starting the agent only when the app starts. Choosing from a list at each new tab.

### The look and the behaviour are written in a Lisp, and the state and its rules in Rust

Reason: the Lisp is there for its freedom, and the proofs and the models cover Rust alone. So the Lisp reaches the state only through operations that the rules accept or refuse.

Rejected: a Lisp for settings alone. A Lisp syntax without an interpreter.

### The relay is hanji's own, on Cloudflare, and the encryption is composed in this repository

Reason: not recorded.

Rejected: iroh with a relay server on AWS. It was the option whose protocol others already analysed.

Cost: a fault in the composition gives a stranger a shell. The spec `remote` uses handshakes and primitives that were analysed and audited where such exist, and the part below names what stays unverified.

### A device key and an approval open a shell, and a sign-in only tells whose computer it is

Reason: a stolen password or a broken server then opens no shell, and the devices of one person work before the sign-in service exists.

Rejected: the sign-in as the key.

### Remote access is offered as it is built, off on every computer until its person turns it on, before anybody outside has read its cryptography

Reason: 다른 기기에서 열기 is off on every computer, so a fault in the composition reaches only a computer whose person turned it on. Until the sign-in exists, an operator writes the groups that the relay admits, so an organisation group is used only where the team entered one. Whether an outside review is ordered, and of which parts, is then decided after the team has used it.

Rejected: a personal group at once and an organisation group after an outside review, which keeps a fault from the devices of other people and puts the cost and the weeks of a review before the first organisation. No remote access before an outside review, which exposes nothing: the home laptop is reached through Tailscale SSH today, and the wait would take away nothing that is done now.

Cost: nobody outside has read the composition, and a fault in it gives a stranger a shell on each computer where 다른 기기에서 열기 is on, those of an organisation group among them. The cost of an outside review of this design was not looked up; that of the crate `snow` alone took four engineer-weeks (`noise-protocol/rust-crates.md`).

### The web of hanji, where one is needed, is in the web of salesmaker, and hanji is a repository of its own

Reason: not recorded.

### The name of the repository, the app, the command and the configuration folder is `hanji`

Reason: not recorded. On 2026-12-22 no command of that name was on the PATH, in Homebrew or on crates.io, and the organisation held no repository of that name. A folder of worktrees of an older project of the same name stands beside the checkout and was left as it is.

Rejected: `agent-terminal`, `momo`.

Cost: the repository starts private; a private repository can be made public and not the reverse.

### Everything in this repository is one unit

Reason: not recorded.

Cost: one branch and one pull request, so nothing reaches `develop` before all of it is built and checked. The unit is built spec by spec in the order under The order of the build.

### The memory to stay under is that of the emulator and the multiplexer together, measured with `footprint`

Reason: hanji takes the place of both, and RSS leaves out the surfaces of a window (`macos-app-windows/memory.md`), so a comparison by RSS favours whichever program has a window.

### The Lisp runs in the app only

Reason: what two viewers must agree on is decided by the rules of the holder. A holder without an interpreter has one reason fewer to be replaced, and a failing configuration cannot reach the programs.

Rejected: a Lisp in the holder, so that a configuration applies to every viewer.

Cost: each device has its own configuration.

### A new version of the holder takes over inside the same process

Reason: the engine is in the holder, so the engine is upgraded only if the holder is. A process that receives the pseudo-terminals from another is not the parent of the programs and learns no exit status (`pty/outliving-a-process.md`).

Rejected: a small process that only holds pseudo-terminals under a server that restarts. It keeps a copy of the output in a second process. Passing the descriptors to a new process, for the reason above.

Cost: no way back once the new version runs. The new version reads the whole state in a trial process first, and the old one goes on when the trial fails.

### A terminal has one size

Reason: one screen is kept, and a screen has one size. The spec `holder` says which viewer sets it.

### A person who lost every other device approves a new one at the computer that holds the shells

Reason: that computer is what the keys protect, and a person in front of it already has its shells. No code or server can then let a stranger in.

Rejected: a recovery code. It is a second key that opens a shell and lies outside a device.

### Until the sign-in exists, an operator writes the groups that the relay admits

Reason: the sign-in service is not built. The relay needs to know which groups may use it, and nothing else.

Cost: a person outside the list cannot use the relay. Whose device it is and which organisation it belongs to is then told by the devices alone.

### After a restart of the computer an agent starts when its tab is first shown

Reason: 11 agents that start at once are the cost that the default avoids. A value of the configuration makes all start at once.

### A build is signed with a certificate of the team's own

Reason: it needs no account and can be undone. A Developer ID with notarisation can follow, and macOS then asks for the permissions once more.

## Architecture level

| Question | Decision | Where it is checked |
| --- | --- | --- |
| Who owns each piece of data and each rule? | The holder owns the terminals, the tabs, the statuses and the list of the devices. The app owns the look and the keys. The device owns its key | `holder`: a viewer that differs gets the present screen. `lisp`: an operation that the rules refuse returns a refusal |
| Do dependencies point in the intended direction? | `engine` depends on nothing of the repository. The holder depends on `engine`. The app depends on the protocol, on the rows of `engine`, on `lisp`, and for other computers on `trust`, on `channel` and on those parts of the holder's code that reach the relay, the enclave, the keys of the computer and the second socket. No reason was recorded for taking those parts from the crate of the holder and not from one of their own. The app uses nothing of the code that keeps terminals, tabs and records. The relay shares only the cases of the frame format | A build of `engine` alone; the lint that reads each crate's dependencies |
| What is compatible and what changed? | The viewer protocol and the written state of a handover carry a version. A viewer or a state of another version is refused with a named result | `holder`: a viewer of another version; a handover to a version that cannot read the state |
| How far does a partial failure reach? | A failing terminal, viewer or evaluation ends by itself. When one of the two programs of the app ends, the other ends, and the holder keeps the terminals. A failed handover leaves the old version running. A cut channel is opened again without a new pairing | `holder`, `lisp`, `remote`: one scenario for each |

## The order of the build

1. `engine`, with the comparison against the reference and the recordings.
2. `holder`, with a viewer for tests that draws nothing.
3. `lisp`, with the default configuration as its first program.
4. `tabs`, whose rules live in the holder.
5. `window`.
6. `remote`, the relay last.

The rule and the skill of the Lisp are written in Home before the first Lisp. The check of `code-checks` that refuses the line `#[global_allocator]` is corrected before the unit is filed.

Some of the code rests on what only a run can show. Three of these trials were run: functions under cargo-anneal on a Linux runner (`.github/workflows/proofs.yml`); a handover by `execve` with descriptors waiting, in the tests of the holder and outside of launchd; and a signature of P-256 verified in `workerd` on a Mac, in the tests of the relay. The others were not run, and the code was written without them. Each is named in its part: `execve` inside a launchd job; a key of the Secure Enclave signing from a launchd job behind a locked screen; a signature of P-256 verified in a deployed Worker; twenty tasks of configuration written by a model in the chosen subset of Scheme; the session hook of Claude Code in an interactive session; a laptop on its power adapter with a closed lid while `caffeinate -s` runs, which the spec `remote` says sleeps; what macOS does when a program in a terminal asks for a permission for which the bundle gives no reason.

## Risks

- The unit is large: six specs. A fault found late in one spec can reach the others through the viewer protocol. The order of the build puts the protocol second.
- The limits on the time of a frame and of a key, on the memory of the app and the holder, and on the time of a handover of 2 GiB are not measured. When a measurement misses a limit of a spec, the limit goes back to a team member with the numbers.
- The cryptography of `remote` is a composition that nobody outside read.
- Korean input is confirmed only by a person at the keyboard. It goes through a text view of the system, an arrangement into which no person had typed when this was written.
- Drawing without Metal leaves little of the 8 ms and of the 70 MB of the spec `window`: 6.1 to 6.3 ms for the painting alone, and 61 to 62 MB for a window that only draws. Both numbers are from trials, and neither was measured with the two programs of hanji.
- Two ways that need no `unsafe` are in the code and were not seen to work: a hidden window lets go of its surfaces when the view that draws is taken out of it, and a program without a window asks the question of the enclave.
- A new version of the holder that ends or hangs after it was started in the process of the old one loses the programs. The trial before the handover shows only that it reads the state. The tabs then come back from the records, as after the holder ended.
- A program of the user that puts older files of the record of a group or of the list back brings back what a removal took away, until the relay gives the removal again. Such a program has the shells of that computer already. A count in the keychain would close it and waits for a trial of what the keychain does with a certificate of our own.
- The review of the scenarios settled 251 behaviours that nothing written answered. Each is a sentence of a delta with a scenario, and a wrong one is found only when the product is used.
- Values of escape sequences, of xterm, of kitty and of Unicode that a delta holds were in part written from memory. The parts name them under How it is checked, with their sources. Those of `engine`, `holder` and `lisp` were compared with their sources, for `engine` and `lisp` after the code was written, and none had to change. Of those of `tabs` and `window`, some wait for a run with the real Claude Code or for a person at the keyboard.

## How the parts are read

After the section Domains this design has one part for each spec, in the order of the build. A part holds the decisions of its spec, how each is checked, its crates and the domain files that it rests on. In a part, "the frame" names what the sections The whole and Decisions above set for every spec.

## Domains

Written for this unit, in Home, before this design: `terminal-emulation`, `libghostty-vt`, `pty`, `macos-app-windows`, `cargo-fuzz`, `lisp`, `noise-protocol`, and in `cloudflare` the files `durable-objects.md` and `durable-objects-declaring.md`.

Read, and already in Home: `rust`, `quint`, `cargo-anneal`, `language-implementation`, `configuration-languages`, `end-to-end-encryption`, `secure-enclave`, `macos-keychain`, `passkeys`, `one-time-codes`, `launchd-agents`, `claude-code`.

Each part below lists the files its decisions rest on.

## The part `engine`

Domain files are named by their path under `domains/` of Home. "The reference" is libghostty-vt 1.1.0. "Its source" is the checkout of commit `8f8705b5` in `research-libghostty/ghostty`, and a line of it that is named here was read for this part. This part was written before anything of it was built or run, apart from the sentences that say what the build, a test or a comparison showed.

### Decisions

#### The history holds lines as text with runs of looks, and the screen is a grid

A line of the history is its UTF-8 text and its width in cells. Control characters in that text, which no output leaves there, mark where a look or a link begins, an empty cell, and a character whose cells or code points the text alone does not give. Lines lie one after the other in blocks of 64 KiB, and an index holds the place of each. A block is given back when its last line went. A screen is a grid of cells of 8 bytes: the first code point, the number of the look, the kind of the cell, and a mark for further code points, which lie in a table of the screen.

Reason: the reference keeps the history as pages of cells, unpacks every page at a change of the columns (`libghostty-vt/design.md`), and has the page at the root of its three largest causes of faults (`libghostty-vt/defects-and-safety.md`). Text that is not divided into rows does not change with the columns.

Rejected: a grid with compression, as the reference has. It saves memory only when the caller asks for it, and a read unpacks a page.

Rejected: one `String` a line. It costs a request for memory and a header for each of 10,000 lines.

Cost: reading rows wraps text again on each read. That the result is smaller and fast enough is a conclusion, and the two requirements on memory and speed decide it.

#### The rows of the history are numbered at the present columns

A change of the columns counts the rows of each line again and rewrites none. For a line without wide characters the count is a division of its width. The numbering has a number of its own, so that a reader with an old one is told.

Reason: a scroll bar needs the number of all wrapped rows (`terminal-emulation/lines.md`), and the spec `holder` reads the history by rows and answers `history-changed`.

The rows of the main screen go on with these numbers, so that a viewer can keep a selection on its text while the screen scrolls, as the spec `window` asks. Each read gives the numbering and the number of the first row, which the holder passes on. The rows of the alternate screen have no numbers, because they never reach the history, and a number for them would name a row of the main screen.

Rejected: numbering lines. It needs no count, and the scroll bar then jumps at each long line.

Cost: rows that come back to the screen begin another numbering, so a view into the history starts anew when the drawer closes.

#### Rows come back from the history when the last row is in use

Reason: the drawer takes rows from the agent terminal and gives them back many times a day. Without rows that come back, each closing would leave empty rows under the text. The reference takes rows back when the cursor is in the last row (its source, `PageList.zig`, line 3189). Claude Code on the main screen can have the cursor in an input box with rows under it, so the text in the last row counts too.

Rejected: an append-only history, which the reference offers as an option (`GHOSTTY_TERMINAL_OPT_RESIZE_PULL_SCROLLBACK`). It is simpler to prove and gives the empty rows above.

#### The main screen follows the size while the alternate screen is in use

A change of the size then changes the main screen and its history as it does while the main screen is in use, and the cursor that was left there stays at its character.

Reason: the lines of the main screen would else be cut at the new width, and the rest of their text would be gone when the program leaves the alternate screen.

Rejected: cutting the rows of the main screen at the new size, for that loss.

Cost: each change of the size during a full-screen program wraps the main screen too, which nobody sees until the program leaves.

#### A row goes on only while its continuation stands after it

A row that ends softly ends hard as soon as a program erases, replaces or moves away what it goes on into, by whichever sequence. There is one exception: a character that is written again right after the wrap keeps the line.

Reason: two texts that do not belong together would else be joined into one line at another width. The exception is there for zsh, which writes the first character after the wrap again (from memory). Each long command would else be cut into lines.

Rejected: the behaviour of the reference, which can join the row with what stands after it.

Cost: one row in the table of allowed differences.

#### A row has the number of its last change, and a row that scrolled counts as changed

The number rises at the start of each call that can change something, which each call with at least one byte is, and once more when a held picture begins. A read compares two numbers a row. It gives the rows with the cursor, its look, the modes of the input and the keyboard flags. The title, the directory, the statuses, the replies, the bell and the copied text have calls of their own, because the last three are handed out once, and the read of one caller would take them from another.

Reason: the record of changes of the reference is taken by one reader, and two readers take changes from each other (`libghostty-vt/calling.md`). Several viewers read at their own pace in hanji.

Rejected: a lasting name for each row, so that a scroll sends one new row and an order. It saves the rows of a screen at each scroll and needs a second kind of message in the protocol. The holder already sends no more than two screens ahead of a slow viewer. It can be added when a measurement over the relay asks for it.

#### A held picture is a copy of the rows that change

At `CSI ? 2026 h` the engine notes the number, the cursor and the end of the history. Before a row is changed for the first time in a hold, its old content is put aside, and a read takes it from there.

Reason: a renderer that only looks whether the mode is set loses a picture that ended between two of its looks (`terminal-emulation/modes-and-replies.md`). With several viewers there is no one moment at which the caller could copy the screen for all of them.

Rejected: a call that stops at the beginning of a hold and lets the caller read, as the reference does with a callback. A viewer that is still behind at that moment gets a torn picture.

Cost: at most one more screen of memory during a hold. The engine has no clock, so the holder ends a hold that lasts, after 1 second by its spec.

#### Joining into clusters is on from the start

Reason: the Ghostty app, which the team uses now, turns mode 2027 on by default (its source, `Config.zig`, line 515, and `Termio.zig`, line 262), while the library has it off. A syllable in letters is right in both settings, and emoji are right only with it on (`terminal-emulation/width.md`).

Rejected: off until a program asks, which gives the farmer 4 cells. No option, as in kitty: a program that counts by code point then has no way out.

Cost: a shell that counts with `wcwidth` draws a line with joined emoji in the wrong column. It was reported for fish.

#### Ambiguous characters are narrow, and the tables are those of Unicode 18.0

Reason: UAX #11 asks for narrow without a context (`terminal-emulation/width.md`). The reference carries the files of Unicode 18.0.0 (the head of `GraphemeBreakTest.txt` among its dependencies), and two engines with other tables differ on new emoji.

Rejected: wide for a Korean user. Box drawing would break in every program that draws a frame.

#### An erasure to the right spares a full row

Reason: GNU grep sends `CSI K` after colored text, and dropping the pending wrap there loses a character (`terminal-emulation/lines.md`). The reference erases the last cell and drops the wrap (its source, `Terminal.zig`, lines 4437 to 4477).

Rejected: the behaviour of xterm and of the reference, for that loss.

Cost: one row in the table of allowed differences.

#### A string counts only when it was ended

Reason: a status or a title that was cut off by a dead program would else be taken as whole. A cut-off string is the usual start of an injection, and terminals that treat errors in ways of their own are what makes one possible (`terminal-emulation/parser.md`).

Rejected: acting at each `ESC`, as the state machine of vt100.net and the reference do. It needs no state for the `ESC` inside a string, and takes half a title.

#### C1 controls of eight bits do not exist

Reason: they collide with UTF-8, are no longer used, and the advice to authors of terminals is not to implement them (`terminal-emulation/parser.md`).

#### The set of sequences is that of Claude Code, Codex CLI, zsh and vim, and the rest is ignored

The names of what Claude Code 2.1.354 probes were read in the text of its program file: XTVERSION, `CSI ? u`, DECRQM for 2026 and 1016, OSC 7501 and the graphics query. The queries of Codex are in `terminal-emulation/agents.md`. What vim and zsh need comes from the terminfo of `xterm-256color`, which the spec `holder` names to them, and is checked by the recordings.

Left out, each with what is lost:

| Left out | What is lost |
| --- | --- |
| Left and right margins (mode 69) | tmux redraws more. Each operation on rows and cells would have a second branch (its source, `Terminal.zig`, lines 3647 and 4064) |
| Setting colors (OSC 4, 10, 11, 12, 104 and on) | A program cannot change the palette, which belongs to the configuration |
| Level 1 of `modifyOtherKeys`, which counts as level 0 | A program that asks for level 1 gets keys in their old form. The spec `window` encodes keys for level 2 alone |
| Mouse forms 9, 1001, 1005, 1015 and 1016 | Programs older than the SGR form see no position past 223 |
| XTGETTCAP, DA3, DECRQCRA, title reports, the answer to an OSC 52 query | Nothing in the four programs. Each hands out text or a name from a query (`terminal-emulation/defects.md`) |
| `CSI 22 J`, and saving the screen at `CSI 2 J` | `Ctrl+L` in the drawer drops the screen. The reference saves it at a marked prompt only |
| OSC 9;4, 9, 99, 777 and 7577 | Progress and notifications, which the frame leaves out, and resuming by a report, which neither agent sends |

#### Where nothing else decides, a sequence does what xterm documents

The cursor therefore stays where it is after `CSI ? 47 l` and `CSI ? 1047 l`, brought onto the screen. The margins, the look, the character sets, the tab stops and the modes belong to the terminal and not to one of its two screens.

Reason: not recorded.

Rejected: for the cursor, going back to its place on the main screen, which `CSI ? 1049 l` alone does.

Cost: the document of xterm does not say what belongs to a screen (see Values that were written from memory). Margins that a killed program left stay for the shell until the size changes or a reset comes.

#### No reply is made from a query

The reply is chosen by an `enum` that holds numbers and no text, so that a reply with text from the output cannot be written in the types.

Reason: replies that echo were the cause of at least nine reports in seven terminals (`terminal-emulation/defects.md`). An error reply to DECRQSS that held the request came back in four of them.

#### The marks of a shell are honoured and not needed

Four behaviours use the marks of `OSC 133`. zsh sends none without a setup, and no spec of the unit gives it one, so each requirement says what holds without them:

| Behaviour | Without the marks |
| --- | --- |
| A prompt begins a line of its own | It goes on where the output ended |
| A prompt is cleared before the lines are wrapped | It is wrapped again, and may stand twice after the shell drew it anew (`terminal-emulation/lines.md`) |
| The input modes, the alternate screen, a hidden cursor and a held picture of a command end with it | They stay until a program or a reset changes them, or the shell ends |
| `idle`, `working` and `blocked` of a command end at the next prompt | They stay until a report or a reset takes them away, or the shell ends |

Reason: a user whose shell sends the marks gets the better behaviour without a setting.

Rejected: installing the marks into the shell. It changes how the shell of the user starts, and a terminal has to work with a shell that has none.

Cost: after an agent was killed in a drawer without marks, keys can arrive as fragments in the shell (`terminal-emulation/agents.md`) until the user runs `reset` or closes the drawer.

#### What only a running program holds ends with the command that set it

What was in force at `OSC 133 ; C` is known, so a shell that uses the keyboard protocol itself keeps its own flags. The input modes and whether the cursor is shown become what they were then, an alternate screen that was entered since is left, and a held picture ends.

Reason: after an agent was killed in the drawer, the shell would else stand on the alternate screen without a cursor and get each key in a form that it does not read.

Rejected: setting all modes back at each prompt, which breaks such a shell. Setting back the input modes alone, which leaves the shell on the alternate screen.

#### The caller says that the program ended

The engine sees bytes and no process. The holder tells it, after the last output was given. The engine then drops the records that are `idle`, `working` or `blocked`, and puts back everything that only a running program holds: the input modes and the keyboard flags of both screens, the alternate screen, a hidden cursor and a held picture. The text of the main screen and the history stay.

Reason: a status such as `working` is false without a program, and the program can no longer take its modes back. `done` and `error` are results, and the spec `tabs` shows them after the end. A held picture that went on would keep the last lines of the program, such as an error, out of every read.

Rejected: leaving the screen in use and the cursor as they are, so that the last picture of a full-screen program that failed stays. No program is left that could leave the alternate screen or show the cursor again.

Cost: that last picture is gone, and the main screen stands in its place.

#### The caller gets every status record, with two counts

Reason: which record a row shows is a rule of the spec `tabs`, and it needs the main record and the one that was reported last. It also tells a `done` that follows a `done` from one that follows `working`. The holder reads the engine after up to 64 KiB of output, so a `working` and a `done` that arrive together would look like a repeated `done`. The count at which a record got its present state shows the difference.

Rejected: one status a terminal, chosen by the engine. It would put a rule of the tabs into the engine. A list of all reports since the last read: it grows with the output, or loses reports at a limit.

#### A status report with a sign that is not allowed is dropped whole

This holds for the values of `id`, `msg` and `title`.

Reason: the report then never lands on another record than the one that it names.

Rejected: leaving out the faulty value alone. A report with a faulty `id` would change the main record.

Cost: a status is not shown when one sign of its message is wrong.

#### Every limit is a number, and these are the grounds of the numbers

| Limit | Number | Ground |
| --- | --- | --- |
| Parameters | 24 | That of the reference. Kakoune sends 17 (`terminal-emulation/parser.md`) |
| OSC | 4,096 bytes | What the status protocol asks for (`terminal-emulation/agents.md`) |
| OSC 52 | 1,400,000 bytes | The base64 of the 1,000,000 bytes of the text takes 1,333,336. The reference has 8 MiB |
| Text of an OSC 52 | 1,000,000 bytes | It fits a message to a viewer, which has at most 1,048,576 bytes. Rejected: the length of the OSC as the one limit, which leaves 1,049,991 bytes for the text, a number that no sentence names |
| Title | 1,024 bytes | That of the reference, and of a name in the spec `tabs` |
| Link | 2,083 and 250 bytes | Those of VTE and iTerm2 (`terminal-emulation/osc.md`) |
| Code points of a character | 16 | Reading: the longest emoji that Unicode recommends has 10. 64, as in the reference, lets a hostile screen of 200 by 50 take four times the memory |
| Status records | 64 | The least that the protocol allows |
| Lines of the history | 10,000 | What Codex writes again at most after a change of the width (`terminal-emulation/agents.md`) |
| Bytes of the history | 4 MiB | A tab and its drawer, 11 times, stay under 92 MiB in the worst case, and the goal of the frame is under 202 MB for all. The usual line is expected at 100 to 200 bytes, which gives 1 to 2 MB. It was not measured |
| Columns and rows | 2 to 1,000 and 1 to 500 | One column is where `alacritty_terminal` panicked or did not return, and 65,535 where the row count of the reference overflowed (`terminal-emulation/defects.md`) |

#### The oldest links lose their address, and the oldest lines give way to new looks

A link has a number that only rises, and the table holds the last 4,096. A look has a place in one table of the terminal. When the table is full, the engine marks what the screens and the history use and frees the rest.

Reason: counting the users of a look or a link in each cell is where the reference had its largest group of faults, stale references (`libghostty-vt/defects-and-safety.md`). A link that is old is rarely pressed. A look on the screen is always seen, so it cannot expire by age.

Rejected: counts of use, for those faults.

Cost: when the screens alone use every look, a letter in a further look that replaces another one costs a pass over both screens. The pass is bounded by their size, and the two screens of a terminal of 200 by 50 have fewer cells than the table has looks.

#### The state is written with a version, and a refusal costs the screen and not the program

Reason: a new version of the holder takes over while the programs run, and the engine is in the holder. When the engine gives `state-not-read` in the trial of the new version, the spec `holder` lets the old version go on, and when it gives it after the handover, the terminal begins with an empty screen.

The written state has a ceiling for each size, so that the state of a handover is bounded by the sum of its terminals: 16 MiB up to 200 columns and 50 rows, which is the ceiling of the memory, and 192 MiB for a larger terminal, up to 1,000 by 500. The second is reckoned and not measured. Two screens and the rows that a hold puts aside are at most 1,500,000 cells. A cell of 8 bytes with 15 further code points of 4 bytes and up to 16 bytes for their place and a link takes 84, which makes 126 MB, and the history, the looks, the links and the open strings add less than 10 MB. The rest is margin. The measurement of the written state below checks it. The limit on the time of a handover is in the spec `holder`.

A state that holds or reserves more than output can make an engine hold is refused at the read and not trimmed. This holds for the places of the lines of the history, of which an engine reserves at most 10,512, for the bytes of one line, for the title and the message of a status, and for the copied text. Reason: no engine wrote such a state, and the limits of the history are then kept by what is read.

Rejected: to reserve fewer places than the state names and take the state.

The read checks each limit and each rule that the two scenarios of a refusal name, with one row of a test for each, and leaves unchecked what the requirement lists, such as that a waiting reply is one that the engine sends and that the cells of a character agree with its width. A state that differs in one of those alone is read. Reason: no limit of the engine rests on them, which a test shows for each by output after the read, and a check of the form of every reply or of every width would be a second writer of them in the reader. Cost: the list rests on a reading of the reader and on 60,000 random runs of output that made none of them, and is no proof that nothing else is unchecked; two such differences in one state were not tried.

Cost: each change of the form keeps the reader of every earlier one, with a stored state of each form as its test. A new version of the tables of Unicode is a change of the form too, because the history holds text without the cells of each character, and other widths would give other rows. The count of places that an engine reserves at once, 512, is part of the form as well, so lowering it is a change of the form.

#### Every request for memory goes through the calls that can fail

Growth uses `try_reserve` and `try_reserve_exact`, and a failure is a variant of the `enum` of the module. While bytes are taken, the oldest lines of the history make room, and what still lacks memory is dropped and told to the caller. Each other call, which is a read, the writing of the state and the reading of one, gives `no-memory` and leaves the engine as it was.

Reason: a plain `push` ends the process when memory runs out, and with it every agent. The reference panics there in two operations (`libghostty-vt/calling.md`).

Rejected: `state-not-read` for a sound state that found no memory. The caller could not tell it from a damaged one.

Cost: output that comes during a want of memory can lose lines of the history, a look, a string or a held picture.

#### The rules that are proven are a crate of their own

`hanji-engine-rules` holds functions over numbers and enums without fields. `hanji-engine` calls them.

Reason: cargo-anneal takes a crate without required dependencies, its settled profile admits scalars and enums without fields and calls inside the crate alone, and the wider profile that knows slices and `Vec` is experimental (`cargo-anneal/rust-it-reads.md`, `cargo-anneal/what-a-proof-shows.md`).

Rejected: proving the whole parser over a slice of bytes. It would rest on that experimental profile, whose reading of lists two sources give differently.

Cost: a proof covers one step, and that the loop calls the step for every byte is shown by tests and fuzzing alone.

#### Settled while the scenarios were reviewed

- A change of the size makes the whole screen the region that scrolls again. Reason: a program sets its margins again when it draws for the new size, and the reference does the same (its source, `Terminal.zig`, function `resize`).
- An empty cell belongs to its line when it has a background or stands before the cursor or under it, so the cursor keeps its cell at a change of the columns. Reason: a cell is treated as a character is, and the row is as before when the width comes back. It costs an empty coloured row at half the width until the program draws again.
- When a marked prompt is cleared, the cursor keeps its row and its column, or takes the last column. Reason: shells take the text and the cursor to be where they were (`terminal-emulation/lines.md`).
- A mark of `OSC 133` counts also with further parts after its letter. Reason: `redraw=0` is such a part already, and four behaviours hang on the mark.
- A line that leaves a region above a fixed box raises the numbers of the rows of the box by one, in the same numbering, and they count as changed. Reason: another numbering at each line would move a view into the history. A selection on the box ends by it.
- A read of the history ends with the history. Reason: no caller then gets a row twice.
- During a held picture a read gives the present modes, apart from the look of the cursor. Reason: input goes to the program as it is now.
- The keyboard stack of the alternate screen is empty each time that screen is entered. Reason: the screen itself is empty then, and the flags of a program that did not take them off would hold for the next one. The reference keeps them.
- A full reset leaves what the caller set, such as the colours, and what waits for the caller: replies, a bell and a copied text. Reason: the palette belongs to the configuration, and a program that asked before the reset still gets its answer.
- A soft reset leaves the place of the cursor, the keyboard stacks and every mode that its requirement does not name. Reason: the reference leaves them (its source, `Terminal.zig`, line 6065).
- The count of a status record rises on after a reset. Reason: it is there to tell a new `done` from an old one.
- A helper record that stays when the record above it goes keeps the app that it had. Reason: the error keeps the name of its agent.
- Two links without an `id` are two links, also with one address. Reason: the same address and the same `id` are what makes one link (`terminal-emulation/osc.md`).
- A character that gets narrower empties its second cell, and the cursor goes to the cell behind it. While the joining is off, a selector changes no width. Reason: a program that counts 1 cell expects the next character there, and one that counts by code point gives a selector no width.
- A mark joins only the character that ends in the cell left of the cursor, and is dropped without one. Reason: it does less than a search of the row, and the reference does the same.
- A code point that Unicode lists as ignorable by default and that joins nothing is dropped, other than U+00AD and the Hangul fillers U+115F, U+3164 and U+FFA0. Reason: a character of no width that takes a cell moves all that follows, and Korean text uses the fillers as blanks.
- `OSC 52` with empty data has no effect. Reason: what the person had copied is not lost.
- Control characters in the data of an `OSC 52`, U+0080 to U+009F among them as in a title, are taken out before the data are decoded. Reason: the parser of Williams ignores C0 controls inside an OSC string (`terminal-emulation/parser.md`), and a program that wraps its base64 at a line length sends line ends inside the data, whose copy would else be lost without a word. Rejected: to take such data as not base64.
- The limit on the replies that wait, the one bell and the last copied text hold for what came between two reads of the caller. Reason: the limit has to hold, so how the bytes are cut decides these three.
- The memory of a terminal larger than 200 by 50 has the ceiling of its written state, 201,326,592 bytes. Reason: a terminal of 200 by 50 has one number for both. It is reckoned and not measured.
- The histories are not compared with the reference. Reason: the claim is on the screen, and the history has requirements, a model and tests of its own.

### How it is checked

| Requirements | Check |
| --- | --- |
| Text and sequences, cursor, tab stops, margins, looks, links, screens, resets, titles, directory, clipboard, status, replies | Tests with the bytes of each scenario |
| Taking every stream, the cut of a stream, limits, numbers that multiply | Fuzz targets, with a test for each input that failed |
| Width and clusters | The file `GraphemeBreakTest` of Unicode 18.0 as a test, and the comparison with the reference |
| Pending wrap, soft and hard ends | Tests, the cases of wraptest written as tests, and the comparison |
| A change of the size | Tests, the model `lines`, and the comparison |
| Rows that changed, two callers, held pictures | Tests, the model `rows-changed`, and its replay against the engine |
| `The rules of the parser hold for every state and every byte`, `A digit never takes a parameter past its limit`, `A movement ends on the screen from every place` | A test over every state and byte, and the proof |
| The state | A fuzz target and a stored state of each form |
| A want of memory | A test program whose allocator refuses the n-th request, for each n |
| The ceiling of the memory | The same allocator, which counts what is held |
| The ceiling of the written state | A test that writes the state after each kind of output of the ceiling of the memory, at 200 by 50 and at 1,000 by 500 on both screens |
| The end of the program | Tests that tell the engine that the program ended, without a process |
| The three requirements with the reference | The comparison and the measurement below |

#### The comparison with the reference

- What: after each part of 4,096 bytes and at the end, for each cell the code points, the width and the look, then the cursor with its pending wrap, the screen in use, and the modes that both have. They are read through `ghostty_terminal_grid_ref` and the getters, which are inside the promise of the ABI. The formatter is not used, since its output, written into a second terminal, gave other cells for 13 of 3,269 inputs (`libghostty-vt/as-a-reference.md`).
- Settings: the same size, mode 2027 on in both, and a limit of the history in the reference that is not reached.
- A result with `GHOSTTY_TERMINAL_DATA_VT_PROCESSING_ERROR` set is no reference and is counted apart.
- Input 1, the recordings. They are the measure of the claim that the screen is the same.
- Input 2, a generator with a fixed seed. It writes only sequences that the spec names, with numbers inside and just outside the screen, text of each width, and changes of the size with the cursor in the last row. Streams of undefined sequences are not compared, because three engines agreed on 7.3 % of such cases and the rest said nothing about their quality (`cargo-fuzz/against-a-reference.md`). A stream is compared up to the first place from which the reference cannot be brought to what the spec asks. The run prints how many streams reached their end, and fails below a number that is set from a run.
- Input 3, the 3,271 inputs of the fuzz corpus of the reference, without their first byte. Every one is given to the engine for the four conditions. Only those in which the engine met no sequence that it ignores are compared, and the run prints how many these are and fails below a number that is set after the first run.
- A difference is allowed only by a row of the table in the spec. Each other difference is a fault of the engine, or becomes a row by a change of the spec. The code of the comparison has one function for each row. It looks at the sequence and gives the reference the bytes that bring it to what the spec asks of the engine, so that the comparison goes on behind it. The count that the report gives for a row is of the places where the row applied. Where the reference cannot be brought there, as for a row of the history that lost its continuation and for a saved cursor below the text, the stream is left at that place, and the report says so. The screens are compared at the last whole sequence before each place, and a change of the size inside a sequence waits for its end.
- Three rows of that table were read in the source of the reference first, and a test of the comparison shows each of them: it resets its tab stops when the columns change (`Terminal.zig`, line 5027), it wraps the lines again at a change of the columns only while autowrap is on (`Terminal.zig`, line 5105), and it gives U+2E3B 2 cells (`unicode/main.zig`, line 59).
- The histories are not compared, and the report of the comparison says so.
- Where: a crate for tests, `hanji-engine-reference`, reaches the static library for macOS of the release through the crate `libghostty-vt` (see Crates and unsafe). A script fetches `ghostty-vt-1.1.0.xcframework.zip`, checks it against the SHA-256 `b5f38b438b152a9814ecb17b97b8303e61a56533613034f4486af4395def236a`, and leaves it outside git. No file is published for Linux (`libghostty-vt/building.md`), so the comparison runs on macOS alone.

#### The recordings

- `make-a-recording.ts` makes them on a Mac, without a window. The program runs under `record`, a program of `hanji-engine-reference`, in a pseudo-terminal of the size. `record` keeps the bytes as the program sent them and gives them to the engine of hanji, whose replies go back to the program, so the recording holds what the program sends to hanji. Reason: one command makes a recording again, and no window of a terminal in use is touched. Rejected: a person records in a window of Ghostty, since nothing that Ghostty documents says that a second instance of it leaves the one in use alone. The recordings of zsh and vim of 2026-12-22 were made under `script`, where nothing answers, and the one query in them is the `CSI ? u` of vim.
- Claude Code and Codex CLI run with the account of the person who makes the recording, and each keeps the session of a recording among the sessions of that account. `recordings/README.md` says what the script does for them.
- Each is made in a folder made for it, with invented files, and with an account whose name is not in the output. Somebody reads the text of each before it is committed.
- Programs: Claude Code on the main screen and with its fullscreen renderer, each with a long answer, a diff, a question for a permission and Korean text. Codex CLI with a long answer, so that text is written above its box. zsh with completion, a colored `ls` and `grep`, and file names in Korean in both forms. vim with a source file, scrolling and a search.
- Sizes: 80 by 24, 120 by 40 and 200 by 50. Claude Code with its fullscreen renderer is recorded at 80 by 24 alone: the recordings of the two agents were held to nine starts with the account, and two of them gave no recording. A file beside each recording names the program, its version, the size and the day.

#### Fuzzing

cargo-fuzz 0.13.2 with libfuzzer-sys 0.4.13, each target a plain function that a test can call too.

| Target | Input | Asserts |
| --- | --- | --- |
| `stream` | Two bytes for the size, then bytes in which one value changes the size | The four conditions after each part, the same result for one part and for many, the limits, and that each reply is one of the known forms |
| `state` | Bytes, read as a state | A refusal, or an engine that keeps the four conditions |
| `resume` | A stream and a place to cut it | The engine that was written and read gives what the first one gives |
| `reference` | The bytes that drive the generator | The same screen as the reference. On macOS alone |

- The input is bytes and not a typed value, because a recording is then a seed as it stands (`cargo-fuzz/writing-a-target.md`). Seeds: the folder `test/fuzz-libghostty/corpus/stream-cmin` of the reference at the commit `8f8705b5`, with its MIT licence beside it, and the recordings in parts of 4 KiB. They are committed, and the grown corpus is not.
- `stream`, `state` and `resume` run on stable with `--sanitizer none`, `-timeout=20` and `-rss_limit_mb=512`, since the code has no `unsafe`. Once a week `stream` runs with the address sanitizer on nightly, because a stack overflow leaves no input without it (`cargo-fuzz/sanitizers-and-outcomes.md`). A run with the address sanitizer has `-rss_limit_mb=6144`, since the limit counts the memory of the sanitizer, which grows with the length of a run: `resume` reached 2,064 MB after 8,855 s, 40 MB of it in use, and the limit of 2,048 MB ended that run on an input that takes 126 MB alone.
- The time of one input is 20 s and not 1 s. libFuzzer measures it on the clock, so the sanitizer and a loaded computer lengthen it: an input of 2,955 bytes that `stream` takes in 0.07 to 0.10 s without the sanitizer took 1.4 s with it on an Intel computer, and the limit of 1 s ended that run on an input that breaks nothing.
- `reference` runs its 8 hours with `-fork=1 -ignore_crashes=1`, which keeps each input that differs and goes on. A difference there can be a fault of the engine or a case of the table that the comparison does not know, and two runs that ended at the first one took 262 s and 322 s of their 8 hours.
- A change is checked with 60 seconds a target and the seeds. A run of 8 hours of each is made on the code of the unit, and a fault that it finds is mended in a unit or a fix of its own. The unit does not wait for its end: what the runs found until the unit was filed is mended in it, and no target had run its 8 hours on that code by then. Neither run shows that no fault is left (`cargo-fuzz/running.md`).
- The package of the targets is a workspace of its own and stays out of the lint of Rust, because a target reports a fault with `panic!`, which the lint refuses outside tests. What a target calls is a library that forbids `unsafe` and gives its fault as a value. The fuzz packages of the other parts are built in the same way.

#### The proof

The roots are functions of `hanji-engine-rules`, each with at most three arguments:

| Function | What is proven |
| --- | --- |
| `class_of(byte)`, `next_state(state, class)`, `action_of(state, class)` | The three rules of the parser |
| `parameter_after(value, digit)` | At most 65,535, not lower than before, no overflow |
| `forward_within(place, count, last)`, `back_within(place, count, first)` | The result is on the screen, no overflow |
| `bounded_count(asked, limit)` | 0 counts as 1, and the result is at most the limit |
| `fits(held, added, limit)` | True exactly when the sum, taken without a limit of the numbers, is at most the limit |
| `changed_since(row, reader, present)` | True exactly when the row is newer than the reader, or the reader is ahead of the present number |

- What the profile refuses shapes them. There is no `saturating_mul` and no `u16::from`, which are calls out of the crate, no `match` over a pair, which builds a tuple, and no `as`, which the lint of Home refuses. A digit therefore comes as `u16`, and a `match` stands inside a `match`.
- Not proven: that the three functions of the parser are called one after the other, the loop over the bytes, the grid and the history.
- For the parser, the test over all 256 bytes and every state shows the same rules. The proof adds the functions over numbers, whose inputs a test cannot go through.
- `cargo anneal verify` runs on x86-64 Linux alone, and on a Mac with Apple silicon not even in a container (`cargo-anneal/toolchain.md`). It needs a runner of GitHub. The release is pinned. The workflow `.github/workflows/proofs.yml` runs it on the proofs of each crate and on three copies of the rules of the engine with one rule broken, and each copy has to fail at that rule. The two copies of the functions over numbers show less than the copy of the parser, because those proofs state the exact tree of the code.

#### The models

Quint 0.35.0, checked with TLC, and replayed against the engine by a test that reads the traces, as spec-units does (`quint/with-rust.md`).

| Model | States | What holds | Safeguards that are turned off in turn |
| --- | --- | --- | --- |
| `rows-changed` | 2 rows with a version, the number, a held picture, 2 callers with their rows | After a read, the rows of the caller are those of the state that the read stands for. Its number never falls | The rise at the beginning of a hold, a number for each caller in place of one shared mark, the rows put aside |
| `lines` | A text of up to 6 steps, 2 to 4 columns, 1 to 3 rows, the history, which screen is in use | The history and the main screen, joined at the soft ends, are the text that was written | The soft end of a row that leaves, the empty cell before a wide character, the rows that leave the history when they come back to the screen |

Each model without a safeguard has to reach a wrong state. The small sizes speak for the large ones by an argument, and by no result of the checker.

The models of the other parts are searched in the same way. `quint run` takes 10,000 samples of 50 steps of a module, and 300,000 of `removalThatALaterApprovalUndoes`, whose wrong state 10,000 did not reach. TLC searches for at most 15 minutes. No reason was recorded for the 10,000, the 50 and the 15. TLC does not end in that time for `keysAsDesigned`, `groupsAsDesigned`, `tabsWithDrawers` and `tabsWithSessions`, so for these four the states that it reached and the samples speak, and not every state within the bounds. Nor does it end for `statementsThatDoNotWait`, a module without a safeguard, whose wrong state a sample reaches.

#### The measurements

- Both engines are in one program, built for release, on one Mac with an M processor. The reference is the published build, which is `ReleaseFast`.
- Speed: 32 MiB of each input in blocks of 64 KiB, 7 passes, 3 rounds in turn, and the best processor time of each round. The ratio inside a round counts, and it has to hold in each of the 3 rounds. The command is `cargo run --release -p hanji-engine-reference --bin speed`.
- Memory: 20 terminals of 200 by 50 in one process for each engine, with the same recording repeated until 10,000 rows are saved. The reference compresses with `ghostty_terminal_compress`. The number is what `footprint` shows, less that of the same process with 20 new terminals. The command is `cargo run --release -p hanji-engine-reference --bin memory`.
- The written state: the bytes of the state, and the time to write and to read it, for one terminal of 200 by 50 whose history is full with the recording of Claude Code, for one whose state is near its ceiling, and for one of 1,000 by 500 near its own. No requirement of the engine rests on the time. The numbers show how much of the time that the spec `holder` gives a handover 128 engines take. The command is `cargo run --release -p hanji-engine-reference --bin state`.
- Not measured: the ceiling of 201,326,592 bytes for the memory of a larger terminal, and the least of 4,000 lines of 1,000 letters that the spec gives for a history at its limit in bytes. The allocator that counts what is held checks the first, and the test of the limit in bytes the second.
- What speaks against the claims: the reference took 1.9 GB/s of ASCII and about 300 MB/s of lines with colors in a run on an M4 (`libghostty-vt/speed-and-memory.md`). Half of the first is still a high mark for Rust without `unsafe`, and the second is no longer the weak case that others measured before 1.0. When a measurement fails, the engine is made better or the team member decides on the claim. The number is not changed in the test.

#### Values that were written from memory

Each was compared with its source, and none had to change. The document of xterm names the cursor at 1048 and 1049 and not at 47 and 1047. It does not say whether the margins, the look, the character sets and the modes belong to a screen, so no source shows that they belong to the terminal.

| Value | Source |
| --- | --- |
| What xterm does where the spec takes its answer: the cursor after `CSI ? 47 l` and `CSI ? 1047 l`, the default of `CSI r`, several modes in one sequence, and what of the margins, the look, the character sets and the modes belongs to a screen | The [document of the control sequences of xterm](https://invisible-island.net/xterm/ctlseqs/ctlseqs.html) |
| U+3164 takes 2 cells and U+FFA0 takes 1 | The files of Unicode 18.0 for the East Asian width. Whether the reference keeps the two or drops them was not found out. When it drops them, the table of the differences needs a row |
| `_` in the set of line drawing is a blank | The table of the VT100 for that set. The reference shows `_`, which has a row in the table of the differences |

The behaviour of the reference beside these values was read in its source and not run.

#### By a person

Before the unit is filed, a person runs `vttest` in the app, menus 1, 2 and 8, and sees the pictures that it describes, apart from those that need 132 columns, double width or left and right margins. esctest is not used: it reads the screen by a checksum that the engine does not give, since it is a leak (`terminal-emulation/conformance.md`).

### Crates and unsafe

| Crate | Use | Version | Licence | Pure Rust |
| --- | --- | --- | --- | --- |
| `hanji-engine-rules` | Shipped, no dependency | Of this repository | Of this repository | Yes |
| `hanji-engine` | Shipped, depends on `hanji-engine-rules` alone | Of this repository | Of this repository | Yes |
| `libghostty-vt` | Tests, linked and not shipped | 1.1.0 | MIT, with parts under Apache-2.0, BSD-3-Clause and Unicode-3.0 | No, Zig and C++ |
| `libfuzzer-sys` | Fuzz targets, not shipped | 0.4.13 | (MIT OR Apache-2.0) AND NCSA | No, C++ |
| `serde_json` | Tests, the traces of the models and the files of the recordings | 1.0.157 | MIT OR Apache-2.0 | Yes |
| `serde` | Tests, the traces of the models and the files of the recordings | 1.0.230 | MIT OR Apache-2.0 | Yes |
| `cap` | Tests, the allocator that counts and refuses | 0.1.2 | MIT OR Apache-2.0 | Yes |
| `rustix` | Tests, the processor time | 1.1.7 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | Yes, over the libc of the system |

- The tables of Unicode are made by a script of this repository from the files of Unicode 18.0.0, whose licence is Unicode-3.0, and are committed with the text of that licence. Reason: one lookup gives the class for clusters and the width together, and the version is that of the reference. Rejected: the crates for width and for clusters, which are two lookups in two tables, whose versions of Unicode move apart.
- Base64, and the marks for faulty UTF-8 with `utf8_chunks` of the standard library, need no crate.
- `hanji-engine` and `hanji-engine-rules` forbid `unsafe`.
- The tests build `hanji-engine` at `opt-level` 1 (the root `Cargo.toml`). Reason: without optimization the tests that pour 100 MB through the engine took 76 to 97 seconds, and `tests/memory.rs` took 1,595. Cost: a test of the engine runs other code than a build without optimization.
- The crates for tests hold no `unsafe` either. `hanji-engine-reference` calls the reference through the safe API of the crate `libghostty-vt`, pinned to the commit `2ebb50de3415da4fe3c473f3a10951347a268c87` of its branch `master`, which calls the engine 1.1.0 and finds an installed library; its release 0.2.2 builds an engine from before 1.0 (`libghostty-vt/calling.md`). Its function `to_reader` is not called, because safe code can read uninitialised memory through it (libghostty-rs#102, open on 2026-12-22).
- The crate `cap` is set as the allocator of the test program. In a trial of 2026-12-22 it counted what was held, and `try_reserve` failed under its bound and succeeded above it. It bounds bytes and not requests, so the test raises the bound byte by byte through the sizes that the engine asks for.
- The lint of Home refuses that line without a correction: Clippy counts the four arguments of a function that the compiler writes for `#[global_allocator]` (`too many arguments (4/3)`, in the same trial). No code of ours can make that untrue, so the check is corrected in `code-checks` before the unit is filed, and the lint of the workspace passes only with that version of it.

### Domains read

- `terminal-emulation/`: `README.md`, `agents.md`, `conformance.md`, `defects.md`, `lines.md`, `modes-and-replies.md`, `osc.md`, `parser.md`, `screen-sequences.md`, `width.md`
- `libghostty-vt/`: `README.md`, `as-a-reference.md`, `building.md`, `calling.md`, `defects-and-safety.md`, `design.md`, `speed-and-memory.md`, `standing.md`
- `cargo-fuzz/`: `README.md`, `against-a-reference.md`, `corpus.md`, `found-in-terminal-parsers.md`, `neighbours.md`, `running.md`, `sanitizers-and-outcomes.md`, `tools.md`, `writing-a-target.md`
- `cargo-anneal/`: `README.md`, `examples.md`, `neighbours.md`, `rust-it-reads.md`, `specifications.md`, `toolchain.md`, `what-a-proof-shows.md`
- `quint/`: `README.md`, `time-and-limits.md`, `with-rust.md`. `rust/README.md`

The limits and the lifetimes of the status records were read in the saved copy of the specification, `research-rex/sources/rex-llms-full.txt`, lines 3839 to 4110.

## The part `holder`

Domain files are named by their path under `domains/` of Home. "Not run" marks what was read and not tried.

### Decisions

#### launchd starts the holder, as an agent of the user in the domain `gui/<uid>`

The app writes a property list into `~/Library/LaunchAgents` and loads it with `launchctl bootstrap`, the first time that it is opened. When the job is loaded and no holder runs, the app starts it with `launchctl kickstart`.

| Key | Value | Why |
| --- | --- | --- |
| `Label` | The identifier of the bundle with `.holder` | One name a user |
| `Program` | `~/Library/Application Support/hanji/hanji-holder`, written out | See the next decision |
| `KeepAlive` | `SuccessfulExit` false | Starts it at the login and after a failure, and not after an end with 0 |
| `ProcessType` | `Interactive` | Without it the system throttles the processor and the disk of the job |
| `ExitTimeOut` | 10 | The holder needs 5 seconds for programs that ignore the hang-up |

Reason: a process that an app started stays in the coalition of the app also after `setsid`, and macOS can end it when the app quits (`pty/outliving-a-process.md`, read in the source of herdr-core). The domain `gui/<uid>` is the session in which an agent reads the login keychain, which `claude` needs for its login (`launchd-agents/privacy-and-security.md`). The computer must serve another device also when nobody opened the window, so the job starts at the login.

Rejected:

- A child of the app with `setsid`, for the coalition.
- A job that is loaded for one start and removed, as herdr-core does. Nothing would start the holder at the login or after a failure.
- `SMAppService`. The program would lie in the bundle, which is moved and replaced (see the next decision), and whether it takes a bundle that is signed with a certificate of our own was not checked.
- `user/<uid>`. It is the `Background` session, where calls to the keychain failed.
- `Sockets` in the property list. The job gets such a socket only through `launch_activate_socket`, a call that needs `unsafe`, and the holder keeps its socket through a handover without it.

Cost: macOS tells the user once that a background item was added, and the user can switch it off (`launchd-agents/what-the-user-sees.md`). A logout ends the programs. A changed property list takes `bootout`, which ends the programs, so a version that needs another list gets it at the next login. The questions of macOS for access to a protected folder can name `hanji-holder` and not hanji, since the system ties the two only when both carry the same Team Identifier. A build is signed with a certificate of our own, and that macOS does not ask again after an update is a requirement of the spec `window`.

The app takes the exit status 119 of `launchctl`, `Service is disabled` (`launchd-agents/installing.md`), for a job that was switched off in Login Items. Not run: whether `launchctl` gives it for such a job (`launchd-agents/README.md`, Not found). The tests of the app put a script that ends with 119 in the place of `launchctl`, so step 2 of the Steps for a person below is the first to show whether `holder-switched-off` comes in such a case.

#### The program of the holder is a copy outside the bundle

The app copies the `hanji-holder` of its bundle to `~/Library/Application Support/hanji/`, to a new file that it moves into place. A newer one is put beside the running one as `hanji-holder.next`, and the `hanji-enclave` of its build as `hanji-enclave.next`, which the new holder moves to `hanji-enclave` when it takes over.

Reason: the job outlives a bundle that is moved, replaced or deleted. A file that is overwritten in place while it runs is killed at each later start, and a file that is moved into place is not (`launchd-agents/updating.md`).

Rejected: the program in the bundle. An update of the app would replace the program of a running holder before the new version was tried.

#### The new version takes over by `execve` in the same process

1. The holder refuses with `busy` while a program is being started, while the program of a closed terminal has not ended and while another handover goes on. It stops reading the pseudo-terminals. The programs wait in their writes when the 1 KiB of the kernel is full.
2. It writes its state into a file that it opens with the mode 0600 and removes from the folder at once, so that only the descriptor is left. It looks at the clock after each terminal and stops with `handover-timed-out` 10 seconds after step 1 began.
3. It starts `hanji-holder.next` as a child with this file as standard input and an argument that says trial. The trial reads the state, builds each engine, answers on its standard output and ends. It is killed 10 seconds after step 1 began, with `handover-timed-out`.
4. The holder reads what each viewer has sent so far. It handles the messages that change no engine and start or end no program, because the screens are written by then: input that leaves the size as it is, `taken`, `looking` and `session`. At the first other message of a viewer it stops, and that viewer sends it and what follows again by the count. It answers each act on trust that has come whole, and adds the input that this brought to the state.
5. It keeps the running program as `hanji-holder.last`, moves `hanji-holder.next` to `hanji-holder`, sends each viewer `closing` with its count, and closes them. It waits 1 second at most for all of them, so a viewer that reads nothing may miss its `closing`. Each `caffeinate` ends. The new version starts `-i` again when a viewer of another device attaches, and `-s` as soon as it serves while 다른 기기에서 열기 is on.
6. It puts the file of the state, the two listening sockets, the lock and each pseudo-terminal into a pair of Unix sockets with `SCM_RIGHTS`, 64 a message, makes the other end its standard input, and calls `execve`.
7. The new version moves `hanji-enclave.next` to `hanji-enclave` when the file is there. When that fails it writes `enclave-not-replaced` to the log and serves with the program that is there, because after `execve` there is no way back. It takes the descriptors from its standard input, sets close-on-exec on each, reads the state, registers each program again and asks once for those that ended meanwhile. It reads the screens for 10 seconds at most, and a terminal whose screen it has not read by then begins with an empty one.

When a step up to 3 fails, nothing has changed. When step 5 or 6 fails, the old version moves `hanji-holder.last` back, closes the pair and goes on with the descriptors that it still has.

Reason: a receiver that is another process is not the parent of the programs, so it can neither wait for them nor learn their status (`pty/outliving-a-process.md`). `execve` keeps the process number, and with it the children and their status, and the job that launchd watches (`man execve` on macOS 27.2). When another process took over, launchd would see its job end. The trial gives back what `execve` lacks: a way to refuse a version that cannot read the state. The descriptors go through a pair of sockets, because to take over a descriptor by its number needs `unsafe`, and the lint of the repository forbids that word.

Rejected:

- A second process that gets the descriptors and says when it is ready, as herdr does with a wait of 30 seconds. It loses the status of each program and the job of launchd.
- A smaller process below the holder that only keeps the pseudo-terminals, as in herdr-core and iTerm2. It would need no handover for a new engine. It adds a third process and a second copy of the last output of each terminal (herdr-core keeps 1 MiB), and the frame has two processes.
- To let the old version live on until its last terminal is closed. An agent runs for days, so two versions would run for days, and the tabs would have two owners.
- To give the new version the last bytes of each program again. herdr passes 8 KiB. A mode that was set earlier is lost.

Cost: output waits while the state is written and tried, 10 seconds at most and then once more for the reading. After `execve` there is no way back: when the new version ends before it serves, the programs are hung up and nothing brings them back. The system then starts a holder again, and the tabs come back from the records as after any holder that failed. The promise that the programs run on is for a new version that passed its trial. A new version that hangs altogether after its start is not caught, since only the reading of the screens has a limit and nothing outside of its process looks at it. The memory for all states is needed twice for that time.

The limits: the state has no limit on its size, because it is bounded already by the ceilings of the spec `engine` and by the 4 MiB of input that may wait for a program. 128 terminals of 200 columns and 50 rows at their ceiling come to 2 GiB, and larger ones to more. A limit of its own would refuse a handover that the disk and the time allow. 10 seconds is how long a person may see still terminals before the old version goes on. It is chosen and not measured, and whether 2 GiB are written and read within it is open. The measurement of the handover below decides whether the number changes. A holder whose handover took too long is replaced at an app start when it holds less, at the latest after a restart of the computer, where no program runs. Until then each start of the app with a newer holder costs up to 10 seconds of waiting output.

Rejected for a large state: to hand over the screens without their histories. The user would lose text without having been asked, for an update that can wait.

Descriptors that wait in a pair of sockets come through `execve` in the tests of the handover (`crates/hanji-holder/tests/serving/handovers.rs`), whose holder is started by the test. Not run: `execve` inside a job of launchd.

#### A connection that asks for a handover is no viewer

A connection whose first message names `take-over` is not counted among the 16 viewers, never gets `too-many-viewers`, and needs no common version of the viewer protocol. The first messages have one form in every version.

Reason: what a new version must be able to do is to read the state of the old one, and the trial shows that. An updated app that shares no version with the running holder could else replace it only after the holder and its programs were ended.

Rejected: counting it among the viewers and asking it for a common version. The new version could then not take over while 16 viewers are attached or while no version is common.

Cost: the form of the first message, of its answer and of the `closing` that ends such a connection can never change.

#### The state holds everything of a terminal and of a tab that is in memory

The title, the status records and the secret of an agent are among it.

Reason: an agent that waits for the person reports nothing more, so a record that was left behind would not come back, and a report of its session would get `session-refused` when the new version does not know the secret.

Rejected: leaving the title and the records to the next report of the program.

Cost: each value that a later version keeps in memory for a terminal or a tab goes into the form of the state.

#### What the first bytes of the state say never changes

The state begins with the version of its form, and for each terminal its number, its process, its folder, its size and the length of its screen. The screens follow, and then the part that all terminals share, with a checksum over this beginning and that part. No checksum covers a screen. Each version of the holder reads the forms of all earlier versions.

Reason: a screen that cannot be read then costs one screen and not the program.

#### Starting a program needs three small steps, of which the holder waits for none

1. The holder opens the pair, sets close-on-exec, the size and `IUTF8`, and starts its own program with `std::process::Command`, the replica as standard input, output and error, and an argument that says start.
2. This helper calls `setsid`, takes the terminal with `TIOCSCTTY`, sets the first limit of open files, looks up the user, enters the folder, and calls `exec` on the shell with a hyphen before its name and `-i`. For a drawer this is the end. For a command the shell gets one constant line, which calls `exec` on the helper again.
3. The helper then runs with the environment of the shell. It enters the folder again, looks the program up in `PATH`, tells the holder the result, and calls `exec` on the program with its arguments. The arguments wait in a variable that it removes.

The helper tells its result over the socket of the holder, with a secret that is made for this start. The holder ends a start that says nothing for 10 seconds.

Reason: a file system that does not answer stops who asks it (`pty/defects.md`, One terminal stops all), so the folder is entered by the child. The closure of `pre_exec` is `unsafe` and may not allocate (`pty/creating.md`). A helper is a normal program and makes the same calls without either. The replica is passed and not opened by its path, because an open of a replica whose primary is gone waits without end (`pty/defects.md`). The `PATH` of a job of launchd has four folders of the system (`launchd-agents/environment.md`), and `man zsh` reads `.zshrc` for an interactive shell alone, so the shell is a login shell and interactive. The spec `tabs` wants each argument unchanged and a missing program named, and a line made of the arguments gives neither in every shell.

Rejected:

- `posix_spawn` with `POSIX_SPAWN_SETSID`, which needs `unsafe` calls of `libc`.
- `/usr/bin/login -flp`, as Alacritty and Ghostty use on macOS. It gives the holder a parent between it and the shell. Ghostty gives as its reason that `getlogin` does not answer rightly without it. A test checks that `logname` prints the user in a terminal of hanji.
- Asking the login shell once for its environment and keeping it. It is out of date after a change of a startup file.
- The environment of the app. An app from the Finder has none of the shell either, and an app on another device has that of another computer.

Cost: a new tab waits for the startup files of the shell, as a new shell does.

#### `TERM` is `xterm-256color`

Reason: it is in the database of macOS 27.2.1 and needs no installed file, and a name of our own fails over SSH and under `sudo` (`pty/creating.md`, TERM). `LC_CTYPE` is set because the job of launchd shows no language in its environment (`launchd-agents/environment.md`). `/usr/share/locale/UTF-8` holds that one category on macOS 27.2.

#### A missing folder refuses the start

Reason: an agent that starts in the home folder instead works on the wrong files.

Rejected: the home folder as a way out, which terminals commonly take.

#### The holder keeps a replica open until the program has ended and its output was read

Reason: on macOS 27.2.1 the output of `/bin/echo hello` was lost without it and kept with it, and the end of file still came (`pty/the-end-of-a-child.md`). The primary stays open until the program was reaped, since a shell that is still starting when the primary goes waits for ever and gets no `SIGHUP`: tmux left 159 of 320 (`pty/defects.md`). The holder therefore sends the signal itself and does not count on the hang-up of the kernel. It reads first and waits for the child after, because the end of a child can wait for the read.

Cost: two descriptors a terminal.

#### Closing sends SIGHUP and SIGCONT, and SIGKILL after 5 seconds

The signals go to the process that was started, to its group when it has one, and to the group in the foreground, read with `tcgetpgrp` before the first signal.

Reason: a stopped job does not act on a signal until it goes on, and a signal between `setsid` and `exec` can miss (`pty/the-end-of-a-child.md`). 5 seconds let Claude Code write its conversation. That it needs less was not measured.

Rejected: a search for every process of the terminal. It ends a server that the user detached on purpose.

#### A program that outlived a failed holder is ended by the next one

The records hold the process number and the time of the start of each program, and are on disk before the start is answered. The next holder ends with SIGKILL each program that still runs with both values, before it takes a viewer.

Reason: an agent that ignores the hang-up goes on without a terminal, and the tab would start a second one on the same session.

Rejected: leaving such a program to itself, for that second agent. Finding it by its process number alone, since another program of the user can have got the number.

Cost: what the program did since the holder failed is ended without a question. Each start waits for a write to the disk.

The time of the start is read from `/bin/ps`, with 1 second for its answer, since a call of `proc_pidinfo` is `unsafe` (see Crates and unsafe).

#### One loop, and one more thread for the disk

One thread waits with kqueue on every primary, every connection, the end of every child and the signals. One thread more writes the records and the log, and gets them over a channel. No thread belongs to a terminal.

Reason: the lint of the repository refuses shared state, and one loop needs none. kqueue worked on a primary for reading and gave the end of file (`pty/reading-and-writing.md`). The disk is the one wait that neither a helper nor a non-blocking call takes off the loop. The connection to the relay follows the same rule: the lookup of a name and the `connect` run outside of the loop, since a `connect` to a host that does not answer held a server for 74.5 seconds (`experience/episodes/2026/12/2026-12-21-a-connect-without-a-limit-of-time-held-the-end-of-a-rust-server-for-75-seconds.md`).

Rejected: a thread a terminal. 100 of them cost 2 MB, so the memory does not decide it. The shared engine does.

Cost: the whole loop waits for the slowest single step, which is the parsing of 64 KiB or the resizing of one engine.

kqueue can tell of room on a primary that then takes no byte. This was read from the code of the holder and seen in no run. A primary for which that happened is not waited for again until it takes input. While input waits, the holder tries after each read of that terminal and after 5 ms, and after each try in which no program took anything it waits twice as long, up to 100 ms.

#### A viewer is sent a screen only when it has taken the ones before

Two screens may be on their way for a terminal. The rows are read from the engine when the message is made.

Reason: the engine numbers its changes, so what a viewer missed is always the rows since the number that it has. No queue of output is needed, the memory for a slow viewer is bounded by one screen, and the return after a break is the same request. herdr-core counts bytes instead, with a credit of 256 KiB and a fresh picture after 4 MiB (`pty/between-two-processes.md`).

A sequence number on the wire carries a count of the engines of the terminal beside the number of the engine, because the numbers of a new engine begin again and would hide old rows of a viewer. A picture that a program holds back is shown after 1 second, since the engine has no clock. No source for that time was read; it is chosen so that a hung program does not look like a hung terminal.

Rejected: one screen on its way. Over a relay with 100 ms for a round, a key would wait for the round of the screen before it. More than two: each adds an old picture that the viewer draws before the present one.

#### Input is taken whole or refused whole, and a message of input names the refusals that its viewer knows of

Each message of input holds the count of the refusals with `input-full` that its viewer got for that terminal. The holder refuses a message that names fewer than it gave, with `input-full` as well.

Reason: a carriage return that was on its way when the text before it was refused would else reach the program alone, and the program would read the end of what was given without its beginning.

Rejected: taking the part of a message that fits. Leaving it to the app alone to send nothing after a refusal: the app cannot hold back what it sent before it learnt of the refusal.

Cost: a number in each message of input, and one that the holder keeps for each viewer and terminal. What was typed right after a refused text is lost with it.

#### The body of a message is `postcard`, and the first two messages are written by hand

Reason: rows with their styles are many small numbers, and JSON would send several times the bytes through the relay. The first two messages must keep their form when everything else changes, so their bytes are fixed in the code and in a test. Within a version the order of the fields and of the variants of a type is its form on the wire, so a change of that order takes a new version, and tests hold the bytes.

Rejected: JSON, and an own encoding of every message, which is more code that reads bytes from outside.

#### A terminal has the size of the viewer that typed last

Reason: the person is where the keys come from. A viewer that only looks does not make the window of the person smaller. A program gets `SIGWINCH` only at a change (`pty/size-and-foreground.md`), so typing on in one place costs nothing.

When the viewer that decides leaves, another one decides, and the program gets `SIGWINCH` when the size changes by it. That is the one signal that a program gets because a viewer left. None ends or stops it.

Rejected: the smallest of all, with which a forgotten window on a laptop makes the terminal of the desk small. The last to attach, with which looking changes what the person at work sees. Keeping the size of a viewer that left while another one shows the terminal, so that no signal at all is sent: the one that stays would see the screen cut or with a margin.

Cost: a viewer with another size sees the screen cut or with a margin until somebody types in it. How it is drawn is in the spec `window`.

#### The socket is `~/Library/Application Support/hanji/holder.sock`

The folder has the mode 0700, the socket 0600. A lock on `holder.lock` beside it is held as long as a holder lives, and through a handover. The user of each connection is read with `LOCAL_PEERCRED`.

Reason: without the lock a second holder takes the path from a running one, whose terminals nobody finds again. A socket file stays after its process and must be removed before the next bind (`pty/between-two-processes.md`). The mode of the folder closes the moment between the bind and the change of the mode. The socket is handed on and never bound anew, because an address that was let go for a moment was taken by another program, which got the requests (`experience/episodes/2026/12/2026-12-21-a-fixed-local-port-that-was-let-go-for-a-moment-gave-another-program-the-requests-and-their-token.md`).

Rejected: the temporary folder, whose path is long on macOS and which the system cleans. A port of 127.0.0.1, which every user of the computer reaches.

Cost: each program of the same user can attach and type into every terminal, an agent in a tab among them. The system gives no way to tell them apart on this socket.

#### Acts on trust have a socket of their own, `trust.sock` beside the other

The socket has the same folder, modes, check of the user and handing on. It speaks messages of the same form with kinds of its own, 65 to 71 from the app and 97 to 108 to the app, which `crates/hanji-protocol/src/kind.rs` and `trust.rs` hold. It has no first message and no version: the app and the holder are built together, and an app brings its own version of the holder. A message of a kind that the other side does not know ends the connection. The bytes of a channel are given to the reader of the viewer protocol alone.

Reason: no code then leads from a channel to an act, so a mistake in the check of a message cannot let another device change what the holder trusts.

Rejected: an act as a message of the viewer protocol that is refused when it comes from another device. One forgotten check opens it.

Cost: each program of the same user can hand over an act. An act that widens trust needs a signature, which the holder checks, and one that narrows it needs none by the spec `remote`, so such a program can turn the access from other devices off.

#### A signed act carries a number of the holder that is taken once

Reason: a signature alone holds for ever. A program of the user that kept the bytes of an act could hand them over again after the person took the act back, and turn the access from other devices on without a person.

Cost: the app asks the holder before each question of the system, and a person who answers the question later than 60 seconds answers it again.

#### An act on trust is answered after its change is on disk

When the change cannot be written, or the write has not returned after 1 second, an act that gives trust is refused with `not saved` and is not in force. One that takes trust away is in force in the running holder at once all the same. It is answered `accepted` with `not-saved`, and the holder tries the write again every 10 seconds.

Before an act that gives trust is moved into place, the trust in force is laid beside it as `trust.before`. That file is moved away once the act is on disk within the second, and is moved back into the place of the act when the write failed or returned too late. A holder that finds `trust.before` at its start takes it in the place of the act, so an act that was refused while the disk hangs is not found after a kill. Two cases are left, by a reading of `crates/hanji-holder/src/records/shelf.rs` that no test shows: a holder that is killed after `trust.before` was moved away and before its last look at the time leaves an act that it would have refused as too late, and a disk that fails at the move back after that moment leaves the refused act.

Reason: a device that was taken off the list would else be trusted again by the next holder, when the holder is killed or the computer loses its power right after the answer. Why the two kinds of act differ was not recorded.

Rejected: answering at once and writing within a second, as for a change of the tabs without a request.

Cost: an act waits for the disk. While the disk takes no write, a removal that was accepted is lost with the holder.

#### A tab number is kept outside of the records too

The highest number that was given lies in a file of its own beside the records, and is written before the tab is answered, as the records are.

Reason: a viewer finds the tab that it showed last by its number, which the app keeps in the file `shown-tab` of the same folder, and records that were damaged and set aside give none.

Rejected: beginning at 1 again after records that cannot be read. A new tab would get the number of an earlier one.

Cost: a second write for each new tab. When both files are gone, the numbers begin at 1.

#### The work of a drawer is seen by the group in the foreground

The holder asks `tcgetpgrp` of the drawer when a `close` comes, and compares the group with that of the shell.

Reason: the answer is wanted at that moment alone, so nothing is polled, and the group needs no `unsafe`. Marks of a shell (OSC 133) are not there in every shell.

Cost: a server that runs behind the prompt is ended without a question, and the holder does not name the command.

#### A viewer tells which tab it shows apart from which terminals it wants

`looking` names the tab and whether the window is in front, and `show` names the terminals.

Reason: a hidden window wants no rows and still has a tab, and a window that goes behind another changes nothing about its rows. One message for both would make the holder send a screen at each change of the front.

#### All status records go to every viewer

Reason: which record a tab shows is a rule of the spec `tabs`, and the agent list shows tabs whose terminals the viewer does not show. 64 records with their longest texts are about 160 KB a terminal, by the limits of the spec `engine`. The holder marks a terminal as changed and makes its message only when there is room for it, so 128 such terminals do not pass the 2 MiB that may wait.

#### `caffeinate` keeps the Mac awake, with `-s` while it is open to other devices and with `-i` while one is attached

| Runs | While |
| --- | --- |
| `caffeinate -s -w <pid of the holder>` | 다른 기기에서 열기 is on, whether a device is attached or not. It holds on the power adapter alone |
| `caffeinate -i -w <pid of the holder>` | A viewer of another device is attached, on the battery too |

Each is a child of the holder and is ended with SIGTERM when its condition is over.

Reason: a Mac that sleeps is not reached, and the person at the other device cannot wake it. `man caffeinate` says that `-i` prevents the system from idle sleeping, that the assertion of `-s` is valid on AC power alone, and that with `-w` the assertion goes when the named process exits, so a holder that was killed leaves none behind. The call of the framework for it needs `unsafe`.

Rejected: `-i` alone while a device is attached. A Mac that nobody uses would go to sleep before a device wants to attach, and that device would reach no holder. `-d`, which keeps the screen on. To stay awake while an agent works without a device attached and with 다른 기기에서 열기 off: it changes how the Mac sleeps for a person who uses no other device.

Cost: a Mac on its power adapter that is open to other devices does not go to sleep for want of use, day and night. On its battery it sleeps without an attached device and is not reached then, and it does not sleep while a forgotten device is attached. A Mac that already sleeps, or whose lid is closed, is not reached.

Not run: `-i` and `-s` together with `-w`, and whether a laptop on its power adapter sleeps with a closed lid while `-s` runs. The design of the spec `remote` names the trial for the second.

#### The numbers

| Limit | Value | Reason |
| --- | --- | --- |
| Pseudo-terminals | 128 | 64 tabs with a drawer, a quarter of the 511 that macOS gives to all programs (`pty/limits.md`) |
| Viewers | 16 | A person has a few computers. More is a fault of a program |
| Connections that are not attached | 64 | Each agent and each start reports over one |
| Connections for acts on trust | 8 | The app needs one. They are counted apart, so that they take no place of a viewer |
| The time of a handover | 10 seconds | See the decision on the handover. To be measured |
| The time in which a signed act is taken | 60 seconds | The person answers the question of the system in between. Chosen and not measured |
| Descriptors | The highest number that the system takes, up to 1,024 | 2 a terminal, 1 a connection and some of its own make 360. The soft limit of a job is 256 |
| A message | 1 MiB | A paste of 1 MB from the spec `window`, with its frame |
| A part of a screen or of the history | 64 KiB | An answer waits for one part at most |
| Bytes read a round, from each side | 64 KiB | Alacritty stops at the same number for the same reason (`pty/reading-and-writing.md`) |
| Bytes that wait for a viewer | 2 MiB | One message and what is smaller than a part |
| Requests of a viewer without an answer | 128 | An app that starts the agents of 64 tabs at once has 64 of them waiting, and the person goes on working meanwhile |
| Input that waits for a program | 4 MiB | Four of the largest pastes |

A want of descriptors is told apart from an end of the listener, and the holder waits 100 ms before it accepts again, since a loop that tries at once takes a whole processor (`pty/limits.md`, and `experience/episodes/2026/12/2026-12-21-a-local-proxy-of-a-mac-ended-each-stream-at-about-46-connections-with-256-open-files.md`).

#### The log is a file that the holder writes and bounds itself

The log is `~/Library/Logs/hanji/holder.log`. Nothing goes to the standard streams. The hook for a panic writes to the same file.

Reason: launchd sends the standard streams to `/dev/null`, and a file that it writes itself is not bounded and is written on under its old name after a rotation (`launchd-agents/environment.md`). `eprintln!` ended a program that ran for days, when nobody read its errors (`experience/episodes/2026/12/2026-12-21-eprintln-ended-a-long-running-rust-program-when-nobody-read-its-errors.md`).

#### The screens are not kept over a restart of the computer

Reason: a screen of an agent holds keys and the content of files, and a copy on disk outlives the closing of the tab. The conversation itself comes back through the resume command of the spec `tabs`.

Cost: what a drawer showed is gone after a restart. A file for each terminal could be added beside the records.

#### A failure inside an engine is caught at its border

Each call into an engine runs in `std::panic::catch_unwind`. The engine is thrown away after a failure. A `no-memory` of an engine is no failure. A viewer that asked for the history gets it as the answer. A screen answers no request, so at a read of the screen the holder tells no viewer, writes `no-memory` to its log and reads that screen again after 1 second. A handover is refused with it, and a new version that gets it for one state gives that terminal a new engine.

Reason: the spec `engine` promises that no input makes it panic. The price of one mistake in that promise would be every agent of the user, since all engines are in one process.

Cost: a stack that overflows still ends the holder, and so does memory that the holder asks for outside of an engine and cannot have.

#### Settled while the scenarios were reviewed

- An engine that fails again within 10 seconds gets a successor, and its program is not made to draw itself again. Reason: that order is what closes the circle when the drawing makes the engine fail. The 10 seconds follow the other times of the spec.
- The history, the title and the status records of an engine that failed are gone, the viewers get what the terminal has now, and the log has an entry. Reason: every viewer is told of a change.
- A log that cannot be opened does not stop the holder, which runs on and counts what was dropped. Reason: it is the rule for a write that fails.
- An app that gets no answer to its first message within 5 seconds counts the holder as `holder-not-started`. Reason: not recorded.
- A number for an act ends with the connection that asked for it. Reason: one number a connection bounds the numbers only so.
- A connection for acts that says nothing stays open. Reason: the app waits on it for what the spec `remote` has it told. A program of the user that takes all 8 does no more than it can do by ending the holder.
- A connection to report from which no message came for 10 seconds is closed, and a report of hanji itself connects again for 10 seconds when it was closed for the number. Reason: it is the time that the holder waits for a first message, and a start has 10 seconds anyway.
- After a change that a program made was sent, the next one waits behind a screen that is due. Reason: a title that changes without end would else hold back every screen, and a viewer gets the last of the changes that wait in any case.
- A row that would pass the largest message goes without the addresses of the links that do not fit. Reason: only these can take a row past it, and the engine lets a link lose its address and keep its text at its own limit.
- A `show` that names a terminal which does not exist is refused whole, and the viewer goes on showing what it showed. Reason: it follows `too-many-shown` and `size-refused`.
- A window counts as not in front while the screen is locked or sleeps. Reason: nobody looks at such a screen, and a mark that stays loses nothing.
- A bell goes to every viewer. Reason: the viewer decides what it does with it.
- A command that stops itself is continued at once with SIGCONT, except after SIGTTIN and SIGTTOU. Reason: no shell is above it, so one Ctrl-Z would make an agent hang until its tab is closed. tmux does the same (`pty/the-end-of-a-child.md`).
- The start of a drawer has ended with the call of its shell, before the startup files. Reason: a person can answer a question that the drawer shows.
- A program that is named by an absolute path, or by one that begins with `~/`, is the file at that path. Reason: these are the two kinds of path that a folder takes.
- A start that fails leaves the screen and the history of the program before. Reason: the last output of an agent is lost otherwise.
- A process of a failed start that the system does not end at once is given back when it has ended, and the terminal can be started before that. Reason: this holds whether or not the system can end such a process at once, which was not checked.
- After a handover a terminal keeps its size, and the viewer with a room of that size decides until another one types. Reason: a viewer that attaches again carries no name by which the holder could know it.
- The input that made a viewer decide reaches the program also when the size of that viewer is refused. Reason: a key is not lost for a size.
- SIGKILL goes to the group in the foreground also when the program that the holder started has ended. Reason: the person confirmed that the command in the foreground stops.
- A start whose terminal is closed meanwhile gets `terminal-unknown`. Reason: it is the answer for a terminal that does not exist.
- The holder takes the version that lies ready in its folder and does not check who made it. Reason: a program of the user can put its own file in the place of the holder and end the running one without a handover.
- A request for a handover gets `busy` while the program of a closed terminal has not ended. Reason: to wait 5 seconds at most does less than to hand on a close that goes on.
- After `busy` the app asks again every 10 seconds, and without a common version when the person tries again. Reason: a start and a close are over within 10 seconds, an app can stay open for weeks, and nothing ends the programs without a person.
- Records that the system refuses to read are kept aside like damaged ones, under a name that no file has, and when that fails nothing is written over them. Reason: the tabs in them are not lost.

### How it is checked

| Requirements | Check |
| --- | --- |
| Sending screens, falling behind, coming back, what goes first, one answer a request | The Quint model `viewer`, and a replay of its traces against the rules in Rust |
| The handover, its trial, its failures, no key lost or doubled | The Quint model `handover`, then tests with two real builds of the holder: the present one, and one built to fail at a named step |
| Closing, a close during the start, the last output | The Quint model `end-of-a-terminal`, then tests with real programs |
| The viewer that decides the size | A table of cases against the rule |
| The reading of a message | A fuzz target that gives bytes in pieces of any length to the reader of the messages that the holder gets: it takes no more memory than the bytes that came plus 64 KiB, and never panics. The bound does not hold for the messages that the app gets from the holder, whose rows take more as values than as bytes. The largest size of a message bounds them, and a fault there ends the app and no program. A property test that each message is read as it was written |
| The first two messages | A test against bytes that are kept in the repository |
| Starting, the environment, the folder, the size, signals and descriptors | Tests with real programs. A small program of the tests prints what it was given |
| A start, a size, a read and a handover for which the engine has no memory | Tests with an allocator that refuses the request of the engine, as in the part of the spec `engine` |
| Limits | Tests that start the holder under `ulimit -n 256` and `ulimit -n 64`. One starts the 128 terminals for real, which takes 128 of the 511 of the computer while it runs. That the system has none left is shown for the processes, under a limit of the user that the test sets, and not for the pseudo-terminals, so that a test never takes the terminals of the whole computer |
| Leaks | 300 starts and ends, 300 failed starts and 10 handovers, with the count of `/dev/fd` and of the children before and after |
| Records | A test kills the holder at 100 moments and reads the file each time. A disk without room and one that does not answer are a writer that the test puts in place of the disk |
| A loss of power right after the answer to a change of the tabs and to an act on trust | A writer that the test puts in place of the disk forgets, at the moment of the answer, all that was not synchronised. The next holder of the test has the change. The power of a real computer is not cut |
| The number of a tab after damaged records | A test damages the file of the records of an ended holder, starts the next one and opens a tab |
| A program that outlived a failed holder | Tests that kill a real holder with a small program that ignores the hang-up, and one whose records name the process number of another program |
| Input at a refusal | Tests with a program that does not read, and a client that sends a text and a carriage return without waiting for the answer |
| No secret on disk or in the log | A test searches each file of its folder for the word |
| Requests on the tabs, the first tab, `looking`, the number of a tab, the end of the system | Tests against a real holder with small programs in place of the agent, with a clock that the test sets for the second of `looking`. The rules of the tabs are checked in the part of the spec `tabs` |
| The status records, the rows of a screen, the end that the engine is told | Tests against a real holder and a client that keeps the rows by their numbers |
| Acts on trust | A test hands over acts with a right and a wrong signature, one act twice, one after 61 seconds of a clock that the test sets, and ones with a number that was made up or is of an earlier holder. It sends the same bytes over the viewer protocol and over the carrier. The fuzz target for messages reads this socket too |
| Staying awake | A test with a viewer that says it comes from the carrier and with 다른 기기에서 열기 on and off, a small program in place of `caffeinate` for the failures, and the real one once with `pmset -g assertions`. That a Mac on its power adapter stays awake and one on its battery sleeps is a step for a person, below |
| Another user | A person runs `sudo -u nobody` with a small client against a socket whose modes were opened, and sees 0 bytes. The refusal by the number of the user is a test |
| Another user opens the log | A person runs `sudo -u nobody cat` on each file of the log, and the system refuses it. The modes of the files are a test |
| The app quits, the login, the switch, a failed holder | Steps for a person, below |

#### The model `viewer`

The state: rows with the number of their last change, one viewer with the rows it has, the screens on their way (0 to 2), requests, answers, the answers that wait for the disk, and input. The steps: a row changes, a screen is sent, arrives, is taken, the disk settles, the connection breaks, the viewer comes back.

1. No more than two screens are on their way for a terminal.
2. After it took a screen with the number S, the rows of the viewer are those of the holder at the moment when S was made.
3. When the output has stopped and nothing is on its way, the viewer has the present rows. A model that sends only while output comes must break this one.
4. Each request has one answer, and none is sent before the change that it made.
5. No screen is begun while an answer is ready to be sent. An answer that waits for the disk holds no screen back, since a write would otherwise stop the picture. A model in which it does must break this one.

#### The model `handover`

The state: the old and the new version, which of them reads each terminal, two programs with a counter of their output and one end, the file at the place of the job, the messages that a viewer sent and that were handled, and the two sockets. A failure may come at each step, and a time that is over is one of them.

1. No program is hung up unless the new version ended after `execve`.
2. Each byte of output is read once and by one version, and each byte of input is written once.
3. A program that ended is reported once with its status.
4. The file at the place of the job is the version that runs or one that passed the trial.
5. The two listening sockets are open in every state until the holder is gone.
6. The procedure ends within a bounded number of steps: with the new version, or with the old one and a reason.

Each safeguard has a constant that turns it off, and the model must then break its property: the trial, the stop of reading before the state is written, the count of the handled messages, the socket that is handed on, and the question for ended programs after `execve`.

#### The model `end-of-a-terminal`

The state: the primary, the replica of the holder, a program that has started or not, that takes or ignores the hang-up or is stopped, output that was not read. It states that after a close the program ends in every run, that the primary is closed only after the program was reaped, and that no output that was written before the end is dropped when nobody closed the terminal. Without the replica the last one breaks, and without the signal of the holder the first one.

#### The proofs

cargo-anneal covers functions on numbers without references, which its Profile v1 reads (`cargo-anneal/rust-it-reads.md`): whether the length of a message is allowed, and whether more input fits without an overflow. They run in the check of a pull request, since the toolchain exists for Linux on x86-64 alone. The reading of a length from its 4 bytes, whether one more screen may be sent and the choice between two viewers for the size are held by tests.

#### How a test starts real programs and leaves none

- Each test gives the holder a folder of its own as an argument. No test touches the socket, the records or the job of the user.
- The holder of a test is a child of the test and is started with an option that ties its life to its standard input: at the end of that input it closes each terminal, as at SIGTERM. The kernel closes the input also when the test was killed, so no cleanup of the test is needed for it. A test that failed before its cleanup left a program for a day (`experience/episodes/2026/12/2026-12-14-a-failed-test-of-the-pseudo-terminal-left-script-and-vault-running.md`).
- A program of a test that ignores signals or detaches ends by itself after 60 seconds.
- A test that kills the holder with SIGKILL reads the process numbers from its log first and waits until each has ended.
- After all tests, one step reads the process numbers from the logs of the run and fails when one of them still runs with the same time of start. It asks for number, start and name alone, never for the command line or the environment.
- A test waits for an event and not for a time. The times of the spec are tested with a clock that the test sets, where no real program is waited for, since tests on a loaded Mac failed by their times before. Of the two tests that pour 100 MB, one gives up after 10 minutes and the other when one of the 100 MB takes more than 2 minutes. Neither is a promise of the spec: the same test took 76 seconds at one moment and 334 at a load average of 30.

#### Measurements

- `footprint -p <pid of hanji-holder>` with 11 terminals whose history is full, and with 128 that are idle. The first belongs to the sum of the spec `window`.
- The time from a key to its write into the pseudo-terminal while ten programs print without end, at the median and at 99 of 100.
- The size of the state and the time of a handover, from the stop of reading to the first output that the new version reads, with 11 and with 128 terminals of 200 columns whose engines are at the bound of the spec `engine`. The state comes from the generator of that bound. When the handover takes more than 10 seconds, the limit of the spec goes back to a team member with the numbers.

#### Steps for a person

1. Open the app on an account that never had hanji. macOS tells of a background item once. Quit the app. `launchctl print gui/$(id -u)/<label>` shows the job running.
2. Turn the item off in Login Items, end the holder with `launchctl bootout`, open the app. It says that the holder is switched off, and the switch is still off. This is tried first of all.
3. Restart the Mac, log in, do not open the app. The job runs. Open the app: the tabs are there, and no program ran before.
4. Start `claude` in a tab. It is logged in. Log out of the Mac and in again: no `claude` of before runs.
5. Update the app while an agent works. The agent works on, and its number in the Activity Monitor is the same.
6. Turn 다른 기기에서 열기 on, and leave the Mac alone for longer than the time after which it sleeps, once on its power adapter and once on its battery, without a device attached. It is awake on the first and sleeps on the second.

#### Values that were written from memory

Both were compared with their source on macOS 27.2.1 for this part. A program reads the pixels that the holder set: a test of the holder starts one that prints them (`crates/hanji-holder/tests/serving/messages.rs`).

| Value | Source |
| --- | --- |
| The size of a pseudo-terminal holds pixels beside the columns and the rows | `struct winsize` in the header `sys/ttycom.h`: `ws_xpixel` and `ws_ypixel` |
| Only a login shell reads `.zprofile` | `man zsh`: "If the shell is a login shell, commands are read from /etc/zprofile and then $ZDOTDIR/.zprofile" |

### Crates and unsafe

| Crate | Version | Licence | Pure Rust | For |
| --- | --- | --- | --- | --- |
| `rustix` | 1.1.7 | Apache-2.0 WITH LLVM-exception, Apache-2.0 or MIT | Yes, calls the libc of the system on macOS | The size, the foreground group, `setsid`, `TIOCSCTTY`, `IUTF8`, limits, signals, waiting for a child, `SCM_RIGHTS` |
| `nix` | 0.32.0 | MIT | Yes, calls the libc of the system | `openpty`, `kevent`, the user of a connection (`LocalPeerCred`) and the user database, without `unsafe` for the caller |
| `signal-hook` | 0.4.6 | MIT or Apache-2.0 | Yes | SIGTERM as a byte in a pipe |
| `serde` | 1.0.230 | MIT or Apache-2.0 | Yes | The types of messages, records and state |
| `postcard` | 1.2.0 | MIT or Apache-2.0 | Yes | The bodies of messages and the state |
| `serde_json` | 1.0.157 | MIT or Apache-2.0 | Yes | The records, which a person can read |

- The versions and the licences were read on crates.io on 2026-12-22. That each crate is pure Rust is from `pty/crates.md` and from memory, and its dependencies were not read.
- The holder has no `unsafe` of its own. `rust/lints.json` of `code-checks` sets `unsafe_code` to `forbid`, and a crate may hold no setting of its own. This decided the helper in place of `pre_exec`, `nix` for `kevent` in place of `rustix`, the pair of sockets for the handover, `caffeinate` in place of a call of the system, and that the name and the folder of a program are not asked for with `proc_pidinfo`.
- Two crates for the system stand side by side because neither is enough: `kevent` of `rustix` is `unsafe` and it has no `openpty`, and `nix` makes its ioctls through a macro whose functions are `unsafe` (`pty/crates.md`; the last is from memory).
- `portable-pty` and `pty-process` were not taken. The first types a newline and an end of file into the program when its writer is dropped, and the second takes a pair over only through an `unsafe` function (`pty/crates.md`).
- `IUTF8` is there for macOS in `rustix`.
- `tokio`, `mio` and `polling` were not taken. The rules allow no `async`, and `polling` registers through an `unsafe` function.
- The holder is one crate, `hanji-holder`, with a library and a program. The messages of its two sockets are a crate of their own, `hanji-protocol`, which the holder, the app program and the viewers of the tests use. Reason: both ends read and write the same types, so a change of a message that one end does not follow does not compile.

### Domains read

- `pty/`: whole. `creating.md` for starting, `TERM` and the shell. `the-end-of-a-child.md` for the replica, the order of reading and reaping, and closing. `reading-and-writing.md` for the loop and the partial writes. `size-and-foreground.md` for the size. `limits.md` for the numbers. `outliving-a-process.md` for the handover and the coalition. `between-two-processes.md` for the socket and the messages. `crates.md` and `defects.md`.
- `launchd-agents/`: whole. `installing.md`, `environment.md`, `running-at-an-interval.md` (`KeepAlive`, the 10 seconds between two starts), `updating.md`, `what-the-user-sees.md`, `privacy-and-security.md`. `against-a-timer.md` for `Instant`, which does not count the time of sleep, so that a viewer on a sleeping Mac is not closed as silent.
- `macos-root-helpers/README.md`, Installing a daemon.
- `quint/`: whole. `cargo-anneal/`: `README.md`, `what-a-proof-shows.md`, `rust-it-reads.md`, `examples.md`. `rust/README.md`, and `cargo-fuzz/README.md`.
- The five records of `experience/episodes/2026/12/` that are named above.

## The part `lisp`

The file names below are those of `domains/` and `experience/` of Home. "Reading" marks a conclusion that no run has shown.

### Decisions

#### The syntax and the core forms are a subset of R7RS Scheme, in files that end in `.scm`

- Reason: of the four Lisps that were measured, Scheme had the best result of GPT-4o, 76 against 60 to 66, and models fail in a language that they do not know mostly by syntax, up to 90 % of the failures (`lisp/language-models.md`). A grammar for editors and a mode exist for Scheme, and a dialect with its reader syntax can use them (`lisp/tools.md`). Scheme has lexical scope and one namespace from the start, so a command is passed by its name.
- Rejected: Emacs Lisp. The weaker models wrote it far worse, 26 to 40, and its two namespaces need a notation to pass a function (`lisp/language-models.md`, `lisp/language-design.md`).
- Rejected: Clojure, Fennel and Janet. No measurement of how models write them was found.
- Rejected: a syntax of our own. Four models passed 9 % of the tasks in two languages that they had hardly seen.
- Rejected: `[ ]` as another pair of parentheses, `#(` and characters. Each adds a second way to write what the language already writes, and the error names the first way.
- Cost: the measurements are of models of 2024. How well a present model writes this subset was not measured; [the section on checks](#how-it-is-checked) says how it is.

#### A property is a symbol that starts with a colon and stands for itself

- Reason: a node with five properties needs names at the place of the call, and eww, a tool in Rust that describes widgets in S-expressions, is used with attributes in its forms (`lisp/interface-as-data.md`). R7RS reads `:width` as a plain symbol, so the grammar of Scheme still reads the file.
- Rejected: `#:width` of Racket and Guile, which is not in R7RS.
- Rejected: properties as a quoted list. A wrong name would show only when the finished tree is examined, where the line is no longer known.

#### No value changes, and `set!` does not exist

- Reason: three things follow. A value of an evaluation is reached from that evaluation alone, so all of its values are dropped at once and no collector is needed. The view that a part or a command holds cannot change under it, which answers the bugs that Emacs has when Lisp changes state during redisplay (`lisp/interface-as-data.md`). No state lives in the Lisp, so a reload can throw the whole environment away (`lisp/changing-while-running.md`). The maintainer of Guile would leave variables and pairs that change out of a Scheme designed today (`lisp/language-design.md`).
- Rejected: `set!` on local names alone. A function that is kept from loading would then hold state that a reload loses and that points into the values of a later evaluation.
- Cost: a model that writes `set!` gets an error. The error names the replacement, and the first examples that an agent reads show `define-value`.

#### A form whose result R7RS leaves open gives `#f`

This holds for `when`, `unless`, `if` without an alternative, and `cond` and `case` without a clause that fits. A child of a node that is `#f` is left out.

- Reason: `(row (when shown (agent-list)))` is then a row without that child while `shown` is `#f`.
- Rejected: a value of its own that stands for nothing. The row above would end with an error of the kind `type`, because a child is a node, a list or `#f`.
- Cost: a `#f` that a branch gave cannot be told from the `#f` of a form in which no branch ran.

#### There are no macros

- Reason: the maker of Fennel lists macros last because they are seldom justified. A formatter cannot know how the body of a macro of a user is indented, and an editor that expands macros runs code of a file that is only looked at (`lisp/language-design.md`, `lisp/tools.md`). Without them each error stands at a form that the user wrote.
- Rejected: `syntax-rules`. It can be added later without a change of what a file means now, because `define-syntax` is an error today.

#### All names are resolved after reading and before running

- Reason: a misspelled name in a command that nobody has run yet is what a check without the app has to find. Without `eval`, `set!` and macros the names are all in the text, so the resolution is exact. Fennel gives its compiler the list of globals for the same end (`lisp/language-design.md`).
- Rejected: looking a name up when it is reached, as R7RS allows. The fault would show at the first press of the key.

#### A misspelled entry of a table is an error and not `#f`

- Reason: the view is a table, and `#f` for a wrong name would turn `(get tab :staus)` into an agent without a status, drawn without a word. The Workbook of Google asks that an unknown field be flagged (`configuration-languages/combining-and-checking.md`).
- Cost: a name that may be missing needs a third argument.

#### The interpreter walks a resolved tree in a loop, with a stack of its own

- Reason: a command waits for the holder while parts are built, so an evaluation must stop at any step and go on later. An interpreter that keeps its own stack can do that, and one that uses the stack of Rust cannot (`lisp/interpreter-in-rust.md`, piccolo). The same loop takes the depth of nested calls off the stack of Rust, so no recursion of a user can overflow it. A tree is enough: an optimized bytecode was only slightly faster in the one comparison in Rust, bytecode with checked access ran like the tree in the other, and access without checks needs `unsafe` (`lisp/interpreter-in-rust.md`). A maker of both kinds advises the tree while the language still changes.
- Rejected: bytecode, for the grounds above. The resolved tree is a private form, so a later change to bytecode touches no file of a user.
- Rejected: closures made from the tree. They were the fastest in the small test, 1.4 s against 2.1 s, but they call each other on the stack of Rust and cannot be stopped in the middle.
- Rejected: a crate. `steel-core`, `scheme-rs`, `spaik` and `sema` hold 190 to 382 places of `unsafe`, and `tulisp` is under the GPL (`lisp/rust-lisps.md`). `marwood` and `grift` have no `unsafe`; reading: their sources would have to change for the places of errors, the steps and the stopping, which was not tried. A user of Steel in Helix names the missing file and line as the first lack (`lisp/hosts.md`). An interpreter in this repository was also decided by the frame.

#### The reader and the tree are flat

- Reason: a parser of recursive descent needed about 2 to 3 MB of stack at 256 levels in a build without optimization, and a tree of boxes overflowed the stack when a row of 200,000 parts was dropped (the two records of `experience/` of 2026-12-18 on the parser and on the row). The reader keeps its open lists in a `Vec`, and a form is an index into one `Vec` of forms, whose drop is one loop. The limit of 256 levels then guards the later walks and the reader of the file, not the stack.
- Every walk over a value (`equal?`, copying out, writing into a message) keeps its own list of what is left to visit, and no type of the crate holds a `Box` of itself.

#### A value is a small `Copy` enum, and what is larger is an index into a store

- Reason: the lint of Rust forbids `unsafe`, `Rc`, `Arc`, `RefCell` and `Cell` (`code-checks/rust/lints.json`, `code-checks/rust/clippy.toml`), so neither counted pointers nor a collector with pointers can be written. safe-gc and grift show the form with an index and a store that is passed along (`lisp/interpreter-in-rust.md`). Counting would also leave cycles, which each `letrec` makes.
- The enum holds a boolean, a 64-bit integer, a decimal, a symbol by its number, the empty list, a function of the language by its variant, or a place in a store. A place names one of two stores: that of the configuration, which nothing changes after loading, or that of the present evaluation.
- Each evaluation owns its store. When it ends, the store is dropped, which frees each value in one step. No value of an evaluation is reached from outside: what leaves (arguments of an operation, values of the configuration, trees, errors) is copied into plain data of Rust that owns its parts.
- A place that the store does not hold is a failure of the module and ends the evaluation with an error. It cannot come from Lisp, and the fuzz target asserts that it never appears.
- Rejected: a collector. One step makes about one small value, so 1,000,000 steps make about 16 MB, which is the limit of memory. A collector would give back memory that the limit of steps already bounds.
- Cost: a command that makes much and drops it reaches the limit although little is in use. The values made while loading stay until the next reload, also those that nothing uses.

#### The limits are asked where the work is made

- Reason: a limit that was asked between the steps of a search let one step pass it ninety times over (the record of `experience/` of 2026-12-18 on a limit between steps), and Guile notices one large allocation late because it looks at the heap only after a collection (`lisp/limits-and-failure.md`).
- One value, the budget, holds the steps, the bytes and the depth that are left. The store has one function that makes a value, and it takes the budget and refuses before it reserves memory. The loop pays one step for each turn, and each function of the language that goes over data pays inside its loop. No function of the language gets a store or a list without the budget.
- 10,000 calls deep: Emacs stops at 1,600 to save the stack of C (`lisp/limits-and-failure.md`). Here a waiting call costs some tens of bytes of the counted memory, and a list of some thousand elements can be walked by a plain recursion.
- 100,000 steps for a part: the spec `tabs` allows 64 tabs, so half of the limit leaves about 780 steps for each row, and a row of the default list needs, by estimate, below 100. 1,000,000 for loading and for a command. 16 MiB and 4 MiB follow from the steps. Guile stops by default at 10 million bytes, and Racket at 30 MB. These numbers were chosen and not measured. The measurement below has a value at which they are lowered.
- Rejected: a limit of time. The same file would pass on one computer and fail on another, and `hanji check` could not promise what the app does.
- Rejected: Starlark's way of forbidding recursion. A program without recursion can still take too long (`configuration-languages/evaluation.md`), and the experience of `pleand` shows how a rule on recursion lets endless functions through and refuses the usual walk of a tree.
- A limit is not handled by `guard`, as `Interrupt::Stop` of tulisp is not (`lisp/limits-and-failure.md`), because a loop inside a handler would otherwise start again.

#### The Lisp runs in slices on the one thread of the app

- Reason: a function that blocks stops the editor in Helix (`lisp/hosts.md`), and an evaluation at its limit takes longer than a frame. The interpreter can stop at any step, so the loop of the app gives it 10,000 steps at a time and takes keys, output and frames in between. The design of `window` has one thread, and this keeps it.
- A key waits at most for the slice that runs, which is the cost that the design of `window` names.
- Which key has a command is a table of plain data, so the app decides without the Lisp whether a key is a binding. Where a key without a binding goes is the rule of `window`, and a key with Command never goes to a program. The last trees stay on the screen until new ones are ready.
- A part has precedence over a command: a command is set aside between two slices while parts are built. It can be, because each evaluation has a store of its own.
- One call of `sort` or `equal?` is not cut. Its longest time is one of the measurements below. When it is above 8 ms, these functions get a state that can be set aside too.
- Rejected: an evaluation in one piece, with a limit so low that it ends within a frame. The limit would then hold for loading as well, and would depend on the computer.
- Rejected: a thread for the Lisp. It would need copies of the view and of the trees, and the slices do without it.

#### A command waits for the answer of the holder, written as a plain call

- Reason: the frame says that a refusal is given to the Lisp as a value, and the holder is another process or another computer. A call that gives the answer is what a model writes without a guide. The interpreter stops the evaluation at the call and goes on with the answer.
- Rejected: callbacks and futures, which Helix needs (`lisp/hosts.md`), and which break the order of what a command does.
- Rejected: deciding in the app by a copy of the rules. The frame makes the holder the reference.
- Commands run one after another, so that `cmd+t` and `cmd+w` in a row do what they say in this order.
- A command waits for at most 15 seconds. The holder answers a start that does not come about with `start-timed-out` after 10 seconds, and a limit of 10 would end the command before that reason reaches it. The 5 seconds more are chosen and not measured.
- `send-text` does not wait. In the protocol of `holder` an input has no request number and is answered only when it is refused, so there is no answer to wait for. Rejected: waiting a while for a refusal, which would hold up every command that sends text.

#### A command ends when the window changes to another computer

- Reason: a tab number means a tab of one computer only. A command that read the number 3 on one computer would close the tab 3 of another. A command whose key was pressed before the change and that waits for its turn ends too, because the person saw the tabs of the other computer when they pressed the key.
- The question that `close-tab` waits on closes without an answer then, and the tab stays, because the answer would else act on the other computer.
- Rejected: leaving that question open over the tabs of the other computer.
- Cost: a command cannot go on across two computers.

#### The view names what the other specs name

- Reason: `:condition`, `:status` and `:kind` with their values are the words of `tabs` and `engine`, so an agent that reads one spec finds the same word in the view. `:message` is the message of the one record from which `tabs` takes the status. The other records of a terminal are not in the view, because `tabs` decides which of them counts.
- `:device` is one value, because a window shows one holder at a time. Rejected: a device in each tab. No tab of a second holder is ever in the view.
- An agent cannot send more than 2,049 bytes of message, the 2,732 bytes of base64 that `engine` takes. The cut at 1 KiB bounds what one tab adds to the view.

#### When the agents of tabs that came back start is an option

- Reason: `tabs` starts an agent when its tab is first shown, and a person whose agents work in tabs that are not shown needs all of them at once. `:start-agents` has two named values and not `#t` and `#f`, so that the line says what happens without the reference.
- Rejected: an operation that starts an agent. Loading may call no operation, so a configuration could not use it at the start of the app.

#### A part returns a tree, and the app draws it

- Reason: the frame sets this. With calls in each frame the Lisp runs in every frame, and a failing function leaves a half-drawn part. A tree that failed to build is dropped whole (`lisp/interface-as-data.md`).
- The parts are built when the view or a value of the configuration changed. When a configuration comes into force, the window shows the trees that were built while it was checked, and the parts are built again only when the view or a value changed meanwhile. Comparing trees is not needed for a right picture, only for speed (`lisp/interface-as-data.md`), so the new tree takes the place of the old one, and `window` decides what it draws again.
- A tree holds data alone: `:on-click` names a command and its arguments. No function has to outlive its evaluation, and two trees can be compared.

#### There are three parts and not one function for the window

- Reason: each part is an evaluation of its own with its own limits, so a fault in the agent list leaves the tab bar and the keys. The author of the Steel integration asks the same of plugins (`lisp/limits-and-failure.md`). The user who changes the list writes the list alone.
- Rejected: one function for all. One fault would take the whole look of the user.
- Rejected: parts with names of the user's own. A function does the same, and a part of the user has no default that could stand in for it.

#### Nodes are made by functions that check their arguments

- Reason: the error then stands at the line where the property is written, and `hanji check` finds an unknown kind as an unknown name. The question what the app does with a node that it does not know has no case left.
- Rejected: a quasiquoted list that the app examines. It is Reagent's and eww's form, and its fault is found where the line is gone.

#### No size of a node depends on its text

- Reason: the specs `tabs` and `window` promise that a change of a status or of a name moves nothing around it. A row that is as wide as its text would break this in the first list that a user writes. A text without a width shares the space that is left over.
- Rejected: a property that measures the text. The Lisp would have to ask the fonts, and the tree would no longer be data.
- Cost: a column that is as wide as its longest name cannot be written.

#### The two commands for Claude Code are functions of the app

- Reason: the spec `tabs` ships a start command that carries a hook, and the hook names the `hanji-holder` that the app installed outside the bundle. The default configuration may use only names that a user has, so the app offers the two lists through the functions `claude-command` and `claude-resume-command`. Their results are the values of the options `:new-tab-command` and `:new-tab-resume-command` in the default configuration.
- Setting another command takes the resume command away, because `claude --resume` in a tab of another agent would start the wrong program.

#### Without a setting a new tab runs Claude Code in the home folder

- Reason: hanji is made for agents, so the first start shows one. On a computer without Claude Code the first start shows the text of the spec `tabs` for `command-missing`, which says what to do.
- Rejected: the login shell in the home folder. It starts on every computer, and the tab holds no agent until the user writes a configuration.

#### A failing part is replaced until the next reload

- Reason: Emacs takes a failing function off its hook (`lisp/limits-and-failure.md`). Trying again with each change would repeat the cost and the message, and the look would change back and forth.
- Rejected: keeping the last tree of that part. It would show statuses that are no longer true.
- Cost: one title that a part cannot take costs the look of that part until the user reloads. `hanji check` draws awkward views beforehand for this reason.

#### The app keeps a copy of the last configuration that worked

- Reason: a user whose file was broken while the app was closed would otherwise start with the default keys and look, and new tabs would open in the default folder with the default command. No host that was read goes back to a working definition by itself (`lisp/limits-and-failure.md`), so there is no example to follow.
- The copy is the text of the files, in `~/Library/Application Support/hanji/`, written to a new name and renamed.
- Rejected: the default configuration alone at the start, for the ground above.

#### A reload evaluates all files anew, on top of the default configuration

- Reason: loading one file again leaves deleted definitions and old closures behind, and starting code runs twice (`lisp/changing-while-running.md`). With all state outside the Lisp the whole can be thrown away. Effects are not allowed while loading, so nothing runs twice.
- The new configuration is loaded and drawn once beside the old one, and takes its place between two commands. Both are held at that moment, at most 16 MiB each by the limit.
- `defvar` and `defonce` keep a value also when its text was edited, and the edit does not show (`lisp/changing-while-running.md`). Here an edited first value wins, because an agent that edits a number and sees nothing change will look for the fault elsewhere.

#### The files are named by `load` from `init.scm`

- Reason: the order of evaluation is in one text, and a file that lies in the folder has no effect by itself. All files share one environment, as in Emacs, where a plain search finds each definition (`lisp/language-design.md`). Setting a thing twice is an error, which takes away the collisions that a shared environment brings.
- Rejected: all files of the folder in the order of their names. A copy such as `init copy.scm` would be read.
- Rejected: modules with `require` and `provide`. A configuration is written by one side, and `load` can stay when modules come.

#### The errors are for an agent, the notice is for the user

- Reason: an agent needs the file, the line, what was expected and a way to see the result in the running app (`lisp/language-models.md`). With the socket API left out, that way is the log: the agent saves, the app applies, the log says what happened. The window speaks Korean by `disciplines/design/content.md`, and gives the place so that the user can hand it to the agent. A notice lies over the lowest row, where a coding agent asks, so a click takes it away.
- `hanji names` is made from the table of functions of the crate, so the reference cannot differ from the language. Pi ships its documents with the program for the same reader (`lisp/language-models.md`).

#### The formatter sets the indentation from the parentheses, and nothing repairs parentheses

- Reason: indentation from parentheses never changes the meaning (`lisp/tools.md`). A repair from the indentation moved keys out of a map and broke code whose parentheses had been right, and the author of the best-known repair no longer uses it with recent models (`lisp/language-models.md`). The error for a lost `)` uses the form that starts in the first column, as Elm does (`language-implementation/error-messages.md`).
- The formatter keeps the breaks of lines, as cljfmt and fnlfmt do, so an agent's edit gives a small difference.
- Rejected: `schemat`. It takes `[]` and `{}`, which this language refuses, and a second reader could read a file in another way than the app.
- No language server is built. The files are Scheme for an editor, and `hanji check --json` gives the errors with their start and end.

#### A form from another program is left out, and its place is the queue

- Reason: the frame leaves the socket API out, and the sender of a form could do all that the Lisp can (`lisp/changing-while-running.md`). The maker of the Clojure tools calls evaluating in the running program the part that matters for an agent (`lisp/language-models.md`), so the place is kept: an evaluation is a value with a kind, a budget and a table of what it may call. A sent form would be a fourth kind in the queue of the commands. Nothing else has to change, and nothing is built for it.

#### Settled while the scenarios were reviewed

- The arguments of a call and the first values of a `let` are evaluated from the left to the right. Reason: a reader expects the order of the text, and commands run in the order of their keys on the same ground.
- An integer of a file that does not fit into 64 bits is an error. Reason: it follows from the sum that does not fit.
- The name in a table is a symbol that starts with a colon, and one that stands twice in a call of `table` is an error. Reason: every table of the spec has such names, and the configuration sets each thing once.
- `sort` keeps the order of elements that it does not tell apart. Reason: two rows of the agent list would else change places without a change of the tabs.
- Of more than 8 waiting calls an error keeps the 8 nearest to the failure. Reason: they lead to it.
- What `error` and `raise` give to an error that ends an evaluation takes at most 64 KiB. Reason: it is the number for a value of the configuration and for a text for the log.
- While the holder is lost the view keeps the tabs and the statuses that it told last. Reason: the window shows the last rows meanwhile.
- A line end in `send-text` goes to the program as the key Enter does. Reason: the text is typed input, and the byte 0x0A would give the prompt of an agent a new line and not send it off.
- `bind-key` and `unbind-key` on one key in the files of the user are an error of the kind `duplicate`. Reason: the order of the files then decides nothing.
- When the part `:agent-list` or `:tab-bar` of the default configuration fails, its place stays empty and the rest of the window is drawn. Reason: each part fails by itself.
- A refusal that is not the result of its command is in the log alone. Reason: the app cannot tell a refusal that the command meant to pass over from one that it forgot.
- The notice of a configuration takes the place of the one of an earlier configuration that failed. Reason: the place that the earlier one names is no longer the state.
- While the default configuration is chosen, a saved file and `reload-configuration` put nothing into force, and the choice ends with the app. Reason: the choice holds whatever the files of the user hold, and the item and the argument can be used again at each start.
- `hanji format` writes the file to which a symbolic link points. Reason: a file in the place of the link would cut the configuration from its repository.
- `hanji format -` gives back a text that it cannot read as it came. Reason: an editor that puts the output in the place of its text would else be left with an empty one.
- `string-downcase` gives `σ` for a capital sigma at the end of a word too, where the lowering of the standard library of Rust gives `ς`. No reason was recorded.
- A command has 1,024 arguments at most. Reason: the holder takes no more, and the fault is then told at the value in the file and not by a tab that does not open.

### How it is checked

| Requirements | Check |
| --- | --- |
| The notation, the core forms, scope, tail calls, numbers, tables, the functions on values | A table of expressions with the results that R7RS gives, as a test. The same expressions go to `marwood`, a Scheme in Rust that is a dependency of the tests alone, and the places where the two differ are the ones that the spec names |
| Names known before running, forms of another Lisp, things set twice, places of errors | A test for each scenario, and a snapshot of the text of one error of each kind |
| No text ends the app, the limits, the deep values | The fuzz target `evaluate`: a list of forms made from the table of functions with arguments of the kinds that each takes. It asserts that the evaluation ends, that the counted steps, depth and bytes never pass their limits, that the internal failure of a missing place never appears, and that the configuration held afterwards is the one before, compared as its debug text. A stand-in answers the functions of the app. A generator that does not follow the kinds gave 65 accepted programs of 2,308 (`experience/`, 2026-12-18) |
| The notation, nesting and size of a file, formatting | The fuzz target `read`: bytes are read, formatted, read again and formatted again. It asserts that the words, the strings and the comments are the same in the same order, because `hanji-lisp` gives out no forms, and that the text is the same the second time |
| The stack | Both targets run with the address sanitizer, because without it a stack overflow leaves no input behind (`cargo-fuzz/sanitizers-and-outcomes.md`), with `-timeout=60 -rss_limit_mb=2048`. The time is 60 s and not 5 s because libFuzzer measures it on the clock and one input of `evaluate` runs up to five evaluations, each to its 1,000,000 steps: one such evaluation took 1.9 s of processor time with the sanitizer on an Intel computer, and the limit of 5 s ended a run on a loaded computer for an input that breaks nothing. The memory is 2,048 MiB because the limit counts that of the sanitizer, with which `evaluate` held 865 MB. `evaluate` starts itself again with `MallocLargeCache=0`, because the allocator of macOS else keeps large pieces of freed memory, 256 with 987 MiB in one look, and the limit of a run counts them. A test reads the file of one long row and compares the deep values on a thread with a stack of 256 KiB, in a build without optimization |
| What a budget lets through | A proof with cargo-anneal over 64-bit integers: `fits(used, cost, limit)` is true exactly when the sum is at most the limit without wrapping, and `after(used, cost)` is then that sum. The two functions take and give integers and booleans, which its Profile v1 reads (`cargo-anneal/rust-it-reads.md`) |
| What each kind of evaluation may call | A proof with cargo-anneal of `allowed(kind, group)` over two enums without fields: a part and loading reach no operation that changes something outside. It covers the function and not its callers, which a test checks by calling every name in every kind |
| Failure, reloading, waiting commands, the kept copy, the menu item | A Quint model of the runtime: configurations by number, a queue of two commands, an answer that comes, comes late or never, a window that changes to a second holder, and files that work, fail to load or fail to draw. Its properties: a configuration that works is always in force; a command never sees two configurations; a file that fails never comes into force; a replaced part stays replaced until a configuration comes into force; the tabs change only by an operation of a command; a command names no tab that another command opened; no operation of a command reaches another holder than the one that the window showed when its key was pressed. Each safeguard has a constant that turns it off, and the model without it has to break its property. Its traces are replayed against the runtime with a holder of the tests |
| Operations and refusals | Tests with a holder of the tests that accepts, refuses, gives up a start after 10 seconds, refuses an input afterwards, answers late and never answers |
| The view | A test that feeds the app each state and kind that `engine` reads and each condition of `tabs`, and compares the table; one with a message of 600 Hangul syllables; one that changes from the holder of the tests to a second one with other tabs |
| When agents start | A test that starts the app with three tabs that are `off`, once with each value of `:start-agents`, and counts the starts that the holder of the tests is asked for |
| The files, links, saving | Tests on a temporary folder with a real watcher: a write, a rename over the file, a link to another folder, three files in 150 ms |
| The default configuration | A test loads it and checks that every default key and command of the spec `tabs` is there, builds its parts for the views of `hanji check` and compares the trees with snapshots, reads the steps and the bytes against half of the limits, and runs each of its commands with a holder of the tests. The build of the app fails when the default does not pass |
| `hanji check`, `names`, `format`, `write-default` | Tests that start the program and read its output and its end code |
| Typing while the Lisp runs, notices, clicks, colours, the menu item | A test of the loop of the app that counts what it handles between two slices, and a step that a person carries out in the running app: save a file with a lost `)` and see the notice, type into the agent and see the letters, correct the file and see the notice go, pick the default configuration in the menu and see the default look with the same tabs |
| The size of a node | A test that builds the default list with each status and with names of 0, 10 and 80 letters and compares the boxes that the layout of `window` gives |

Measurements, each with what follows from it:

- The time of an evaluation at each limit, on the Apple M4, in a release build: `cargo run --release --example limits`. When a part at 100,000 steps takes more than 50 ms, or a command more than 500 ms, the limit is lowered in the spec. The same run gives the time of a slice of 10,000 steps, which is lowered until it is below 4 ms, and of the longest single call of `sort`, `equal?`, `append`, `string-append` and `string-upcase`. Measured on 2026-12-23 on an Apple M4 that was busy with other work, with the shortest of 20 runs for each slice: a part at its limit took at most 21 ms and a command at most 111 ms, so no limit was lowered. A slice in which no single call went past 10,000 steps took at most 3.6 ms. A single call is not cut by a slice: `sort` took 0.3 ms in its longest slice, `equal?` 3 ms, `append` 4 ms and `string-append` 0.3 ms. Of a text of 7.8 MB, `string-upcase` took 0.3 ms and `string-downcase` 0.8 to 0.9 ms when it held ASCII alone, and 29 to 128 ms and 39 to 168 ms when it held no ASCII.
- The memory of the app with the default configuration: `footprint -p <pid>` with 11 tabs, with the Lisp and with parts that are fixed in Rust. The aim is a difference below 3 MB.
- How well a model writes the language: twenty tasks, such as an agent list that puts the blocked agents first, given to a model with the output of `hanji names` and the default files, and judged by `hanji check` and by the tree. It was not run, and the names in the code were fixed without it. A name that is guessed wrongly in several answers is changed or added to the table of answers.

#### Values that were written from memory

Each was compared with its source on 2026-12-23, after the code was written, and agrees with it.

| Value | Source |
| --- | --- |
| The order of the arguments of the functions on lists | [SRFI 1](https://srfi.schemers.org/srfi-1/srfi-1.html) |
| The order of the arguments of the functions on strings | [SRFI 13](https://srfi.schemers.org/srfi-13/srfi-13.html) |
| The arguments of `string-trim` and of `sort` | The reference of Racket |
| A symbol may hold letters outside ASCII, and `string->number` gives `#f` for what is no number | R7RS |

### Crates and unsafe

The Lisp is two crates and a part of the app, without a dependency that evaluates: `hanji-lisp` (the reader, the resolver, the interpreter, the formatter), `hanji-lisp-rules` (what fits into a budget and what each kind of evaluation may call, over numbers and enums without fields, so that cargo-anneal reads it), and the part of the app that holds the operations, the three parts, the files and the slices. `hanji-lisp` knows nothing of tabs: the app gives it a table of functions, each with its name, its arguments and the evaluations in which it is allowed.

| Crate | Version | Licence | Pure Rust | For |
| --- | --- | --- | --- | --- |
| `notify` | 9.0.1 | CC0-1.0 | Rust that calls FSEvents of macOS through `objc2-core-services` 0.3 | Noticing that a file changed. Its callback comes on a thread of the crate, which puts the path into a channel. The alternative is to ask for the time of each file every second, which wakes an app at rest |
| `serde`, `serde_json` | 1.0.230, 1.0.157 | MIT or Apache-2.0 | yes | `--json` |
| `marwood` | 1.0.0 | MIT or Apache-2.0 | yes, without `unsafe` | Tests alone |
| `cap` | 0.1.2 | MIT or Apache-2.0 | yes, with `unsafe` | Tests alone. It counts what an evaluation and a refused file hold, as in the part of the spec `engine` |
| `libfuzzer-sys`, `arbitrary` | 0.4.13, 1.5.0 | MIT or Apache-2.0, the first with NCSA | the first builds the C++ of libFuzzer | Fuzz targets alone |

- `unsafe`: none in either crate. `notify` holds its own.
- The versions and licences are those of crates.io on 2026-12-22. The crates are built in these versions (`Cargo.lock`, `crates/hanji-app/fuzz/Cargo.lock`), but for `marwood`, which is in no manifest: the comparison with it was not built.
- A link into another folder is followed by watching the folder of its target too, because FSEvents tells of the folder that it watches. A test with a real watcher changes the file behind a link, and the app applies it (`crates/hanji-app/tests/configuration/disk.rs`).

### Domains read

- `lisp/`: every file. The decisions rest on `language-models.md`, `language-design.md`, `interpreter-in-rust.md`, `limits-and-failure.md`, `interface-as-data.md`, `changing-while-running.md`, `hosts.md`, `rust-lisps.md` and `tools.md`.
- `language-implementation/`: every file. The decisions rest on `error-messages.md`, `formatters.md`, `parsers.md` and `testing.md`. The files on types bear on no decision, because the language has no types that are checked before running.
- `configuration-languages/`: every file. The decisions rest on `evaluation.md` and `combining-and-checking.md`.
- `rust/`, `quint/`, `cargo-anneal/`: every file. The checks rest on `quint/with-rust.md`, `cargo-anneal/rust-it-reads.md` and `cargo-anneal/examples.md`.
- `cargo-fuzz/`: `README.md` and `writing-a-target.md`, and parts of `sanitizers-and-outcomes.md` and of `running.md`.
- Four records of `experience/episodes/2026/12/` of 2026-12-18: the parser of recursive descent, the row of 200,000 operators, the limit between steps, and the approved sentence on recursion.

## The part `tabs`

Domain files are named by their path under `domains/` of Home. "Trial" is a run of 2026-12-22 with Claude Code 2.1.354 on macOS, described under How it is checked.

### Decisions

#### The holder keeps every value of a tab, and the viewer keeps only what it shows

The holder keeps the order, the given name, the folder, the two commands, the session, whether the drawer is open, and whether a `done` was seen. A viewer keeps which tab it shows and which terminal has its keyboard.

Reason: two viewers must agree on the first group. An open drawer takes rows from the agent terminal, and a terminal has one size, so viewers that differ on the drawer would fight over the size.

Rejected: the open drawer as a value of each viewer, for that reason. The shown tab as a value of the holder, because a second computer would pull the first away from what it reads.

#### Every request that can be refused has a named result, and an opening is one step

An opening checks the limit and starts the program, with the checks of the spec `holder`, before the tab is added. No viewer sees a tab without a terminal. The reasons for which a start fails are the results of the spec `holder`. `shell-not-started` and `start-timed-out` are among them, since the holder looks the program up through the login shell of the user, and `no-memory`, since each terminal has an engine. This spec has the text for each, once for a new tab, once for a tab that exists and once for a drawer.

Reason: Claude Code in another folder than the set one works on the wrong files, so an opening does not fall back to the home folder.

Rejected: a tab that opens and shows the error in itself. It would leave a dead tab to close after each failure. A tab that already exists does show the error in itself, because its place, name and session are worth keeping.

#### There are at most 64 tabs

Reason: macOS gives 511 pseudo-terminals to the whole system by default (`pty/limits.md`). 64 tabs with their drawers take at most 128, a quarter. The Mac that hanji is first built for has 11 tabs open.

#### The default name is the title of the agent, without its leading symbols

Reason: Claude Code sets a title that sums up the first prompt ([Manage sessions](https://code.claude.com/docs/en/sessions.md)), so a tab says what it is about before a person names it. The folder says nothing, since every tab opens in the same one. Leading symbols are taken off so that a changing mark at the start of a title does not change the row.

Rejected: a number, which says nothing and repeats the place. The status in the title, which OSC 7501 gives.

Not checked: which symbols Claude Code puts at the start of its title today.

#### A given name has at most 80 characters

Reason: the longest of the 11 names of the tabs on that Mac has 46.

#### `cmd+w` closes what has the keyboard, and the holder asks when work would be lost

Reason: `cmd+w` in the drawer is most likely meant for the drawer, and a wrong guess there costs one more press. The question is decided in the holder, because the status can change between the press and the closing, and a second viewer must meet the same rule. An agent that rests is closed without a question: its conversation is saved by Claude Code and can be reopened, and a question at every closing is pressed away without reading.

Rejected: always asking, never asking, and a question that the app decides alone.

Cost: an agent that reports no status is asked about each time.

#### Escape and Command with Return answer the question before closing

Escape does what `취소` does, and Command with Return what `닫기` does. Return alone answers nothing. The spec `window` holds the same two keys for the question before a paste of several lines, and that an open question takes every other key.

Reason: what `닫기` does is not undone, so a Return that was meant for the agent must not do it.

Rejected: Escape alone, with which `닫기` has no key. Return for the button that acts.

Cost: a person who presses Return sees that the question stays.

#### A tab whose agent ended stays

Reason: what the agent left on the screen says why it ended, and the drawer shell may still run a command.

Rejected: closing the tab, which ends the drawer shell and hides the reason of a crash.

Cost: an agent that ended on the alternate screen leaves what stands on the main screen, by the spec `engine`, and not its last picture.

#### The drawer opens with `cmd+j`, and `cmd+shift+j` moves the keyboard

Reason: Visual Studio Code opens and closes its lower panel with `cmd+j` on macOS. A key with `cmd` sends no byte to a program, and the key is pressed with one hand without shift.

Rejected: `ctrl` with the backquote, which a program in the terminal can receive. A second meaning of `cmd+j` that moves the keyboard when the drawer is open, because the key would then not close the drawer in one press.

Not checked: the key of Visual Studio Code, which is written from memory, and whether a program of that Mac takes `cmd+j` for the whole system.

#### The drawer makes the agent terminal smaller and does not cover it

Reason: a coding agent asks at its lower edge, so a drawer over that edge would hide the question. The shell gets 40 percent, and the agent keeps the larger part.

Cost: the agent draws itself again at each opening, because a new size sends `SIGWINCH` (`pty/size-and-foreground.md`).

#### The drawer shell starts in the folder of the tab, not in that of the agent

Reason: the folder in front changes with each tool that the agent runs, since the holder can only ask for the foreground process (`pty/size-and-foreground.md`), and a directory given by OSC 7 can be set by any text that is shown (`terminal-emulation/osc.md`). The folder of the tab is always the one that the person expects.

#### A shell that fails within 2 seconds of its start keeps the drawer open

Reason: a drawer that opens and closes at once hides the error of a broken startup file.

#### The list keeps the order of the tabs

Reason: `cmd+1` to `cmd+9` name places. A list sorted by status would change what each key does while the person reads it.

Cost: with more tabs than the list shows at once, a waiting agent can be out of view until the person scrolls.

#### Only a row that asks for the person has a text

Reason: one look finds the rows with words when the others have none. The marks differ in shape, so that color is not the only sign.

Rejected: the message (`msg`) of the report in the row. It repeats what the tab shows and takes the space that makes a waiting row stand out. The configuration can show it, since the holder hands it on.

#### A `blocked` record of a helper decides over the main record

The engine keeps every record, and this spec chooses the one that the row shows. The kind and the message of a tab come from that same record, so that the message that the configuration reads belongs to the status beside it.

Reason: the specification of OSC 7501 allows a program that is `idle` or `working` while one of its workers is `blocked`, and leaves the choice to the terminal (`terminal-emulation/agents.md`). A blocked helper needs the person. A failed helper does not, since the main agent goes on.

#### A `done` is seen after 1 second in a window in front, and `blocked` is not cleared by looking

Reason: `done` means that the result was not seen yet, and the terminal decides when that ends (`terminal-emulation/agents.md`). One second keeps the marks of tabs that are only passed with `cmd+shift+]`. `blocked` stays because looking does not answer it. A second `done` in a row is not new, because Claude Code can send two for one turn (`terminal-emulation/agents.md`).

#### An agent continues its session after a restart, by the session that a hook of Claude Code reports

`claude-command`, the start command that hanji ships for Claude Code, passes `--settings` with a `SessionStart` hook. The hook calls `hanji-holder report`, a word of a program that is there and no fifth program, since the spec `window` gives the bundle four. It reads the session from its input and hands it to the holder in the message `session`, with the secret that the holder put into `HANJI_AGENT_SECRET`. `claude-resume-command` adds `--resume {session}` and the same `--settings`. The spec `lisp` gives both to a configuration as lists of arguments.

Reason: the tool in use on that Mac now, herdr, records a Claude Code session for each of the 11 tabs with a `SessionStart` hook, so starting anew would lose something that exists. The hook names `startup`, `resume`, `clear`, `compact` and `fork` as its causes ([Hooks](https://code.claude.com/docs/en/hooks.md)), so the session is right after `/clear`. Claude Code does not restore `--settings` and other flags on a resume ([Manage sessions](https://code.claude.com/docs/en/sessions.md)), so the resume command is a full command of its own. Trial: a hook given with `--settings` ran, received the session, and saw a variable of its environment.

Rejected:

- OSC 7577. Support in Claude Code and in Codex is requested and open (`terminal-emulation/agents.md`), and the number does not occur in the program of Claude Code 2.1.354. It would also need a token and a check in the engine for a report that no agent of the team sends. When an agent sends it, its report can fill the same resume value.
- `--session-id` with a session that hanji chooses. After `/clear` it would bring back the conversation that the person left.
- `--continue`. All tabs share one folder, so all of them would open the same conversation.
- `--resume` without a session, which leaves the person to find each conversation in a list.
- The files in `~/.claude/sessions`, for which no document was found.
- A hook in the settings of the person, as herdr does. It changes a file that is not hanji's and runs in every other terminal too.
- A sequence that the hook writes to the terminal. A hook has no controlling terminal, and Claude Code passes on only OSC 0, 1, 2, 9, 99, 777 and `BEL` ([Hooks](https://code.claude.com/docs/en/hooks.md)).

Cost: hanji ships a command that depends on the hooks of Claude Code. When they change, a tab starts a new conversation, and nothing else breaks. An agent without such a command starts anew.

#### A session is tried once, belongs to one tab, and is dropped when the person ends the agent

Reason: Claude Code deletes a conversation after 30 days by default, and two terminals that continue one conversation write into one file, from which messages can be missing later ([Manage sessions](https://code.claude.com/docs/en/sessions.md)). Trial: `--resume` with an unknown session printed `No conversation found with session ID` and ended with 1. Trying once keeps a tab from failing at each start. A start that fails before the program runs says nothing about the session, so the tab keeps it. The 5 seconds before the end of the holder are there because a shutdown ends the agent before the holder, and the specification of OSC 7577 names the same case and calls a second or two enough.

Not checked: the exit status of Claude Code when the person leaves it or the computer shuts down. If it is not 0 on leaving, Enter continues the conversation that was left.

#### After a restart of the computer an agent starts when its tab is shown

Reason: a resumed agent waits at its prompt, so starting it early gains nothing for a person who is not looking, and 11 agents that start together compete for the computer while Claude Code waits only 2 seconds for the answer on OSC 7501 (`terminal-emulation/agents.md`).

Cost: a tab that is not shown runs no agent, so its scheduled tasks and its remote control do not run. A person who needs them sets the option `:start-agents` of the spec `lisp` to `:at-once`, and the app then asks the holder to start each agent when it starts itself, and when it attaches to a new holder after the one before ended.

Rejected: all at once as the default, for that load.

#### hanji speaks Korean alone

Reason: `disciplines/design/content.md` of Home sets Korean for the screens of a product, and the users are the team. The drawer is `서랍` in every text. Values stand after a colon, so that no particle depends on them.

Rejected: Korean and English side by side, which doubles each text for no known reader.

#### Settled while the scenarios were reviewed

- A viewer that asked for a new tab shows what it showed before until the start command runs, for 10 seconds at most and without a sign of waiting. Reason: the program starts before the tab is added, and a second key waits for its turn and then runs.
- A closing that is refused while a question is shown is asked after that question got its answer, one at a time. Reason: no request of the person is lost.
- The question goes when its tab closes meanwhile. Reason: the field for a name goes in the same way.
- `열린 탭이 없어요` with `새 탭` shows whenever there is no tab, also while the first one still starts or could not be opened. Reason: it follows from the window after the last tab closed.
- A viewer that showed no tab shows the first one that another viewer opens. Reason: the text would be untrue otherwise.
- An app that never showed a tab, or whose last one is gone, shows the first tab, and an app whose window is opened again shows the tab of before. Reason: it follows from the app that starts again.
- A name or a title of spaces and characters without a visible form counts as none. Reason: a name of spaces alone counts so already. Such a character inside a visible name stays, since emoji are joined with one.
- A title holds after its program ended, until the next program sets one. Reason: a tab that comes back after the holder ended keeps its name in the same way.
- Enter on a name that was not changed changes nothing. Reason: the person gave no name, and the tab goes on following its agent.
- While a name is edited, no key reaches a terminal or runs a command. Reason: the tab and the typed name are kept.
- The kinds of `blocked` share one mark. Reason: the text of the row tells them apart, so color is not the only sign.

### How it is checked

| Requirements | Check |
| --- | --- |
| The tab and its terminals, opening, the first tab, moving, closing, the last tab, `ended` and `off`, the drawer shell, the session, two viewers | The Quint model `tabs`, and a replay of its traces against the rules in Rust |
| Names, the results and their texts, the rows of the drawer, the status of a tab, seen and repeated `done`, the refusal of a session | Tests of functions without a process, with a clock that the test sets |
| The folder of a new tab, each result of a start that failed, the end of a program, a shell that fails at its start | Tests against a real holder with small programs in place of the agent |
| The tabs after the app, the holder and the computer ended | A test that kills a real holder with `SIGKILL` and starts another on the same folder. The restart of the computer is carried out by a person |
| The keys, the keyboard between two terminals, the edited name, the text of each row and its accessible name | Tests that send key events to the app and read its accessibility tree |
| A change of status moves nothing | A test that reads the boxes of the rows in each status |
| The commands for Claude Code | A step with the real program, below |

#### The model `tabs`

The state holds the tabs in their order, and for each tab its agent terminal, its drawer shell, its condition, whether the drawer is open, its session and whether its `done` was seen. Beside it are the set of living terminals, the set of terminals that are being ended, and the saved copy of the tabs. The steps are each request of a viewer, the end of a program, a report of a status or a session, the end of the holder at any moment, and its start. The bounds are 3 tabs, 2 viewers and 2 sessions.

It states these properties of every state:

1. A tab has exactly one agent terminal and at most one drawer shell.
2. A living terminal belongs to exactly one tab or is being ended. Closing therefore leaves no program without a tab.
3. A tab that is `running` has a living agent terminal, and one that is `ended` or `off` has none.
4. An open drawer has a shell, or shows one that failed at its start.
5. No two tabs have the same session.
6. No request without a confirmation ended an agent that was `working` or `blocked` or had no status, or a command in a drawer.
7. A refused request left the state as it was.
8. A tab that was closed is in no later state, also after the end of the holder.
9. After the start of a holder every tab is `off`, and no terminal lives.
10. One start of the agent follows any number of requests to start it at the same time.

Each safeguard has a constant that turns it off, and the model must then break its property: the confirmation, the check for a second first tab, the taking of a session from the other tab, the saving before the answer, and the joining of a start that is under way. A run that opens, closes, ends and restores shows that the model is not stuck. TLC searches every state within the bounds of the module `tabsThatAreLookedAt`, and those of `tabsWithDrawers` and `tabsWithSessions` for 15 minutes, in which it does not end (`quint/README.md`).

#### The proof

cargo-anneal covers two functions on small numbers, which its Profile v1 reads (`cargo-anneal/rust-it-reads.md`): the rows of the drawer (the two parts sum to the whole, and each has at least 1 row from 2 rows on), and whether a number is a place among the tabs. The list of the tabs itself stays with the model and the tests. So does the choice whether a closing asks, since it takes a status that may be missing, and the profile reads no `Option`.

#### Steps for a person

1. With the real `claude`: open two tabs, start a conversation in each, enter `/clear` in the second and write one line, then restart the computer and start hanji. Both tabs are there, the first shows its conversation and the second the one after `/clear`.
2. Look at the list with 11 tabs, of which two wait, from arm's length and in a picture without color. The two rows are named within one look.
3. Open the drawer while Claude Code shows a question. The question is still in view.
4. Press each default key once with the Korean input source on. Each does what the table says.

#### The trial

In an empty folder, without the variables of herdr and Claude Code in the environment:

- `claude -p "/usage" --settings '{"hooks":{"SessionStart":[…]}}' --output-format json` ended with 0 at a cost of 0. The hook received `session_id`, `transcript_path`, `cwd`, `hook_event_name` and `source` (`startup`), and saw the variable that the caller set.
- `claude --resume 00000000-0000-4000-8000-000000000000 -p "/usage"` ended with 1 and `No conversation found with session ID`.

This was print mode. The hook in an interactive session and after `/clear` was read in the documentation and not run.

#### Values that were written from memory

The first two were compared with Unicode 18.0 after the code was written. The tables in `crates/hanji-holder/src/tabs/characters.rs` agree with it, with the blank of Braille, U+2800, added to the characters without a visible form. `/resume` was not run in an interactive session.

| Value | Source |
| --- | --- |
| U+2066 changes the direction of text | The data files of Unicode, `Bidi_Control` |
| Which characters have no visible form | The data files of Unicode, `Default_Ignorable_Code_Point` |
| `/resume` of Claude Code brings an older conversation into a session that runs | [Manage sessions](https://code.claude.com/docs/en/sessions.md), and a run in an interactive session |

### Crates and unsafe

| Crate | Version | Licence | Pure Rust | For |
| --- | --- | --- | --- | --- |
| `unicode-segmentation` | 1.14.0 | MIT or Apache-2.0 | yes | Counting the characters of a name |

- The leading symbols of a title need the general category of a character. A table of the ranges, made from the Unicode data, does this without a second crate.
- The rules of the tabs need no `unsafe`. They call no system function and take the results of a start from the part of the holder that starts programs.

### Domains read

- `terminal-emulation/agents.md`: the states, their lifetime, helper records, the repeated `done`, the 2 seconds of Claude Code, the state of OSC 7577.
- `terminal-emulation/osc.md`: titles and OSC 7.
- `pty/size-and-foreground.md`: the size, the foreground process and its folder.
- `pty/limits.md`: 511 pseudo-terminals.
- `pty/the-end-of-a-child.md` and `pty/defects.md`: programs that outlive a closing, and why the holder counts a terminal until its program ended.
- `pty/outliving-a-process.md`: what a restart ends.
- `quint/README.md`, `cargo-anneal/rust-it-reads.md`: what the model and the proof can state.
- `claude-code/README.md`: read whole. It holds no fact on resuming, so the documentation of Claude Code was read for it.

## The part `window`

### Decisions

Paths of domains are relative to `domains/` of Home. "Not measured" marks a number that no run has shown yet.

#### The app is two programs: one in Swift that calls macOS, and one in Rust that decides

- The window program, `hanji`, is written in Swift. It is the program that macOS starts from the bundle. It makes the window and the menu, takes keys, the input method, the mouse and the clipboard, draws the picture that it is told to draw, and answers the accessibility interface. It decides nothing: each event becomes a message, and each message that comes back is carried out.
- The app program, `hanji-app`, is written in Rust. It holds everything else of the app: the Lisp, the layout, the attachment to the holder, the forms of keys, the selection, and each rule of this spec. The spec calls the two together the app.
- Reason: the checks of Home refuse `unsafe` in Rust and every unsafe construct in Swift, in each crate and each file (`code-checks/rust/lints.json`, `code-checks/scripts/lint-swift.ts`). Rust reaches AppKit only through calls that are marked `unsafe`, and Swift reaches it without them. A window, a field that takes Korean input and a view that draws text, written in Swift, passed the Swift check of Home with no `unsafe` (trial of 2026-12-22, see Programs, crates and unsafe). Linking Swift and Rust into one program would put `unsafe` at the border of the two, so they are two programs.
- Rejected: AppKit called from Rust through `objc2`, with one crate in which the lint allows `unsafe`. It keeps one program, and Tern shows a whole terminal built so with 304 lines that hold `unsafe` (`macos-app-windows/ways-to-a-window.md`). It needs an exception in the check of Home.
- Rejected: `winit` with `wgpu`. Its lines with `unsafe` are in the dependency, 184 in the macOS folder of `winit` alone, where no check of Home reads them. Four rows of the table of Korean defects are open in `winit` 0.30.13 (`macos-app-windows/keys-and-korean-input.md`), and it took 55 to 56 MB after 30 frames (`macos-app-windows/memory.md`).
- Rejected: GPUI. It is before 1.0 with breaking changes to be expected, an empty window took 42 to 43 MB, and the herdr app carries patches for input methods and the display link in it.
- Cost: a second language with its own rule and skill of Home, one more program in the bundle, and a message for each event and each frame.

#### The two programs speak through two pipes and end together

- The window program starts the app program with one pipe to it and one from it. A message is a length and its bytes, as in the viewer protocol of the frame. Towards the app program go a key with its modifiers, a confirmed text, the text of a composition, an event of the mouse, the size and the scale of the window, whether the window is active, visible or hidden, a chosen item of the menu, and the clipboard when it was asked for. Towards the window program go a picture to draw, the place of the cursor for the input method, the items of the menu, the rows for the accessibility interface, a text for the clipboard, an address to open, and the end.
- When either program ends, the other ends: the app program at the end of its input, and the window program when the pipe from the app program closes. The holder keeps the terminals, as it does when the app is ended in any other way.
- The app program decides what a key does. A key goes to it with its letter as it was typed, without modifiers, with Shift and with Command, and a key with Command or Control goes to it before the menu, so the app program also runs the keys of the menu. The window program knows only the bindings without Command and Control, because it has to choose between the input method and the app program for them.
- A picture that comes while the window is hidden is answered as not drawn and dropped, and the app program sends a new one when the window is visible again.
- `hanji` starts `hanji-app` with each argument that it does not know. `hanji --draw` makes an image from a file of messages (see How it is checked).
- Reason: `Process` and `Pipe` of Foundation are made and read without an unsafe construct, the Rust side reads its standard input and writes its standard output, and a trial sent a typed Korean word to a Rust program and drew its answer, with both checks of Home passing (see Programs, crates and unsafe). The app program reads the pipe and the socket of the holder in one wait, as the holder does with `kevent` of `nix`.
- Rejected: a Unix socket between the two. The calls that make one take pointers in Swift, which was not tried against the check.
- Rejected: a window program that starts the app program again after it ended. The window could stay, and each state of a half-drawn window would need a rule.
- Cost: the bytes of each picture are copied through a pipe. The time of that copy was not measured.

#### One view draws the whole window with Core Text

- The picture that the app program sends names, for each cell that is not empty, its place, its text and its look, and the lines, the fills and the cursor beside them. The view draws it in `draw(_:)`.
- Each text of a cell is laid out once for its look and its scale with `CTLineCreateWithAttributedString` and kept, and drawn at its place with `CTLineDraw`. Core Text gives the fallback font that macOS uses, so Hangul and emoji look as in other apps.
- Reason: handing bytes to Metal takes a pointer, and the check of Home refused `makeBuffer(bytes:length:)` in the trial. On an Apple M4, at scale 2, painting each cell of a grid of 200 by 60 from kept texts took 6.1 to 6.3 ms on average over 600 frames, with a slowest frame of 19 to 30 ms among the first ones, while the texts were laid out. A grid of 200 by 50 whose rows scroll by one took 2.8 ms a frame at scale 1. Laying out 60 whole rows anew each frame took 7.8 ms beside 2.6 ms of painting, which is why a cell and not a row is what is kept.
- In the trial of 200 by 60 the window was 1200 by 800 points, so a part of the grid lay outside it. The time for a window that shows all of it was not measured.
- Rejected: a Metal layer with atlases of glyphs, as Ghostty, Tern and GPUI draw (`macos-app-windows/drawing-text.md`). It is the faster way and needs `unsafe`.
- Rejected: controls of AppKit for the list and the tab bar. They answer VoiceOver by themselves, and tie the look to what they offer.
- Rejected: ligatures. A text depends on its cell and its look alone, and no run is shaped. The cost is that `->` and `=>` of a programming font stay two glyphs.
- The kept texts are bounded by the bytes that they take at most, 8 MB for the texts of cells and 8 MB for labels, and the oldest go first. Core Text does not tell what a kept text takes, so it is reckoned from its line before it is cut: 1,300 bytes, 1,400 for each run of glyphs and 48 for each glyph. That is more than each text took that was measured by the bytes of the heap that were free again after the texts were given up, on a Mac with macOS 27.2: 1.7 KB for a syllable, 4.1 KB for a syllable with two marks, 49 KB with 1,000 marks, 1.8 KB for a label of 20 Latin letters and 73 KB for one of 330 letters that change between Latin and Hangul. About 2,900 different syllables are kept. A number alone does not bound them, because a configuration can show 10,000 nodes with a text of 4 KiB each.
- The bitmaps that CoreGraphics keeps of the glyphs it drew are not among these bytes, and hanji cannot give them up. Its font cache names a limit of 16,000,000 bytes. With every Hangul syllable in three looks at 14 points and scale 2, the heap grew by 16.1 MB and the footprint by 29.8 MB, and with the 20,992 Han characters of the basic block after them, three times over, the footprint stood 49.0 MB above its start and grew by 16 KB in the third pass. Giving up the texts and 5 minutes of waiting gave nothing back. By a reading of its machine code CoreGraphics empties the cache at a memory warning of the system, which was not sent. Drawing the paths of the glyphs, or bitmaps of hanji's own, keeps the glyphs out of that cache and took 41 to 72 ms for a screen of Latin letters where `CTLineDraw` took 5 to 8 ms. The 2,350 syllables of KS X 1001 in plain grew the footprint by 7.6 MB, and the letters of the recording of zsh by 1.7 MB. The trials are in the session notes of the work, `tests-swift/glyph-memory.json`.
- Cost: the 8 ms of the spec for a change of every cell are met by the painting alone with little to spare, and the whole way from the change to the frame was not measured. Accessibility elements for the panels are written by hand.

#### The app draws in sRGB, without font smoothing

- Reason: a colour that a program names is an sRGB value, and a test reads the pixel back. Tern turns smoothing off (`macos-app-windows/drawing-text.md`).
- Rejected: Display P3, which Ghostty uses to blend as Apple's apps do. Every colour is then converted, and a test of a pixel needs a tolerance.

#### Each of the two programs has one thread

- Reason: keys, rows, Lisp and pictures change the same state, and the rules of Home for Rust refuse shared state, and those for Swift refuse code that runs beside its caller. The window program reads its pipe from the run loop, through a notification that calls a method, and the app program reads its pipe and the socket of the holder without blocking. A viewer that falls behind gets the present screen, so a flood of output has a bound (frame, The viewer protocol).
- The app program sends a picture only when the window program has drawn the one before, so a flood of output makes no queue of pictures.
- Rejected: a thread for drawing. It needs a copy of the state or a lock.
- The Lisp runs on the thread of the app program in slices of 10,000 steps, as the design of the spec `lisp` says, and the loop takes keys, rows and pictures between two slices.
- Cost: a key waits for the slice that runs. The measurements of the spec `lisp` give its time.

#### A key that is typed behind a command goes to the terminal that is focused then

- Reason: a command can wait for the holder for up to 15 seconds, and a key that waited with it would hold up typing for as long.
- Rejected: keeping the keys until the command ended. A letter typed right after Command-T would then reach the new tab, and every slow command would stop the keyboard.
- Cost: a letter that is typed before the new tab or the drawer is there goes to the terminal before it.

#### After a refused input nothing is sent to that terminal until its notice left

- After `input-full` the app drops the refused input and each later one for that terminal while the notice is shown, which is 6 s or until a click. What comes after that names the refusals that the app got, as the spec `holder` asks. A key, a paste, a confirmed text and an event of the mouse that are given while the app has lost the holder are dropped too, and not kept for later.
- Reason: a Return would else reach the program without the text before it, and run or confirm something other than what was typed. The notice is what tells the user what was given up, so its end is the end of the dropping.
- Rejected: sending the refused input again, or keeping what was typed without a holder and sending it after the app attached again. A command that nobody waits for any more would run.
- Cost: what the user types into that terminal while the notice is shown is lost, also when the program reads again.

#### An open question takes every key

- A key that the question does not name reaches no program and runs no command and no item of the menu.
- Reason: a key such as `y`, typed as an answer, would else reach the program behind the question.
- Rejected: taking only the keys that the question names and passing the others on.
- Cost: Command-Q does not end the app while a question is open.
- Escape and Command with Return answer the question before a paste of several lines, Escape as `취소` and the other as `붙여넣기`. The design of the spec `tabs` gives the reason, under the question before closing.

#### A question ends with the holder that it was asked for

- When the window changes to another holder, an open question closes without an answer, and nothing that it asked about is carried out.
- Reason: its answer would else act on the other holder.
- Rejected: leaving the question open over the other holder.
- Cost: the user pastes or closes anew after going back.

#### The window changes to another holder at once

- Reason: a frame with tabs of two computers would let a key go to the wrong one. The app keeps the attachment to the holder that it shows until it has the tabs and the screens of the other.
- Rejected: an empty window while the channel opens. It takes the terminals away also when the other computer cannot be reached.

#### A name is edited in the agent list when it is shown twice

- Reason: the spec `tabs` has a person rename a tab in its row, and a field in two places would show one composition twice.
- The description is built again while a name is edited, since other tabs go on changing. The field is found again by the tab whose name the text shows, and not by its place in the tree. A double click is matched by its command for the same reason.

#### Another numbering of the rows ends a selection and the reading of the history

- Reason: `engine` numbers the rows anew at a change of the columns, at `CSI 3 J`, at a reset and when rows come back to the screen, and `holder` answers an earlier number with `history-changed` and no row. The app then cannot tell where a row went.
- Rejected: looking for the text of the rows in the new history. The same text can stand there many times.
- Cost: a user who reads the history and makes the window wider is back at the screen.

#### `CADisplayLink` of the view paces the frames and is paused at rest

- Reason: GPUI moved to it and the median time from a key to the screen fell from about 47.5 ms to about 24 to 26 ms. A paused link took 0 ms of processor time in 3 s, and one that was called and drew nothing 20 to 30 ms (`macos-app-windows/frame-pacing.md`). The link of a view calls a method by its name, and the trial of the drawing was paced by it under the check of Home.
- The first change after a rest is drawn at once and starts the link, which is paused again after 64 ms without a change, as Tern does. The link is made anew when the window changes its screen, when the screens change and after a wake, because it can stop there.
- Rejected: `CVDisplayLink`, deprecated since macOS 15, and a timer, which does not follow the refresh of the screen.

#### What moves by itself shares one timer of 4 steps a second

- Reason: with a list beside the grid, each step of a sign in the list draws the window, and one slow timer bounds that (`macos-app-windows/frame-pacing.md`).
- Rejected: a layer of Core Animation over the cursor, as in Tern. It makes no frame for a blink, and is a second way to draw. A cursor that rests after 10 s costs nothing either way.
- Cost: no sign in the list turns smoothly.

#### A window gives its surface back when it leaves, and after 10 s when it is covered

- Reason: the surface of the view that draws is the largest part that a hidden window holds, 15 MB of the 48 MB that the window program takes at 1200 by 800 points and scale 2. `occlusionState` tells that no part of the window can be seen.
- A window that is minimised or closed, or whose app is hidden, gives the surface back before it leaves (`swift/hanji/Sources/Desk.swift`), and tells from that moment that it is not visible. Reason: with the view taken out 10 s after the window had left, the surface stayed, and the window program of the first bundle took 56 MB minutes after its window of 1512 by 949 points was minimised. A reading of trials whose output was not kept: macOS carries a change of a layer out only while the window is ordered in.
- A window that is minimised gets a still image of its content in place of the surface, so that the picture in the Dock and the window that comes back show the content until the next picture is drawn. A window that is closed, or whose app is hidden, drops the surface and shows nothing until the next picture.
- A window that stays ordered in and is covered keeps the surface for 10 s. Then the view that draws is taken out of the window and drops its picture, and the first picture after the window is shown puts it back (`swift/hanji/Sources/Frames.swift`). 10 s keeps a short look at another window from costing a picture at full size. The glyphs, the labels and the picture that the program keeps are dropped after the same 10 s in each case, and the fonts stay.
- Measured in the program of the tests, at scale 2, 13 s after the window was hidden:

  | Window | Shown | Hidden, with this decision |
  | --- | --- | --- |
  | Minimised, 1200 by 800 points | 48 MB | 28 MB |
  | Minimised, 1512 by 917 points | 56 MB | 29 MB |
  | Closed, 1200 by 800 points | 48 MB | 27 MB |
  | App hidden, 1200 by 800 points | 48 MB | 27 MB |
  | Covered whole, 1200 by 800 points | 48 MB | 28 MB |

- `swift/hanji/Tests/MemoryTests.swift` checks the surfaces and not the 40 MB of the spec, because the sum moves with the scale of the screen: a hidden window holds less than half a surface of its size.
- Not measured: the two programs of the bundle together, a window on another space, and where macOS counts the still image, which the footprint of the window program does not hold.

#### The limits of memory are 70 MB for the app and 120 MB for the app and the holder

- The footprint of the app is that of its two programs together.
- Reason: at 1200 by 800 points and scale 2 the trial of the drawing took 61 to 62 MB, while it drew and at rest: 30 MB of surfaces, 21 MB of small allocations whose owner was not looked up, and the rest. The app program in the trial of the two programs took 1.2 MB. That leaves about 8 MB of the 70 for the rows, the panels and the Lisp, which is the weakest number of this part. The holder is left 50 MB for 11 terminals, about 4.5 MB each. herdr took 80 MB in two processes for the same number, and the sum to replace is 202 MB.
- The limit names a window, because the surfaces grow with it. The size of the window behind the 202 MB was not recorded, so the comparison is a scenario of its own that measures all programs in one window size.
- Rejected: one number for every window. On a screen of 5K two surfaces alone take more than 110 MB.
- Rejected: `ps`. Its resident size stayed at 62 to 80 MB while the footprint went from 15 to 118 MB.
- Not measured: a window with the Lisp and the panels, the holder, and what the 21 MB are.

#### The form of a key is made in the app from the modes that came with the rows

- Reason: the frame gives a viewer the request to write input. The rows, the cursor and the modes come as one change, so the app encodes for the state that the user sees. The encoder is a function of a key and the modes, and is compared with the one of the reference.
- Rejected: sending the key to the holder and encoding there. It closes the time between a change of the mode and the key, and adds a second kind of input to the protocol.
- Cost: a key that is typed while a change of the mode is on its way has the old form. From another device that time is a round trip.

#### Command reaches no program

- A key with Command that no binding takes goes to the keys of the menu, which the app program runs, also one that the configuration unbound.
- Reason: a Command key that nothing takes arrives in a shell as a fragment such as `;9u` when an outer program had turned the kitty protocol on. The settings of Ghostty on the computer that hanji is built for work around this for the tab keys.
- Rejected: sending Command as `super`, which the kitty protocol allows.
- Cost: a program cannot bind Command.

#### A text view of the system takes the keys and holds the composition

- The window program puts a text view of AppKit at the cell of the cursor, without a background and with text that is not shown. Every key goes to it. It speaks with the input method as each text field of macOS does, and its delegate hands the confirmed text on. After each key the window program reads the marked text of the view and sends it, and the app program puts it into the picture at the cursor.
- Reason: the check of Home refuses a view of our own that answers the input method. The protocol `NSTextInputClient` hands the text over as a value without a type, which the text check refuses, and the compiler refused its methods on a view for crossing into the main actor (trial of 2026-12-22). A text view of the system holds no such line of ours, and the rows of the table of Korean defects are defects of views that answer the input method themselves (`macos-app-windows/keys-and-korean-input.md`).
- The window for Hanja opens where the text view is, which is the cell of the cursor.
- Rejected: turning those two refusals off. The skill of Home for Swift names no form that does.
- Not tried: Korean typed into this arrangement by a person. The steps at the keyboard show whether a row of the table appears, and each of the three decisions below is tried there.

#### A key with Control does not visit the input method

- The text view passes a key with Control to the app program in `keyDown` and does not hand it to the input method.
- Reason: the input method of Apple takes a Command shortcut during a composition and gives no `doCommandBySelector:` ([winit #4906](https://github.com/rust-windowing/winit/issues/4906)), and a control character that came back as text is a defect of its own in the table. Skipping the visit removes both for Control. A key with Command is taken in `performKeyEquivalent`, before the input method sees it.
- Cost: an input method that uses Control in a composition, as those for Japanese do, does not get it.

#### The app ends a composition itself

- Reason: the input method of Apple does not react to a click, and a composition was lost at a switch of tabs (`macos-app-windows/keys-and-korean-input.md`). The window program reads the marked text, sends it as confirmed for the terminal where it began, calls `discardMarkedText` and empties the text view. A text that the input method confirms during that call is the same text, and is sent once.
- Not tried: which of the two an input method does at `discardMarkedText`, confirm or drop, for the 2-Set Korean of Apple and for one of another maker.

#### The first letter after a switch is watched at the keyboard before anything is built for it

- The defect, a first syllable that falls apart into its letters, was reported for views that answer the input method themselves ([winit #3095](https://github.com/rust-windowing/winit/issues/3095), [Ghostty #13235](https://github.com/ghostty-org/ghostty/issues/13235)). Whether a text view of the system has it was not tried.
- If the step at the keyboard shows it, the window program hands the same event to the text view once more, which gave `한` on macOS 27.0.1 in the report of [winit #4744](https://github.com/rust-windowing/winit/pull/4744). The second try then happens only for the first key after the app started or after a change of the input source, of the active app or of the focused terminal, with a Korean input source, no composition, no modifier, and exactly one letter from U+3131 to U+318E as the answer.
- Rejected: a timer of 20 ms with a queue of keys ([winit #4693](https://github.com/rust-windowing/winit/pull/4693)). It holds up typing and needs rules for a loss of the focus meanwhile.

#### Option is Alt by default

- Reason: agents and shells bind Alt with a letter and with Enter, and a Korean layout has no letter that needs Option. Hanja needs Option-Return, and only while a composition is open, so the two do not meet.
- Rejected: Option types characters by default, as macOS does. The description can set it.

#### A selection is copied when the button is released

- Reason: the settings of Ghostty on the computer that hanji is built for have `copy-on-select = clipboard`.
- Rejected: copying with Command-C alone, which the description can set.
- Cost: a drag replaces what was in the clipboard.

#### A paste goes in one message and has at most 1,000,000 bytes

- Reason: the holder keeps only the bytes of one message together, and a message has at most 1,048,576 bytes. A paste in two messages could have a key of another device in its middle. The rest of the message is room for the marks and the frame.
- Rejected: a paste in parts with a mark of the last one. It gives the holder a state for each viewer and terminal, for a size that a file serves better.
- Cost: a larger text is refused.

#### Control characters are left out of a paste

- Reason: a text that holds the end mark of a paste could otherwise run what follows it. An agent or a shell gives no meaning to such a character in a paste.
- Rejected: a space in the place of each, as Ghostty does after xterm (`src/input/paste.zig` at commit 8f8705b5). It changes the text by a character that nobody typed. The comparison with the reference leaves these characters out.
- Rejected: a question before each paste with such a character.

#### A link to a file is shown in the Finder

- Reason: the output of a program is untrusted (`terminal-emulation/defects.md`), and opening a file can run it, also when it is not marked as a program.
- Rejected: opening files with the app that macOS has for them. It saves one step for a source file.
- Cost: a file link of an agent takes two steps to an editor.

#### A program writes the clipboard only from the focused terminal

- Reason: Claude Code copies with OSC 52 (`terminal-emulation/osc.md`). A program in the background could otherwise replace the clipboard while the user works elsewhere. The size of such a text and the refusal of reading are in the spec `engine`.

#### The app tells its room for shown terminals only

- Reason: a terminal has one size, and the holder gives it the room of the viewer that typed last. The app tells its room and draws whatever size comes back. Codex writes its history again at each change of the width (`terminal-emulation/agents.md`), so ten hidden agents would do that at each drag if they followed the window.
- Rejected: telling a room for every tab when a drag ends.
- A request that starts or opens a terminal that is not shown carries the room that the terminal would have if it were shown, because a program needs a size at its start. The layout gives it from the description, without a frame.
- Cost: a tab that is shown for the first time after a change draws once at its old size.
- 100 ms of rest during a drag is a choice of this design. tmux gathers for 250 ms (`pty/size-and-foreground.md`), which is not measured against what a user notices.

#### VoiceOver gets the shown rows and not the history

- Reason: in Ghostty the visible range is the whole buffer, 709,778 characters where Terminal answers 12,387, and a tool took 3 s instead of 10 to 20 ms (`macos-app-windows/accessibility.md`). The app holds no more rows than those near the view.
- Rejected: answering for the history by range. Each question would wait for the holder.
- Cost: a user of VoiceOver scrolls to read back.

#### A press acts on the element that was told last

- When the app tells the window program a set of elements, it keeps what a press of each number of that set does: the command of a node, the press of the panel, or the answer to one question. A press that comes back is looked up there and nowhere else. The mouse goes by the drawn layout.
- Reason: the number of an element is its place in the layout, and a changed set waits up to a second to be told. A number that is looked up in the newest layout names another element for that time.
- A set that looks the same and does another thing counts as changed and is told again at the same pace. The questions before two tabs close have the same text and the same numbers.
- A question is known by the number of its paste, or by the tab that it closes and what would stop. A press of the panel acts only while the panel still offers it, so a press names all that it does: `이 컴퓨터 열게 하기` on the page of a device and on the page that asks are two presses, and a mark is pressed with the value that it sets. Otherwise a second press within the second would answer a question that was not told yet, or take the mark back.
- With a set the app keeps which computer the window showed. A press of a node, of a button of a question and of the button `새 탭` of a window without a tab does nothing once the window shows another computer. Reason: two computers number their tabs alike, so the command would act on a tab of the other one, the answer would close it, and the button would start an agent there. A press of the panel acts also after such a change, since it is about devices and not about tabs.
- The button `다시 시도` and the button `새 탭` of a window without a tab keep one number each. At one computer that number means the same act in every set, so they are not looked up.
- Rejected: a press that carries the number of its set. It changes the form of the pipe on both sides for the moment that is accepted below.
- Rejected: telling a changed set at once. The spec `window` sets the pace.
- Accepted: a press that the window program sends after the app sent a new set and before the window program took it is looked up in the new set. The pipe carries one number, its form is fuzzed and tested on both sides, and the second that a set waits lies on the side of the app.
- Accepted: `추가`, `참여` and `제거` in the panel do not name their device. To press one for another device, the page would have to change to that of the other device before the change was told. The question of the system that follows each of them names the device. `지금 다시 연결` names none either, and connects the computer that is shown. An addition of a device that is a member already asks no question and changes no trust.

#### A script makes the bundle, and there is no updater

- Reason: Tern and the herdr app make theirs from a binary of cargo without Xcode (`macos-app-windows/bundle-signing-and-updates.md`). The script builds the Rust programs with `cargo` and the Swift programs with `swiftc` of the Command Line Tools, writes `Info.plist` and the folders, signs the inner programs and then the bundle, and puts the bundle in place by a rename, because a program that was copied over while it ran was killed at later starts (`launchd-agents/updating.md`).
- An installed bundle is moved aside first and moved back when the new one cannot take its place.
- The commit of a build from a checkout with a change in a file that git tracks ends in `-dirty`.
- `hanji-enclave` alone is signed with the hardened runtime, which keeps a foreign library out of the program that uses the keys. The others are signed without it, because under it the microphone and the camera need entitlements that the bundle does not carry (from memory).
- Rejected: Sparkle. It is a framework to be signed and a feed to be served, for a few computers.
- Rejected: `cargo-bundle` and `cargo-packager`, which were not tried.
- Cost: each computer is updated by a command. The bundle runs on the kind of processor it was built on, and the processors of the other computers were not looked up.

#### A build is signed with a certificate of our own

- Reason: it needs no account, it can be undone, and one identity from build to build is what macOS keeps a permission for. That a certificate of one's own does this was read of a fixed identity in general and not tried.
- The certificate is made once on each computer that builds, and is in the keychain.
- Rejected: signing ad hoc. macOS then asks for the permissions again after each build.
- Rejected for now: a Developer ID with notarisation. It needs the Apple Developer Program, 99 dollars a year, and the account holder to make the certificate. A build could then be fetched with a browser. It can follow later, and macOS will then ask for the permissions once more, because the identity changes.
- Cost: a build reaches another computer from the repository or with a script, and not with a browser.

#### The identifier of the app is `kr.co.salesmaker.hanji`

- An identifier is the reverse of a domain that its maker holds, and the team holds `salesmaker.co.kr` and `pleand.co.kr`. The reason for the choice between the two was not recorded.
- It is decided before the first bundle that a person opens. The name of the job of launchd and the permissions that macOS keeps follow it, so a later change leaves the old job for a person to remove and makes macOS ask for the permissions again. This was read in the code and not tried.
- Rejected: `com.pleand.hanji`, which the code had. `pleand.com` is the site of another company (read on 2026-12-23). macOS does not compare an identifier with a domain, and another program of the team has a name that begins with `com.pleand`.
- Rejected: `kr.co.pleand.hanji`.

#### No key of the whole system shows the window

- Keyboard Maestro or the Dock shows and hides the window. The reason for the choice was not recorded.
- Rejected: one key for the whole system, set in the configuration, and that key with a place at the side of the screen over the other apps.
- Cost: the settings of Ghostty on the computer that hanji is built for bind Option-Space in every app to a terminal at the right side of the screen, and hanji does not have that.

#### An item of the menu switches to the default configuration and shows it with a check mark

- Reason: the item has to be found and read when a configuration draws nothing that can be read, and the menu is drawn by macOS. One item with a mark says both what it does and what is in force.
- Rejected: an item whose text changes. It says what a press does, and not what is in force now.

#### The bundle gives a reason for ten permissions

- Reason: a program in a terminal asks for its permissions through the bundle, and agents and their tools use the local network too.
- Rejected: leaving out the local network, Bluetooth and speech recognition. A program that needs one of them could then not get it in hanji (from memory, see Values that were written from memory or derived).
- Cost: macOS may ask for the local network in the name of hanji when a development server or `ssh` is used.

#### Settled while the scenarios were reviewed

- The limit of the memory of the app holds as well with the drawers opened. Reason: the app keeps the rows that it shows and no other, so a drawer adds no screen to it.
- `hanji-enclave` runs only while it answers a request, and so is no part of the 120 MB. Reason: a signature is made when a channel opens or a person approves, and a program that waited between two of them would be counted for the whole day.
- One of the two programs of the app ends within 1 s of the other. Reason: a window program without its other half shows a picture that nothing changes.
- A window without a holder tries again at a press of `다시 시도` and at no other time. Reason: a try that the user did not ask for starts a holder behind a text that says there is none. A try that comes by itself when the window becomes active can be added.
- While a try runs the button cannot be pressed, and a try that fails shows the text of its result. Reason: a second press would start a second holder, and an unchanged window after a press reads as a button that does nothing.
- The notice of a family that is not installed appears once for each configuration that comes into force, and leaves after 6 seconds. Reason: a notice at each build would cover the lowest row again and again.
- A command that is given while the window waits for another holder acts on the holder that is still shown. Reason: a command acts on what the user sees, as the keys do.
- When the agent terminal would get fewer than 20 columns, each other node beside it is narrowed by the same part of its width. Reason: every node of the user stays in view.
- The nodes above and below the terminals are lowered by the same part of their height until the tab has 5 rows. Reason: the drawer alone could not give them.
- While the window is closed or minimised, no program gets a key. Reason: a command that nobody sees could do damage.
- A binding and an item of the menu run once for a press, however long the key is held. Reason: one press would else open many tabs, each with an agent.
- When hanji stops getting keys while a key is down, the program that got the press gets the release. Reason: a program that asked for releases would hold the key down for good.
- A key with Option that stands for Alt is matched by a Latin letter also while the input source is Korean. Reason: it is the rule that keys with Control have.
- A drag begins when the pointer leaves the cell of the press. Reason: a click would else replace what is in the clipboard.
- A window has one selection, which a click that selects nothing ends. Reason: Command-C has to copy what the user selected last.
- A selection is copied only by the button that made or changed it. Reason: a later click would else put an old selection over what the user copied elsewhere.
- When a selected row cannot be had from the holder, nothing is copied, and a notice says so. Reason: a part that looks like the whole misleads.
- While the view is in the history, a program gets no event of the mouse. Reason: it would take the click for a row that is not in view.
- A click that makes the window active runs no command and opens no link. Reason: a tab could close by a click that was meant to bring the window forward.
- The view in the history stays where it is while another tab is shown, and ends when a program begins to use the alternate screen. Reason: the place that the user reads is not lost, and the alternate screen has no history.
- An address in the text ends before the first character outside ASCII. Reason: Korean sentences put a particle right after an address. An address that is written with other letters is cut there.
- An address that a program broke with a line end of its own is a link for its first row alone. Reason: joining rows that the program did not join would guess, and the notice shows the address before it is opened.
- A text that a program sends for the clipboard while the window is not active or its terminal is not the focused one is dropped and not kept. Reason: it would later replace what the user copied meanwhile.
- A new room is told when the columns and rows stayed the same for 100 ms or the movement ended, also when macOS moves the edges itself. Reason: each program would draw itself anew at each step.
- When a try to reach a lost holder gives `holder-switched-off`, `version-not-common` or `too-many-viewers`, the window shows the reason with its button. Reason: no further try changes these by itself, and the user learns what to do.
- No notice tells of a handover that was refused with `busy`. Reason: the app asks again every 10 seconds.

### How it is checked

| Requirements | Check |
| --- | --- |
| Order of a key, order of keys, press and release, a composition confirmed once | A Quint model of the focused terminal, the composition, the place that holds each pressed key, and what each program got. Properties: each press has one destination; what a program got is what was typed for it, in that order, with each composition once; a release goes to the destination of its press. Each safeguard has a constant that turns it off and a run that then breaks the property. Traces are replayed against the Rust function that takes a state and an event and gives a state and effects |
| Korean input, on the side of the app program | Tests that feed that function the messages that the window program sends for what input methods do, taken from the reports of the domain: a confirmed text and then a command, a confirmed text alone on an arrow, a confirmed text and an empty composition, no answer, a single letter without a composition |
| The messages between the two programs | A fuzz target for the reading of a message on the Rust side, and a test that starts the app program with pipes of the test, sends each kind of message and compares what comes back. The window program is started in a test with an app program of the tests that sends each kind of picture and then the end |
| The forms of keys, the mouse, the focus and a paste | A comparison with the encoders of libghostty-vt 1.1.0 over every key of the table, every set of modifiers and every value of the modes. Known differences are listed in the test: Command, control characters in a paste, the line ends of a paste (between the marks the app sends one line feed for each and the reference changes none, and without the marks the reference sends CR and LF as two bytes 0x0D; read in `src/input/paste.zig`), a composition with flags 24. Further ones follow from the spec `window`. While no keyboard mode is set, Control with a sign or a letter sends its control byte, where the reference sends `CSI code ; modifiers u` for some, and Enter, Tab and Escape do not tell their modifier. F3 with a modifier is `CSI 1 ; modifiers R`, as the other keys of its row are, and `CSI 13 ; modifiers ~` in the reference. At level 2 of `modifyOtherKeys`, Shift alone leaves a sign its text, and Control-Backspace is told with its modifier. With flag 2 a press is not marked with `:1`. The mouse does not tell Shift, because a drag with Shift selects. No sentence of the spec decides these: Control-Shift with `/` and with the backquote gives another byte, Caps Lock makes no capital together with Option or Control, the keypad with a modifier types its sign in both of its modes and has no shifted letter with flag 4, and the mouse buttons 10 and 11 have a number. The comparison takes Option as Alt and holds mode 1035 of the reference off |
| The layout | A proof of the function that narrows the nodes beside the agent terminal, on whole numbers: the result is never more than was asked for, and leaves the agent terminal its 20 columns whenever the window has them. The function for the rows of the drawer is proved with the spec `tabs`. Tests with generated trees for the whole layout: no overlap, and nothing that is seen lies outside its node, since a child with a fixed size larger than its node is cut at the edge |
| A paste, an address in a text, a link that is opened | A fuzz target each. A paste never holds a control character other than a tab, a line end and its marks. An address is found or not without a panic, and is a part of its line |
| Selection, copying, the view in the history | Tests over grids with wide characters and wrapped rows, and with rows that change, leave and get another numbering |
| A double click, the field for a name | Tests of the function that takes a tree, a pointer and a time: two clicks with the tree built again between them, and a field while names, statuses and the parts change |
| Typing behind a command, another holder in the window | Tests that start the app with holders of their own, one of which answers late, and compare what each program got and what each frame held |
| A key in another app, the items for the default configuration and for the list of computers | A step at the keyboard |
| The room of a terminal that is not shown | A test with a holder of the tests that writes down the room of each `open`, `open-drawer` and `start`, and the room that the app tells when it then shows that tab |
| Drawing | Tests in Swift draw a picture into an image in memory and read its pixels: the columns of glyphs, box lines without a gap, colours, underlines, the cursor. A test in Rust reads the place of the composition at the last column in the picture of the app program. The window program has a command that draws a picture from a file into a PNG file without a window. A test in Swift runs it and reads the pixels of the file, and one in Rust runs it on a picture of the app program when `HANJI_WINDOW_PROGRAM` names the built window program. They run on a Mac. All of them passed there. The one that needs `HANJI_WINDOW_PROGRAM` is left out of a run of all tests and was run by its name |
| No frame at rest, one frame a refresh, a hidden window, 4 steps a second | Tests of the app program count the pictures that it sends, also while the window is hidden, and compare the steps of the turning signs and of the cursor. Tests in Swift send pictures faster than the screen takes them, and look that a window at rest asks for no refresh. The processor time at rest, `ps -o cputime= -p <pid>` before and after 60 s, was not measured |
| 8 ms for a frame, 16 ms for a key | A recording of a full redraw is played into a holder, and the time between the change or the key and its hand over is taken. Neither was measured, and no program of hanji writes these times down |
| Memory | `footprint -p <pid>` for `hanji`, `hanji-app` and `hanji-holder` after the state of the spec was reached, three starts each, the largest counts. `vmmap --summary <pid>` shows the share of the surfaces when a limit fails. The same for Ghostty and the two processes of herdr |
| Accessibility | Tests compare the rows that the app program sends for the accessibility interface. That VoiceOver reads them is a step at the keyboard |
| A press through the accessibility interface | `presses_of_told_elements.rs` presses the buttons, the rows and the questions by the numbers that were told, before and after a change was told, `elsewhere/presses_in_the_told_panel.rs` does it in the panel, and `elsewhere/presses_after_a_change_of_computers.rs` after the window changed to another computer, all in `crates/hanji-app/tests/joining/`. `pace_of_the_told_elements.rs` there counts the sets that are told during a stream of output, at rest and behind a hidden window, and lets time pass only as far as the app asks to be woken. The two marks that are pressed twice are in `elsewhere/pages_of_the_groups.rs` and `elsewhere/approving.rs` |
| The texts for the results of the holder, a lost holder, a handover | Tests start the app with a socket of their own and a holder that gives each result of the tables, that is killed, that hands over and that is missing. One of them kills the holder of this computer while the window shows a second holder |
| The bundle | The script is run, then `codesign --verify --strict`, `plutil -lint` and `--version` of each program. The start without the tools of a developer is a step on another computer |
| The oldest macOS | A step on a Mac with macOS 14: the bundle is opened from the Finder, and the window opens |
| The reasons are read | A test reads the `Info.plist` of the bundle that the script made, and finds a reason in Korean for each of the ten permissions |

The 8 ms are measured with the recording of a full redraw, in a window that shows all of 200 by 60. If they do not hold, the number is asked with the measurement, since the faster way to draw needs `unsafe`.

#### Steps at the keyboard

Only a person can carry these out, because no test types through an input method of macOS. Each is done with the 2-Set Korean of Apple and with one input method of another maker, such as Gureum, in the shell with `cat -v` running, which shows what arrives, and once in Claude Code.

| Step | What must be seen |
| --- | --- |
| Switch from English to Korean and at once type `gks` and Space. Ten times, and once as the first keys after the start and after a switch from another app | `한 ` each time, never `ㅎㅏㄴ` |
| Type `gks`, then Enter. The same with Tab, Escape, Space and the left arrow | `한` and the key, each once. One Enter is enough |
| Type `dks`, then Backspace four times after `x` was typed in English | `아`, `ㅇ`, nothing, and then `x` goes |
| Type `gks`, then Command-T. The same with Control-C | `한` stays in the first tab and a new tab opens. `한^C` |
| Type `ek`, click elsewhere in the text, type `gk` | `다`, then `하` as a new syllable |
| Type `gks`, click into the drawer, and back. The same with another tab and another app | `한` once in the first terminal, nothing in the other |
| Type `gks`, press Option-Return and choose the first Hanja, on a screen of scale 2 and one of scale 1 | The list opens beside the syllable, and the Hanja takes its place |
| Hold `j` in `vim` | The cursor runs, and no list of accents opens |
| Choose an emoji with Control-Command-Space | The emoji arrives once |
| Move the window to an external screen, let the screen sleep and wake it, pull the cable, each with `date` printing every second | Text is sharp on both screens, and the seconds go on within 1 s |
| Turn VoiceOver on, move to the terminal, to the drawer and to the agent list | It reads the shown rows, the row of the cursor, and each agent with its status. It speaks once when an agent asks |
| Bring another app to the front and press Command-T there | The other app acts on it, and hanji opens no tab |
| Choose `기본 설정 사용` in the menu twice, with a configuration that draws each text in the colour of its background | The default look with a check mark at the item, then the look of the configuration without one, with the same tabs |
| Choose `컴퓨터 선택` in the menu, with the same configuration | The list of computers opens |
| Allow the Documents folder in the first build, install a second build, list that folder | macOS asks once in all. The name in the question is written down, since which program macOS holds responsible was not tried |

#### Values that were written from memory or derived

The last two agree with the encoder in the comparison of the forms of keys. The first two wait for a person, and nobody had tried them when this was written.

| Value | Source |
| --- | --- |
| Option with the left arrow moves the cursor of a text field of macOS back by a word. From memory | A text field of macOS, by hand |
| The input method takes Escape while the window for Hanja is open. From memory | The step at the keyboard with Option-Return, ended with Escape: the composition stays and `cat -v` shows nothing |
| `CSI 1;2A` for Shift with the up arrow at the level 2 of `modifyOtherKeys`, and the values of Control with a letter at that level. Derived from the page of xterm, which does not list them | The encoder of libghostty-vt 1.1.0, by the comparison above |
| `CSI 57441;2u`. Derived from the page of the kitty protocol | The same |

What macOS does when a program asks for a permission for which the bundle gives no reason is from memory too, and was not run.

A key with Option is matched by the letter that `characters(byApplyingModifiers:)` of `NSEvent` gives for it: the one without modifiers when it is ASCII, and otherwise the one with Command. Under the 2-Set Korean of Apple the key `ㅠ` gives `ㅠ` without modifiers and `b` with Command (trial of 2026-12-23, with an event that a program made). No person has pressed such a key in hanji yet. The layout of the Korean input source holds the letters of the U.S. layout for Command, so a user of another Latin layout gets those while the input source is Korean. The table of the layout that the user has beside it is out of reach: `UCKeyTranslate` reads it through pointers, which the check of Home refuses in Swift.

### Programs, crates and unsafe

Neither program holds `unsafe`. The window program imports AppKit, Core Text and Foundation of the system and no package. The app program uses the crates that the designs of the specs `lisp` and `holder` name for the Lisp and for the socket, and `nix` for the wait on its pipe.

The trials of 2026-12-22 ran on an Apple M4 with macOS 27.2 and Swift 6.4.2, with the Swift check of Home (`code-checks/scripts/lint-swift.ts`: the compiler in the Swift 6 mode with warnings as errors and `-strict-memory-safety`, `swift format`, and the text check) and its Rust check (`code-checks/scripts/lint-rust.ts`).

| Trial | Result |
| --- | --- |
| A window, a view that draws text, and a text view of the system whose delegate hands the confirmed text on | The Swift check passed. The program ran with a footprint of 20 MB in a window of 640 by 400 points. No person had typed Korean into it when this was written |
| The same window, which starts a Rust program with two pipes, sends it the confirmed text and draws its answer | Both checks passed. A text sent at the start came back through the Rust program and was drawn. The Rust program ended when the window program was killed. At rest the window program took 28 MB and the Rust program 1.2 MB |
| A subclass of the text view with `keyDown`, `performKeyEquivalent`, `mouseDown`, `discardMarkedText` and the reading of the marked text, and accessibility elements for rows | The Swift check passed. Not run |
| A view of our own that conforms to `NSTextInputClient` | Refused: the conformance crosses into the main actor, and the text check refuses the value without a type in `insertText` and `setMarkedText` |
| The `window` of a view | Refused: the property is `unowned(unsafe)` |
| A font as a value of the whole program | Refused: `NSFont` is not `Sendable` |
| `makeBuffer(bytes:length:)` of Metal | Refused: the argument is an `UnsafeRawPointer` |
| A method that touches a view from an object that is not on the main actor | Not refused: the compiler gave a warning, and the check ended with 0. The object was then put on the main actor. That the check lets a warning pass was not looked into |

The drawing, its times and its memory are under One view draws the whole window with Core Text and under the limits of memory.

### Domains read

- `macos-app-windows/`: `ways-to-a-window.md`, `drawing-text.md`, `memory.md`, `keys-and-korean-input.md`, `frame-pacing.md`, `bundle-signing-and-updates.md`, `accessibility.md`
- `terminal-emulation/`: `width.md`, `modes-and-replies.md`, `osc.md`, `defects.md`, `agents.md`, `lines.md`
- `pty/`: `between-two-processes.md`, `size-and-foreground.md`, `outliving-a-process.md`
- `launchd-agents/`: `updating.md`, `privacy-and-security.md`
- `libghostty-vt/`: `as-a-reference.md`
- `rust/README.md`, `swift/README.md`, `quint/README.md`, `quint/with-rust.md`, `cargo-anneal/README.md`, `cargo-anneal/rust-it-reads.md`
- Outside the domains: the page of the [kitty keyboard protocol](https://sw.kovidgoyal.net/kitty/keyboard-protocol/), read on 2026-12-22 for the flags and for text without a key, and `src/input/paste.zig` and `src/input/key_encode.zig` of Ghostty at commit 8f8705b5

## The part `remote`

Domain files are named from `domains/` of Home. "Reading" marks a conclusion that no page states and no run checked.

### The shape

#### Parts

| Part | Does | Does not |
| --- | --- | --- |
| crate `hanji-trust` | The statements, the record, who is a member at a time, who may open a computer, the encoding. Pure functions over bytes and a time that is passed in | No network, no key, no clock, no file |
| crate `hanji-channel` | Pairing and the channel as state machines: bytes in, bytes and events out | No socket, no thread, no clock |
| module `enclave` | Makes and uses the two keys in the Secure Enclave | Decides nothing |
| module `carrier` | The WebSocket to the relay, the waits, wake and change of network | Reads no frame |
| holder | Keeps the record, the list and the log, answers openings, hands the bytes of a channel to the viewer protocol | |
| app | The screens, the signing with the approval key, the opening of channels | Decides no trust: it hands a signed statement to its holder, which checks it like any other |
| `relay/` | A Worker with the objects `Group`, `Room` and `Entrance` | Holds no key |

The app gives acts on trust to the holder of its own computer over the second Unix socket of the spec `holder`, also while its window shows the holder of another device. The bytes of a channel are led to the viewer protocol alone, so no code path joins a channel to the second socket. The app has a connection to that socket for as long as it runs, because its window may show another holder while a device attaches to its own computer.

#### The three keys of a device

| Key | Kind | Kept | Used for |
| --- | --- | --- | --- |
| device key | P-256 signing | Secure Enclave, without a question, usable after the first unlock since the start | The challenge of the relay, the proof inside a channel |
| approval key | P-256 signing | Secure Enclave with `.userPresence` | Statements, the proof in a pairing, and the acts on trust that the spec marks as signed |
| channel key | X25519 | A file of mode 0600 | The static key of the handshake of a channel |

The wrapped forms of the first two are in the same folder, `~/Library/Application Support/hanji/trust/`, of mode 0700.

#### Pairing

A is the approving device, N the new one.

| Step | Message | What each side is sure of afterwards |
| --- | --- | --- |
| 1 | A shows the code. N, given the code, enters the room | Nothing |
| 2 | A and N exchange one SPAKE2 message each, with the roles and the room as identities | Nothing. Both derive a key |
| 3 | N to A: first message of `Noise_NNpsk0_25519_ChaChaPoly_SHA256` with that key as the pre-shared key | A: the other end knows the code. A failure here uses the code up |
| 4 | A to N: second message | N: the other end knows the code. The pairing is now bound to one handshake hash |
| 5 | N to A: name, the three public keys, a signature by the device key and one by the approval key over a text of their own each, the handshake hash and the card | A: the other end holds both keys now |
| 6 | The person at A confirms. A signs the approval of exactly this card | A: a person at A approved |
| 7 | A to N: the record with the approval | N: the group, and that A and N are in it |
| 8 | The person at N confirms. N signs that it joins this group and hands the record to its holder | N: a person at N joined |
| 9 | N to A: joined | A: N has it |

#### Opening a channel

V is the viewer, H the holder. Both take the keys of the other from the record.

| Step | Message | What each side is sure of afterwards |
| --- | --- | --- |
| 1 | V to H: version, group, both devices (in the clear, repeated in the prologue), and message 1 of `Noise_KK_25519_ChaChaPoly_SHA256`, without a payload | H: somebody who once held the channel key of V made this. It may be a replay |
| 2 | H to V: message 2, without a payload | V: H holds its channel key and answers now |
| 3 | V to H, first transport frame: signature by the device key of V over the text for the asking side and the handshake hash | H: V holds both keys and is here now. H now applies the record and the list |
| 4 | H to V, first transport frame: signature by the device key of H over the text for the answering side and the handshake hash, and `open` or the refusal | V: H holds both keys. Only now V sends the viewer protocol |
| 5 | Both: the statements that the other lacks | The records agree |

Inside the encryption a frame has one of six kinds: bytes of the viewer protocol, statements, acknowledgement, alive, end with a reason, proof. The first two bytes of a frame outside the encryption give its kind for the relay (to a member, from a member, not connected, statement, ping).

### Decisions

#### The device key is in the Secure Enclave, and a computer without one has no remote access

Reason: a wrapped key works on the Mac that made it and on no other, so a copied folder, a backup or a stolen file opens nothing elsewhere (`secure-enclave/README.md`, The key). A key in the login keychain written without a trusted app is read by any process of the user without a question, and with one it asks again after each build with another signature (`macos-keychain/access-control.md`), so a second kind of key would be both weaker and a path of its own to build and to check.

Rejected:

- A software key in the keychain where there is no enclave: it can be copied, the others in the group could not see the difference, and this path would run on almost no computer of the team. Which Macs lack an enclave is not in the domain and was not looked up.
- A key in a passkey: it signs for a web origin and asks for a person each time (`passkeys/README.md`), and the device key has to sign while nobody is there.

Cost: a virtual machine or an older Mac without an enclave cannot take part. No device can check that the key of another one is in an enclave; a member vouches for the device that it approved.

#### Statements are signed by a second key that asks for a person

Reason: the wrapped key is not bound to the program that made it, and another program of the same user used it without a question; a key with `.userPresence` asks through a dialog of the system that a replaced answer of the program does not open (`secure-enclave/README.md`, The key and Asking for presence). A program that runs as the user can already use the shells of that computer. The second key keeps it from adding a device of a stranger that stays in the group after the program is gone. The dialog appears on the screen of that Mac and not to a person who is connected from elsewhere, which gives the rule that trust is changed at the computer.

Rejected:

- One key for both uses, with a question: the holder could not reconnect at night.
- One key without a question and a dialog of the app: a program that replaces the answer of the dialog passes it (same file).

Cost: the name in the dialog can be imitated by a program that starts with the same name (same file). A person who confirms a question that they did not cause lets a stranger in.

#### Joining a group is signed at the new device, and an act that only narrows is not signed

Reason: a member of the personal group opens the computer without a further act of its person. Without a signature a program of the user could hand the holder the record of a group of a stranger, and the stranger would open the computer once it is open to other devices. Turning 다른 기기에서 열기 off, taking a device off the list and ending a channel let nobody in, and a person who wants a stranger out should not wait for a question.

Rejected: a signature on every act. A program of the user that turns remote access off does no more than it can do by ending the holder.

Cost: the person at the new device answers two questions of the system, one for the proof of the keys and one for joining. A removal is a statement and is signed, because it holds on every computer of the group.

#### The signature of an act covers a number that the holder gave for it

Reason: a program of the user that kept a signed act could otherwise hand it over again after the person took the act back, such as the turning on of 다른 기기에서 열기. How long and how often the holder takes a number is in the spec `holder`. A statement holds the number in what is signed, so that one question of the system is enough. Another member does not check it, because it did not give it, and a statement that arrives twice changes nothing.

Cost: a person who answers the question of the system after more than a minute answers it once more.

#### An approval that was confirmed too late is thrown away and not signed again by the holder

When the holder refuses an act with `number not valid`, the app and the holder keep no copy of the signed bytes and give them to nobody, and the person confirms again.

Reason: other members do not check the number, so the refused bytes would count with them. The person did confirm that device, and an old approval that is brought again after a removal is stopped by the record itself.

Rejected: a second signature of the holder over each statement. It doubles the signatures of a record for a case in which the person confirmed.

Cost: a program that reads the memory of the app can carry the bytes to another member, and the device is then a member there.

#### Keys of the enclave are made and used through CryptoKit, in a small program in Swift

The program `hanji-enclave` answers five requests on its standard input: make, public key, sign, sign with a question, is there an enclave. The holder and the app program each start it for one request, and it ends with its answer, so that it takes no memory between two signatures. It keeps no key: each request carries the wrapped key, and the answer carries the result. A signature is the 64 bytes of r and s over SHA-256. The program ends with the status 13 for a wrapped key that is damaged or of another computer, which it does not tell apart, and with 14 for each way in which nobody confirmed.

The device key is made with `kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly`, because the holder signs behind a locked screen, and the approval key with `kSecAttrAccessibleWhenUnlockedThisDeviceOnly`, because a person confirms at an unlocked Mac.

Reason: CryptoKit is the documented way to restore a wrapped key without the keychain, and a program with an ad hoc signature did so in a trial. CryptoKit has no C or Objective-C header, so its types are reached through Swift (`secure-enclave/README.md`, The key and From Rust). A function of Swift that Rust calls inside one program needs `unsafe` on the Rust side, which the lint of Home forbids, and a program of its own that is spoken to through pipes needs none. The five functions, written in Swift, passed the Swift check of Home on 2026-12-22. They were not run in this form.

Rejected:

- `SecKeyCreateRandomKey` from Rust with a permanent key: it needs the data protection keychain, whose entitlement a provisioning profile has to authorize (`macos-keychain/README.md`, The two keychains).
- `SecKeyCreateRandomKey` with a key that is not permanent, restored from its attribute `toid`: that attribute has no public name and the restoring was not tried (`secure-enclave/README.md`, From Rust).

- The five functions as a library that is linked into the Rust programs: each call would be `unsafe`.
- The crate `security-framework` 3.7.0, which makes a key of the enclave without `unsafe` of ours: it leads to the two ways above (`secure-enclave/README.md`, From Rust).

Cost: one more program in the bundle, started twice, and a message through a pipe for each signature. The build calls `swiftc` of the Command Line Tools. The rule and the skill of Home for Swift hold for it. Not tried: whether macOS shows its question for a signature that a program without a window asks for, and under whose name.

#### A new device joins by a code that is shown at the member and typed at the new device

Reason: a code that a person types has far fewer bits than a pre-shared key may have, and a PAKE is the tool for it (`noise-protocol/the-framework.md`, Pre-shared keys; `noise-protocol/pairing.md`, PAKEs). SPAKE2 followed by a Noise handshake with its key as the pre-shared key is what Magic Wormhole runs in Dilation (`noise-protocol/who-uses-it.md`), so the composition is not new. The attacker in the relay gets one guess a code, 1 in 10,000,000. The code goes from the member to the new device because the opposite direction is what GhostPairing used: a page showed the victim a code to type into their own WhatsApp (`noise-protocol/pairing.md`, A person who is deceived).

Rejected:

- Digits that both screens show and the person compares, with a commitment before them: it would need no PAKE crate, only `snow` and a hash. But a person who presses 맞아요 without looking lets the attacker in, and when the digits are typed instead of compared, as iTerm2 does (`noise-protocol/pairing.md`, A key in a QR code), the person goes to each computer twice. It is the way to change to when the review of the crate `spake2` fails; steps 5 to 8 stay as they are.
- Digits from the handshake hash without a commitment: an attacker in the relay searches for keys that give the same digits (`noise-protocol/pairing.md`, Short authentication strings).
- The key of the member in a QR code: it moves trust over a camera, and between two Macs a person has to hold one laptop before the other.
- A link or a long code sent through a messenger: whoever reads the messenger joins.
- CPace: its Rust crate cites a draft of an older line than the one that is with the RFC Editor (`noise-protocol/rust-crates.md`, PAKE crates; `noise-protocol/pairing.md`, PAKEs).

Cost: a person who reads the code to a stranger on the telephone and then confirms the name lets the stranger in. The screen says that the code is for nobody else, and shows the name. A compromised new device can pass the pairing on to a third one (misbinding), which no protocol of this kind prevents (`noise-protocol/pairing.md`).

#### Four digits name the room, seven are the secret and one checks

Reason: the relay has to bring two ends together without learning the secret, which is how Magic Wormhole divides its codes. A wrong entry uses the code up, so a slip is caught before anything is sent. The last digit is that of the scheme of Damm, which finds each single wrong digit and each exchange of neighbours. Five minutes is the time of the link of Rex (session notes, `decisions.md`), between the 2 minutes of iTerm2 and the 10 of Matrix (`noise-protocol/pairing.md`). Three failures and ten minutes leave an attacker 3 guesses in 10,000,000 each ten minutes in which a person goes on trying.

The two devices hold the bound of one guess, and not the relay: the approving device gives the code up after one proof that fails, and counts a device that leaves the room before its proof as a failed attempt. A device that learned that its guess was wrong could else leave without a failure being counted, and codes could be guessed at one after the other without the stop.

Rejected: words in place of digits. The words of the known lists are English, and the people who type them work in Korean. Leaving the bound to the relay, which is the attacker here.

Cost: three cuts of the network before the proof stop the pairing for ten minutes too.

#### A person compares digits that the keys give, and a name decides nothing

A screen on which a person approves a device, lets one in or removes one shows beside the name 20 decimal digits in five parts of four, which follow from the three public keys of the device. The digits are shown and are not part of what is signed.

Reason: a stranger who saw the code can enter it first and send the name that the person expects, and the sign-in could name the device of a stranger as a colleague. 20 digits are about 66 bits, because fewer digits without a commitment can be searched for (`noise-protocol/pairing.md`, Short authentication strings).

Rejected: the name alone, for these two cases.

Cost: the person compares 20 digits between two screens. A person who presses on without looking is not kept from it.

#### A channel is `Noise_KK_25519_ChaChaPoly_SHA256`

Reason: both ends know the key of the other from the record. With KK the keys are inputs, so a wrong key makes the handshake fail by itself. The fault of libp2p, a key that the application had to check and did not, has no place to occur (`noise-protocol/rust-crates.md`, Faults of handshakes that teams wrote). KK gives the levels 2/4 at message 2 and 2/5 after it, was found better in secrecy and agreement than KK1, and is a fundamental pattern (`noise-protocol/the-framework.md`; `noise-protocol/proofs.md`, The patterns).

Rejected:

- IK, as WireGuard: the holder would read the key of the caller from the first message and has to look it up and compare it, which is the check that was forgotten elsewhere. Its use is a responder that does not know who calls, and the relay names the caller here.
- XK, as iTerm2: it fits a phone that knows the key of the Mac and is not known to it.
- XX with a static key that the identity key signs, as libp2p: the same check again, and a signature over a static key without an end lets whoever takes that key once be the device for ever.
- P-256 in Noise, so that the enclave performs the Diffie-Hellman: the specification names no P-256 (`noise-protocol/the-framework.md`, Names and primitives), it would need an implementation of `Dh` of our own inside `snow`, and an advisory of `snow` was on P-256 (`noise-protocol/rust-crates.md`).
- TLS 1.3 between the devices with rustls, which wolfSSL argues for: its provider is a C library (record `2026-12-19-rustls-marked-ring-as-deprecated-for-a-new-crate`), and certificates would have to stand for the record.

Cost: KK shows a passive attacker who has a guess at both keys whether the guess is right. The relay knows both devices anyway.

#### The device key signs the handshake hash in the first frame of each side

Reason: the channel key lies in a file, because the enclave holds P-256 alone. The signature makes a copy of that file worth nothing. Signing the handshake hash is the use that the specification names for it (`noise-protocol/the-framework.md`, The transport phase), and the texts before the hash differ for the asking and the answering side and from the texts of a pairing, of a statement and of the relay, because one key for several purposes is a fault that recurs (`end-to-end-encryption/faults.md`), as in Matrix, where a message did not separate two kinds of keys (`noise-protocol/pairing.md`).

Rejected: the signature alone over an NN handshake. The proof of who is there would then rest on our own step, and not on a pattern that was analysed. As it is, the guarantees of KK hold when the signature step is wrong, and the signature holds when the channel key was copied.

Cost: one use of the enclave a side for each opening. Its time was not measured.

#### The first message of a channel carries nothing and changes nothing

Reason: message 1 of KK can be replayed (destination level 2). The holder keeps only the state of the handshake, for 10 seconds, and applies the record after step 3.

#### The state of a channel moves only on a frame that authenticated

Reason: the faults of `flynn/noise` and of `snow` in 2024 and 2026 were states that moved on unauthenticated input or on a path of error (`noise-protocol/rust-crates.md`). Over a WebSocket order is kept, so the counter is implicit and one failure ends the channel, as in iTerm2 and Lightning (`noise-protocol/the-relay.md`, Replay and reordering). A handshake that met any error is thrown away and never retried, because the advisory of 2026 was on a retry.

Rejected: a window of counters, as in WireGuard. It is for a transport that loses and reorders.

#### The key of a direction changes after 1,000 frames, and a channel lives for one day

Reason: the count is known to both ends without a message, and Lightning does the same after 1,000 (`noise-protocol/who-uses-it.md`). It keeps what the relay recorded earlier from whoever takes the memory of an end later. The new handshake after 24 hours also heals after such a theft, which the one-way change does not.

Rejected: a new handshake every two minutes, as WireGuard. Each costs two signatures and a cut in the viewer protocol, and a terminal is a channel of hours.

#### No protection against a later quantum computer

Reason: `snow` offers no pattern for it that the specification or an analysis covers in the domain, and `clatter`, which does, says that it had no audit and had a fault in its PSK patterns in January 2026 (`noise-protocol/rust-crates.md`).

Rejected: a pre-shared key from the pairing mixed into each channel, as WireGuard offers. It would exist between two devices that paired and not between two that a third one approved.

Cost: whoever records the frames at the relay today and has such a computer later reads the sessions. What passes there should be judged with that in mind.

#### The record is a set of statements and not a chain

Reason: a chain, as in herdr-core and Tailnet Lock, forks when two members sign at once and then needs a rule of weights or a quarantine (`noise-protocol/a-group-of-devices.md`). A set has no order: two devices that have the same statements have the same members. What a hostile relay can do is to hold a statement back, and not to show two histories. A computer takes the union of removals, which is also what herdr-core does with a fork.

The rules, in full:

1. A device is known when it founded the group or a known device that may approve approved it. Removals play no part in this.
2. A removal counts when its signer is known and may remove.
3. An approval counts when its signer founded the group or has an approval that counts itself, may approve, and is named by no removal that counts or has the approval kept by every one of them. A renewal and the naming of an administrator count in the same way.
4. A device is a member when it founded the group or an approval of it counts, its place has not ended, and no removal of it counts.

The first rule does not read the second, and the third reads itself only one approval nearer to the founder, so the rules have one result for each set.

Rejected:

- A chain of entries: see above.
- One pairing for each two devices, without a group: a fourth computer needs three pairings, and a lost one three removals.
- A list that the relay or the sign-in keeps: the frame gives trust to the key of a device and to the approval at the computer, and lets the sign-in tell only whose a device is.
- MLS: it makes a key for a group that reads the same messages, and here two devices talk at a time.

Cost: a removed device that kept its keys can sign removals that count, and so can throw members out, not let anybody in. The way back is a new group. A removed key never returns, so a device that was removed by mistake pairs again with new keys. An administrator is made an ordinary member only by a removal and a new pairing.

#### Membership follows from the founding by approvals that count, and an administrator is made by an administrator alone

These are the rules 1, 3 and 4 above. In an organisation group only an administrator may approve, renew and name an administrator. An approval that a removal drops takes with it each one that rests on it.

Reason: a member that is no administrator could else name itself one, and its approvals would count from then on. A device that a thief let in through a first device of his own would else stay when the lost device is removed.

Rejected: dropping only what the removed device signed itself, for that second device.

Cost: a removal can take out devices that the removed one did not approve itself. The screen of the removal lists them under the one that they go with.

#### A statement whose signer is not approved yet waits

It waits outside the record and is judged again when the record grows. The record and what waits together have no more statements than a record may have, and what waits gives way.

Reason: statements arrive in any order, and an approval that came before the one of its signer would else be lost for good at that device.

Rejected: dropping it. The same statements would then give other members in another order.

Cost: memory for statements that may never count, within the bound of a record.

#### Each statement says whether a device that does not know its kind may go on

The mark is under the signature, in every kind and from the first version on. After a statement whose mark says no, a device that does not know the kind opens and takes no channel of that group until it runs a version that does.

Reason: a later kind that narrows trust would else not reach an older holder, and nobody would be told. The mark can only be added before the first statement is signed.

Rejected: closing on every unknown kind. It locks a person out of each older computer for a harmless new kind.

Cost: a kind that narrows closes the older computers of the group until they are updated.

#### A removal goes to the relay at once, also from a computer that is closed to other devices

With 다른 기기에서 열기 off the holder connects for statements alone, takes no channel over that connection and ends it when the relay has the removal. Until then it tries again, and the app says that the other computers do not know of the removal yet.

Reason: the removal would else stay at that computer, and the others would go on letting the lost device in.

Rejected: handing it over when the person next opens the computer to other devices, which may never happen.

Cost: a computer that is closed to other devices still connects to the relay at a removal.

#### A program of the user that puts older files back is a stated limit

A program that puts an older file of the record or of the list in the place of the present one can bring back what was taken away.

Reason: such a program can use the shells of that computer already, and the relay gives a missing removal back before a channel opens. The list is in no relay, so nothing gives an entry that was taken off it back.

Rejected: a signature of the device key over the files. A program of the user can use that key, and an old state keeps its signature. Rejected for now: a count of the changes in the keychain, against which the holder compares its files. It is a later hardening, after a trial of what the keychain does with a certificate of our own.

Cost: a stranger who worked through such a program can come back in after a removal while the relay holds that removal back as well.

#### A removal says which approvals of the removed device stay

Reason: revoking a signer in Tailnet Lock takes the authorization from every node that it signed (`noise-protocol/a-group-of-devices.md`), which would throw out every device of a person whose first laptop was lost. Keeping all of them would keep a device that a thief approved. Without a trusted clock nobody can tell the two apart but the person.

#### A computer lets devices of the organisation in one by one

Reason: an opened channel is the whole account of the person of that computer. A switch for the whole organisation would give every administrator, and whoever takes over the device of one, the shells of every computer that turned it on.

Rejected: a switch for the whole organisation. It could be added for a shared computer without a change of the record.

#### A place in the organisation ends after 90 days, a place in a personal group does not

Reason: nobody can prove to a computer that the relay is holding a removal back. An end by time bounds it. WhatsApp uses 35 days and Nebula one year (`noise-protocol/a-group-of-devices.md`), and 90 was chosen between them, without a measurement. In a personal group an end by time would lock a person out of their own computer. There the app names the computers that do not have a removal yet. As in herdr-core an administrator has no end, or an organisation could lock itself out.

Cost: an administrator confirms once in three months. When nobody does, the members lose the computers of the others until it is done.

#### Getting back in needs a computer that is left, and there is no recovery code

Reason: each computer that holds shells is a member with an approval key of its own, so sitting at it is an ordinary pairing and no further way has to be built. Keybase and Signal also add a device only from one that is in (`noise-protocol/getting-back-in.md`). Nothing is lost with a group but the work of pairing anew, unlike with encrypted records, for which others keep a recovery key.

Rejected:

- A recovery code on paper: it opens every shell of the person for whoever finds it, and Tailnet Lock shows what the loss of such secrets costs.
- Recovery by an administrator of the organisation: the domain says that it is safe only once keys are authenticated (`end-to-end-encryption/recovery.md`), and it would open the personal computers of a member.

Cost: a person who loses the laptop on a journey reaches no computer until they sit at one.

#### A viewer on another device may do everything but change trust and replace the holder

Reason: a shell of the account can already do what each message of the viewer protocol does, so a narrower set would stop nobody and would make the second computer a lesser one. What a shell cannot do is to answer the question of the system on the screen of the computer, and exactly those acts are kept there.

Rejected: a mode that only looks. It fits a guest, and there is none: each device is one of a person whom the computer let in. The place to add it is the list of the computer.

#### The channel to a computer ends when the window leaves it

Reason: the window shows one holder at a time (the spec `window`), so a channel to another one would carry what nobody sees, and would keep that computer awake. It ends only after the window changed, so a chosen computer that does not answer takes nothing from the person.

Rejected: keeping the channel open to come back at once. A viewer that attaches anew gets the present state in any case.

Cost: a person who works on two computers sees the agents of one at a time. An agent on the other one that waits for an answer is not shown.

#### A computer that sleeps is not woken

Reason: a sleeping computer keeps no connection to the relay, and the relay has no way into its network. The holder therefore keeps a computer on its power adapter awake while 다른 기기에서 열기 is on, and one on its battery while a device is attached (the spec `holder`).

Rejected: keeping a computer awake only while a device is attached. A Mac on its power adapter that nobody uses would sleep while its agents work, and could not be reached. Keeping it awake on its battery without an attached device as well. It would keep a laptop from sleeping day and night for a visit that may not come.

Cost: a computer on its battery that fell asleep before a person opens it from elsewhere cannot be opened until somebody wakes it, and neither can a laptop with its lid closed. That a closed lid brings the sleep also on the power adapter, while `caffeinate -s` runs, was not tried (By hand, step 12). The text for a computer that is not connected names the sleep for that reason. The relay may still count the connection of a computer that just fell asleep, so the app gives up an opening that is not answered within 10 seconds, the time after which a holder gives one up.

#### The relay is one object a group, and one object a pairing room

Reason: each member keeps one connection, over which frames to several devices pass, and the record that the relay needs to check a member is in the same object. The advice is one object for each session and none for all (`cloudflare/durable-objects.md`, Why two connections need an object). The Worker compares the group with the list of the operator before it wakes an object, and an upgrade that it refuses is not billed to the object (same file, Who connects). The group travels in a header, because the logs of the edge hold paths.

The entries of one address into pairing rooms are counted by an object of its own, `Entrance`, because no room sees the entries into the others. It keeps the count in memory, stores nothing, and is named by the SHA-256 digest of the address.

Rejected:

- An object for each pair of devices: a holder would keep a connection for each device that may come.
- The rate limiting binding for the counts of the spec: it counts by approximation and in each location (same file). The object counts.

Cost: the whole group is where the first of its devices connected. All of them being in Korea, that is close for each.

#### The relay keeps no frame

Reason: a relay that kept frames for a peer that was not there filled its memory (`cloudflare/durable-objects.md`, What projects report). `send()` can also drop a frame in silence, so acknowledgement is between the two devices. With 256 KiB on the way at most, what the object holds for a channel is bounded by honest ends, and by the limit of frames for others.

#### A device keeps itself below each bound of the relay

A device sends at most 100 frames a second over one connection, summed over its channels, and has at most 100 on the way that were not acknowledged. What goes above that waits and is joined where it can be. The 60 connections a minute of a group count only those that did not prove themselves.

Reason: three viewers of terminals that print much, or a paste of 20 MB over a fast line, would else pass the 200 frames a second of the relay and be cut, again after each reconnection. A group of 64 devices would not come back within a minute after a cut. 100 is half of the 200, because a line that held frames up delivers those and the new ones within one second.

Rejected: letting the bound of the relay cut the connection and connecting again.

Cost: output for several viewers of one computer shares the 100 frames.

#### A pairing room has its own bounds in place of those before a proof

The 15 seconds and the 8 KiB before a proof hold for a connection to the place of a group, and not for one to a room. The largest frame and the 200 frames a second hold for both.

Reason: a new device has nothing to prove to the relay, and it waits in the room for the person to approve it. After 15 seconds its connection would be closed, and no pairing that takes longer would end well.

Rejected: one bound for each connection of the relay.

Cost: a stranger can hold a room that a member opened for up to 5 minutes and send 8 MiB into it.

#### The relay is written in TypeScript, and shares cases with the Rust crate

Reason: the Worker needs a small part of the rules, whether a device is a member. A difference between the two sides refuses a device or lets one use the relay, and opens no shell, because the holder decides by its own record. One file of cases (statements in, members out) is run by both.

Rejected: the Rust crate built for WebAssembly inside the Worker. It would give one source of the rule, and brings a second build and bindings; the domain holds nothing on it.

#### The connection to the relay uses `tungstenite` with rustls

Reason: TLS hides from the network what the relay learns, and nothing that passes in a channel rests on it. The WebSocket of the system is out of reach under the checks of Home: from Rust each of its calls is `unsafe`, and in Swift it answers through a closure that the system runs later, which the rule of Home for Swift refuses. `tungstenite` 0.30.0 with rustls has no `unsafe` of ours. rustls has two providers, `ring`, which it marks as deprecated, and `aws-lc-rs`, a C library (records of 2026-12-19). `ring` also compiles C. The provider in pure Rust, `rustls-rustcrypto`, is a pre-release (0.1.0-pre.0, crates.io index, 2026-12-22). So the provider is `aws-lc-rs`, as an exception of the frame: the system leaves no other way that the checks accept. It is the way for Linux later too.

Rejected:

- `NSURLSessionWebSocketTask`, which is part of macOS, takes the certificates and the proxies of the system and gets its fixes with it: for the reason above.

Cost: a C library in the binary. The certificates of the system are read through `rustls-platform-verifier` 0.7.1, whose `unsafe` is its own, and a proxy that the system is set to is not followed. The tests of the holder take both crates through TLS to a relay of the tests. A test of the holder joins them to the real relay under `wrangler dev`, also after that relay started again, and passes. Neither crate was tried with a deployed relay.

The build is given the host of the relay in the variable `HANJI_RELAY`, and the port is 443. A build without it serves the terminals, writes `relay-not-named` into the log, reaches no other device and answers a setting up as not made. Reason: the host is known only once the relay has its place, and the terminals do not need it.

#### Waits double from one second to one minute, and a deploy is an ordinary cut

Reason: a deploy resets an object that is still active after `max_delay`, 300 seconds by default, and a server of the network may restart at any time; no hook runs before it and no page tells the server how to announce it (`cloudflare/durable-objects.md`, What ends a connection). iTerm2 left Durable Objects because clients on bad networks connected hundreds of times an hour, each billed (same file). With the waits a device makes at most about 127 attempts an hour, computed from half of 60 seconds. The random part keeps the devices from coming back in one moment.

#### Input is not sent again after a cut

Reason: a viewer cannot know whether the last frame arrived. A command that runs twice can do damage that a command typed again by a person does not. After a handover the holder tells the count of what it handled, and there the rule of the spec `holder` holds.

What is typed or pasted while there is no channel is not kept either. When there was some, the app asks the person after the reconnection to look at the screen, in a question that takes every key until 계속 입력 is pressed. The rest of a half typed command would else reach the shell and run.

Rejected: keeping the keys of a cut and sending them later, and going on without the question.

Cost: the person types again what was lost.

#### Settled while the scenarios were reviewed

- New keys are made only after the app named each group in which the computer loses its place and the person confirmed. They start with an empty list and with 다른 기기에서 열기 off. Reason: it lets less in.
- An act without an answer is not shown as done and not kept for later. Reason: the holder decides where the app and the holder differ.
- The app raises the question of the system once for each press of a person in its window, and no command of hanji raises it. Reason: fewer questions are raised.
- A new code of a member ends the one before it and its pairing. Reason: one code at a time lets less in.
- A code that no device entered neither counts as a failure nor breaks the row of failures. Reason: it lets fewer guesses through.
- A device that sends a key under which the record names another device is refused. Reason: it lets less in.
- A name has 1 to 64 characters as a reader counts them, at most 1,024 bytes, and one that can be seen. Reason: it is the bound of the name of a tab, and fits into a statement of 4 KiB.
- Devices of one name are numbered in the order of their approval, with the removed ones counted. Reason: the number follows from the statements alone, and passes to no other device.
- The only administrator may remove itself, after a warning. Reason: a removal narrows and is not refused.
- A holder whose record holds its own removal lets no device in through that group. Reason: it lets less in.
- On the screen of a removal each entry is marked to go until the person marks it to stay. Reason: the mark that lets less in comes first.
- The ninety days are counted by the clock of the computer that judges, which counts as no earlier than the newest statement of an administrator that counts. Reason: it lets less in. A clock that is behind is not noticed without a newer statement, and an administrator whose clock is far ahead ends places early.
- Of more statements than a record takes, each device keeps the founding and the removals before all others, and of the others those that were signed first. Reason: the same statements then give the same members in whatever order they came.
- The naming of an administrator falls under the 768 statements for what is no removal. Reason: the last 256 are for removals alone.
- Joining a personal group turns 다른 기기에서 열기 off. Reason: it lets less in.
- After 다른 기기에서 열기 was turned off, or a person ended a channel, the holder acts on no further frame of it and ends it within 1 second. Reason: it is the rule for a device that is no longer let in.
- An entry that was taken off the list, or that ended with the place of its device, counts again only after a new act of the person. Reason: it lets less in.
- A holder keeps one unproven opening of each device, and a new one takes its place. Reason: a device has one connection as a viewer in a group. A relay that makes up requests of eight devices can still fill the places.
- A refusal that comes before the proof of the holder changes only the text that the app shows. Reason: it can be of the relay.
- A frame that does not authenticate counts as a cut for the wait, the notice and the lost input. Reason: the person sees the same.
- The viewer opens the next channel shortly before the old one ends after a day, and goes over between two messages. Reason: no input is lost. The device counts as two viewers for a moment.
- What is on the way is shown before anything newer, up to 26 seconds of old output at 10 KiB a second. Reason: it follows from the 256 KiB, and a smaller bound can be added later without a change of the channel.
- Output waits for more for at most 50 milliseconds. Reason: that is what 20 sendings a second leave between two.
- An end of which a frame was not acknowledged for 45 seconds treats the channel as cut. Reason: it is the time for silence. A line that takes less than about 6 KiB a second is cut by it while much output waits.
- The list does not say which computers can be opened now. Reason: the app learns it when the person chooses one.
- A computer that is in both groups is opened through the personal one. Reason: that needs no further act at that computer.
- A choice that did not open a channel is over, and closing the window ends the channel. Reason: the app opens no computer by itself that the window does not show.
- The relay deletes what it stored for a group that left its list. Reason: it keeps less, and the devices bring their records again.
- The relay takes the statements that an unknown device brings before it refuses the device, each checked. Reason: the identity of a group is the digest of its founding, so the relay can check a first record by itself.
- A device whose connection was replaced by a second one does not connect again by itself. Reason: the copy that was opened last stays.
- The relay passes frames of a viewer to a holder and of a holder to its viewer alone. Reason: a channel is a connection between these two.
- One address takes at most half of the 8 unproven connections and of the 60 a minute. Reason: one address alone can then not keep a group out. A stranger with several addresses who knows the identity of the group still can.
- A member has one room at a time. Reason: it has one code at a time.
- A refusal with a reason is a failure like the others, and the attempts go on at the longest wait. Reason: a computer at which nobody sits has to come back when its group is listed or its place renewed.
- A change of the network within 10 seconds after the start of an attempt starts none. Reason: the lookup of the name, TLS and the answer of the relay have these 10 seconds together.
- A press of 지금 다시 연결 during an attempt sets the wait back and starts no second one. Reason: the attempt that goes on is the one that the person asks for.
- A connection to the relay is asked for a sign of life after 15 seconds of quiet and is cut after 45. At most 1 MiB waits to be sent over it. TLS is of version 1.3 alone. No reason was recorded for these.
- The program of the enclave has 10 seconds and is then ended, except for a signature that asks the person. Reason: a person takes the time that a person takes, and nothing else may hold the holder up.
- While the sign-in does not answer, the relay goes on with the groups that it named last. Reason: the devices of one person work without the sign-in, and the list of the relay opens no shell. Where a sign-in is configured, its answer takes the place of the list of the operator. The relay asks it without telling anything and waits 3 seconds for `{ "groups": [...] }` with the identities of the groups. No reason was recorded for this form, and it is settled anew with the service.
- Refusals of devices that no record holds become one line an hour for each reason in the log of access. Reason: a line a minute would fill the 2 MiB within days.
- While lines of the log of access cannot be written, the channels go on and the app says that the openings are not logged. Reason: records that cannot be saved are told in the same way. The count of the dropped lines is lost with the holder.

### How it is checked

| Requirements | Check |
| --- | --- |
| Pairing: one attempt, the end after five minutes, no half state, the kept identity of the group | Quint model `pairing.qnt`, replayed against `hanji-channel`, and tests |
| Record, who may approve and remove, removal, kept approvals, end by time, list of a computer | Quint model `group.qnt`, replayed against `hanji-trust`; property tests that shuffle and repeat the statements |
| Proofs of both ends, binding, changed, repeated, exchanged and dropped frames, change of keys, limits | Tests of `hanji-channel` with a relay in the test that changes, repeats, drops and leads astray, for each byte of each message of an opening and of a pairing up to its proof, and for every 61st byte and the last of each message after the proof |
| The handshakes themselves | The test vectors of the crate `snow`; and as a second reading, both patterns between `snow` and `noise-rust-crypto` 0.6.2 in tests alone. The hybrid with SPAKE2 has no vectors |
| Signatures | What the enclave signed is verified by `p256`; the 218 public cases of Wycheproof for P-256 whose signature has the 64 bytes that hanji reads, 71 of them ones that must fail, in `hanji-trust` and in the relay |
| Every parser of bytes from outside: statement, frame before its proof, card, message of the relay | A fuzz target each: no panic, no memory above the limit of its input, and what is read and written again is the same bytes. Of a request of another version only its beginning is compared, because the reader keeps nothing of what follows the version |
| Relay: list, challenge, sender, limits, rooms, storage, log | Tests in `workerd` through `@cloudflare/vitest-plugin`, with `evictDurableObject` for a sleeping and for a cut object and a client in TypeScript, and a test that joins the real `carrier` to `wrangler dev` |
| Reconnecting, a new version of the relay, no input twice | A test that stops and starts `wrangler dev` below two attached processes. The reset of an object by a real deploy was not tried locally (`cloudflare/durable-objects-declaring.md`), so it is also a step by hand |
| What the relay learns | A test relay that writes down each byte, and a search in it for marked words that were typed, printed, and used as title, folder and code |
| Acts on trust: which are signed, which holder gets them, none over a channel | Tests of the holder with both sockets, each act with a signature that holds, one that does not and none, and each signed act a second time and with another number than the signed one; and each act as bytes in a channel |
| The channel of a computer that the window left | A test of the app with two holders and a test relay: there, back, and a computer that does not answer |
| A computer that sleeps | A test holder that stops answering while the relay still counts its connection, and by hand |
| The words on the screens | Read against `disciplines/design/content.md` |

#### What the models state

`group.qnt`: four devices, one of them never approved, and one that is removed; each holder has its own set of statements; the relay delivers any subset in any order, repeats, and makes up statements that carry no signature of a member. Invariants:

1. Nobody comes in alone: each member of a record is reached from the founder by approvals, each signed at a device that was a member, with a person present.
2. No state changes on input that was not authenticated: in each step that takes in a message whose signature or tag does not hold, the state after it is the state before it, apart from the end of that one pairing or channel.
3. A removed key stays out: from the step in which a holder has the removal on, the device is never a member there.
4. Equal sets give equal members, for the way that adds one statement at a time and for the way that reads all of them.
5. An open channel is allowed: for each open channel the record, the time and the list of the holder admit its device now.
6. A device removed from the personal group has no channel through the organisation.
7. The relay and the sign-in have no step that makes 5 true for a device that was not let in.
8. A statement of a removed device counts only when each removal that counts keeps it.
9. The place of a member of an organisation that is no administrator ends 90 days after its last approval or renewal.

`pairing.qnt`: one person, one approving and one new device, and an attacker who sees, holds back, changes and makes up messages and may guess once. Invariants: a code is tried once; the approval names the keys of the device that proved the code, unless the guess was right; either both devices changed or, after a cut, the new device alone is behind; no name and no key leaves before the proof (2 above holds here too). The replay leaves out the right guess and the module `groupThatIsExchanged`, which the checker alone runs; the reason was not recorded. The pause after three failed codes is not in the model, and tests of `hanji-channel` and of the app check it.

Each safeguard is a constant that a run turns off, and each must then break its invariant (`quint/README.md`, What a command shows). The end by time is modelled by ages and not by a clock (`quint/time-and-limits.md`). The models take signatures, the PAKE and the encryption as perfect, so they show nothing of the cryptography.

#### What cargo-anneal covers

Five functions over integers and booleans, which Profile v1 reads (`cargo-anneal/rust-it-reads.md`):

| Function | Statement |
| --- | --- |
| `may_open` | True only when the switch is on, the proof held, the device is not removed from the personal group, and it is a member of the personal group, or a member of the organisation whose place has not ended and that is on the list |
| `approval_counts` | True only when the signer may approve and either is not removed or every removal keeps the approval |
| `place_holds` | True exactly while less than 90 days passed, without an overflow for any two times |
| `longest_wait` | Between 1 and 60 seconds, and, after a wait of at most 60 seconds, never below that one until it is set back |
| `may_send` | Never true when more than 256 KiB would be on the way |

The functions that walk the statements and call these are covered by the model and by tests, not by the proof.

#### What each borrowed part rests on

| Part | Rests on | Not covered by it |
| --- | --- | --- |
| Noise KK | Noise Explorer confirms the goals of 12 fundamental patterns in a symbolic model (reading: KK is one of them, being among the interactive ones of the specification); the analysis with Tamarin of 2020 (`noise-protocol/proofs.md`). Whether KK is among the eight patterns of the computational proof was not checked | The code of `snow`; the signature after it |
| Noise NNpsk0 with a key of SPAKE2 | The use in Magic Wormhole. The specification claims no level for PSK patterns | A published proof of the composition: none was found in the domain |
| SPAKE2 | RFC 9382, informational; it was not the choice of the CFRG | The crate, which has other constants and another transcript than the RFC and leaves out its cofactor |
| Signature over the handshake hash | The section on channel binding of the specification | Our texts and their order |
| `snow` | Audit by Trail of Bits, 2024, ten findings, eight resolved | The two that are open: ephemeral keys are not cleared from memory, and `fallback`, which is not used. The changes since 0.9 |
| The record | Nothing but the model and the tests here | |

#### What stays unverified

- The composition as a whole. No outside person has read it, and no model of its cryptography exists. A model in ProVerif of the pairing and the opening would be the next step, and no tool of the repository covers it.
- `spake2` 0.4.0 says of itself that it never had an audit and is probably not constant in time. One attempt a code leaves an attacker one measurement of a secret that is then dead. Its source was read against RFC 9382. Its M and N are those of the older Python library `spake2` and not those of the RFC, and it derives the key from another transcript, so the vectors of the RFC do not fit it. Both ends of a pairing are hanji, so nothing else has to understand it. How the two constants were drawn was not looked up. A received point that is not on the curve is refused. One outside the subgroup of prime order is not, and the shared point is not multiplied by the cofactor, which the RFC does. Reading: such a point changes the shared point by one of 8 values at most and tells nothing of the code, so a wrong guess stays one guess.
- `p256` 0.14.0 says that its arithmetic never had an audit. It only verifies here, on public values, so its timing gives nothing away.
- Whether keys and codes stay in memory after use. `zeroize` clears our copies, and not those inside `snow` and `spake2`.
- Whether the key of the enclave signs with a locked screen from a process that launchd started. The module was written without a trial of it, and step 4 by hand is the first to show it.
- That a deployed Worker verifies signatures of P-256 as `workerd` does on a Mac, where the tests of the relay show it.
- The delay of a key through the relay from Korea. No measurement was found (`cloudflare/durable-objects.md`).
- Whether the platform of the relay keeps or shows a request in a place that its operator cannot turn off, such as a live tail. The configuration turns off observability, logs, traces and logpush (`relay/wrangler.jsonc`).
- Whether each character without a form is left out when two names are compared. The table was compared with the properties of Unicode 18.0 that node holds: it lacks 30 marks of format of Arabic, Syriac, Kaithi and Egyptian hieroglyphs, and has the empty braille pattern beside them.

#### Measurements

- `footprint -p <pid of the holder>` with remote access off, on without a viewer, and with one viewer attached, against the limits of the spec `window` for both processes together.
- The time from a key to its echo in a viewer over the relay, 1,000 times: median and the 99th of 100. Reported, without a limit in the spec, because the network decides it.
- The time of one signature of the enclave and of one opening.

#### By hand, with two computers

The first five need the real relay, which is asked of the team member by name at its time.

1. Pair a second Mac by the code. See the name at the first and confirm with Touch ID. The second one shows the first under 내 기기.
2. Open the first Mac from the second over the network of a telephone. Type a Korean sentence, open the drawer, run a command. Both windows show it.
3. Close the lid of the viewing Mac for ten minutes and open it. The present screen is there within a few seconds, without a question.
4. Lock the screen of the first Mac and switch its Wi-Fi off and on. It is reached again without anybody touching it.
5. Deploy the relay while both are attached and a program prints. Both come back and the program went on.
6. From the second Mac, start 기기 추가 on the first one through a shell. The question of the system appears on the first Mac alone.
7. Remove the second Mac at the first one while it is attached. Its window says so within a second, and it does not get in again.
8. Look at the dialog of the system for each act: it names the act and the device. The name of the program in it comes from macOS: a trial with a command-line program showed the name of its file (`secure-enclave/README.md`), which is `hanji-enclave` here.
9. Copy the folder of the keys to another Mac. hanji there reports the keys of another computer.
10. Close the lid of the first Mac while the second is attached. The second one says since when the connection is cut. Open the lid: the present screen comes back without an act at either Mac.
11. Let the first Mac sleep on its battery, and choose it at the second. The text for a computer that is not connected is there within 10 seconds, and the first Mac sleeps on.
12. Turn 다른 기기에서 열기 on at a laptop on its power adapter, without an external screen, see `caffeinate -s` in the output of `pmset -g assertions`, and close the lid. The laptop sleeps, once without a device attached and once with one. When it does not, the requirement `A laptop with a closed lid sleeps also while a device is attached` has to say what holds there. The code that starts `caffeinate` was written without this step.

#### The cost of the relay

Prices of `cloudflare/durable-objects.md`: 20 incoming messages are a request, $0.15 a million beyond the first million of a month, 400,000 GB-s included, $12.50 a million beyond, on the plan from $5 a month. Computed, not measured, with 10 ms a message, which is the figure of the examples of Cloudflare.

| Two devices, one group, a day | Messages | Requests | GB-s |
| --- | --- | --- | --- |
| Attached for 8 hours, one tenth of it with full output (20 sendings of output, 5 of input, 2 acknowledgements a second) | 87,360 | 4,368 | 112 |
| Full output for 24 hours | 2,332,800 | 116,640 | 2,986 |
| One member that sends 200 frames a second for 24 hours, the limit of the spec | 17,280,000 | 864,000, $0.13 | at most 11,059 |

The first row fits into a day of the free plan (100,000 requests, 13,000 GB-s). The second does not by its requests, and on the paid plan it is 3.5 million requests a month, $0.37 beyond the $5. An object that never sleeps uses 331,776 GB-s a month, which is inside what is included for one group and not for two. A connection is one more request, so 127 attempts an hour of one device for a whole day are 3,048.

A limit of spending does not stop messages on open sockets (same file), so the limits of the relay are what bounds the cost.

#### Until the sign-in exists

The operator writes the identities of the groups into the configuration of the Worker. This leaves open:

- The operator learns the identity of a group from its person by hand. The app shows it with a button to copy it.
- Names of persons and devices are what somebody typed. Only the approval of a person connects a device with somebody.
- A person who left the organisation stays until an administrator removes the devices or 90 days pass, and the personal group of that person uses the relay until the operator takes it off the list.
- Anybody who can deploy the Worker can change the list. That gives the use of the relay and no shell.

#### What a hostile relay can and cannot do

| Can | Cannot |
| --- | --- |
| Refuse, delay and cut | Read or change what passes in a channel or in a pairing |
| See addresses, devices, their names, times and sizes, and guess from the pattern of sizes that somebody types | Bring a device into a record or onto a list |
| Hold a removal back from a computer until another channel or the 90 days bring it | Make a removed device a member where the removal is known |
| Guess one secret in 10,000,000 for each code that a person starts | Test guesses afterwards |
| Say that a computer is off when it is not | Pass another computer off as it |

The names of the devices could be kept from the relay by encrypting them for the group. It is left out: the record would need a key of the group that changes with each removal.

### Crates and unsafe

Versions and dates are those of the index of crates.io and of docs.rs on 2026-12-22. The licences were read in the manifests of the crates on 2026-12-23: MIT or Apache-2.0, `rustls` with ISC as a third choice, BSD-3-Clause for `curve25519-dalek`, ISC with Apache-2.0, MIT and BSD-3-Clause for the parts of `aws-lc-rs`, and the Unlicense for the two that are used in tests. Those of the crates that these bring were not read.

| Crate | Version | Use | Pure Rust | Audit |
| --- | --- | --- | --- | --- |
| `snow` | 0.10.3, Apache-2.0 or MIT, only the features for 25519, ChaChaPoly and SHA256 | Both handshakes and the transport. Not below 0.10.3, for the advisories of 2026 | Yes, and forbids `unsafe` in its own code | Trail of Bits, 2024, of an earlier version |
| `chacha20poly1305`, `curve25519-dalek` 5.1, `sha2` 0.11 | by `snow` | Primitives | Yes, with instructions of the processor through `unsafe` inside | `chacha20poly1305` names one by NCC Group without significant findings; of the other two none was looked up beyond the page of the crate |
| `spake2` | 0.4.0 | The code of a pairing | Yes | None, by its own words. It brings `curve25519-dalek` 4 and `sha2` 0.10 as second copies. 0.5.0-pre.0 would not, and is a pre-release |
| `p256` | 0.14.0, `ecdsa` alone | Verifying signatures | Yes | None, by its own words |
| `unicode-normalization` | 0.1.26, MIT or Apache-2.0, with the tables of Unicode 18.0 under Unicode-3.0 | Comparing two names in NFC. It brings `tinyvec` 1.13.3 (Zlib, Apache-2.0 or MIT) | Yes, with `unsafe` inside for characters that it makes from numbers | Not looked up |
| `getrandom` | 0.4 | The secret of a code, the numbers of a channel | Calls the system | Not looked up |
| `zeroize` | 1.9.2 | Clearing our copies of secrets | Yes | Not looked up |
| `tungstenite`, `rustls` with `aws-lc-rs`, `rustls-platform-verifier` | 0.30.0, 0.23.49, 0.7.1 | The WebSocket to the relay over TLS | No: `aws-lc-rs` is a C library, and the verifier calls the system | Not looked up |
| `noise-rust-crypto`, `noise-protocol` | 0.6.2, 0.2.1, Unlicense | Tests alone | Yes | None found |

`snow` 0.10.3 needs Rust 1.87 and `sha2` 0.11.3 needs 1.88. In the relay: `zod` 4.6.7 (MIT) at run time, which reads the headers of a request, the answer of the sign-in and what an object kept, and Wrangler to build it.

No crate of this part holds `unsafe`. The enclave is reached by the program `hanji-enclave`, in Swift, and the relay by `tungstenite`.

A wake is seen without a notice of the system: `CLOCK_MONOTONIC` goes on while the computer sleeps and `CLOCK_UPTIME_RAW` does not (`launchd-agents/against-a-timer.md`), so a jump between them is a sleep. The same file says that `Instant` does not count the sleep, so the ages of channels, of codes and of silence are taken from `CLOCK_MONOTONIC`. A change of the network is told by a socket of the routing table of the system, which `nix` opens without a call that is `unsafe`: a message that an address came or left is such a change. The holder and the app each listen to one. When the holder cannot open or read its own, it writes that to its log, and a connection that fails is what tells it.

### Domains read

- `noise-protocol/`: README, the-framework, who-uses-it, rust-crates, pairing, a-group-of-devices, the-relay, proofs, getting-back-in.
- `end-to-end-encryption/`: README, keys-and-wrapping, public-keys, leaving, recovery, faults.
- `cloudflare/durable-objects.md`, `cloudflare/durable-objects-declaring.md`.
- `secure-enclave/README.md`.
- `macos-keychain/`: README, access-control, reaching-the-keychain, rust-crates, security-command, tokens-in-the-login-keychain.
- `passkeys/README.md`, `one-time-codes/README.md`. From the second: the count of attempts and a code that is accepted once.
- `quint/README.md`, `quint/time-and-limits.md`, `quint/with-rust.md`; `cargo-anneal/` without `neighbours.md`; `rust/README.md`.
- `macos-app-windows/bundle-signing-and-updates.md`, in part.
- Records of Home: `2026-12-19-rustls-marked-ring-as-deprecated-for-a-new-crate`, `2026-12-19-ureq-3-6-builds-rustls-with-aws-lc-rs-and-3-5-with-ring`.
- Outside the domains, on 2026-12-22: the index of crates.io for twelve crates, and seven pages of docs.rs.

## Scenario review

12 runs searched the 611 requirements and 1341 scenarios of the six deltas, each run a part of one delta. They returned 1814 clauses, of which 579 were not shown or were shown in part, and 361 behaviours that every scenario of their requirement passed. The lists below hold those findings and 31 points that the cutting and the sorting raised.

A second run searched the 5 requirements of the delta `window` that changed when the app became two programs and the bundle four, with their 12 scenarios: `The app takes at most 40 MB beside its surfaces`, `The app and the holder take at most 120 MB together`, `Hanji.app holds its four programs`, `A window without a holder says why`, `Permissions outlive a build`. It returned 18 clauses, of which 11 were not shown or were shown in part, and 6 behaviours that every scenario of their requirement passed. The lists hold them in 15 rows, since clauses of one sentence that one scenario now shows share a row.

A third round of six runs, one for each delta, searched the 130 requirements that changed after 2026-12-22T06:38:13Z: 12 of `tabs`, 26 of `remote`, 15 of `window`, 24 of `lisp`, 25 of `holder` and 28 of `engine`. In the same order they returned 60, 153, 76, 174, 141 and 169 clauses, 773 in all, of which 10, 24, 11, 20, 16 and 27 were not shown or were shown in part, 108 in all, and 2, 11, 15, 9, 21 and 6 behaviours that every scenario of their requirement passed, 64 in all. Every verdict of these runs rests on reading.

A fourth run searched the 2 requirements of the delta `window` that changed when the presses through the accessibility interface were mended, with their 21 scenarios: `Changes are told at most once a second` and `A press acts on the element that was told last`. It returned 13 clauses, of which 1 was not shown, and 4 behaviours that every scenario of their requirement passed. Every verdict of this run rests on reading.

A fifth run searched the 3 requirements of the delta `engine` that changed when the copied text got a limit of its own and the reader of a state its refusals, with their 14 scenarios: `The strings of a program have limits`, `The clipboard is written and never read` and `A state that cannot be read is refused`. It returned 15 clauses, of which 6 were not shown or were shown in part, and 2 behaviours that every scenario of their requirement passed. Every verdict of this run rests on reading.

Ended: 2026-12-22T05:40:48Z
Ended: 2026-12-22T06:38:13Z
Ended: 2026-12-23T10:32:13Z
Ended: 2026-12-23T23:45:10Z
Ended: 2026-12-24T04:02:38Z

Cut:

- `engine`, requirement "`NUL` and `7F` are dropped": split. Split off from `Controls inside a control sequence are carried out at once`: that two bytes are dropped everywhere is another behaviour than that a control acts inside a sequence.
- `engine`, requirement "A parameter that is left out is the default of its sequence": split. Split off from `The parameters of a control sequence have limits`, with its scenario: a default is no limit.
- `engine`, requirement "A character is repeated": split. Split off from `A number in a sequence does not multiply the work`, with its two scenarios: what `CSI n b` does is another behaviour than the bound on the work.
- `engine`, requirement "A tab moves the cursor to a stop": split. Split off from `Tab stops stand at every eighth column`, with its scenario: how the cursor moves to a stop is another behaviour than where the stops stand.
- `engine`, requirement "Places can count from the margins": split. Split off from `Margins bound the scrolling`, with its scenario: the mode `CSI ? 6 h` changes places and not the scrolling.
- `engine`, requirement "Rows are inserted and deleted": split. One of the four parts of `Rows and cells are inserted and deleted`, with its two scenarios on rows; the sentence on what passes a margin is held in each part.
- `engine`, requirement "The region is scrolled by a count": split. One of the four parts of `Rows and cells are inserted and deleted`: `CSI n S` and `CSI n T` move the region whatever the place of the cursor.
- `engine`, requirement "Cells are inserted and deleted": split. One of the four parts of `Rows and cells are inserted and deleted`, with its scenario on cells.
- `engine`, requirement "A mode inserts each character": split. One of the four parts of `Rows and cells are inserted and deleted`, with its scenario: `CSI 4 h` changes how text is written.
- `engine`, requirement "The full reset": split. One of the two parts of `Two resets`, which stated two sequences with different results.
- `engine`, requirement "The soft reset": split. One of the two parts of `Two resets`, which stated two sequences with different results.
- `engine`, requirement "A mark without a character before it is dropped": split. Split off from `A character holds at most 16 code points`, with its scenario: it does not depend on the limit.
- `engine`, requirement "Without wrapping the last column is written over": split. Split off from `The wrap waits for the next character`, with its scenario: without wrapping no wrap waits.
- `engine`, requirement "A row of the main screen and of the history keeps its number": split. Split off from `The history is read by rows`, with its scenario: how rows are numbered is another behaviour than what a read gives.
- `engine`, requirement "Some changes begin another numbering": split. Split off from `The history is read by rows`, with its scenario: the end of a numbering and the result `history-changed` are a behaviour of their own.
- `engine`, requirement "A record without an app has that of the record above it": split. Split off from `The status that a program reports is kept as records`, with its scenario: what a child takes from its parent is another behaviour than that a report replaces a record.
- `engine`, requirement "A size without memory for it is refused": split. Split off from `A want of memory ends nothing`, with its scenario: a refused size and dropped output are two behaviours.
- `engine`, requirement "A digit never takes a parameter past its limit": split. Split off from `The rules of the parser hold for every state and every byte`: it is a rule over numbers and not over states.
- `engine`, requirement "A movement ends on the screen from every place": split. Split off from `The rules of the parser hold for every state and every byte`: it is a rule over places and sizes and not over states.
- `engine`, scenario "A byte from 80 on inside a control sequence" of "Controls of eight bits are not honoured": taken out. It showed that a sequence is cut off by text, and is now `Text begins inside a control sequence` under `A sequence that is cut off has no effect`.
- `engine`, scenario "A cluster arrives in two calls" of "Characters that a reader sees as one share a place": taken out. It joined the joining of clusters with the cut of a stream, which do not affect each other; its condition is now in `A character is cut` under `The place where a stream is cut does not matter`.
- `engine`, requirement "A sequence that is cut off has no effect": reworded. The clause that a byte from `80` on outside a string ends a sequence was added, since a scenario and the rules of the parser held it and no requirement on sequences did.
- `engine`, requirement "The cursor moves by these sequences": reworded. Line feed, `0B` and `0C` moved to the row of the movements that scroll at the edge, and a sentence says what those do there, since the scenario of a line feed in the last row went against the sentence that a movement stops at the edge.
- `engine`, requirement "The replies to queries are these": reworded. The clause that a query for a color that the caller did not set gets no reply was added, since only a scenario held it.
- `engine`, scenario "A program sends a query, a directory and a link" of "The engine reaches nothing but its caller": reworded. It names the clock, the message and the thread too, which the requirement lists with the file and the network.
- `engine`, scenario "A character is cut" of "The place where a stream is cut does not matter": reworded. It takes in the cut between the code points of one character.
- `engine`, scenario "A known last byte with another mark or an intermediate byte" of "A sequence that the engine does not know leaves no trace": reworded. It was `A known last byte with a private mark` and names the intermediate byte too, which the clause treats alike.
- `engine`, scenario "One parameter or one intermediate byte too many" of "The parameters of a control sequence have limits": reworded. It was `Twenty-five parameters` and names parameters after a colon and the intermediate bytes too, which the clause treats alike.
- `engine`, scenario "Zero and nothing" of "A parameter that is left out is the default of its sequence": reworded. It names a place beside a count, which the clause treats alike.
- `engine`, scenario "A line is drawn" of "A character is repeated": reworded. Its name was `A character is repeated`, which is now that of the requirement.
- `engine`, scenario "What was saved comes back" of "The cursor is saved and restored": reworded. It was `The look comes back` and names the character set, the counting from the margins and the three pairs of sequences too.
- `engine`, scenario "Cells are emptied with a background" of "Emptied cells take the background of the moment": reworded. It was `A row is erased with a background` and names a scroll, an insertion and a deletion beside the erasure.
- `engine`, scenario "An address or an id that is too long" of "Links": reworded. It was `An address that is too long` and names the `id` too, which the clause treats alike.
- `engine`, scenario "A used terminal is reset" of "The full reset": reworded. Its name was `The full reset`, which is now that of the requirement.
- `engine`, scenario "A program left its settings behind" of "The soft reset": reworded. It was `The soft reset` and covers each thing that the sequence sets back, and the history that it leaves.
- `engine`, scenario "One of each kind" of "The width of a character": reworded. It names a code point that joins the one before it, which had no scenario here.
- `engine`, scenario "A program counts code points" of "A program can turn the joining off": reworded. It shows that `CSI ? 2027 h` turns the joining on again.
- `engine`, scenario "A look, a query and a mode come in between" of "The wrap waits for the next character": reworded. It was `A look comes in between` and names the query and the mode too, which the clause treats alike.
- `engine`, scenario "Something that drops the wrap comes in between" of "The wrap waits for the next character": reworded. It was `A movement comes in between` and names the mode, an erasure, an insertion and a deletion too, which the clause treats alike.
- `engine`, scenario "Wrapping is off" of "Without wrapping the last column is written over": reworded. It states the 10 columns, which it took from a neighbour under the requirement that it left.
- `engine`, scenario "Colored text that ends at the edge" of "Erasing after a full row takes no letter": reworded. It names `CSI J` beside `CSI K`, which the clause treats alike.
- `engine`, scenario "A line that lies in the history and on the screen" of "A change of the columns wraps the lines again": reworded. It shows that the looks and the links stay too.
- `engine`, scenario "A caller knows an earlier numbering" of "Some changes begin another numbering": reworded. It was `The columns changed` and names the three other changes too, which the clause treats alike.
- `engine`, scenario "No number, or a number from elsewhere" of "A read gives the rows that changed since a number": reworded. It was `A number from elsewhere` and names the read without a number too, which the clause treats alike.
- `engine`, scenario "A directory that is not taken" of "The working directory": reworded. It was `A line feed in the path` and names the three other faults too, which the clause treats alike.
- `engine`, scenario "A program copies" of "The clipboard is written and never read": reworded. It names the empty first part, which the clause treats alike.
- `engine`, scenario "Nothing is copied" of "The clipboard is written and never read": reworded. It was `The data are not base64` and names another first part, `?` and data that are not UTF-8 too, which the clause treats alike.
- `engine`, scenario "Each mode" of "The modes that input depends on are told": reworded. Two modes of the table are on in a new terminal, so that setting and taking them back did not end in the value of the column.
- `engine`, scenario "A program sets and takes back" of "The keyboard flags of a program are kept in a stack": reworded. It shows the ways 1 and 3 beside the way 2.
- `engine`, scenario "More entries than there is room for" of "The keyboard flags of a program are kept in a stack": reworded. It shows that taking off more entries than there are leaves the flags 0.
- `engine`, scenario "An agent in the drawer is killed" of "A command that ended leaves its input modes behind": reworded. It names each of the modes that the clause lists.
- `engine`, scenario "An agent ends without taking its modes back" of "The end of the program puts the input modes back": reworded. It names each of the modes that the clause lists, and both screens.
- `engine`, scenario "Pairs that say nothing" of "What a status report may leave open": reworded. It names a value with a sign that is not allowed, which the clause treats like an unknown key.
- `engine`, scenario "A rule is broken" of "The rules of the parser hold for every state and every byte": reworded. The broken digit and the broken movement went to the two requirements that were split off.
- `engine`, scenario "Each recording on the main screen" of "The history takes no more memory than that of the reference": reworded. It was `The recording of Claude Code`, and the requirement holds for each recording on the main screen.
- `engine`, scenario "The byte 9C inside a title" of "Controls of eight bits are not honoured": written. No scenario showed that such a byte does not end a sequence.
- `engine`, scenario "In text and inside sequences" of "`NUL` and `7F` are dropped": written. The behaviour had no scenario.
- `engine`, scenario "BEL inside a DCS" of "A sequence that is cut off has no effect": written. No scenario showed that only `ST` ends a DCS.
- `engine`, scenario "Text begins inside a control sequence" of "A sequence that is cut off has no effect": written. It holds the scenario that was taken out of `Controls of eight bits are not honoured`.
- `engine`, scenario "Each kind at its limit" of "The strings of a program have limits": written. The limits of the clipboard and of a DCS had no scenario.
- `engine`, scenario "A string that is only read to its end" of "The strings of a program have limits": written. The limit of 0 bytes had no scenario.
- `engine`, scenario "An insertion and a deletion without measure" of "A number in a sequence does not multiply the work": written. Only the scroll had a scenario, and an insertion and a deletion add nothing to the history.
- `engine`, scenario "A new terminal that is too large" of "A terminal has 2 to 1,000 columns and 1 to 500 rows": written. Only the change of an existing terminal had a scenario.
- `engine`, scenario "A step up in the first row" of "The cursor moves by these sequences": written. The scroll at the upper edge had no scenario.
- `engine`, scenario "Several stops at once and back" of "A tab moves the cursor to a stop": written. `CSI n I`, `CSI n Z` and the left edge had no scenario.
- `engine`, scenario "One stop is taken away" of "Tab stops stand at every eighth column": written. `CSI g` had no scenario.
- `engine`, scenario "A pending wrap comes back" of "The cursor is saved and restored": written. The saved wrap had no scenario.
- `engine`, scenario "Each screen has its own" of "The cursor is saved and restored": written. The saved cursor of each screen had no scenario.
- `engine`, scenario "Margins are set" of "Margins bound the scrolling": written. That the cursor moves to the first place had no scenario.
- `engine`, scenario "A place below the bottom margin" of "Places can count from the margins": written. That the cursor stays between the margins had no scenario.
- `engine`, scenario "Rows are deleted between margins" of "Rows are inserted and deleted": written. The deletion of rows and the move to column 1 had no scenario.
- `engine`, scenario "The region is moved up" of "The region is scrolled by a count": written. `CSI n S` between margins had no scenario.
- `engine`, scenario "The region is moved down" of "The region is scrolled by a count": written. `CSI n T` had no scenario.
- `engine`, scenario "Cells are inserted" of "Cells are inserted and deleted": written. `CSI n @` had no scenario of its own.
- `engine`, scenario "One half is erased or moved away" of "Half of a wide character is never left": written. The halves that are erased or moved apart had no scenario.
- `engine`, scenario "Each end of a look" of "Colors and looks": written. The values that end a look show nothing in a new terminal, which the only scenario used.
- `engine`, scenario "A color with a part above 255" of "A faulty part of a look is skipped alone": written. The part above 255 had no scenario.
- `engine`, scenario "Looks that nothing uses any more" of "A terminal has at most 65,535 looks at once": written. The first step, in which unused looks make room and no line goes, had no scenario.
- `engine`, scenario "The look changes inside a link" of "Links": written. That a look does not end a link, and that the empty address does, had no scenario.
- `engine`, scenario "Links with long addresses" of "The links of a terminal have a limit": written. The limit in bytes had no scenario.
- `engine`, scenario "The second set" of "Line drawing characters": written. `ESC ) 0`, `0E` and `0F` had no scenario.
- `engine`, scenario "The older sequences" of "The alternate screen begins empty and saves nothing": written. `1047` and `47`, which do not save the cursor, had no scenario.
- `engine`, scenario "The screen is in use already" of "The alternate screen begins empty and saves nothing": written. A switch to the screen in use had no scenario.
- `engine`, scenario "A narrow character is joined by a wide one" of "Characters that a reader sees as one share a place": written. A cluster whose width comes from a later code point had no scenario.
- `engine`, scenario "The end of a wrapped row is written again" of "A row that lost its end no longer goes on": written. A character that is written without a wrap after it had no scenario.
- `engine`, scenario "A row leaves with all that it has" of "Rows that leave the main screen at its top are kept": written. The looks, the links and the soft end that a row takes with it had no scenario.
- `engine`, scenario "The row of the cursor leaves the screen" of "A change of the rows keeps the end of the text in place": written. The cursor whose row left had no scenario.
- `engine`, scenario "A full-screen program gets fewer rows and then more" of "A change of the rows keeps the end of the text in place": written. The alternate screen, whose rows never come back, had no scenario.
- `engine`, scenario "The last row is in use" of "A change of the columns wraps the lines again": written. That the last row stays the last had no scenario.
- `engine`, scenario "The last row is empty" of "A change of the columns wraps the lines again": written. That the first row stays the first had no scenario.
- `engine`, scenario "The character of the cursor leaves the screen" of "A change of the columns wraps the lines again": written. The cursor whose character left had no scenario.
- `engine`, scenario "A full-screen program at a larger width" of "The alternate screen is not wrapped again": written. Only the smaller width had a scenario.
- `engine`, scenario "The row above goes on into the row of the prompt" of "A marked prompt begins a line of its own": written. The soft end above the prompt had no scenario.
- `engine`, scenario "A line passes the length" of "A line without an end is kept in parts": written. The only scenario showed the limits of the history and not where a line is divided.
- `engine`, scenario "Old lines go" of "A row of the main screen and of the history keeps its number": written. That the other rows keep their numbers when old lines go had no scenario.
- `engine`, scenario "A full-screen program is in use" of "A row of the main screen and of the history keeps its number": written. That the rows of the alternate screen have no numbers had no scenario under its requirement.
- `engine`, scenario "The beginning comes twice" of "A picture that is being drawn is not shown": written. The second `CSI ? 2026 h` had no scenario.
- `engine`, scenario "The program goes on with another picture" of "A picture that does not end can be ended": written. That a new picture is held again had no scenario.
- `engine`, scenario "A query ends with BEL" of "The replies to queries are these": written. The end of a reply had no scenario.
- `engine`, scenario "A title with a line feed" of "The title": written. `OSC 0` and the control characters that are taken out had no scenario.
- `engine`, scenario "A program copies twice" of "The clipboard is written and never read": written. That the last of several texts is kept had no scenario.
- `engine`, scenario "The screen in use changes" of "The status that a program reports is kept as records": written. That the records stay had no scenario.
- `engine`, scenario "Spaces around a key and a value" of "What a status report may leave open": written. The spaces had no scenario.
- `engine`, scenario "Values that do not fit" of "What a status report may leave open": written. A progress without its state, an unknown kind and an app that is too long had no scenario.
- `engine`, scenario "A stored state of each form" of "The whole state can be written down and read back": written. The reading of an earlier form had no scenario.
- `engine`, scenario "A state that is cut off" of "A state that cannot be read is refused": written. The bytes that are cut off had no scenario.
- `engine`, scenario "A new terminal" of "A size without memory for it is refused": written. Only the change of the size had a scenario.
- `engine`, scenario "The history makes room" of "A want of memory ends nothing": written. The first step, in which the oldest lines go, had no scenario.
- `engine`, scenario "Every value and every digit" of "A digit never takes a parameter past its limit": written. The rule had only the scenario of a broken copy.
- `engine`, scenario "The limit is left out" of "A digit never takes a parameter past its limit": written. It holds the broken digit of `A rule is broken`.
- `engine`, scenario "Every place, every count and every size" of "A movement ends on the screen from every place": written. The rule had only the scenario of a broken copy.
- `engine`, scenario "The edge is missed by one" of "A movement ends on the screen from every place": written. It holds the broken movement of `A rule is broken`.
- `holder`, requirement "The socket file of an ended holder stops nothing": split. Taking the path of a left socket file is another behaviour than the end of a second holder, and no sentence of "One holder runs for a user on a computer" held it; its scenario moved here.
- `holder`, scenario "The app ends" of "The holder outlives the app": reworded. The clause treats every end of the app alike, so the quit and the SIGKILL are one scenario that names both.
- `holder`, scenario "The app is killed" of "The holder outlives the app": taken out. Its condition is named in "The app ends".
- `holder`, scenario "The holder is killed" of "A holder that failed is started again": reworded. It names both conditions of the clause, a signal and a status other than 0; the tabs after a failure are shown under "A restart of the computer leaves the tabs and not the programs".
- `holder`, scenario "The agent ended shortly before the signal" of "An end that the system causes is told from one that the person causes": written. The scenario "The agent ended before the signal" showed two alternatives, and this is the first of them.
- `holder`, scenario "The agent ended long before the signal" of "An end that the system causes is told from one that the person causes": reworded. It is the second alternative of "The agent ended before the signal".
- `holder`, requirement "The Mac stays awake while another device is attached": reworded. The scenario "The program cannot be run" showed a result that no sentence held, so a sentence for it was added.
- `holder`, scenario "Something that the holder asks does not answer" of "One wait does not hold up the others": reworded. One clause lists the four waits and treats them alike, and two of them had no scenario, so one scenario names the four.
- `holder`, scenario "The disk of the records does not answer" of "One wait does not hold up the others": taken out. Its condition is named in "Something that the holder asks does not answer".
- `holder`, requirement "The holder writes what happened to a log": split. What an entry holds, who may read the log and when a new file is begun are three behaviours.
- `holder`, scenario "Each kind of event happens" of "The holder writes what happened to a log": written. No scenario showed the entries.
- `holder`, requirement "The log is read by its user alone": split. It was a clause of "The holder keeps a log of two files" with a behaviour of its own.
- `holder`, scenario "Another user opens the log" of "The log is read by its user alone": written. No scenario showed the clause.
- `holder`, scenario "A secret passes through a terminal" of "The log holds nothing that was typed or shown": reworded. The requirement also names the environment of a program, which the scenario left out.
- `holder`, requirement "The sockets are in a folder that only the user may enter": split. The folder and the check of the user of a connection are two behaviours, and the results for a wrong folder stood in scenarios alone.
- `holder`, scenario "Another user connects" of "Only the same user reaches the sockets": reworded. The clause includes root, which the scenario left out.
- `holder`, requirement "A number for an act is given once": split. That a number is never given again is another behaviour than which act the holder takes.
- `holder`, scenario "Many numbers are asked for" of "A number for an act is given once": written. No scenario showed the ban.
- `holder`, requirement "A faulty act closes its connection": split. "The socket for acts has limits of its own" stated the end of a faulty act and the count of connections.
- `holder`, scenario "An act is too long or cut off" of "A faulty act closes its connection": reworded. The clause treats a wrong size and a wrong form alike, and the scenario named the size alone.
- `holder`, requirement "The socket for acts takes eight connections": split. It is the second behaviour of "The socket for acts has limits of its own".
- `holder`, requirement "The first messages agree on a version": reworded. The result `version-not-common` stood in a scenario alone, so a sentence for it was added.
- `holder`, requirement "A holder has a number of its own": split. The number of a holder is another behaviour than the agreement on a version.
- `holder`, scenario "Another holder is started" of "A holder has a number of its own": written. It shows the clause on a start, which was shown only inside a scenario on a viewer that comes back.
- `holder`, scenario "A new version takes over" of "A holder has a number of its own": written. No scenario showed that the number stays through a handover.
- `holder`, requirement "A connection that does not name hanji is closed": split. Two scenarios of "The first messages agree on a version" showed this behaviour, which no sentence held.
- `holder`, requirement "A viewer sends these messages": split. The form of a message, the messages of a viewer, those of the holder and what each purpose allows were one requirement.
- `holder`, scenario "Each message is sent" of "A viewer sends these messages": written. No scenario showed the table of the messages of a viewer.
- `holder`, requirement "A connection takes the messages of its purpose alone": split. What a connection may send after its first message is a behaviour of its own.
- `holder`, scenario "A message of the other purpose is sent" of "A connection takes the messages of its purpose alone": written. No scenario showed the ban.
- `holder`, requirement "The holder sends these messages": split. The messages of the holder are apart from the form of a message.
- `holder`, scenario "A program does what a viewer is told" of "The holder sends these messages": written. No scenario showed the messages that the output of a program gives.
- `holder`, scenario "A program asks to copy a text" of "The holder sends these messages": written. The table gives `clipboard` only to a viewer that shows the terminal, and no scenario showed it.
- `holder`, scenario "The length is outside the limits" of "A faulty message ends its viewer alone": reworded. The clause treats the length 0 and one above the limit alike, and the scenario named the second alone.
- `holder`, requirement "Each request gets one answer": reworded. The result `terminal-unknown` stood in a scenario alone, so a sentence for it was added.
- `holder`, scenario "Requests follow each other" of "Each request gets one answer": written. No scenario showed the order and the one answer for each request.
- `holder`, requirement "A change is sent before the answer to its request": split. The order of a change and its answer is another behaviour than one answer for each request.
- `holder`, requirement "A start holds up no other request": split. When a start is answered is another behaviour than one answer for each request.
- `holder`, scenario "The holder is started again" of "A tab keeps its number": reworded. The clause treats a handover and a restart alike, and the scenario named the restart alone.
- `holder`, scenario "Another viewer opens a tab" of "Every viewer is told of a change": reworded. The clause lists five kinds of change and treats them alike, and the scenario named one.
- `holder`, requirement "Of changes that wait a viewer gets the last one": split. Who gets a change and what is left out for a slow viewer are two behaviours; the sentence now names the bells that its scenario shows.
- `holder`, scenario "Another viewer sends without end" of "What a viewer asks goes before what a program prints": written. No scenario showed the limit on what is read from one viewer.
- `holder`, requirement "Answers and changes are sent before screens": split. The order in which the holder reads and the order in which it sends are two behaviours.
- `holder`, scenario "A history has more than one part" of "A large screen or history goes in parts": written. The scenario of a screen rests on its sequence number, which a history does not have.
- `holder`, scenario "One row is larger than a part" of "A large screen or history goes in parts": written. The clause on a row above 64 KiB had no scenario.
- `holder`, requirement "A viewer has 128 requests without an answer at most": split. The limit on requests closes a viewer, and the limit on waiting bytes does not.
- `holder`, scenario "The computer sleeps in between" of "A viewer that takes nothing for 60 seconds is closed": written. The clause counts only the time in which the computer was awake, and no scenario showed it.
- `holder`, requirement "Sixty-four connections are open beside the viewers": split. The limit on viewers and the limit on connections that are not attached are two behaviours.
- `holder`, requirement "A viewer shows the terminals that it named last": split. That a `show` takes the place of the one before is another behaviour than its limit of eight.
- `holder`, scenario "The last viewer ends" of "The end of a viewer touches no program": reworded. The clause lists three ends of a viewer and treats them alike, and the scenario named one.
- `holder`, scenario "The sequence number is of another engine" of "A viewer that comes back gets what changed": reworded. The clause treats another holder and an earlier engine alike, so one scenario names both.
- `holder`, scenario "Another holder answers" of "A viewer that comes back gets what changed": taken out. Its condition is named in "The sequence number is of another engine", and the other number of the holder is shown under "A holder has a number of its own".
- `holder`, requirement "A viewer reads the history by rows": reworded. The result `count-refused` stood in a scenario alone, so a sentence for it was added.
- `holder`, scenario "The program is in a folder that a startup file adds" of "A command finds the programs that the user finds": reworded. The argument moved to the requirement on the place of the shell, and the environment of the shell, which had no scenario, came in.
- `holder`, scenario "The program cannot be run" of "A command finds the programs that the user finds": reworded. The clause treats a missing program and one that the user may not run alike, and the scenario named the first alone.
- `holder`, requirement "No shell stands between a command and its program": split. How a program is found and how it is run in the place of the shell are two behaviours.
- `holder`, scenario "An argument holds signs of the shell" of "No shell stands between a command and its program": written. It holds the part on the argument and the shell that the scenario on the startup file joined.
- `holder`, scenario "A program prints its environment" of "The environment of a program is made by the holder": reworded. The requirement takes out three variables, and the scenario named one.
- `holder`, scenario "An agent is started again" of "The environment of a program is made by the holder": written. No scenario showed that the secret is drawn anew at each start.
- `holder`, scenario "The folder is there" of "A program is not started in another folder than the one asked for": reworded. The path that begins with `~/` had no scenario.
- `holder`, requirement "A start that fails names its reason": split. The result of a failed start and what is given back after it are two behaviours.
- `holder`, scenario "The file system of the folder does not answer" of "A start that fails names its reason": written. It holds the result `start-timed-out` that a scenario of "One wait does not hold up the others" joined.
- `holder`, requirement "A size that a terminal cannot take changes nothing": reworded. The refusal of a wrong size at a start moved here from "A program finds its size when it starts", which states when the size is there.
- `holder`, scenario "A terminal is asked for with a room outside the limits" of "A size that a terminal cannot take changes nothing": reworded. It is the scenario "The size is zero", moved with its clause and named after its condition.
- `holder`, scenario "The engine replies while a viewer types" of "Input reaches the program complete and in order": written. The replies of the engine are named in the requirement and had no scenario.
- `holder`, requirement "Input for a terminal without a running program is refused": split. The refusal without a running program does not depend on how much input waits.
- `holder`, scenario "Nobody has typed" of "A terminal has the size of the viewer that typed last": written. The clause on the viewer that has shown the terminal longest had no scenario.
- `holder`, scenario "The viewer that decides gets another room" of "A terminal has the size of the viewer that typed last": written. No scenario showed a `size` that is followed.
- `holder`, scenario "Another viewer gets another room" of "A terminal has the size of the viewer that typed last": written. No scenario showed a `size` of a viewer that does not decide.
- `holder`, scenario "The viewer that decided leaves" of "A terminal has the size of the viewer that typed last": reworded. The clause treats a viewer that leaves and one that stops showing the terminal alike, and the scenario named the first alone.
- `holder`, requirement "A terminal that is started again begins empty": split. What an ended terminal keeps and how it is started again are two behaviours.
- `holder`, scenario "It is started again" of "A terminal that is started again begins empty": reworded. The clause on the empty history had no scenario.
- `holder`, requirement "A closed terminal is gone for every viewer at once": split. What the viewers see at a close is another behaviour than how the program is ended.
- `holder`, scenario "The program goes on for a while" of "A closed terminal is gone for every viewer at once": written. No scenario showed the clause.
- `holder`, scenario "A server was detached" of "A program that left its terminal is not looked for": reworded. The clause treats a program in the background and one with a session of its own alike, and the scenario named the first alone.
- `holder`, scenario "One of them is being closed" of "A holder has 128 terminals at most": written. The clause that counts terminals that are being closed had no scenario.
- `holder`, requirement "The holder raises its limit of open files": split. Raising the limit and what happens without a descriptor are two behaviours.
- `holder`, scenario "A terminal is started without a descriptor left" of "A want of descriptors refuses one thing and ends nothing": written. The clause on a start had no scenario.
- `holder`, requirement "A new version takes over while the programs run": reworded. The scenario "Versions take over ten times" showed a count of descriptors that no sentence held, so a sentence for it was added.
- `holder`, scenario "The new version fails in its trial" of "A new version is tried before it takes over": reworded. The version that the system starts afterwards moved to a requirement of its own.
- `holder`, requirement "The system starts no version that was not tried": split. Which version the system starts is another behaviour than what the holder does with a failed trial.
- `holder`, scenario "The holder is killed after a failed trial" of "The system starts no version that was not tried": written. It holds the part that the scenario on the failed trial joined.
- `holder`, requirement "A new version that cannot be started gives the place back": split. A failure after the trial has a result of its own, which stood in a scenario alone.
- `holder`, requirement "A handover does not begin during a start or another handover": split. The refusal `busy` comes before any trial and stood in a scenario alone.
- `holder`, requirement "Both sockets take connections through a handover": split. What happens to new connections is another behaviour than the count of the handled messages.
- `holder`, scenario "An app without a newer version is opened" of "The app brings the newer holder": reworded. The clause treats the same and an older version alike, and the scenario named the older alone.
- `holder`, scenario "Another device asks for a handover or reports a session" of "Another device can attach and nothing else": reworded. One clause treats `take-over` and `report` alike, so one scenario names both.
- `holder`, scenario "Another device reports a session" of "Another device can attach and nothing else": taken out. Its condition is named in "Another device asks for a handover or reports a session".
- `holder`, scenario "The holder is killed after an answer" of "A change of the tabs is on disk before its answer": reworded. The requirement also names a loss of power, which the scenario left out.
- `holder`, requirement "A change without a request is on disk within a second": split. A change without a request has a time of its own and no answer.
- `holder`, requirement "A write that is broken off changes no record": split. What a broken write leaves is another behaviour than when a change is on disk.
- `holder`, scenario "The disk is full for a while" of "Records that cannot be saved are told": reworded. The clause treats a write that fails and one that does not return alike, and the scenario named the first alone.
- `holder`, scenario "The records are damaged or of an unknown form" of "Records that cannot be read are kept aside": reworded. The clause treats damaged records and an unknown form alike, and the scenario named the first alone.
- `holder`, scenario "The holder ended with programs at work" of "A restart of the computer leaves the tabs and not the programs": reworded. The clause treats a restart, a logout and a failure of the holder alike, and the scenario named the restart alone.
- `lisp`, requirement "A function and a value share one namespace": split. `Names have one namespace and lexical scope` stated two behaviours.
- `lisp`, requirement "Names have lexical scope": split. `Names have one namespace and lexical scope` stated two behaviours.
- `lisp`, requirement "Lengths and places in a string count Unicode scalar values": split. It stood in `The functions on values carry the names of Scheme`, which says which functions there are.
- `lisp`, requirement "A name is read after its definition ran": split. The error `not-yet-defined` was held by a scenario of `Every name is known before anything runs` and by no sentence.
- `lisp`, requirement "The configuration sets each thing once": split. That a thing of the user takes the place of the default one is the behaviour of `The files of the user stand on the default configuration`, where the sentence and the scenario `The user's command has the name of a default one` now stand.
- `lisp`, requirement "An error of parentheses gives the place of the wrong one": split. Where an error of parentheses stands was held by two scenarios of `An error names its place and what was expected` and by no sentence.
- `lisp`, requirement "A string in the view holds at most 1 KiB": split. `The view is one table` stated what the view holds and how a long string is cut.
- `lisp`, requirement "No operation takes a refusal as an argument": split. `A refusal is a value with a reason` stated what a refusal is and that passing it on is an error.
- `lisp`, requirement "A command waits for at most 15 seconds": split. `A command waits for the holder and the app does not` stated what goes on meanwhile and how long a command may wait.
- `lisp`, requirement "A key and a click name a command that takes their arguments": split. `A command is a function with a name` stated how a command is made and a check of what names it.
- `lisp`, requirement "`unbind-key` takes a default key away": split. `A key is bound to a command` stated binding and unbinding, and the error for a key that nothing binds was held by a scenario alone.
- `lisp`, requirement "A value of the configuration is read and set under a declared name": split. `A value of the configuration keeps what the user switched` stated what a value keeps and when its name is checked.
- `lisp`, requirement "A start command of the user alone has no resume command": split. `Options set what is not drawn by a part` stated the options and this rule between two of them.
- `lisp`, requirement "The colours of a terminal follow the appearance of macOS": split. `Options set what is not drawn by a part` stated the options and which table of colours is used.
- `lisp`, requirement "A colour is written as `#rrggbb` or `#rrggbbaa`": split. The form of a colour stood under the options and holds for nodes too.
- `lisp`, requirement "The log is readable by the user alone": split. `The log tells an agent what the running app did` stated what is written, who can read it and how large it gets.
- `lisp`, requirement "The log begins a new file at 1 MiB": split. `The log tells an agent what the running app did` stated what is written, who can read it and how large it gets.
- `lisp`, requirement "The functions of the default configuration are not names of the user": split. `The files of the user stand on the default configuration` stated what holds without a setting and which names are hidden.
- `lisp`, requirement "`hanji write-default` writes the default configuration as files": split. `The default configuration uses the names of this spec alone` stated what the default configuration is made of and a command that writes it.
- `lisp`, requirement "`hanji format` writes the files that it is given": split. The requirement on the indentation and the spaces stated the layout and which files are read and written.
- `lisp`, scenario "A wrong argument" of "An operation on tabs asks the holder and gives its answer": taken out. It shows `A wrong argument is an error of the Lisp`, where it stands now as `An operation gets a value of another kind`.
- `lisp`, requirement "A wrong argument is an error of the Lisp": reworded. That an operation with a wrong argument does nothing was held by a scenario and by no sentence.
- `lisp`, scenario "A configuration uses a form that changes a value" of "A value never changes after it was made": reworded. The sentence lists five names that are treated alike, and the scenario named `set!` alone.
- `lisp`, scenario "Each name of the table" of "A form of another Lisp is answered with the form of this one": reworded. The names of the table are treated alike, and the scenario named `defun` alone.
- `lisp`, scenario "Two files set the same thing" of "The configuration sets each thing once": reworded. The sentence lists six things that are treated alike, and the scenario named a command alone.
- `lisp`, scenario "A file past the size" of "Source text has a limit of size and of nesting": reworded. No scenario showed that the file is not read into memory whole.
- `lisp`, scenario "Each limit inside a `guard` that accepts all" of "`guard` does not handle a limit": reworded. The sentence lists four limits that are treated alike, and the scenario named the steps alone.
- `lisp`, scenario "The holder does not answer" of "A command waits for at most 15 seconds": reworded. No scenario showed what the error says.
- `lisp`, scenario "A configuration binds or unbinds `cmd+q`" of "`cmd+q` stays with the app": reworded. The sentence names two forms that are treated alike, and the scenario named `bind-key` alone.
- `lisp`, scenario "A path out of the folder" of "`load` reads another file of the folder in its place": reworded. The sentence treats an absolute path as one with `..`, and the scenario named the second alone.
- `lisp`, scenario "An editor marks an error" of "The check gives its result to a program": reworded. No scenario showed the end code with `--json`.
- `lisp`, scenario "Each other notation that is read" of "The text of a configuration is written as Scheme writes it": written. The pair, the escapes, the numbers and the marks of a quasiquote had no scenario.
- `lisp`, scenario "A definition at the start of a body" of "The core forms do what R7RS says": written. A `define` inside a body had no scenario.
- `lisp`, scenario "A function is called after the form around it ended" of "Names have lexical scope": written. That a function keeps its bindings had no scenario.
- `lisp`, scenario "A decimal that does not fit" of "Numbers are 64-bit integers and decimals": written. Only integers and a division by zero were shown.
- `lisp`, scenario "The names of a table that was changed" of "A table holds values under names": written. The order of `keys` had no scenario.
- `lisp`, scenario "A function of Scheme that is not offered" of "The functions on values carry the names of Scheme": written. That there is no other function had no scenario.
- `lisp`, scenario "An operation gets a value of another kind" of "A wrong argument is an error of the Lisp": written. It is the scenario `A wrong argument` of the operations on tabs, put under the requirement that it shows.
- `lisp`, scenario "A name that is near no other" of "Every name is known before anything runs": written. A name without a known name within two letters had no scenario.
- `lisp`, scenario "More calls than an error holds" of "An error names its place and what was expected": written. The limit of 8 calls had no scenario.
- `lisp`, scenario "An error after Korean letters" of "An error names its place and what was expected": written. That a column counts Unicode scalar values had no scenario.
- `lisp`, scenario "A file that never ends" of "An evaluation ends at its limit of steps": written. The limit of loading had no scenario.
- `lisp`, scenario "A long text is read" of "The work inside one call counts as steps": written. The step for each 64 bytes of text had no scenario.
- `lisp`, scenario "Loading and building a part have limits of their own" of "The values of an evaluation end at their limit of memory": written. Only the limit of a command was shown.
- `lisp`, scenario "Too many files or too much text together" of "Source text has a limit of size and of nesting": written. The limits of a whole configuration had no scenario.
- `lisp`, scenario "A deep tree and a deep value in an error" of "A value that leaves the Lisp nests at most 64 deep": written. Only a value given to an operation was shown.
- `lisp`, scenario "The configuration after a command that passed its limit" of "An evaluation leaves nothing of its values behind": written. That the configuration in force stays as it was had no scenario.
- `lisp`, scenario "Each function of the table where it is not allowed" of "Each kind of evaluation may call its own functions only": written. The other rows of the table had no scenario.
- `lisp`, scenario "A function for a later evaluation" of "Each kind of evaluation may call its own functions only": written. That a file may hold a function for a later evaluation had no scenario.
- `lisp`, scenario "The log is written from each kind of evaluation" of "Each kind of evaluation may call its own functions only": written. That `log-message` is allowed in all three had no scenario.
- `lisp`, scenario "Each entry of the view" of "The view is one table": written. The focus, the window, the appearance, the font and the entries of a tab had no scenario.
- `lisp`, scenario "Two tabs whose agents do not run" of "The view is one table": written. The conditions `:ended` and `:off` had no scenario.
- `lisp`, scenario "A tab with a command of its own" of "An operation on tabs asks the holder and gives its answer": written. `:command` without `:resume-command` had no scenario.
- `lisp`, scenario "The user confirms the end of a tab" of "An operation on tabs asks the holder and gives its answer": written. The closing after a confirmation had no scenario.
- `lisp`, scenario "Each of the other operations" of "An operation on tabs asks the holder and gives its answer": written. `move-tab`, a name of `#f`, `open-drawer` and `close-drawer` had no scenario.
- `lisp`, scenario "A text past the limit" of "Text is sent to a terminal without waiting": written. The limit of 64 KiB had no scenario.
- `lisp`, scenario "The user types while a command waits" of "A command waits for the holder and the app does not": written. A key without a command had no scenario.
- `lisp`, scenario "Several late answers" of "A command waits for at most 15 seconds": written. That the waiting adds up had no scenario.
- `lisp`, scenario "Text is copied and pasted" of "Operations on the app act on this window only": written. `copy` and `paste` had no scenario.
- `lisp`, scenario "The rows are moved to an end" of "Operations on the app act on this window only": written. `scroll-to` had no scenario.
- `lisp`, scenario "The size of the font is set" of "Operations on the app act on this window only": written. `set-font-size!` and its end by a changed option had no scenario.
- `lisp`, scenario "A command closes the window" of "Operations on the app act on this window only": written. `close-window` had no scenario.
- `lisp`, scenario "A command reads the configuration again" of "Operations on the app act on this window only": written. `reload-configuration` had no scenario.
- `lisp`, scenario "A key gives an argument too many" of "A key and a click name a command that takes their arguments": written. A wrong count of arguments had no scenario.
- `lisp`, scenario "A click names a command that does not exist" of "A key and a click name a command that takes their arguments": written. Only a key was shown, and the error of a click stands in a part.
- `lisp`, scenario "A function key without a modifier" of "A key is written as modifiers and a name": written. The exception for `f1` to `f20` had no scenario.
- `lisp`, scenario "The app starts again" of "A value of the configuration keeps what the user switched": written. That the values last until the app ends had no scenario.
- `lisp`, scenario "An undeclared name that is computed" of "A value of the configuration is read and set under a declared name": written. The check when the call runs had no scenario.
- `lisp`, scenario "Too many values" of "A value of the configuration is data of a bounded size": written. The limit of 256 values had no scenario.
- `lisp`, scenario "The commands for Claude Code by their names" of "Options set what is not drawn by a part": written. `claude-command` and `claude-resume-command` in a file of the user had no scenario.
- `lisp`, scenario "A property that does not exist" of "Options set what is not drawn by a part": written. An unknown property had no scenario.
- `lisp`, scenario "The appearance changes" of "The colours of a terminal follow the appearance of macOS": written. The requirement had no scenario after the split.
- `lisp`, scenario "One table is left out" of "The colours of a terminal follow the appearance of macOS": written. A table that is left out had no scenario.
- `lisp`, scenario "Both forms of a colour" of "A colour is written as `#rrggbb` or `#rrggbbaa`": written. Only a wrong colour was shown.
- `lisp`, scenario "A part of another name" of "Three parts describe the window": written. A name other than the three had no scenario.
- `lisp`, scenario "A value out of the range of a property" of "A node is made by a function of its kind": written. The ranges of the table had no scenario.
- `lisp`, scenario "A place that stands twice" of "The window always holds the terminals": written. Only a missing place was shown.
- `lisp`, scenario "A string that is too long" of "A tree has a limit of size": written. The limit of 4 KiB had no scenario.
- `lisp`, scenario "The copy does not work" of "A failing configuration at the start gives way to one that worked": written. A copy that does not work had no scenario.
- `lisp`, scenario "A configuration comes into force after that" of "A part that fails later gives way to the default part": written. The end of the replacement had no scenario.
- `lisp`, scenario "The holder is not reached" of "A refusal that a command ends with is shown": written. The reason `disconnected` had no scenario.
- `lisp`, scenario "Each failure of the table" of "A failure is shown in one sentence with its place": written. Only the sentence of a reload was shown.
- `lisp`, scenario "A command writes to the log and is refused" of "The log tells an agent what the running app did": written. The lines for a refusal and for `log-message` had no scenario.
- `lisp`, scenario "Another user opens the log" of "The log is readable by the user alone": written. The requirement had no scenario after the split.
- `lisp`, scenario "A text that is too long for the log" of "The log begins a new file at 1 MiB": written. The limit of `log-message` had no scenario.
- `lisp`, scenario "The item is picked again" of "The app can be told to use the default configuration": written. The way back had no scenario.
- `lisp`, scenario "A missing file appears" of "A saved file is applied while the app runs": written. A file that a `load` did not find had no scenario.
- `lisp`, scenario "The changes do not stop" of "A saved file is applied while the app runs": written. The bound of 1 second had no scenario.
- `lisp`, scenario "A key that stood in place of a default one is deleted" of "A reload keeps nothing of the old configuration": written. The return of the default one had no scenario.
- `lisp`, scenario "The value is declared no longer and then again" of "A reload keeps a value whose first value is unchanged": written. A value that is no longer declared had no scenario.
- `lisp`, scenario "The names in the default configuration" of "The default configuration uses the names of this spec alone": written. The requirement had no scenario of its own after the split.
- `lisp`, scenario "The default configuration is loaded" of "The default configuration stays far from the limits": written. Only the building of the parts was shown.
- `lisp`, scenario "A part that fails with one of the other views" of "The check draws views that the user may not have yet": written. Only the view without a tab was shown.
- `lisp`, scenario "More errors than a run reports" of "The check finds more than one error in one run": written. The limit of 100 errors had no scenario.
- `lisp`, scenario "An unknown name before a form that would fail" of "The check finds more than one error in one run": written. That nothing is evaluated after an error had no scenario.
- `lisp`, scenario "A program checks a configuration that works" of "The check gives its result to a program": written. Only a failing configuration was shown.
- `lisp`, scenario "A program reads the names" of "`hanji names` lists what the language offers": written. `--json` had no scenario.
- `lisp`, scenario "The arguments of a call on lines of their own" of "`hanji format` sets the indentation and the spaces": written. The indentation of the other calls had no scenario.
- `lisp`, scenario "Empty lines and spaces at the end" of "`hanji format` sets the indentation and the spaces": written. The empty lines, the spaces and the last line had no scenario.
- `lisp`, scenario "No file is given" of "`hanji format` writes the files that it is given": written. The call without a path had no scenario.
- `lisp`, scenario "A text from the standard input" of "`hanji format` writes the files that it is given": written. `-` had no scenario.
- `tabs`, requirement "A new tab is shown where it was asked for": split. `A new tab goes to the end and is shown where it was asked for` stated the place in the order and which viewer shows the tab, so the place is now `A new tab goes to the end` and the showing is this requirement.
- `tabs`, requirement "The answer to the question decides whether the tab closes": split. `The question before closing names what stops` held the buttons beside the text, and `Closing asks first when work would be lost` held the scenarios of the buttons, `The person confirmed` and `The person cancelled`, so both are here, with sentences for what the two scenarios already showed.
- `tabs`, requirement "The row of the shown tab is marked": split. Under `The agent list has one row a tab in the order of the tabs` a scenario showed the mark of the shown row, a behaviour of its own that no sentence held.
- `tabs`, requirement "The marks of the statuses differ in shape": split. `A row that waits for the person says so in words` also stated that marks differ in shape and not in color alone, which holds for every status and not only for a row that waits.
- `tabs`, scenario "The first of three tabs is shown" of "A new tab goes to the end": written. The place in the order needed a scenario of its own after the split.
- `tabs`, scenario "The person gives another name" of "A name that a person gave stays": written. The clause that a given name holds until the person gives another had no scenario.
- `tabs`, scenario "The request says that a person confirmed it" of "Closing asks first when work would be lost": written. The clause on a request that carries the confirmation needed a scenario here after the scenarios of the buttons moved.
- `tabs`, scenario "The button is pressed" of "The window stays when the last tab closes": written. The clause that the button `새 탭` opens a tab had no scenario.
- `tabs`, scenario "No terminal of the tab had the keyboard in this viewer" of "A tab returns the keyboard to the terminal that had it": written. The clause that the keyboard goes to the agent terminal when no terminal had it had no scenario.
- `tabs`, scenario "The drawer is closed after the failure" of "The drawer stays open when its shell fails at the start": written. The clause that closing the drawer drops the output had no scenario.
- `tabs`, scenario "The list is seen without color" of "The marks of the statuses differ in shape": written. No scenario showed that the marks differ without color.
- `tabs`, scenario "The key to rename is pressed" of "A person renames a tab in its row": written. The clause on `cmd+shift+r` and the selected name had no scenario.
- `tabs`, scenario "The field is full" of "A person renames a tab in its row": written. The clause that the field takes no character beyond the limit had no scenario.
- `tabs`, scenario "The tab before is asked for" of "The default keys act on tabs": written. The row of `cmd+shift+[` had a scenario only for the first tab, in the requirement on going around.
- `tabs`, scenario "The tab after is asked for" of "The default keys act on tabs": written. The row of `cmd+shift+]` had a scenario only for the last tab, in the requirement on going around.
- `tabs`, scenario "The shown tab is moved up" of "The default keys act on tabs": written. The row of `cmd+shift+up` had a scenario only for the first tab, which does not move.
- `tabs`, scenario "A program writes in English" of "The product speaks Korean": written. The clause that names and the output of a program are shown as they are had no scenario.
- `tabs`, scenario "The configuration changes" of "A tab keeps the folder and the commands it was opened with": reworded. It named the folder alone, and the clause treats the folder and the two commands alike.
- `tabs`, scenario "Another tab was shown" of "A new tab is shown where it was asked for": reworded. The place of the new tab went to the other requirement of the split, and the keyboard that the clause names was added.
- `tabs`, scenario "The agent sets no title" of "A tab without a given name is named after its agent": reworded. The clause treats no title and a title of which nothing is left alike, and the scenario named only the first.
- `tabs`, scenario "A person gives a name that is too long" of "A name has at most 80 characters": reworded. The clause refuses a name beyond either limit, and the scenario named only the characters and not the bytes.
- `tabs`, scenario "A title or a given name holds a hidden character" of "A name holds no hidden character": reworded. The scenario, named `A title turns the direction of text` before, showed one kind of character from a program, and the clause lists three kinds and also a person.
- `tabs`, scenario "The agent works" of "Closing asks first when work would be lost": reworded. The clause treats `working` and `blocked` alike, and no scenario named `blocked`.
- `tabs`, scenario "A startup file of the shell is broken" of "The drawer stays open when its shell fails at the start": reworded. The clause treats an exit status other than 0 and a signal alike, and the scenario named only the status.
- `tabs`, scenario "Two viewers show different tabs" of "The row of the shown tab is marked": reworded. The scenario, named `A row is shown as the present one` before, came here with the split and now shows that each viewer marks its own row.
- `tabs`, scenario "The agent finished or failed, and ended" of "A row says when no agent runs": reworded. The clause treats `done` and `error` alike, and the scenario, named `The agent failed and ended` before, named only `error`.
- `tabs`, requirement "A person renames a tab in its row": reworded. The scenario `The tab closes meanwhile` showed a condition that no sentence treated, so a sentence says that the field goes and the typed name is dropped.
- `tabs`, scenario "The person changes their mind" of "A person renames a tab in its row": reworded. The clause treats Escape and a click elsewhere alike, and the scenario named only Escape.
- `tabs`, scenario "The shown tab is moved down" of "The default keys act on tabs": reworded. Its name, `The shown tab is moved` before, did not tell it from the written scenario on moving up.
- `tabs`, scenario "The window or the app is away for a minute" of "The tabs go on while no app runs": reworded. The clause treats closing the window and ending the app alike, and the scenario, named `The app ends and starts again` before, named only the app.
- `tabs`, requirement "The tabs come back after the holder ended": reworded. The sentence listed given names only, while the scenario `A tab without a given name comes back` shows that a name taken from a title comes back too.
- `tabs`, scenario "The session has another form" of "The holder learns the session of an agent from the agent": reworded. The clause refuses every session outside the form alike, and the scenario, named `The session looks like an option` before, named only the leading `-`.
- `tabs`, scenario "Claude Code starts" of "The commands for Claude Code report its session": reworded. The clause treats `claude-command` and `claude-resume-command` alike at a start, and the scenario named only the first.
- `tabs`, scenario "The agent is killed or fails" of "An agent that the person ended is not continued": reworded. The clause treats another status and a signal alike, and the scenario, named `The agent is killed` before, named only the signal.
- `window`, requirement "Text without a described font is in Menlo at 14 points": split. Split from `A missing glyph is looked for in the next font`, which also stated the font and the size without a description.
- `window`, requirement "A family that is not installed is told in a notice": split. Split from `A missing glyph is looked for in the next font`; the notice stood in a scenario and in no sentence.
- `window`, requirement "Text does not blink": split. Split from `The styles of a cell can be told apart`; it is another behaviour and stood in a scenario alone.
- `window`, requirement "A direct colour is drawn as its sRGB value": split. Split from `Colours are those of the program and of the description`, which stated four behaviours.
- `window`, requirement "The named colours are those of the description": split. Split from `Colours are those of the program and of the description`.
- `window`, requirement "Only the default background lets the desktop through": split. Split from `Colours are those of the program and of the description`: the opacity is a behaviour of its own.
- `window`, requirement "The colours follow the appearance of macOS": split. Split from `Colours are those of the program and of the description`; the change with the appearance stood in a scenario alone.
- `window`, requirement "The cursor has the shape that the program set": split. Split from `The cursor shows its shape and its focus`, which stated four behaviours.
- `window`, requirement "The cursor covers both cells of a wide character": split. Split from `The cursor shows its shape and its focus`.
- `window`, requirement "The cursor is an outline where no key goes": split. Split from `The cursor shows its shape and its focus`.
- `window`, requirement "A hidden cursor is not drawn": split. Split from `The cursor shows its shape and its focus`.
- `window`, requirement "The user changes the size of the text": split. Split from `The font size stays between 6 and 72 points`, which stated the change of the size and its limits.
- `window`, requirement "The children of a node lie one after another": split. Split from `Nodes share the room of the node around them`: the place of a child is another behaviour than its size.
- `window`, requirement "What does not fit in a node is cut at its edge": split. Split from `Nodes share the room of the node around them`.
- `window`, requirement "A scrolled list keeps its position": split. Split from `A list that is too long scrolls`, which stated three behaviours.
- `window`, requirement "The list moves to the row of the shown tab": split. Split from `A list that is too long scrolls`.
- `window`, requirement "The agent terminal keeps 20 columns": split. Split from `The agent terminal keeps 20 columns and 5 rows`, which stated the columns, the rows and the least size of the window.
- `window`, requirement "The agent terminal keeps 5 rows": split. Split from `The agent terminal keeps 20 columns and 5 rows`.
- `window`, requirement "The window is never smaller than 480 by 320 points": split. Split from `The agent terminal keeps 20 columns and 5 rows`.
- `window`, requirement "A text that is too long closes with an ellipsis": split. Split from `A new value moves nothing around it`, which also stated how a long text is cut.
- `window`, requirement "A node under the pointer shows its colour for that": split. Split from `A click is a press and a release on one node`: the colour under the pointer is no part of a click.
- `window`, requirement "The field for a name stays while a text shows the name": split. Split from `A name is edited in the place of its text`: how long the field lives is another behaviour than where it stands.
- `window`, requirement "The latest notice covers an earlier one": split. Split from `A notice leaves by itself`.
- `window`, requirement "Inserted text carries no control characters": split. Split from `Text that comes without a key is typed text`.
- `window`, requirement "A double click selects a word": split. Split from `A drag selects text`, which stated four ways to select.
- `window`, requirement "A triple click selects a line": split. Split from `A drag selects text`.
- `window`, requirement "A click with Shift moves the end of the selection": split. Split from `A drag selects text`.
- `window`, requirement "A drag above the first row scrolls back": split. Split from `A drag selects text`; the scrolling stood in a scenario and in no sentence.
- `window`, requirement "A copy of nothing leaves the clipboard": split. Split from `Copied text reads as it was written`; it stood in a scenario and in no sentence.
- `window`, requirement "A drag with Shift selects also when the program has the mouse": split. Split from `A program that asks for the mouse gets it`: what the user keeps is another behaviour than what the program gets.
- `window`, requirement "The release of a button goes where its press went": split. Split from `A program that asks for the mouse gets it`; it stood in a scenario and in no sentence.
- `window`, requirement "Typing and another numbering bring the view back to the screen": split. Split from `The history stands still while the user reads it`, which stated when the view stays and when it goes back.
- `window`, requirement "The app does not wait for rows": split. Split from `The app holds only the rows near the view`; it stood in a scenario and in no sentence.
- `window`, requirement "A link under the pointer shows its address": split. Split from `A link is opened with Command`, which stated the showing and the opening.
- `window`, requirement "A paste arrives in one piece": split. Split from `A paste is one piece of at most 1 MB`, which stated two behaviours.
- `window`, requirement "A paste holds at most 1 MB": split. Split from `A paste is one piece of at most 1 MB`.
- `window`, requirement "The cursor blinks only when it is asked to": split. Split from `Moving parts share four steps a second`: when the cursor blinks is another behaviour than the shared pace.
- `window`, requirement "hanji takes less memory than Ghostty and herdr": split. Split from `The app and the holder take at most 120 MB together`, which stated a limit and a comparison.
- `window`, requirement "A node is read with its label or its texts": split. Split from `The agent list is a list for VoiceOver`: the name of a node is another behaviour than its kind.
- `window`, requirement "The bundle gives a reason for each permission": split. Split from `Hanji.app holds both programs`, which stated three behaviours.
- `window`, requirement "The app runs on macOS 14 and later": split. Split from `Hanji.app holds both programs`; that no tools of a developer are needed stood in a scenario alone.
- `window`, requirement "A refusal that asks nothing of the user is not told": split. Split from `A trouble of the holder is told in a notice`, which stated what is told and what is not.
- `window`, requirement "A lost holder is shown": split. Split from `A lost holder is shown and keys are not kept`, which stated three behaviours.
- `window`, requirement "A key without a holder is not kept": split. Split from `A lost holder is shown and keys are not kept`.
- `window`, requirement "A handover is no loss": split. Split from `A lost holder is shown and keys are not kept`.
- `window`, requirement "Closing the window leaves the app running": split. Split from `Closing the window and quitting ask nothing`, which stated what each of two actions does.
- `window`, requirement "Quitting ends the app without a question": split. Split from `Closing the window and quitting ask nothing`.
- `window`, requirement "The menu holds what the app does itself": split. Split from `A menu item names the key that runs it`, which stated the items and the key that an item shows.
- `window`, scenario "The holder is switched off" of "A window without a holder says why": taken out. The table treats the four results alike, and the scenario `The holder cannot be used` now names them.
- `window`, scenario "The versions do not fit" of "A window without a holder says why": taken out. The table treats the four results alike, and the scenario `The holder cannot be used` now names them.
- `window`, scenario "Sixteen viewers are attached" of "A window without a holder says why": taken out. The table treats the four results alike, and the scenario `The holder cannot be used` now names them.
- `window`, scenario "No described family is installed" of "Text without a described font is in Menlo at 14 points": written. The sentence treats a description whose families are all missing, and no scenario showed it.
- `window`, scenario "A family is described without a size" of "Text without a described font is in Menlo at 14 points": written. The size without a description had no scenario apart from the family.
- `window`, scenario "Each style by itself" of "The styles of a cell can be told apart": written. Most of the listed styles were in no scenario.
- `window`, scenario "Text without a colour, the cursor and the selection" of "The named colours are those of the description": written. The default colours, the cursor and the selection were in no scenario.
- `window`, scenario "The program set a shape" of "The cursor has the shape that the program set": written. No scenario showed a shape of the cursor.
- `window`, scenario "The program set no shape" of "The cursor has the shape that the program set": written. The shape of the description had no scenario.
- `window`, scenario "The window is not active" of "The cursor is an outline where no key goes": written. The window that is not active had no scenario.
- `window`, scenario "Back to the described size" of "The user changes the size of the text": written. The way back to the size of the description had no scenario.
- `window`, scenario "A step below the smallest size" of "The font size stays between 6 and 72 points": written. The lower limit had no scenario.
- `window`, scenario "A row" of "The children of a node lie one after another": written. The order of the children of a row had no scenario.
- `window`, scenario "A column" of "The children of a node lie one after another": written. The order of the children of a column had no scenario.
- `window`, scenario "Nodes without a size" of "Nodes share the room of the node around them": written. A text and another node without a size had no scenario.
- `window`, scenario "The pointer is over the list" of "A list that is too long scrolls": written. The wheel over the list had no scenario.
- `window`, scenario "The pointer is elsewhere" of "A list that is too long scrolls": written. The condition that the pointer is over the list had no scenario for its other side.
- `window`, scenario "A tab inside the view is shown" of "The list moves to the row of the shown tab": written. That the list moves no more than needed had no scenario.
- `window`, scenario "A tab of 8 rows" of "The agent terminal keeps 5 rows": written. A tab of fewer than 10 rows had no scenario.
- `window`, scenario "The release is over the same node" of "A click is a press and a release on one node": written. The click that runs its command had no scenario here.
- `window`, scenario "A notice of a state" of "A notice leaves by itself": written. The notice that stays as long as its state had no scenario here.
- `window`, scenario "The earlier state ended meanwhile" of "The latest notice covers an earlier one": written. The condition that the state still lasts had no scenario for its other side.
- `window`, scenario "A text field is open" of "A key goes to one place": written. The first place names a question and a text field, and only the question had a scenario.
- `window`, scenario "A paste between two letters" of "Keys keep their order": written. The sentence names pastes, and no scenario showed one.
- `window`, scenario "A key of the menu in Korean" of "A shortcut is matched by the Latin letter of its key": written. The sentence names a menu key, and only a binding and Control had a scenario.
- `window`, scenario "A letter that has accents is held" of "A held key repeats": written. That no list of accents opens had no scenario, and `j` has no accents.
- `window`, scenario "A letter" of "Without a keyboard mode a key has its old form": written. The clause on the text of a key had no scenario.
- `window`, scenario "A letter with Control" of "Without a keyboard mode a key has its old form": written. The clause on a control byte had no scenario here.
- `window`, scenario "A key that has a form of its own with its modifier" of "modifyOtherKeys gives a key with its modifier": written. The sentence leaves such a key out, and no scenario showed it.
- `window`, scenario "A composition over a text is taken back" of "A composition is shown at the cursor and sent nowhere": written. That the cells below keep their content had no scenario.
- `window`, scenario "A syllable grows in the field" of "A text field takes Korean as a terminal does": written. The composition at the cursor of the field had no scenario.
- `window`, scenario "Blanks at the end of a row" of "Copied text reads as it was written": written. The clause on blanks had no scenario.
- `window`, scenario "The largest selection" of "A copy holds at most 8 MB": written. The size that is still copied had no scenario.
- `window`, scenario "A drag that the program asked for" of "A program that asks for the mouse gets it": written. The mode that names drags had no scenario in which the program gets them.
- `window`, scenario "Every motion" of "A program that asks for the mouse gets it": written. The mode that names every motion had no scenario.
- `window`, scenario "A click with Command" of "A link is opened with Command": written. The click that opens a link had a scenario only for a program that asked for the mouse.
- `window`, scenario "An address that holds both brackets" of "An address in the text is a link": written. A closing bracket with its opening one had no scenario.
- `window`, scenario "An address that is too long" of "An address in the text is a link": written. The limit of 2083 bytes had no scenario.
- `window`, scenario "An address of the web or of mail" of "Only known kinds of addresses are opened": written. The kinds that are opened had no scenario.
- `window`, scenario "A tab in the text" of "A paste carries no control characters": written. The exception for a tab had no scenario.
- `window`, scenario "Another viewer types during a paste" of "A paste arrives in one piece": written. The other viewer stood in the scenario of the largest text, which joined the two requirements.
- `window`, scenario "Two files" of "Files are pasted as their paths": written. The space between two paths had no scenario.
- `window`, scenario "The user works in another app" of "A program may write the clipboard while the user works in it": written. The condition that the window is active had no scenario.
- `window`, scenario "The colours changed" of "A program that asks for a colour gets the one on the screen": written. That the holder is told of changed colours had no scenario.
- `window`, scenario "The cells alone change their size" of "The app tells the room of the terminals it shows": written. A change of the size in pixels alone had no scenario.
- `window`, scenario "A pause in a drag" of "A room is told once it has settled": written. The clause on 100 ms had no scenario.
- `window`, scenario "A stream of output while the user types" of "Drawing holds up no key": written. The sentence names output of the holder, and only the screen without a frame had a scenario.
- `window`, scenario "Nobody asks for a blinking cursor" of "The cursor blinks only when it is asked to": written. The cursor that nobody asked to blink had no scenario.
- `window`, scenario "A tool asks for a line, a text and a point" of "VoiceOver reads the shown rows": written. Three of the four listed answers were in no scenario.
- `window`, scenario "A word is selected" of "The focused terminal is the focused element": written. What is selected had no scenario.
- `window`, scenario "A node outside the list" of "The agent list is a list for VoiceOver": written. The button outside the list stood in a scenario on the name of a node, which joined the two requirements.
- `window`, scenario "A node with a label" of "A node is read with its label or its texts": written. The label had no scenario.
- `window`, scenario "The bundle is all that a computer has of hanji" of "Hanji.app holds its four programs": written. The configuration in the bundle had no scenario.
- `window`, scenario "The reasons are read" of "The bundle gives a reason for each permission": written. The reasons for the permissions had no scenario.
- `window`, scenario "The oldest macOS" of "The app runs on macOS 14 and later": written. The version of macOS had no scenario.
- `window`, scenario "The items are read" of "The menu holds what the app does itself": written. The items of the menu had no scenario.
- `window`, scenario "The key runs the item" of "A menu item names the key that runs it": written. The item that shows its key had no scenario.
- `window`, requirement "A character takes the cells that the engine gives it": reworded. That a wide glyph is scaled down and a narrow one centred stood in two scenarios and in no sentence.
- `window`, requirement "The styles of a cell can be told apart": reworded. The thicker strokes of a font without a bold face stood in a scenario and in no sentence.
- `window`, requirement "Without a keyboard mode a key has its old form": reworded. That mode 1 changes the cursor keys stood in a scenario and in no sentence.
- `window`, requirement "A composition is shown at the cursor and sent nowhere": reworded. The sentence put a composition from the cursor on, and its scenario for the last column put it over the last two.
- `window`, requirement "A text field takes Korean as a terminal does": reworded. That no terminal gets a part of a composition of the field stood in two scenarios and in no sentence.
- `window`, requirement "A program that asks for the mouse gets it": reworded. That an event past the limit of the old form is not sent stood in a scenario and in no sentence.
- `window`, requirement "The history stands still while the user reads it": reworded. What is shown when the rows in view leave the history stood in a scenario and in no sentence.
- `window`, requirement "A link is opened with Command": reworded. That a program with the mouse gets nothing of the click stood in a scenario and in no sentence.
- `window`, requirement "Only known kinds of addresses are opened": reworded. The notice for an address that is not opened stood in two scenarios and in no sentence.
- `window`, requirement "Several lines are pasted into a shell after a question": reworded. What Escape does in the question stood in a scenario of another requirement and in no sentence.
- `window`, requirement "A trouble of the holder is told in a notice": reworded. That refused input is dropped after `input-full` stood in a scenario and in no sentence.
- `window`, scenario "No family is described" of "Text without a described font is in Menlo at 14 points": reworded. Its result gives 14 points, so its condition now says that no size is described.
- `window`, scenario "A frame around a text" of "Lines and blocks of neighbouring cells touch": reworded. It named the lines alone and now names a block too.
- `window`, scenario "Large text in a small window" of "The agent terminal keeps 20 columns": reworded. The sentence names an open drawer, which the scenario left out.
- `window`, scenario "The user makes the window small" of "The window is never smaller than 480 by 320 points": reworded. It named the width alone and now names the height too.
- `window`, scenario "A status or a name changes" of "A new value moves nothing around it": reworded. The scenario `A status changes` named the status alone, and the sentence treats a text the same way.
- `window`, scenario "The focus moves while a key is down" of "A release goes where its press went": reworded. The sentence names repeats and releases, and the scenario named the release alone.
- `window`, scenario "Flag 2 with a repeat and a release" of "The kitty keyboard flags of the screen decide the form of a key": reworded. The scenario `Flag 2 with a release` left the repeat out.
- `window`, scenario "A syllable grows" of "A composition is shown at the cursor and sent nowhere": reworded. Its result now holds the underline that the sentence names.
- `window`, scenario "The text and the address differ" of "A link under the pointer shows its address": reworded. Its result now holds the underline that the sentence names.
- `window`, scenario "The largest text" of "A paste holds at most 1 MB": reworded. The other viewer was taken out of it, since it belongs to `A paste arrives in one piece`.
- `window`, scenario "Small text on a large screen" of "A room has at most 1,000 columns and 500 rows": reworded. It named the columns alone and now names the rows and the rest of the region too.
- `window`, scenario "Five agents work" of "Moving parts share four steps a second": reworded. The sentence has the cursor and the signs move in the same frames, and the scenario had signs alone.
- `window`, scenario "A cursor that blinks" of "The cursor blinks only when it is asked to": reworded. Its result now holds that the cursor blinks before it stands still.
- `window`, scenario "An external screen comes back or goes" of "Drawing goes on after the screen went away": reworded. The scenario `An external screen wakes` left out the unplugged screen and the changed refresh rate, which the sentence treats the same way.
- `window`, scenario "A node without a label" of "A node is read with its label or its texts": reworded. The button went to the requirement on the kind of a node, and two texts now show their order.
- `window`, scenario "The holder cannot be used" of "A window without a holder says why": reworded. The scenario `The holder does not start` now names the four results that the table treats alike.
- `window`, scenario "The connection breaks" of "A lost holder is shown": reworded. Its result now holds the missing cursor that the sentence names.
- `window`, scenario "The connection comes back" of "A lost holder is shown": reworded. Its result now holds the 2 s that the sentence names.
- `remote`, requirement "The signature of an act covers the number that the holder gave for it": split. "The app hands an act on trust to the holder of its own computer" said which holder gets an act and also what a signature covers.
- `remote`, requirement "A statement from another device is taken without a check of its number": split. "The app hands an act on trust to the holder of its own computer" also said what a device does with a statement of another device, which is no act that the app hands over.
- `remote`, scenario "Two checks fail" of "An act on trust that fails its check is refused with a reason": written. The clause that the first reason that fits is given had no scenario.
- `remote`, scenario "The person confirms" of "An act that widens or changes trust asks for a person at the computer": reworded. The requirement lists Touch ID and the password of the Mac alike, and the scenario named neither.
- `remote`, requirement "The approving device shows a code for one new device": reworded. The scenario of a relay that does not answer within 10 seconds showed a condition that no sentence held, so the requirement now says it.
- `remote`, scenario "A person adds a device" of "The approving device shows a code for one new device": reworded. Its line on what the relay received went to the requirement on the secret digits.
- `remote`, requirement "The relay cannot test guesses at the secret digits": split. What the relay gets of a code is another behaviour than showing the code, and it takes in the ban on testing guesses afterwards from "A code allows one attempt".
- `remote`, scenario "The code is shown" of "The relay cannot test guesses at the secret digits": split. It holds the line on what the relay received that stood in "A person adds a device".
- `remote`, scenario "An attacker goes on guessing after its attempt" of "The relay cannot test guesses at the secret digits": written. The ban on testing guesses after the attempt had no scenario.
- `remote`, scenario "One digit is wrong or two neighbouring digits are exchanged" of "A slip of the finger does not use up a code": reworded. One clause lists both slips and treats them alike, so one scenario names them.
- `remote`, scenario "Two neighbouring digits are exchanged" of "A slip of the finger does not use up a code": taken out. Its condition is named in the scenario of one wrong digit, with the same result.
- `remote`, scenario "The person cancels or the approving device loses the relay" of "A code ends after five minutes": reworded. The clause lists the cancelling and the lost connection alike, and the lost connection was in no scenario.
- `remote`, requirement "What follows the proof of the code is between the two ends": split. "Nothing of a device is told before both ends proved the code" held what is sent before the proof and also who can read and change what follows it.
- `remote`, scenario "The relay reads what follows the proof" of "What follows the proof of the code is between the two ends": written. The clause names reading and changing, and only changing had a scenario.
- `remote`, scenario "A signature is of another pairing or of another use" of "A new device proves that it holds its keys": reworded. One clause treats a signature of another pairing and one of another use alike, so one scenario names them.
- `remote`, scenario "The two keys are given in each other's place" of "A new device proves that it holds its keys": taken out. Its condition is named in the scenario of a signature of another pairing, with the same result.
- `remote`, scenario "The device joins a personal group" of "A person approves the device by its name": written. The screen says what the device will be able to do, and only the organisation group had a scenario.
- `remote`, requirement "A name has 1 to 64 characters": reworded. "A name cannot disguise a device" stated three behaviours, and this name says the first, which stays in its place.
- `remote`, scenario "The name is too long or empty" of "A name has 1 to 64 characters": written. The refusal with `name not allowed` had no scenario.
- `remote`, requirement "A name is shown without characters that disguise it": split. Leaving characters out of a shown name is the second behaviour of "A name cannot disguise a device".
- `remote`, requirement "Two devices of one name are told apart": split. Telling two devices of one name apart is the third behaviour of "A name cannot disguise a device".
- `remote`, scenario "The record fails a check" of "The new device checks the record it is given": reworded. The requirement lists three checks of the record alike, and the scenario named one.
- `remote`, requirement "A device keeps the group that it joined": split. "The new device checks the record it is given" held the check at the joining and also what the device refuses from then on.
- `remote`, requirement "A device founds a group": reworded. That the founder of an organisation group is an administrator stood in a scenario alone, so the requirement now says it.
- `remote`, requirement "A device is in at most one group of a kind": split. "A device founds a group" held the founding and also the bound on the groups of a device.
- `remote`, scenario "The device joins a group of the other kind" of "A device is in at most one group of a kind": written. That a device may be in one group of each kind had no scenario.
- `remote`, scenario "The statement fails a check" of "A statement that does not verify changes nothing": reworded. One clause lists the checks and treats each failure alike, so one scenario names them, with the length above 4 KiB that no scenario had.
- `remote`, scenario "The signer is a stranger" of "A statement that does not verify changes nothing": taken out. Its condition is named in "The statement fails a check", with the same result.
- `remote`, scenario "The statement is of another group" of "A statement that does not verify changes nothing": taken out. Its condition is named in "The statement fails a check", with the same result.
- `remote`, scenario "The statement is signed by the device key" of "A statement that does not verify changes nothing": taken out. Its condition is named in "The statement fails a check", with the same result.
- `remote`, requirement "A statement of an unknown kind asks for a newer version": split. Its scenario stood under "A statement that does not verify changes nothing", though the signature holds and the app says something, which no sentence held.
- `remote`, scenario "An administrator of an organisation group approves" of "Who may approve a device": written. The clause on an organisation group had a scenario for the member that may not and none for the administrator that may.
- `remote`, scenario "A member becomes an administrator" of "An administrator makes another administrator": reworded. The requirement lists the approval and a later time alike, and the scenario named neither.
- `remote`, requirement "The only administrator is told so": split. "An administrator makes another administrator" held the act and also what an organisation group with one administrator says.
- `remote`, scenario "An administrator removes a device" of "Who may remove a device": written. The clause that an administrator may remove every device had no scenario.
- `remote`, scenario "The removal keeps nothing of an administrator" of "An approval by a removed device counts only when the removal keeps it": written. The clause names approvals, renewals and administrators, and only approvals had a scenario.
- `remote`, requirement "The screen of a removal lists what the removed device let in": split. "An approval by a removed device counts only when the removal keeps it" held what counts and also what the screen lists.
- `remote`, scenario "The removed device let in two devices" of "The screen of a removal lists what the removed device let in": written. What the screen of the removal lists had no scenario.
- `remote`, scenario "Four hundred days pass for a personal group and for an administrator" of "A place in an organisation group ends after ninety days": reworded. One clause lists the personal group and the place of an administrator alike, and the scenario named the group alone.
- `remote`, scenario "A device is removed from a full record" of "A record is bounded": written. The bound of 1,024 statements for a removal had no scenario.
- `remote`, scenario "A statement arrives while a channel is open" of "Statements travel by the relay and by every channel": written. The clause on a new statement that arrives had no scenario.
- `remote`, requirement "Turning 다른 기기에서 열기 off ends the open channels": split. Its scenario stood under the requirement on when a computer is opened, and no sentence held the end of the channels.
- `remote`, scenario "The device was not let in" of "A device of the organisation opens a computer only when its person let that device in": reworded. One clause lists the member, the administrator and the device let in elsewhere alike, so one scenario names them.
- `remote`, scenario "A device joins the organisation later" of "A device of the organisation opens a computer only when its person let that device in": taken out. Its condition is named in "The device was not let in", with the same result.
- `remote`, scenario "The last way of an attached device ends" of "A device that is no longer let in loses its open channels": reworded. One clause lists the removal, the end of a place and the change of the list alike, so one scenario names them.
- `remote`, scenario "The place of the device ends by time" of "A device that is no longer let in loses its open channels": taken out. Its condition is named in "The last way of an attached device ends", with the same result.
- `remote`, scenario "The person takes the device off the list" of "A device that is no longer let in loses its open channels": taken out. Its condition is named in "The last way of an attached device ends", with the same result.
- `remote`, scenario "Another way is left" of "A device that is no longer let in loses its open channels": written. The requirement speaks of the last way, and a device that keeps another way had no scenario here.
- `remote`, requirement "A person at the computer can end the channel of a device": split. "A computer shows who is attached from another device" held the showing and also the ending of a channel, and that the device stays away stood in the scenario alone.
- `remote`, scenario "The other end lacks one of the two keys" of "Both ends prove themselves before the viewer protocol begins": reworded. One clause asks for both keys and treats the lack of either alike, so one scenario names them.
- `remote`, scenario "The other end stole the channel key and lacks the device key" of "Both ends prove themselves before the viewer protocol begins": taken out. Its condition is named in "The other end lacks one of the two keys", with the same result.
- `remote`, scenario "The relay changes the group or a device in the request" of "A channel is bound to what it was opened for": reworded. The requirement lists the group and the two devices alike, and the scenario named the group alone.
- `remote`, requirement "A holder keeps at most eight unproven openings": split. "An opening that does not finish is given up" held the time of one opening and also the count of all.
- `remote`, requirement "A frame for a channel that is not open is dropped": split. Its scenario stood under the requirement on frames that end a channel, though it ends none, and no sentence held it.
- `remote`, requirement "A channel ends after a day": split. "The keys of a channel are replaced while it is open" held the change of keys and also the end of a channel by time.
- `remote`, requirement "Output is joined": reworded. "Output is joined and input is not held" stated two behaviours, and this name says the first, which stays in its place.
- `remote`, scenario "A program echoes a key after a pause" of "Output is joined": split. It holds the part of "One key is pressed" that shows the holder and its output.
- `remote`, requirement "Input is not held": split. That a viewer sends input at once is the second behaviour of "Output is joined and input is not held".
- `remote`, scenario "One key is pressed" of "Input is not held": reworded. It joined the viewer that sends input and the holder that sends output, which do not affect each other, and keeps the viewer.
- `remote`, requirement "Choosing a computer attaches the app to its holder": split. "The app lists the computers it can open" held what the list shows and also what a choice does, and the case of a computer without a connection stood in a scenario alone.
- `remote`, scenario "The computer is connected" of "Choosing a computer attaches the app to its holder": written. That a choice opens a channel and attaches the app had no scenario.
- `remote`, requirement "A laptop with a closed lid sleeps also while a device is attached": split. "A computer that sleeps is not reached" held that a sleeping computer is not woken and also that a viewer does not keep a closed laptop awake.
- `remote`, scenario "A frame comes before the proof" of "A connecting device proves its key to the relay": written. The ban on passing a frame before the proof had no scenario.
- `remote`, requirement "The relay ends the connections of a removed device": split. Its scenario stood under the requirement on the proof at the connecting, and no sentence held it.
- `remote`, requirement "The relay closes a connection that does not prove itself in time": split. Its scenario stood under the requirement on the proof at the connecting, and no sentence held the 15 seconds.
- `remote`, scenario "The device connects as the other kind" of "A second connection takes the place of the first only after its proof": written. That a device has a connection as a holder and one as a viewer had no scenario.
- `remote`, requirement "What the relay keeps names nobody beyond the records": split. "What the relay can learn is limited" held what passes the relay and also what it stores and logs, and the address of a request stood in the scenario alone.
- `remote`, scenario "The log and the storage are read after a session" of "What the relay keeps names nobody beyond the records": reworded. It left out the network address that the sentence names, and "neither of them" did not say of what.
- `remote`, requirement "The relay closes a connection that sends too much": reworded. "The relay bounds what one side can use" stated two behaviours, and this name says the first, which stays in its place.
- `remote`, scenario "A connection sends much before its proof" of "The relay closes a connection that sends too much": written. The bound of 8 KiB before the proof had no scenario.
- `remote`, requirement "The relay bounds the attempts to get in": split. Refusing further attempts is another behaviour than closing a connection for what it sends.
- `remote`, scenario "A group is connected to too often" of "The relay bounds the attempts to get in": written. The bound of 60 new connections a minute had no scenario.
- `remote`, requirement "Only a proven member opens a pairing room": split. "A pairing room is short and small" held who opens a room and also the bounds of a room.
- `remote`, scenario "The devices send more than a room passes" of "A pairing room is short and small": written. The bound of 8 MiB had no scenario.
- `remote`, scenario "Five minutes pass" of "A pairing room is short and small": written. The end of a room after 5 minutes had no scenario.
- `remote`, scenario "A connection held for a minute" of "A cut connection comes back by itself": written. The clause that a connection of 60 seconds sets the wait back had no scenario.
- `remote`, scenario "The network changes or the person presses the button while the device waits" of "A change that can bring the connection back starts an attempt at once": reworded. One clause lists the change of network and the button alike, so one scenario names them.
- `remote`, scenario "The person presses the button" of "A change that can bring the connection back starts an attempt at once": taken out. Its condition is named in the scenario of the change of network, with the same result.
- `remote`, scenario "A device is paired, let in, attached and refused" of "What happens to trust and to channels is logged on the computer": reworded. One clause lists the events that are logged alike, and the scenario named the opening and the end of a channel alone.
- `remote`, requirement "Refusals that repeat become one line": split. "What happens to trust and to channels is logged on the computer" held what is logged and also how repeated refusals are joined.
- `remote`, requirement "A line of the log of access that cannot be written is counted": split. "The log of access is bounded" held the size of the log and also what happens to a line that cannot be written.

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| `engine`, Bytes that are not UTF-8 become one mark each: Each longest part of a faulty character, as Unicode defines it, is shown as one U+FFFD (missing: in part: the scenarios name a byte that begins nothing and a character that is cut short. A first byte followed by a byte that is not allowed after it (`E0 80 80`, `ED A0 80`, `F4 90 80 80`), where Unicode gives one mark for each byte, is in no scenario; an engine that shows one mark for all of `ED A0 80` passes) | none | A byte that is not allowed after the first one |
| `engine`, Controls of eight bits are not honoured: The bytes `80` to `9F` never begin or end a sequence, neither as they are (missing: in part: `9B` in text and `9C` as the last byte of a character in a title are named. `90` and `9D`, which would begin a DCS and an OSC, `84`, `85`, `88` and `8D`, which would move the cursor or set a stop, and a `9C` that stands alone in a string are not) | none | Other controls of eight bits in text + A string is not ended by them |
| `engine`, Controls of eight bits are not honoured: nor as the characters U+0080 to U+009F in UTF-8 (missing: in part: only U+009B in text is named. No scenario has a character that would end a string (U+009C inside an OSC), nor U+0090, U+009D or U+0085) | none | Other controls of eight bits in text + A string is not ended by them |
| `engine`, Controls inside a control sequence are carried out at once: A control byte below `20` [...] that arrives between `ESC` and the end of a control sequence takes effect at once (missing: `at once`: a line feed keeps the column and `CSI 2 C` keeps the row, so an engine that carries the line feed out after the sequence also ends in row 2, column 3. A carriage return in place of the line feed would tell the two apart. The line feed is also the only control that is named, and no control stands between `ESC` and `[`) | none | A carriage return inside a cursor movement + A control right after `ESC` |
| `engine`, `NUL` and `7F` are dropped: The bytes `00` and `7F` have no effect wherever they arrive (missing: in part: text, a control sequence and an OSC are named. A DCS, the place between `ESC` and the byte after it, a pending wrap, and the place between two bytes of one UTF-8 character are not; for the last, line 63 asks for a U+FFFD and this clause for none) | also between the bytes of one character (specs/engine/spec.md:139) | After `ESC`, in a DCS and inside a character + While a wrap is pending |
| `engine`, A sequence that is cut off has no effect: `CAN` and `SUB` end each sequence that is open (missing: in part: `SUB` is in no scenario, and `CAN` is shown in a control sequence and in a DCS but not in an OSC) | none | `CAN` and `SUB` end each kind |
| `engine`, A sequence that is cut off has no effect: `ESC` ends it and begins another (missing: in part: shown for an OSC. An `ESC` inside a control sequence (`CSI 3`, then `CSI 1 m`) or inside a DCS is in no scenario) | none | `ESC` inside a control sequence and a DCS |
| `engine`, A sequence that the engine does not know leaves no trace: A sequence that this spec does not name is read to its end and changes nothing: no cell, no mode, no reply (missing: in part: strings, and known last bytes with another mark, are named. A control sequence with an unknown last byte (`CSI 5 z`), an unknown sequence of `ESC` (`ESC Z`, `ESC # 8`) and an unknown number of a mode (`CSI ? 9999 h`) are not. The first scenario looks at the look of `x` alone, so a last byte that is printed passes it) | none | Other sequences without a meaning |
| `engine`, A sequence that the engine does not know leaves no trace: WHEN a program sets two modes in one sequence, such as `CSI ? 1000 ; 1006 h` or `CSI ? 25 ; 9999 l` THEN the engine takes the whole sequence for one that it does not know, and no mode changes | A sequence that sets or takes away modes does so for each mode that it lists (specs/engine/spec.md:230) | The mouse is set in one sequence |
| `engine`, The parameters of a control sequence have limits: A control sequence takes at most 24 parameters, those after a colon counted (missing: in part: 25 are refused, and no scenario shows that 24 are taken; an engine that refuses from 17 on passes) | none | As many parameters as there may be |
| `engine`, The parameters of a control sequence have limits: A parameter above 65,535 counts as 65,535 (missing: the value: 99999999999999999999 is 65,535 modulo 65,536, so an engine whose parameter wraps around in 16 bits also ends in column 80, as does one with any limit from 79 on. `CSI 65537 C`, which such an engine takes for 1, is in no scenario) | none | A number just above the limit |
| `engine`, A parameter that is left out is the default of its sequence: An empty parameter is the default of its sequence (missing: in part: only `CSI C` is named. An empty parameter beside a given one (`CSI ; 5 H`, `CSI ; 31 m`) and a sequence whose default is not 1 (`CSI J`, `CSI r`) are in no scenario) | none | An empty parameter beside a given one + A default that is not 1 + The margins are taken away |
| `engine`, The strings of a program have limits: The engine keeps no more bytes of an open sequence than the limit of its kind (missing: in part: shown for `OSC 2` and `ESC _`. An OSC 52 and a DCS that do not end are in no scenario) | none | A clipboard and a DCS that do not end |
| `engine`, The strings of a program have limits: `ESC _`, `ESC ^` and `ESC X` \| 0 bytes: they are only read to their end (missing: in part: `ESC ^` and `ESC X`) | none | A string that is only read to its end |
| `engine`, A number in a sequence does not multiply the work: The work for one sequence is bounded by the size of the screen and not by its numbers (missing: no scenario: both look at the screen and the history after the sequence. An engine that scrolls an empty screen 65,535 times and gives the history 24 rows passes both) | none | The work is counted |
| `engine`, A terminal has 2 to 1,000 columns and 1 to 500 rows: A terminal is made with a size in this range (missing: in part: 2 by 1 is named. That 1,000 columns and 500 rows are taken is in no scenario; an engine that refuses from 501 columns on passes) | none | The largest size |
| `engine`, A terminal has 2 to 1,000 columns and 1 to 500 rows: and changes to one (missing: no scenario of this requirement has a change that is taken) | none | A change inside the range |
| `engine`, A terminal has 2 to 1,000 columns and 1 to 500 rows: Another size is refused with `size-refused` (missing: in part: a change to 1 column and a new terminal of 1,001 columns or 501 rows are named. 0 rows, and a change to 1,001 columns or 501 rows, are not) | none | Other sizes outside the range |
| `engine`, The cursor moves by these sequences: A movement past an edge stops at the edge (missing: in part: only `CSI 999 ; 999 H` is named. Up past row 1, left and backspace past column 1, right by a count, and `CSI E` and `CSI F` past the edge are in no scenario; an engine whose backspace in column 1 goes to the row above passes) | none | A count past each edge |
| `engine`, The cursor moves by these sequences: A movement of the last row of the table moves the rows by one there instead (missing: in part: the line feed and `ESC M` are named. `0B`, `0C`, `ESC D` and `ESC E` in the last row are not) | none | The other steps down in the last row |
| `engine`, The cursor moves by these sequences: WHEN the margins are 1 and 19 on 24 rows, and a program sends a line feed in row 24 THEN all 24 rows move up by one, those of the box below the margins too | Outside of them it stops at the edge of the screen and moves no row. (specs/engine/spec.md:565) | A line feed below the region |
| `engine`, The cursor moves by these sequences: WHEN the margins are 5 and 10, the cursor is in row 8, and a program sends `CSI 99 A` or `CSI 99 B` THEN the cursor goes to row 1 or to row 24, past the margin | goes no further than that margin (specs/engine/spec.md:605) | The cursor is between the margins + The cursor is outside the margins |
| `engine`, A tab moves the cursor to a stop: Without a stop in the direction of the movement, the cursor goes to the edge (missing: in part: the left edge is named, the right edge is not in a scenario of this requirement) | none | No stop is left to the right |
| `engine`, The cursor is saved and restored: Restored without a saved one, the cursor goes to row 1, column 1 with the default look (missing: in part: `with the default look`; the scenario sets no look and looks at the place alone) | none | Nothing was saved |
| `engine`, The cursor is saved and restored: WHEN a program saves the cursor once and restores it twice, with a movement in between THEN the first restore uses the saved cursor up, and the second goes to row 1, column 1 | which stays saved until the next one or a reset (specs/engine/spec.md:486) | It is restored twice |
| `engine`, Erasing: None of them [...] adds to the history (missing: in part: only `CSI 2 J` is looked at in the history. `CSI J` from row 1, which empties the whole screen too, and `CSI 1 J` are not) | none | The whole screen is erased from one of its ends |
| `engine`, Erasing: WHEN a program sends `CSI 100 X` in column 71 of a row of 80 columns THEN the engine erases the last 10 cells of the row and goes on with 90 cells of the rows below | at most to the end of the row (specs/engine/spec.md:525) | More cells than the row has |
| `engine`, Margins bound the scrolling: sets the first and the last row of the region that scrolls (missing: in part: the bottom margin is shown with a line feed. The top margin is not: an engine whose `ESC M` in row 5 goes on to row 4 passes) | none | A step up at the top margin |
| `engine`, Margins bound the scrolling: The top has to be above the bottom, or the sequence has no effect (missing: in part: a top below the bottom is named, a top equal to the bottom (`CSI 5 ; 5 r`) is not) | none | The margins are the wrong way round |
| `engine`, Margins bound the scrolling: WHEN the margins are 5 and 10, and a program sends `CSI r` without parameters THEN nothing changes, and the margins stay 5 and 10 | A margin that is left out is the first or the last row of the screen (specs/engine/spec.md:563) | The margins are taken away |
| `engine`, Places can count from the margins: the cursor stays between the margins (missing: in part: shown for `CSI H`. A movement by a count past a margin (`CSI 99 A`, `CSI 99 B`) and a place below the margins given with `CSI d` are in no scenario) | none | Other movements past a margin |
| `engine`, Places can count from the margins: WHEN the margins are 5 and 10, the cursor is in row 7, column 3, and a program sends `CSI ? 6 h` or `CSI ? 6 l` and then text THEN the cursor does not move, and the text stands in row 7 | Setting this mode and taking it away each move the cursor to the first place. (specs/engine/spec.md:631) | The mode moves the cursor |
| `engine`, Rows are inserted and deleted: both between the margins and only with the cursor between them (missing: in part: `CSI L` with the cursor outside the margins) | none | The cursor is outside the margins |
| `engine`, Rows are inserted and deleted: both move the cursor to column 1 (missing: in part: `CSI L`; its scenario names no column and does not look at the cursor) | none | Rows are inserted between margins |
| `engine`, Rows are inserted and deleted: Rows that pass a margin are gone (missing: in part: no scenario of this requirement looks at the history or has a region that begins at row 1, where `CSI M` in row 1 could hand its rows to the history) | none | Rows are deleted at the top of the screen |
| `engine`, The region is scrolled by a count: Rows that pass a margin are gone, apart from those that the history takes (missing: in part: no scenario of this requirement looks at the history, neither for a row that is gone nor for one that it takes) | none | What the history takes |
| `engine`, The region is scrolled by a count: WHEN the cursor is in row 8, column 4, and a program sends `CSI 2 S` or `CSI 2 T` THEN the rows move, and the cursor goes to column 1, as it does for `CSI L` and `CSI M` | `CSI n S` moves the rows between the margins up and `CSI n T` down. Rows that pass a margin are gone, apart from those that the history takes. The cursor stays where it is. (specs/engine/spec.md:687) | The cursor stays |
| `engine`, Cells are inserted and deleted: WHEN a program sends `CSI 2 @` in column 2 and then writes `x` THEN the cursor went behind the inserted cells, and `x` is in column 4 | Cells that pass the edge of the row are gone. The cursor stays where it is. (specs/engine/spec.md:715) | Text follows |
| `engine`, A mode inserts each character: While `CSI 4 h` is set, each character is inserted at the cursor (missing: in part: `While`; no scenario writes after `CSI 4 l`, so a mode that cannot be ended passes) | none | The mode ends |
| `engine`, A mode inserts each character: Cells that pass the edge of the row are gone (missing: no scenario: the row `abc` does not reach the edge) | none | A character is inserted into a full row |
| `engine`, Half of a wide character is never left: When one of the two cells of a wide character is written over, erased, cut off or moved apart from the other, the other cell becomes empty (missing: in part: in every scenario the second cell is taken and the first is left. The first cell written over, erased or deleted with the second left (`x` in column 1 of `가b`, `CSI P` in column 1) is in none, nor is a cell that is cut off by fewer columns) | none | A letter over the first half + The first half is erased or deleted + The screen gets narrower |
| `engine`, A faulty part of a look is skipped alone: A value of 38, 48 or 58 with semicolons takes the parts of its color with it (missing: in part: 48 and 58; and for 38 the form `38 ; 5 ; n` with an `n` above 255) | none | Faulty colors of the background, the underline and the 256 |
| `engine`, A terminal has at most 65,535 looks at once: The looks that the screens and the history use are counted together, each different one once (missing: in part: no scenario has text on the alternate screen, and none has one look in more cells than there is room for looks) | none | One look in many cells + Colors on both screens |
| `engine`, A terminal has at most 65,535 looks at once: A terminal has at most 65,535 looks at once (missing: the number: the third scenario says `after the looks were used up` and not after how many. An engine that has room for 1,000 looks passes all three) | none | More colors than looks at once + Colors on both screens |
| `engine`, The links of a terminal have a limit: with at most 1,048,576 bytes of addresses and `id` values together (missing: in part: the `id` values; the scenario has links without one, so an engine that counts the addresses alone passes) | none | Links with long ids |
| `engine`, Line drawing characters: with another letter in place of `0` the set is ASCII (missing: in part: `ESC ( B` is named. Another letter than `B`, and the second set (`ESC ) B`), are not) | none | Another letter ends the set |
| `engine`, Line drawing characters: In the set of line drawing the letters `_` to `~` are shown as the characters of the VT100 for them (missing: in part: `l`, `q` and `k` are named, the 29 others are not, among them `x`, `m`, `j`, `n`, `t`, `u`, `v` and `w`, of which boxes are made) | none | Each character of the set |
| `engine`, The alternate screen begins empty and saves nothing: switch to the alternate screen, which is empty each time (missing: in part: the second entry does not say with which sequence, and the scenario of `1047` and `47` enters once. A second entry with `CSI ? 47 h`, where line 1746 has the reference differ, is not named) | none | It is entered a second time |
| `engine`, The alternate screen begins empty and saves nothing: A switch to the screen that is in use has no effect (missing: in part: `CSI ? 1049 h` on the alternate screen is named. `CSI ? 1049 l` on the main screen is not: an engine that then restores a cursor, and so moves it to row 1, column 1, passes) | none | The main screen is in use already |
| `engine`, The alternate screen begins empty and saves nothing: WHEN a program sets the margins 5 and 10 on the alternate screen and leaves it, or is killed and the shell leaves it THEN the margins hold on the main screen too, and the shell scrolls in the rows 5 to 10 alone | The margins, the look, the character sets, the tab stops and the modes belong to the terminal (specs/engine/spec.md:998) | A program changes settings on the alternate screen + The cursor is restored on the way back |
| `engine`, The alternate screen begins empty and saves nothing: WHEN the cursor is in row 5 of the main screen, and a program enters with `CSI ? 47 h`, writes 100 rows and leaves with `CSI ? 47 l` THEN the cursor is in the last row of the main screen, where it was on the alternate one | At every other switch, the one by `CSI ? 1049 h` among them, the cursor stays in its row and its column. (specs/engine/spec.md:959) | The place of the cursor with the older sequences |
| `engine`, The full reset: makes the terminal as a new one of the same size (missing: in part: the terminal of the scenario has text, a history, a title, a status and the alternate screen. The modes, the margins, the tab stops, the character sets, the saved cursors and the keyboard stacks are not set before the reset, so an engine that keeps them passes) | none | Every setting was changed |
| `engine`, The full reset: without a title, a directory, links or status records (missing: in part: a directory and links) | none | Every setting was changed |
| `engine`, The width of a character: Width is counted by Unicode 18.0 (missing: the version: no character of the scenario is new in 18.0 or changed its width shortly before, so an engine with the tables of an earlier version passes) | none | The published tables |
| `engine`, Characters that a reader sees as one share a place: A cluster is as wide as its first code point (missing: in part: every cluster whose width the scenarios give takes 2 cells. A narrow first code point with narrow ones after it is in none, so an engine that gives each cluster of several code points 2 cells passes) | none | Narrow code points alone |
| `engine`, A Hangul syllable takes two cells in both of its forms: A syllable that is written as one code point and the same syllable written as its letters each take 2 cells, as one character (missing: in part: the syllable that is written as one code point) | none | One syllable in both forms |
| `engine`, Variation selectors change the width of an emoji: After another code point both are dropped (missing: in part: U+FE0E after a code point that is no base for it) | none | A letter with a selector |
| `engine`, A character that grows at the edge moves as a whole: the row that it left ends softly (missing: no scenario: the first looks at the cells and not at the end of the row) | none | A heart in the last column |
| `engine`, A character that grows at the edge moves as a whole: and the code point is dropped (missing: no scenario: the second looks at the place and the 1 cell, and a heart that keeps U+FE0F passes) | none | Wrapping is off |
| `engine`, A program can turn the joining off: The joining into clusters is on in a new terminal (missing: no scenario of this requirement: both begin with `CSI ? 2027 l`) | none | A new terminal |
| `engine`, A mark without a character before it is dropped: A code point that joins the character before it, and has none before it in its row, is dropped (missing: in part: column 1 is named. A mark in a later column of an empty row, after a movement of the cursor, is not) | none | A mark behind an empty cell |
| `engine`, The wrap waits for the next character: the next row, whose predecessor then ends softly (missing: no scenario of this requirement: they give the place of `x` and not the end of row 1) | none | A line goes on in the next row |
| `engine`, The wrap waits for the next character: The wrap is dropped [...] by setting margins (missing: no scenario) | none | Margins or rows come in between |
| `engine`, The wrap waits for the next character: The wrap is dropped [...] by `CSI ? 7 l` (missing: the scenario names it and does not show it: without wrapping, `x` is written into column 10 whether the wrap was dropped or not (line 817). `CSI ? 7 l`, `CSI ? 7 h` and `x` would tell) | none | Wrapping is turned off and on again |
| `engine`, The wrap waits for the next character: by each erasure, insertion and deletion (missing: in part: `CSI 1 K`, `CSI @` and `CSI P` are named. `CSI 1 J`, `CSI 2 J`, `CSI 2 K`, `CSI X`, `CSI L` and `CSI M` are not) | none | Something that drops the wrap comes in between + Margins or rows come in between |
| `engine`, The wrap waits for the next character: except an erasure from the cursor on (missing: no scenario of this requirement; the one of the requirement on erasing after a full row shows it) | none | An erasure from the cursor on comes in between |
| `engine`, The wrap waits for the next character: WHEN a program writes 10 letters at 10 columns, `CSI X` and `x` THEN the tenth letter is erased, the wrap stays pending, and `x` is in row 2 | `CSI X` erases the character in the last column and drops the wrap. (specs/engine/spec.md:1214) | Something that drops the wrap comes in between |
| `engine`, A wide character needs two cells of one row: The last cell stays empty (missing: in part: the cell of the scenario was empty before. A last cell that held a letter, as when a program draws over old text, is in no scenario; an engine that leaves the old letter there passes) | none | The last cell held a letter |
| `engine`, A wide character needs two cells of one row: the row ends softly (missing: no scenario: the first looks at the cells and not at the end of the row) | none | One column is left |
| `engine`, Erasing after a full row takes no letter: the cursor counts as after the last column for `CSI K` and `CSI J` (missing: in part: that `CSI J` still erases the rows below. The scenario has no text there, so an engine whose `CSI J` does nothing while a wrap is pending passes) | none | Text stands below the full row |
| `engine`, A row that lost its end no longer goes on: at which its last cell is erased or deleted (missing: in part: `deleted`; no scenario has a `CSI P` in the row) | none | The end of a wrapped row is deleted or pushed out |
| `engine`, A row that lost its end no longer goes on: WHEN a line of 15 letters stands in the rows 1 and 2 at 10 columns, and a program moves to row 2, erases it with `CSI 2 K` and writes other text there, or puts another row there with `CSI L` or `CSI M` THEN row 1 still ends softly, and the other text counts as the rest of its line: at another width the two are joined into one line | ends hard from the moment on at which the row that it goes on into is no longer its continuation (specs/engine/spec.md:1330) | The second row of a line is erased and written again + The second row of a line is written over + Another row comes after the first + The start of the line is in the history + A shell writes the first character of the row again |
| `engine`, A row that lost its end no longer goes on: WHEN the same line stands there, and a program sends `CSI @` in row 1 THEN the tenth letter is pushed out, and row 1 still goes on in row 2, so that the line has lost a letter in its middle | deleted or pushed out by an insertion (specs/engine/spec.md:1308) | The end of a wrapped row is deleted or pushed out |
| `engine`, Rows that leave the main screen at its top are kept: A row that moves out at the top of the main screen goes to the history, when a line feed, a wrap or `CSI n S` moves the whole screen or a region (missing: a wrap; the scenarios name lines that are written and `CSI 2 S`) | none | Each way to move the screen up by one row |
| `engine`, Rows that leave the main screen at its top are kept: WHEN a program sends `ESC D` or `ESC E` with the cursor in the last row of a full main screen THEN the rows move up by one, and the row that left at the top is gone and not in the history | goes to the history, when a line feed, `0B`, `0C`, `ESC D`, `ESC E`, a wrap or `CSI n S` moves (specs/engine/spec.md:1364) | Each way to move the screen up by one row |
| `engine`, A change of the rows keeps the end of the text in place: With fewer rows, empty rows below the text and the cursor go first, and then rows leave at the top into the history (missing: a change in which both happen, such as text in 35 of 40 rows and a change to 28; and the history while the terminal has fewer rows, since `The drawer opens and closes` looks only after the rows came back) | none | Empty rows go first and then rows of text |
| `engine`, A change of the rows keeps the end of the text in place: With more rows, rows come back from the end of the history when the last row holds text or the cursor (missing: a last row that holds only the cursor, and one that holds only text; the scenario has both in it) | none | The last row holds the cursor alone + The last row holds text and not the cursor |
| `engine`, A change of the rows keeps the end of the text in place: The same rule holds for the alternate screen (missing: empty rows below the text of an alternate screen, which go first, and a cursor of the alternate screen whose row left) | none | Space below the text of a full-screen program + The row of the cursor leaves the alternate screen |
| `engine`, A change of the columns wraps the lines again: The last row stays the last when it held text or the cursor (missing: a last row that held only the cursor, and one that held only text; the scenario has both in it) | none | The last row holds the cursor alone + The last row holds text and not the cursor |
| `engine`, A marked prompt is cleared before the lines are wrapped: the rows from the prompt on are emptied first, and stay as many rows as they were (missing: the number of rows: the prompt of the scenario takes one row, and its THEN says only that the rows from the prompt on are empty) | none | A prompt of more than one row |
| `engine`, The history has two limits: at most 4,194,304 bytes, with everything counted that is reserved for it (missing: what is counted: no scenario names looks, links or space that is reserved and not filled) | none | What the limit in bytes counts |
| `engine`, The history has two limits: the oldest lines go, as many as are needed (missing: the limit in bytes: a history that drops nearly all of its lines when it passes the bytes still holds the last lines without a gap) | none | The limit in bytes |
| `engine`, A line without an end is kept in parts: The next row of the same line begins a line of its own there, which counts as one of the 10,000 (missing: the counting: no scenario; the gigabyte of the second scenario meets the limit in bytes long before 10,000 parts) | none | The parts count as lines |
| `engine`, A row of the main screen and of the history keeps its number: The rows of the history have numbers, from the oldest on (missing: no scenario: none reads the numbers of several rows, so numbers with gaps pass) | none | The numbers have no gap |
| `engine`, A row of the main screen and of the history keeps its number: The rows of the main screen go on with the numbers after the last row of the history (missing: no scenario: none gives the number of the first row of the screen beside that of the last row of the history) | none | The numbers have no gap |
| `engine`, The history is read by rows: gives the rows that are kept in that range at the columns that the terminal has (missing: a read while the terminal has 80 columns: the scenario looks only after the columns are 200 again, so rows that always have 200 columns pass) | none | Lines that are longer than a row |
| `engine`, The history is read by rows: gives the number of rows (missing: no scenario) | none | Lines that are longer than a row |
| `engine`, A read gives the rows that changed since a number: Each row of the screen has the number of the last change of its content, a scroll that moved it included (missing: the scroll: `The number of the first row` scrolls 5 rows out and looks only at the number of the first row, not at which rows the caller gets) | none | Rows are scrolled inside margins |
| `engine`, A read gives the rows that changed since a number: together with the number for its next read, the size, which screen it is, the cursor, the modes, the numbering of the rows (missing: the size, which screen it is, and the modes) | none | What comes with the rows |
| `engine`, A picture that is being drawn is not shown: a read gives the screen, the cursor and the end of the history as they were when `CSI ? 2026 h` came (missing: the cursor; and the history when the program empties it with `CSI 3 J` or passes its limits during the hold, since the scenario only scrolls 5 rows out) | A row of the history that goes in between, by `CSI 3 J` or at a limit, is gone at once. (specs/engine/spec.md:1828) | The cursor and the modes change in the middle + The history is cleared in the middle |
| `engine`, The replies to queries are these: with 1 for a mode that is set, 2 for one that is not, and 0 for one that this spec does not name (missing: 2, a mode that this spec names and that is not set; the scenario of Codex names 0 and 1) | none | A mode is asked for that is not set |
| `engine`, The replies to queries are these: WHEN a program sets bold and red and sends `DCS $ q m ST` THEN the reply is `DCS 1 $ r 1;31 ST`, without the `m` at the end that a program needs to tell which setting it got | A reply to `DCS $ q` gives the setting as the control sequence that makes it in a new terminal, without its `CSI`. (specs/engine/spec.md:1911) | Settings are asked for |
| `engine`, No reply holds text from the output: No byte of a query, of a title, of a link, of a directory, of a report or of the screen is part of one (missing: a link, a directory and a report: the GIVEN has a title and a clipboard only) | none | Each query while there is text to hand out + Queries that would hand something out |
| `engine`, No reply holds text from the output: apart from the number of a mode, which is written anew as a number (missing: no scenario, such as `CSI ? 0001007 $ p` that is answered with `1007`) | none | The number of a mode is written anew |
| `engine`, Replies wait for the caller in order and within a limit: Replies are given in the order of their queries (missing: no scenario of this requirement: its queries are all the same; `What Codex asks at its start` of another requirement shows it) | none | Other queries came before the flood |
| `engine`, Replies wait for the caller in order and within a limit: those that wait are kept (missing: no scenario: all replies are the same, so an engine that drops the oldest ones for the newest passes) | none | Other queries came before the flood |
| `engine`, The title: `OSC 0 ; text ST` and `OSC 2 ; text ST` set the title that the caller reads (missing: `OSC 2` that sets a title: this requirement names it only with the byte `FF`, where it sets none) | none | Both sequences |
| `engine`, The working directory: The engine compares and looks up neither (missing: no scenario, such as a host that is not this computer or a path that does not exist) | none | A folder of another computer |
| `engine`, The modes that input depends on are told: It encodes no key and no movement of the mouse (missing: no scenario) | none | Modes are set and nothing is encoded |
| `engine`, The modes that input depends on are told: WHEN a program sends `CSI ? 1003 h` and then `CSI ? 1000 l` or `CSI ? 1002 l` THEN the mouse still reports all motion | any of them with `l` ends the one in force (specs/engine/spec.md:2073) | A program takes back another kind than it set |
| `engine`, The keyboard flags of a program are kept in a stack: A ninth entry drops the oldest (missing: which entry goes: an engine that refuses the ninth entry also has the flags 0 after 8 entries were taken off; no scenario reads the flags 9 after the ninth) | none | The oldest entry goes |
| `engine`, A command that ended leaves its input modes behind: At the first `OSC 133 ; D` or `OSC 133 ; A` after an `OSC 133 ; C` (missing: `the first`: no scenario sends a `D`, a change of a mode by the shell, and then an `A`, at which the modes stay as the shell set them) | none | The shell sets a mode after the end of a command |
| `engine`, A command that ended leaves its input modes behind: the modes of the mouse and of focus … become what they were at that `C` (missing: the SGR form of the mouse reports; the scenario names the mouse at all motion only) | none | An agent in the drawer is killed |
| `engine`, A command that ended leaves its input modes behind: WHEN an agent in the drawer that uses the alternate screen, has the flags 15 there and hid the cursor is killed, and the shell marks its next prompt THEN the alternate screen stays in use with the flags 15 and without a cursor, and the shell gets each key in a form that it does not read | An alternate screen that was entered since then is left as by the `l` of the sequence that entered it, and a held picture ends. (specs/engine/spec.md:2140) | A full-screen command is killed in a picture |
| `engine`, The end of the program puts the input modes back: The text, the history, the screen in use and the cursor stay (missing: the history, the screen in use and the cursor; the scenario looks at the text `bye` only) | none | An agent ends without taking its modes back + A full-screen program ends without leaving its screen |
| `engine`, The end of the program puts the input modes back: WHEN a program sends `CSI ? 2026 h`, writes its last lines, such as an error, and ends without `CSI ? 2026 l`, and the caller says that the program ended THEN the hold goes on, and each read gives the screen without those last lines | The alternate screen is left as by the `l` of the sequence that entered it, and a held picture ends. The text (specs/engine/spec.md:2173) | A program ends in the middle of a picture |
| `engine`, The status that a program reports is kept as records: puts a record in the place of the one with the same `id`, or of the main record without an `id` (missing: a second report with the same `id`; the scenarios replace the main record only) | none | A record with an id is reported twice |
| `engine`, The status that a program reports is kept as records: A record has a state (`idle`, `working`, `done`, `blocked` or `error`), and `kind`, `progress`, `app`, `title` and `msg` where they were given (missing: the states `idle`, `done` and `error`, and `progress` and `title`) | none | Each state with its further values |
| `engine`, A record without an app has that of the record above it: a record without an `app` has that of the nearest record above it (missing: `nearest`: no scenario has a record `task` with an app of its own between the main record and `task/1`) | none | The nearest record has an app of its own |
| `engine`, The caller gets every status record: The engine counts the reports that it takes (missing: a report that is dropped, which adds nothing to the count: no scenario) | none | A report is dropped |
| `engine`, The status of a program ends with it: at `OSC 133 ; A`, the records that are `idle`, `working` or `blocked` go, and `done` and `error` stay (missing: at the mark: `idle` and `blocked`, and that `done` and `error` stay; an engine that takes every record away at each prompt passes) | none | Records in every state at the next prompt |
| `engine`, The whole state can be written down and read back: bytes that begin with the version of their form (missing: no scenario looks at where the version stands) | none | The version comes first |
| `engine`, The whole state can be written down and read back: both screens, the history, the modes, the stacks, the records, the sequence number, a hold, what waits for the caller, and a sequence or a character that had only partly arrived (missing: the modes, the stacks and a hold: the THEN names the screen, the history, the numbers, the replies and the reports, and no scenario says that a cut lies in a held picture) | none | In the middle of everything |
| `engine`, A state that cannot be read is refused: Bytes with a later form, bytes that are cut off and bytes that break a rule of this spec give `state-not-read` and no engine (missing: bytes that break a rule: `A damaged state` also takes an engine whose conditions hold, so an engine that repairs such bytes in silence passes) | none | A state that breaks a rule |
| `engine`, A state that cannot be read is refused: WHEN an engine reads a sound state and the system gives it no memory THEN it gives `state-not-read`, as for a damaged state | that lack memory give `no-memory` (specs/engine/spec.md:2483) | A state is read back without memory |
| `engine`, A want of memory ends nothing: what needed the memory is dropped: the line, the look, the string, the held picture, or the further code points of a character (missing: each of the five by its name: the second scenario looks only at the first code point of each cell and at the caller being told, so an engine that drops more than what needed the memory passes) | none | What needed the memory is dropped and no more |
| `engine`, A want of memory ends nothing: WHEN a caller reads the screen or the history, or asks for the written state, and the system gives no memory for the answer THEN the process of the engine ends, and with it each program whose terminal it holds | A read of the screen, of the history or of the records, the writing of the state and the reading of a state that lack memory give `no-memory` (specs/engine/spec.md:2483) | A read lacks memory + A state is read back without memory + Each request of these calls fails in turn |
| `engine`, No change of the size loses text: WHEN a full-screen program is on the alternate screen, the terminal gets fewer columns, and the program leaves the alternate screen THEN the lines of the main screen are cut at the new width, and the rest of their text is gone | A change of the size while the alternate screen is in use changes the main screen and its history as it does while the main screen is in use (specs/engine/spec.md:1462) | The columns change under a full-screen program + The drawer opens and closes under a full-screen program + Orders with the alternate screen |
| `engine`, Recorded programs give the screen of the reference: the code points, the width and the look of each cell, the cursor, the screen in use and the modes that both have (missing: the screen in use; the scenarios name cells, the cursor and modes) | none | The recorded programs |
| `engine`, Recorded programs give the screen of the reference: each one that occurs is reported with the place in the recording (missing: the place: the report of the scenario names two counts only) | none | The recorded programs |
| `engine`, The history takes no more memory than that of the reference: that of the reference after it compressed all it can (missing: the compression: the scenario does not say that the reference compressed before it is measured, so a comparison with an uncompressed one passes) | none | Each recording on the main screen |
| `engine`, The speed is measured against the reference: On the same computer and in the same run (missing: no scenario says that both passes are of one computer and one run) | none | Color and redraws + Plain text |
| `engine`, The speed is measured against the reference: No other statement on its speed is made (missing: no scenario) | none | What the repository says of the speed |
| `engine`, Controls inside a control sequence are carried out at once: The scenario of a line feed inside CSI 2 C names `at once` and does not show it | none | A carriage return inside a cursor movement |
| `engine`, The wrap waits for the next character: The scenario that names CSI ? 7 l does not show that the wrap was dropped | none | Wrapping is turned off and on again |
| `engine`, The alternate screen begins empty and saves nothing: Where the cursor is after CSI ? 47 l and CSI ? 1047 l | At every other switch, the one by `CSI ? 1049 h` among them, the cursor stays in its row and its column. (specs/engine/spec.md:959) | The place of the cursor with the older sequences |
| `engine`, A faulty status report changes nothing: Ruling 16: a report with a sign outside the allowed set in `id`, `msg` or `title` is dropped whole | A report with a sign outside `A-Za-z0-9_.,+/=-` in the value of its `id`, `msg` or `title` is dropped whole (specs/engine/spec.md:2302) | A sign that is not allowed in an id, a message or a title |
| `engine`, Every other call without memory gives an error: The engine now answers no-memory to a read, to the writing of the state and to the reading of one, and the spec `holder` takes that name only at a start and at a change of the size | When an engine answers `no-memory` to a read of its screen or of its history, the viewer that asked gets that result for its request, stays attached, and may ask again. (`holder`, requirement `A want of memory in an engine ends no program`) | A read gets no memory; The state cannot be written for a handover; The new version cannot read one state back |
| `holder`, One holder runs for a user on a computer: leaves the socket, the records and the terminals of the running one as they are (missing: the records and the terminals: the scenario looks at the attached viewer and at a new viewer alone) | none | A second holder is started |
| `holder`, One holder runs for a user on a computer: WHEN no holder runs, and two holders of the same user are started at the same moment (the system at the login, and the app that finds none) THEN each finds no running holder, both go on, and the later one takes the path of the socket from the earlier, which keeps terminals that no viewer reaches | Of two that are started at the same moment, one runs on and the other ends so. (specs/holder/spec.md:11) | Two holders are started at the same moment |
| `holder`, The socket file of an ended holder stops nothing: takes the path of a socket file that an ended holder left (missing: the socket file for acts on trust: the scenario attaches a viewer alone) | none | The holder before was killed and its socket file is left |
| `holder`, The holder outlives the app: The holder is started by the system for the login session of the user, and not as a child of the app (missing: no scenario: a holder that the app started itself and that detached from it passes) | none | The system has the holder as a job of its own |
| `holder`, The holder runs from the login on: the holder starts at each login of the user (missing: a login after a logout without a restart of the computer) | none | The user logs in and does not open the app |
| `holder`, An app without a holder has one started: has the system start one (missing: that the system starts it: a holder that the app starts itself passes) | none | The app is opened for the first time |
| `holder`, A holder that failed is started again: by the system without the app (missing: without the app: the scenario does not say that no app runs, so a holder that an open app has started again passes) | none | The holder is killed |
| `holder`, A holder that failed is started again: WHEN the holder is ended with SIGKILL while an agent runs that does not end when its terminal goes away THEN that agent runs on without a terminal and without a tab, and a `start` of its tab in the next holder runs a second agent beside it in the same folder | When it still runs as the next holder starts, that holder ends it with SIGKILL before it takes a viewer, so that the agent of a tab does not run twice. (specs/holder/spec.md:100) | An agent ignores the hang-up |
| `holder`, The holder ends its programs when the system ends it: the holder writes its records (missing: no scenario of this requirement: both look at the programs, the status and the time) | none | A change was not written yet |
| `holder`, An end that the system causes is told from one that the person causes: The end of a program after the holder was told to end changes no record (missing: the end of a drawer shell, an end with another status than 0, and every record other than the session: the scenario names the session of an agent that ends with 0) | none | Programs end in different ways after the signal |
| `holder`, The Mac stays awake while another device is attached: WHEN no device is attached, and the Mac is not used for the time after which it sleeps THEN it goes to sleep while its agents work, and a device that then wants to attach reaches no holder | The Mac then does not go to sleep for want of use while it runs on its power adapter. (specs/holder/spec.md:203) | Nobody uses the Mac on its power adapter |
| `holder`, The Mac stays awake while another device is attached: WHEN the other device loses its network or its power without closing the connection, and nothing waits to be sent to it THEN its viewer stays attached and `caffeinate` runs on without an end | A viewer is gone also when its channel counts as cut by the spec `remote`. (specs/holder/spec.md:165) | The last device vanishes |
| `holder`, One wait does not hold up the others: The holder goes on serving each terminal and each viewer (missing: the viewer whose own request waits: the scenario looks at the first viewer alone, so a holder that serves nothing else to the second one passes) | none | Something that the holder asks does not answer |
| `holder`, A fault in one engine keeps its program: gives the terminal a new one with an empty screen (missing: that the screen is empty: the scenario looks at output that is printed afterwards) | none | The engine of one of two terminals fails |
| `holder`, The holder writes what happened to a log: to a log in the log folder of the user (missing: no scenario names the place of the log) | none | Each kind of event happens |
| `holder`, The log is read by its user alone: Only the user of the holder may read the log (missing: root, which the scenario takes out and the sentence does not) | Only the user of the holder may read the log, and root, to whom the system refuses no file. (specs/holder/spec.md:270) | Another user opens the log |
| `holder`, The log holds nothing that was typed or shown: An entry of the log holds no output, no input, no title, no command, no folder and no environment of a program (missing: the entry of a request that failed, such as one with `folder-missing` or `command-missing`: in the scenario the terminal is started, used and closed without a failure) | none | A start with a secret in it fails |
| `holder`, A message that nobody reads does not end the holder: end neither the holder nor a program (missing: a program: both scenarios look at the holder alone) | none | The readers of the standard streams are gone |
| `holder`, A path that is too long for a socket is named: ends with a status other than 0 (missing: no scenario: the THEN names the entry of the log and that no file is made at a shortened path) | none | The home folder has a long path |
| `holder`, Acts on trust come over a socket of their own: The carrier of the spec `remote` leads to the viewer protocol (missing: no scenario: another device sends an act over the viewer protocol, and none tries to reach the second socket through the carrier) | none | Another device begins with what the second socket takes |
| `holder`, Acts on trust come over a socket of their own: WHEN the app hands over an act that takes a device off the list, gets `accepted`, and the holder is ended with SIGKILL or the computer loses its power right afterwards THEN the next holder trusts that device again | The holder answers an act with `accepted` after its change is on disk, so that it holds also after a loss of power. (specs/holder/spec.md:382) | The holder is killed after it accepted an act |
| `holder`, A faulty act closes its connection: An act, and the request for its number, has the form and the largest size of a message of the viewer protocol (missing: the request for a number: the scenario sends a length and an act that is cut off) | none | An act is too long or cut off |
| `holder`, The first messages agree on a version: The first message of a viewer names ... the version of its program, and what it is there for: to attach, to hand the holder over to a new version, or to report the session of an agent (missing: to hand the holder over, to report a session, and the version of the program) | none | Each purpose is named |
| `holder`, The first messages agree on a version: The holder answers with the highest version that both speak, its own version and its number (missing: its own version and its number: the THEN names the version of the protocol alone) | none | Both speak a common version |
| `holder`, The first messages agree on a version: WHEN an app whose protocol versions have none in common with those of the running holder sends a first message with `take-over` THEN it gets `version-not-common` and is closed, and the new version can run only after the old holder and its programs were ended | Such a connection needs no common version and never gets `version-not-common`. (specs/holder/spec.md:474) | A handover is asked for without a common version |
| `holder`, A connection that does not name hanji is closed: one from which no first message came within 10 seconds (missing: a connection that sent a part of a first message: the scenario names one that sends nothing, so a time that begins anew with each byte passes) | none | No first message comes |
| `holder`, A message is a length, a kind and a body: A message is 4 bytes with the length of what follows, lowest byte first, then 1 byte with its kind, then its body (missing: no scenario: both send messages without naming a byte of them, so another order of the bytes on both sides passes) | none | The bytes of a message are read |
| `holder`, A message is a length, a kind and a body: The length counts the kind and the body, and is 1 to 1,048,576 (missing: no scenario: neither a message with the length 1 nor one with the length 1,048,576 is sent) | none | The length is at one of its ends |
| `holder`, A viewer sends these messages: A viewer sends these messages (missing: `session` and `start report`: the scenario goes from the requests on the tabs to `colours`) | none | A program reports |
| `holder`, A viewer sends these messages: It starts the agent of a tab whose agent ended or was not started, and a drawer shell that ended (missing: no scenario tells the three apart: one `start` of any of them passes) | none | Each terminal without a program is started |
| `holder`, A viewer sends these messages: The room for a terminal is its columns, its rows, and the width and the height of a cell in pixels (missing: the width and the height of a cell: no THEN looks at what the holder does with them) | none | A program asks for the size of its cells |
| `holder`, A viewer sends these messages: Input is `typed` when it comes from a key, a press of the mouse or a paste, and a `report` when it tells of a motion of the mouse, a release or the focus (missing: no scenario) | none | The app says where input comes from |
| `holder`, A connection takes the messages of its purpose alone: after `attach` neither (missing: `start report`: the scenario sends a `session`) | none | A message of the other purpose is sent |
| `holder`, The holder sends these messages: The holder sends these messages (missing: `first answer`, `tabs`, `history`, `answer`, `input refused`, `size refused`, `records` and `closing`: the scenarios of this requirement name `screen`, `terminal`, `bell` and `clipboard`) | none | A viewer gets each of the other messages |
| `holder`, The holder sends these messages: The state of a terminal is `not-started`, `starting`, `running`, or `ended` with a status or a signal (missing: `not-started`, `starting` and `ended`) | none | A terminal goes through its states |
| `holder`, A start holds up no other request: is answered when the program runs or its start failed (missing: a start that failed: the program runs in the scenario) | none | A request follows a start that fails late |
| `holder`, An opening is answered with its tab: while another viewer's opening goes on, both get the answer of that opening (missing: an opening that succeeds: both openings fail in the scenario, so a holder that opens two tabs for two such requests at the same time passes) | none | Two viewers ask for the first tab at the same time |
| `holder`, A tab keeps its number: A tab has a number that no other tab of this computer had before it (missing: a holder that begins without tabs because its records were damaged and set aside: numbers that begin at 1 again pass the scenario, whose records are whole) | none | The holder begins without its records |
| `holder`, The holder knows which tab a person looks at: A viewer sends `looking` when it attached and when the tab that it shows, or whether its window is in front, changes (missing: no scenario: each has the viewer send `looking` in its WHEN, so an app that does not send it at one of these times passes) | none | The app tells what is looked at |
| `holder`, The holder knows which tab a person looks at: The holder measures the time of the spec `tabs` from the last `looking` of each viewer (missing: of each viewer: every scenario has one viewer, so a `looking` of a second viewer that puts the time of the first back passes) | none | Another viewer goes from tab to tab |
| `holder`, What a viewer asks goes before what a program prints: In each round the holder takes the messages of the viewers before the output of the terminals (missing: the order within a round: a holder that takes the output first and then the messages passes both scenarios) | none | A message and output wait at the same time |
| `holder`, What a viewer asks goes before what a program prints: reads 64 KiB at most from one viewer and 64 KiB at most from one terminal (missing: the amount: another bound, such as 1 MiB, passes both scenarios) | none | Much waits on each side |
| `holder`, Answers and changes are sent before screens: sends answers and changes before screens (missing: a change that another viewer or a program made: the scenario names an answer) | none | An answer waits behind a large screen |
| `holder`, A large screen or history goes in parts: one row that is larger goes alone (missing: a row of the history: the scenario names a row of a screen) | none | One row is larger than a part |
| `holder`, What waits for a viewer is bounded: whatever the viewer does (missing: a viewer that sends many requests to read history and takes no answer: the scenario names screens alone) | none | A viewer reads nothing |
| `holder`, What waits for a viewer is bounded: WHEN 2 MiB wait for a viewer and a tab is opened or a terminal ends THEN the holder drops the change, and the viewer, which reads on later, shows the list without it for as long as it is attached | What does not fit is made once there is room, from the state of that moment, so that no change and no answer is dropped. (specs/holder/spec.md:1012) | The tabs change while nothing more fits |
| `holder`, A viewer has 128 requests without an answer at most: A viewer with more than 128 requests without an answer (missing: that 128 are allowed: a lower limit passes the scenario, which sends 129) | none | A viewer asks for as much as it may |
| `holder`, A viewer that takes nothing for 60 seconds is closed: the holder closes it with `viewer-silent` (missing: the name `viewer-silent`: the THEN says that the viewer was closed and its place is free) | none | A viewer hangs |
| `holder`, Sixteen viewers attach at once: gets `too-many-viewers` and is closed (missing: that it is closed: the THEN names the refusal and the 16 that stay) | none | A seventeenth viewer connects |
| `holder`, Sixteen viewers attach at once: WHEN 16 viewers are attached, and an updated app connects with `take-over` THEN it gets `too-many-viewers`, and the new version does not take over | A connection with `take-over` counts as no attached viewer and never gets `too-many-viewers`. (specs/holder/spec.md:1063) | A handover is asked for beside sixteen viewers |
| `holder`, A viewer shows the terminals that it named last: The message `show` names the terminals that a viewer shows from then on (missing: in part: "from then on". The THEN names the present screen of B alone, so a holder that sends that one screen and no later change of B passes) | none | The user changes the tab |
| `holder`, A viewer shows eight terminals at most: A `show` holds 8 terminals at most (missing: in part: that 8 are taken. The scenario sends 9 alone, so a holder that refuses from 5 on passes. A scenario of another requirement (line 768) has a viewer that shows 8) | none | A viewer asks for nine |
| `holder`, The end of a viewer touches no program: each program ... gets no signal ... because of it (missing: in part: the scenario has one viewer. No scenario has another viewer that stays. For that case line 1182 and the scenario at line 1220 give the terminal the size of the viewer that stays, which the program is told by a signal of a changed size, so the two requirements ask for opposite things) | The signal of a changed size is the one exception: a program gets it when another viewer decides the size from then on, as the requirement on the size says. (specs/holder/spec.md:1138) | Another viewer stays |
| `holder`, A viewer that attaches gets the present state: After the first answer a viewer gets the list of the tabs (missing: no scenario) | none | A viewer attaches and asks for nothing yet |
| `holder`, A viewer that attaches gets the present state: and one `terminal` message for each terminal (missing: no scenario) | none | A viewer attaches and asks for nothing yet |
| `holder`, A viewer that comes back gets what changed: With the number of another holder or of an earlier engine of the terminal, or without a sequence number, it gets the whole screen (missing: in part: without a sequence number) | none | The viewer names no sequence number |
| `holder`, A viewer that comes back gets what changed: WHEN the connection of a viewer breaks, the program moves the cursor and changes a mode that the viewer needs to write input, no row changes, and the viewer attaches again and shows the terminal since its last sequence number THEN the holder sends no screen, since no row changed, and the viewer keeps the old cursor and the old modes | with the present cursor, modes and size, also when no row changed. (specs/holder/spec.md:1170) | No row changed in the meantime |
| `holder`, A screen says which rows of the terminal it shows: as the engine gave them with the read that the message was made from (missing: no scenario: in each of the three the program is quiet when the screen is made, so a holder that reads the rows first and the numbers later passes) | none | The program prints while screens are made |
| `holder`, A viewer reads the history by rows: a count of 1 to 1,000 rows (missing: in part: that the ends 1 and 1,000 are taken. The scenarios ask for 100, 0 and 1,001. A scenario of another requirement (line 752) reads 1,000) | none | The count is at an end of the range |
| `holder`, A viewer reads the history by rows: the answer is `history-changed` with the present one (missing: in part: the present numbering in the answer. The THEN names `history-changed` and no row alone) | none | The columns changed |
| `holder`, A drawer shell is the login shell of the user: A terminal without a command runs the shell that the user database names for the user (missing: in part: that the user database names it. No scenario has a `SHELL` in the environment of the holder that differs from the database, or a shell other than `/bin/zsh`, so a holder that reads `SHELL` or always runs zsh passes) | none | The environment of the holder names another shell |
| `holder`, A command finds the programs that the user finds: The holder looks the program up in the `PATH` that the interactive login shell of the user has after its startup files (missing: in part: a startup file that is read at a login alone, such as `.zprofile`. The scenarios name `.zshrc` and "a startup file", so a lookup in an interactive shell that is no login shell passes) | none | A startup file for a login alone adds the folder |
| `holder`, The environment of a program is made by the holder: `HOME`, `USER`, `LOGNAME`, `SHELL`: From the user database (missing: in part: no scenario has a holder whose own environment holds other values for them than the user database, so a holder that passes its own on passes) | none | The holder was given other values for the user |
| `holder`, The environment of a program is made by the holder: `LC_CTYPE`: `UTF-8`, when none of `LC_ALL`, `LC_CTYPE` and `LANG` is there (missing: in part: `LC_ALL` and `LC_CTYPE`. The scenarios name `LANG` and an environment with no language) | none | The system gives a language |
| `holder`, A program is not started in another folder than the one asked for: When it does not exist, is no folder, may not be entered or is another kind of path, the start fails with `folder-missing`, and no program runs (missing: in part: a path that begins with `~/` and leaves the home folder, such as `~/../other`; and a terminal without a command, since the scenario starts `claude` alone and a drawer shell that begins in the home folder instead passes) | none | The folder cannot be used |
| `holder`, A start that fails leaves nothing behind: the state of the terminal is what it was before (missing: no scenario: the state `ended` stands in the GIVEN of the second scenario, and no THEN names a state after a failed start, for `ended` or for `not-started`) | none | The start of an ended and of a new agent fails |
| `holder`, Two starts of one terminal run one program: A `start` for a terminal in the state `starting` gets the answer of the start that goes on (missing: in part: a start that fails. The scenario has one that is accepted, so a holder that answers the second `start` with `accepted` at once passes) | none | The start that both wait for fails |
| `holder`, A program gets nothing of the holder but its terminal: A program starts with three open descriptors, each of them its terminal (missing: in part: that each is its terminal. The THEN names the numbers 0, 1 and 2 alone, so a program whose standard error is `/dev/null` passes) | none | A program looks at what it has |
| `holder`, Input reaches the program complete and in order: reach the program in the order in which the holder got them, without a gap (missing: in part: the order between two viewers, and between a viewer and the replies of the engine, since the scenarios look at the order within one viewer; and a program that reads with line editing, since the scenarios of the paste and of the replies say "without line editing", while the terminal of the system takes a line of limited length there) | While a terminal edits its line, the system gives a program a line of limited length: one that is longer, such as a line of 5,001 bytes on macOS, the system drops, and the holder does not learn of it. (specs/holder/spec.md:1512) | Two viewers and the engine take turns |
| `holder`, Input that a program does not read is bounded: WHEN a viewer sends a text in several messages or keys one after the other, one of them is refused with `input-full`, the program then reads a part of what waits, and the next message fits THEN the holder takes the next message, and the program gets the text with a piece missing in the middle, such as a command without its second half and then the line end | A message that names fewer than the holder gave that viewer for that terminal is refused with `input-full` as well. (`holder`, requirement `Input that was on its way at a refusal is refused too`; `window`, requirement `Nothing is sent after a gap`) | An Enter is on its way when the text before it is refused; The viewer knows of the refusal |
| `holder`, Input for a terminal without a running program is refused: An input message for a terminal without a running program is refused (missing: in part: the states `not-started` and `starting`. The scenario names `ended` alone, so a holder that drops or keeps the keys that are typed while a terminal starts passes) | none | The program does not run yet |
| `holder`, A terminal has the size of the viewer that typed last: before the input that made it decide reaches the program (missing: no scenario: "The second viewer types" names the size, one signal and a screen, and not that the size comes before the key) | none | The size comes before the key |
| `holder`, A terminal has the size of the viewer that typed last: A `report`, which the app sends for the mouse and for the focus, does not change who decides (missing: in part: the focus. The scenario is of the mouse) | none | The second viewer only moves the mouse |
| `holder`, A size that a terminal cannot take changes nothing: and its program gets no signal (missing: no scenario: the THENs name the answer, the size and the screen) | none | The room is outside the limits |
| `holder`, A size that a terminal cannot take changes nothing: so is the change to the room of a viewer for which the engine answers `no-memory` (missing: in part: a change that comes because another viewer types or because the viewer that decided leaves. The scenario has a `size` of the viewer that decides) | none | The engine has no memory for the viewer that stays |
| `holder`, A program gets the colours that a viewer sent last: WHEN a new version of the holder took over and no viewer has attached to it yet, or a program asks before any viewer sent `colours` THEN a program that asks for the background gets a colour that is built into the holder, or no reply | Before a viewer sent any, the program gets no reply, as the spec `engine` says. (specs/holder/spec.md:1682) | A new version took over |
| `holder`, The end of a program is told with its last output: for 200 ms at most after the end (missing: in part: the scenario of the background program allows 1 second, so a holder that takes output for 900 ms passes) | none | A background program keeps the terminal open |
| `holder`, An ended terminal keeps its screen: gives back its pseudo-terminal (missing: no scenario of this requirement; the scenario at line 1293 of another requirement names it for a shell with a background program) | none | A viewer looks at an ended terminal |
| `holder`, A terminal that is started again begins empty: runs in the same folder what the spec `tabs` names (missing: in part: what is run. The THEN says "a program runs in the same folder", so a holder that runs any other command there passes) | none | It is started again |
| `holder`, Closing a terminal ends its program: and then SIGCONT (missing: no scenario: in "The program is stopped" the stopped program is neither the program that the holder started nor in the foreground, and the 6 seconds allow for SIGKILL, so a holder that never sends SIGCONT passes. No scenario stops the program that the holder started itself) | none | The program that the holder started is stopped |
| `holder`, Closing a terminal ends its program: SIGKILL to the same two when the program has not ended 5 seconds later (missing: in part: that it does not come earlier than 5 seconds, since each THEN names 6 seconds as the latest; and SIGKILL to the group in the foreground, since no scenario has two groups that both ignore the hang-up) | none | Both groups ignore the hang-up |
| `holder`, The holder raises its limit of open files: so that 128 terminals and 88 connections fit (missing: in part: the 88 connections. The scenario has 16 viewers, and neither the 64 connections that are not attached nor the 8 of the socket for acts) | none | The holder is started with a low limit |
| `holder`, A want of descriptors refuses one thing and ends nothing: a connection waits (missing: no scenario: the THEN has the holder take "the next viewer", and not the one that connected while no descriptor was left, so a holder that closes that one passes) | none | The limit cannot be raised |
| `holder`, A new version takes over while the programs run: gets no signal and no byte because of the handover (missing: no scenario: no THEN names a signal, or a byte that the program did not expect, so a holder that sends each program a signal of a changed size passes) | none | A quiet program in a handover |
| `holder`, A new version takes over while the programs run: The new version has each terminal with its screen, its history, its modes, its size, its sequence numbers, the input that waits, and a sequence of bytes that had only partly arrived (missing: in part: its modes and its sequence numbers) | none | A quiet program in a handover |
| `holder`, A new version takes over while the programs run: WHEN a new version takes over while an agent has reported `working` or `blocked` and has set a title THEN the new version has the terminal without its status records and without its title, until the agent reports again | and everything else that the old one held of a terminal and of a tab in memory, such as the title, the status records and the secret of an agent. (specs/holder/spec.md:1899) | An agent waits for the person during a handover |
| `holder`, A new version takes over while the programs run: WHEN an agent that was started before the handover reports its session after it THEN it gets `session-refused`, because the new version does not have the secret that the old one drew | and everything else that the old one held of a terminal and of a tab in memory, such as the title, the status records and the secret of an agent. (specs/holder/spec.md:1899) | An agent reports its session after a handover |
| `holder`, A new version is tried before it takes over: in a process of its own that touches no terminal (missing: in part: that the trial touches no terminal. No THEN says that a program got no signal and lost no output because of a trial) | none | A trial that fails touches nothing |
| `holder`, A new version is tried before it takes over: the old version goes on with each program, each screen and each viewer (missing: in part: each viewer. The THENs say "the old version goes on", so a holder that closes every viewer before the trial passes) | none | A trial that fails touches nothing |
| `holder`, The system starts no version that was not tried: Until a new version succeeded in its trial, the version that the system starts is the old one (missing: in part: a new version that lies ready and was not tried yet, or whose trial goes on, when the holder is killed. The scenario has a trial that failed) | none | The holder is killed before the trial has ended |
| `holder`, The system starts no version that was not tried: WHEN a new version succeeded in its trial and could then not be started, the old version goes on, and is killed later THEN the system starts the new version, which cannot be started, again and again, and there is no holder | The version that the system starts is then the old one again. (specs/holder/spec.md:2014) | The old version is killed after it got the place back |
| `holder`, A new version that cannot be started gives the place back: WHEN the new version is started in the process of the old one after a trial that succeeded, and ends by a signal before it serves THEN the holder is gone, and every program ends with it | When the new version was started in the place of the old one and ends before it takes viewers, each program loses its terminal and gets a hang-up, and nothing brings it back. (specs/holder/spec.md:1998) | The new version ends after its start |
| `holder`, A handover has a longest time: tries no handover until a viewer asks again (missing: no scenario) | none | Nobody asks again |
| `holder`, A handover has a longest time: The size of the state has no limit of its own (missing: no scenario: none has a large state that is written in time, so a holder that refuses a state above some size passes) | none | The state is large |
| `holder`, A screen that is lost in a handover does not take its program: that terminal begins with an empty screen and an empty history (missing: no scenario: the THEN names the programs, the two other screens and the signal, so a terminal that shows a damaged part of its screen passes) | none | The state of one terminal is damaged |
| `holder`, A screen that is lost in a handover does not take its program: The other terminals keep theirs (missing: in part: their history. The THEN names two screens) | none | The state of one terminal is damaged |
| `holder`, A screen that is lost in a handover does not take its program: WHEN the part of the state that the new version cannot read after it took over belongs to no single terminal, such as the list of the tabs or the table of the programs THEN the new version ends, and every program ends with it | So it is also when the new version cannot read a part of the state that belongs to no single terminal: it then ends with a status other than 0. (specs/holder/spec.md:1998) | A part of the state that all terminals share is damaged |
| `holder`, No key is lost or doubled in a handover: it closes each viewer with `handed-over` (missing: in part: the reason `handed-over`, and more than one viewer. The scenario has one viewer and names the count alone) | none | Two viewers are attached at the handover |
| `holder`, A change without a request is on disk within a second: A recorded change without a request, such as a title or a reported session, is on disk 1 second later at most (missing: in part: a reported session. The scenario names a title) | none | The holder is killed after a session |
| `holder`, Records that cannot be saved are told: the request is answered (missing: in part: the THEN says that "the tab works from the start" and names neither the answer nor that it comes after 1 second when a write does not return) | none | A write does not return |
| `holder`, Records that cannot be read are kept aside: tells `records` with `set-aside` and that name to each viewer that attaches until the holder ends (missing: in part: a second viewer, or one that attaches later. The scenario has one viewer) | none | A second viewer attaches later |
| `holder`, A restart of the computer leaves the tabs and not the programs: the next holder has each tab as the spec `tabs` records it (missing: in part: the THEN counts three tabs and names neither their order nor their names; the second scenario names the folder and the program of one) | none | The holder ended with programs at work |
| `holder`, What a terminal showed is not kept on disk: also not after a handover that failed at any point (missing: in part: a handover that failed while the state was written, that ran out of time, whose new version could not be started, or in which the holder was killed. The scenario has one that succeeds and one that fails in its trial, and kills the holder after them) | none | A handover is broken off at another point |
| `holder`, The app brings the newer holder: Raised by the sorting: the app asks again by itself after `busy`, and the notice for a handover after which the old version goes on is shown whatever the reason. | The notice for a handover after which the old version goes on is shown whatever the reason other than `busy`. (`window`, the table of the notices of the holder) | none: a row of a table, shown by the scenario of `holder` on a handover that gets `busy` |
| `holder`, A change of the tabs is on disk before its answer: The design names no check for "The holder is killed after an answer" with a loss of power, and for "Another user opens the log". | The check table of the design part of `holder` names both checks. | none: a row of the design |
| `lisp`, The text of a configuration is written as Scheme writes it: holds forms in the notation of R7RS Scheme: lists, a pair with a dot, symbols, strings with the escapes, integers, decimals, `#t`, `#f`, `#true`, `#false`, the marks and comments | none | Each other notation that is read |
| `lisp`, The text of a configuration is written as Scheme writes it: Other notation is an error that names the characters found | none | Notation of Scheme that is left out |
| `lisp`, A symbol that starts with a colon stands for itself: no form binds it | none | Another form binds a property name |
| `lisp`, Only `#f` is false: In `if`, `cond`, `when`, `unless`, `and`, `or` and `not`, the value `#f` is false | none | `#f` in each form |
| `lisp`, Only `#f` is false: In these forms every other value is true | none | Such a value in the other forms |
| `lisp`, The core forms do what R7RS says: WHEN a part holds `(row (when shown (agent-list)))` and `shown` is `#f` THEN `when` without a branch that runs gives a value of its own that is not `#f`, and the building ends with an error of the kind `type`, because a child is a node, a list or `#f` (line 1168). The same holds for `if` without an else, `unless`, and `cond` and `case` without a clause that fits | A form whose result R7RS leaves open, such as `if` without an alternative (specs/lisp/spec.md:89) | A form whose result R7RS leaves open |
| `lisp`, A function and a value share one namespace: A name in the place of a function means what it means in the place of an argument | none | A name that holds a function is called |
| `lisp`, Names have lexical scope: A name means the nearest binding in the text around it | none | Two bindings stand around a name |
| `lisp`, A call in tail position takes no depth: A call in the tail position that R7RS defines does not add to the depth of nested calls | none | Each tail position |
| `lisp`, A value never changes after it was made: No function changes a value | none | A list is given to a function that orders or joins |
| `lisp`, Numbers are 64-bit integers and decimals: A result that no finite number holds is an error of the kind `number` | none | The other results that do not fit |
| `lisp`, A table holds values under names: `get`, `put`, `has?` and `keys` read it and make changed ones | none | Whether a table has a name |
| `lisp`, A table holds values under names: `get` on a name that the table lacks is an error of the kind `value` | none | A misspelled name |
| `lisp`, Lengths and places in a string count Unicode scalar values: `string-length` and `substring` count Unicode scalar values | none | Characters that other counts take as one or as two |
| `lisp`, A wrong argument is an error of the Lisp: A function of the language, an operation and a function of the configuration check the count of their arguments, and a wrong count is an error of the kind `arguments` | none | Another wrong count |
| `lisp`, A wrong argument is an error of the Lisp: A function of the language and an operation check their ranges, and a number or a place out of range is an error of the kind `value` | none | An operation gets a number out of range |
| `lisp`, `guard` handles an error and the evaluation goes on: `(guard (e clause ...) body ...)` evaluates its body | none | The body ends without an error |
| `lisp`, `guard` handles an error and the evaluation goes on: `error-kind`, `error-object-message` and `error-object-irritants` read the error | none | What `error` was given beside the message |
| `lisp`, `guard` handles an error and the evaluation goes on: WHEN `(guard (e (#t e)) (raise 42))` is evaluated THEN `e` is an error object of the kind `raised` that wraps 42, and not the 42 that R7RS gives | After `(raise value)` the variable of the `guard` holds that value itself. (specs/lisp/spec.md:371) | A value is raised |
| `lisp`, Every name is known before anything runs: After all files were read and before the first form is evaluated, each name in them is known | none | An unknown name stands below a form that would run |
| `lisp`, Every name is known before anything runs: A name that is none of these is an error of the kind `unknown-name` | none | A misspelled name in a function that is not called |
| `lisp`, The configuration sets each thing once: A name, a command, a part, a value of the configuration, a key or an option that the files of the user set in two places is an error of the kind `duplicate` | none | One file sets a thing twice |
| `lisp`, The configuration sets each thing once: What the default configuration sets does not count as one of them | none | The user sets what the default configuration sets |
| `lisp`, A name of the language or of the app is not defined anew: A `define` at the top of a file on a name that the language or the app offers is an error | none | A definition of `open-tab` |
| `lisp`, A name of the language or of the app is not defined anew: is an error of the kind `duplicate` | none | A definition of `list` |
| `lisp`, A name of the language or of the app is not defined anew: A parameter or a `let` may use such a name inside its own text | none | A parameter named as a function |
| `lisp`, The Lisp reaches nothing but the operations: The exceptions are `load`, which reads the files of the configuration, `open-tab` and `open-drawer`, which ask the holder to start a program in a terminal, and `log-message`, which writes to the log | none | What the names reach |
| `lisp`, An error names its place and what was expected: Each error holds its kind, the file, the line and the column of the form that failed, what was expected and what was found | none | An error inside a function that a command calls |
| `lisp`, An error names its place and what was expected: The kinds are `read`, `file`, `unknown-name`, and the twelve others | none | An error that the configuration made |
| `lisp`, An error names its place and what was expected: a column counts Unicode scalar values | none | An error after characters that other counts take as one or as two |
| `lisp`, An error of parentheses gives the place of the wrong one: is an error of the kind `read` | none | A form that is not closed |
| `lisp`, An evaluation ends at its limit of steps: A step is the evaluation of one form or the call of one function | none | Forms without a call |
| `lisp`, An evaluation ends at its limit of steps: An error of the kind `limit-steps` that gives the limit of the table | none | A command that never ends |
| `lisp`, The work inside one call counts as steps: A function of the language that goes over a list, a table or a string adds one step for each element | none | A table is read |
| `lisp`, The work inside one call counts as steps: and for each 64 bytes of text that it reads or makes | none | A long text is made |
| `lisp`, Nested calls end at a depth of 10,000: The 10,001st is an error of the kind `limit-depth` | none | The depth at the limit and past it |
| `lisp`, The values of an evaluation end at their limit of memory: The values that an evaluation makes and the calls that wait in it are counted in bytes | none | Calls that wait |
| `lisp`, The values of an evaluation end at their limit of memory: The limit is 16 MiB for loading, 4 MiB for building one part and 16 MiB for a command | none | Below the limits |
| `lisp`, Source text has a limit of size and of nesting: Passing one is an error of the kind `read` that gives the limit | none | Nesting at the limit and past it |
| `lisp`, A value that leaves the Lisp nests at most 64 deep: An argument of an operation, a value of the configuration, a tree and what an error carries nest at most 64 deep | none | An operation and the depth of 64 |
| `lisp`, An evaluation leaves nothing of its values behind: When an evaluation ends, by its result, an error or a limit, the values that it made are dropped | none | Evaluations that end in another way |
| `lisp`, An evaluation leaves nothing of its values behind: WHEN a part is built again because the view changed THEN the tree that it returned before stays in memory beside the new one, and so does each one after it | A tree is dropped when the next one of its part takes its place (specs/lisp/spec.md:736) | Evaluations that end in another way |
| `lisp`, An evaluation leaves nothing of its values behind: WHEN an agent saves the configuration 100 times, and each one comes into force THEN the values of each earlier configuration, up to 16 MiB of each, stay in memory until the app ends | and a configuration when another one is in force and no command of it runs any more (specs/lisp/spec.md:736) | A configuration is saved many times |
| `lisp`, No text of a configuration ends the app: whatever arguments their code gives to the language and to the operations, the app goes on | none | The functions of the language get arguments that no person chose |
| `lisp`, Typing and output go on while the Lisp runs: While an evaluation runs, whatever it does, a key that no command has goes where the spec `window` sends it | none | A loading and a part that run to their limits |
| `lisp`, Typing and output go on while the Lisp runs: While an evaluation runs, whatever it does, output of the terminals is drawn | none | A loading and a part that run to their limits |
| `lisp`, Each kind of evaluation may call its own functions only: The functions on values and `log-message` are allowed in all three | none | Each function where it is allowed |
| `lisp`, Each kind of evaluation may call its own functions only: The functions of the table are allowed in each kind of evaluation that has a yes | none | Each function where it is allowed |
| `lisp`, The view is one table: `:focus` is `:agent` or `:drawer`, the terminal that takes the keys | none | The other values of the window |
| `lisp`, The view is one table: `:window` is a table with `:width` and `:height` in points and `:focused` | none | The other values of the window |
| `lisp`, The view is one table: `:appearance` is `:light` or `:dark` | none | The other values of the window |
| `lisp`, The view is one table: `:connection` is `:attached` or `:lost` | none | The view without a holder |
| `lisp`, The view is one table: `:device` is the name of the one computer whose holder the window shows, this computer or another device | none | The other values of the window |
| `lisp`, The view is one table: `:id` is the number that the holder gives the tab, and means a tab of the computer in `:device` and of no other | none | The number, the name and the folder of a tab |
| `lisp`, The view is one table: `:name` and `:folder` are strings | none | The number, the name and the folder of a tab |
| `lisp`, The view is one table: `:status` is `:idle`, `:working`, `:done`, `:blocked`, `:error`, or `#f` when the tab has no status | none | Each other status and kind |
| `lisp`, The view is one table: `:kind` is `:permission`, `:question` or `:auth`, or `#f` when there is none | none | Each other status and kind |
| `lisp`, The view is one table: `:seen` is `#t` when a `:done` was seen | none | Each other status and kind |
| `lisp`, The view is one table: `:message` is the message of the record that decides the status, or `#f` when it has none | none | A status with a message |
| `lisp`, A string in the view holds at most 1 KiB: A string in the view holds at most 1 KiB, a longer one is cut | none | The other strings |
| `lisp`, An operation on tabs asks the holder and gives its answer: `(open-tab :folder f :command c :resume-command r)` asks for a new tab, each property that is left out taken from the options | none | A tab with a folder and a resume command of its own |
| `lisp`, An operation on tabs asks the holder and gives its answer: `(close-tab id)` asks for the end of a tab and gives `#t` | none | A tab closes without a question |
| `lisp`, An operation on tabs asks the holder and gives its answer: After the answer, `(view)` shows the tabs with the change in them | none | The view after each of the other operations |
| `lisp`, Text is sent to a terminal without waiting: sends text of at most 64 KiB as typed input to the terminal `:agent` or `:drawer` of a tab | none | A line for the shell |
| `lisp`, Text is sent to a terminal without waiting: A terminal whose program does not run gives a refusal with the reason `not-running`, and nothing is sent | none | The agent was not started, or the drawer has no shell |
| `lisp`, A refusal is a value with a reason: `(refused? x)` tells it from other values | none | A value that is no refusal |
| `lisp`, A refusal is a value with a reason: `(refusal-reason x)` gives its reason as a symbol | none | Each reason is read |
| `lisp`, A refusal is a value with a reason: The reasons are the results of the specs `tabs` and `holder`, and three of the app | none | Each reason is read |
| `lisp`, A command waits for the holder and the app does not: WHEN a command waits up to 15 seconds for the holder, and the user scrolls the terminal with the wheel, selects text or picks an item of the menu THEN the window takes none of these before the answer | the mouse and the menu work (specs/lisp/spec.md:1073) | The user uses the mouse and the menu while a command waits |
| `lisp`, Operations on the app act on this window only: These operations ask nothing of the holder | none | The holder is asked for no change |
| `lisp`, Operations on the app act on this window only: Each gives `#t` or a refusal | none | The holder is asked for no change |
| `lisp`, Operations on the app act on this window only: `(focus terminal)` gives the keys to `:agent` or `:drawer` of the shown tab | none | The keys are given to each terminal |
| `lisp`, Operations on the app act on this window only: `(scroll-by rows)`, `(scroll-to place)` moves the shown rows of the terminal with the focus | A positive count moves towards `:end`, a negative one towards `:start` (specs/lisp/spec.md:1118) | The rows are moved by a count |
| `lisp`, Operations on the app act on this window only: `(set-font-size! size)` sets the size from 6 to 72 points until the app ends or the option changes | none | The app ends after the size of the font was set |
| `lisp`, A command is a function with a name: A key or a click runs it with the arguments that they carry | none | A key and a click with an argument |
| `lisp`, A key and a click name a command that takes their arguments: a count of arguments that the function does not take is an error where the key or the click is written | none | A click gives an argument too many |
| `lisp`, Commands run one at a time in the order of their keys: A key or a click past that runs nothing and shows a notice | none | More keys than can wait |
| `lisp`, A key is written as modifiers and a name: The key is a letter, a digit, a sign of the keyboard, or one of `enter`, `tab`, `space` and the others | none | Each key that can be named |
| `lisp`, A key is written as modifiers and a name: Another string is an error of the kind `value` | none | A plain letter |
| `lisp`, `cmd+q` stays with the app: are errors of the kind `value` | none | A configuration binds or unbinds `cmd+q` |
| `lisp`, A value of the configuration is read and set under a declared name: A name that is written as a quoted symbol there is checked while loading | none | A value that was not declared |
| `lisp`, A value of the configuration is read and set under a declared name: and another one when the call runs | none | An undeclared name that is computed |
| `lisp`, A value of the configuration is data of a bounded size: A value is a boolean, a number, a string, a symbol, or a list or a table of these | none | Each kind of data is kept |
| `lisp`, A value of the configuration is data of a bounded size: Another value is an error of the kind `value` | none | A function is kept |
| `lisp`, A value of the configuration is data of a bounded size: of at most 64 KiB | none | A list that is too large, and a first value that is |
| `lisp`, Options set what is not drawn by a part: a value outside the range, is an error at that property | none | A value that each of the other options refuses |
| `lisp`, Options set what is not drawn by a part: `:new-tab-folder`: a string, an absolute path or one that starts with `~/` | none | An absolute folder and a resume command of the user |
| `lisp`, Options set what is not drawn by a part: `:new-tab-resume-command`: such a list with `{session}` where the session goes, or `#f` for none | none | An absolute folder and a resume command of the user |
| `lisp`, Options set what is not drawn by a part: `:start-agents`: `:when-shown` or `:at-once`, when the agents of the tabs that are `off` start | none | When the agents start |
| `lisp`, Options set what is not drawn by a part: `:font-families`: the fonts of the terminals in the order in which a letter is looked for | none | The look of the terminals |
| `lisp`, Options set what is not drawn by a part: `:font-size`: a number from 6 to 72, in points | none | The look of the terminals |
| `lisp`, Options set what is not drawn by a part: `:light-colors`, `:dark-colors`: a table with any of `:foreground`, `:background`, `:cursor`, `:selection` and `:palette`, a list of 16 colours | none | The look of the terminals |
| `lisp`, Options set what is not drawn by a part: `:opacity`: a number from 0.2 to 1, of the default background | none | The look of the terminals |
| `lisp`, Options set what is not drawn by a part: `:cursor-shape`: `:block`, `:bar` or `:underline`, while a program sets none | none | The cursor, the copy and the Option key |
| `lisp`, Options set what is not drawn by a part: `:cursor-blink`: `#t` or `#f` | none | The cursor, the copy and the Option key |
| `lisp`, Options set what is not drawn by a part: `:copy-on-select`: `#t` or `#f` | none | The cursor, the copy and the Option key |
| `lisp`, Options set what is not drawn by a part: `:option-key`: `:alt`, or `:characters` for the characters that macOS gives | none | The cursor, the copy and the Option key |
| `lisp`, A colour is written as `#rrggbb` or `#rrggbbaa`: Another value is an error at that value | none | A colour of a node that is no colour |
| `lisp`, Three parts describe the window: `(define-part name function)` sets the part `:window`, `:tab-bar` or `:agent-list` | none | The user writes a tab bar that reads the view |
| `lisp`, Three parts describe the window: The function takes the view | none | The user writes a tab bar that reads the view |
| `lisp`, A node is made by a function of its kind: These functions make a node | none | The places in the window |
| `lisp`, A node is made by a function of its kind: No other value is a node | none | A value that looks like a node |
| `lisp`, A node is made by a function of its kind: its children beside or below each other | none | The places in the window |
| `lisp`, A node is made by a function of its kind: a column that scrolls when its children are higher than it | none | A column that is higher than its place |
| `lisp`, A node is made by a function of its kind: one line of text | one line of text, in which a line end is drawn as a space (specs/lisp/spec.md:1543) | A text with a line end |
| `lisp`, A node is made by a function of its kind: a sign that turns, at the pace that the spec `window` gives | none | A sign that turns |
| `lisp`, A node is made by a function of its kind: `tab-bar`, `agent-list`: the place of the part of that name | none | The places in the window |
| `lisp`, A node is made by a function of its kind: `agent-terminal`, `drawer`: the place of the terminals of the shown tab | none | The places in the window |
| `lisp`, A node is made by a function of its kind: in the part `:window` only | none | A terminal in the tab bar |
| `lisp`, A node is made by a function of its kind: a property stands on the nodes that the table gives for it | none | A property of another kind of node |
| `lisp`, A node is made by a function of its kind: the values that the table gives for each property | none | A value that each of the other properties refuses |
| `lisp`, A node is made by a function of its kind: `:width`, `:height`: points, or `(percent n)` of the node around it | none | Sizes and shares |
| `lisp`, A node is made by a function of its kind: `:grow`: the share of the space that is left over | none | Sizes and shares |
| `lisp`, A node is made by a function of its kind: `:background`: a colour | none | The background, the edges and the corners of a row |
| `lisp`, A node is made by a function of its kind: `:border`, `:border-top`, `:border-bottom`, `:border-left`, `:border-right`: a colour, a line of one point | none | The background, the edges and the corners of a row |
| `lisp`, A node is made by a function of its kind: `:padding`, `:gap`: points from 0 to 1,000 | none | The room around and between the children |
| `lisp`, A node is made by a function of its kind: `:align`: `:start`, `:center`, `:end` or `:stretch`, across the direction of the children | none | Children across the direction |
| `lisp`, A node is made by a function of its kind: `:radius`: points from 0 to 1,000 | none | The background, the edges and the corners of a row |
| `lisp`, A node is made by a function of its kind: `:on-click`, `:on-double-click`: a command with its arguments | none | A node that is used |
| `lisp`, A node is made by a function of its kind: `:hover-background`: a colour | none | A node that is used |
| `lisp`, A node is made by a function of its kind: `:label`: the text that VoiceOver reads | none | A node that is used |
| `lisp`, A node is made by a function of its kind: `:color`: a colour | none | The look of a text |
| `lisp`, A node is made by a function of its kind: `:size`: points from 6 to 72 | none | The look of a text |
| `lisp`, A node is made by a function of its kind: `:font`: `:interface`, the font of macOS, or `:terminal` | none | The look of a text |
| `lisp`, A node is made by a function of its kind: `:name-of`: the `:id` of the tab whose name the text shows | none | A node that is used |
| `lisp`, The size of a node does not depend on its text: A text is as high as one line of its `:size` | none | Two sizes of text |
| `lisp`, The size of a node does not depend on its text: without one it takes a share of the space that is left over, with a `:grow` of 1 | none | Two texts without a width |
| `lisp`, The size of a node does not depend on its text: What the string holds changes neither | none | Two texts without a width |
| `lisp`, Children may be lists and may be absent: a list of children, whose elements stand in its place | none | A list inside a list |
| `lisp`, Children may be lists and may be absent: Another child is an error of the kind `type` | none | Another value as a child |
| `lisp`, The window always holds the terminals: Another count is an error of the kind `value` | none | The agent terminal is forgotten |
| `lisp`, A tree has a limit of size: a string in it at most 4 KiB | none | A string that is too long |
| `lisp`, A click runs a command: its arguments, which are data | none | A function in place of a command |
| `lisp`, A part is built when what it reads changed: The parts are built when a value of the configuration changed | none | A value or the configuration changes |
| `lisp`, A part is built when what it reads changed: The parts are built when a configuration came into force | none | A value or the configuration changes |
| `lisp`, A configuration works when it loads and draws: its files are read | none | Each way in which loading fails |
| `lisp`, A configuration works when it loads and draws: its names are known | none | Each way in which loading fails |
| `lisp`, A configuration works when it loads and draws: each of its parts builds once with the present view | one that the part `:window` does not place now included (specs/lisp/spec.md:1794) | A part that is hidden now fails |
| `lisp`, A configuration works when it loads and draws: A configuration that does not work never comes into force, in whole or in part | none | The third of three files fails |
| `lisp`, A failing configuration at the start gives way to one that worked: The app keeps the copy outside `~/.config/hanji/` | none | Where the copy is |
| `lisp`, A part that fails later gives way to the default part: WHEN the view is unchanged, a command sets a value of the configuration, such as `list-width` to a string, and the part `:agent-list` of the user fails on it THEN the region stays empty, or keeps its last tree, and is built and fails again at each later change | or with a later value of the configuration (specs/lisp/spec.md:1856) | A value that the part cannot take |
| `lisp`, The terminal is shown when no part can be built: with the drawer below it at two fifths of the height while the drawer is open | none | The default part fails while the drawer is open |
| `lisp`, A command that fails ends alone: What it did before the error stays: tabs that the holder opened, and values that it set | none | An error after a tab was opened |
| `lisp`, A failure is shown in one sentence with its place: The app shows a failure as a notice, without the Lisp | none | No Lisp can draw |
| `lisp`, A failure is shown in one sentence with its place: then the file, the line, the column and the kind of the error | none | The place of each other error |
| `lisp`, The notice of a configuration stays until it is put right or pressed away: stays until a configuration comes into force | none | A part failed |
| `lisp`, The notice of a configuration stays until it is put right or pressed away: The notice of a configuration or of a part stays | none | A part failed |
| `lisp`, The log tells an agent what the running app did: The app writes one line for each | A line end inside a text is written as `\n`. (specs/lisp/spec.md:2007) | A text of two lines |
| `lisp`, The log tells an agent what the running app did: each failure | none | A part and a command fail |
| `lisp`, The log tells an agent what the running app did: the whole text of the error in English | none | A part and a command fail |
| `lisp`, The log is readable by the user alone: The files of the log can be read by the user who runs the app and by no other user of the computer | none | Another user opens the log |
| `lisp`, The log begins a new file at 1 MiB: At 1 MiB `configuration.log` takes the name `configuration.log.1` in place of the file that had it | none | The file is full |
| `lisp`, A saved file is applied while the app runs: When a file of the configuration changed, appeared or went away | none | A loaded file goes away |
| `lisp`, A saved file is applied while the app runs: A configuration that works is in force within 1 second after it was read | or as soon as a command that then runs has ended (specs/lisp/spec.md:2093) | From the reading to the use |
| `lisp`, A reload keeps nothing of the old configuration: A command, a key, a part or an option that the files no longer hold is gone | none | A command, a part and an option are deleted |
| `lisp`, A reload keeps nothing of the old configuration: the one of the default configuration is back | none | A command, a part and an option are deleted |
| `lisp`, A reload does not touch the tabs: The tabs, their programs, their drawers, the shown tab, the focus and the place of scrolling are the same | none | What the window shows |
| `lisp`, A reload does not touch the tabs: A new folder and a new command hold for tabs that are opened later | none | What the window shows |
| `lisp`, A command ends in the configuration in which it started: A configuration comes into force between two commands | none | The look and the keys while a command waits |
| `lisp`, A command ends in the configuration in which it started: A command that runs or waits for the holder goes on with the definitions with which it started | none | A file is saved while a command computes |
| `lisp`, A command ends in the configuration in which it started: a command that waits for its turn runs in the new configuration | none | A waiting command has another function after the reload |
| `lisp`, A command ends when the window changes to another computer: What it did before stays | none | What the command did before |
| `lisp`, A command ends when the window changes to another computer: WHEN `(close-tab 3)` on this computer was refused with `needs-confirmation`, the question is open, the window changes to 회사 맥, and the user then confirms THEN the app asks the holder that the window shows now, and the tab 3 of 회사 맥 is closed with its agent | A question that `close-tab` opened closes without an answer, and no tab is closed for it. (specs/lisp/spec.md:2223) | A question is open |
| `lisp`, The files of the user stand on the default configuration: The default configuration is loaded first and by itself | none | A key of the user runs a default command |
| `lisp`, The files of the user stand on the default configuration: Each of its commands, keys, parts, values and options holds unless the files of the user set it | none | One line of configuration |
| `lisp`, The files of the user stand on the default configuration: what the user sets takes its place | none | The user sets one of each kind |
| `lisp`, The functions of the default configuration are not names of the user: A function that the default configuration defines for itself is not a name of the files of the user | none | A file of the user calls such a function |
| `lisp`, `load` reads another file of the folder in its place: `(load "path")` at the top of a file | A `load` in another place than the top of a file is an error of the kind `not-allowed-here`. (specs/lisp/spec.md:2319) | A `load` inside a function |
| `lisp`, `load` reads another file of the folder in its place: reads a file by its path from `~/.config/hanji/` | none | A file in a folder loads another |
| `lisp`, The default configuration uses the names of this spec alone: The default configuration sets every default key, command, part and option in this Lisp | none | The text of the default configuration is empty |
| `lisp`, The default configuration uses the names of this spec alone: WHEN the app runs without a configuration of the user THEN the default part `:window` places the agent list at the right, or leaves it out | The part `:window` of the default configuration places the tab bar, and the agent list at the left of the terminals of the shown tab. (specs/lisp/spec.md:2372) | The window without a configuration of the user |
| `lisp`, The default configuration stays far from the limits: loads with at most half of each limit of loading | none | The default configuration is loaded |
| `lisp`, The default configuration stays far from the limits: Each of its parts builds with at most half of each limit of building | none | 64 tabs |
| `lisp`, `hanji check` tells whether a configuration works: reads the configuration of `~/.config/hanji/`, or of the folder that is given | none | A folder that is given |
| `lisp`, `hanji check` tells whether a configuration works: with the same rules and limits as the app | none | The rules and the limits of the app |
| `lisp`, `hanji check` tells whether a configuration works: It opens no window | none | The app and the holder run |
| `lisp`, `hanji check` tells whether a configuration works: asks nothing of a holder or of a running app | none | The app and the holder run |
| `lisp`, `hanji check` tells whether a configuration works: runs no command | none | The app and the holder run |
| `lisp`, The check draws views that the user may not have yet: builds each part with these views: ... 64 tabs among which each `:condition`, each `:status` and each `:kind` occurs, a name of 1 KiB with Korean letters and emoji | none | A part that fails with one state or one kind of letter |
| `lisp`, The check finds more than one error in one run: After an error of reading or an unknown name, the check goes on with the next form at the top of the file | none | An error of reading, and errors in two files |
| `lisp`, The check finds more than one error in one run: in the order of files and lines | none | An error of reading, and errors in two files |
| `lisp`, The check gives its result to a program: prints one JSON object with `version`, `works`, `files` and `errors` | none | What the object holds of an error |
| `lisp`, The check gives its result to a program: each error holds `kind`, `file`, `line`, `column`, `endLine`, `endColumn`, `message`, `expected`, `found` and `calls` | none | What the object holds of an error |
| `lisp`, The check gives its result to a program: The end codes are the same | none | A program calls the check wrongly |
| `lisp`, `hanji names` lists what the language offers: prints each form, function and operation with its arguments, what it gives, the evaluations in which it is allowed, one sentence and one example | none | The whole list |
| `lisp`, `hanji names` lists what the language offers: The list comes from the same definitions that the language uses | none | The language gets another function |
| `lisp`, `hanji format` sets the indentation and the spaces: It keeps the comments | none | Comments |
| `lisp`, `hanji format` writes the files that it is given: writes the files that are given | none | One file is given |
| `lisp`, `hanji format` writes the files that it is given: `--check` writes nothing and ends with 1 when a file would change | none | Nothing would change |
| `lisp`, The formatter leaves a file that it cannot read: The formatter prints the error as the check does | none | A `)` is missing |
| `lisp`, No other program evaluates a form in the app: The running app takes Lisp from the files of the configuration alone | none | Another program hands a form to the app |
| `lisp`, No other program evaluates a form in the app: A message of the holder, output of a terminal and the name of a tab are text to the Lisp and are never read as code | none | Code in the other texts |
| `tabs`, A tab has one agent terminal and at most one drawer: every terminal belongs to exactly one tab | none | Two tabs have a drawer shell |
| `tabs`, A new tab runs the start command in the set folder: with the start command that the configuration of the asking viewer sets | none | A viewer on another device opens a tab |
| `tabs`, An opening that fails leaves no tab: no program runs for the request | none | The shell is ready after the time is over |
| `tabs`, A tab without a given name is named after its agent: the title that the program of its agent terminal set | none | A program in the drawer sets a title |
| `tabs`, A name that a person gave stays: Giving an empty name takes the given name away | none | The person gives an empty name |
| `tabs`, A name holds no hidden character: Control characters, line breaks and the characters that change the direction of text are taken out of a name before it is kept, whether a person or a program gave it | none | A title or a given name holds a hidden character |
| `tabs`, A person moves a tab to another place: A tab can be moved to any place from the first to the last | none | A tab moves towards the end |
| `tabs`, A person moves a tab to another place: nothing else of a tab changes | none | The moved tab has a name, a status and an open drawer |
| `tabs`, A person moves a tab to another place: WHEN one viewer shows B of the tabs A, B and C, and another viewer moves C to the first place THEN the first viewer shows A, the tab that is now at the second place | Every viewer goes on showing the tab it showed. (specs/tabs/spec.md:282) | Another viewer moves a tab |
| `tabs`, A tab stays when its agent ends by itself: It keeps its place, its name, its drawer shell and the last screen of the agent | none | The person leaves the agent |
| `tabs`, Enter starts the agent of an ended tab again: starts the agent again in that terminal and in the folder of the tab | none | Enter is pressed |
| `tabs`, A tab whose agent cannot start stays: the tab stays as it is with its folder and its commands | none | The folder of a tab is gone |
| `tabs`, The drawer shell starts in the folder of the tab when the drawer is first opened: No shell is started for a drawer that was not opened | none | The drawer is not opened |
| `tabs`, The keyboard moves between the agent and an open drawer: `cmd+shift+j` or a click moves the keyboard to the other terminal of the tab | none | The key is pressed; The person clicks |
| `tabs`, A tab returns the keyboard to the terminal that had it: WHEN the drawer of a tab had the keyboard in this viewer, the viewer shows another tab, another viewer closes the drawer, and this viewer shows the tab again THEN the keyboard is in the drawer shell that nobody sees, and what the person types runs there | and into the agent terminal when none had it or the drawer that had it is closed (specs/tabs/spec.md:640) | The drawer was closed meanwhile |
| `tabs`, The drawer is open or closed for every viewer: Whether the drawer of a tab is open is one value of the tab, the same in every viewer | none | One of two viewers closes the drawer |
| `tabs`, The open drawer takes 40 percent of the rows: 40 percent of the rows of the tab, rounded down | none | A tab of 54 rows |
| `tabs`, The open drawer takes 40 percent of the rows: The agent terminal has the others, above it, so that its last row stays in view | none | A tab of 50 rows |
| `tabs`, The status of a tab is what its agent reported: The text on the screen decides nothing | none | The screen says something else than the report |
| `tabs`, A running tab without a status shows its name alone: its accessible name holds no status | none | The agent never reported |
| `tabs`, A row that waits for the person says so in words: The rows of the statuses that do not ask show a mark alone | none | The agent rests |
| `tabs`, A row that waits for the person says so in words: Each mark has the accessible name of the table | none | The marks that ask for the person are read |
| `tabs`, Looking at a tab marks its done as seen: has shown it for 1 second without a break | none | The person passes the tab twice |
| `tabs`, A click on a row shows its tab: WHEN two viewers show the first tab, and the person clicks the third row in one of them THEN both viewers show the third tab | Every other viewer goes on showing the tab it showed. (specs/tabs/spec.md:997) | Another viewer shows the same tab |
| `tabs`, A person renames a tab in its row: The field takes no character beyond the limit of a name | none | The field is full |
| `tabs`, The default keys act on tabs: A key of the table reaches no program, also when it has nothing to act on | none | The programs ask for every key |
| `tabs`, A request for a tab that is gone changes nothing: A request that names a tab that was closed is refused with the result `no-such-tab` | none | Another request names a tab that is gone |
| `tabs`, The tabs go on while no app runs: Closing the window or ending the app changes no tab | none | The window or the app is away for a minute |
| `tabs`, The tabs come back after the holder ended: it has the tabs of the last one with their order, their names, given or taken from a title, and their folders, commands and reported sessions | none | The computer restarts |
| `tabs`, The tabs come back after the holder ended: Each of them is `off`, has a closed drawer and no drawer shell, and has no status | none | The computer restarts |
| `tabs`, The tabs come back after the holder ended: WHEN the holder is killed while an agent works, that agent ignores the loss of its terminal and runs on, and a new holder runs THEN the tab is `off`, and showing it starts a second program that continues the same session beside the first | `holder`, requirement `A program that outlived a failed holder is ended by the next one`. | the scenarios of that requirement |
| `tabs`, The holder learns the session of an agent from the agent: WHEN an agent was started again with Enter, and a process that the agent before left behind reports a session with the secret of that earlier start THEN the holder takes the report, and the tab continues the older conversation at the next start | It takes a report only when the report carries the secret that the holder gave to that agent terminal at its last start (specs/tabs/spec.md:1289) | The secret is that of an earlier start |
| `tabs`, The commands for Claude Code report its session: report its session at its start and after each change of it | none | The person opens an older conversation |
| `tabs`, An agent continues its session: with the session in place of each `{session}` in its arguments | none | The resume command names the session twice |
| `tabs`, An agent that the person ended is not continued: An agent that ended at most 5 seconds before the holder was told to end counts as running | none | The person left the agent before the computer shuts down |
| `tabs`, The product speaks Korean: Every text that hanji itself shows is in Korean, whatever language the system is set to | none | A message, a button and a menu on an English system |
| `tabs`, The product speaks Korean: The names of tabs, the folders, the programs and the output of a program are shown as they are | none | A text names a folder or a program |
| `window`, A character takes the cells that the engine gives it: WHEN a row holds `e` followed by U+0301, or an emoji of several code points, and the engine counts no cell for the later code points THEN the app draws the first code point alone and leaves the accent or the later parts out | Code points that Unicode 18.0 joins into one grapheme cluster are one character on the screen. (specs/engine/spec.md:1070) | A character of several code points |
| `window`, Lines and blocks of neighbouring cells touch: The app draws the box and block characters U+2500 to U+259F as shapes that reach the edges of their cells | none | The other lines and blocks |
| `window`, The styles of a cell can be told apart: The app draws bold, faint, italic, reversed, hidden, struck out and overlined text, and the straight, double, curly, dotted and dashed underline | none | The look of each style |
| `window`, The styles of a cell can be told apart: the underline in the colour that the program set | none | Each underline in a colour |
| `window`, The styles of a cell can be told apart: Two cells that differ in one of them alone look different | none | Two styles in one cell |
| `window`, The styles of a cell can be told apart: WHEN a program writes bold text in the named colour 1 THEN the app draws it in the named colour 9 | Bold text keeps the colour that the program set. (specs/window/spec.md:139) | Bold text in a named colour |
| `window`, Text does not blink: The app draws text with the blink style as text without it | none | Blinking text |
| `window`, A direct colour is drawn as its sRGB value: A 24-bit colour that a program sets is drawn as that sRGB value | none | A direct colour of a text and of an underline |
| `window`, The named colours are those of the description: The 16 named colours, the default text and background, the cursor and the selection have the colours of the description | none | The sixteen named colours |
| `window`, Only the default background lets the desktop through: applies to cells with the default background alone | none | What else is drawn in a window that lets the desktop through |
| `window`, The colours follow the appearance of macOS: the app draws with those of the appearance that macOS has | none | macOS turns light, with colours for the list and the tab bar |
| `window`, The colours follow the appearance of macOS: changes them without a restart | none | macOS turns light, with colours for the list and the tab bar |
| `window`, The colours 16 to 255 are a cube and a row of greys: has in its red, green and blue channel the level that r, g and b give: 0, 95, 135, 175, 215 and 255 | none | The lowest, the second and the highest level |
| `window`, The cursor covers both cells of a wide character: A cursor on a wide character is as wide as its two cells | A bar, which has no width of a cell, stands at the left edge of the first of them. (specs/window/spec.md:288) | The other shapes on a syllable |
| `window`, The cursor is an outline where no key goes: WHEN the field for the name of a tab or a question of the app is open and takes the keys THEN the cursor of the focused terminal stays filled | The cursor is an outline in a terminal that is not focused and in a window that is not active, and in every terminal while an open question or text field of the app takes the keys. (specs/window/spec.md:303) | A question or a text field takes the keys |
| `window`, Text is sharp on each screen: The app draws glyphs for the scale of the screen that the window is on | none | The window moves to a screen of scale 2 |
| `window`, The user changes the size of the text: The user makes the text larger and smaller in steps of 1 point | none | A smaller text |
| `window`, The user changes the size of the text: The size applies to every terminal of the window | none | A terminal that is shown after the change |
| `window`, The glyphs kept take at most 20 MB: The app keeps the glyphs it made for later frames | none | The same text is drawn again |
| `window`, The glyphs kept take at most 20 MB: A screen that needs more glyphs than that is still drawn whole | none | One screen needs more than is kept |
| `window`, The window changes to another holder in one frame: When the app has the tabs and the shown screens of the chosen holder, the agent list, the tab bar and the terminals change to it in one frame | none | The tabs and the screens of the other computer are there |
| `window`, The window changes to another holder in one frame: Until then the window goes on showing the holder before | none | The channel is open and the screens are missing |
| `window`, The window changes to another holder in one frame: its focused terminal gets the keys | none | The channel is open and the screens are missing |
| `window`, The drawer has whole rows: WHEN the description gives the drawer 1 percent of a tab of 40 rows, and the user opens it THEN the drawer opens with no row, and its shell gets the keys unseen | An open drawer has whole rows of the tab, as many as the spec `tabs` says, where a height that the description gives the drawer stands in the place of the default share alone, and the least height of that spec holds for it too. (specs/window/spec.md:484) | The description gives almost no height |
| `window`, A list that is too long scrolls: the wheel moves it while the pointer is over it | none | The wheel is turned up |
| `window`, The list moves to the row of the shown tab: the agent list moves as little as is needed to show the row of that tab | none | A tab just below the view is shown |
| `window`, A region appears in one step: The app shows the result of an action in one frame | none | Other actions |
| `window`, A region appears in one step: slides or fades nothing | none | The drawer opens at once; Other actions |
| `window`, A name is edited in the place of its text: When several texts show it, the first one in the agent list has the field | none | Two texts of one region show the name |
| `window`, A name is edited in the place of its text: or else the first one in the window | none | Two texts of one region show the name |
| `window`, A notice moves nothing and takes no key: A notice is drawn over the lowest row of the window | none | The place of a notice |
| `window`, A notice leaves by itself: A notice of something that happened leaves after 6 seconds | none | The 6 seconds are not over |
| `window`, The latest notice covers an earlier one: One notice is shown at a time | none | Both notices have something to tell |
| `window`, The latest notice covers an earlier one: the latest | none | Both notices have something to tell |
| `window`, A click takes a notice away: The click does nothing else | none | A node or another terminal lies below the notice |
| `window`, A click takes a notice away: WHEN the user clicked away the notice that the tabs cannot be saved, a copy is then refused, and 6 s pass THEN the notice about the tabs is shown again | It comes back only when that state ended and began again. (specs/window/spec.md:804) | The state goes on after the click |
| `window`, A key goes to one place: an open question or an open text field of the app (as the first place) | none | The configuration binds a key that the field uses; A key of a command and a key of the menu (of "An open question takes every key") |
| `window`, A key goes to one place: a binding of the configuration (as the second place) | none | The configuration binds keys of the program and of the input method |
| `window`, A key goes to one place: except for a key with Option that stands for Alt while no composition is open | none | Option goes past the input method |
| `window`, A key goes to one place: WHEN the app asks whether to paste several lines, and the user types `y` and Enter, of which the question has no use for `y` THEN the question does not take `y`, and the program behind it gets it | While a question of the app is open, it takes every key. (specs/window/spec.md:896) | A letter (of "An open question takes every key") |
| `window`, A key goes to one place: WHEN that question is open, and the user presses Command-T or Command-Q THEN the question does not take the key, and the new tab opens over the question or the app ends | A key that the question does not name does nothing: it reaches no program, and runs no command and no item of the menu. (specs/window/spec.md:896) | A key of a command and a key of the menu (of "An open question takes every key") |
| `window`, Keys keep their order: WHEN a program has the mouse, and the user types `a` and at once clicks into the same terminal THEN the program gets the click before `a` | What the user gives a terminal reaches its program in the order in which it was given, across keys, confirmed text, pastes and events of the mouse. (specs/window/spec.md:919) | A click after a letter |
| `window`, A running command holds up no typing: While a command of the configuration ... waits for the holder, a key that goes to a program is sent without waiting for the command | none | A letter before the new tab is there |
| `window`, hanji takes keys only while it is active: While another app is active, no key does anything in hanji | none | Other keys in another app |
| `window`, hanji takes keys only while it is active: no key of the whole system shows its window | none | Other keys in another app |
| `window`, A shortcut is matched by the Latin letter of its key: matched by the letter that the key gives in the Latin layout of the user | none | Another Latin layout |
| `window`, A shortcut is matched by the Latin letter of its key: WHEN the input source is Korean, the configuration binds Command with the backtick, and the user presses that key, which gives `₩` in Korean THEN no command runs | A binding, a menu key, a key with Control and a key with Option that stands for Alt are matched by the letter, the digit or the sign that the key gives in the Latin layout of the user, whatever the input source is. (specs/window/spec.md:981) | A sign in Korean |
| `window`, A release goes where its press went: The release ... of a key belong[s] to the place that took the press | none | The press went to another place of the app |
| `window`, A release goes where its press went: the repeats of a key belong to the place that took the press | none | The press went to another place of the app |
| `window`, Option is Alt unless the description says otherwise: While a composition is open, a key with Option goes to the input method first | none | An Option key that the input method takes |
| `window`, Without a keyboard mode a key has its old form: WHEN the program sent `ESC =`, and the user presses 5 on the keypad THEN the program gets the digit 5, as if the keypad did not send the application form | The sequences of the cursor keys follow mode 1, and those of the keypad the mode of the keypad that the spec `engine` keeps. (specs/window/spec.md:1092) | The keypad in both modes |
| `window`, The kitty keyboard flags of the screen decide the form of a key: 4 adds alternate keys | none | Flag 4 with another Latin layout |
| `window`, The kitty keyboard flags of the screen decide the form of a key: 8 sends every key as a sequence | none | Flag 8 with the keys that have a control byte; Flag 8 with a modifier alone |
| `window`, Confirmed text reaches the program as text: The app sends the text that an input method confirms as UTF-8 in every keyboard mode | none | A program with another keyboard mode |
| `window`, The first key after a switch begins a composition: WHEN the input source is Korean, no composition is open, and the user opens the drawer with its key, or shows another tab, and types `ㅎ`, `ㅏ`, `ㄴ`, Space THEN the program gets `ㅎ`, then `ㅏㄴ` and a space | The first letter that is typed after the input source, the active app or the focused terminal changed is part of the first syllable. (specs/window/spec.md:1262) | After the focus moved to another terminal |
| `window`, Text that comes without a key is typed text: Text that macOS inserts without a key, such as from the list of emoji or from dictation, goes to the focused terminal as confirmed text | none | A text from dictation |
| `window`, Inserted text carries no control characters: The app leaves the control characters out of a text that macOS or an input method inserts | none | The other control characters |
| `window`, A double click selects a word: A word is a run of letters, digits and the marks `_ - . / ~ : @` | none | Digits, marks and Hangul |
| `window`, The end of a selection copies it: The app copies a selection to the clipboard of macOS when the user lets go of the button | none | A selection without a drag |
| `window`, A program that asks for the mouse gets it: The form is the one that the program chose | none | A press and a release in the old form |
| `window`, A link under the pointer shows its address: While Command is held over a link | none | Command is let go or the pointer leaves |
| `window`, A link under the pointer shows its address: WHEN the address of the link is longer than the row of the notice THEN the notice shows the first part of the address, and nothing tells that there is more | ### Requirement: A text that is too long closes with an ellipsis (specs/window/spec.md:624) | An address that is longer than the notice |
| `window`, An address in the text is a link: An address in plain text that begins with `http://` or `https://` is a link | none | An address without encryption |
| `window`, A paste is marked for a program that asks for it: While it is not set, the app sends each line end as the byte 0x0D | none | A line end of one character |
| `window`, A paste carries no control characters: The app leaves out of a paste each control character ...: U+0000 to U+001F, U+007F, and U+0080 to U+009F | none | A line end and the control characters above ASCII |
| `window`, A paste carries no control characters: other than a tab and a line end | none | A line end and the control characters above ASCII |
| `window`, Several lines are pasted into a shell after a question: the app asks before it pastes a text with a line end in it | none | One line that ends in a line end |
| `window`, Several lines are pasted into a shell after a question: Escape stands for the button that pastes nothing | Two keys answer it: Escape as the button that pastes nothing does, and Command with Return as the one that pastes does. (specs/window/spec.md:2011) | The user stops with a key |
| `window`, Several lines are pasted into a shell after a question: WHEN the question is open, and the user presses Enter THEN the lines are pasted and run | Two keys answer it: Escape as the button that pastes nothing does, and Command with Return as the one that pastes does. (specs/window/spec.md:2011) | Return alone; The user goes on with a key |
| `window`, Files are pasted as their paths: each quoted so that a shell reads it as one word | none | A file with a quote in its name |
| `window`, A program may write the clipboard while the user works in it: when ... the terminal of the program is the focused one | none | A shown terminal without the focus |
| `window`, A program that asks learns of the focus: While mode 1004 is set | none | A program that did not ask |
| `window`, A program that asks learns of the focus: the app sends `CSI I` when the terminal gets the focus of the active window | none | hanji becomes active again; The focus moves to the drawer |
| `window`, A program that asks for a colour gets the one on the screen: The app tells the holder the colours of the description when it attaches | none | The colour of the text is asked for |
| `window`, A program that asks for a colour gets the one on the screen: and when they change | none | A new configuration comes into force |
| `window`, The app tells the room of the terminals it shows: tells it again when one of these numbers changes | none | The window gets taller |
| `window`, A room is told once it has settled: A change that is made in one step is told at once | none | The drawer opens |
| `window`, A screen of another size is drawn as far as it fits: A smaller screen is drawn ... on the background colour | none | Before the rows of the new size arrive |
| `window`, A screen of another size is drawn as far as it fits: Of a larger one the app draws the part that holds the cursor | none | Another viewer has a taller window |
| `window`, A frame shows the latest state: each frame shows the last state that the holder sent | none | Output faster than the screen |
| `window`, What is sent together is drawn together: Rows, cursor and modes that the holder sends as one change appear in one frame | none | Rows with a cursor and a mode |
| `window`, Moving parts share four steps a second: and all of it in the same frames | none | Five agents work |
| `window`, The cursor blinks only when it is asked to: when the program or the description asks for it | none | The description asks for a blinking cursor |
| `window`, The cursor blinks only when it is asked to: WHEN the description asks for a blinking cursor, and the program asks for a steady one THEN the cursor blinks | What the program asks for goes before what the description says. (specs/window/spec.md:2363) | The program asks for a steady cursor |
| `window`, A hidden window draws nothing: runs no timer for drawing | none | Agents work behind a hidden window |
| `window`, A hidden window draws nothing: It goes on taking statuses | none | An agent asks behind a hidden window |
| `window`, A hidden window gives its memory back: When the window has been hidden for 10 s, the app takes at most 40 MB | none | The window is hidden in another way |
| `window`, A hidden window gives its memory back: It takes the memory again when the window is shown | none | The window comes back after its memory was given back |
| `window`, VoiceOver reads the shown rows: Each shown terminal is a text area for the accessibility interface of macOS | none | The drawer is open |
| `window`, Changes are told at most once a second: tells the accessibility interface of them | none | Two changes in one second |
| `window`, Changes are told at most once a second: with the state at that time | none | Two changes in one second |
| `window`, A status that needs the user is spoken: one sentence with the name of the tab and the accessible name of its status | none | An agent in the background asks |
| `window`, A window without a holder says why: with the button `다시 시도` | none | The program of the holder is missing |
| `window`, A window without a holder says why: in the place of the terminals | none | The holder cannot be used |
| `window`, A window without a holder says why: WHEN the holder takes the connection of the app and never answers THEN the window stays empty without a text and without a button | When none has answered the first message of the app 5 seconds later, the app gets the result `holder-not-started`. (`holder`, requirement `An app without a holder has one started`) | A holder takes the connection and does not answer |
| `window`, A trouble of the holder is told in a notice: WHEN the holder refuses a typed or pasted text with `input-full`, the program begins to read again, and the user presses Enter THEN the program gets the Enter without the text before it, and so runs or confirms something other than what was typed | When the holder refused an input with `input-full`, the app also drops each later input for that terminal while the notice for it is shown, so that no program gets the end of a line without its beginning. (specs/window/spec.md:2697) | Enter after a refused text (of "Nothing is sent after a gap"); The notice is gone (of "Nothing is sent after a gap"); Another terminal meanwhile (of "Nothing is sent after a gap") |
| `window`, A key without a holder is not kept: WHEN the user pastes a command, or an input method confirms a text, while the connection is lost, and the app attaches again THEN the app sends the kept text to the program | The same holds for a paste, a confirmed text and an event of the mouse. (specs/window/spec.md:2754) | Other input without a connection |
| `window`, A handover is no loss: the app attaches again at once | none | The app connects at once |
| `window`, Closing the window leaves the app running: Closing the window leaves the app running without a window | none | The window is closed |
| `window`, Closing the window leaves the app running: the programs go on in the holder | none | The window is closed |
| `window`, Quitting ends the app without a question: the programs go on in the holder | none | The app is quit |
| `window`, One app runs at a time: WHEN the app runs, and the user starts `hanji --default-configuration` in a terminal THEN the window of the running app comes to the front, and the option is dropped without a word | Starting it again brings its window to the front, and the argument `--default-configuration` of that start takes effect in the running app. (specs/window/spec.md:2806) | A second start with the default configuration |
| `window`, A menu item opens the list of computers: whichever holder the window shows | none | The window shows its own computer |
| `window`, A menu item opens the list of computers: The item has no key | none | The window shows its own computer |
| `window`, A new build leaves the running app whole: changes no file that the running programs use | none | The running app reads a file of its build after an update |
| `window`, The app runs on macOS 14 and later: The check table of the design names no check for "The oldest macOS" and "The reasons are read" | The check table of the design part of `window` names both checks. | none: a row of the design |
| `window`, Several lines are pasted into a shell after a question: Which key presses `붙여넣기` in the paste question | Two keys answer it: Escape as the button that pastes nothing does, and Command with Return as the one that pastes does. (specs/window/spec.md:2011) | The user goes on with a key |
| `window`, A question ends with the holder that it was asked for: WHEN the window changes to another holder while a question is open THEN the question stays, and its answer acts on the other holder | When the window changes to another holder, an open question closes without an answer, and nothing that it asked about is carried out. (specs/window/spec.md:910) | The window changes while a question is open |
| `window`, Nothing is sent after a gap: WHEN the user pastes a text and presses Enter at once, the holder refuses the paste with `input-full`, and the program reads again before the Enter arrives, which was on its way when the refusal was sent THEN the program gets the Enter without the text | Each message of input names how many refusals with `input-full` its viewer has got for that terminal. (`holder`, requirement `Input that was on its way at a refusal is refused too`) | An Enter is on its way when the text before it is refused |
| `remote`, A device holds keys that do not leave it: a device key, with which the device proves itself, and an approval key, with which it signs statements | hanji makes a device key, with which the device proves itself, and an approval key, with which it signs statements. (specs/remote/spec.md:22) | The device proves itself and signs a statement |
| `remote`, A device holds keys that do not leave it: Both are held by the Secure Enclave of the computer | Both are held by the Secure Enclave of the computer (specs/remote/spec.md:22) | Remote access is set up |
| `remote`, A device holds keys that do not leave it: no operation of hanji gives out their private parts | no operation of hanji gives out their private parts (specs/remote/spec.md:22) | What hanji gives out is searched |
| `remote`, A device holds keys that do not leave it: WHEN a person sets up remote access on a computer THEN hanji writes a third private key, the channel key of line 808, into a file in a form that another computer can use | Its private part lies in a file that the user alone can read. Without the device key of the same device it opens no channel. (specs/remote/spec.md:49) | The file of the channel key is copied |
| `remote`, A computer without a Secure Enclave has no remote access: hanji refuses to set up remote access on a computer without a Secure Enclave, with the result `no secure enclave` | with the result `no secure enclave` (specs/remote/spec.md:80) | The computer has no Secure Enclave |
| `remote`, The app hands an act on trust to the holder of its own computer: The app gives each act on trust to the holder of the computer that it runs on, whichever holder its window shows | The app gives each act on trust to the holder of the computer that it runs on (specs/remote/spec.md:90) | Each act is handed over |
| `remote`, The app hands an act on trust to the holder of its own computer: over the second socket of the spec `holder` | over the second socket of the spec `holder`, whichever holder its window shows (specs/remote/spec.md:90) | Each act is handed over |
| `remote`, The app hands an act on trust to the holder of its own computer: The acts are these, and each carries what the table says | The acts are these: (specs/remote/spec.md:90) | Each act is handed over |
| `remote`, The app hands an act on trust to the holder of its own computer: which acts are signed and which are not (the column Signed) | \| Turning 다른 기기에서 열기 on \| Nothing more \| yes \| (specs/remote/spec.md:97) | Each act is handed over |
| `remote`, The signature of an act covers the number that the holder gave for it: A signed act carries the number that the holder gave for it | A signed act carries the number that the holder gave for it (specs/remote/spec.md:127) | A signed act comes without a number |
| `remote`, The signature of an act covers the number that the holder gave for it: a signature of the approval key of the computer of that holder | a signature of the approval key of the computer of that holder (specs/remote/spec.md:127) | The act is changed, or another computer signed it |
| `remote`, The signature of an act covers the number that the holder gave for it: a signature that covers the act and the number | that covers the act and the number (specs/remote/spec.md:127) | The act is changed, or another computer signed it |
| `remote`, A statement from another device is taken without a check of its number: A statement holds the number in itself | A statement holds the number in itself (specs/remote/spec.md:146) | A statement reaches another member |
| `remote`, An act on trust that fails its check is refused with a reason: `record not valid`: The record of the group to join founds that group and admits this device | The record of the group to join founds that group and admits this device (specs/remote/spec.md:163) | The record does not admit this computer |
| `remote`, An act on trust that fails its check is refused with a reason: `already in a group`: This device founds or joins its first group of that kind | This device founds or joins its first group of that kind (specs/remote/spec.md:164) | The group or the record does not take the statement |
| `remote`, An act on trust that fails its check is refused with a reason: `device was removed`: The device to approve was not removed from the group | was not removed from the group \| (specs/remote/spec.md:165) | The group or the record does not take the statement |
| `remote`, An act on trust that fails its check is refused with a reason: `group is full`, `record is full`: The statement fits into the bounds of a record | The statement fits into the bounds of a record (specs/remote/spec.md:167) | The group or the record does not take the statement |
| `remote`, An act on trust that fails its check is refused with a reason: with the first reason that fits | with the first reason that fits (specs/remote/spec.md:155) | Two other checks fail |
| `remote`, A person whose confirmation no longer counts is told so: It does not hand the act over again by itself | It does not hand the act over again by itself. (specs/remote/spec.md:238) | The person confirms after two minutes |
| `remote`, The app learns of trust and of channels from the holder of its own computer: the app gets the records of its groups, the list, whether the computer is open to other devices, the devices that are attached, and the members that have not told that they have a removal, when it connects | the members that have not told that they have a removal (specs/remote/spec.md:248) | The app is opened |
| `remote`, The app learns of trust and of channels from the holder of its own computer: and each of them again when it changes | It gets them when it connects, and each of them again when it changes. (specs/remote/spec.md:248) | Each of them changes |
| `remote`, The app learns of trust and of channels from the holder of its own computer: Over the second socket | Over the second socket the app gets from the holder of its own computer (specs/remote/spec.md:248) | The app is opened |
| `remote`, An act that widens or changes trust asks for a person at the computer: by Touch ID or by the password of the Mac | by Touch ID or by the password of the Mac (specs/remote/spec.md:277) | Something else answers the question |
| `remote`, An act that widens or changes trust asks for a person at the computer: The question names the act and the device it is about | The question names the act and the device it is about. (specs/remote/spec.md:277) | Each signed act is named |
| `remote`, The device key works without a person: WHEN a computer that is open to other devices started again, after a power cut or an update of the system, and its person has not signed in since THEN it does not connect to the relay, and no other device can reach it until somebody sits down at it | After a start of the computer this holds from the first sign-in of its person on, and until then no other device reaches the computer. (specs/remote/spec.md:327) | Nobody signed in since the start |
| `remote`, The approving device shows a code for one new device: 7 digits are a secret drawn at random | 7 digits are a secret drawn at random (specs/remote/spec.md:343) | Many codes are made |
| `remote`, The relay cannot test guesses at the secret digits: The secret digits of a code go to the relay in no form that lets it test a guess during the pairing | The last digit, which follows from them, does not go to the relay either. (specs/remote/spec.md:372) | Two genuine ends pair |
| `remote`, A code allows one attempt: The first device that enters the room of a code uses the code up, whatever comes of it | The first device that enters the room of a code uses the code up, whatever comes of it. (specs/remote/spec.md:401) | A device leaves the room before its proof |
| `remote`, A code allows one attempt: An attacker who controls the relay has at most one guess among 10,000,000 for each code | the approving device itself gives the code up after one proof that fails, whatever the relay does (specs/remote/spec.md:401) | The relay leads a second attempt to the approving device |
| `remote`, Failed codes stop the pairing for a while: a device shows no new code for 10 minutes | a device shows no new code for 10 minutes (specs/remote/spec.md:454) | The third code fails |
| `remote`, Failed codes stop the pairing for a while: WHEN a device in the room learns from the message of the approving device that its guess was wrong, and leaves without sending its own proof THEN the pairing ends as one whose other end left and not with `code did not match`, the count stays, and codes can be guessed at one after the other without the stop | A code whose other device left the room before its proof counts as one of them. (specs/remote/spec.md:454) | A device leaves each room before its proof |
| `remote`, What follows the proof of the code is between the two ends: What the two ends send can be read by these two ends alone | can be read and changed by these two ends alone (specs/remote/spec.md:491) | The relay learns the code after the pairing |
| `remote`, A new device proves that it holds its keys: The new device sends the public parts of its keys and its name, signed by its device key and by its approval key | The new device sends the public parts of its keys and its name, signed by its device key and by its approval key (specs/remote/spec.md:511) | One signature does not hold |
| `remote`, A new device proves that it holds its keys: refuses it unless both signatures hold, each for the use that the key is sent for | unless both signatures hold, each for the use that the key is sent for (specs/remote/spec.md:511) | One signature does not hold |
| `remote`, A person approves the device by its name: After the proofs the approving device shows the name of the new device and what it will be able to do | After the proofs the approving device shows the name of the new device and what it will be able to do (specs/remote/spec.md:530) | The device joins a personal group |
| `remote`, A person approves the device by its name: approves it only when the person presses 추가 and confirms the question of the system | approves it only when the person presses 추가 and confirms the question of the system (specs/remote/spec.md:530) | The person presses 추가 and cancels the question |
| `remote`, A person approves the device by its name: WHEN somebody who saw the code enters it before the device of the person does, and sends the name of that device THEN the approving device shows the name that the person expects and nothing by which the two could be told apart, and the person approves the device of the stranger | A name is what a device or the sign-in says, and no trust follows from it. (specs/remote/spec.md:617) | Somebody else entered the code |
| `remote`, The new device checks the record it is given: WHEN a person was led to type a code that a stranger sent THEN the new device asks for the confirmation without naming the group and the approving device, and names them only after it joined the group of the stranger | Before that question the screen names the group and the approving device (specs/remote/spec.md:634) | The code came from a stranger |
| `remote`, A device founds a group: one statement, whose digest is the identity of the group | whose digest is the identity of the group (specs/remote/spec.md:699) | An organisation group is founded |
| `remote`, A device is in at most one group of a kind: A device is a member of at most one personal group and one organisation group | A device is a member of at most one personal group and one organisation group. (specs/remote/spec.md:714) | The device already has a group of that kind |
| `remote`, The same statements give the same members: The members of a group follow from the set of its statements and the present time alone | follow from the set of its statements and the present time alone (specs/remote/spec.md:728) | Something else than the statements differs |
| `remote`, A statement that does not verify changes nothing: and may sign it | is signed by the approval key of a device that was approved in that group and may sign it (specs/remote/spec.md:748) | The statement fails a check |
| `remote`, A statement that does not verify changes nothing: WHEN an approval arrives before the statement that approved its signer THEN the device drops it, because its record does not know the signer yet, and does not take it when the missing statement arrives | It waits outside the record, and is judged again when the record grows. (specs/remote/spec.md:757) | An approval arrives before the approval of its signer |
| `remote`, A statement of an unknown kind asks for a newer version: WHEN the relay sends a statement of an unknown kind whose signature does not hold THEN the device says that a newer version of hanji is needed | It says so only when the signature holds and the signer was approved in the group. (specs/remote/spec.md:772) | The relay makes up a statement of an unknown kind |
| `remote`, An administrator makes another administrator: WHEN a member of an organisation group that is no administrator signs a statement that makes itself or another member an administrator THEN the other devices take it, and the approvals of that member count from then on | Only a statement that an administrator signed does so. (specs/remote/spec.md:806) | A member makes itself an administrator |
| `remote`, A removed device does not come back by its old keys: never a member of that group again by the same keys, whatever statements arrive before or after the removal | is never a member of that group again by the same keys, whatever statements arrive before or after the removal (specs/remote/spec.md:858) | The removed device is renewed or made an administrator |
| `remote`, An approval by a removed device counts only when the removal keeps it: A removal names the approvals, renewals and administrators of the removed device that stay valid | A removal names the approvals, renewals and administrators of the removed device that stay valid (specs/remote/spec.md:898) | The removal keeps a renewal and an administrator |
| `remote`, An approval by a removed device counts only when the removal keeps it: WHEN a thief approved a first device at the lost device, that first device approved a second one, and the lost device is removed with nothing kept THEN the first device is no member and the second one stays a member, because the removed device did not sign its approval | so an approval that no longer counts takes with it every approval, renewal and administrator that rests on it (specs/remote/spec.md:898) | A device that the thief let in let in another one |
| `remote`, The screen of a removal lists what the removed device let in: WHEN an administrator is removed that renewed places and made administrators THEN the screen lists none of these, and the renewals and administrators fall without the person having seen it | It lists the places that it renewed and the administrators that it made in the same way (specs/remote/spec.md:937) | The removed device was an administrator |
| `remote`, A place in an organisation group ends after ninety days: an administrator renews it for 90 days from the renewal | an administrator renews it for 90 days from the renewal (specs/remote/spec.md:967) | A member renews its own place |
| `remote`, A record is bounded: a record takes approvals and renewals up to 768 statements | and a record takes approvals, renewals and the making of administrators up to 768 statements (specs/remote/spec.md:998) | A device is approved into a long record |
| `remote`, Statements travel by the relay and by every channel: A device gives the statements that it holds to the relay when it connects | A device gives the statements that it holds to the relay when it connects (specs/remote/spec.md:1041) | A device brings what another one signed |
| `remote`, A computer is open to other devices only after its person turned that on: Being a member lets a device open others | Being a member lets a device open others and does not open it. (specs/remote/spec.md:1111) | A computer that is not open opens another one |
| `remote`, A computer is open to other devices only after its person turned that on: WHEN a person removes a lost device at a computer on which 다른 기기에서 열기 is off THEN the removal stays at that computer, because its holder has no connection to the relay, and the other computers go on letting the lost device in | the holder hands the removal to the relay at once, also where 다른 기기에서 열기 is off (specs/remote/spec.md:1068) | The removal is made where 다른 기기에서 열기 is off |
| `remote`, The holder alone decides which device opens a shell: The holder lets a device in by the records and the list that it keeps itself, whose signatures it checked | by the records and the list that it keeps itself, whose signatures it checked (specs/remote/spec.md:1154) | Another program wrote a device into the files |
| `remote`, The holder alone decides which device opens a shell: No word of the relay or of the sign-in adds a device | No word of the relay or of the sign-in adds a device. (specs/remote/spec.md:1154) | The relay announces a device as a member |
| `remote`, A device that is no longer let in loses its open channels: The terminals and the other viewers go on | The terminals and the other viewers go on. (specs/remote/spec.md:1228) | The last way of an attached device ends |
| `remote`, A computer shows who is attached from another device: While a viewer on another device is attached, the app on the computer shows the name of that device | While a viewer on another device is attached, the app on the computer shows the name of that device. (specs/remote/spec.md:1246) | A device is attached for an hour and leaves |
| `remote`, A computer shows who is attached from another device: WHEN 집 맥북 has ended its channel THEN the app on the computer goes on showing "집 맥북에서 보고 있어요" | The name is gone within 1 second after its channel ended. (specs/remote/spec.md:1246) | A device is attached for an hour and leaves |
| `remote`, Both ends prove themselves before the viewer protocol begins: each end proved to the other that it holds the private parts of the two keys under which the record names it | that it holds the private parts of the two keys under which the record names it (specs/remote/spec.md:1277) | The answering end lacks one of the two keys |
| `remote`, Both ends prove themselves before the viewer protocol begins: for this one channel | A channel opens after each end proved to the other, for this one channel (specs/remote/spec.md:1277) | An answer is replayed |
| `remote`, Both ends prove themselves before the viewer protocol begins: its channel key, a key that hanji makes for channels alone | hanji also makes a channel key, which it uses for channels alone. (specs/remote/spec.md:49) | The channel key is made |
| `remote`, A channel is bound to what it was opened for: The proofs of a channel hold for one version of the channel; when the two ends differ in it no channel opens | The proofs of a channel hold for one version of the channel (specs/remote/spec.md:1316) | The relay changes the version in the request |
| `remote`, An opening that does not finish is given up: A holder gives up an opening that is not proven within 10 seconds | A holder gives up an opening that is not proven within 10 seconds. (specs/remote/spec.md:1341) | The other end goes on without a proof |
| `remote`, An opening that does not finish is given up: WHEN the holder answers the first message of an opening and nothing after it THEN the asking viewer waits without an end and says nothing to the person | So does the viewer that asked, and the app then says the text for a computer that is not connected. (specs/remote/spec.md:1341) | The holder stops answering |
| `remote`, A frame that does not authenticate ends the channel and changes nothing else: Each end takes the frames of a channel only whole, unchanged, once and in the order in which they were sent | Each end takes the frames of a channel only whole, unchanged, once and in the order in which they were sent. (specs/remote/spec.md:1375) | A frame of output is changed or cut short |
| `remote`, A frame that does not authenticate ends the channel and changes nothing else: the viewer opens a new one | and ends the channel, and the viewer opens a new one (specs/remote/spec.md:1375) | A frame is repeated |
| `remote`, The keys of a channel are replaced while it is open: Each direction of a channel replaces its key after every 1,000 frames | Each direction of a channel replaces its key after every 1,000 frames (specs/remote/spec.md:1424) | Ten thousand frames pass |
| `remote`, A channel ends after a day: the viewer opens a new one with new keys | the viewer opens a new one with new keys and a new check of the holder (specs/remote/spec.md:1439) | The new channel is checked anew |
| `remote`, A channel ends after a day: and a new check of the holder | the viewer opens a new one with new keys and a new check of the holder (specs/remote/spec.md:1439) | The new channel is checked anew |
| `remote`, The end of a channel is told, and a cut is no end: An end that closes a channel says so with a reason inside the channel | An end that closes a channel says so with a reason inside the channel. (specs/remote/spec.md:1458) | The viewer ends the channel |
| `remote`, A slow viewer does not fill the memory of the relay or of the holder: An end has at most 256 KiB in a channel that the other end has not acknowledged, and sends nothing more until an acknowledgement arrives | An end has at most 256 KiB in a channel that the other end has not acknowledged (specs/remote/spec.md:1496) | A viewer sends a long paste |
| `remote`, Input is not held: WHEN a person drags the mouse in a program that takes its movements, and more than 200 of them arrive within a second THEN the viewer sends each at once in a frame of its own, and the relay closes its connection with `too many frames` (line 1194) | Input that comes faster than the bound of the connection allows goes in fewer frames, complete and in order. (specs/remote/spec.md:1539) | The mouse is dragged in a program that takes its movements |
| `remote`, A connection that went silent is noticed: An end that received no authenticated frame for 45 seconds treats the channel as cut | An end that received no authenticated frame for 45 seconds treats the channel as cut. (specs/remote/spec.md:1553) | A holder hears nothing from a viewer |
| `remote`, A computer that the window left has no channel: When it changed from another device to a computer that the person chose, the channel to that device ends | When it changed from another device to a computer that the person chose, the channel to that device ends (specs/remote/spec.md:1624) | The person changes from one device to another |
| `remote`, A laptop with a closed lid sleeps also while a device is attached: An attached viewer does not keep a laptop awake whose lid is closed | An attached viewer does not keep a laptop awake whose lid is closed. (specs/remote/spec.md:1661) | Nothing but an attached device could keep the laptop awake |
| `remote`, A connecting device proves its key to the relay: the device signed, with its device key, a challenge that the relay drew for this connection | the device signed, with its device key, a challenge that the relay drew for this connection (specs/remote/spec.md:1722) | Another key signed the challenge |
| `remote`, The relay closes a connection that does not prove itself in time: WHEN a new device, which is no member yet and has nothing to prove to the relay, waits in a pairing room for the person to approve it THEN the relay closes its connection after 15 seconds, and no pairing in which the person takes longer ever ends well | A connection to a pairing room has the bounds of the room alone. (specs/remote/spec.md:1771) | A new device waits in a pairing room |
| `remote`, A second connection takes the place of the first only after its proof: A device has at most one connection as a holder and one as a viewer in a group | A device has at most one connection as a holder and one as a viewer in a group. (specs/remote/spec.md:1785) | Two copies of the app run on one device |
| `remote`, What the relay can learn is limited: The relay learns the network addresses, the records with the public keys and the names, which device has a channel to which, when, and the sizes and times of the frames, and nothing beyond these | The relay learns the network addresses of the devices, the records with the public keys and the names of the devices in them, which device has a channel to which, when, and the sizes and times of the frames. (specs/remote/spec.md:1838) | A session passes through the relay |
| `remote`, What the relay can learn is limited: It learns no typed text, no output, no name or folder of a tab, no code of a pairing and no private key | no code of a pairing and no private key (specs/remote/spec.md:1838) | A session passes through the relay |
| `remote`, The relay closes a connection that sends too much: WHEN three viewers on other devices are attached to one holder while its terminals print much, so that the one connection of the holder carries more than 200 frames within a second THEN the relay closes the connection of the holder with `too many frames`, and all three viewers are cut, again after each reconnection | A device sends at most 100 frames a second over one connection to the relay, summed over its channels, and has at most 100 frames on the way that were not acknowledged. (specs/remote/spec.md:1883) | Sixteen viewers are attached to one holder |
| `remote`, The relay closes a connection that sends too much: WHEN a person pastes 20 MB over a fast line, where the acknowledgements return within a few milliseconds THEN the viewer sends more than 200 frames within a second, the relay closes its connection, and the paste stops in the middle | What would go above it waits, and is joined into fewer frames where it can be. (specs/remote/spec.md:1883) | A person pastes much over a fast line |
| `remote`, The relay bounds the attempts to get in: WHEN the relay cuts all its connections, and an organisation group of 64 devices, some with a holder and a viewer, connects again within the same minute THEN the connections after the sixtieth are refused with `too many attempts`, and count as failures that make their waits longer | A connection that proved itself does not count among the 60, so that a full group comes back after a cut. (specs/remote/spec.md:1904) | A full group comes back after a cut |
| `remote`, A device talks to the genuine relay alone: and offers no way to go on without it | and offers no way to go on without it (specs/remote/spec.md:1971) | The certificate is not trusted |
| `remote`, A cut connection comes back by itself: draws each wait at random between half of the longest wait and the whole | and draws each wait at random between half of the longest wait and the whole (specs/remote/spec.md:1986) | Many devices wait |
| `remote`, A change that can bring the connection back starts an attempt at once: and sets the wait back to the first | and sets the wait back to the first, when the computer wakes (specs/remote/spec.md:2029) | The attempt at once fails |
| `remote`, A new version of the holder takes the devices along: each viewer on another device gets `closing` with `handed-over` as every viewer does, and its channel ends | each viewer on another device gets `closing` with `handed-over` as every viewer does, and its channel ends (specs/remote/spec.md:2072) | The holder is updated while a device is attached |
| `remote`, Input is sent once or not at all: WHEN a person types a command, the channel opens again in the middle of it, and the person presses the return key THEN the terminal gets the second half of the command alone and runs it, and nothing tells the person that the first half was dropped | When a person typed or pasted into a terminal during the cut, the app asks the person after the reconnection to look at the present screen first. (specs/remote/spec.md:2083) | The channel opens in the middle of a command |
| `remote`, A person gets back in at the computer that holds the shells: WHEN somebody who has the lost laptop and its password removes the computer at work from the group before the person sits at it THEN the computer at work is no member, and the person can neither remove the laptop nor approve a new one there | A computer that was itself removed from its group keeps its terminals, and its person sets up remote access anew there and founds a new group. (specs/remote/spec.md:2126) | Whoever has the lost laptop removed the computer at work |
| `remote`, The sign-in narrows and never widens: hanji asks the sign-in two things: which person and which organisation a device key belongs to, and which groups the relay takes | hanji asks the sign-in two things (specs/remote/spec.md:2157) | What hanji asks is read |
| `remote`, The sign-in narrows and never widens: The answers change what the relay takes and the names that the app shows | The answers change what the relay takes and the names that the app shows. (specs/remote/spec.md:2157) | The sign-in names the person of a device |
| `remote`, The sign-in narrows and never widens: They add no device to a record and none to the list of a computer | They add no device to a record and none to the list of a computer. (specs/remote/spec.md:2157) | The sign-in says that a device was let in |
| `remote`, The sign-in narrows and never widens: WHEN the sign-in says that the device of a stranger in the organisation group belongs to 지수, and the person of a computer wants to let 지수 in THEN the app shows the stranger's device under the name of 지수 in the list and in the question of the system, and the person lets it in | show beside the name the digits of that device (specs/remote/spec.md:617) | The sign-in gives a name |
| `remote`, What happens to trust and to channels is logged on the computer: a log of access that its user alone can read | The holder of each computer writes into a log of access that its user alone can read (specs/remote/spec.md:2198) | Another user opens the log of access |
| `remote`, What happens to trust and to channels is logged on the computer: apart from the log of the spec `holder`, so that neither pushes the lines of the other out | apart from the log of the spec `holder`, so that neither pushes the lines of the other out (specs/remote/spec.md:2198) | The log of the holder is filled |
| `remote`, What happens to trust and to channels is logged on the computer: each statement that it took in | each statement that it took in (specs/remote/spec.md:2198) | A device is paired, let in, attached and refused |
| `remote`, What happens to trust and to channels is logged on the computer: the start and the result of each pairing, which the app tells it over the second socket | the start and the result of each pairing, which the app tells it over the second socket (specs/remote/spec.md:2198) | A device is paired, let in, attached and refused |
| `remote`, Refusals that repeat become one line: Refusals that repeat within a minute for one device and one reason become one line | Refusals that repeat within a minute for one device and one reason become one line of the log of access with their count. (specs/remote/spec.md:2223) | Two devices are refused, and one for two reasons |
| `remote`, The log of access holds nothing of what passes: holds no input, no output, no title and no folder of a terminal, no code of a pairing, no private key, no key of a channel, no signature and no challenge | The log of access holds no input, no output, no title and no folder of a terminal, no code of a pairing, no private key, no key of a channel, no signature and no challenge, in an error too. (specs/remote/spec.md:2242) | The log is read after failures |
| `window`, The app takes at most 40 MB beside its surfaces: "the app takes at most 40 MB and the size of two surfaces of the window" was shown at two sizes of a window at scale 2 alone, which an app with three surfaces passes. | none | A large window; A window at scale 1 |
| `window`, Hanji.app holds its four programs: "`hanji` is the program that macOS starts", "that has the window" and "`hanji-app` is the program that it starts" had no scenario in this requirement. | none | The programs of an opened bundle |
| `window`, Hanji.app holds its four programs: "`hanji-enclave` is the program that reaches the Secure Enclave" had no scenario. | none | The keys are made through the program of the enclave |
| `window`, Hanji.app holds its four programs: "When one of `hanji` and `hanji-app` ends, the other ends" was shown for the end of `hanji-app` alone, and without a time. | When one of the two ends, the other ends within 1 s. | The program of the window ends; The program that decides ends |
| `window`, A window without a holder says why: "in the place of the terminals": the scenarios for a missing program named no place. | none | The program of the holder is missing; The program of the app is missing |
| `window`, A window without a holder says why: The button "tries again" was shown for a holder that can be started again alone. | none | The user tries again, which names four causes. A press after `version-not-common` that succeeds is not named: a new build is used from the next start (requirement `A new build leaves the running app whole`), so that press ends as A try fails with another result shows |
| `window`, Permissions outlive a build: "a certificate of our own" had no scenario: eight signatures with the personal certificate of a developer passed. | The four programs of the bundle are signed with a certificate of our own, which no authority issued. | The signatures of two builds |
| `window`, Permissions outlive a build: "macOS does not ask again for a permission that the user gave" was shown for the Documents folder alone. | none | The second build, which names the Documents folder and the microphone. The other permissions are not named |
| `tabs`, An opening that fails leaves no tab: "the tabs stay as they were" (missing: in part: which tabs they are, their order and their names; the scenarios named their number alone) | none | The folder is gone |
| `tabs`, A tab without a given name is named after its agent: "the title that the program of its agent terminal set last" (missing: in part: a second title that differs in more than its symbol) | none | The agent sets another title |
| `tabs`, A tab without a given name is named after its agent: "without the symbols and spaces at its start" (missing: in part: a symbol after the start, such as `Fix a + b`) | none | A title holds a symbol after its start |
| `tabs`, A tab without a given name is named after its agent: "until the next program sets one" (missing: no scenario: the agent that was started again set no title) | none | The agent that was started again sets a title |
| `tabs`, A name that shows as nothing counts as empty: a given name that holds "nothing but spaces and characters without a visible form" (missing: in part: spaces alone, and spaces mixed with such characters) | none | A person gives a name that cannot be seen |
| `tabs`, A name that shows as nothing counts as empty: a title that holds "nothing but spaces and characters without a visible form" (missing: in part: spaces alone, and spaces mixed with such characters) | none | An agent sets a title that cannot be seen |
| `tabs`, A tab stays when its agent ends by itself: "in a box over it, which has the place and the size of the box that a drawer shows when its shell failed" (missing: in part: the size) | none | The person leaves the agent |
| `tabs`, Looking at a tab marks its done as seen: "stay until the agent reports something else" (missing: in part: a `blocked` or an `error` that goes at another report) | none | A waiting agent goes on |
| `tabs`, The default keys act on tabs: "these keys act as the table says" (missing: in part: `cmd+t`, `cmd+1` to `cmd+8` on a place that has a tab, `cmd+shift+r`, `cmd+j`, `cmd+shift+j` and `cmd+w`) | none | A new tab is asked for + A place is pressed + A new name is asked for + The drawer is asked for twice + The other terminal is asked for + The key to close is pressed twice |
| `tabs`, The holder learns the session of an agent from the agent: "a session is 1 to 128 letters and digits of ASCII, `-` and `_`" (missing: in part: a session with 128 characters, a capital letter, a `-` inside or a `_`) | none | The session has 128 characters |
| `remote`, An act is shown as done only after the holder took it: "shows an act on trust as done after the holder answered `accepted`" (missing: a holder that answers `accepted`) | none | The holder takes the act |
| `remote`, Failed codes stop the pairing for a while: "for 10 minutes" (missing: that a code can be made again after them) | none | The third code fails |
| `remote`, Failed codes stop the pairing for a while: "neither counts nor breaks the row" (missing: that such a code does not count) | none | A code that nobody entered comes in between |
| `remote`, Failed codes stop the pairing for a while: "The row and the 10 minutes go on when the app is started again" (missing: the row, with a restart after one or two failed codes) | none | The app is started again after two failed codes |
| `remote`, What follows the proof of the code is between the two ends: "can be read and changed by these two ends alone" (missing: a change of the message with which the new device tells that it joined) | none | The relay changes the message that tells the joining |
| `remote`, A name has 1 to 64 characters: "Characters are counted as a reader counts them (grapheme clusters)" (missing: a name of at most 64 clusters and more than 64 code points that is taken) | none | A character of the name is made of two |
| `remote`, A name has 1 to 64 characters: "The name of an organisation group keeps the same bounds" (missing: the 1,024 bytes, and the character that can be seen) | none | An organisation gets a name outside the bounds + The name of an organisation takes many bytes |
| `remote`, A device that was approved and did not join is shown: "Until the new device told that it joined" (missing: that the mark goes away then) | none | The device joins with a new code |
| `remote`, A device that was approved and did not join is shown: "says that a new code finishes the pairing" (missing: the text at the approving device; the scenario named that of the new device) | none | The pairing is cut after the approval |
| `remote`, A device that was approved and did not join is shown: "This also holds after the app was started again" (missing: the text on the new code, and the offer to remove) | none | The app is started again before the new device joined |
| `remote`, A statement that does not verify changes nothing: "It is dropped" (missing: a device that keeps such a statement outside the record, or passes it on, passes) | none | A statement that fails its check is dropped |
| `remote`, An approval by a removed device counts only when the removal keeps it: "takes with it every approval, renewal and administrator that rests on it" (missing: a renewal and an administrator that a device further down the chain signed) | none | The removal takes a further administrator with it |
| `remote`, A place in an organisation group ends after ninety days: "counted by the clock of the computer that judges" (missing: a computer that takes the time from the relay passes) | none | The relay names another time |
| `remote`, A place in an organisation group ends after ninety days: "the newest statement of an administrator that counts in the record" (missing: that a statement of another member, or one that does not count, leaves the clock alone) | none | Only statements of an administrator that count move the clock |
| `remote`, The end of a channel is told, and a cut is no end: "After an end for the age of the channel, for a handover or for a frame that failed its check, the viewer opens a new channel by itself" (missing: no scenario of this requirement for any of the three) | none | The channel ends for its age, for a handover or for a faulty frame |
| `remote`, A slow viewer does not fill the memory of the relay or of the holder: "What is already on the way is shown before anything newer" (missing: a viewer that skips the old output passes) | none | A person interrupts a program on a slow line |
| `remote`, A connecting device proves its key to the relay: "within the bounds of a record in the place of those before a proof" (missing: a device that brings more than 8 KiB, or more than a record takes) | none | The statements that a device brings are many |
| `remote`, A connecting device proves its key to the relay: "gives it these and its own removal" (missing: that the relay gives back the removals that the device signed itself) | none | A removed device brings a removal that it signed |
| `remote`, The relay closes a connection that does not prove itself in time: the bound "of 8 KiB before a proof" holds "for a connection to the place of a group" (missing: no scenario of this requirement) | none | More than 8 KiB come without a proof |
| `remote`, The relay closes a connection that does not prove itself in time: "A connection to a pairing room has the bounds of the room" (missing: its time and its 8 MiB) | none | A pairing room reaches its bounds |
| `remote`, A cut connection comes back by itself: "doubles the longest wait after each failure" (missing: waits that grow threefold pass) | none | Attempt after attempt fails |
| `remote`, A change that can bring the connection back starts an attempt at once: "sets the wait back to the first" (missing: the wake, and the change of the network) | none | The attempt at once fails |
| `remote`, A change that can bring the connection back starts an attempt at once: "and the waits go on" (missing: no scenario after a change of the network that starts no attempt) | none | The network changes right after an attempt |
| `remote`, The app says since when another computer is cut off: "When the other computer or the relay refuses the reconnection with a reason, the notice says that reason" (missing: a refusal by the relay) | none | The relay refuses the reconnection |
| `window`, A family that is not installed is told in a notice: "appears once for each configuration that comes into force" (missing: in part: a second configuration that comes into force and lacks the same family) | none | Another configuration names the same font |
| `window`, The glyphs kept take at most 20 MB: "The bitmaps of glyphs that macOS keeps for itself are not among them, and count in the memory of the app" (missing: no scenario) | none | The app gives up the glyphs it kept |
| `window`, Nodes share the room of the node around them: "What is left over goes to the children with a share, in proportion to their shares" (missing: in part: a child that has both a size and a share) | none | A size and a share |
| `window`, A shortcut is matched by the Latin letter of its key: "a Latin letter, a digit or a sign, also while the input source is Korean" (missing: in part: a digit, and a key with Option that goes to the program as Alt) | none | A bound digit in Korean + Option in Korean |
| `window`, A shortcut is matched by the Latin letter of its key: "and otherwise the one that it gives with Command" (missing: in part: Option) | none | Option in Korean |
| `window`, A shortcut is matched by the Latin letter of its key: "Under a Latin input source this is the letter of that layout" (missing: in part: Control and Option) | none | Control and Option in another Latin layout |
| `window`, modifyOtherKeys gives a key with its modifier: "While the level of `modifyOtherKeys`, which the spec `engine` keeps, is 2 and the kitty flags are 0" (missing: in part: level 0 with the flags 0) | none | The level goes back to 0 |
| `window`, The app holds only the rows near the view: "or points at an address with `cmd` held" (missing: in part: an address that is pointed at and not clicked) | none | The pointer rests on an address that begins above the kept rows |
| `window`, The app holds only the rows near the view: "nothing is selected, copied or opened" (missing: in part: that nothing is selected, and a line) | none | The rows above do not come |
| `window`, The app holds only the rows near the view: "The app keeps no row of a terminal that is not shown" (missing: in part: a closed drawer) | none | The drawer is not shown any more |
| `window`, Hanji.app holds its four programs: "runs only while it answers a request" (missing: in part: a later signature for a connection or an approval) | none | A signature is made through the program of the enclave |
| `window`, The drawer has whole rows: WHEN a description puts the agent terminal and the drawer beside each other in one row THEN the window shows the drawer at the right | "A tab is an agent with a shell drawer under it" (proposal.md:16). The description puts the drawer under the agent terminal: both are children of one column, and the drawer comes after the agent terminal. (specs/window/spec.md:520) In another place it is an error of the kind `not-allowed-here`. (specs/lisp/spec.md:1897) | The drawer is beside the agent terminal + The drawer in another place than under the agent terminal, in `lisp` |
| `lisp`, A table holds values under names: "A name is a symbol that starts with a colon, and another value in its place is an error of the kind `type`" (missing: a symbol without a colon, such as `(get t 'a)`, and a wrong name given to `get` or `has?`) | none | A symbol without a colon as a name |
| `lisp`, The functions on values carry the names of Scheme: "and no other function that acts on values alone" (missing: in part: the scenario named `string-copy` alone) | none | The functions on values are those of the table |
| `lisp`, The Lisp reaches nothing but the operations: No name "reads or writes a file, opens a connection, starts a program, reads a variable of the environment, reads a clock or gives a random number" (missing: in part: the environment, the clock, a random number, and a connection to a program of this computer) | none | What the names reach + The environment, the time and chance change no result |
| `lisp`, The Lisp reaches nothing but the operations: "The exceptions are" the names after which the holder starts a program (missing: that no other name does. The sentence left out `select-tab` and `close-tab`, after which the agent of a tab that is `off` is started, and now names them) | none | The names after which the holder starts a program |
| `lisp`, The Lisp reaches nothing but the operations: "the app keeps the number of that tab in a file of its own" (missing: no scenario) | none | The number of the shown tab is kept |
| `lisp`, An error names its place and what was expected: "The kinds are `read`, `file`" and those after them (missing: in part: the scenarios named `type`, `raised` and `internal` alone) | none | The word of each other kind |
| `lisp`, Nested calls end at a depth of 10,000: "A call of a function such as `map`, `fold` or `sort`, which waits for the function that it was given, adds one" (missing: in part: `fold` and `sort`) | none | The depth inside `fold` and `sort` |
| `lisp`, A value that leaves the Lisp nests at most 64 deep: "Inside the Lisp a deeper value can be made, compared and dropped" (missing: in part: the dropping) | none | Two deep values are compared |
| `lisp`, The view is one table: "It means a tab of the computer in `:device` and of no other" (missing: no scenario of this requirement) | none | Two computers have a tab with the same number |
| `lisp`, An operation on tabs asks the holder and gives its answer: "each property that is left out taken from the options" (missing: in part: the resume command of the options when `:command` is left out too) | none | A tab is opened and named |
| `lisp`, Options set what is not drawn by a part: "`:block`, `:bar` or `:underline`, while a program sets none" (missing: in part: that the shape that a program sets wins) | none | A program sets the shape of its cursor |
| `lisp`, A node is made by a function of its kind: "The properties come first, each a name and a value" (missing: a property after a child of `row`, `column` or `scroll`, and a property without a value) | none | A property after a child + A property without a value |
| `lisp`, A node is made by a function of its kind: the column "Nodes" of the table (missing: in part: `:background` or a border on another node than `row`, `:gap` or `:align` on `column` or `scroll`, `:radius` on `column`, `:on-click` or `:hover-background` on `column` or `text`, `:label` on `column`, `text` or `turning-sign`) | none | The background and the edges of the other nodes + The children of a column and of a scroll + The other nodes that are used |
| `lisp`, A tree has a limit of size: "Passing one is an error of the kind `value` that gives the limit" (missing: in part: the kind) | none | Too many nodes |
| `lisp`, A configuration works when it loads and draws: each of its parts "builds once with the present view" (missing: in part: a configuration whose part fails only with another view and which comes into force) | none | A part that would fail with another view |
| `lisp`, The default window has the agent list at the left: "at the left of the terminals of the shown tab" (missing: in part: the open drawer) | none | The window without a configuration of the user |
| `lisp`, `hanji check` tells whether a configuration works: "Without an `init.scm` it says that the default configuration is used and ends with 0" (missing: in part: a given folder that exists and holds no `init.scm`) | none | There is no configuration to check |
| `lisp`, `hanji check` tells whether a configuration works: "with 2 when it was called wrongly" (missing: in part: an unknown option, and two folders) | none | The check is called with a wrong word |
| `lisp`, The check gives its result to a program: "prints one JSON object with `version`, `works`, `files` and `errors`" (missing: in part: what the standard output holds for a wrong call) | none | A program calls the check wrongly |
| `lisp`, `hanji format` writes the files that it is given: "or all `.scm` files of the configuration when none is given" (missing: in part: a file in a folder below, such as `look/list.scm`, and one that no file loads) | none | A file in a folder and one that nothing loads |
| `lisp`, The default window has the agent list at the left: WHEN tabs have different folders THEN the default tab bar groups their buttons under a heading for each folder | "No grouping above the tab." (proposal.md:15). The default tab bar holds one button for each tab, with the name of the tab, in the order of the tabs and without a heading, and after them the button `새 탭`. (specs/lisp/spec.md:2582) | The buttons of the default tab bar |
| `holder`, A program that outlived a failed holder is ended by the next one: that holder ends it "with SIGKILL" (missing: in part: the agent of the scenario ignored SIGHUP alone, so a SIGTERM passed too) | none | An agent ignores the hang-up |
| `holder`, A program that outlived a failed holder is ended by the next one: "which the holder before wrote with its records before it answered the start" (missing: a holder that is killed right after the answer to a start) | none | The holder is killed at the answer to a start |
| `holder`, A fault in one engine keeps its program: "When the new engine fails within 10 seconds too, the terminal gets a further one" (missing: a failure near the 10 seconds) | none | The new engine fails some seconds later |
| `holder`, An act that was accepted is on disk: an act that gives trust "gets `act-refused`" (missing: turning 다른 기기에서 열기 on, and the 1 second after which a write counts as not returned) | none | 다른 기기에서 열기 is turned on while the disk does not take the change |
| `holder`, An act that was accepted is on disk: "An act that takes trust away is in force in the running holder at once all the same" (missing: turning 다른 기기에서 열기 off, and a write that has not returned) | none | 다른 기기에서 열기 is turned off while a write does not return |
| `holder`, A viewer sends these messages: the table (missing: in part: a first message with `take-over`, and a `start report` that says why the program does not run) | none | hanji reports why a program does not run + A new version is asked to take over |
| `holder`, A viewer sends these messages: "A sequence number also names the engine that gave it" (missing: no scenario of this requirement) | none | A terminal gets another engine |
| `holder`, The holder sends these messages: the table (missing: in part: `answer` with the folder, the program or the work that would stop, and `records` with `saved` and with `set-aside`) | none | A refusal names what it is about + The records are set aside and saved later |
| `holder`, The holder sends these messages: "every status record that its engine holds, in the order in which they were reported last" (missing: in part: more than one status) | none | An agent reports for itself and for a helper |
| `holder`, The holder sends these messages: "on the main screen, the number of the first row and that of the oldest row that is kept" (missing: in part: the alternate screen) | none | A program goes to the alternate screen |
| `holder`, The holder sends these messages: "`ended` with a status or a signal" (missing: in part: a signal) | none | A terminal goes through its states |
| `holder`, Each change of the tabs has a request: what each request carries (missing: in part: the resume command, whether a tab is wanted only when there is none, and whether a person confirmed a `close`) | none | An opening carries a resume command + A tab is wanted only when there is none + A person confirmed a close |
| `holder`, A screen says which rows of the terminal it shows: "as the engine gave them with the read that the message was made from" (missing: in part: the numbering and the number of the oldest row while a program prints) | none | The program prints while its first rows are dropped |
| `holder`, A command that stops itself goes on: "A program that a shell started is left to that shell" (missing: no scenario of this requirement) | none | Ctrl-Z reaches a program of a shell |
| `holder`, A size that a terminal cannot take changes nothing: "and that viewer decides from then on" (missing: no scenario) | none | The first viewer gets another room after the second one was refused |
| `holder`, No key is lost or doubled in a handover: "sends each message after that count once more" (missing: in part: a request, such as `name` or `read history`) | none | Requests were on their way at the handover |
| `holder`, A holder that the user switched off stays off: WHEN the item is off and a holder with running agents still runs THEN the app gets `holder-switched-off` and shows none of its terminals | "The app attaches to it, so the agents outlive the window" (proposal.md:18). When a holder still runs with the switch off, the app attaches to it, and the switch stays off. (specs/holder/spec.md:110) | A holder runs while the switch is off |
| `holder`, Records that cannot be saved are told: WHEN a write that had not returned lands after a later write succeeded and `saved` was told THEN the disk holds the older tabs | "The tabs of the last time are there when the app starts." (proposal.md:17). One write of the records is under way at a time: while one has not returned, no other begins, and when it returns the holder writes at once what changed since it began. (specs/holder/spec.md:2622) | A tab changes while a write is under way |
| `holder`, Records that cannot be saved are told: WHEN the holder ends while the records are not saved THEN the next holder has the tabs of the last write | "The tabs of the last time are there when the app starts." (proposal.md:17). No holder can keep it while the disk takes no write, so the spec bounds what is lost: When the holder ends while its viewers have `not-saved`, the next one has the records of the last write that succeeded, and what was opened, closed or changed since that write is lost. (specs/holder/spec.md:2622) | The holder ends while the records cannot be saved |
| `engine`, A character is repeated: each repetition has "the link that is open then" (missing: no scenario) | none | A link began |
| `engine`, The cursor is saved and restored: "stays saved until the next one or a reset" (missing: in part: no scenario of this requirement saved twice on one screen or reset) | none | It is saved a second time + A reset comes after it was saved |
| `engine`, The cursor is saved and restored: "One that was saved in row 1, column 1 with the default look is a saved one too" (missing: no scenario) | none | It was saved in the first place |
| `engine`, The cursor is saved and restored: "After a change of the size, the saved cursor of the main screen is at the same character or the same cell of its line" (missing: a cursor that is saved on a character without a pending wrap, and whose line is wrapped again) | none | Its line is wrapped again |
| `engine`, The cursor is saved and restored: "and keeps the wrap when it is in the last column again" (missing: no scenario) | none | Its line is wrapped again after it was saved with a pending wrap |
| `engine`, The cursor is saved and restored: "One behind the text of its row stays in its column of the row in which that text begins" (missing: in part: another column than the last) | none | It was saved behind the text of its row |
| `engine`, The cursor is saved and restored: "One in a marked prompt that is emptied stays in its row of the prompt and in its column" (missing: in part: one that was saved without a pending wrap, and the last column when there are fewer) | none | It was saved without a pending wrap in a marked prompt |
| `engine`, Emptied cells take the background of the moment: "The cell that a character leaves empty when it goes to the next row for its width, or when it gets narrower, has the whole look of that character" (missing: no scenario) | none | A character leaves a cell empty |
| `engine`, The alternate screen begins empty and saves nothing: "empty each time, without the background color that is set" (missing: a background that is set at the switch) | none | A background is set at the switch |
| `engine`, The alternate screen begins empty and saves nothing: back to the main screen "as a change of the size in between made it" (missing: no scenario of this requirement) | none | The columns change before the older sequences switch back |
| `engine`, The alternate screen begins empty and saves nothing: "At every other switch, the one by `CSI ? 1049 h` among them, the cursor stays in its row and its column" (missing: in part: the switches other than `CSI ? 1049 h`) | none | The place of the cursor after `CSI ? 1049 h` |
| `engine`, The alternate screen begins empty and saves nothing: "A switch to the screen that is in use has no effect" (missing: in part: only `CSI ? 1047 h` and `CSI ? 47 h` on the alternate screen were shown) | none | The screen is in use already |
| `engine`, The soft reset: "the keyboard stacks and every other mode stay" (missing: in part: of the other modes only the SGR form of the mouse, `1007`, `2027` and `2026` were shown) | none | What the sequence does not set back |
| `engine`, The width of a character: "One that would join a character and has none to join is dropped" (missing: no scenario of this requirement, and none anywhere for a lone vowel or final consonant of Hangul) | none | A vowel and a final consonant that join nothing |
| `engine`, Variation selectors change the width of an emoji: "When a character gets narrower, its second cell becomes empty" (missing: in both scenarios `x` was written into that cell at once) | none | Nothing is written into the cell that is left |
| `engine`, The wrap waits for the next character: "The wrap is dropped by each movement of the cursor" (missing: in part: another movement than `CSI 1 ; 10 H` and a carriage return, such as `CSI C` in the last column) | none | A movement comes in between |
| `engine`, The wrap waits for the next character: "`CSI X` erases the character in the last column and drops the wrap" (missing: in part: the erasure, which was not seen because `x` then took the place of that character) | none | The last character is erased while a wrap is pending |
| `engine`, The wrap waits for the next character: "So do a tab and `CSI n I` in the last column, and `ESC M` in the first row of the region or of the screen" (missing: no scenario) | none | A tab in the last column comes in between + A step up in the first row comes in between |
| `engine`, A change of the rows keeps the end of the text in place: "When the columns grow at the same time, an empty row that has a background goes as every other empty row below the text and the cursor" (missing: no scenario) | none | An empty row with a background while the columns grow |
| `engine`, A change of the rows keeps the end of the text in place: "A cursor with a pending wrap on it goes behind its character when the columns grow", on the alternate screen (missing: no scenario) | none | A wrap is pending on the alternate screen while the columns grow |
| `engine`, A change of the columns wraps the lines again: "An empty cell belongs to its line when it has a background or stands before the cursor or under it, and otherwise only when text follows it" (missing: in part: an empty cell without a background that text follows, as in a gap between two words) | none | Empty cells between two words |
| `engine`, A change of the columns wraps the lines again: "Once a narrower one took that place it is" a cell of the line (missing: no scenario) | none | A narrower character takes the place of a wide one |
| `engine`, A change of the columns wraps the lines again: "on the screen also when a wide one takes the place again, and in the history not then" (missing: no scenario) | none | A wide character takes the place of a narrower one again |
| `engine`, A marked prompt is cleared before the lines are wrapped: "The cursor stays in its row of these and in its column, or in the last column when there are fewer" (missing: in part: "in its column") | none | The column of the cursor is still there |
| `engine`, The whole state can be written down and read back: the whole state (missing: in part: the records, and a bell or a copied text that waits) | none | In the middle of everything |
| `engine`, Recorded programs give the screen of the reference: the same screen "after every 4,096 bytes and at the end" (missing: in part: the places of the comparison, so that one that compares only at the end passed) | none | The places of the comparison |
| `engine`, Recorded programs give the screen of the reference: WHEN the app is built for its users THEN it holds libghostty-vt | "compared in tests with libghostty-vt, which is not shipped" (proposal.md:19). The reference is for tests alone: no program of `Hanji.app` is built from it or from the crate that compares with it. (specs/engine/spec.md:2945) | The programs that users get |
| `window`, Changes are told at most once a second: "The rows of the agent list, the buttons and the other elements that the interface holds change at the same pace, at most once a second." | none | Two tabs open within a second |
| `window`, A press acts on the element that was told last: WHEN the window changes from this computer to 회사 맥, and the user presses the row of the tab 3 of this computer before that change was told THEN the command of the row runs at 회사 맥, and its tab 3 is shown | "A press does nothing when its thing is gone" (specs/window/spec.md:2776). A press of a node, of the button `새 탭` of a window without a tab or of a button of a question that was told while the window showed another computer does nothing. (specs/window/spec.md:2776) | The window changed to another computer; The button of a window without a tab after the window changed; The answer to a question after the window changed |
| `engine`, The strings of a program have limits: "what follows its end is read as usual" (missing: in part: a clipboard and a DCS that pass their limit and then end) | none | What follows a dropped clipboard or DCS |
| `engine`, The strings of a program have limits: "Every other OSC \| 4,096 bytes from `OSC` to its end" and "DCS \| 4,096 bytes from `DCS` to its end" (missing: in part: every OSC but `OSC 2`, and every DCS but `DCS $ q`) | none | Another OSC and another DCS at their limits |
| `engine`, The clipboard is written and never read: "Another first part, `?`, empty data, data that do not decode to UTF-8 and data that give a text of more than 1,000,000 bytes have no effect" (missing: in part: the text of more than 1,000,000 bytes, a first part other than `p`, and a text that already waits for the caller) | none | Nothing is copied; What copies nothing leaves the text that waits, with the clause that such data leave a text that waits as it is |
| `engine`, A state that cannot be read is refused: "bytes that break a rule of this spec and bytes that hold or reserve more than output can make an engine hold" (missing: in part: the rules and the limits that the scenarios did not name) | none | A state that breaks a rule and A state that holds more than output can make, which name each rule and each limit that the read checks; A state that differs in what is not checked, with the paragraph that names what the read does not check |
| `engine`, A state that cannot be read is refused: "and no engine" (missing: no scenario) | none | The THEN of the four scenarios of a refusal |
| `engine`, A state that cannot be read is refused: WHEN an engine reads a sound state that stands exactly at a limit, such as a copied text of 1,000,000 bytes or a history of 10,000 lines THEN it gives `state-not-read` | "An engine reads its own form and each earlier one." (specs/engine/spec.md, the requirement `The whole state can be written down and read back`) | A state at its limits, under that requirement |

Asked:

- No behaviour was asked of a team member. The 255 behaviours below had no written answer and were settled in the review; the decisions of the design that answer them are in the part of their spec, and the approval of the proposal names them.
- `engine`, `NUL` and `7F` are dropped: WHEN a program writes `a`, the byte `01` and `b` THEN the screen shows a mark of one cell between `a` and `b` Settled: A control byte below `20` that this spec does not name changes nothing and shows nothing either. (specs/engine/spec.md:205)
- `engine`, A sequence that is cut off has no effect: WHEN a program sends `SUB`, in text or inside an open sequence THEN the sequence ends without effect, and the screen shows a mark for the `SUB` in one cell, as a VT100 does Settled: `CAN` and `SUB` themselves show nothing, also when no sequence is open. (specs/engine/spec.md:159)
- `engine`, Margins bound the scrolling: WHEN the margins are 1 and 35 on 40 rows, and the terminal gets 28 rows, as when the drawer opens THEN the margins stay 1 and 35, so that the bottom margin lies below the last row of the screen Settled: When the size changes, the region that scrolls is the whole screen again. (specs/engine/spec.md:621)
- `engine`, Links: WHEN a program writes two links to the same address in two places, both without an `id` THEN the engine gives the cells of both one and the same link Settled: A link without an `id` reaches from its beginning to its end, and the next one is another link, also with the same address. (specs/engine/spec.md:892)
- `engine`, The full reset: WHEN the caller set the colors of the text and the background, and a program sends `ESC c` and `OSC 11 ; ? ST` THEN the colors are gone with the reset, and there is no reply Settled: What the caller set, such as the colors, stays (specs/engine/spec.md:1013)
- `engine`, The full reset: WHEN a program sends `CSI c` and `ESC c` in one call THEN the reply that waits for the caller is dropped by the reset, and so are a clipboard and a bell that wait Settled: and so does what waits for the caller: replies, a bell and a copied text (specs/engine/spec.md:1013)
- `engine`, The soft reset: WHEN the cursor is in row 20 below text, and a program sends `CSI ! p` THEN the cursor goes to row 1, column 1, and what follows is written over the text Settled: The place of the cursor, the keyboard stacks and every other mode stay. (specs/engine/spec.md:1035)
- `engine`, The soft reset: WHEN a program set the keyboard flags, the mouse, the report of focus and the marking of a paste, and `CSI ! p` is sent THEN these too become those of a new terminal Settled: The place of the cursor, the keyboard stacks and every other mode stay. (specs/engine/spec.md:1035)
- `engine`, Variation selectors change the width of an emoji: WHEN a program writes U+231A, U+FE0E and `x` THEN the watch takes column 1, column 2 is empty, and `x` is in column 3, because the cursor does not go back Settled: When a character gets narrower, its second cell becomes empty, and the cursor goes to the cell behind the character, without a pending wrap. (specs/engine/spec.md:1118)
- `engine`, A program can turn the joining off: WHEN a program sends `CSI ? 2027 l` and writes U+2764 with U+FE0F THEN the heart takes 2 cells, though a program that counts code points counts 1 Settled: and leaves the width of that character as it is (specs/engine/spec.md:1159)
- `engine`, A mark without a character before it is dropped: WHEN a row holds `a` in column 1, the program moves the cursor to column 5 and writes U+0301 THEN the mark joins the `a` in column 1, four columns away Settled: The character before it is the one that ends in the cell left of the cursor (specs/engine/spec.md:1193)
- `engine`, A change of the rows keeps the end of the text in place: WHEN a program set the margins 1 and 39 at 40 rows, and the terminal gets 28 rows or 60 THEN the margins stay as they were set, so that at 28 rows the region ends below the screen or at 60 rows the lower part of the screen never scrolls Settled: When the size changes, the region that scrolls is the whole screen again. (specs/engine/spec.md:621)
- `engine`, A change of the columns wraps the lines again: WHEN the cursor stands in an empty cell, such as 10 columns to the right of the last letter of its row or in an empty row of an input box, and the columns change THEN the cursor goes to the last letter before it, or to column 1 of row 1 Settled: The cursor stays at the same character or the same cell of its line (specs/engine/spec.md:1478)
- `engine`, A change of the columns wraps the lines again: WHEN a row at 100 columns has 10 letters and 90 cells that `CSI K` emptied with a blue background, and the terminal gets 50 columns THEN the emptied cells are wrapped as text is, so that each such row becomes two and an empty blue row stands between the lines Settled: An empty cell belongs to its line when it has a background or stands before the cursor or under it (specs/engine/spec.md:1478)
- `engine`, A marked prompt begins a line of its own: WHEN a command writes `abc`, and the shell sends its mark with an option, such as `OSC 133 ; A ; aid=12 ST` or `OSC 133 ; A ; cl=m ST`, and `$` THEN the mark is taken for an unknown sequence, and row 1 is `abc$` Settled: `OSC 133` with `A`, `C` or `D` counts also when further parts follow the letter after a `;`. (specs/engine/spec.md:1571)
- `engine`, A marked prompt is cleared before the lines are wrapped: WHEN a marked prompt takes 2 rows with the cursor in the second, and the columns change THEN the rows are emptied and the cursor is put into the first of them Settled: The cursor stays in its row of these and in its column, or in the last column when there are fewer. (specs/engine/spec.md:1612)
- `engine`, A row of the main screen and of the history keeps its number: WHEN a program has a fixed box in the rows 20 to 24 and the margins 1 and 19, and a line that it writes in the region sends row 1 into the history THEN each row of the box gets a number that is one higher, in the same numbering Settled: each row below the region gets a number that is one higher, in the same numbering, and counts as changed (specs/engine/spec.md:1699)
- `engine`, The history is read by rows: WHEN a caller reads 100 rows from the row that is 10 before the end of the history, on the main screen THEN it gets the 10 rows of the history and then rows of the present screen, also during a held picture Settled: A range ends with the history: the rows of the screen come with a read of the screen alone. (specs/engine/spec.md:1732)
- `engine`, A picture that is being drawn is not shown: WHEN a program sends `CSI ? 2026 h`, changes a mode that input depends on, such as `CSI ? 1 h`, `CSI ? 2004 l` or `CSI > 1 u`, and a caller reads before the end THEN the read gives the modes as they were at the beginning, so that a key or a paste is sent in the form that the program already left Settled: The other modes are the present ones, since input goes to the program as it is now. (specs/engine/spec.md:1828)
- `engine`, The working directory: WHEN a shell sends `OSC 7 ; file:///Users/a/b ST`, with no host THEN the engine takes it for a faulty address and leaves the directory as it was Settled: An address without a host, as `file:///path`, gives an empty host. (specs/engine/spec.md:2014)
- `engine`, The working directory: WHEN a shell sends a path in which a `%` is not followed by two hexadecimal digits, such as `file://mac.local/Users/a/100%` THEN the engine drops the `%` and gives the path `/Users/a/100` Settled: a `%` without two hexadecimal digits after it (specs/engine/spec.md:2014)
- `engine`, The clipboard is written and never read: WHEN a program sends `OSC 52 ; c ; ST`, with empty data THEN the caller gets an empty text, and what the person had copied is lost Settled: Another first part, `?`, empty data and data that do not decode to UTF-8 have no effect. (specs/engine/spec.md:2039)
- `engine`, The keyboard flags of a program are kept in a stack: WHEN a program enters the alternate screen, sends `CSI > 15 u` and leaves it without taking the entry off, and another program enters the alternate screen later THEN the flags are 15 for the second program, which never asked for them Settled: that of the alternate screen is empty each time that screen is entered (specs/engine/spec.md:2108)
- `engine`, The caller gets every status record: WHEN a caller saw the main record `done` with the count 1, and the program sends `ESC c` and reports `done` again THEN the count begins anew, and the new record has the count 1 as the old one had Settled: a count that only rises and goes on after a reset (specs/engine/spec.md:2249)
- `engine`, The status of a program ends with it: WHEN the main record is `working` with the app `claude-code`, the record `a` is `error` without an app of its own, and the program ends THEN the main record goes, and `a` stays without an app Settled: When the record above goes and this one stays, it keeps the app that it had. (specs/engine/spec.md:2227)
- `engine`, The memory of a terminal has a ceiling: WHEN a terminal of 300 columns and 80 rows, as a window over a whole display has, gets output that is made to cost memory THEN it takes 1 GB Settled: and a larger one, up to 1,000 columns and 500 rows, at most 201,326,592 bytes, whatever bytes it gets (specs/engine/spec.md:2431)
- `engine`, Recorded programs give the screen of the reference: WHEN a recording or a random stream scrolls rows out of the main screen or changes the columns THEN the history of the engine has other rows, other soft ends or other links than that of the reference, and the comparison reports nothing Settled: The histories are not compared, and the report says so. (specs/engine/spec.md:2582)
- `engine`, The place where a stream is cut does not matter: The sentence on the same replies however the bytes are cut may conflict with the one on at most 65,536 bytes of replies that wait Settled: The limit of the replies that wait, the one bell and the last copied text hold for what came between two reads of the caller (specs/engine/spec.md:49)
- `engine`, The width of a character: The sentence that every other character takes 1 cell gives U+200B one cell Settled: a code point that Unicode lists as ignorable by default (`Default_Ignorable_Code_Point`) and that joins nothing is dropped (specs/engine/spec.md:1051)
- `holder`, A fault in one engine keeps its program: WHEN the program prints the sequence at which the engine fails each time it draws itself THEN the holder drops the engine, has the program draw itself, and drops the next engine, without an end and without a screen that a person can read Settled: When the new engine fails within 10 seconds too, the terminal gets a further one, and the program is not made to draw itself again. (specs/holder/spec.md:236)
- `holder`, A fault in one engine keeps its program: WHEN the engine of an agent terminal fails and is replaced THEN the history and the status records of the agent are gone, and neither a viewer nor the log is told Settled: The history, the title and the status records of the engine that failed are gone, each viewer is told the title and the records that the terminal has now, and the log has an entry for the fault. (specs/holder/spec.md:236)
- `holder`, The log holds nothing that was typed or shown: WHEN a person names a tab, or an agent reports its session THEN the log holds the name of the tab and the session Settled: no name of a tab and no session of an agent. (specs/holder/spec.md:289)
- `holder`, A message that nobody reads does not end the holder: WHEN the log folder is not there and cannot be made, or the log file cannot be opened, when the holder starts THEN the holder ends with a status other than 0, and the system starts it again and again Settled: A log whose folder cannot be made or whose file cannot be opened (specs/holder/spec.md:305)
- `holder`, The holder takes a signed act once: WHEN a number is asked for on one connection, and the act that is signed for it is handed over on another connection, or after the first one was closed THEN the holder takes the act Settled: A number is taken on the connection that asked for it alone, and ends with that connection. (specs/holder/spec.md:402)
- `holder`, The socket for acts takes eight connections: WHEN a program of the user opens 8 connections to the socket for acts and sends nothing more on them THEN the holder keeps them open for as long as that program runs, and the app can hand over no act, so that the person can take no device off the list Settled: One that says nothing stays open, since the app waits on it for what the spec `remote` has it told. (specs/holder/spec.md:458)
- `holder`, A connection takes the messages of its purpose alone: WHEN a process connects with `take-over` and then sends `input`, `close` or `show` THEN the holder carries them out, and the connection counts as no attached viewer Settled: After `take-over` it takes no message: its first message is the request for the handover, and the holder ends the connection with a `closing` that names `handed-over`, or why the old version goes on. (specs/holder/spec.md:603)
- `holder`, The holder knows which tab a person looks at: WHEN the window of hanji is in front, the person locked the Mac or its screen went to sleep, and an agent then reports `done` THEN the list gives the report as seen after the time of the spec `tabs` Settled: A window counts as not in front while the screen is locked or sleeps. (specs/holder/spec.md:818)
- `holder`, Every viewer is told of a change: WHEN the program of a terminal that a viewer does not show rings the bell THEN that viewer gets no `bell` Settled: So does a bell. (specs/holder/spec.md:876)
- `holder`, Answers and changes are sent before screens: WHEN an agent changes its title without end, and a viewer on a slow connection shows it THEN a new title waits each time the last one was sent, and the viewer gets no screen at all Settled: After a change of a terminal was sent, a further one that its program makes, such as another title, waits behind the next screen when one is due, so that no program holds back the screens with its changes. (specs/holder/spec.md:930)
- `holder`, A large screen or history goes in parts: WHEN one row takes more than 1,048,576 bytes, the largest length of a message THEN the holder sends it in a message above that length, and the viewer cannot read it or closes the connection each time it shows the terminal Settled: When a row with the addresses of its links would pass the largest size of a message, the links that do not fit go without their address, and the text of the row goes whole. (specs/holder/spec.md:983)
- `holder`, Sixty-four connections are open beside the viewers: WHEN 64 connections named `report` as their purpose and send nothing after it THEN the holder keeps them open without an end, and closes each app that connects before it can attach Settled: It closes a connection to report from which no message came for 10 seconds. (specs/holder/spec.md:1085)
- `holder`, Sixty-four connections are open beside the viewers: WHEN more than 64 programs are started at the same time, each of which reports its start over a connection of its own THEN the holder closes the connections above 64, and those starts fail though their programs could run Settled: A report of hanji itself is not lost when its connection was closed for the number: the program that makes it connects again, for 10 seconds at most. (specs/holder/spec.md:1085)
- `holder`, A viewer shows the terminals that it named last: WHEN a viewer that shows A sends `show` with B and with C, which another viewer closed a moment before THEN it gets `terminal-unknown` for the whole request, and from then on gets screens of neither A nor B Settled: A `show` that names a terminal which does not exist is refused whole with `terminal-unknown`, and the viewer goes on showing what it showed. (specs/holder/spec.md:1113)
- `holder`, A command finds the programs that the user finds: WHEN the command names its program by a path, such as `/opt/tools/agent` or `~/bin/agent` THEN the start fails with `command-missing`, because no program of that name is in the `PATH` Settled: A program that is named by an absolute path, or by one that begins with `~/`, is the file at that path. (specs/holder/spec.md:1266)
- `holder`, The keys that stop a program work from the start: WHEN the person presses Ctrl-Z in an agent terminal, whose program runs without a shell above it, and the program stops itself at that key THEN the program stays stopped, no `fg` can be typed, and the terminal has the state `running` and shows nothing new Settled: When that program stops, the holder continues it at once with SIGCONT, except after a stop by SIGTTIN or SIGTTOU, with which the system stops a program that is not in the foreground. (specs/holder/spec.md:1324)
- `holder`, A program is not started in another folder than the one asked for: WHEN a startup file of the shell holds `cd /tmp`, and the drawer of a tab with the folder `/usr/share` is opened THEN the shell is started in `/usr/share`, reads its startup file, and shows its first prompt in `/tmp` Settled: A drawer shell is started in the folder too, and is afterwards where its own startup files take it. (specs/holder/spec.md:1377)
- `holder`, A start that fails names its reason: WHEN a drawer is opened, and a startup file of the shell takes longer than 10 seconds or asks the person a question THEN the start fails with `start-timed-out`, and the shell is ended before the person can answer Settled: The program of a terminal without a command is the shell, which runs before it reads its startup files. (specs/holder/spec.md:1404)
- `holder`, A start that fails leaves nothing behind: WHEN a viewer sends `start` for a terminal in the state `ended`, and the start fails THEN the screen and the history of the program that ended before are gone, and the terminal is `ended` with an empty screen Settled: the state of the terminal, its screen and its history are what they were before, and it can be started again. (specs/holder/spec.md:1437)
- `holder`, A terminal has the size of the viewer that typed last: WHEN two viewers show a terminal, the one with the larger room typed last, a new version takes over and closes both, and the one with the smaller room attaches again first THEN the terminal gets the smaller size and keeps it after the other viewer is back, until somebody types Settled: After a handover a terminal keeps its size, and the viewer that shows it with a room of that size decides until another one types. (specs/holder/spec.md:1579)
- `holder`, A size that a terminal cannot take changes nothing: WHEN a second viewer types a key, and the engine answers `no-memory` for the room of that viewer THEN the viewer gets `size refused`, and the key that made it decide is dropped and does not reach the program Settled: The input that made a viewer decide reaches the program also when its size is refused, and that viewer decides from then on. (specs/holder/spec.md:1643)
- `holder`, Closing a terminal ends its program: WHEN a drawer is closed in whose shell a program runs in the foreground that ignores SIGHUP, and the shell ends at the hang-up THEN no SIGKILL is sent, because the program that the holder started has ended, and the program of the foreground runs on without a terminal Settled: The group in the foreground gets this SIGKILL also when the program that the holder started has ended and a process of the group has not. (specs/holder/spec.md:1781)
- `holder`, A terminal that is closed while it starts leaves no shell: WHEN one viewer waits for the answer of its `start`, and another viewer closes the tab before the program runs THEN the first viewer gets `accepted` for a terminal that is gone Settled: The request that asked for the start gets `terminal-unknown`. (specs/holder/spec.md:1826)
- `holder`, A new version is tried before it takes over: WHEN a program of the user puts a file of its own at the place of the new version and asks for a handover, and that file answers the trial THEN the holder gives its place to it, without a check of who made it, and it has every screen, every program and what the holder trusts Settled: The holder takes the version that lies ready in its folder, which only the user may enter, and does not check who made it. (specs/holder/spec.md:1944)
- `holder`, A handover does not begin during a start or another handover: WHEN a tab was closed whose program ignores the hang-up, and a viewer asks for a handover within the 5 seconds before SIGKILL THEN the handover goes on, the new version knows nothing of the closed terminal, and the program is never ended Settled: While a program is being started, the program of a closed terminal has not ended, or another handover goes on, a request for a handover gets `busy` and changes nothing. (specs/holder/spec.md:2030)
- `holder`, A handover has a longest time: WHEN the trial succeeded, the holder gave up its place, and the new version then hangs while it reads the state for the second time THEN no viewer gets an answer, and the output of every program waits without an end Settled: The new version, once it was started in the place of the old one, reads the screens for at most 10 seconds. (specs/holder/spec.md:2045)
- `holder`, The app brings the newer holder: WHEN the handover is refused, and the app and the old version have no version of the protocol in common THEN the app shows no terminal, and the person can reach the agents that run only after the holder was ended, which ends them Settled: When none is common, the app gets `version-not-common`, the holder and each program run on, and the app asks for the handover again when the person tries again. (specs/holder/spec.md:2122)
- `holder`, The app brings the newer holder: WHEN the app is updated and opened while a program is being started, for example by another device, and the request for a handover gets `busy` THEN the app attaches to the old version and does not ask again as long as it is open Settled: After `busy` the app asks again every 10 seconds until it gets another answer. (specs/holder/spec.md:2122)
- `holder`, Records that cannot be saved are told: WHEN the records cannot be saved, every viewer that was told has left, and a viewer attaches THEN it is not told that the records are not saved, and first hears of it with `saved` or never Settled: A viewer that attaches meanwhile gets `not-saved` too. (specs/holder/spec.md:2197)
- `holder`, Records that cannot be read are kept aside: WHEN the file of the records is whole and of a known form, and the system refuses to read it, for its mode or for an error of the disk THEN the holder begins without tabs, tells nobody, and writes the next change over the file Settled: When it cannot give the file another name, it writes nothing over it, and the records count as not saved. (specs/holder/spec.md:2219)
- `holder`, Records that cannot be read are kept aside: WHEN records are set aside while a file that was set aside before is still there THEN the second file takes the name of the first, and the first is lost Settled: under another name that no file has (specs/holder/spec.md:2219)
- `holder`, A connection takes the messages of its purpose alone: No result is named for a message of the wrong purpose, such as `session` after `attach`. Settled: A message of another purpose is a faulty one: nothing of it is carried out, and its connection is closed with `message-malformed`. (specs/holder/spec.md:603)
- `holder`, A connection takes the messages of its purpose alone: The spec does not say which messages a connection takes after `take-over`. Settled: After `take-over` it takes no message: its first message is the request for the handover, and the holder ends the connection with a `closing` that names `handed-over`, or why the old version goes on. (specs/holder/spec.md:603)
- `holder`, A start that fails leaves nothing behind: A start in a folder that does not answer promises `start-timed-out`; "A start that fails leaves nothing behind" still promises that each process is given back. Whether a process stuck in that file system can be ended was not checked. Settled: One that the system does not end at once, such as one that waits for a file system that does not answer, is given back when it has ended, and the terminal can be started again before that. (specs/holder/spec.md:1437)
- `holder`, An act that was accepted is on disk: Raised by the sorting: the disk takes no write while an act on trust is handed over, so that by ruling 10 it can never be answered with `accepted`. Settled: An act that gives trust gets `act-refused` with the reason `not saved` and is not in force. An act that takes trust away is in force in the running holder at once all the same. (`holder`, requirement `An act that was accepted is on disk`; `remote`, the tables of the reasons)
- `lisp`, The text of a configuration is written as Scheme writes it: WHEN a file holds a symbol with letters outside ASCII, such as `(define 목록 1)` THEN the reader ends loading with an error of the kind `read`, because R7RS leaves such letters to the implementation Settled: A symbol may hold letters outside ASCII. (specs/lisp/spec.md:22)
- `lisp`, The core forms do what R7RS says: WHEN a command evaluates two arguments that each do something, such as `(list (open-tab) (open-tab :folder "~/b"))` THEN the second argument is evaluated first, so the tabs open in the order opposite to the text; the first values of `let` do the same Settled: The arguments of a call and the first values of a `let` are evaluated from the left to the right. (specs/lisp/spec.md:89)
- `lisp`, Numbers are 64-bit integers and decimals: WHEN a file holds the integer `9223372036854775808`, or `string->number` gets it as a text THEN it is taken as a decimal near that number, without an error Settled: and so is a number of a file that does not fit (specs/lisp/spec.md:179)
- `lisp`, A table holds values under names: WHEN a command keeps something for each tab with `(put notes (get tab :id) "x")`, where the name is a number, or with a string as the name THEN the call ends with an error of the kind `type`, because only a symbol that starts with a colon is taken as a name Settled: A name is a symbol that starts with a colon, and another value in its place is an error of the kind `type`. (specs/lisp/spec.md:213)
- `lisp`, A table holds values under names: WHEN `(table :a 1 :a 2)` is evaluated THEN the first value stays and the second is dropped without an error Settled: A name that stands twice in one call of `table` is an error of the kind `value`. (specs/lisp/spec.md:213)
- `lisp`, The functions on values carry the names of Scheme: WHEN `(string-contains "a tab" "tab")` is evaluated THEN it gives the place 2 of the found text, or `#t`, as whoever builds it chooses; the same is open for the order of the arguments of `sort` and for what `string-split` splits by Settled: R7RS defines no function of these names. In the table, `test`, `before?` and `f` are functions: (specs/lisp/spec.md:276)
- `lisp`, The functions on values carry the names of Scheme: WHEN a part sorts the tabs by their status with `sort`, and two tabs have the same status THEN the two change places with each other between two buildings Settled: where elements that it does not tell apart keep their order (specs/lisp/spec.md:287)
- `lisp`, A wrong argument is an error of the Lisp: WHEN a command calls `(open-tab :foldr "~/work")`, with a property that `open-tab` does not have THEN the property is ignored, and a tab opens in the folder of the options Settled: A wrong count and a property that an operation does not have are errors of the kind `arguments` (specs/lisp/spec.md:332)
- `lisp`, A name is read after its definition ran: WHEN the body of a function, or a `letrec`, reads one of its own names before the definition of that name ran, as in `(define (f) (define a b) (define b 1) a)` THEN the call gives a value that stands for nothing, without an error Settled: A name of a body or of a `letrec` that is read before its value was evaluated ends the evaluation with the same kind of error (specs/lisp/spec.md:429)
- `lisp`, The Lisp reaches nothing but the operations: WHEN a command calls `(send-text id :drawer text)` with a text that ends the line of a shell THEN the shell starts the program that the text names, although `send-text` is not among the exceptions Settled: `send-text` and `paste`, which give input to the program of a terminal, so that a shell runs the commands in it (specs/lisp/spec.md:509)
- `lisp`, An error names its place and what was expected: WHEN an error happens inside 20 calls that wait for each other THEN the error holds the 8 outermost calls, and leaves out the one that holds the failing form and the 11 around it Settled: those nearest to the failure (specs/lisp/spec.md:524)
- `lisp`, An error of parentheses gives the place of the wrong one: WHEN the last form of a file is not closed, so that no later line starts with `(` in the first column THEN the error gives the start of the form and says nothing of where the `)` is missing, or gives the line of the form itself as that place Settled: or the end of the file when there is none (specs/lisp/spec.md:553)
- `lisp`, A value that leaves the Lisp nests at most 64 deep: WHEN a command calls `(error text)` with a flat string of 8 MiB, or `raise` with a flat list of 100,000 elements THEN the error carries the whole of it out of the Lisp into the notice and the log Settled: What `error` and `raise` give to an error that ends an evaluation takes at most 64 KiB. (specs/lisp/spec.md:698)
- `lisp`, The view is one table: WHEN the connection to the holder is lost while three tabs are open THEN `:tabs` is the empty list and `:selected` is `#f`, so the tab bar and the agent list are empty until the holder is reached again Settled: While `:connection` is `:lost`, the view keeps the tabs and the statuses that the holder told last. (specs/lisp/spec.md:873)
- `lisp`, An operation on tabs asks the holder and gives its answer: WHEN a command calls `close-tab` for each of three tabs whose agents work THEN the question for each later tab takes the place of the one before it, and the user can confirm the last alone Settled: A closing that is refused while a question is shown is asked after that question got its answer, one question at a time and none left out. (`tabs`, requirement `The answer to the question decides whether the tab closes`)
- `lisp`, Text is sent to a terminal without waiting: WHEN a command calls `(send-text id :agent "review this\n")` to give the agent a prompt THEN the program gets the byte 0x0A, which is not what the Enter key sends, so the prompt gets a new line and is not sent off Settled: A line end in the text goes to the program as the key Enter does. (specs/lisp/spec.md:1006)
- `lisp`, `unbind-key` takes a default key away: WHEN the files of the user hold `(bind-key "cmd+t" 'review)` and, in another place, `(unbind-key "cmd+t")` THEN the one that is evaluated last wins without an error, so the order of the files decides whether `review` has a key Settled: In the files of the user it sets its key as `bind-key` does, so both on one key are an error of the kind `duplicate`. (specs/lisp/spec.md:1252)
- `lisp`, A key is written as modifiers and a name: WHEN a file holds `(bind-key "cmd++" 'larger)`, with the sign `+` as the key THEN loading ends with an error, because the string is split at each `+` and its last part is empty Settled: A digit and a sign are written as the key gives them without Shift (specs/lisp/spec.md:1271)
- `lisp`, The colours of a terminal follow the appearance of macOS: WHEN a file sets `:dark-colors` to a table with `:background` alone, and macOS is dark THEN the terminals have that background, and black for the text, the cursor, the selection and the palette, not the dark colours of the default configuration Settled: A table that is left out, and an entry that a table leaves out, keep the colours of the default configuration for that appearance. (specs/lisp/spec.md:1456)
- `lisp`, A colour is written as `#rrggbb` or `#rrggbbaa`: WHEN an option gives a terminal a colour of the form `#rrggbbaa`, such as `:background "#00000080"`, beside `:opacity 1` THEN the last two digits are ignored without an error, and the terminal is opaque Settled: In `:light-colors` and `:dark-colors` last digits `aa` other than `ff` are an error that names `:opacity` (specs/lisp/spec.md:1475)
- `lisp`, A click runs a command: WHEN the user presses the mouse on the sign that closes tab 3, a part is built again before the release because a tab went away or moved, and the sign of tab 4 now stands under the pointer THEN the command of the node that is there at the release runs, and `close-tab` runs with 4 Settled: When its part was built again between the press and the release, the node under the release counts as that node only when it runs the same command with the same arguments. (`window`, requirement `A click is a press and a release on one node`)
- `lisp`, The terminal is shown when no part can be built: WHEN the part `:agent-list` or `:tab-bar` of the default configuration fails, and its part `:window` does not THEN no frame is drawn any more, and the window stays as it was before the failure Settled: When the part `:tab-bar` or `:agent-list` of the default configuration fails, its place stays empty and the rest of the window is drawn. (specs/lisp/spec.md:1880)
- `lisp`, A refusal that a command ends with is shown: WHEN a command calls `(open-tab :folder "~/a")` and then `(open-tab :folder "~/b")`, tests neither result, and the holder refuses the first and accepts the second THEN the window shows nothing of the refusal, and the user sees one tab in place of two Settled: A refusal that is not the result of the command is in the log alone. (specs/lisp/spec.md:1908)
- `lisp`, A failure is shown in one sentence with its place: WHEN the files are broken at the start, a copy is there, and the copy does not work either, so that the default configuration is in force THEN the notice says `설정을 적용하지 못했어요. 마지막으로 적용된 설정을 써요`, which is not what the app did Settled: \| At the start, when the default configuration is in force \| 설정을 적용하지 못했어요. 기본 설정을 써요 \| (specs/lisp/spec.md:1947)
- `lisp`, The notice of a configuration stays until it is put right or pressed away: WHEN an agent saves `init.scm` ten times in a row with another error each time, and nobody clicks THEN ten notices stand on the window over the rows of the terminal, of which nine give a place that is no longer wrong Settled: The notice of a configuration takes the place of that of an earlier one that failed, which does not come back. (specs/lisp/spec.md:1983)
- `lisp`, The app can be told to use the default configuration: WHEN the default configuration is in force by the item of the menu or by `--default-configuration`, and an agent saves a file of the configuration THEN the app applies the saved file as it does for each change, and the configuration that the user turned off is in force again without the item Settled: Until it does or the app ends, a saved file and `reload-configuration` put nothing into force. (specs/lisp/spec.md:2064)
- `lisp`, The app can be told to use the default configuration: WHEN the user picked the item because the configuration cannot be used, quits the app and starts it again THEN the configuration that cannot be used is in force again Settled: An app that starts without the argument uses the configuration of the user. (specs/lisp/spec.md:2064)
- `lisp`, The files of the user stand on the default configuration: WHEN the user defines a command with the name of a default one, such as `new-tab`, whose function takes one argument, while the default key gives none THEN the configuration does not work, and the error stands at the `bind-key` in the text of the default configuration, a file that the user does not have Settled: the error of the kind `arguments` stands at the `define-command` of the user and names that key or part (specs/lisp/spec.md:2276)
- `lisp`, `hanji check` tells whether a configuration works: WHEN a file that is checked holds `(log-message "loaded")` at its top THEN `hanji check` writes the line to `~/Library/Logs/hanji/configuration.log`, where it reads as something that the running app did Settled: writes nothing to the log of the app: the text of a `log-message` goes to the standard error output (specs/lisp/spec.md:2419)
- `lisp`, `hanji check` tells whether a configuration works: WHEN `hanji check` is called without a folder by a user who has no `~/.config/hanji/` or no `init.scm` in it THEN it says that the folder does not exist and ends with 2 Settled: Without an `init.scm` it says that the default configuration is used and ends with 0. (specs/lisp/spec.md:2419)
- `lisp`, `hanji names` lists what the language offers: WHEN `hanji names opne-tab` runs, a name that the language does not have THEN it prints nothing and ends with 0 Settled: for a name that the language does not have it says so, gives the answer that loading gives for it, and ends with 2 (specs/lisp/spec.md:2530)
- `lisp`, `hanji format` writes the files that it is given: WHEN `init.scm` is a symbolic link to a file of a repository, and `hanji format` runs THEN it writes a new file in the place of the link, and the file of the repository keeps its old text and is no longer the configuration Settled: For a symbolic link it writes the file to which the link points, and the link stays. (specs/lisp/spec.md:2588)
- `lisp`, The formatter leaves a file that it cannot read: WHEN `hanji format -` gets a text that lacks a `)` from an editor that puts the output in the place of its text THEN it prints nothing to the standard output and ends with 1, and the editor is left with an empty text Settled: With `-` it writes a text that it cannot read to the standard output as it came, and the error to the standard error output. (specs/lisp/spec.md:2631)
- `lisp`, Operations on the app act on this window only: Which way a positive count of `scroll-by` moves Settled: A positive count moves towards `:end`, a negative one towards `:start` (specs/lisp/spec.md:1118)
- `lisp`, Text is sent to a terminal without waiting: The kind of the error for a text over 64 KiB in `send-text` and `log-message` Settled: A longer text is an error of the kind `value`. (specs/lisp/spec.md:1006)
- `lisp`, An error names its place and what was expected: Which 8 calls an error keeps when there are more Settled: those nearest to the failure (specs/lisp/spec.md:524)
- `lisp`, An error of parentheses gives the place of the wrong one: What an unclosed form names when no later line starts with `(` Settled: or the end of the file when there is none (specs/lisp/spec.md:553)
- `lisp`, The colours of a terminal follow the appearance of macOS: Which colours hold for the entries that a given colour table lacks Settled: and an entry that a table leaves out, keep the colours of the default configuration for that appearance (specs/lisp/spec.md:1456)
- `lisp`, `unbind-key` takes a default key away: What `unbind-key` does on a key that only the user's files bind Settled: In the files of the user it sets its key as `bind-key` does, so both on one key are an error of the kind `duplicate`. (specs/lisp/spec.md:1252)
- `tabs`, A new tab is shown where it was asked for: WHEN two viewers show that there is no tab, and one of them opens a tab THEN the other viewer goes on showing `열린 탭이 없어요` and the button `새 탭`, although a tab exists Settled: A viewer that showed no tab, because there was none, shows the new one too. (specs/tabs/spec.md:82)
- `tabs`, An opening that fails leaves no tab: WHEN the person opens a tab and its command takes 8 seconds to start THEN the window shows no sign of the opening for 8 seconds, and a second `cmd+t` in that time opens a second tab Settled: Until the start command of a new tab runs, no viewer has the tab in its list, and the viewer that asked for it shows what it showed before. (specs/tabs/spec.md:72, a new requirement: A new tab is in the list once its command runs)
- `tabs`, A name holds no hidden character: WHEN a person or a program gives a name made of U+200B (a space without width) alone THEN the tab has that name, and its row shows no readable name Settled: A given name or a title that holds nothing but spaces and characters without a visible form, such as U+200B, counts as an empty name or as no title. (specs/tabs/spec.md:266, a new requirement: A name that shows as nothing counts as empty)
- `tabs`, The answer to the question decides whether the tab closes: WHEN the question is shown and the person types letters or Enter THEN the keys reach the agent terminal behind the question, where Enter can answer the agent Settled: While the question before closing is shown, Escape is the only key that answers it, and no key reaches a terminal or runs a command. (specs/tabs/spec.md:394, a new requirement: The question before closing keeps the keys)
- `tabs`, The answer to the question decides whether the tab closes: WHEN another viewer closes the tab while the question about it is shown THEN the question stays, and `닫기` ends with `no-such-tab` without a word to the person Settled: When the tab closes meanwhile, the question goes. (specs/tabs/spec.md:372)
- `tabs`, The window stays when the last tab closes: WHEN the app starts without a tab and its first tab cannot be opened, for example because `claude` is not installed THEN the window shows the text for the failure over an empty window, without `열린 탭이 없어요` and without the button `새 탭` Settled: It shows the same whenever there is no tab, also when none was closed. (specs/tabs/spec.md:451)
- `tabs`, Enter starts the agent of an ended tab again: WHEN a tab without a given name was named `Fix the login` after a title, its agent ended, and Enter starts an agent that sets no title THEN the tab goes on being named `Fix the login` Settled: That title holds after its program ended, and until the next program sets one. (specs/tabs/spec.md:180)
- `tabs`, The marks of the statuses differ in shape: `The marks of the statuses differ in shape` does not say whether the kinds of `blocked` share one mark. Settled: `blocked` has one mark for all its kinds, which the text of the row tells apart. (specs/tabs/spec.md:895)
- `tabs`, A person renames a tab in its row: WHEN the person opens the field of a tab that is named after the title of its agent and presses Enter without typing THEN the title becomes a given name, and the tab no longer follows the titles of its agent Settled: Enter on a name that was not changed changes nothing. (specs/tabs/spec.md:1013)
- `tabs`, A person renames a tab in its row: WHEN the person presses `cmd+w` while a name is being edited THEN the shown tab closes Settled: Meanwhile no key reaches a terminal or runs a command. (specs/tabs/spec.md:1013)
- `tabs`, The app shows again the tab it showed last: WHEN the person closes the window while the app runs on, and opens the window again THEN the window shows the first tab and not the one it showed Settled: An app that starts, or whose window is opened again, shows the tab that this app showed last. (specs/tabs/spec.md:1187)
- `tabs`, The app shows again the tab it showed last: WHEN an app that never showed a tab, such as that of a second device, starts on a holder with 11 tabs that are `off` THEN it shows the last tab, and the agent of that tab starts Settled: It shows the first tab when that one is gone, or when this app showed none before. (specs/tabs/spec.md:1187)
- `tabs`, The configuration can have all agents start at once: WHEN the holder crashes and a new one runs while the app with `:start-agents` set to `:at-once` goes on running THEN every tab that is not shown stays `off` Settled: When an app whose option `:start-agents` is `:at-once` starts, or attaches to a new holder after the one before ended, the agent of every tab that is `off` starts, whether or not a viewer shows the tab. (specs/tabs/spec.md:1267)
- `window`, A family that is not installed is told in a notice: WHEN the user clicked the notice about Hack away, and the description is built again because a status changed THEN the notice about Hack appears again, at each such build Settled: The notice tells of something that happened, and appears once for each configuration that comes into force. (specs/window/spec.md:82)
- `window`, A family that is not installed is told in a notice: WHEN Hack is not installed, and nobody clicks the notice THEN the notice covers the lowest row of the window for as long as the configuration names Hack Settled: The notice tells of something that happened, and appears once for each configuration that comes into force. (specs/window/spec.md:82)
- `window`, Lines and blocks of neighbouring cells touch: WHEN a program writes the shades `░`, `▒` and `▓` THEN each is drawn as a full block, like `█` Settled: Each keeps the form of its character. (specs/window/spec.md:120)
- `window`, Only the default background lets the desktop through: WHEN a program writes reversed text without setting a colour THEN the reversed cell, filled with the default text colour, is drawn at 0.78 Settled: The background of a reversed cell is not the default one. (specs/window/spec.md:221)
- `window`, The window changes to another holder in one frame: WHEN the user chose 회사 맥 and presses Command-T or a key that closes a tab before the window changed THEN the command runs on 회사 맥, whose tabs are not in view Settled: Until then the window goes on showing the holder before, its focused terminal gets the keys, and a command acts on that holder. (specs/window/spec.md:403)
- `window`, Nodes share the room of the node around them: WHEN a row of 1000 points holds two children of 200 points and none with a share THEN the last child is stretched to 800 points Settled: Where no child has one, it stays empty after the last child. (specs/window/spec.md:446)
- `window`, What does not fit in a node is cut at its edge: WHEN the user clicks beside the row, at a point where the part of a child lies that was cut off THEN the command of that child runs, though another node is drawn at the point Settled: The app draws nothing of a node outside the node around it, and the part that is cut off takes no click. (specs/window/spec.md:470)
- `window`, A list that is too long scrolls: WHEN the last row of the list is near and the user turns the wheel down on and on THEN the list goes on past its last row until its place is empty Settled: It stops at its first and at its last child. (specs/window/spec.md:508)
- `window`, A scrolled list keeps its position: WHEN the list is scrolled down by 5 rows, and so many tabs close that all rows would fit THEN the list stays scrolled by 5 rows, with the first agents out of view and empty room below Settled: When fewer children are left, it moves back as far as is needed to leave no empty room below the last one. (specs/window/spec.md:532)
- `window`, The agent terminal keeps 20 columns: WHEN the description puts the agent list at the left and another column at the right of the agent terminal, and together they leave it fewer than 20 columns THEN the agent list is narrowed to nothing and the other column keeps its width Settled: When the description leaves the agent terminal fewer than 20 columns, the app narrows the other nodes beside it, each by the same part of its width. (specs/window/spec.md:565)
- `window`, The agent terminal keeps 5 rows: WHEN the description gives the tab bar, or another node above or below the terminals, the whole height of the window THEN the agent terminal has no row, also with the drawer closed Settled: The nodes above and below the terminals are lowered, each by the same part of its height, until the tab has 5 rows. (specs/window/spec.md:584)
- `window`, A click is a press and a release on one node: WHEN the user presses and releases the right button over a node with a command THEN the command runs, as after a click with the left button Settled: A node that runs a command on a click runs it when the left button was pressed and released over that node. (specs/window/spec.md:649)
- `window`, A double click is two clicks on one node: WHEN the user clicks three times on a node with both commands, each click within the time of macOS after the one before THEN the command for a double click runs twice, at the second and at the third click Settled: The click after a double click begins anew. (specs/window/spec.md:678)
- `window`, A name is edited in the place of its text: WHEN the user types a name that is longer than the rectangle of the text THEN the field shows its beginning, and the cursor and the last letters lie out of sight Settled: Of a name that is longer than the field, the part with the cursor is shown. (specs/window/spec.md:707)
- `window`, A click takes a notice away: WHEN the user clicked the notice away, and the holder fails to save the tabs once more while the state lasts THEN the notice comes back, at each failed try Settled: It comes back only when that state ended and began again. (specs/window/spec.md:804)
- `window`, A running command holds up no typing: WHEN the user presses Command-T, the holder answers 2 s later, and the user presses Command-V in between THEN the paste is sent only after the command has ended, to the new tab Settled: A paste from the menu and a text without a key do the same. (specs/window/spec.md:938)
- `window`, hanji takes keys only while it is active: WHEN hanji is the active app, its window is closed or minimised, and the user types `ls` and Enter THEN the program of the terminal that was focused last gets them, and nothing of it is seen Settled: While the window is closed or minimised, no program gets a key. (specs/window/spec.md:962)
- `window`, A release goes where its press went: WHEN the user holds Command-T, which is bound to a new tab, for one second THEN the command runs once for the press and once for each repeat, so that many tabs open and each starts an agent Settled: A binding and an item of the menu run once for a press, and not again for its repeats. (specs/window/spec.md:1010)
- `window`, A release goes where its press went: WHEN the user holds a key in a program that asked for releases, and another app becomes active before the user lets go, so that macOS gives hanji no release THEN the program never gets a release and goes on as if the key were down Settled: When hanji stops getting keys while a key is down, as when another app becomes active, the app sends the release to the program that got the press. (specs/window/spec.md:1010)
- `window`, Option is Alt unless the description says otherwise: WHEN the input source is Korean, no composition is open, Option stands for Alt, and the user presses Option with the key `ㅠ`, which gives `b` in the Latin layout THEN the program gets 0x1B and the UTF-8 bytes of `ㅠ`, so that the word is not stepped over Settled: A binding, a menu key, a key with Control and a key with Option that stands for Alt are matched by the letter, the digit or the sign that the key gives in the Latin layout of the user, whatever the input source is. (specs/window/spec.md:981)
- `window`, Option is Alt unless the description says otherwise: WHEN the description says that Option types characters, and the user presses Option with the left arrow THEN the program gets nothing, since the input method gives no character for it Settled: When the description says that Option types characters, the key goes to the input method and the character is sent, and a key that gives none, such as an arrow, is still sent with Alt. (specs/window/spec.md:1053)
- `window`, Without a keyboard mode a key has its old form: WHEN the program set no keyboard mode, and the user presses Control or Shift with the left arrow THEN the program gets `CSI D`, the same as without the modifier Settled: The sequence of a key without a text names the modifiers that are held. (specs/window/spec.md:1092)
- `window`, The kitty keyboard flags of the screen decide the form of a key: WHEN the flags are 3, and the user presses Enter and lets it go THEN the program gets the byte 0x0D and then `CSI 13;1:3u` for the release, also when it is a shell after a program that ended without taking its flags off Settled: Without flag 8, no release of Enter, Tab and Backspace is sent, so that a shell can be used after a program that left its flags behind. (specs/window/spec.md:1131)
- `window`, modifyOtherKeys gives a key with its modifier: WHEN a program sent `CSI > 4 ; 2 m`, and the user presses Control-I THEN the program gets the byte 0x09, the same as for Tab Settled: The control byte of a letter is no such form of its own. (specs/window/spec.md:1185)
- `window`, Confirmed text reaches the program as text: WHEN the kitty flags are 8, the input source is Korean, no composition is open, and the user presses `1`, which the input method gives back as text THEN the program gets the byte 0x31 and not `CSI 49u` Settled: A character that the input method gives back at once for its own key, with no composition open, is that key and not such a text. (specs/window/spec.md:1209)
- `window`, A composition is confirmed once, in the terminal where it began: WHEN the user presses Command-T, types `ㅎ`, `ㅏ` into the focused terminal while the command waits for the holder, and the new tab is then shown with the composition `하` open THEN the composition goes on in the new tab, and `하` is confirmed there. The same happens when another device closes the shown tab Settled: The app does the same when the focus moves without an act of the user at that moment. (specs/window/spec.md:1329)
- `window`, Hanja is chosen at the cursor: WHEN the window of the choices is open for the composition `한`, and the user presses Escape to choose none THEN the program gets `한` and then Escape, which interrupts an agent that works Settled: When the user leaves that window without a choice, the composition stays open, and the program does not get the key that closed the window. (specs/window/spec.md:1404)
- `window`, Text that comes without a key is typed text: WHEN the field for the name of a tab is open, and the user chooses an emoji from the list of macOS THEN the program of the terminal gets the emoji, and the field does not Settled: Text that macOS inserts without a key, such as from the list of emoji or from dictation, goes to the focused terminal as confirmed text, or to the text field of the app that is open. (specs/window/spec.md:1424)
- `window`, A drag selects text: WHEN the user clicks into a terminal and the pointer moves by one point inside the same cell before the release THEN that one character is selected, and, since the end of a selection copies it, the clipboard holds it in place of what the user had copied Settled: The drag begins when the pointer leaves the cell of the press. (specs/window/spec.md:1457)
- `window`, A double click selects a word: WHEN a path wraps at the right edge, and the user clicks twice on its first row THEN only the part of the path in that row is selected and copied Settled: A word is a run of letters, digits and the marks `_ - . (specs/window/spec.md:1471)
- `window`, A double click selects a word: WHEN the user clicks twice on a blank or on a mark that is part of no word, such as a bracket THEN the blanks or the mark are selected, and the clipboard holds them in place of what was there Settled: Where no word is under the pointer, nothing is selected. (specs/window/spec.md:1471)
- `window`, A click with Shift moves the end of the selection: WHEN nothing is selected, and the user clicks with Shift in row 6 THEN everything from the first shown row to the clicked cell is selected and copied Settled: When nothing is selected, a click with Shift selects nothing. (specs/window/spec.md:1504)
- `window`, A drag above the first row scrolls back: WHEN the view is in the history, and the user drags below the last shown row and holds the button THEN the view stays where it is, so that no text longer than the view can be selected downward by a drag Settled: While the drag is held below the last shown row, the view scrolls toward the screen in the same way. (specs/window/spec.md:1518)
- `window`, A selection stays on its text: WHEN text is selected in a terminal, and the user clicks once elsewhere in it without a drag, or types THEN the text stays selected, and nothing but a change of its rows takes the selection away Settled: A click in a terminal that selects nothing ends the selection, and so does another selection, in whichever terminal of the window it is made. (specs/window/spec.md:1551)
- `window`, A selection stays on its text: WHEN text is selected in the agent terminal, and the user selects other text in the drawer THEN both stay selected, and Command-C copies the one in the agent terminal Settled: A click in a terminal that selects nothing ends the selection, and so does another selection, in whichever terminal of the window it is made. (specs/window/spec.md:1551)
- `window`, Copied text reads as it was written: WHEN a program wrote `a`, a tab and `b`, and the user copies the row THEN the copy holds `a`, seven spaces and `b` Settled: A tab only moved the cursor, as the spec `engine` says, so a copy has blanks in its place. (specs/window/spec.md:1570)
- `window`, The end of a selection copies it: WHEN a word is still selected in hanji, the user copies something in another app, comes back and clicks once into the terminal THEN the app copies the old selection again when the button is let go, and the clipboard loses what the user had copied Settled: The app copies a selection to the clipboard of macOS when the user lets go of the button that made or changed it, unless the description turns this off. (specs/window/spec.md:1603)
- `window`, A copy holds at most 8 MB: WHEN the selection covers rows of the history that the app does not hold, and the connection to the holder breaks before they came THEN the clipboard holds the rows that came, and nothing says that the rest is missing Settled: When the app cannot get a selected row from the holder, it copies nothing, and a notice says so. (specs/window/spec.md:1642)
- `window`, A program that asks for the mouse gets it: WHEN the program asked for the mouse on the main screen, the view is in the history, and the user clicks on a row of the history THEN the program gets a press at the place that the pointer has in the window, as if the row of the screen at that place had been clicked Settled: While the view is in the history, the program gets no event, and the mouse does what it does for a program that did not ask for it. (specs/window/spec.md:1652)
- `window`, A program that asks for the mouse gets it: WHEN modes 1000 and 1006 are set, and the user clicks in column 2 of row 5 with Control held THEN the program gets `CSI < 0;2;5 M`, the same as without Control Settled: The event names Control and Option when they are held. (specs/window/spec.md:1652)
- `window`, A drag with Shift selects also when the program has the mouse: WHEN the program asked for the mouse on the main screen, and the user turns the wheel with Shift held THEN the program gets the wheel, so that the user cannot reach the history while that program runs Settled: It goes to the program when it asked for the mouse and Shift is not held. (specs/window/spec.md:1738)
- `window`, The release of a button goes where its press went: WHEN mode 1002 is set, and the user presses in the agent terminal and moves on over the agent list with the button held THEN the program gets no motion from the edge on, so that a selection or a bar that it drags stops there until the release Settled: The program that got the press of a button gets its release, at the nearest cell of its terminal when the pointer is outside of it, and so the motion before it that its mode names. (specs/window/spec.md:1705)
- `window`, The press that moves the focus is not reported: WHEN another app is active, and the user clicks into the window of hanji on a node that closes a tab THEN the window becomes active and the command of the node runs with the same click Settled: A click that makes the window active also runs no command and opens no link. (specs/window/spec.md:1719)
- `window`, The wheel scrolls what can scroll: WHEN the drawer is focused, the pointer is over the agent terminal, and the user turns the wheel THEN the drawer scrolls, and the terminal under the pointer does not Settled: The wheel belongs to the terminal under the pointer. (specs/window/spec.md:1738)
- `window`, The wheel scrolls what can scroll: WHEN the user moves two fingers on a trackpad by less than the height of a row, in many small events THEN each event counts as one row, so that a short move scrolls far or sends many arrows Settled: The small moves of a trackpad add up, and each height of a row that they reach is one row. (specs/window/spec.md:1738)
- `window`, The history stands still while the user reads it: WHEN the view of a tab is 50 rows up in the history, and the user shows another tab and comes back THEN the view shows the screen, and the place that the user read is lost Settled: While the view is in the history, new output does not move it, also while another tab is shown. (specs/window/spec.md:1777)
- `window`, The history stands still while the user reads it: WHEN the view is in the history of the main screen, and a program begins to use the alternate screen THEN the view stays in the history, and the program is not seen until the user types or scrolls Settled: So does another numbering of the rows, since no row can then be found by its earlier number, and a program that begins to use the alternate screen, which has no history. (specs/window/spec.md:1796)
- `window`, Typing and another numbering bring the view back to the screen: WHEN the view is in the history, and the user pastes a text with the menu or inserts an emoji from the list of macOS THEN the program gets the text, and the view stays in the history, so that the user does not see where it went Settled: A key, a paste or an inserted text that goes to the program, and a key that begins a composition, bring a view that is in the history back to the screen. (specs/window/spec.md:1796)
- `window`, A link is opened with Command: WHEN the user presses on a link with Command, moves off it and lets go elsewhere THEN the link is opened Settled: The button has to be pressed and released over the same link. (specs/window/spec.md:1867)
- `window`, An address in the text is a link: WHEN an agent writes `https://example.com/a를 보세요`, with a Korean particle directly after the address THEN the link is `https://example.com/a를`, and a click opens a page that does not exist Settled: It ends before a blank, before a character outside ASCII and at a line end that the program wrote. (specs/window/spec.md:1891)
- `window`, An address in the text is a link: WHEN an agent breaks a long address itself at the width of its own frame, with a line end or a movement of the cursor, and goes on in the next row THEN the first row alone is the link, and a click opens the cut address Settled: It ends before a blank, before a character outside ASCII and at a line end that the program wrote. (specs/window/spec.md:1891)
- `window`, Only known kinds of addresses are opened: WHEN the window shows the holder of another computer, a program there writes a link to `file:///Users/ada/run.command` without a host, and the user opens it THEN the Finder of this computer shows the file that has the same path here, or nothing when there is none Settled: A `file` address without a host is one of the computer whose holder the window shows. (specs/window/spec.md:1930)
- `window`, Only known kinds of addresses are opened: WHEN the user opens a `file` link of this computer whose file is not there any more THEN nothing happens, and nothing says why Settled: The app opens no other address and no file that is gone, and a notice then says why. (specs/window/spec.md:1930)
- `window`, A paste is marked for a program that asks for it: WHEN mode 2004 is set, and the pasted text has line ends of CR LF THEN the program gets CR and LF between the marks Settled: While mode 2004 is set, the app sends a paste between `CSI 200 ~` and `CSI 201 ~`, with each line end as one line feed. (specs/window/spec.md:1968)
- `window`, Several lines are pasted into a shell after a question: WHEN the question is open for a paste into the drawer, another terminal gets the focus before the answer, such as by a new tab that a waiting command opened, and the user presses `붙여넣기` THEN the lines go to the terminal that is focused now and run there Settled: The answer is for the terminal that the paste was for, and the question closes without a paste when that terminal is gone. (specs/window/spec.md:2011)
- `window`, A program may write the clipboard while the user works in it: WHEN a program of a tab in the background sends a text with OSC 52, and the user goes to that tab an hour later THEN the app writes the kept text to the clipboard at that moment, over what the user copied meanwhile Settled: A text that comes at another time is dropped. (specs/window/spec.md:2109)
- `window`, A room is told once it has settled: WHEN the window goes to full screen or is zoomed, and macOS moves its edges in an animation THEN the app tells a new room for each step of the animation, and each program draws itself anew dozens of times Settled: While the user drags an edge or macOS moves the edges, the app tells a new room when the columns and rows stayed the same for 100 ms or the movement ended. (specs/window/spec.md:2239)
- `window`, The agent list is a list for VoiceOver: WHEN VoiceOver reads the row of the tab that is shown THEN nothing tells that this row is the shown one Settled: The entry that holds the name of the shown tab is the selected one. (specs/window/spec.md:2544)
- `window`, A node is read with its label or its texts: WHEN a node of the user runs a command, and has neither a label nor a text, such as one that holds a sign alone THEN VoiceOver reads a button without a name, and nobody is told Settled: A node that runs a command and has neither is read with the name of that command. (specs/window/spec.md:2568)
- `window`, The bundle gives a reason for each permission: WHEN a program in a terminal asks for a permission outside the seven, such as Bluetooth, speech recognition or the local network THEN macOS refuses it or ends the program, because the bundle gives no reason for it Settled: The bundle holds the reason in Korean for each permission that a program in a terminal may ask for: the microphone, the camera, Apple events, contacts, calendars, photos, location, the local network, Bluetooth and speech recognition.
- `window`, A lost holder is shown: WHEN the connection breaks, and each new attempt gets a lasting reason, such as `holder-switched-off` or `version-not-common` THEN the window goes on showing the faint rows and `다시 연결하고 있어요` without an end, and never the reason Settled: When a try gives `holder-switched-off`, `version-not-common` or `too-many-viewers`, which no further try changes by itself, the window shows the reason with its button, as a window without a holder does. (specs/window/spec.md:2730)
- `window`, A handover is no loss: WHEN a new version of the holder takes over THEN the terminals are empty, or faint and without a cursor, until the app is attached again Settled: Until it is attached, the window shows the last rows and the cursor as they were. (specs/window/spec.md:2768)
- `window`, A menu item names the key that runs it: WHEN the configuration binds Command-Shift-C to the copying of the selection THEN the item `복사` does not name that key Settled: A key that the configuration binds runs a command and not an item, so no item shows it, whatever the command does. (specs/window/spec.md:2829)
- `window`, A release goes where its press went: "The focus moves while a key is down" assumes that macOS goes on repeating a held key after a click Settled: The release and the repeats of a key belong to the place that took the press. (specs/window/spec.md:1010)
- `window`, A drag above the first row scrolls back: Whether a drag below the last row scrolls forward Settled: While the drag is held below the last shown row, the view scrolls toward the screen in the same way. (specs/window/spec.md:1518)
- `remote`, A device holds keys that do not leave it: WHEN a person sets up remote access again on a computer that is a member of a group THEN new keys take the place of the old ones without a word, and the computer is a member of its groups no longer, while the records still name it Settled: hanji makes new keys only after the app named each group in which the computer loses its place by them, and the person confirmed that. (specs/remote/spec.md:64)
- `remote`, The app hands an act on trust to the holder of its own computer: WHEN the person turns 다른 기기에서 열기 off while the holder of this computer does not answer on the second socket THEN the act is lost and the app shows 다른 기기에서 열기 as off Settled: The app shows an act on trust as done after the holder answered `accepted`. (specs/remote/spec.md:117)
- `remote`, A statement from another device is taken without a check of its number: WHEN a holder refused a signed approval with `number not valid`, because the person confirmed too late, and a program of the user gives the signed bytes to another member or to the relay THEN the other members take the approval into their records, and the device is a member there Settled: The app and the holder keep no copy of the signed bytes of an act that was refused, write them to no file and give them to no other device and not to the relay.
- `remote`, An act on trust that fails its check is refused with a reason: WHEN an administrator hands over a statement that makes an administrator of a device that is no member, or that renews or removes a device that is no member THEN the holder takes the statement into the record, because no reason of the table fits Settled: the device that a statement makes an administrator, renews or removes was approved in its group (specs/remote/spec.md:162)
- `remote`, An act on trust that fails its check is refused with a reason: WHEN the holder refuses an act of the app with a reason other than `number not valid`, such as `not a member` THEN the app says nothing, and the person takes the act for done Settled: When the holder refuses an act of the app, the app shows the state before the act and says why it was not applied. (specs/remote/spec.md:217)
- `remote`, The app learns of trust and of channels from the holder of its own computer: WHEN the app loses its connection to the holder of its own computer THEN it goes on showing the last state as the present one: 다른 기기에서 열기 off and nobody attached, although a device attached since Settled: While it has no connection to that holder, it says so in their place and shows none of them as the present state. (specs/remote/spec.md:248)
- `remote`, An act that widens or changes trust asks for a person at the computer: WHEN a program in a shell starts the approval of a device again each time the person cancels the question THEN a new question appears on the screen each time, without an end and without a word that a program started it Settled: The app raises the question of the system once for each press of a person in its window, and no command of hanji raises it. (specs/remote/spec.md:318)
- `remote`, The approving device shows a code for one new device: WHEN a person presses 기기 추가 while a code of that member still holds THEN a second code is shown and the first one holds on, unseen Settled: A new code of a member ends the one before it and the pairing of that code. (specs/remote/spec.md:362)
- `remote`, Failed codes stop the pairing for a while: After three codes in a row Settled: A code that no device entered before it ended neither counts nor breaks the row. (specs/remote/spec.md:454)
- `remote`, A new device proves that it holds its keys: WHEN a new device sends, beside its own device key and approval key, the channel key of another device THEN it is approved, and the record names a channel key that the device does not hold Settled: refuses with the same result a device that sends a key under which the record names another device (specs/remote/spec.md:511)
- `remote`, A name has 1 to 64 characters: WHEN a new device sends a name of 64 characters of which each is a letter with many combining marks THEN the name is taken, the approval is longer than 4 KiB, and every other device drops it by line 467 Settled: Characters are counted as a reader counts them (grapheme clusters). A name also takes at most 1,024 bytes of UTF-8 (specs/remote/spec.md:561)
- `remote`, A name has 1 to 64 characters: WHEN a new device sends a name of spaces alone, or of line breaks and direction marks alone THEN the name is taken, and the person is asked to approve a device that is shown with no name Settled: has at least one character that can be seen (specs/remote/spec.md:561)
- `remote`, A name is shown without characters that disguise it: WHEN a member with a line break or a direction mark in its name is shown at a device that did not approve it: in the list of computers, in the question of the system, in "…에서 보고 있어요" or in the log of access THEN the characters are shown there as they were sent Settled: The same holds for every other place at which hanji shows the name of a device or of a group, the question of the system and the log of access among them. (specs/remote/spec.md:580)
- `remote`, Two devices of one name are told apart: WHEN a new device sends the name of a member written with other code points that look the same: decomposed Hangul, a zero-width character or a space at the end THEN the approving device shows the name without (2) and without the word that a device of that name exists Settled: Two names are the same when they are equal in one form of Unicode (NFC), without the spaces at their ends and without characters that cannot be seen. (specs/remote/spec.md:595)
- `remote`, Two devices of one name are told apart: WHEN two members each approve a device named 집 맥북 before either has the approval of the other THEN every device shows two members named 집 맥북, also in the list from which a person lets a device in or removes one Settled: Every other device numbers the devices of one name as well, in the order in which they were approved, and counts the removed ones, so that no number passes to another device. (specs/remote/spec.md:595)
- `remote`, The new device checks the record it is given: WHEN the person at the new device cancels the question of the system and never runs the pairing again THEN every member goes on showing the device as a member, and it takes one of the 64 places Settled: Until the new device told that it joined, the approving device shows it as approved and not joined (specs/remote/spec.md:684)
- `remote`, A pairing that is cut can be run again: WHEN the connection is cut after the approval was signed and before the record reached the new device THEN the approving device says "집 맥북을 추가했어요" and neither screen says that the new device did not join and needs a new code Settled: says that a new code finishes the pairing, and offers to remove it (specs/remote/spec.md:684)
- `remote`, A device founds a group: WHEN a person founds an organisation group with an empty name, a name of 500 characters or a name with a line break and a direction mark THEN the group is founded, and every member shows that name as it is Settled: The name of an organisation group keeps the same bounds. (specs/remote/spec.md:561)
- `remote`, A statement of an unknown kind asks for a newer version: WHEN a newer version brings a kind of statement that takes a device out or narrows it, and an older holder gets one THEN the older holder goes on letting that device in, and the member that signed the statement is not told Settled: Every statement, of each kind and from the first version on, holds under its signature a mark that says whether a device which does not know its kind may go on without it.
- `remote`, Who may remove a device: WHEN the only administrator of an organisation group removes itself THEN the removal is taken without a word, no device can be added or renewed any more, and every place ends within 90 days Settled: and once more before that administrator removes itself (specs/remote/spec.md:820)
- `remote`, A removed device does not come back by its old keys: WHEN a device gets the statement of its own removal THEN its app goes on showing the group and its computers as before, and each one that the person chooses fails Settled: The app of a device whose record holds its own removal says from which group it was removed, lists the computers of that group no longer, and offers to set up remote access anew. (specs/remote/spec.md:882)
- `remote`, The screen of a removal lists what the removed device let in: WHEN the screen of a removal opens THEN every device that the removed device let in is marked to stay, a device that a thief let in too, and a person who presses on keeps it Settled: Every entry is marked to go until the person marks it to stay. (specs/remote/spec.md:937)
- `remote`, A place in an organisation group ends after ninety days: WHEN the clock of a computer is behind by 100 days, or is set back THEN a device whose place ended is still let in by that computer Settled: The days are counted by the clock of the computer that judges, which counts as no earlier than the newest statement of an administrator that counts in the record. (specs/remote/spec.md:967)
- `remote`, A record is bounded: WHEN two devices each hold a record within the bounds, and the two records together are over 64 members, 768 or 1,024 statements THEN each device keeps the statements that reached it first and refuses the others, and the two devices have different members from then on Settled: When more statements arrive than a record takes, each device keeps the same ones, in whatever order they came: the founding and the removals before all others, and of the others those that were signed first. (specs/remote/spec.md:1025)
- `remote`, A record is bounded: WHEN an administrator makes a member an administrator in a record of 768 statements THEN the statement is refused with `record is full`, or it is taken and uses up the room for removals Settled: approvals, renewals and the making of administrators up to 768 statements (specs/remote/spec.md:998)
- `remote`, A removal is shown as open until every computer has it: WHEN a device was removed, and a member on which 다른 기기에서 열기 is off, and whose holder therefore has no connection to the relay, did not tell that it has the removal THEN the app names that computer without an end and says that the removed device may still open it, which it cannot Settled: A computer on which 다른 기기에서 열기 is off gets the removal when it next connects, before it takes a channel. A member that is removed itself is named no longer. (specs/remote/spec.md:1085)
- `remote`, A computer is open to other devices only after its person turned that on: WHEN a computer on which 다른 기기에서 열기 was turned on is removed from its group and joins another one, or joins a second group of the other kind THEN 다른 기기에서 열기 is still on, and the members of the new personal group can open the computer at once, without a new act for it Settled: When a computer joins a personal group while 다른 기기에서 열기 is on, its holder turns that off, and the app says so. (specs/remote/spec.md:1132)
- `remote`, Turning 다른 기기에서 열기 off ends the open channels: WHEN input of an attached device arrives after the person turned 다른 기기에서 열기 off and before the channel ended THEN it reaches the terminal, for up to 1 second Settled: the holder acts on no further frame of another device and ends each channel to that computer within 1 second (specs/remote/spec.md:1143)
- `remote`, The holder alone decides which device opens a shell: WHEN a program writes an entry that the person took off the list back into the file, with the signature that it had THEN the holder counts the entry, and the device opens the computer again without a person Settled: An entry that was taken off the list counts again only after a new act of the person. (specs/remote/spec.md:1154)
- `remote`, A device of the organisation opens a computer only when its person let that device in: WHEN the place of a device on the list ended after ninety days, and an administrator renews it months later THEN the device opens the computer again, without an act of the person of that computer Settled: An entry of the list ends when its device is no longer a member of the organisation group, and a later renewal does not bring it back. (specs/remote/spec.md:1184)
- `remote`, A device removed from the personal group opens nothing by another way: WHEN a person removes a lost laptop from the personal group, and the laptop is also in the organisation group and on the list of the computer of a colleague THEN the laptop still opens the computer of the colleague, and nobody is told that it is still a member of the organisation Settled: the app says that it can still open the computers there that let it in, and that an administrator has to remove it from the organisation (specs/remote/spec.md:1205)
- `remote`, A person at the computer can end the channel of a device: WHEN the person presses 연결 끊기 beside 집 맥북 while 집 맥북 types THEN the channel ends a minute later, and the input that arrives until then still reaches the terminals Settled: The holder then acts on no further frame of that device and ends its channel within 1 second (specs/remote/spec.md:1261)
- `remote`, A person at the computer can end the channel of a device: WHEN 집 맥북 and 지수의 맥 are attached and the person presses 연결 끊기 beside 집 맥북 THEN the channel of 지수의 맥 ends too Settled: and ends its channel within 1 second, and the other viewers go on (specs/remote/spec.md:1261)
- `remote`, Both ends prove themselves before the viewer protocol begins: WHEN the viewer ended the attempt with `other end not proven` THEN the app tells the person nothing of it, or says the text for a computer that is not connected Settled: When the proof of the computer does not hold, the app says so, and not that the computer is not connected. (specs/remote/spec.md:1277)
- `remote`, A channel is bound to what it was opened for: WHEN the relay itself answers a request with `version not supported` and a version that it made up THEN the app tells the person that hanji has to be updated on a named computer, which is up to date Settled: A refusal that comes before the proof of the holder can be of the relay, so it changes nothing at the asking device but the text that the app shows. (specs/remote/spec.md:1316)
- `remote`, A holder keeps at most eight unproven openings: WHEN one device of the organisation that the computer did not let in, or the relay, keeps 8 unproven openings at the holder THEN every request of the person's own devices gets `too many openings` for as long as that goes on Settled: It keeps one of each device: a new request of a device takes the place of the unproven one before it. (specs/remote/spec.md:1360)
- `remote`, A frame that does not authenticate ends the channel and changes nothing else: WHEN the relay changes one frame of every new channel THEN the viewer opens channel after channel at once, without a wait, without an end and without a word to the person Settled: For the wait before the new one, for what the app shows and for the input that may be lost, such an end is a cut. (specs/remote/spec.md:1375)
- `remote`, A frame that does not authenticate ends the channel and changes nothing else: WHEN the changed frame held a command with the return key THEN the command is lost and the viewer says nothing of it after the new channel opened Settled: for the input that may be lost, such an end is a cut (specs/remote/spec.md:1375)
- `remote`, A frame for a channel that is not open is dropped: WHEN the holder ended without a word, such as in a crash, a new one started, and the viewer goes on typing into the channel of the old one THEN the holder drops each frame without telling the viewer, which shows the old screen as the present one until 45 seconds without a frame have passed Settled: and a viewer that gets this for its channel treats the channel as cut (specs/remote/spec.md:1409)
- `remote`, A channel ends after a day: WHEN the 24 hours end while the person types a command THEN the keys pressed between the end and the new channel are lost, and the program gets a line with a gap Settled: The viewer opens it shortly before the old one ends and goes over to it between two messages, so that no input is lost. (specs/remote/spec.md:1439)
- `remote`, The end of a channel is told, and a cut is no end: WHEN the holder ends the channel with the reason that the device was taken off the list or was removed THEN the viewer reconnects by itself, is refused, and tries again without an end and without showing the reason Settled: After every other reason it shows the reason and does not. (specs/remote/spec.md:1458)
- `remote`, A slow viewer does not fill the memory of the relay or of the holder: WHEN the viewer acknowledges 10 KiB a second and the person interrupts a program that prints or changes to another tab THEN the viewer first shows up to 256 KiB of old output, for some 25 seconds, before anything of the answer appears Settled: What is already on the way is shown before anything newer: up to 26 seconds of old output on a line that takes 10 KiB a second. (specs/remote/spec.md:1496)
- `remote`, Output is joined: WHEN a program prints without a pause for a minute THEN the holder sends the joined output once in 10 seconds, and the viewer sees a screen that is seconds old Settled: Output waits for more no longer than 50 milliseconds, unless the bound on what is on the way or the bound of the connection holds it back. (specs/remote/spec.md:1519)
- `remote`, A connection that went silent is noticed: WHEN the relay delivers every frame, in order, 40 seconds late THEN the viewer shows a screen that is 40 seconds old as the present one, and the input arrives 40 seconds after it was typed Settled: So does an end of which a frame, an empty one too, was not acknowledged for 45 seconds. (specs/remote/spec.md:1553)
- `remote`, The app lists the computers it can open: WHEN 회사 맥 is a member of the personal group and of the organisation group of this device THEN the list holds it twice, and which of the two groups the channel is opened for depends on the row that the person picks Settled: A computer that is in both groups stands under 내 기기 alone and is opened as a member of the personal group. (specs/remote/spec.md:1577)
- `remote`, The app lists the computers it can open: WHEN a member never turned 다른 기기에서 열기 on, or did not let this device in THEN the list shows it the same as a computer that opens Settled: The list does not say which computers can be opened now: the app learns that when the person chooses one. (specs/remote/spec.md:1577)
- `remote`, Choosing a computer attaches the app to its holder: WHEN the person chose 회사 맥 while it was not connected, went on working at 이 컴퓨터, and 회사 맥 connects an hour later THEN the window changes to the tabs of 회사 맥 by itself, and what the person is typing goes to a terminal there Settled: A choice that did not open a channel is over: the app does not open that computer later by itself. (specs/remote/spec.md:1604)
- `remote`, A computer that the window left has no channel: WHEN the window shows 회사 맥 and the person closes the window without choosing another computer THEN the channel stays open, and 회사 맥 goes on saying that this device is watching Settled: The channel also ends when the person closes the window, and the app opens it anew when the person opens the window again. (specs/remote/spec.md:1624)
- `remote`, The relay takes the groups that its operator listed: WHEN a group is taken off the list THEN the relay keeps its record, with the names and the public keys of its devices, without an end Settled: When a group leaves the list, the relay deletes what it stored for that group. (specs/remote/spec.md:1701)
- `remote`, A connecting device proves its key to the relay: WHEN the first device of a group that the operator just listed connects and answers the challenge rightly, and the relay holds no record of that group yet THEN the relay closes the connection with `not a member`, so that no record ever reaches it and nobody of the group gets in Settled: When the signature holds and the record does not know the device, the relay first takes the statements that the device brings, each checked as a device checks it (specs/remote/spec.md:1722)
- `remote`, The relay ends the connections of a removed device: WHEN a connected device stops being a member without a removal that names it: the ninety days of its place pass, or the device that approved it is removed and the removal does not keep it THEN the relay leaves its connections open and goes on passing its frames Settled: It does the same when the device stops being a member in another way. (specs/remote/spec.md:1757)
- `remote`, A second connection takes the place of the first only after its proof: WHEN two viewers of one device are connected in one group, such as two running copies of the app THEN the relay closes the older one, which takes this for a cut, connects again and pushes the other out, and so on without an end Settled: The relay tells the old one that it was replaced. A device that is told so does not connect again by itself. (specs/remote/spec.md:1785)
- `remote`, The relay passes frames between two members of one group: WHEN the receiver is connected both as a holder and as a viewer THEN the relay delivers the frame to the wrong one of the two or to both Settled: What a viewer sends goes to the holder of the named device, and what a holder sends goes to its viewer. (specs/remote/spec.md:1813)
- `remote`, What the relay keeps names nobody beyond the records: WHEN the platform on which the relay runs keeps its own log of the requests, with the network addresses THEN the relay leaves that log on Settled: The configuration of the relay turns off each log of requests that the platform under it offers to the operator. (specs/remote/spec.md:1849)
- `remote`, The relay bounds the attempts to get in: WHEN a stranger who knows the identity of a group keeps 8 unproven connections of it open, or opens 60 a minute THEN no device of the group that is not connected yet gets in for as long as that goes on Settled: One address takes at most half of the 8 and half of the 60. (specs/remote/spec.md:1904)
- `remote`, Only a proven member opens a pairing room: WHEN one proven member asks for room after room THEN the relay opens each, until the 10,000 numbers of 4 digits are taken and nobody else can start a pairing Settled: A member has one room at a time, and a new one ends the one before it. (specs/remote/spec.md:1937)
- `remote`, A pairing room is short and small: WHEN the two devices have sent 8 MiB and the record is not whole yet THEN the relay drops the rest without a word, and both devices wait until the five minutes are over Settled: Both devices are told when the room is gone, and end a pairing that is not finished. (specs/remote/spec.md:1951)
- `remote`, A cut connection comes back by itself: WHEN the relay refuses each new connection with a reason that no wait changes, such as `not a member` or `group not admitted` THEN the device goes on trying each minute without an end, as after any failure Settled: A refusal with a reason is a failure like the others, and the app shows its reason in the place of the notice of a cut. (specs/remote/spec.md:1986)
- `remote`, A change that can bring the connection back starts an attempt at once: WHEN the network of the computer changes many times a minute, such as between two weak networks THEN the device starts an attempt at each change, without a bound, until the relay refuses the whole group with `too many attempts` Settled: A change of the network within 10 seconds after the last attempt starts none, and the waits go on. (specs/remote/spec.md:2029)
- `remote`, After a cut the viewer shows the present screen: WHEN the viewer showed its third tab before the cut and the person goes on typing after the reconnection THEN the viewer shows the tab that the app on the computer shows, and the keys reach another program than before the cut Settled: It shows the tab that it showed before the cut, with the keyboard in the same terminal. (specs/remote/spec.md:2056)
- `remote`, The app says since when another computer is cut off: WHEN the reconnection is refused because this device was removed, taken off the list or needs a newer version THEN the notice goes on saying "다시 연결하고 있어요" with a growing time, and the refusal is not shown Settled: When the other computer or the relay refuses the reconnection with a reason, the notice says that reason in the place of the time. (specs/remote/spec.md:2105)
- `remote`, The sign-in narrows and never widens: WHEN the sign-in service is configured and does not answer THEN the relay refuses every group with `group not admitted`, and no device reaches its computer until the service is back Settled: While the sign-in does not answer, the relay goes on with the groups that it named last (specs/remote/spec.md:2157)
- `remote`, What happens to trust and to channels is logged on the computer: WHEN a device that is in no record asks for a channel and calls itself 집 맥북, or gives a name with a line break THEN the line of the refusal holds that name as it came, so that it reads as a refusal of the person's own 집 맥북 or as two lines Settled: The name is the one that the record holds, and the line of a device that no record holds says so and gives no name. (specs/remote/spec.md:2198)
- `remote`, Refusals that repeat become one line: WHEN the relay passes on requests that name a new made-up device each time, thousands a minute THEN each refusal gets a line of its own, and the log and its older file are filled with them within a short time, so that the lines of real openings are gone Settled: The refusals of devices that no record holds become one line an hour for each reason, whatever identities they give. (specs/remote/spec.md:2223)
- `remote`, A line of the log of access that cannot be written is counted: WHEN the log cannot be written for weeks, such as after its file lost the right to be written THEN devices open channels all that time without a line, and nothing tells the person Settled: While lines are dropped, the holder tells the app, which says that the openings of this computer are not logged. (specs/remote/spec.md:2262)
- `remote`, A pairing room is short and small: The spec does not say what the two devices see when a room reaches 8 MiB. Settled: Both devices are told when the room is gone, and end a pairing that is not finished. (specs/remote/spec.md:1951)
- `window`, The app takes at most 40 MB beside its surfaces: WHEN drawers are open or were opened THEN the app takes 150 MB at 1200 by 800 points. Settled: The limit holds as well after the drawer of each tab was opened in that state, while the drawer of the shown tab stays open.
- `window`, The app and the holder take at most 120 MB together: WHEN the state is reached THEN `hanji-enclave` stays running and takes 60 MB more. Settled: No other program of the bundle runs in that state. `hanji-enclave` runs only while it answers a request (requirement `Hanji.app holds its four programs`).
- `window`, A window without a holder says why: WHEN the user switches hanji on in the login items, as the text asks, THEN the window still says that it is off until `다시 시도` is pressed. Settled: The app tries at a press of that button and at no other time.
- `window`, A window without a holder says why: WHEN a press fails again or takes seconds THEN nothing in the window changes. Settled: While a try runs the button cannot be pressed, and a try that fails shows the text of its result.
- No behaviour of the third round was asked of a team member. The 59 behaviours below, one of which the sorting raised, had no written answer and were settled in the session as details of what the product does, each with its sentence in the spec.
- `tabs`, A tab stays when its agent ends by itself: WHEN the agent of a tab ends while the drawer of that tab is open THEN the drawer closes. Settled: An open drawer stays open, and the keyboard stays in the terminal that had it. (specs/tabs/spec.md:532)
- `tabs`, The drawer stays open when its shell fails at the start: WHEN a person presses a letter in a drawer that shows that its shell ended at the start THEN a new shell starts, and the output of the failed one is gone. Settled: Enter starts a new shell, every other key that is no key of hanji does nothing there, and closing the drawer drops the output. (specs/tabs/spec.md:774)
- `remote`, Failed codes stop the pairing for a while: WHEN a device entered a code, and the code ended because 기기 추가 was pressed again or the approving device lost the relay THEN the code does not count. Settled: A code failed when it ended with `code did not match`, and when a device entered its room and the code ended before the proof of that device, whatever ended it. (specs/remote/spec.md:481)
- `remote`, Failed codes stop the pairing for a while: WHEN the 10 minutes are over and one code fails THEN the device stops again. Settled: After three failed codes in a row a device shows no new code for 10 minutes, and these 10 minutes empty the row. (specs/remote/spec.md:481)
- `remote`, What follows the proof of the code is between the two ends: WHEN the relay delivers a message after the proof twice, in another order or back to its sender THEN the end takes it. Settled: Each end takes these messages from the other end alone, unchanged, once and in the order in which they were sent. An end that gets any other message ends the pairing without a word to the other, which learns it when the room ends. (specs/remote/spec.md:547)
- `remote`, A name has 1 to 64 characters: WHEN the host name of a Mac is changed after its device was approved THEN the group does not learn the new name. Settled: A group knows a device by the name in the signed statement that founded the group or approved the device, and a host name that is changed after that changes nothing in the group. (specs/remote/spec.md:645)
- `remote`, A device that was approved and did not join is shown: WHEN the message that tells the joining is lost THEN the approving device shows the device as not joined for good. Settled: Until the new device told that it joined, or a channel opened between the two devices in either direction, the approving device shows it as approved and not joined. (specs/remote/spec.md:794)
- `remote`, A statement whose signer is not approved yet waits: WHEN every waiting place is taken and a new statement has to wait THEN the new one is not kept. Settled: When they are full, the statement that waits longest gives way to one that is taken into the record, and to a new one that has to wait. (specs/remote/spec.md:890)
- `remote`, An approval by a removed device counts only when the removal keeps it: WHEN the approval of a device no longer counts, and that device had signed a removal THEN the removal still counts. Settled in the requirement `Removals that cross both hold`: A removal counts also when its signer was removed, and when the approval of its signer no longer counts. (specs/remote/spec.md:1131)
- `remote`, Choosing a computer attaches the app to its holder: WHEN the person chooses a second computer before the first one opened THEN the first one takes the window later. Settled: A second choice before the first one opened gives the first one up. (specs/remote/spec.md:1850)
- `remote`, A connecting device proves its key to the relay: WHEN the place of a device ended in the record of the relay, and the device brings a renewal that the relay lacks THEN the relay closes the connection with `not a member`. Settled: When the signature holds and the record does not know the device or holds that its place ended, the relay first takes the statements that the device brings, each checked as a device checks it and within the bounds of a record in the place of those before a proof, and then decides. (specs/remote/spec.md:1981)
- `remote`, Only a proven member opens a pairing room: WHEN the 4 digits of a new room are those of an open room of another member THEN the open room ends. Settled: The relay draws the 4 digits that name the room, and gives no room the digits of one that is open. (specs/remote/spec.md:2242)
- `remote`, The sign-in narrows and never widens: WHEN the sign-in stops naming a group THEN the open connections of the group go on. Settled: When the sign-in stops naming a group, the relay treats it as a group that left the list of the operator. (specs/remote/spec.md:2508)
- `window`, A family that is not installed is told in a notice: WHEN the description names Monaco and then Hack, and Hack alone is missing THEN the notice says that Monaco takes the place of Hack. Settled: a notice names it and what takes its place: the next installed family after it in the description, or the font of the system when none follows, and never a family that stands before it. When no family of the description is installed, Menlo takes its place. (specs/window/spec.md:82)
- `window`, Nodes share the room of the node around them: WHEN a child has a percentage in a node without a size in that direction THEN the child has 0 points. Settled: A child with a percentage, in a node that has the size of its children in that direction, counts as a child without a size. (specs/window/spec.md:467, and in the words of the configuration specs/lisp/spec.md:1695)
- `window`, A shortcut is matched by the Latin letter of its key: WHEN Caps Lock is on and the person presses Command-T THEN no tab opens. Settled: Caps Lock does not change which shortcut a key matches. (specs/window/spec.md:1029)
- `window`, modifyOtherKeys gives a key with its modifier: WHEN the level is 2 and the person presses Option-Return, or Alt with Backspace, a digit or a sign THEN the key goes as without the mode. Settled: The control byte that a key gives with Control is no such form of its own, and neither is the byte 0x1B before what a key gives when it is pressed with Alt. (specs/window/spec.md:1262)
- `window`, modifyOtherKeys gives a key with its modifier: WHEN the level is 2 and the person presses Control-[ or Control-Space THEN the program gets 0x1B or 0x00. Settled: The control byte that a key gives with Control is no such form of its own. (specs/window/spec.md:1262)
- `window`, A selection stays on its text: WHEN text is selected in the drawer and the drawer closes THEN the text stays selected, and Command-C copies text that is not on the window. Settled: It also ends when its terminal goes to its other screen, when the window shows another tab, and when its terminal is the drawer and the drawer closes. (specs/window/spec.md:1649)
- `window`, A selection stays on its text: WHEN a program writes into a selected row while the button of the drag is held THEN the selection ends, and the rest of the drag selects nothing. Settled: While the button of a drag is held, a change of a row does not end the selection: it goes from the place where the drag began to the pointer, over the text that is there. (specs/window/spec.md:1649)
- `window`, The app holds only the rows near the view: WHEN the holder does not send the rows that the app asked for THEN they count as not coming only after 5 minutes. Settled: When they have not come 5 s after the app asked, nothing is selected, copied or opened. (specs/window/spec.md:1958)
- `window`, The app holds only the rows near the view: WHEN rows come after the person made another selection THEN the word that waited for them takes the place of the newer selection and of the clipboard. Settled: A later click, selection or copy drops the selection or the click that waits for rows, and rows that come then change nothing. (specs/window/spec.md:1958)
- `window`, Only known kinds of addresses are opened: WHEN a program on another computer writes `file://localhost/…` and the person opens it THEN the file of this computer is shown. Settled: A `file` address without a host, or with the host `localhost`, is one of the computer whose holder the window shows. (specs/window/spec.md:2091)
- `window`, A screen of another size is drawn as far as it fits: WHEN the person looks at the history of a terminal that is wider than the region THEN the first columns are drawn, and nothing brings the others into view. Settled: A view of the history that does not hold the cursor shows the columns from the first. (specs/window/spec.md:2435)
- `window`, Hanji.app holds its four programs: WHEN `hanji-enclave` crashes or cannot be started while a person sets up remote access THEN the app waits and shows nothing. Settled: When it cannot be started or ends without an answer while a person sets up remote access, the app says `이 컴퓨터의 연결 설정을 만들지 못했어요. 다시 시도해 주세요`, and the person can start the setting up again. (specs/window/spec.md:2809)
- `window`, A window without a holder says why: WHEN the first try runs THEN the window is empty. Settled: While a try runs, the first one included, the window shows the button, which cannot be pressed. Above it stands the text of the result before that try, or `터미널과 연결하고 있어요` during the first one. (specs/window/spec.md:2883)
- `window`, The menu holds what the app does itself: WHEN the person opens `보기` THEN it has one item, which makes the text larger. Settled: The items for the size of the text are in `보기`: `글자 크게`, `글자 작게` and `글자 크기 되돌리기`, which gives the text the described size. Their keys are `cmd+=`, `cmd+-` and `cmd+0`, unless the configuration binds them. (specs/window/spec.md:3092)
- `lisp`, The core forms do what R7RS says: WHEN a function that nothing calls yet holds a form that is not well made, such as `(if)`, `(let ((x)) x)` or `(lambda (x x) x)` THEN loading accepts it, and it gives `#f` when it runs. Settled: A form that is not well made is an error that loading gives before anything is evaluated, also in a function that nothing calls. (specs/lisp/spec.md:89)
- `lisp`, The functions on values carry the names of Scheme: WHEN a configuration calls `(round 2.5)` THEN it gets 3. Settled: Each of these functions that R7RS defines gives the result that R7RS gives for the arguments that this language takes. (specs/lisp/spec.md:289)
- `lisp`, An error names its place and what was expected: WHEN an error of the kind `type` finds a string of 8 MiB THEN the error and the log hold it whole. Settled: What it holds of a value that was found takes at most 64 KiB: of a longer one it holds a part, and the error keeps its kind. (specs/lisp/spec.md:596)
- `lisp`, A node is made by a function of its kind: WHEN a `text` has no `:color` in the dark appearance THEN it is black. Settled: A text without `:color` has the `:foreground` of the present appearance, without `:size` 13 points, and without `:weight` and `:font` the regular font of macOS. (specs/lisp/spec.md:1695)
- `lisp`, The default window has the agent list at the left: WHEN the person clicks the button of a tab or `새 탭` in the default tab bar THEN nothing happens. Settled: The button of a tab shows that tab and is marked while the window shows it, and `새 탭` opens a tab. (specs/lisp/spec.md:2582)
- `lisp`, The check draws views that the user may not have yet: WHEN a part fails only for a tab without a `:message`, or on a value of `:seen`, `:focus` or `:appearance` THEN it passes the check. Settled: `hanji check` builds each part with these views: no tab, one tab, 64 tabs among which each `:condition`, each `:status`, each `:kind`, each value of `:seen` and a tab with and one without a `:message` occur, a name of 1 KiB with Korean letters and emoji, an open drawer that has the keys, a window of 480 by 320 points, the dark appearance, and a lost connection. (specs/lisp/spec.md:2693)
- `lisp`, The check finds more than one error in one run: WHEN the form that defines a name cannot be read THEN the check also reports the name as unknown where it is called. Settled: It does not report a name as unknown whose own `define` holds an error of reading. (specs/lisp/spec.md:2722)
- `lisp`, `hanji format` writes the files that it is given: WHEN a write fails or is ended THEN the file is left cut off. Settled: After a write that failed or was ended, the file holds its old text or the formatted text, whole. (specs/lisp/spec.md:2853)
- `holder`, An app without a holder has one started: WHEN a holder with running agents takes the connection and does not answer THEN the app ends it. Settled: A holder that runs and does not answer is left as it is, with the programs that it holds, and each try of the app ends with that result. (specs/holder/spec.md:64)
- `holder`, A program that outlived a failed holder is ended by the next one: WHEN a process of the group of the program ignored the hang-up THEN the next holder leaves it. Settled: When it still runs as the next holder starts, that holder ends it and the rest of its process group with SIGKILL before it takes a viewer, so that the agent of a tab does not run twice. When the program has ended and others of its group run on, the holder cannot tell that group from a later one with the same number, and ends none of them. (specs/holder/spec.md:136)
- `holder`, An act that was accepted is on disk: WHEN the write of a refused act returns late, and the holder ends THEN the next holder lets the device in. Settled: When that write returns later, the disk holds what was in force before the act. (specs/holder/spec.md:467)
- `holder`, An act that was accepted is on disk: WHEN a removal was answered `accepted` with `not-saved`, and the holder ends before a write succeeds THEN the next holder lets the removed device in. Settled: Until a write has succeeded, such an act holds in the running holder alone: when that holder ends before that, the next one has the trust from before the act. (specs/holder/spec.md:467) The app says so to the person. (specs/remote/spec.md:244)
- `holder`, A program that outlived a failed holder is ended by the next one: WHEN a program does not end at SIGKILL THEN the holder takes no viewer. Settled: The holder waits 2 seconds at most for a program that SIGKILL does not end at once, such as one that waits for a file system that does not answer, and then takes viewers. Until that program has ended, a `start` for its terminal gets `already-running`. (specs/holder/spec.md:136)
- `holder`, A program that outlived a failed holder is ended by the next one: WHEN a program is started while the records cannot be saved, and the holder fails THEN the next holder does not end the program. Settled: A program that is started while the records cannot be saved is not in them until a write succeeds, so that the next holder does not know it before that, and does not end it. (specs/holder/spec.md:136)
- `holder`, A fault in one engine keeps its program: WHEN an engine does not return from a call THEN the holder waits for it. Settled: An engine that does not return from a call has not failed: the spec `engine` promises that each call returns, and the holder watches none. (specs/holder/spec.md:308)
- `holder`, The holder knows which tab a person looks at: WHEN the device of a viewer sleeps or loses its net THEN the viewer counts as looking for up to 45 seconds, and a `done` of that time counts as seen. Settled: A viewer on another device whose channel is found cut, as the spec `remote` says, has looked at nothing since the last frame that came from its device: a `done` that was reported after that frame, and that counted as seen through the `looking` of that viewer alone, counts as not seen from then on. (specs/holder/spec.md:1035)
- `holder`, What waits for a viewer is bounded: WHEN an `input refused` does not fit THEN it is dropped, and the viewer names too few refusals. Settled: What does not fit is made once there is room, from the state of that moment, so that no change, no answer, no `input refused` and no `size refused` is dropped. (specs/holder/spec.md:1247)
- `holder`, What waits for a viewer is bounded: WHEN a `clipboard` does not fit THEN it is dropped without a word. Settled: Of the texts that the program of one terminal asked to copy meanwhile, the viewer gets the last one. (specs/holder/spec.md:1247)
- `holder`, A screen says which rows of the terminal it shows: WHEN a screen does not fit at once THEN its parts are made from the reads of two moments. Settled in the requirement `What waits for a viewer is bounded`: As long as the rows keep their numbers, the parts of one screen may come from the reads of two moments, and each part names the rows that it holds. (specs/holder/spec.md:1247)
- `holder`, A command that stops itself goes on: WHEN the person presses Ctrl-Z and the command has a child in its group THEN the holder continues the command alone, and the child stays stopped. Settled: When that program stops, the holder continues its process group at once with SIGCONT, except after a stop by SIGTTIN or SIGTTOU. (specs/holder/spec.md:1596)
- `holder`, A command that stops itself goes on: WHEN SIGTTIN or SIGTTOU stopped a command THEN it stays stopped, its terminal says `running`, and nobody is told. Settled: A program that they stopped stays `running`, so that a `start` for its terminal gets `already-running`, and closing the tab ends it. (specs/holder/spec.md:1596)
- `holder`, Input that a program does not read is bounded: WHEN input waits as its program ends THEN the program that is started next reads it. Settled: Input that waits when its program ends goes with that program, and no program that is started in the terminal later reads it. (specs/holder/spec.md:1852)
- `holder`, Input that a program does not read is bounded: WHEN the person presses Ctrl-C while input waits for a program that does not read THEN the byte waits behind that input. Settled: The byte of Ctrl-C that is sent while input waits for a program waits behind that input, so that it does not end a program that never reads. Closing the tab ends such a program. (specs/holder/spec.md:1852)
- `holder`, A size that a terminal cannot take changes nothing: WHEN a size was refused for want of memory THEN the holder does not try it again. Settled: After a `no-memory` the holder tries the room of the viewer that decides again every second until the engine takes it, and sends no further `size refused` for these tries. (specs/holder/spec.md:2018)
- `holder`, No key is lost or doubled in a handover: WHEN a request was handled and its answer still waits at the `closing` THEN the viewer gets no answer and is not told. Settled: The answers to the requests among them go out before that `closing`, for which the holder waits 2 seconds at most. A request among them whose answer did not come by the `closing` gets none: the viewer gives it up then, and learns what holds from the lists that it gets as it attaches again. (specs/holder/spec.md:2490)
- `holder`, Records that cannot be read are kept aside: WHEN an agent outlived a failed holder and the records cannot be read THEN the agent runs on in no tab. Settled: A program that outlived a failed holder is known by the records alone: when they cannot be read, it is not ended and belongs to no tab. (specs/holder/spec.md:2662)
- `holder`, Records that cannot be read are kept aside: WHEN the read of the records does not return THEN the holder takes no viewer. Settled: While the read of the records has not returned, the holder takes no viewer, so that no write goes over records that were not read. (specs/holder/spec.md:2662)
- `engine`, The cursor is saved and restored: WHEN a program chose line drawing and sent `CSI ? 6 h`, saved no cursor and sends `ESC 8` THEN the line drawing and the counting from the margins stay. Settled: Restored without a saved one, the cursor goes to row 1, column 1 of the screen with the default look, the character set is ASCII again, and places count from row 1 of the screen. (specs/engine/spec.md:535)
- `engine`, Links: WHEN a program begins a link whose address in UTF-8 holds a control character THEN the link begins with that address. Settled: Neither is one whose address is not UTF-8, or whose address or `id` holds one of the characters U+0080 to U+009F. `7F` and a control byte below `20` that does not end the sequence are left out of the address and of the `id`. (specs/engine/spec.md:1018)
- `engine`, The soft reset: WHEN a program set a title, a directory and tab stops and sends `CSI ! p` THEN these are gone too. Settled: The place of the cursor, the title, the directory, the tab stops, the keyboard stacks and every other mode stay. (specs/engine/spec.md:1204)
- `engine`, The wrap waits for the next character: WHEN a wrap is pending, and a program ends a link with `OSC 8 ; ; ST` or sends a title and then writes `x` THEN the wrap is dropped, and `x` takes the place of the last character. Settled: A look, a query, another mode and an OSC that does not move the cursor leave it pending. (specs/engine/spec.md:1415)
- `engine`, The keyboard flags of a program are kept in a stack: WHEN a program sends `CSI = 5 u` without the way THEN the flags stay as they were. Settled: `CSI = flags ; way u` changes those in force: it replaces them for 1 and without a way, adds for 2 and takes away for 3, and makes an entry when the stack is empty. (specs/engine/spec.md:2444)
- `window`, Changes are told at most once a second: WHEN the program of the focused terminal writes for a minute without a pause THEN the app gives no notice until the output pauses, and one notice then Settled: A change that waits is told when the second since the last telling is over, also while further changes follow and also when the focused terminal does not change. (specs/window/spec.md:2734)
- `window`, Changes are told at most once a second: WHEN a tab closes or the status of a row changes while the focused terminal stays still THEN the elements that the interface holds stay the old ones for minutes, until that terminal changes next Settled: the same sentence, and: A hidden window is told nothing, and the interface holds the present elements when the window is shown again. (specs/window/spec.md:2734)
- `window`, A press acts on the element that was told last: WHEN a row has a command for a click and another for a double click, and the user presses it twice within the double-click time of macOS THEN the second press runs the double-click command Settled: A press of a node runs the command that the node has for a click, however soon it follows another press. No press runs the command for a double click. (specs/window/spec.md:2778)
- `engine`, The clipboard is written and never read: WHEN a program sends base64 with a line feed inside, as a tool that wraps its base64 output gives for a longer text THEN the engine takes the data as not decodable and the caller gets nothing Settled: Control characters in the data are taken out before the data are decoded. (specs/engine/spec.md, the requirement `The clipboard is written and never read`)

Dropped:

- `engine`, The bell: WHEN two callers read the same terminal, a program sends `BEL`, and the first caller reads before the second THEN the first is told of the bell, and the second is not The engine has one caller for its reports, the holder, which sends a bell to every attached viewer; the spec `holder` has a scenario for it.
- `engine`, The rules of the parser hold for every state and every byte: The row `Rules of the parser` of the check table of the design now covers three requirements It asks nothing of the delta; the row of the design part has to name the three requirements.
- `holder`, An app without a holder has one started: WHEN the holder can be reached 8 seconds after the app was opened, 3 seconds after the app got `holder-not-started` THEN the app stays without a holder until it is quit and opened again The spec window owns what the person does after the result, and its scenario rejects an app that has to be opened again.
- `holder`, A holder that the user switched off stays off: WHEN the app got `holder-switched-off`, and the user turns the item on again while the app is open THEN the app stays without a holder until it is quit and opened again The same button of the spec window brings the app back after the person turned the item on.
- `holder`, A holder that failed is started again: WHEN something other than a logout or a shutdown sends SIGTERM to the holder, which then ends with 0 THEN no holder runs until the app is opened or the user logs in again, and no other device reaches the computer meanwhile The design part allows it: an end with 0 is not started again by the system, and an app that finds no holder has one started.
- `holder`, The holder writes what happened to a log: WHEN the holder takes an act on trust, such as one that lets a device in or takes one off, or refuses one THEN the log has no entry for it The spec remote owns the log of access. The requirement here now points to it.
- `holder`, The holder takes a signed act once: the signature covers it (missing: no scenario: an old signed act that is handed over with a fresh number put in the place of its own passes all five, since the scenario "An act is handed over again" sends the same bytes) The spec remote owns what the signature covers, and its scenario puts a fresh number into an old act.
- `holder`, A viewer sends these messages: A sequence number also names the engine that gave it (missing: no scenario of this requirement) A scenario of the requirement on a viewer that comes back shows it in this delta: a number that does not name its engine would hide old rows there.
- `holder`, The holder sends these messages: WHEN a program asks to copy a text that does not fit a message of 1,048,576 bytes THEN no viewer gets `clipboard`, and nobody is told that nothing was copied The spec engine bounds a copied text to 1,000,000 bytes, which fits a message of 1,048,576.
- `holder`, Input reaches the program complete and in order: WHEN a viewer pastes a text that is larger than one message (1,048,576 bytes, line 399) and so sends it in several, and another viewer types a key or the engine replies meanwhile THEN the key or the reply reaches the program in the middle of the pasted text The largest paste fits one message, whose bytes stay together.
- `holder`, A holder has 128 terminals at most: WHEN the programs of several hundred tabs have ended, and the person leaves the tabs open and opens more THEN the holder takes each new tab, and keeps the screen and the history of every ended one, so that its memory grows without a bound The spec tabs bounds the tabs, the ended ones included, and with them the screens that are kept.
- `holder`, A Mac on its power adapter stays awake while it is open to other devices: Raised by the sorting: `caffeinate -s` prevents more than the sleep of an idle system, and whether a laptop on its power adapter still sleeps with a closed lid while it runs was not checked. `remote` promises that sleep. A try on a laptop on its power adapter has to show it, or that sentence must say what holds there.
- `lisp`, An operation on tabs asks the holder and gives its answer: WHEN a command calls `(open-drawer id)` for the shown tab while the agent has the focus THEN the drawer opens and the keys go on to the agent, so what the user types for the shell is typed into the agent The spec `tabs` owns where the keyboard is, and its scenario opens the drawer by its key.
- `lisp`, A command waits for at most 15 seconds: WHEN a command ended with `limit-waiting` in its `(open-tab)`, and the holder opens the tab 5 seconds later THEN the window changes to that tab while the user types in another one, so the next letters go to the new agent The spec `tabs` owns which tab a viewer shows and allows this for each tab that the viewer asked for, whenever the holder opens it; a late answer has no scenario of its own there.
- `lisp`, Operations on the app act on this window only: WHEN the tab bar and the agent list each hold a text with `:name-of 3`, and a command calls `(edit-name 3)` THEN a field to edit the name opens in both places at once The spec `window` settles it and shows it with the tab bar and the agent list.
- `lisp`, Commands run one at a time in the order of their keys: WHEN the user holds the key of `new-tab` or of `close-tab` down THEN each repeat of the key that macOS sends runs the command once more, so many tabs open or close, and up to 64 of them after the key was let go The run that sorts `window` wrote this sentence and the scenario at the same time as this run.
- `lisp`, A key is written as modifiers and a name: WHEN the Korean input source is on, and the user presses `cmd` with the key that gives `ㅅ` there and `t` in the English one, with `cmd+t` bound THEN the key counts as `cmd+ㅅ`, which nothing binds, so no command of a letter runs until the user changes the input source The spec `window` settles it and shows it with the key `ㅅ`.
- `tabs`, Enter starts the agent of an ended tab again: WHEN the person presses Enter in an `ended` tab THEN the history of the agent before is gone, and what it wrote cannot be scrolled to The spec `holder` owns the history of a terminal and requires this behaviour.
- `tabs`, The agent list has one row a tab in the order of the tabs: WHEN there are more tabs than rows that fit the window, and a tab whose row does not fit becomes `blocked` THEN nothing in the window tells that an agent waits The design accepts this as the cost of a list that keeps the order of the tabs.
- `tabs`, The status of a tab is what its agent reported: WHEN an agent ended with a record that is `working` or `blocked`, and Enter starts an agent in the same terminal that has reported nothing yet THEN the tab has the status of the agent before The spec `engine` owns the life of a record and forbids it, and a `done` or an `error` goes too, since a terminal gets a new engine when it is started again (specs/holder/spec.md:430).
- `tabs`, The status of a tab is what its agent reported: WHEN an agent reports `blocked` with the kind `permission` and the message `파일 삭제` THEN the tab has the message, and no part of the window shows it The design allows it, and the configuration reads the message as `:message` (specs/lisp/spec.md:607).
- `tabs`, The default keys act on tabs: these keys act as the table says in a viewer The five keys that the finding names are pressed in these scenarios of the requirements that own their acts (specs/tabs/spec.md:38, 1020, 549, 610, 620 and 1141), and a second scenario would repeat them.
- `tabs`, The default keys act on tabs: WHEN the input source is Korean and the person presses the keys of `cmd+t`, `cmd+j` or `cmd+w` THEN nothing happens, because the key gives `ㅅ`, `ㅓ` or `ㅈ` The spec `window` owns how a key is matched, forbids it and rejects it in a scenario.
- `tabs`, The commands for Claude Code report its session: WHEN a tab runs Claude Code from `claude-command`, and Claude Code works, waits for a permission or finishes THEN it reports its session and no status, so its row shows the name alone and `cmd+w` always asks Claude Code reports its status by itself from 2.1.295 on when the terminal answers this query (domains/terminal-emulation/agents.md of Home, section Program status), so no command and no settings file has to make it; this was read and not run.
- `window`, The named colours are those of the description: WHEN the description leaves out the named colour 5 or the colour of the cursor THEN the app draws it in black The spec `lisp` owns what an entry that is left out gives, and has scenarios for a table without some entries.
- `window`, The cursor has the shape that the program set: WHEN the description gives no shape and the program set none THEN no cursor is drawn The default configuration sets every option, so a shape is always given. The finding rests on a description without a shape, which cannot be.
- `window`, The user changes the size of the text: WHEN the user made the text larger, and a changed configuration with another size comes into force THEN the terminals keep the size of the user, and the new size of the configuration is not seen The spec `lisp` owns how long the size holds, and has a scenario for a configuration with another size.
- `window`, The user changes the size of the text: WHEN the user made the text larger, quits the app and starts it again THEN the text has the size of the description again The sentence says that the size holds until the app ends. No scenario of `lisp` shows the end of the app.
- `window`, The font size stays between 6 and 72 points: WHEN the description gives a size of 200 points THEN the text is drawn at 200 points A size outside of the range is an error of the option in `lisp`, whose scenario names the size 5.
- `window`, The window changes to another holder in one frame: WHEN the user chose 회사 맥 and it cannot be reached THEN the window goes on showing the holder before and tells nothing The spec `remote` owns what is told when a computer cannot be opened, and has a scenario for it.
- `window`, A click is a press and a release on one node: WHEN a row runs a command on a click and holds a mark that runs another one, such as closing the tab, and the user clicks the mark THEN both commands run The spec `lisp` owns which node takes a click.
- `window`, A name is edited in the place of its text: WHEN the configuration shows the name of the tab in no text, and the user presses the key that edits it THEN nothing happens and nothing is told The spec `lisp` owns the refusal, and has a scenario for it.
- `window`, The field for a name stays while a text shows the name: WHEN the user edits the name of one tab and clicks the row of another tab THEN the other tab is shown, and the field for the first stays open and takes the keys that the user types for the second The spec `tabs` owns how the field closes, and has the scenario "The person changes their mind".
- `window`, Backspace takes a composition back letter by letter: WHEN the composition is `안` after the text `가나다`, and the user holds Backspace for two seconds THEN the composition is taken back, and the repeats after that do nothing, so that `가나다` stays The repeats belong to the input method that took the press, so the text before the composition stays. No scenario shows it for Backspace.
- `window`, A program that asks for a colour gets the one on the screen: WHEN two devices with different colours show the same terminal, and the program asks for the background while the person works at the first one THEN the answer holds the background of the second one, because it attached last The spec `holder` owns which viewer gives the colours, and the last one that told them does.
- `window`, The app and the holder take at most 120 MB together: WHEN the user has 30 tabs instead of 11 THEN the app and the holder take 10 MB more for each further tab, 310 MB in all The behaviour is allowed: the 120 MB are for the 11 tabs of the measured state, and a further terminal is bounded by the engine alone. No tighter number for one more tab is written anywhere, and this run gave none, since none was measured.
- `window`, A menu item puts the default configuration in force: WHEN the user chose `기본 설정 사용`, quits the app and starts it again THEN the configuration of the user is in force again, and the item has no check mark The spec `lisp` owns how long the choice lasts, and has the scenario "The app starts again after the item was picked".
- `window`, Permissions outlive a build: WHEN the bundle, signed with a certificate that Apple did not issue, is downloaded to another Mac and opened there THEN macOS refuses to open it The design of the unit answers it: the certificate is of our own and not from Apple, and a download with a browser is given up for now.
- `window`, The kitty keyboard flags of the screen decide the form of a key: Values that the run wrote from memory of the xterm and kitty forms, not from a run: `CSI 1;2A`, `CSI 27;1:2u`, `CSI < 32;3;5 M` and `CSI < 35;3;5 M` Compared today with the pages of kitty (keyboard protocol) and of xterm (ctlseqs, modified keys): the form of the repeat and of both motions stands there, and `CSI 1;2A` follows from the table of modifiers and the form of the cursor keys, which the page does not write out for this key. Nothing had to change. No program was run.
- `remote`, The approving device shows a code for one new device: 4 digits name the room at the relay The scenario of the next requirement shows it.
- `remote`, The approving device shows a code for one new device: the last digit checks the other 11 The scenario of the requirement on a slip of the finger shows it.
- `remote`, A device is in at most one group of a kind: WHEN a device that left an organisation group, or was removed from it, founds or joins another organisation group THEN it is refused with `already in a group`, and the only way on is to set up remote access anew, by which it also loses its place in the personal group This sentence and the row `already in a group` (its first group of that kind) say so: a device changes its organisation with new keys alone. What it loses by that is now said before the keys are made.
- `remote`, An administrator makes another administrator: WHEN an organisation wants to take the part of an administrator from a device that stays a member THEN there is no act for it: the device has to be removed, and comes back only with new keys The design part of `remote` allows it and names it as a cost.
- `remote`, Removals that cross both hold: WHEN a device that knows of its own removal signs removals of the members that are left, afterwards THEN every device that gets them takes them, and the members that are left are out of the group for good The sentence allows it, and the design part of `remote` (The record is a set of statements and not a chain, Cost) names it: a removed device that kept its keys can throw members out and let nobody in.
- `remote`, A place in an organisation group ends after ninety days: WHEN a device that has been an administrator for 200 days stops being one, because the removal of the device that made it one did not keep that THEN its place ends at once, because its approval is older than 90 days The sentence answers it: the 90 days run from the signing of the approval, so such a place ends at once until an administrator renews it. It is also the side that lets less in.
- `remote`, The holder alone decides which device opens a shell: WHEN a program deletes a removal from the file of the record, or puts an older copy of the file in its place THEN the holder lets the removed device in, until the removal arrives again A genuine relay gives a missing removal back before the computer opens a channel (scenario `A computer was off during a removal`), so what is open is a program of the user that puts older files in place while the relay holds the removal back as well, and the same for the list, which no relay holds. Options: (1) a stated limit: a program of the user that replaces the files can bring back what was taken away, as it can already use the shells of that computer; costs nothing, and lets a stranger back in who worked through such a program; (2) the holder keeps a count of its trust in the keychain, bound to the signed build, and opens no channel when the files are older than the count; closes it against other programs, needs a trial of what the keychain does with the team's own certificate, and a restored backup then closes the computer until its person turns 다른 기기에서 열기 on again. A signature of the device key over the files closes nothing, since a program of the user can use that key and an old state keeps its signature. The run recommends (2) if the trial holds and (1) as a written limit until then.
- `remote`, A frame has a largest size: WHEN a viewer sends the frames of one message without ever ending the message THEN the holder gathers them in memory until the computer has none left The spec `holder` owns the largest message and bounds it for every carrier; its scenario rejects the behaviour.
- `remote`, A computer that the window left has no channel: The window shows one holder at a time The spec `window` owns it and its scenario shows it.
- `remote`, A viewer on another device does what the app on the computer does: Of the purposes that a first message can name, a viewer on another device has `attach` alone The spec `holder` owns it and its scenario shows it.
- `remote`, A viewer on another device does what the app on the computer does: WHEN the configuration of the viewing device and the one of 회사 맥 set different folders and commands for a new tab, and the person opens a tab from the viewing device THEN the tab opens in the folder and with the command that the viewing device sets, also when 회사 맥 has no such folder The spec `tabs` allows it, and gives `folder-missing` where the computer has no such folder.
- `remote`, A pairing room is short and small: A room takes one approving and one new device The scenario of the requirement that a code allows one attempt shows it.
- `remote`, A device talks to the genuine relay alone: WHEN a certificate authority that a company or a program put into the Mac signed a certificate for the name of the relay, and its server answers THEN the device connects to that server and gives it the records with the names and the public keys of the group The sentence allows it, and the design part (The connection to the relay uses the WebSocket of the system) says why: no trust in a channel rests on TLS, and such a server learns what the relay may learn.
- `remote`, A record is bounded: A full record refuses a removal with `record is full`. The lead session kept it: the record holds 256 statements for removals alone. What arrives from another member at a full record is settled in the new requirement on too many statements.
- `window`, Hanji.app holds its four programs: "for everything that this spec has the app decide" had no scenario. The clause was taken out. The sentence now says which two programs the word app names in this spec, and requires nothing.
- `window`, Hanji.app holds its four programs: WHEN another program of the user starts `hanji-enclave` and writes to its pipe THEN it signs with the device key. The design of `remote` allows it as a stated limit: the wrapped key is not bound to the program that made it, and a program that runs as the user can already use the shells of that computer. `hanji-enclave` keeps no key and each request carries the wrapped key, so it gives such a program nothing that CryptoKit does not give it. A key that opens something for another person asks for the presence of the user through a dialog of the system.
- `window`, Permissions outlive a build: WHEN the bundle, signed with a certificate that Apple did not issue, is downloaded on another Mac and opened THEN macOS refuses it. The decision of the design `A build is signed with a certificate of our own` names it as the cost: a build reaches another computer from the repository or with a script, and not with a browser. A Developer ID with notarisation is rejected for now and can follow.
- `lisp`, Operations on the app act on this window only: "ask the holder for no change of the tabs". The scenario "The holder is asked for no change" shows it.
- `holder`, A fault in one engine keeps its program: WHEN an engine does not return from a call THEN the holder waits for it. It has no scenario: the sentence allows it, since the spec `engine` promises that each call returns and the holder watches none.
- `holder`, What waits for a viewer is bounded: WHEN a screen does not fit at once THEN its parts come from the reads of two moments. It has no scenario: the sentence allows it as long as the rows keep their numbers, and a screen made from one read alone would never be whole for a slow viewer of a program that prints without end.
- `holder`, Records that cannot be read are kept aside: WHEN the records cannot be read and a program outlived a failed holder THEN it runs on in no tab. It has no scenario: the sentence allows it, since the program is known by the records alone.
- `engine`, The cursor is saved and restored: "or behind its cell when that is empty". The scenario "It was saved with a pending wrap and its character was erased" shows it.
- `remote`, A person reads why an act was refused: the text that the app shows for an act that takes trust away and is not saved says that the act no longer holds when the computer or hanji starts again before it is saved. The scenario "A removal is in force and not saved" shows it.

Not searched: the requirements and the scenarios that the sortings of the five rounds added after their search, the paragraph of `A state that cannot be read is refused` on what the read does not check among them, and the sentences that the writing of tests handed back after the third round. The first search read 611 requirements and 1341 scenarios, the second 5 requirements, the third 130 requirements, the fourth 2 requirements and the fifth 3 requirements, each as they then stood, and the deltas hold 652 requirements and 2436 scenarios.
