# windows

## Purpose

hanji on Windows is four of its five programs on macOS: the window program, `hanji-app`, the holder and the program of the keys. The fifth, `hanji-service`, offers a service of macOS. This spec says what holds on Windows 11 for a processor of the kind x86_64, where the form differs from the other specs: the programs and how they are built, how the holder holds the program of a tab, how an app reaches the holder, where the files are, how the keys of the computer are made and used, and what the window program draws and sends.

What a tab is, what the bytes of a program do to a screen and what `hanji-app` draws are in the specs `tabs`, `engine`, `holder` and `window`. A requirement of those specs that this spec does not name is not promised for Windows yet.

## Requirements

### Requirement: hanji for Windows is four programs

The build for the target `x86_64-pc-windows-msvc` gives `hanji.exe`, the window program, `hanji-app.exe`, `hanji-holder.exe` and `hanji-enclave.exe`, the program of the keys. `hanji-app.exe` and `hanji-holder.exe` are built from the crates that give `hanji-app` and `hanji-holder` on macOS. `hanji-enclave.exe` answers the requests that `hanji-enclave` answers on macOS, and is a program of its own for Windows. Each of the four, started with `--version`, prints its name, the version of the crates and the commit of the build, and ends with 0.

#### Scenario: The programs of a build

- **WHEN** hanji is built for `x86_64-pc-windows-msvc` and each of the four programs is started with `--version`
- **THEN** each prints `<its name> <the version> <the commit>` and ends with 0

#### Scenario: The crates of the two programs

- **WHEN** the packages of the workspace that give `hanji-app.exe` and `hanji-holder.exe` are listed
- **THEN** they are `hanji-app` and `hanji-holder`, the packages that give the two programs on macOS

#### Scenario: The requests of the program of the keys

- **WHEN** `hanji-enclave.exe`, which a package of its own gives, gets each of the five requests that `hanji-enclave` gets on macOS, and bytes that are none of them
- **THEN** it answers each in the form of that program, and ends with the exit status that it has for each failure

### Requirement: hanji opens one window on Windows

Started without a console, such as from the Explorer, hanji shows its one window. The quick terminal of the spec `quick-terminal` is a second one, and a start does not show it. None of the four programs opens a console window.

#### Scenario: A start from the Explorer

- **WHEN** `hanji.exe` is started by a program without a console, for a folder for which no holder runs
- **THEN** `hanji.exe`, `hanji-app.exe` and `hanji-holder.exe` run, and the windows of their processes that are on screen are the one window of `hanji.exe`

#### Scenario: A start with a key of the quick terminal

- **WHEN** `hanji.exe` is started with a file of lines that holds `bind global:ctrl+opt+enter toggle-quick-terminal`, and the key is not pressed
- **THEN** the windows of the processes of hanji that are on screen are the one window of `hanji.exe`

#### Scenario: The first press

- **GIVEN** `hanji.exe` that was started by a program without a console, with the file of lines of the scenario before, and a holder without a quick shell
- **WHEN** the person presses the key
- **THEN** the second `hanji-app.exe` and the quick shell run, and the windows of the processes of hanji and of the quick shell that are on screen are the one window of `hanji.exe` and the quick terminal

#### Scenario: The program of the keys is started

- **WHEN** the app or the holder starts `hanji-enclave.exe`
- **THEN** it is started without a console, so that no window of it is on the screen

### Requirement: The code for Windows holds no unsafe

The check of the Rust code runs for the target `x86_64-pc-windows-msvc` over every crate of hanji that is built for Windows, and refuses `unsafe` in each form: a block, a function, an implementation, and an attribute that allows it.

#### Scenario: The code as it stands

- **WHEN** the check runs for the target of Windows over the crates of hanji
- **THEN** it ends with 0

#### Scenario: A form of unsafe

- **WHEN** the check runs over a copy in which a file of `hanji-window` or of `hanji-system` holds an `unsafe` block, an `unsafe fn`, an `unsafe impl`, or `#[allow(unsafe_code)]`, each in turn
- **THEN** each run ends with another status and names that file

### Requirement: The crates without system calls pass their tests on Windows

The tests of `hanji-protocol`, `hanji-engine`, `hanji-lisp`, `hanji-configuration`, `hanji-trust`, `hanji-channel` and `hanji-catalog` pass on Windows as they are written: none is left out or changed for Windows.

#### Scenario: The tests on Windows

- **WHEN** the tests of those crates run on Windows and on macOS
- **THEN** each run on Windows ends with 0, and runs as many tests as the run on macOS

### Requirement: The holder holds the program of a tab in a pseudo console

On Windows the holder starts the program of a terminal in a pseudo console of the columns and rows of the terminal. What a viewer sends as input reaches the program complete and in order, what the program writes reaches the screen of the terminal, and a new size of the terminal reaches the pseudo console.

#### Scenario: Output

- **WHEN** a tab is started whose command is `cmd.exe /c echo hanji-on-windows`
- **THEN** the screen of its terminal holds a line `hanji-on-windows`

#### Scenario: The size at the start

- **WHEN** a tab is started for a terminal of 80 columns and 24 rows, with a command that prints the width and the height of its console window
- **THEN** the screen holds 80 and 24

#### Scenario: Input

- **WHEN** the command of the tab is `cmd.exe`, and a viewer sends the input `echo typed-on-windows` and Enter
- **THEN** the screen of the terminal holds a line `typed-on-windows` that is not the line of the prompt

#### Scenario: A long input

- **WHEN** the program of the tab writes each line that it reads to a file, and a viewer sends 20,000 lines `line <n>` in one input
- **THEN** the file holds the 20,000 lines in their order

#### Scenario: A new size

- **WHEN** a viewer gives the terminal 100 columns and 30 rows, and then the program prints the width and the height of its console window
- **THEN** the screen holds 100 and 30

### Requirement: A command is found on Windows as the user finds it

The holder looks for the program of a command in the folders of its `PATH`, with the endings of its `PATHEXT`. A file that the command interpreter runs, with the ending `.cmd` or `.bat`, is started through `cmd.exe`. A command whose program is not found, and that the holder does not start in a distribution of WSL, starts nothing, and the start fails with its reason as the spec `holder` says of a start that fails.

#### Scenario: A program that the PATH alone gives

- **WHEN** the `PATH` of the holder names a folder that holds `only-here.exe`, which prints `found`, and the command of a tab is `only-here`
- **THEN** the screen holds `found`

#### Scenario: The endings that the holder has

- **WHEN** the `PATHEXT` of the holder is `.CMD`, a folder of the `PATH` holds `only-here.exe` and no `wsl.exe`, and the command of a new tab is `only-here`
- **THEN** no program is started, and the opening fails with a reason that names the program

#### Scenario: A file of the command interpreter

- **WHEN** a folder of the `PATH` holds `shim.cmd`, which prints `from-a-shim`, and the command of a tab is `shim`
- **THEN** the screen holds `from-a-shim`

#### Scenario: A file with the ending bat

- **WHEN** a folder of the `PATH` holds `batch.bat`, which prints `from-a-batch`, and the command of a tab is `batch`
- **THEN** the screen holds `from-a-batch`

#### Scenario: No such program

- **WHEN** the command of a new tab names a program that no folder of the `PATH` holds, and no folder of the `PATH` holds `wsl.exe`
- **THEN** no program is started, and the opening fails with a reason that names the program

#### Scenario: No distribution

- **WHEN** the command of a new tab names a program that no folder of the `PATH` holds, a folder of the `PATH` holds `wsl.exe`, and the user has no default distribution of WSL
- **THEN** no program is started, `wsl.exe` among them, and the start fails with a reason that names the program

### Requirement: The start command on Windows is claude with the settings of the reports

On Windows the default command of a new tab is `claude` with the argument `--settings` and a JSON text, and the default command that resumes a session is `claude --resume` with the session and the same two arguments. The JSON text gives Claude Code one hook for each of the events `SessionStart` and `UserPromptSubmit`, of the type `command` and without a matcher, so that it runs at each start of a session and at each prompt. The command of both hooks is `"$HANJI_HOLDER" report --folder`, then the folder of hanji of the app, as an absolute path and written as one word in the single quotes of a POSIX shell, and then `--home "$HOME"`, with which the shell of the hook names its own home folder.

#### Scenario: The default commands

- **WHEN** `hanji-app.exe lines` prints the default configuration on Windows, for a user whose folder of hanji is `C:\Users\person\AppData\Local\hanji`
- **THEN** the line of `new-tab-command` gives `claude`, `--settings` and a JSON text whose hooks of `SessionStart` and of `UserPromptSubmit` are each one entry that holds no `matcher` and the one hook of the type `command` with the command `"$HANJI_HOLDER" report --folder 'C:\Users\person\AppData\Local\hanji' --home "$HOME"`
- **AND** the line of `new-tab-resume-command` gives `claude`, `--resume`, `{session}` and the same two arguments

#### Scenario: A folder with a quote in its name

- **WHEN** the folder of hanji of the app is `C:\work\it's here`
- **THEN** the command of the hooks is `"$HANJI_HOLDER" report --folder 'C:\work\it'\''s here' --home "$HOME"`

#### Scenario: A folder that is named from the folder of the app

- **WHEN** `hanji-app.exe` is started in `C:\work` with `--folder` and `data`
- **THEN** the command of the hooks is `"$HANJI_HOLDER" report --folder 'C:\work\data' --home "$HOME"`

### Requirement: The end of a program is told on Windows

When the program of a terminal ends, the holder takes the output that is left into the screen of the terminal, for 10 seconds at most after the end, and gives the terminal the state `ended` with the status of the program. It ends each program that the program of the terminal started and that still runs: one that stays in its console, also when it prints without end, and one that was started with a window of its own. An ended tab is started again as the spec `tabs` says.

#### Scenario: A program that ends

- **WHEN** the command of the tab is `cmd.exe /c "echo last-line & exit 7"`
- **THEN** each viewer gets the end with the status 7, and a screen of the terminal that holds the line `last-line`

#### Scenario: A program that is left in the console

- **WHEN** the program of the tab starts a `ping -t localhost` that stays in its console, and ends itself
- **THEN** the end of the tab is told, and within 5 seconds that `ping.exe` does not run

#### Scenario: A program that is left prints without end

- **WHEN** the program of the tab starts a program that stays in its console and prints without end, and ends itself
- **THEN** the end of the tab is told within 15 seconds, and within 5 seconds of it that program does not run

#### Scenario: A program with a window of its own

- **WHEN** the program of the tab starts a program with `start /min`, and ends itself
- **THEN** within 5 seconds of the end of the tab that program does not run

#### Scenario: An ended tab is started again

- **WHEN** the person types `exit` and Enter in a tab that runs `cmd.exe`, and then presses Enter in the ended tab
- **THEN** a new `cmd.exe` runs in the tab and its prompt is shown

### Requirement: The programs of the tabs end with the holder on Windows

When the process of the holder ends on Windows, also when it is ended from outside without a chance to act, each program that it started ends with it, and each program that those started, also one with a console of its own.

#### Scenario: A holder that is ended

- **WHEN** the command of a tab is `cmd.exe`, a `ping -t localhost` runs in it, a second one was started from it with `start` in a console of its own, and the holder is ended from outside
- **THEN** within 5 seconds neither that `cmd.exe` nor either `ping.exe` runs

### Requirement: An app reaches the holder over a named pipe of the user

On Windows the holder listens on a named pipe, and on no socket file. At each start it makes the name of the pipe from random bytes and writes it to a file of its folder. The app reads the name from that file. The pipe lets in the user who started the holder and the system, and nobody else, and refuses a client that reaches it as one of another computer.

#### Scenario: Who may connect

- **WHEN** the rights of the pipe of a running holder are read, and the folder of the holder is listed
- **THEN** the rights name the user of the holder and the system with every right, and name nobody else, and the folder holds no socket file

#### Scenario: A client of another computer

- **WHEN** a client opens the pipe by the name of the computer, as `\\<computer>\pipe\<name>`
- **THEN** it is refused, and a client that opens `\\.\pipe\<name>` is let in

#### Scenario: A new name at each start

- **WHEN** a holder is started for a folder, ended, and started again
- **THEN** the two names of its pipe differ, and an app for that folder attaches to the second holder

#### Scenario: A pipe of the old name

- **WHEN** a holder ended, another process listens on a pipe of the name that the holder had, and `hanji.exe` is started for the folder
- **THEN** a new holder runs under a new name, the app attaches to it, and the other process gets no byte

### Requirement: One holder runs for a folder on Windows

A second holder for the same folder, however the path of the folder is spelled, says that a holder runs and ends with 1 without touching the first. Holders of two folders run beside each other.

#### Scenario: A second holder

- **WHEN** a holder runs for a folder with a tab and an attached app, and a second holder is started for that folder, once with the same path and once with other letter case and a closing backslash
- **THEN** each second holder ends with 1 and says that a holder runs, and the tab, the records and the attached app of the first are as they were

#### Scenario: Two folders

- **WHEN** two holders are started for two folders
- **THEN** both run, and an app for one folder sees the tabs of that folder alone

### Requirement: An app without a holder starts one on Windows

When `hanji-app.exe` finds no holder for its folder, it starts the `hanji-holder.exe` that stands beside it, for that folder, and attaches to it. The holder that it started is no part of the app: it goes on when the app and the window end, in whatever way. An app that finds a holder attaches to it, also to one of another build whose protocol it speaks, and ends no holder.

#### Scenario: The first start

- **WHEN** `hanji.exe` is started for a folder for which no holder runs, while a folder of the `PATH` holds another `hanji-holder.exe`
- **THEN** the holder that runs for that folder is the file beside `hanji-app.exe`, and the window shows a tab

#### Scenario: The window is closed and opened again

- **WHEN** the tab runs `cmd.exe`, `echo before-the-close` was typed with Enter, the window is closed, and `hanji.exe` is started again for the same folder; and the same with `hanji-app.exe` ended from outside in place of the closed window
- **THEN** each time the holder and the `cmd.exe` are the same processes as before, and the window shows the line `before-the-close`

#### Scenario: A holder of another build

- **WHEN** a holder of a build with another commit runs with a tab, and `hanji.exe` is started for its folder
- **THEN** the app attaches to that holder, which is the same process as before, and the window shows its tab

### Requirement: The files of hanji have their places on Windows

Without `--folder` the folder of the holder is `hanji` under the folder of local application data of the user, `%LOCALAPPDATA%`. The log of the holder is `logs\holder.log` in it. The configuration of the user is under `%APPDATA%\hanji`, in the files that `~/.config/hanji` holds on macOS. The holder gives its folder, also one that `--folder` names, rights for the user, the system and administrators, and for nobody else.

#### Scenario: The places after a start

- **WHEN** hanji ran once without `--folder` for a user
- **THEN** `%LOCALAPPDATA%\hanji` holds the records of the holder, and `%LOCALAPPDATA%\hanji\logs\holder.log` has an entry for the start

#### Scenario: A named folder

- **WHEN** hanji is started with `--folder` and the path of an empty folder that every user of the computer may read
- **THEN** the records and the log are written under that path, nothing under `%LOCALAPPDATA%\hanji` changes, and the rights of the named folder name the user, the system and administrators, and nobody else

#### Scenario: The rights of the folder

- **WHEN** the rights of `%LOCALAPPDATA%\hanji` are read after a start
- **THEN** they name the user, the system and administrators, and nobody else

#### Scenario: The configuration of the user

- **WHEN** `%APPDATA%\hanji\hanjirc` sets the command of a new tab to `cmd.exe`, and `hanji.exe` is started with no tab
- **THEN** the first tab runs `cmd.exe`

### Requirement: The window program of Windows speaks the messages of the window program of macOS

`hanji.exe` starts the `hanji-app.exe` that stands beside it and reads each message that the window program of macOS reads. It answers the messages that a picture waits for: it tells the room of the window, the measures of the fonts that it was told to use, and each picture that it drew. A message of a kind that it does not act on yet is read whole and passed over. When one of the two programs ends, the other ends within 1 s, as the spec `window` says of macOS. The quick terminal has a second `hanji-app.exe`, whose start and end are in the spec `quick-terminal`. It is of the same build as the `hanji.exe` that runs: where a new build was put in place meanwhile, no `hanji-app.exe` of it serves the quick terminal, which shows the text that the spec `quick-terminal` has for this. When no `hanji-app.exe` stands beside `hanji.exe`, the window says so in the words that the window program of macOS has for a missing file.

#### Scenario: The first pictures

- **WHEN** `hanji.exe` is started while a folder of the `PATH` holds another `hanji-app.exe`, and the program of the tab then writes a line
- **THEN** the app that runs is the file beside `hanji.exe`, it is told the room and the measures of the fonts, and it is told of the first picture and of the picture with the line that each was drawn

#### Scenario: A message that is not acted on yet

- **WHEN** `hanji-app.exe` sends a message of a kind that this window program does not act on, such as the one with the elements for a screen reader and the one with the text that a screen reader says, and a picture after it
- **THEN** the window program draws that picture

#### Scenario: One of the two ends

- **WHEN** `hanji-app.exe` is ended from outside while the window shows a tab, and in another start `hanji.exe` is ended from outside
- **THEN** each time the other of the two ends within 1 s, and the holder and the program of the tab run on

#### Scenario: A new build is in place at the first press

- **GIVEN** `hanji.exe` that runs with its window, whose quick terminal was not shown yet, and the programs of a new build that were put in the place of its own since
- **WHEN** the person presses a key of the quick terminal
- **THEN** the quick terminal shows `hanji가 업데이트됐어요. hanji를 종료하고 다시 열어 주세요`, the one `hanji-app.exe` that runs then is that of the window, and the window shows its tabs as before

#### Scenario: A missing app

- **WHEN** `hanji.exe` is started and no `hanji-app.exe` stands beside it
- **THEN** the window shows the words that the window program of macOS shows when a file of the app is missing

### Requirement: The window program of Windows draws the picture that hanji-app sends

`hanji.exe` draws the fills, the outlines, the cells, the lines, the labels, the text fields, the turning signs, the cursor and the clips of a picture at the places that the picture gives, and reads past the items of the other kinds. A text field is drawn with its text, the selected part on the colour of a selection, and its cursor behind the text before it. Of a text that is longer than its field, the part with the cursor is drawn, as the spec `window` says of a name. A turning sign is drawn in the form of its step. A cell is drawn with the colours of its text and of its ground, and bold, italic, underlined or struck through, as the picture says.

#### Scenario: A shell in the window

- **WHEN** `hanji.exe` is started on Windows with a configuration whose command for a new tab is `cmd.exe`
- **THEN** the window shows the list of the tabs with the name of one tab on its ground, cut at the edge of the list, the line beside the list, and the prompt of `cmd.exe` in cells with the cursor behind it

#### Scenario: An item of another kind

- **WHEN** a picture holds an item of a kind that this window program does not draw, between two fills
- **THEN** both fills are drawn

#### Scenario: Colours and faces

- **WHEN** the program of the tab writes one word in red on a blue ground, one bold, one italic, one underlined and one struck through
- **THEN** the window shows the first in those two colours, and each of the others in its face, apart from a plain word beside it

#### Scenario: The field of a name

- **WHEN** the person presses the key that renames the shown tab, whose name is `one`, and types `two`
- **THEN** the row of the tab shows `two` where the name stood, with a cursor behind the text

#### Scenario: A selected part of a field

- **WHEN** a picture holds a text field whose text before the cursor is `ab` and whose selected part is `cd`
- **THEN** `cd` is drawn on the colour of the selection, right of `ab`

#### Scenario: A cursor inside the text

- **WHEN** a picture holds a text field whose text before the cursor is `ab` and whose text after it is `cd`
- **THEN** the cursor is drawn between `b` and `c`

#### Scenario: A text that is longer than its field

- **WHEN** a picture holds a text field with room for 10 letters, with 30 letters before the cursor and none after it
- **THEN** the last letters and the cursor are drawn inside the field, and nothing is drawn outside it

#### Scenario: A turning sign

- **WHEN** a picture holds a turning sign at its first step, and the next picture holds it at its second step
- **THEN** the sign is drawn at its place both times, and the two drawings differ

### Requirement: Text on Windows is in the described font, and in Cascadia Mono without one

On Windows a family and a size that the description names are used when the family is installed. Without an installed family in the description the family is Cascadia Mono, and Consolas where Cascadia Mono is not installed. Without a size in the description the size is 14 points. A glyph that the family lacks, such as Hangul or an emoji, is taken from a font of Windows that has it.

#### Scenario: No family is described

- **WHEN** the description names no family and no size, and a row holds `ls 한글 😀`
- **THEN** `ls` is drawn in Cascadia Mono at 14 points, `한글` is drawn as Hangul with each syllable two cells wide, and the emoji is drawn as an emoji

#### Scenario: A described family

- **WHEN** the description names Consolas at 18 points on a Windows that has Cascadia Mono
- **THEN** the text is drawn in Consolas at 18 points

#### Scenario: A family that is missing

- **WHEN** the description names a family that is not installed, and in another start no family on a Windows without Cascadia Mono
- **THEN** the text is drawn in Cascadia Mono in the first start and in Consolas in the second

### Requirement: The window program of Windows sends what the person types

`hanji.exe` sends each pressed key to `hanji-app.exe` with the number that the key at that place of the keyboard has in the messages of hanji, whatever the layout, and with Shift, Control and Alt as the bits of shift, control and option, but while Control and Shift are held together, which the requirement on the keys of `cmd` gives. A key that is held is sent again as Windows repeats it. It sends a letter that Windows gives for the key, and a finished syllable of an input method, as text, in the order in which they were typed: a syllable that a key finishes is sent before that key. A new size of the window is sent as the new room.

#### Scenario: Typing a command

- **WHEN** the tab runs `cmd.exe` and the person types `echo typed-in-the-window` and Enter
- **THEN** the window shows a line `typed-in-the-window` under the command

#### Scenario: Keys without a letter

- **WHEN** Escape, Tab, Enter, Backspace, Delete, Home, End, Page Up, Page Down, the four arrows and F1 to F12 are pressed, each in turn
- **THEN** each message that `hanji-app.exe` gets holds the number that the key has in the messages of hanji

#### Scenario: Keys that edit a line

- **WHEN** the person types `abc`, presses the left arrow twice, types `X`, and presses Backspace
- **THEN** the row of the prompt ends with `abc`

#### Scenario: Another layout

- **WHEN** the layout is French and the person presses the key right of Tab
- **THEN** the message of the key holds the number of that place, which is that of `Q` on the layout of the United States, and the text `a`

#### Scenario: Control with a letter

- **WHEN** `ping -t localhost` runs in the tab and the person presses Control with C
- **THEN** the `ping` ends and the prompt is shown again

#### Scenario: The three bits

- **WHEN** Shift with Tab, Control with C and Alt with B are pressed
- **THEN** the three messages that `hanji-app.exe` gets hold the number of each key, the first with the bit of shift, the second with the bit of control, the third with the bit of option, and no other bit

#### Scenario: A held key

- **WHEN** the person holds `a` for 2 seconds at the prompt
- **THEN** the row of the prompt holds more than one `a`

#### Scenario: A finished syllable

- **WHEN** the Korean input method is on and the person types the keys of `한글` and a space
- **THEN** the row of the prompt holds `한글`

#### Scenario: Enter finishes a syllable

- **WHEN** the Korean input method is on, the person types `echo ` and the keys of `한`, and presses Enter while the syllable is composed
- **THEN** the command that runs is `echo 한`

#### Scenario: A window of another size

- **WHEN** the person makes the window wider and lower, and then narrower and higher, and after each the program prints the width and the height of its console window
- **THEN** the first print names more columns and fewer rows than at the start, and the second fewer columns and more rows than the first

### Requirement: Each pull request is built, checked and tested on Windows

A workflow of the repository runs on a Windows computer of GitHub for each pull request and each push to `develop` that changes a file under `crates/` or `configuration/`, `Cargo.toml`, `Cargo.lock` or the file of the workflow. It builds the four programs, runs the check of the Rust code for Windows, and puts the two files of the console host beside the built holder. The step that does so and the step that puts them beside the programs to download run one script, which names one release of the package, its hash and the files for x64. A test of the app that starts the programs from a folder of its own has the two files in that folder. The workflow then runs the tests of the crates without system calls and the tests that are written for Windows, starts `hanji.exe` once with `cmd.exe` in its tab, types a command, and keeps a picture of the window with the run. It connects two sets of the programs over the relay of this repository, which runs on the same computer with a certificate that the workflow made and had that computer trust. In that test a program with keys in memory stands in the place of `hanji-enclave.exe`, because a computer of GitHub has neither a TPM nor Windows Hello. It then imports two distributions of WSL, and runs the tests of the holder that start a program in a distribution. The run fails when one of these fails.

#### Scenario: A run of the workflow

- **WHEN** a pull request changes a file of `crates/`
- **THEN** the workflow runs on Windows, its run shows the check and the tests of both kinds with their results, and it holds a picture of the window that shows the typed command and its output

#### Scenario: The program of the picture

- **WHEN** the workflow starts `hanji.exe` for the picture
- **THEN** the command of its tab is `cmd.exe`, and the command that is typed is one of `cmd.exe`

#### Scenario: What starts the workflow

- **WHEN** the file of the workflow is read
- **THEN** it names pull requests and pushes to `develop`, the paths `crates/`, `configuration/`, `Cargo.toml`, `Cargo.lock` and its own, and `windows-latest`, a Windows computer of GitHub, as where it runs

#### Scenario: A run that fails

- **WHEN** a pull request holds code that does not compile for Windows, code that the check of the Rust code refuses, such as code with `unsafe`, a test of a crate without system calls that fails on Windows, such as one of `hanji-engine`, a test written for Windows that fails, a `hanji.exe` that shows no window, a screen that does not hold the output of the typed command, a picture that is not written, two sets of the programs that are not connected, a file of a distribution whose hash is not the one that the workflow names, a distribution that is not imported, a package of the console host that is not fetched, whose hash is not the one that the script names or that lacks one of the two files, or a test of a program in a distribution that fails, each in turn
- **THEN** each run of the workflow fails

#### Scenario: The distributions of a run

- **WHEN** a pull request changes a file of `crates/`
- **THEN** the run imports two distributions of WSL from a file whose hash the workflow names, after the tests that need none and after the picture is kept, makes the second the default one, and shows the tests of the holder that start a program in a distribution, the one that reads the variables inside among them, with their results

#### Scenario: The console host of a run

- **WHEN** the steps of the workflow are read in their order
- **THEN** the step that puts the two files of the console host beside the built holder follows the build and stands before each step that runs a test

#### Scenario: The script of the console host

- **WHEN** the script that the two steps run is read
- **THEN** it names one release of the package and one hash, compares the hash of the fetched package with that one before it unpacks the package, and copies the two files for x64 into the folder that it is given

#### Scenario: The programs of a test of the app

- **WHEN** a test of the app puts the programs into a folder of its own
- **THEN** the folder holds `conpty.dll` and `OpenConsole.exe` beside the programs

#### Scenario: Two computers of a run

- **WHEN** a pull request changes a file of `crates/`
- **THEN** the run shows the tests that connect two sets of the programs and that change what starts at the sign-in, with their results
- **AND** the relay of the run is the one of the folder `relay/` at the commit of the run, takes connections from that computer alone, and has a certificate for `localhost` that a step of the run made and had that computer trust

#### Scenario: The program of the keys in a run

- **WHEN** the run asks the built `hanji-enclave.exe` for a key
- **THEN** it answers that this computer cannot hold one, and the app shows the text for a computer without Windows Hello

### Requirement: Control and Shift together are cmd on Windows

While Control and Shift are both held, `hanji.exe` tells a key with the bit of `cmd`, without the bits of control and of shift, and with no text. Alt that is held beside them is told as the bit of shift, and not as option. A key of a configuration, of a menu entry and of `hanji-app` that names `cmd` is therefore pressed on Windows with Control and Shift, and one that names `cmd` with `shift` with Control, Shift and Alt. A key that names `cmd` with `opt` or with `ctrl` has no keys on Windows. A key for which the layout gives a letter with Control and Alt, as the key AltGr of some layouts does, is told with that letter as text, and not as a key of `cmd`.

#### Scenario: A new tab

- **WHEN** the window shows its one tab and the person presses T with Control and Shift
- **THEN** a second tab opens, and the window shows it

#### Scenario: A key of cmd with shift

- **GIVEN** the tabs A and B, and a window that shows A
- **WHEN** the person presses `]` with Control, Shift and Alt
- **THEN** the window shows B

#### Scenario: The bits of the two forms

- **WHEN** T is pressed with Control and Shift, and R with Control, Shift and Alt
- **THEN** the message of the first key holds the bit of `cmd` and no other of the four bits, the message of the second holds the bits of `cmd` and of shift and no other, and neither holds a text

#### Scenario: A key with a sign

- **WHEN** the person presses the key of the comma with Control and Shift
- **THEN** the settings stand in the place of the terminals, as the key `cmd+,` gives them

#### Scenario: A key that nothing takes

- **WHEN** the tab runs a program that prints each byte that it reads, and the person presses Z with Control and Shift
- **THEN** the program prints nothing

#### Scenario: Alt without the two

- **WHEN** B is pressed with Alt alone, and then with Alt and Shift
- **THEN** the first message holds the bit of option alone, and the second the bits of option and of shift

#### Scenario: A key of hanji-app itself

- **WHEN** the find bar is open, the clipboard of Windows holds `needle`, and the person presses V with Control and Shift
- **THEN** the field of the find bar holds `needle`, as the key `cmd+v` gives it there

#### Scenario: A key of cmd with opt

- **WHEN** a configuration binds `cmd+opt+w` to the closing of a tab, and the person presses W with Control, Shift and Alt
- **THEN** no tab closes

#### Scenario: A letter of AltGr

- **WHEN** the layout is Polish, and the person presses A with AltGr and Shift
- **THEN** `hanji-app.exe` gets the text `Ą`, and no key with the bit of `cmd`

### Requirement: The keys of the modifiers are told on Windows

`hanji.exe` tells each press and each release of Shift, of Control and of Alt as the key of a modifier, with the bits that hold after it, counted as the requirement on the keys of `cmd` counts them. When the window stops being active, or a menu opens over it, while one of them is held, `hanji.exe` tells that none is held.

#### Scenario: Control, then Shift

- **WHEN** the person presses Control, then Shift beside it, and releases both
- **THEN** `hanji-app.exe` is told of four keys of modifiers: the first with the bit of control alone, the second with the bit of `cmd` alone, and the last with none of the four bits

#### Scenario: Alt

- **WHEN** the person presses and releases Alt
- **THEN** `hanji-app.exe` is told of two keys of modifiers, the first with the bit of option alone and the second with none

#### Scenario: Alt beside the two

- **WHEN** the person holds Control and Shift, and presses and releases Alt
- **THEN** `hanji-app.exe` is told of the press with the bits of `cmd` and of shift, and of the release with the bit of `cmd` alone

#### Scenario: A release in another window

- **WHEN** the person holds Control and Shift, a window of another program becomes active, and the two keys are released there
- **THEN** `hanji-app.exe` was told, when the window stopped being active, of a key of a modifier with none of the four bits

#### Scenario: The Alt that opened the menu of the window

- **WHEN** the person opens the menu of the window with Alt and Space, releases both, and leaves it with Escape
- **THEN** the last key of a modifier that `hanji-app.exe` was told of holds none of the four bits

#### Scenario: A menu that opens while Control is held

- **WHEN** the person holds Control, and the app orders a menu
- **THEN** `hanji-app.exe` is told, while the menu is open and Control is still down, of a key of a modifier with none of the four bits

#### Scenario: A link under the pointer

- **WHEN** the pointer is on an address in the text of the tab, and the person holds Control and Shift
- **THEN** the address is underlined while both are held, as the spec `window` says of the key Command

### Requirement: The window program of Windows tells what the mouse does

`hanji.exe` tells each press and each release of the left, the right and the middle button, each move of the pointer while a button is held, and each move without a button while the window is active. Each is told with the place of the pointer in points from the top left of the picture, with the held keys as a key tells them, and with its time. The press that makes the window active is told as a press that activates. From a press to its release, the moves and the release are told also when the pointer is outside the window. When the pointer leaves the window while no button is held, `hanji.exe` tells that it left.

#### Scenario: A press on a row

- **GIVEN** the tabs A and B, and a window that shows B
- **WHEN** the person presses and releases the left button on the row of A
- **THEN** the window shows A

#### Scenario: A drag over text

- **WHEN** the tab shows the line `select these words`, and the person presses the left button on its first letter, moves to its last letter and releases
- **THEN** the cells of the line are drawn on the colour of a selection

#### Scenario: A press with a held key

- **WHEN** the line `select these words` is selected up to `these`, and the person presses on `words` with Shift held
- **THEN** the message of the press holds the bit of shift, and the selection reaches `words`

#### Scenario: The times of two presses

- **WHEN** the person presses twice on the row of a tab within the time of a double click, and in another start presses there, waits longer than that time and presses again
- **THEN** the row shows the field of the name in the first start, and not in the second

#### Scenario: The three buttons

- **WHEN** the tab runs a program that asked for the reports of the mouse and prints them, and the person presses and releases the left, the middle and the right button in its screen
- **THEN** the program prints a press and a release of each of the three buttons, with the cell of the pointer

#### Scenario: A release outside the window

- **WHEN** the person presses the left button in the terminal, moves the pointer out of the window and releases it there
- **THEN** `hanji-app.exe` is told of moves with places outside the picture, and of the release

#### Scenario: The press that activates

- **GIVEN** the tabs A and B, a window that shows B, and a window of another program that is active
- **WHEN** the person presses on the row of A
- **THEN** the window of hanji is active and shows B

#### Scenario: A move over a row

- **WHEN** the pointer moves onto the row of a tab that is not shown while the window is active, and in another start while a window of another program is active
- **THEN** the row has its colour for the pointer in the first start, and not in the second

#### Scenario: The pointer leaves

- **WHEN** the pointer is on the row of a tab that is not shown, which has its colour for the pointer, and moves out of the window
- **THEN** the row has the colour that it has without the pointer

### Requirement: A press on Windows holds the count of the presses

A press that `hanji.exe` tells holds the count of the presses of that button that came one after another at one place, each within the time that Windows has for a double click: 1, 2 and 3, and 1 again after 3. Two presses are at one place when they are no farther apart than the distance that Windows has for a double click.

#### Scenario: Two and three presses

- **WHEN** the tab shows the line `select these words`, and the person presses twice on the word `these` within the time of a double click, and in another start three times
- **THEN** the cells of `these` are drawn as selected after the two presses, and the cells of the whole line after the three

#### Scenario: A fourth press

- **WHEN** the person presses four times at one place, each within the time of a double click
- **THEN** the four messages hold the counts 1, 2, 3 and 1

#### Scenario: Presses that are apart

- **WHEN** the person presses on one word, and after more than the time of a double click presses there again, and in another start presses on one word and at once on a word of another row
- **THEN** each of the four messages holds the count 1

#### Scenario: A press a little beside

- **WHEN** the person presses on a word, and at once again one pixel beside the first press
- **THEN** the second message holds the count 2, and the word is drawn as selected

#### Scenario: Another button

- **WHEN** the person presses the left button, and at once the right button at that place
- **THEN** both messages hold the count 1

### Requirement: A turn of the wheel is told in lines on Windows

`hanji.exe` tells a turn of the wheel in lines, the lines that Windows scrolls for one notch for each notch of the turn and that part of them for a part of a notch, with the place of the pointer and the held keys. Where Windows is set to scroll a screen for a notch, a notch is the rows of text that fit the height of the picture.

#### Scenario: One notch

- **WHEN** the program of the tab printed 200 numbered lines, Windows scrolls 3 lines for a notch, and the person turns the wheel one notch away from them
- **THEN** the first row of the terminal shows the line that stood 3 rows above it

#### Scenario: Another count of lines

- **WHEN** Windows scrolls 5 lines for a notch, and the person turns the wheel one notch away from them and then one notch toward them
- **THEN** the message of the first turn holds 5 lines one way, and that of the second 5 lines the other way

#### Scenario: Three notches in one turn

- **WHEN** Windows scrolls 3 lines for a notch, and one message of Windows holds a turn of three notches
- **THEN** the message of the turn holds 9 lines

#### Scenario: Parts of a notch

- **WHEN** the program of the tab printed 200 numbered lines, Windows scrolls 3 lines for a notch, and a touchpad gives two turns of half a notch away from the person
- **THEN** each message holds one and a half lines, and after the second the first row shows the line that stood 3 rows above it

#### Scenario: A screen for a notch

- **WHEN** Windows is set to scroll a screen for a notch, the picture is 40 rows of text high, and the person turns the wheel one notch
- **THEN** the message of the turn holds 40 lines

#### Scenario: The wheel over the list

- **WHEN** the list holds more tabs than it has room for, the pointer is on the list, and the person turns the wheel one notch toward them
- **THEN** the list shows later rows, and the terminal shows what it showed

#### Scenario: The wheel with a held key

- **WHEN** the person turns the wheel with Shift held
- **THEN** the message of the turn holds the bit of shift

### Requirement: The clipboard of Windows is written on an order

On an order to write the clipboard, `hanji.exe` makes the text the one content of the clipboard of Windows, and tells whether it did. While another program holds the clipboard open, it tries again for up to 200 ms before it tells that it did not.

#### Scenario: The end of a selection

- **WHEN** the tab shows the word `copied-by-a-drag`, and the person drags over it and releases
- **THEN** the clipboard of Windows holds `copied-by-a-drag` and nothing else, and `hanji-app.exe` is told that the text was written

#### Scenario: A clipboard that another program holds open

- **WHEN** another program holds the clipboard of Windows open for 2 s, and the person ends a selection
- **THEN** `hanji-app.exe` is told that the text was not written, and the window goes on

#### Scenario: A clipboard that is held for a moment

- **WHEN** another program holds the clipboard of Windows open for 50 ms, and the person ends a selection in that time
- **THEN** the clipboard holds the selected text, and `hanji-app.exe` is told that it was written

### Requirement: The clipboard of Windows is read on an order

On an order to read the clipboard, `hanji.exe` answers with the paths of the files that the clipboard holds, else with its text, with the answer that it holds more than was asked for when the text is longer in UTF-8 than the order allows, and with the answer that it holds neither otherwise. While another program holds the clipboard open, it tries again as it does for a write, and then answers that it holds neither. `hanji-app.exe` takes the answer of the window program, and gives none of its own.

#### Scenario: A paste

- **WHEN** the clipboard of Windows holds `echo pasted`, the tab runs `cmd.exe`, and the person presses V with Control and Shift
- **THEN** the row of the prompt holds `echo pasted`

#### Scenario: Several lines

- **WHEN** the clipboard holds the two lines `echo one` and `echo two`, each with the end of its line, the tab runs `cmd.exe`, and the person presses V with Control and Shift, and then Enter with Control and Shift
- **THEN** the window shows the question before the second key, and the lines `one` and `two` after it

#### Scenario: Files before text

- **WHEN** the clipboard holds the file `C:\work\b.txt`, as the Explorer copies it, and a text beside it, and the person pastes
- **THEN** `hanji-app.exe` is told of the file, and not of the text

#### Scenario: More than a paste holds

- **WHEN** the clipboard holds a text of 1,000,001 bytes and the person pastes
- **THEN** `hanji-app.exe` is told that the clipboard holds more than was asked for, and nothing reaches the program of the tab

#### Scenario: Neither text nor files

- **WHEN** the clipboard holds a picture alone, and the person pastes and then types `a`
- **THEN** `hanji-app.exe` is told that the clipboard holds neither, and the program of the tab gets `a` and nothing before it

#### Scenario: A text that is long in UTF-8 alone

- **WHEN** the clipboard holds 400,000 syllables of Hangul, which are 1,200,000 bytes in UTF-8, and the person pastes
- **THEN** `hanji-app.exe` is told that the clipboard holds more than was asked for

#### Scenario: A read while another program holds the clipboard

- **WHEN** the clipboard holds `echo pasted`, another program holds it open for 50 ms, and the person pastes in that time, and in another start that program holds it open for 2 s
- **THEN** the row of the prompt holds `echo pasted` in the first start, and in the second `hanji-app.exe` is told that the clipboard holds neither

### Requirement: A file is pasted on Windows as Windows writes its path

On Windows a file is pasted as its path, and files one after another with a space between them, into a terminal for which the app was told no distribution and into each place that is no terminal, such as the field of a name and the bar that finds. A path that holds letters, digits and the signs `\`, `/`, `:`, `.`, `-` and `_` alone is pasted as it is, and every other path between double quotes.

#### Scenario: Two files

- **WHEN** the clipboard holds the files `C:\work\a file.txt` and `C:\work\b.txt`, as the Explorer copies them, the tab runs `cmd.exe`, and the person pastes
- **THEN** the row of the prompt holds `"C:\work\a file.txt" C:\work\b.txt`

#### Scenario: A sign that a shell reads

- **WHEN** the clipboard holds the files `C:\work\a&b.txt` and `C:\work\한글.txt`, and the person pastes
- **THEN** the row of the prompt holds `"C:\work\a&b.txt" C:\work\한글.txt`

#### Scenario: A field over a terminal with a distribution

- **GIVEN** a shown tab whose terminal has the distribution `dev`
- **WHEN** the clipboard holds the file `C:\work\b.txt`, and the person pastes into the field of the name of the tab, then into the field of the bar that finds, and then into a field of the panel of the other computers
- **THEN** each of the three fields holds `C:\work\b.txt`

#### Scenario: Signs that stand without quotes

- **WHEN** the clipboard holds the files `C:\work-1\a_2.txt` and `C:/work/b.txt`, the tab runs `cmd.exe`, and the person pastes
- **THEN** the row of the prompt holds `C:\work-1\a_2.txt C:/work/b.txt`

#### Scenario: A holder that names no distribution

- **GIVEN** a holder that speaks the versions 2 to 5 of the protocol, with a tab whose program runs in a distribution
- **WHEN** the clipboard holds the file `C:\work\b.txt`, and the person pastes into the tab
- **THEN** the program of the tab gets `C:\work\b.txt`

### Requirement: The sizes on Windows are in points of the scale of the display

`hanji.exe` tells the scale of the display that its window is on, which is the dots of an inch of that display by 96, and the size of its picture in points, which are its pixels by that scale. It measures the fonts for that scale, so that a cell is a whole count of pixels, and draws each place of a picture, which is in points, at that scale. When the scale of its display changes, because the window came to another display or because the person set another scale, it keeps its size in points, and tells the new scale and then the measures of the fonts again.

#### Scenario: A display at 100%

- **WHEN** `hanji.exe` is started on a display at 100%, and its picture is 1000 by 600 pixels
- **THEN** it tells the scale 1 and a size of 1000 by 600, and the cell that it tells in pixels is the cell that it tells in points

#### Scenario: A display at 150%

- **WHEN** `hanji.exe` is started on a display at 150%, and its picture is 1500 by 900 pixels
- **THEN** it tells the scale 1.5 and a size of 1000 by 600, and the cell that it tells in pixels is one and a half times the cell that it tells in points

#### Scenario: Text at 150%

- **WHEN** the description names a size of 14 points, and the window is on a display at 150%
- **THEN** the text is drawn at 21 pixels, and a fill whose place is 100 points from the left is drawn 150 pixels from the left

#### Scenario: A press on a display at 150%

- **GIVEN** a display at 150%, the tabs A and B, and a window that shows B
- **WHEN** the person presses on the row of A
- **THEN** the window shows A

#### Scenario: Another display

- **WHEN** the window, which shows a tab of 80 columns, is moved from a display at 100% to one at 150%
- **THEN** `hanji-app.exe` is told the scale 1.5 and then the measures of the fonts, the picture has one and a half times its pixels each way, and the tab has 80 columns

#### Scenario: A scale that the person sets

- **WHEN** the person sets the display that the window is on from 100% to 150% while hanji runs
- **THEN** `hanji-app.exe` is told the scale 1.5 and then the measures of the fonts, as for a move to another display

#### Scenario: A cell at 125%

- **WHEN** the window is on a display at 125%, and the description names a size of 14 points
- **THEN** the cell that `hanji.exe` tells in pixels is a whole count each way, and the cell that it tells in points is that count by 1.25

### Requirement: The window of Windows opens at 1200 by 800 points and does not stay under 480 by 320

While the option `:start-maximised` is off, the window opens with a picture of 1200 by 800 points, and on a display with less room than that, with its frame, no larger than the room that Windows leaves beside its taskbar. Whether the option is on or off, the window is not shown before `hanji-app` has read the configuration, but for a window without a `hanji-app.exe` beside `hanji.exe`, which waits for nothing. A window that the person made smaller than 480 points wide or 320 points high takes that width or that height when the change ends.

#### Scenario: The first size

- **WHEN** `hanji.exe` is started on a display of 2560 by 1440 pixels at 100%, and in another start on one of 3840 by 2160 pixels at 150%
- **THEN** its picture is 1200 by 800 pixels in the first start and 1800 by 1200 pixels in the second

#### Scenario: A display with less room

- **WHEN** `hanji.exe` is started on a display of 1920 by 1080 pixels at 150%
- **THEN** the whole window, with its frame, lies on the display beside the taskbar

#### Scenario: The configuration takes a while to read

- **WHEN** `hanji.exe` is started with the option off on a display of 2560 by 1440 pixels at 100%, and `hanji-app` has read the configuration 1 s after the start
- **THEN** no window is seen in that second, and the first that is seen of the window has its picture of 1200 by 800 pixels

#### Scenario: A window that is made too small

- **WHEN** the person drags the edge of the window until its picture is 300 by 200 points, and lets go
- **THEN** the picture is 480 by 320 points

#### Scenario: A window that is too narrow alone

- **WHEN** the person drags the edge of the window until its picture is 300 by 600 points, and lets go
- **THEN** the picture is 480 by 600 points

### Requirement: The default configuration on Windows describes no family of a font

On Windows the default configuration describes no family of a font: the text is in the font that the requirement on the font gives without a described family, and no notice about a family that is not installed is shown. The family that the default configuration puts after a chosen family for Hangul is Malgun Gothic on Windows. On macOS the default configuration describes the families that it did, and puts Apple SD Gothic Neo after a chosen one.

#### Scenario: The first start

- **WHEN** `hanji.exe` is started on Windows with no configuration of the user
- **THEN** the text is in Cascadia Mono, and the window shows no notice

#### Scenario: The families of Windows

- **WHEN** the default configuration is loaded on Windows
- **THEN** it describes no family of a font

#### Scenario: A chosen family on Windows

- **WHEN** a key of the configuration runs the command that uses the family Consolas, and the person presses it on Windows
- **THEN** the families that are kept are Consolas and Malgun Gothic, and the window shows no notice

#### Scenario: The families of macOS

- **WHEN** the default configuration is loaded on macOS
- **THEN** it describes the families Menlo and Apple SD Gothic Neo, and its command that uses a family keeps Apple SD Gothic Neo after it

### Requirement: A folder of a configuration on Windows is a path of Windows

On Windows a folder of a configuration, of a line and of a command that opens a tab is an absolute path as Windows takes it, which is a path on a drive, written with `\` or with `/`, such as `C:\work`, or a path of a share, such as `\\wsl.localhost\Ubuntu\home`, or it is `~`, alone or before `\` or `/` and a path, for the folder of the user. Another text is refused as a folder, with the words that name those two forms. In a line and in a text of the configuration a `\` is written as those files write it, which is twice. On macOS a folder is taken as it was.

#### Scenario: A folder of Windows

- **WHEN** the configuration of the user sets the folder of a new tab to `C:\work`, which is there, and the command of a new tab to `cmd.exe`, and the person opens a tab
- **THEN** the prompt of the tab is `C:\work>`

#### Scenario: The folder of the user

- **WHEN** the configuration sets the folder of a new tab to `~`, in another start to `~\work`, which is there, and in a third to `~/work`
- **THEN** the prompt of a new tab names the folder of the user in the first start, and its folder `work` in the second and in the third

#### Scenario: A drive with the other slash, and a share

- **WHEN** the configuration sets the folder of a new tab to `C:/work`, and in another start to `\\localhost\C$\work`, which both name a folder that is there
- **THEN** each is taken as the folder of a new tab

#### Scenario: A folder in a line

- **WHEN** the file of lines of the person holds `set new-tab-folder "C:\\my work"`, and in another start `set new-tab-folder "C:/my work"`, the folder is there, and the person opens a tab
- **THEN** the prompt of the tab is `C:\my work>` each time

#### Scenario: A folder of a command that opens a tab

- **WHEN** a key of the configuration runs the command that opens a tab in the folder `C:\work`, and the person presses it
- **THEN** the prompt of the new tab is `C:\work>`

#### Scenario: A folder that is no path of Windows

- **WHEN** the configuration sets the folder of a new tab to `work`, and in another start to `/work`
- **THEN** each time the value is refused, and the complaint names an absolute path and a path that starts with `~`

#### Scenario: A folder of macOS

- **WHEN** a configuration is loaded on macOS that sets the folder of a new tab to `/work`, in another start to `~/work`, and in a third to `C:\work`
- **THEN** the first two are taken, and the third is refused

### Requirement: The programs to download need nothing installed

The four programs of the artifact `hanji-for-windows`, and the two files of the console host in it, load no library but those that Windows 11 has without anything installed.

#### Scenario: The libraries of the three

- **WHEN** the libraries that each of the four programs of the artifact loads are listed
- **THEN** none of them is a library of the runtime of Visual C++, which a Windows 11 without anything installed lacks, and each of them is in the list of the libraries of Windows that the test holds

#### Scenario: The libraries of the console host

- **WHEN** the libraries that `conpty.dll` and `OpenConsole.exe` of the artifact load are listed
- **THEN** each of them is in the list of the libraries of Windows that the test holds for the four programs, is one of the six more libraries of Windows that the test holds for the console host alone, or is an API set of Windows, whose name begins with `api-ms-win-` or `ext-ms-win-`

### Requirement: The programs of develop are kept as a file to download

A run of the workflow that a push to `develop` starts builds the four programs with the profile `release` and keeps them as the artifact `hanji-for-windows` of the run. The artifact holds at its top `hanji.exe`, `hanji-app.exe`, `hanji-holder.exe` and `hanji-enclave.exe`, the two files of the console host for x64, `conpty.dll` and `OpenConsole.exe`, and the license of the console host, and nothing else. The artifact is kept only when every step before it passed. A run for a pull request keeps no such artifact.

#### Scenario: A push to develop

- **WHEN** a change of the code is pushed to `develop`
- **THEN** the run keeps the artifact `hanji-for-windows` with the four programs, the two files of the console host and its license at its top and no other file, the four programs are the files that the build with the profile `release` gave, and each of them prints the commit of the push with `--version`

#### Scenario: A change of the default configuration

- **WHEN** a push to `develop` changes a file of `configuration/` alone
- **THEN** a run starts, and the programs of its artifact hold the changed configuration

#### Scenario: A run whose tests fail

- **WHEN** a test, the check of the Rust code, the picture, the step of the console host, that of the packages or of the certificate of the relay, the connection of the two sets of the programs or the import of a distribution fails in the run of a push to `develop`, each in turn
- **THEN** the run keeps no artifact `hanji-for-windows`

#### Scenario: A pull request

- **WHEN** the workflow runs for a pull request
- **THEN** the run keeps no artifact `hanji-for-windows`

#### Scenario: The console host of the programs to download

- **WHEN** the steps of a push are read in their order
- **THEN** the step that puts the two files of the console host and its license beside the programs to download runs the script that the step of the tests runs, follows their build, and stands before the test of their libraries and before the step that keeps the artifact

### Requirement: A program that Windows lacks runs in the default distribution of WSL

The holder starts the first `wsl.exe` of the folders of its `PATH` in place of the program of a command when four things hold: no folder of the `PATH` holds the program, the command names the program without a folder, the user has a default distribution of WSL, and a folder of the `PATH` holds `wsl.exe`. The program then runs inside the default distribution, in the folder of the tab, with the arguments of the command as they were given. It is found there as the interactive login shell of the user of the distribution finds it.

#### Scenario: A program that the distribution alone holds

- **WHEN** the user has a default distribution, the `PATH` of the holder holds `wsl.exe` and no `uname`, and the command of a tab is `uname -s`
- **THEN** the screen holds `Linux`

#### Scenario: The wsl.exe of the PATH

- **WHEN** the user has a default distribution, two folders of the `PATH` each hold a `wsl.exe`, and the command of a tab names a program that no folder of the `PATH` holds
- **THEN** the program that is started is the `wsl.exe` of the folder that the `PATH` names first

#### Scenario: Two distributions

- **WHEN** the user has two distributions, each with a file `/etc/name-of-the-distribution` that holds its name, the second is the default one, and the command of a tab is `cat /etc/name-of-the-distribution`
- **THEN** the screen holds the name of the second

#### Scenario: The arguments of the command

- **WHEN** the command of such a tab is `printf` with the arguments `[%s]`, `two words`, `a "quote"`, `$HOME`, `it's` and an empty one
- **THEN** the screen holds `[two words][a "quote"][$HOME][it's][]`

#### Scenario: A program that a file of a login names

- **WHEN** the file `.profile` of the user of the distribution adds a folder to the `PATH`, that folder alone holds `only-in-the-profile`, which prints `from-the-profile`, and the command of such a tab is `only-in-the-profile`
- **THEN** the screen holds `from-the-profile`

#### Scenario: A program that a file of an interactive shell names

- **WHEN** a file that the shell of the user of the distribution reads only when it is interactive adds a folder to the `PATH`, that folder alone holds `only-when-interactive`, which prints `from-the-interactive-file`, and the command of such a tab is `only-when-interactive`
- **THEN** the screen holds `from-the-interactive-file`

#### Scenario: The folder of the tab

- **WHEN** the folder of such a tab is a folder of a drive, and its command is `pwd`
- **THEN** the screen holds the path of that folder inside the distribution, such as `/mnt/c/work` for `C:\work`

#### Scenario: A program that both sides hold

- **WHEN** the user has a default distribution, a folder of the `PATH` holds `uname.exe`, which prints `from-windows`, and the command of a tab is `uname`
- **THEN** the screen holds `from-windows`

#### Scenario: A program that neither side holds

- **WHEN** the user has a default distribution, the `PATH` holds `wsl.exe`, and the command of a new tab names a program that neither a folder of the `PATH` nor the distribution holds
- **THEN** the tab opens, its screen holds what the shell of the distribution says of a program that it does not find, and the tab ends with the status 127

#### Scenario: A program that is named with a folder

- **WHEN** the user has a default distribution, the `PATH` holds `wsl.exe`, and the command of a new tab is `tools\nowhere-at-all`, which is not there
- **THEN** no program is started, and the opening fails with a reason that names the program

### Requirement: A program of WSL gets the variables that hanji gives

On Windows a program that runs in a distribution of WSL has `COLORTERM`, `TERM_PROGRAM` and `TERM_PROGRAM_VERSION` with the values that hanji gives the program of a tab. In an agent terminal it has `HANJI_AGENT_SECRET` and `HANJI_HOLDER` too, the second as the path by which a program of the distribution starts the holder. For that, the `WSLENV` of the program of a terminal names the three, each once, after what the `WSLENV` of the holder holds. One of the three that the `WSLENV` of the holder holds stays as it is written there, with its flags. An entry of `HANJI_AGENT_SECRET` or of `HANJI_HOLDER` in the `WSLENV` of the holder reaches no terminal, and the `WSLENV` of an agent terminal ends with `HANJI_AGENT_SECRET` and `HANJI_HOLDER/p`.

#### Scenario: A holder without the variable

- **WHEN** the holder has no `WSLENV`, and the command of a tab prints its `WSLENV`
- **THEN** the screen holds `COLORTERM:TERM_PROGRAM:TERM_PROGRAM_VERSION:HANJI_AGENT_SECRET:HANJI_HOLDER/p`

#### Scenario: Names of the person

- **WHEN** the `WSLENV` of the holder is `KEPT/p`, and the command of a tab and the shell of its drawer print their `WSLENV`
- **THEN** the first prints `KEPT/p:COLORTERM:TERM_PROGRAM:TERM_PROGRAM_VERSION:HANJI_AGENT_SECRET:HANJI_HOLDER/p`, and the second `KEPT/p:COLORTERM:TERM_PROGRAM:TERM_PROGRAM_VERSION`

#### Scenario: A name that is there

- **WHEN** the `WSLENV` of the holder is `COLORTERM/u:TERM_PROGRAM_VERSION`, and the command of a tab prints its `WSLENV`
- **THEN** the screen holds `COLORTERM/u:TERM_PROGRAM_VERSION:TERM_PROGRAM:HANJI_AGENT_SECRET:HANJI_HOLDER/p`

#### Scenario: Each of the three with a flag

- **WHEN** the `WSLENV` of the holder is `TERM_PROGRAM/w:COLORTERM/u:TERM_PROGRAM_VERSION/l`, and the command of a tab and the shell of its drawer print their `WSLENV`
- **THEN** the first prints `TERM_PROGRAM/w:COLORTERM/u:TERM_PROGRAM_VERSION/l:HANJI_AGENT_SECRET:HANJI_HOLDER/p`, and the second `TERM_PROGRAM/w:COLORTERM/u:TERM_PROGRAM_VERSION/l`

#### Scenario: A name of an agent terminal that is there

- **WHEN** the `WSLENV` of the holder is `HANJI_HOLDER/w:KEPT:HANJI_AGENT_SECRET/u`, and the command of a tab and the shell of its drawer print their `WSLENV`
- **THEN** the first prints `KEPT:COLORTERM:TERM_PROGRAM:TERM_PROGRAM_VERSION:HANJI_AGENT_SECRET:HANJI_HOLDER/p`, and the second `KEPT:COLORTERM:TERM_PROGRAM:TERM_PROGRAM_VERSION`

#### Scenario: Inside the distribution

- **WHEN** the user has a default distribution, the holder has no `WSLENV`, and the command of a tab is `printenv` with the arguments `COLORTERM`, `TERM_PROGRAM` and `TERM_PROGRAM_VERSION`, which runs in the distribution
- **THEN** the screen holds the lines `truecolor` and `hanji` and a line with the version of hanji

#### Scenario: A drawer

- **WHEN** the holder has no `WSLENV`, and the shell of the drawer of a tab prints its `WSLENV`
- **THEN** it prints `COLORTERM:TERM_PROGRAM:TERM_PROGRAM_VERSION`

#### Scenario: The holder is called from inside the distribution

- **WHEN** the user has a default distribution, and the command of a tab, which runs in the distribution, gives the input `{"place": "shop"}` to the program that its `HANJI_HOLDER` names, with the arguments `tell`, `--folder` and the folder of the holder
- **THEN** that command ends with 0, and the place text of the tab is `shop`

### Requirement: A state that a program tells reaches hanji on Windows

On Windows an `OSC 7501` that the program of a tab writes reaches the terminal of hanji with the rest of its output, for a program of Windows and for a program that runs in the default distribution of WSL. What the terminal does with the state that it names is the same on each system.

#### Scenario: A program that tells a state

- **WHEN** `cmd.exe` in a tab, and a program in the default distribution of WSL in a tab, each in turn, writes `OSC 7501 ; state=working ST`
- **THEN** each time the viewer is told a record of the terminal without an id whose state is working

### Requirement: A question of a program reaches hanji through the console host beside the holder

On Windows a holder whose folder holds both `conpty.dll` and `OpenConsole.exe` makes the pseudo console of a tab with that console host. Through it the question which states count, `OSC 7501 ; ?`, that the program of the tab writes reaches the terminal of hanji, and the answer of hanji reaches the input of the program, for a program of Windows and for a program that runs in the default distribution of WSL.

#### Scenario: A program that asks which states count

- **WHEN** the two files stand beside the holder, and a program of Windows in a tab, and a program in the default distribution of WSL in a tab, each in turn, writes `OSC 7501 ; ? ST` and reads its input
- **THEN** each time it reads an answer that begins with `OSC 7501 ; ?:states=`

### Requirement: The console host of a tab ends with the program of the tab

The holder starts one `OpenConsole.exe` for a tab that it holds in the console host beside it, and that process ends when the program of the tab ended.

#### Scenario: A program that ends

- **WHEN** the two files stand beside the holder, a tab runs `cmd.exe /c pause`, and a key ends the program
- **THEN** one `OpenConsole.exe` that the holder started runs while the program waits, and none runs after the end of the tab was told

### Requirement: A holder that lacks a file of the console host holds its tabs in the one of Windows

On Windows a holder whose folder lacks `conpty.dll`, `OpenConsole.exe` or both makes the pseudo console of a tab with the console host of Windows and starts no `OpenConsole.exe`. The program of the tab gets what a viewer types and each new size, and what it writes reaches the screen of its terminal.

#### Scenario: A holder that lacks a file of the console host

- **WHEN** `hanji-holder.exe` is started from a folder that holds neither file, from one that holds `conpty.dll` alone and from one that holds `OpenConsole.exe` alone, each in turn, a tab runs `cmd.exe`, the viewer gives the terminal 100 columns and 30 rows, and types `mode con & echo held-%OS%`
- **THEN** each time the screen of the terminal holds the line `held-Windows_NT` and the numbers 100 and 30, and no `OpenConsole.exe` that the holder started runs

### Requirement: An agent terminal on Windows has its secret and the path of the holder

On Windows the program of an agent terminal has `HANJI_AGENT_SECRET`, the secret of the spec `holder`, and `HANJI_HOLDER`, the absolute path of the `hanji-holder.exe` that holds the terminal. The secret is drawn anew at each start. The shell of a drawer has neither variable. A value of either in the environment that the system gave to the holder reaches no program.

#### Scenario: An agent terminal prints both

- **WHEN** the command of a tab prints its environment
- **THEN** it holds `HANJI_AGENT_SECRET` with 64 hexadecimal digits, and `HANJI_HOLDER` with the absolute path of the program of the holder

#### Scenario: The secret names the tab of its terminal

- **GIVEN** two tabs in one folder
- **WHEN** a program in the agent terminal of the first runs the program that its `HANJI_HOLDER` names with `tell`, with the value of its `HANJI_AGENT_SECRET` and with the input `{"place": "shop"}`
- **THEN** the command ends with 0, the place text of the first tab is `shop`, and that of the second tab is the one that its folder gives

#### Scenario: A drawer has neither

- **WHEN** the shell of the drawer of a tab prints its environment
- **THEN** it holds neither `HANJI_AGENT_SECRET` nor `HANJI_HOLDER`

#### Scenario: An agent is started again

- **WHEN** the command of a tab prints its environment, ends and is started again
- **THEN** `HANJI_AGENT_SECRET` has another value than before

#### Scenario: The holder was given the values of another holder

- **GIVEN** a holder in whose environment `HANJI_AGENT_SECRET` is `of-another-holder` and `HANJI_HOLDER` is `C:\another\hanji-holder.exe`
- **WHEN** the command of a tab and the shell of its drawer print their environments
- **THEN** the first holds a secret of 64 hexadecimal digits and the path of the program of its own holder, and the second holds neither variable

### Requirement: hanji-holder.exe has the commands of an agent

`hanji-holder.exe` has the commands `report`, `tell` and `send-text --session <id>` of the spec `holder`. Each reads, sends and writes what that spec says of the command of its name, and ends with the statuses and within the times that it gives it.

#### Scenario: A report of a prompt

- **WHEN** a program in an agent terminal runs the program that its `HANJI_HOLDER` names with `report` and the input `{"session_id": "5f1c7a52-8d0e-4b7e-9a63-2f0d4c1b6e98", "cwd": "C:\\work\\fix-login", "prompt": "로그인을 고쳐 줘"}`
- **THEN** the command ends with 0 and writes nothing, the asked text of the tab is `로그인을 고쳐 줘`, and its place text is `fix-login`

#### Scenario: A report of the start of a session

- **GIVEN** a tab with the texts `로그인을 고쳐 줘` and `fix-login` of a prompt
- **WHEN** a program in its agent terminal runs `report` with the input `{"session_id": "0b9e3c11-4a7d-4f02-8c55-9d1e6a2b7f40", "cwd": "C:\\work\\shop", "hook_event_name": "SessionStart"}`
- **THEN** the command ends with 0, the session of the tab is `0b9e3c11-4a7d-4f02-8c55-9d1e6a2b7f40`, and its texts are as before

#### Scenario: A telling

- **WHEN** a program in an agent terminal runs the program that its `HANJI_HOLDER` names with `tell` and the input `{"asked": "로그인 고치기", "place": "shop"}`
- **THEN** the command ends with 0 and writes nothing, and the texts of the tab are `로그인 고치기` and `shop`

#### Scenario: A prompt that is longer than a message

- **WHEN** a program in an agent terminal runs `report` with a session and a prompt of 2 MiB that begins with 200 letters `a`
- **THEN** the command ends with 0, and the asked text of the tab is 80 letters `a`

#### Scenario: A text for a session that was reported

- **GIVEN** a tab whose agent reported the session `5f1c7a52-8d0e-4b7e-9a63-2f0d4c1b6e98` and reads its input
- **WHEN** a program that no terminal of hanji started runs `hanji-holder.exe send-text --session 5f1c7a52-8d0e-4b7e-9a63-2f0d4c1b6e98` with the input `버튼을 왼쪽으로 옮겨 줘`, without `HANJI_AGENT_SECRET` in its environment
- **THEN** the command ends with 0 and writes nothing, and the program of the agent terminal reads `버튼을 왼쪽으로 옮겨 줘`

#### Scenario: A text for a session that no tab has

- **WHEN** `hanji-holder.exe send-text --session 5f1c7a52-8d0e-4b7e-9a63-2f0d4c1b6e98` runs while no tab has that session
- **THEN** it ends with 1, its standard output is empty, and the last word of the one line in its standard error output is `session-unknown`

#### Scenario: A command without its secret

- **WHEN** `report` and `tell` each run with an input that the holder would take and without `HANJI_AGENT_SECRET` in their environment
- **THEN** each ends with 1 and one sentence in its standard error output that names `HANJI_AGENT_SECRET`, and no text of a tab changes

#### Scenario: An input that a command does not take

- **GIVEN** a tab with the told texts `로그인 고치기` and `fix-login`, whose agent reported a session and reads its input
- **WHEN** a program in its agent terminal runs `report` with the input `로그인`, `tell` with the input `{"asked": 3}`, `send-text` for that session with the bytes `61 FF 62` as its input, and `send-text` without `--session`
- **THEN** each ends with 1, with one line in its standard error output and nothing in its standard output, the last word of the line of the third is `text-not-read`, and the line of the fourth names `--session`
- **AND** the texts of the tab are as before, and its program reads nothing

#### Scenario: An input that does not end

- **WHEN** `send-text` runs for a session with an input that stays open after `a`
- **THEN** it ends with 1 and `text-not-read` within 10 seconds

#### Scenario: A pipe that does not answer

- **GIVEN** a program that holds the pipe of the folder, takes each connection and answers nothing
- **WHEN** `report`, `tell` and `send-text` each run with an input that the holder would take
- **THEN** each ends with 1 within 10 seconds, and the last word of the line of `send-text` is `holder-not-reached`

#### Scenario: A holder that answers the first message alone

- **GIVEN** a program that holds the pipe of the folder, answers the first message of a connection and then sends nothing
- **WHEN** `send-text` runs for a session with the input `a`
- **THEN** it ends with 1 and `answer-missing`, no earlier than 8 and no later than 10 seconds after its start

#### Scenario: A holder that closes the connection

- **GIVEN** a program that holds the pipe of the folder and answers the first message of a connection with a closing of the reason `version-not-common`
- **WHEN** `send-text` runs for a session with the input `a`
- **THEN** it ends with 1, and the last word of the one line in its standard error output is `version-not-common`

### Requirement: A command of an agent reaches the holder of its folder over the pipe

On Windows each of the three commands reaches the holder over the pipe that the file `holder.pipe` names in the folder that `--folder` names, and in the folder of hanji of the user without `--folder`. Where the folder holds no such file, or the holder that wrote it no longer runs, the command ends as the spec `holder` says of a holder that cannot be reached. A command sends no byte to a pipe whose server is another process than the one that the file names.

#### Scenario: A folder that is named

- **GIVEN** a holder that was started with `--folder` and a folder, and a tab whose agent reads its input
- **WHEN** a program in that agent terminal runs, each with `--folder` and that folder, `report` with a session and the prompt `로그인을 고쳐 줘`, then `tell` with the input `{"place": "shop"}`, and then `send-text` for that session with the input `a`
- **THEN** each ends with 0, the texts of the tab are `로그인을 고쳐 줘` and `shop`, and the program of the agent terminal reads `a`

#### Scenario: The folder of the user

- **GIVEN** a holder that was started without `--folder`, and a tab whose agent reads its input
- **WHEN** a program in that agent terminal runs, each without `--folder`, `report` with a session and the prompt `로그인을 고쳐 줘`, then `tell` with the input `{"place": "shop"}`, and then `send-text` for that session with the input `a`
- **THEN** each ends with 0, the texts of the tab are `로그인을 고쳐 줘` and `shop`, and the program of the agent terminal reads `a`

#### Scenario: No holder runs

- **WHEN** `report`, `tell` and `send-text` each run with `--folder` and a folder that holds no `holder.pipe`, and then with a folder whose `holder.pipe` a holder left that has ended
- **THEN** each ends with 1 and one line in its standard error output, and the last word of the line of `send-text` is `holder-not-reached`

#### Scenario: A pipe of the old name

- **GIVEN** a folder whose holder ended, and another process that listens on a pipe of the name that the holder had
- **WHEN** `report`, `tell` and `send-text` each run with `--folder`, that folder, a secret and an input that a holder would take
- **THEN** each ends with 1 within 10 seconds, and the other process gets no byte

### Requirement: A notification that the app orders is given to Windows

On Windows the window program follows the order to give a notification with a notification of Windows under the identity `kr.co.salesmaker.hanji`. Its lines are the title, then the subtitle when the subtitle is not empty, then the text, each as it was ordered, and it makes no sound. A character that a document of XML 1.0 cannot hold is left out of its line. It is given so that Windows shows it as a banner on the screen and keeps it in the notification center, also while the window of hanji is in front. The window program tells the app the number of the notification, with whether Windows took it.

#### Scenario: A tab with a place text

- **WHEN** the app orders the notification 3 with the title `결제`, the subtitle `payment` and the text `허락 필요`
- **THEN** Windows holds a notification of hanji with the lines `결제`, `payment` and `허락 필요` in that order and without a sound, and the app is told that the notification 3 was given

#### Scenario: A tab without a place text

- **WHEN** the app orders a notification with the title `결제`, an empty subtitle and the text `완료`
- **THEN** the notification has the two lines `결제` and `완료`

#### Scenario: Lines with characters of markup

- **WHEN** the app orders a notification with the title `a <b>`, the subtitle `c & d` and the text `"e" 'f'`
- **THEN** the lines of the notification are `a <b>`, `c & d` and `"e" 'f'`

#### Scenario: Characters that XML cannot hold

- **WHEN** the app orders a notification whose title, subtitle and text are each `a`, the character U+001B and `b`
- **THEN** each of the three lines of the notification is `ab`

#### Scenario: hanji is in front

- **GIVEN** a window of hanji in front that shows the second tab
- **WHEN** the first tab begins to call
- **THEN** the banner of its notification is on the screen

#### Scenario: Windows refuses the notification

- **GIVEN** a notifier with an empty identity, which Windows refuses
- **WHEN** the notification 3 is given
- **THEN** the answer says that the notification 3 was not given

### Requirement: Windows holds one notification for a number

A notification that is given with the number of one that Windows still holds takes its place, and Windows shows its banner again. The order to take a notification away removes the one with that number from the screen and from the notification center of Windows, and leaves each other one.

#### Scenario: The same number again

- **GIVEN** the notification 3 with the text `완료`
- **WHEN** the notification 3 is given with the text `오류`
- **THEN** Windows holds one notification of hanji, and its last line is `오류`

#### Scenario: A tab that calls asks for another thing

- **GIVEN** a tab that calls because its agent waits for a permission, whose banner left the screen
- **WHEN** its agent reports that it waits for an answer while nobody looks at the tab
- **THEN** a banner with the line `답변 필요` is on the screen

#### Scenario: Two numbers

- **WHEN** the notifications 3 and 4 are given
- **THEN** Windows holds two notifications of hanji

#### Scenario: One of two is taken away

- **GIVEN** the notifications 3 and 4
- **WHEN** the notification 3 is taken away
- **THEN** Windows holds one notification of hanji, the notification 4

#### Scenario: A banner that is on the screen

- **GIVEN** the banner of the notification of a tab on the screen
- **WHEN** the person looks at that tab for 1 second
- **THEN** the banner is gone from the screen

#### Scenario: A number that Windows does not hold

- **GIVEN** the notification 4
- **WHEN** the notification 9 is taken away
- **THEN** Windows still holds the notification 4

### Requirement: The window program writes the name of hanji for the notifications

When the app asks what the system allows, the window program writes the name `hanji` as the value `DisplayName` of the key `Software\Classes\AppUserModelId\kr.co.salesmaker.hanji` of the registry of the user, before it answers. It does not write the name before the app asks. When the name cannot be written, it answers that nothing is allowed.

#### Scenario: The first question

- **GIVEN** a user whose registry does not hold the key of an identity
- **WHEN** a notifier with that identity is asked what the system allows
- **THEN** the key of that identity holds the value `DisplayName` with `hanji` when the answer is there

#### Scenario: Nothing was asked yet

- **GIVEN** a user whose registry does not hold the key of an identity
- **WHEN** a notifier with that identity starts and takes away what an earlier run left
- **THEN** the registry does not hold the key of that identity

#### Scenario: The name cannot be written

- **GIVEN** a notifier with an identity of 300 letters, which is longer than the name of a key may be
- **WHEN** it is asked what the system allows
- **THEN** it answers that nothing is allowed

#### Scenario: The window program is asked

- **WHEN** the app of a test orders the window program to tell what the system allows
- **THEN** the app is told what is allowed, and the key of `kr.co.salesmaker.hanji` holds the value `DisplayName` with `hanji`

### Requirement: What Windows allows is notifications and marks, or nothing

The window program answers the question what the system allows from the setting that Windows holds for the notifications of hanji: nothing when the setting says that they are turned off, and notifications and marks when they are enabled and while Windows gives no setting, which it does until the first notification of hanji was shown. It does not answer that the person has not decided.

#### Scenario: The notifications of hanji are enabled

- **WHEN** the setting of Windows is `Enabled`
- **THEN** the answer is notifications and marks

#### Scenario: The notifications are turned off

- **WHEN** the setting of Windows is `DisabledForApplication`, `DisabledForUser`, `DisabledByGroupPolicy` or `DisabledByManifest`, each in turn
- **THEN** each answer is nothing

#### Scenario: Windows gives no setting

- **WHEN** Windows gives no setting
- **THEN** the answer is notifications and marks

#### Scenario: No notification was shown yet

- **GIVEN** an identity under which no notification was shown
- **WHEN** a notifier with that identity is asked what the system allows
- **THEN** it answers notifications and marks

### Requirement: The button on the taskbar shows the count of the tabs that call

On Windows the window program follows the order to mark the icon with a disc on the button of hanji on the taskbar that shows the count, and for the count 0 it takes the disc away. The description of the disc is `알림 <count>개`, with the count as it was ordered. When Windows tells the window that its button on the taskbar was made, the window program sets the disc of the last count again. The window program goes on after the order.

#### Scenario: Two tabs call

- **WHEN** the app orders the mark 2
- **THEN** the button of hanji on the taskbar has a red disc with `2`, whose description is `알림 2개`

#### Scenario: The last call ends

- **GIVEN** the button with a disc
- **WHEN** the app orders the mark 0
- **THEN** the button has no disc

#### Scenario: The description of a count

- **WHEN** the descriptions are written for the counts 1 and 12
- **THEN** they are `알림 1개` and `알림 12개`

#### Scenario: The button is made anew

- **GIVEN** a window program that was ordered the mark 2, and a button of hanji whose disc another program took away
- **WHEN** the window gets the message of a button that was made
- **THEN** the button has the disc with `2`

#### Scenario: A mark after a button that was made

- **GIVEN** a window program that was ordered the mark 2
- **WHEN** its window gets the message of a button that was made, and the app of a test then orders the mark 0 and orders the window program to tell what the system allows
- **THEN** the app is told what is allowed

#### Scenario: The message of a button that was made

- **WHEN** a message of the window has the number that Windows registered under the name `TaskbarButtonCreated`, and another message has another number above 49,151
- **THEN** the first is read as the button that was made, and the second as nothing

#### Scenario: A mark and then a question

- **WHEN** the app of a test orders the mark 2 and then orders the window program to tell what the system allows
- **THEN** the app is told what is allowed

### Requirement: The disc of a count is a red circle with the count in white

The disc is a circle of the colour `#c42b1c` that touches the four edges of its square, with the count in white for a count from 1 to 9, and with `9+` for each greater count. It is one icon file with a picture of 16 and one of 32 pixels. A dot of the picture is transparent, of the colour of the circle, or white, and only a dot at the edge of the circle is in part transparent.

The digits are of a font of 3 by 5 dots, and the `+` is of 3 by 3 dots. In the rows below `#` is white:

| `1` | `2` | `3` | `4` | `5` | `6` | `7` | `8` | `9` | `+` |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `.#.` | `###` | `###` | `#.#` | `###` | `###` | `###` | `###` | `###` | `.#.` |
| `##.` | `..#` | `..#` | `#.#` | `#..` | `#..` | `..#` | `#.#` | `#.#` | `###` |
| `.#.` | `###` | `###` | `###` | `###` | `###` | `..#` | `###` | `###` | `.#.` |
| `.#.` | `#..` | `..#` | `..#` | `..#` | `#.#` | `..#` | `#.#` | `..#` | |
| `###` | `###` | `###` | `..#` | `###` | `###` | `..#` | `###` | `###` | |

In the picture of 16 pixels a dot of a digit is 2 by 2 pixels. The digit of a count from 1 to 9 has its upper left corner at the pixel 5 from the left and 3 from the top, counted from 0. For a greater count the `9` has its upper left corner at the pixel 3 from the left and 3 from the top, and the `+`, with dots of 1 pixel, at the pixel 10 from the left and 3 from the top. The picture of 32 pixels is the same with each length doubled.

#### Scenario: The picture of each count up to nine

- **WHEN** the pictures of 16 and of 32 pixels are drawn for each count from 1 to 9
- **THEN** the white pixels of each picture are those of the digit of its count at its place and size, each other pixel whose middle is nearer to the middle of the picture than half its width less one pixel has the colour `#c42b1c` and is not transparent, and each pixel whose middle is farther than half its width and one pixel is transparent

#### Scenario: More than nine

- **WHEN** the pictures are drawn for the counts 10, 12 and 4,294,967,295
- **THEN** the three are the same picture, whose white pixels are those of the `9` and of the `+` at their places and sizes, on the same circle

#### Scenario: The file of a disc

- **WHEN** the icon file is written for the count 3
- **THEN** it names two pictures, of 16 and of 32 pixels with 32 bits a pixel, and each holds the picture that was drawn for that size

#### Scenario: Windows reads the file of a disc

- **WHEN** Windows is asked for an icon from the file of the count 3 and from that of the count 12
- **THEN** it gives an icon each time

### Requirement: A click on a notification of Windows is told to the app

When the person clicks a notification of hanji while the window program runs, the window program tells the app the number of that notification. A notification that the person closes, and one that leaves the screen by itself, is told to nobody.

#### Scenario: The person clicks a notification

- **GIVEN** a window of hanji that shows the second tab, and the notification of the first
- **WHEN** the person clicks the notification
- **THEN** the window shows the first tab

#### Scenario: The banner leaves the screen by itself

- **GIVEN** a window of hanji that shows the second tab, and the banner of the notification of the first
- **WHEN** the banner leaves the screen without a click
- **THEN** the window still shows the second tab

### Requirement: The window of Windows comes to the front on the order to show it

On the order to show the window, the window program restores a window that was minimised and brings the window to the front, so that the keys that the person then types reach hanji. A window that was not minimised keeps its size and its place.

#### Scenario: Another program is in front

- **GIVEN** a window of hanji behind the window of another program, and the notification of a tab
- **WHEN** the person clicks the notification and types a line
- **THEN** the window of hanji is in front, and the terminal of that tab gets the line

#### Scenario: The window was minimised

- **GIVEN** a window of hanji that was minimised, and the notification of a tab
- **WHEN** the person clicks the notification
- **THEN** the window is open and in front

#### Scenario: The window fills the screen

- **GIVEN** a window of hanji that was made as large as the screen
- **WHEN** the app of a test orders the window program to show the window
- **THEN** the window is still as large as the screen

### Requirement: The notifications of hanji are taken away at the start and at the end of the window program

When the window program starts, it takes away each notification of hanji that Windows still holds, also one that another window program of hanji gave. When it ends, it takes away each notification that it gave, and leaves those of another window program of hanji.

#### Scenario: A run before left a notification

- **GIVEN** a notification that a notifier gave and did not take away
- **WHEN** another notifier with the same identity takes everything away
- **THEN** Windows holds no notification of that identity

#### Scenario: A window program that was killed left a notification

- **GIVEN** a window program that gave a notification and was killed
- **WHEN** a window program starts
- **THEN** Windows holds no notification of hanji

#### Scenario: One of two ends

- **GIVEN** two notifiers with the same identity, each with a notification 3 that it gave after both started
- **WHEN** the first ends
- **THEN** Windows holds one notification of that identity, that of the second

#### Scenario: The window program ends

- **GIVEN** a window program that gave a notification
- **WHEN** the app of a test orders it to end
- **THEN** Windows holds no notification of hanji

### Requirement: An address that the app orders to open is given to Windows

On the order to open an address, the window program of Windows gives the address, as it was ordered, to Windows, which opens it with the program that the person set for that kind of address. It asks Windows to show no window of its own for an address that Windows does not take. The window program tells the app the number of the order, with whether Windows took the address.

#### Scenario: A kind of address that has a program

- **GIVEN** a kind of address that the user set a program for, which writes the address that it gets into a file
- **WHEN** the app of a test orders with the number 7 that the address `a%20b?c=1&d=2` of that kind is opened
- **THEN** the file holds that address, letter for letter, and the app is told that the address 7 was opened

#### Scenario: A kind of address whose program is not there

- **GIVEN** a kind of address that the user set a program for, and the file of that program is not there
- **WHEN** the app of a test orders with the number 8 that an address of that kind is opened
- **THEN** the app is told that the address 8 was not opened, and the window of hanji is still in front

### Requirement: A file that the app orders to show is selected in a window of the Explorer

On the order to show a file, the window program of Windows has the Explorer show the folder that holds the file in a window, with the file selected, and that window comes in front of the window of hanji. The window program does not have Windows open the file, so a file that Windows would run does not run. A folder is shown as a file is: selected in the folder that holds it.

#### Scenario: A file that would run

- **GIVEN** the folder `shown` with the file `run.cmd`, which writes a file when it runs
- **WHEN** the app of a test orders that `run.cmd` is shown
- **THEN** a window of the Explorer is open on `shown` with `run.cmd` selected, and the file that `run.cmd` writes is not there

#### Scenario: hanji is in front

- **GIVEN** a window of hanji in front
- **WHEN** the app of a test orders that a file is shown
- **THEN** the window of the Explorer on the folder of the file is in front

#### Scenario: A path with a space and a comma

- **GIVEN** the folder `shown, here` with the file `a b.txt`
- **WHEN** the app of a test orders that `a b.txt` is shown
- **THEN** a window of the Explorer is open on `shown, here` with `a b.txt` selected

#### Scenario: A folder

- **GIVEN** the folder `shown` with the folder `inside`
- **WHEN** the app of a test orders that `inside` is shown
- **THEN** a window of the Explorer is open on `shown` with `inside` selected

### Requirement: A file that the app orders to open as plain text opens in the program for .txt

On the order to open a file as plain text, the window program of Windows has Windows open the file with the program that the person set for files that end in `.txt`, whatever the ending of the file, also when another program is set for that ending.

#### Scenario: An ending without a program and an ending with one

- **GIVEN** a file whose name ends in `.scm`, an ending that no program of the computer is set for, and a file with an ending that the user set a program for, which writes a file when it runs
- **WHEN** the app of a test orders, for each of the two, that the file is opened as plain text
- **THEN** for each a window of the program for `.txt` comes up that names the file in its title, and the file that the program of the second ending writes is not there

### Requirement: The window of Windows is minimised on the order

On the order to minimise the window, the window program of Windows minimises the window and tells the app that the window is not visible. When the window comes back, it tells the app that the window is visible.

#### Scenario: The order

- **WHEN** the app of a test orders that the window is minimised
- **THEN** the window is minimised, and the app is told that the window is not visible

#### Scenario: The window comes back

- **GIVEN** a window that was minimised on the order
- **WHEN** the app of a test orders that the window is shown
- **THEN** the app is told that the window is visible

#### Scenario: The key of the person

- **WHEN** the window shows its one tab and the person presses M with Control and Shift
- **THEN** the window is minimised

### Requirement: A file address on Windows names a path of Windows

On Windows `hanji-app` reads the path of a `file` address of this computer as a path of Windows. A `%` with two digits of base 16 is the byte that they write, the bytes are read as UTF-8, and the `/` before the letter of a drive is left out. The path that is looked for, and that the window program is ordered to show, is absolute, with `\` between its parts. A path that begins with `/` and names no drive is on the drive of the folder in which the app was started, and a path that does not begin with `/` is in that folder. A path that names a share of another computer or a device, which is a path that Windows writes with `\\` at its start, is not looked for, and is refused with the notice that the spec `window` gives for a file of another computer. A file that is not at its path is refused with the notice that the spec `window` gives for a file that is gone.

#### Scenario: A file on a drive

- **GIVEN** the file `C:\work\a b\notes.md`
- **WHEN** the user opens the link `file:///C:/work/a%20b/notes.md` or the link `file://localhost/C:/work/a%20b/notes.md`
- **THEN** the app orders that `C:\work\a b\notes.md` is shown

#### Scenario: A name in Korean

- **GIVEN** the file `C:\work\메모.md`
- **WHEN** the user opens the link `file:///C:/work/%EB%A9%94%EB%AA%A8.md`
- **THEN** the app orders that `C:\work\메모.md` is shown

#### Scenario: A path without a drive

- **GIVEN** an app that was started in a folder of the drive `D:`, and the file `D:\work\notes.md`
- **WHEN** the user opens the link `file:///work/notes.md`
- **THEN** the app orders that `D:\work\notes.md` is shown

#### Scenario: A path that does not begin with a slash

- **GIVEN** an app that was started in the folder `D:\work`, which holds `notes.md`
- **WHEN** the user opens the link `file:notes.md`
- **THEN** the app orders that `D:\work\notes.md` is shown

#### Scenario: A share of another computer and a device

- **WHEN** the user opens the link `file:////server/share/notes.md`, the link `file:///%5C%5Cserver%5Cshare%5Cnotes.md` or the link `file:///C:/work/NUL`
- **THEN** nothing is shown
- **AND** a notice says `다른 컴퓨터의 파일이라 열 수 없어요`

#### Scenario: A file that is not there

- **WHEN** the user opens the link `file:///C:/work/gone.md` while `C:\work` holds no `gone.md`, or the link `file:///home/ada/notes.md` while the drive of the app holds no `\home\ada\notes.md`
- **THEN** nothing is shown
- **AND** a notice says `파일을 찾지 못했어요. 옮겼거나 지웠는지 확인해 주세요`

### Requirement: A menu that the app orders is a menu of Windows

On the order to open a menu, the window program of Windows opens a menu of Windows whose upper left corner is at the point of the order, with the items and the lines between them in the order of the order. An `&` in the text of an item is shown as it is, and a tab character in it as a space. A menu that would leave the screen at that point stands on it as a whole.

#### Scenario: A menu in the window

- **WHEN** the app of a test orders a menu at the point 60, 80 with the items `이름 바꾸기` and `R&D`, a tab character and `폴더` in one text, a line, and the item `탭 닫기`
- **THEN** a menu of Windows stands with its corner at that point of the window, and holds `이름 바꾸기`, `R&D 폴더`, a line and `탭 닫기` in this order

#### Scenario: A menu at the edge of the screen

- **WHEN** the window stands in the lower right corner of the screen, and the app of a test orders a menu at a point near that corner of the window
- **THEN** the right and the lower edge of the menu are on the screen

### Requirement: A menu that opens under a held button stays open when the button is let go

A menu that the window program of Windows opens while the person holds a button of the mouse down stays open when the person lets that button go.

#### Scenario: The button is let go

- **WHEN** the person holds the secondary button down, in another case the primary one, the app orders a menu at the place of the pointer, and the person lets the button go and then clicks the first item
- **THEN** each time the menu is open until the click, and the click chooses that item

### Requirement: The end of a menu is told with the chosen line

When a menu ends, the window program of Windows tells the app the number of the order with the line that the person chose, counted from 0 over the items and the lines between them, or with none when the person chose nothing.

#### Scenario: An item is chosen with the keys

- **WHEN** a menu of two items, a line and a third item is open under the number 7, and the person strikes the down arrow three times and then Return
- **THEN** the app is told that the menu 7 ended with the line 3

#### Scenario: An item is chosen with the mouse

- **WHEN** a menu is open under the number 7, and the person clicks its first item
- **THEN** the app is told that the menu 7 ended with the line 0

#### Scenario: The menu is left

- **WHEN** a menu is open under the number 7, and the person strikes Escape, in another case clicks beside the menu
- **THEN** each time the app is told that the menu 7 ended without a line

### Requirement: An open menu on Windows takes the keys

While a menu that the app ordered or the menu of the window is open, the keys that the person strikes go to the menu and are not told to the app. The Space that opens the menu of the window together with Alt is not told either. When no menu is open any more, the next key is told to the app.

#### Scenario: Keys under an open menu

- **WHEN** a menu of two items, a line and a third item is open, and the person strikes `a`, the down arrow three times and Return
- **THEN** the menu ends with the line 3, and the app is told no key and no text

#### Scenario: Keys under the open menu of the window

- **WHEN** the person opens the menu of the window with Alt and Space, and strikes the arrows and Return on an item of the app
- **THEN** the app is told of that item, and of no key and no text, the Space among them

#### Scenario: The letter after Escape

- **WHEN** the person opens a menu of the app in the menu of the window with the keys, leaves both with Escape twice, and strikes `a`
- **THEN** after the first Escape the menu of the window is still open, and the app is told of the text `a`

#### Scenario: The letter after another end of a menu

- **WHEN** the person chooses an item of the app in the menu of the window, in another case leaves a menu that the app ordered with Escape, and in a third chooses an item in it, and then strikes `a`
- **THEN** each time the app is told of the text `a`

### Requirement: The window of Windows goes on under an open menu and under an open panel

While a menu that the app ordered, the menu of the window or the folder panel is open, the window program of Windows draws the pictures that the app sends and follows its orders. A menu that the app orders while the menu of the window is open opens when that one ended.

#### Scenario: A picture under an open menu and under an open panel

- **WHEN** a menu that the app ordered is open, in another case the menu of the window, in a third the folder panel, and the app sends a picture
- **THEN** each time the app is told that the picture was drawn, and the menu or the panel is still open

#### Scenario: Another order under an open menu

- **WHEN** a menu that the app ordered is open, in another case the menu of the window, in a third the folder panel, and the app orders that the fonts of one width are told
- **THEN** each time the app is told them while the menu or the panel is open

#### Scenario: A menu that the app orders under the menu of the window

- **WHEN** the menu of the window is open, the app orders a menu of one item, and the person leaves the menu of the window with Escape
- **THEN** the menu of the window stays as it is until it ends, and the menu of one item is open after it

### Requirement: The window of Windows takes nothing under an open panel

While the folder panel is open, the window of hanji takes no key and no press, as on macOS. It takes them again when the panel ended.

#### Scenario: The window under the panel

- **WHEN** the folder panel is open, and the person then leaves it with Escape
- **THEN** Windows gives the window no input while the panel is open, and gives it input after that

### Requirement: An order closes the menu or the panel that is open on Windows

On the order to close what is open, the window program of Windows closes the menu or the folder panel with the number of the order and tells the app that it ended without a choice. A menu or a panel whose order was followed by the order to close it, before the window program opened it, does not open, and the app is told no end of it. What the app orders after that opens.

#### Scenario: A menu is closed

- **WHEN** a menu is open under the number 7, and the app orders that 7 is closed
- **THEN** no menu is open, and the app is told that the menu 7 ended without a line

#### Scenario: Another number is closed

- **WHEN** a menu is open under the number 7, and the app orders that 6 is closed
- **THEN** the menu 7 is still open

#### Scenario: The folder panel is closed

- **WHEN** the folder panel is open under the number 9, and the app orders that 9 is closed and then orders a panel under the number 10
- **THEN** the app is told that the panel 9 ended without a folder, and the panel 10 opens and stays until the person ends it

#### Scenario: A menu and a panel that are not open yet

- **WHEN** the app orders the menu 7, that 7 is closed, the panel 9, that 9 is closed, and the menu 8, one right after the other
- **THEN** one menu opens and no panel, the app is told the end of the menu 8 and none of 7 and 9, and nothing opens after it

### Requirement: The folder panel of Windows gives the chosen folder

On the order to open the folder panel, the window program of Windows opens the dialog of Windows that chooses one folder, with the text of the order as its title and the word of the order on the button that chooses. The dialog shows folders and no files. It begins at the folder of the order, and opens also when that folder is not there. When it ends, the window program tells the app the number of the order with the path of the chosen folder as Windows writes it, or with none when the person chose nothing.

#### Scenario: The folder where the panel begins is chosen

- **GIVEN** the folder `begins-here` with a folder and a file in it
- **WHEN** the app of a test orders the panel under the number 9 with the text `새 탭을 열 폴더를 골라 주세요`, the word `열기` and the path of `begins-here` with a `/` in the place of a `\`, and the person strikes Return
- **THEN** the dialog had that text as its title and a button `열기`, and showed the folder in `begins-here` and not the file, and the app is told that the panel 9 ended with the path of `begins-here`, written with `\`

#### Scenario: The panel is left

- **WHEN** the panel is open under the number 9, and the person strikes Escape
- **THEN** the app is told that the panel 9 ended without a folder

#### Scenario: A folder that is not there

- **WHEN** the app of a test orders the panel with a folder that is not there
- **THEN** the dialog opens

### Requirement: hanji for Windows ends under an open menu and under an open panel

When `hanji-app.exe` ends while a menu or the folder panel is open, `hanji.exe` closes it and ends.

#### Scenario: The app ends under a menu and under a panel

- **WHEN** a menu is open, in another case the folder panel, and `hanji-app.exe` ends
- **THEN** each time the window, the menu and the panel are gone, and `hanji.exe` ends

### Requirement: The fonts of one width are told on Windows

On the order to tell the fonts of one width, the window program of Windows tells the app the names of the installed families of fonts whose letters `i`, `l`, `M`, `W` and `0` are there and are of one width, in the order of their names.

#### Scenario: The fonts of a computer with Windows

- **WHEN** the app of a test orders that the fonts of one width are told
- **THEN** the app is told a list in the order of the names that holds `Consolas`, `Courier New` and `Lucida Console` and neither `Arial` nor `Segoe UI`

#### Scenario: One letter is missing or of another width

- **WHEN** a family lacks one of the five letters, and another one has one of them in another width than the rest
- **THEN** neither of them is of one width

### Requirement: A folder has one name on Windows

When `hanji-app` on Windows notes a folder in the list of the folders used before, or gives one that was chosen to a command, it names a folder in the folder of the user as `~/` and the parts below it with `/` between them, and the folder of the user itself as `~/`. It names another folder as Windows writes it, with `\` between the parts and without one at the end, but for the folder of a drive itself. So a folder has one name with either separator and with or without one at its end. A name whose letters differ in their case, that holds `..`, or that has a short name of Windows in the place of a long one, such as `PERSON~1`, stays another name.

#### Scenario: A folder of the user in its forms

- **GIVEN** the folder of the user `C:\Users\person`
- **WHEN** a tab is opened in `C:\Users\person\work\a b`, in `~\work\a b` and in `~/work/a b/`
- **THEN** the list holds `~/work/a b` once

#### Scenario: The name that a command gets

- **GIVEN** the folder of the user `C:\Users\person`
- **WHEN** the person chooses `C:\Users\person\work\a b` in the panel, then `C:\Users\person` and then `C:\work`
- **THEN** the command gets `~/work/a b`, `~/` and `C:\work`, and the list gets the same names

#### Scenario: A folder outside the folder of the user

- **WHEN** a tab is opened in `C:/work`, in `C:\work\`, in `C:\` and in `\\server\share\work\`
- **THEN** the list holds `C:\work` once, `C:\` and `\\server\share\work`

#### Scenario: Another case and two dots

- **WHEN** a tab is opened in `C:\work`, in `C:\WORK` and in `C:\work\..\work`
- **THEN** the list holds the three names

#### Scenario: A short name of Windows

- **GIVEN** the folder of the user `C:\Users\person`, whose short name is `PERSON~1`
- **WHEN** a tab is opened in `C:\Users\person\work`, and the person then chooses `C:\Users\PERSON~1\work` in the panel
- **THEN** the command gets `C:\Users\PERSON~1\work`, and the list holds that name and `~/work`

### Requirement: A folder that the person chooses on Windows opens a tab

On Windows the key O with Control and Shift opens the menu of the folders used before. A folder that is chosen in it, or in the folder panel that its last item `폴더 고르기…` opens, gets a tab, as the spec `tabs` says of macOS.

#### Scenario: The menu and then the panel

- **GIVEN** a configuration whose folder of a new tab is `~\work`, one tab in it, and the folder `~/other` in the list from before
- **WHEN** the person strikes O with Control and Shift and chooses `~/other`, and then strikes the same key, chooses the last item and strikes Return in the panel
- **THEN** a second and a third tab are open in the folder `other` of the user, and the list holds `~/other` and `~/work` in this order

### Requirement: The row of the file shows its path on Windows

On Windows the row `설정 파일` of the settings shows the path of the `init.scm` in `%APPDATA%\hanji`, and `:first-file` of the view holds the same text. The path is written as the requirement "A folder has one name on Windows" writes the name of a folder.

#### Scenario: The folder that Windows gives a user

- **GIVEN** the folder of the user `C:\Users\person`, and `%APPDATA%` with `C:\Users\person\AppData\Roaming`
- **WHEN** the person opens the settings
- **THEN** the row `설정 파일` shows `~/AppData/Roaming/hanji/init.scm`, and `:first-file` is that text

#### Scenario: A folder outside the folder of the user

- **WHEN** `%APPDATA%` is `D:\roaming`, and the person opens the settings
- **THEN** the row `설정 파일` shows `D:\roaming\hanji\init.scm`, and `:first-file` is that text

### Requirement: The tab for the settings on Windows opens in the folder that hanji reads

On Windows the tab that `open-tab-in-configuration` opens is in `%APPDATA%\hanji`, the folder from which hanji reads the configuration and into which it writes the guide for the agent.

#### Scenario: The tab for the agent

- **GIVEN** `%APPDATA%` with a folder outside the folder of the user, a `hanjirc` in its folder `hanji` that binds a key to `open-settings-agent`, and a command of a new tab that shows the folder that it runs in
- **WHEN** the person presses that key
- **THEN** a second tab is open in the folder of that `hanjirc`, which holds `init.scm`, `AGENTS.md` and `CLAUDE.md` too

### Requirement: The settings on Windows have no row for the Option key

On Windows the settings hold the rows that the spec `settings` gives, in their groups and in their order, without the row `Option 키`. A file may set `:option-key` on Windows as on macOS, and the option changes nothing there of what a key gives.

#### Scenario: The rows on Windows

- **WHEN** a person without a configuration opens the settings on Windows
- **THEN** they hold `시작 폴더`, `꺼진 탭`, `최대화해서 열기`, `알림`, `글꼴`, `글자 크기`, `배경의 진하기`, `커서 모양`, `커서 깜빡임`, `굵은 글자 밝게`, `선택하면 복사`, `Claude에게 맡기기` and `설정 파일` in this order, and no other row
- **AND** they stand in four groups with the titles `시작`, `모양`, `입력` and `직접 만들기`, of 4, 6, 1 and 2 rows, of which the third holds `선택하면 복사` alone

#### Scenario: A file sets the option

- **WHEN** a file of the person on Windows sets `:option-key` to `:characters`
- **THEN** the configuration is in force with that value

#### Scenario: A letter with Alt under each value of the option

- **WHEN** the option is `:alt`, and in another case `:characters`, and the person presses B with Alt on Windows
- **THEN** the program in the tab gets Escape and `b` in each case

### Requirement: Refused notifications are told on Windows with the settings of Windows

While the option `:notifications` is on and Windows does not allow the notifications of hanji, the row `알림` of the settings on Windows shows `Windows 설정의 알림에서 hanji를 켜 주세요`, and not the sentence that names the settings of macOS. While the option is off, or Windows allows them, the row shows neither.

#### Scenario: Windows does not allow the notifications

- **WHEN** the settings are open on Windows, the option is on, and Windows does not allow the notifications of hanji
- **THEN** the row `알림` shows `Windows 설정의 알림에서 hanji를 켜 주세요` and no sentence about `시스템 설정`

#### Scenario: The option is off, or Windows allows the notifications

- **WHEN** the settings are open on Windows, in one case with the option off while Windows does not allow the notifications, and in another with the option on while Windows allows them
- **THEN** the row `알림` shows neither of the two sentences in each case

### Requirement: The row of the font on Windows names Cascadia Mono while no family is set

While the configuration in force sets no family, the row `글꼴` of the settings on Windows shows `Cascadia Mono` as the font. It does not look at which fonts are installed, so it shows that name also where the text is in Consolas because Cascadia Mono is missing.

#### Scenario: No family is set

- **WHEN** the settings are open on Windows and no file sets a family, on a computer with Cascadia Mono and on one without it
- **THEN** the row `글꼴` shows `Cascadia Mono` each time

#### Scenario: The default configuration is in force beside a file with a family

- **WHEN** `settings.scm` holds the family Consolas, and the person chose `기본 설정 사용` on Windows
- **THEN** the row `글꼴` shows `기본 설정을 쓰고 있어요: Cascadia Mono`

### Requirement: The window of Windows lets through what is behind it

`hanji.exe` draws the ground of each picture with the opacity that the picture gives it, whatever the opacity of the picture before was, and what is behind the window of hanji is seen through that ground as far as it is not opaque. An item on the ground is drawn with its own opacity.

#### Scenario: A window of another program behind the terminal

- **WHEN** the description gives an opacity of 0.5, and a red window of another program lies behind the terminal
- **THEN** the ground of the terminal over that window has the colour halfway between its own and red
- **AND** the list of the tabs has its own colour

#### Scenario: Cells with a ground of the program

- **WHEN** the description gives an opacity of 0.5, and a program writes cells with a blue ground over a red window of another program
- **THEN** those cells are blue

#### Scenario: Letters and fills on a ground that is not opaque

- **WHEN** a picture has a ground with an opacity of 0.5, and holds an opaque red fill, a red fill with an opacity of 0.5 and opaque red letters
- **THEN** the first fill and the inside of the letters are opaque red
- **AND** the second fill has an opacity of 0.75 together with the ground under it

#### Scenario: Another opacity while the window is open

- **WHEN** the window is open over a red window of another program, and the description gives an opacity of 0.5, then one of 1 and then one of 0.5 again, without a key or a press in the window
- **THEN** the ground of the terminal is halfway to red, then has its own colour, and then is halfway to red again

### Requirement: A picture fills the window of Windows after a change of its size

After each change of the size of the window, `hanji.exe` draws the inside of the window anew: the ground over the whole of it, and each item at the place that the picture gives it. It does so also while the person still drags an edge, on a computer on which Windows shows the content of a window that is dragged.

#### Scenario: A window that became larger and then smaller

- **WHEN** the window is made wider and higher, and then as small as before
- **THEN** the part that was not in the window before is drawn in the ground of the terminal
- **AND** the list of the tabs, the line beside it, the row of the shown tab and the first line of the terminal keep their places in both sizes

#### Scenario: An edge that is still dragged

- **WHEN** Windows shows the content of a window that is dragged, and the person drags the right edge of the window outwards and holds it there
- **THEN** the part that was not in the window before is drawn in the ground of the terminal while the button is still held
- **AND** the list of the tabs, the line beside it, the row of the shown tab and the first line of the terminal keep their places

### Requirement: The window program of Windows answers for a picture after a refresh of the screen

`hanji.exe` tells `hanji-app` that a picture was drawn after the first refresh of the screen that follows the drawing. The answers for several pictures come in the order of the pictures.

#### Scenario: Each picture is drawn after the answer for the one before

- **WHEN** 30 pictures are drawn, each at once after the answer for the one before
- **THEN** the answers take about as long as 30 refreshes of the screen

#### Scenario: Pictures that do not wait for an answer

- **WHEN** 3 pictures are drawn without a pause
- **THEN** the app is told of the 3 in their order

### Requirement: The window of Windows shows the text that an input method has in work

`hanji.exe` tells `hanji-app` the text that an input method has in work each time it changes, and when nothing of it is left. `hanji-app` draws it as the spec `window` says of a composition: underlined at the cursor of the terminal, or in the field that is open. Backspace takes the letters of a syllable back one by one in both. The program in the tab gets nothing of the text in work. What the input method finished is sent as text at once, also while the next syllable is in work, and the next syllable stays whole.

#### Scenario: A syllable in work and the one before it

- **WHEN** the Korean input method is on, and the person types the keys of `한` and then `ㅏ` at the prompt
- **THEN** after the keys of `한` a line stands under the two cells from the cursor on, and the row of the prompt holds nothing after the prompt
- **AND** after `ㅏ` the row of the prompt holds `하`, and the line stands under the two cells after it alone

#### Scenario: The letters of a syllable in work

- **WHEN** the person types the keys of `한` at the prompt, and then a space
- **THEN** the two cells above the line show before the space what they show after it, when the row of the prompt holds `한`

#### Scenario: A last letter that moves

- **WHEN** the Korean input method is on, and the person types the keys of `하난` and a space
- **THEN** the row of the prompt holds `하난`

#### Scenario: A word on two builds of Windows

- **WHEN** the person types the keys of `한글` and a space, on Windows Server 2025 and on Windows 11 with the build 26300
- **THEN** each time the row of the prompt holds `한글`

#### Scenario: Backspace in a syllable

- **WHEN** the row of the prompt holds `ab`, and the person types the keys of `안` and presses Backspace four times
- **THEN** a line stands under the two cells after `ab` until the third press takes the last letter of the syllable
- **AND** the letters in work are `아` after the first press, `ㅇ` after the second and none after the third
- **AND** the row of the prompt holds `ab` after the third press and `a` after the fourth

#### Scenario: A name in its field

- **WHEN** the person presses the key that renames a tab, types the keys of `한글` in the field and presses Enter
- **THEN** a line stands under the first syllable in the field while it is in work
- **AND** the tab has the name `한글` at the end, and the row of the prompt holds nothing after the prompt

#### Scenario: Backspace in a field

- **WHEN** the field for the name of a tab holds `ab`, and the person types the keys of `한`, presses Backspace once and presses Enter
- **THEN** the tab has the name `ab하`

### Requirement: The Hanja key replaces the word before the cursor

`hanji.exe` tells Windows where on the screen the text in work stands, and the list of characters that the Hanja key opens stands below it. The list is for what Windows takes from the syllables that were written one after the other and of which the last is in work, as in each text box of Windows. What the person chooses takes the place of the syllables that Windows took, and of no other: `hanji.exe` tells Backspace once for each character of them that was sent, and then the choice as text. When the person leaves the list without a choice, the syllables stay as they were typed. A key other than those of the input method, a press of a button of the mouse, a menu that opens, another window, and another terminal or field that gets the keys end the word: what stands before them is not replaced. Neither hanji nor the program in the tab gets a key that the list takes. The list closes when the person turns to another window or to another tab, and when a menu opens.

#### Scenario: The second of two syllables

- **WHEN** the person types the keys of `한국`, presses the Hanja key and chooses the first word of the list
- **THEN** the list stands below the cells of `국`, which is in work
- **AND** the program in the tab gets one Backspace and then `寒國`, and the row of the prompt holds `寒國`

#### Scenario: A syllable before the end of a word

- **WHEN** the person types the keys of `한`, then types a space, in other cases presses the End key, presses in the terminal, goes to another window and back, opens a menu of the app in the menu of the window and leaves both, or opens the field for the name of the tab and leaves it with Escape, and then types the keys of `국`, presses the Hanja key and chooses the first character of the list
- **THEN** each time `한` stays as it is, and `國` stands where `국` was in work

#### Scenario: A list for a part of three syllables

- **WHEN** `나한국` was typed with `국` in work, Windows takes `한국` for its list, and the person chooses `寒國`
- **THEN** the program in the tab gets one Backspace and then `寒國`
- **AND** when Windows takes all three syllables, the program gets two Backspaces and then the choice

#### Scenario: Another device closes the tab of a word

- **WHEN** `한` was sent to the shown tab, another device closes that tab, and the person types the keys of `국` in the tab that is shown next, presses the Hanja key and chooses the first character of the list
- **THEN** the program in that tab gets `國` and no Backspace

#### Scenario: Escape in the list

- **WHEN** the list of the Hanja key is open for `한국`, and the person presses Escape
- **THEN** no list stands on the screen, and the row of the prompt holds `한국`

#### Scenario: An arrow in the list

- **GIVEN** a shell that ran a command, which the up arrow brings back
- **WHEN** the list of the Hanja key is open for `한국`, and the person presses the up arrow and Escape
- **THEN** the row of the prompt holds `한국`

#### Scenario: Enter in the list below a field

- **WHEN** the field for the name of a tab is open, and the person types the keys of `한국`, presses the Hanja key, chooses the first word of the list with Enter, types `1` and presses Enter
- **THEN** the list stands below the field
- **AND** the tab has the name `寒國1`

#### Scenario: Another tab while the list is open

- **WHEN** the list of the Hanja key is open for `한국` in the second of two tabs, and the person presses the first tab
- **THEN** no list stands on the screen
- **AND** the row of the prompt of the second tab holds `한국`

#### Scenario: Another window while the list is open

- **WHEN** the list of the Hanja key is open for `한국`, and the person goes to another window
- **THEN** no list stands on the screen
- **AND** the row of the prompt holds `한국`

#### Scenario: A menu while the list is open

- **WHEN** the list of the Hanja key is open for `한국`, and the person opens the menu of the window with a secondary click on the title bar
- **THEN** no list stands on the screen beside the open menu
- **AND** the row of the prompt holds `한국`

#### Scenario: Nothing in work

- **WHEN** the person types the keys of `한` and a space, presses the Hanja key, and types the keys of `안` and a space
- **THEN** no list opens, and the row of the prompt holds `한 안`

### Requirement: The text in work is sent once, to the tab where it began

When the person turns to something else, such as another tab, another window, a field of hanji or a paste, `hanji.exe` sends the text in work as text before anything else is done, and tells the input method that nothing is in work. The next letter begins a new syllable, also when the window is in front again.

#### Scenario: A press on another tab

- **WHEN** `한` is in work in the second tab, and the person presses the first tab and types the keys of `하난` and a space
- **THEN** the row of the prompt holds `한` in the second tab and `하난` in the first

#### Scenario: A key that opens a tab

- **WHEN** `한` is in work, and the person presses the key that opens a tab
- **THEN** the row of the prompt holds `한` in the tab where it was typed, and nothing after the prompt in the new tab

#### Scenario: The key that renames the tab

- **WHEN** `한` is in work at the prompt, and the person presses the key that renames the tab, types the keys of `하난` and presses Enter
- **THEN** the row of the prompt holds `한`, and the tab has the name `하난`

#### Scenario: A paste

- **WHEN** `한` is in work, the clipboard holds `ab`, and the person presses the key that pastes
- **THEN** the row of the prompt holds `한ab`

#### Scenario: Another window in front

- **WHEN** `한` is in work, a window of another program comes to the front and goes, and the person types the keys of `한` and a space
- **THEN** the row of the prompt holds `한` while the other window is in front
- **AND** a line stands under the two cells after it while the second `한` is in work, and the row of the prompt holds `한한` at the end

### Requirement: The window of Windows is active while it has the keyboard

`hanji.exe` tells `hanji-app.exe` that the window is active while Windows gives the keys of the person to it, and that it is not active at any other time, also when no window gets them. It tells a change without waiting for a key, and also when the change comes while it follows an order of the app, as when the order to show the window brings it to the front. The keys that the person strikes in the active window reach the app, and an input method composes in it.

#### Scenario: The order to show the window behind another one

- **GIVEN** a window of hanji behind another window that has the keyboard, and Windows lets hanji come to the front
- **WHEN** the app of a test orders the window program to show the window, and the person then strikes A
- **THEN** the app is told that the window is active before the key is struck, and is then told of the letter `a`

#### Scenario: Windows keeps the other window in front

- **GIVEN** a window of hanji behind another window that has the keyboard, and Windows does not let hanji come to the front
- **WHEN** the app of a test orders the window program to show the window
- **THEN** the app is not told that the window is active

#### Scenario: The person goes back to the window

- **GIVEN** a window of hanji behind another window that has the keyboard
- **WHEN** the person brings the window of hanji to the front, without an order of the app
- **THEN** the app is told that the window is active

#### Scenario: Another window gets the keyboard

- **GIVEN** a window of hanji that has the keyboard
- **WHEN** another window comes to the front
- **THEN** the app is told that the window is not active

#### Scenario: The order to minimise the window

- **GIVEN** a window of hanji that has the keyboard
- **WHEN** the app of a test orders the window program to minimise the window
- **THEN** the app is told that the window is not active

#### Scenario: Hangul after a press on a notification

- **GIVEN** the window of another program in front, the Korean input method with Hangul on, and the notification of a tab of PowerShell
- **WHEN** the person presses the notification and types the keys of `한`
- **THEN** the window shows that tab with `한` in work at its prompt

### Requirement: The menu of the window holds the menus of the app on Windows

The menu of the window is the one that Windows opens on a click on the icon in the title bar, on a secondary click on the title bar and on Alt with Space. Below the items of Windows it holds a line and then the menus that the app gives, each under its name, in the order of the app. Each of them holds the items and the lines between them in the order of the app, with a check mark at an item that the app marks, and grey where the app turns an item off. An `&` in a name or in the text of an item is shown as it is. The window has no menu bar, and Alt that is pressed alone opens no menu.

#### Scenario: The menus of hanji

- **WHEN** hanji runs with its default configuration, and the person presses Alt with Space
- **THEN** the menu of the window ends with a line, `hanji`, `탭`, `편집`, `보기` and `윈도우`, below the item of Windows that closes the window
- **AND** `편집` holds `복사`, `붙여넣기`, `찾기`, a line and `이모지 및 기호`, and the window has no menu bar

#### Scenario: Alt alone

- **WHEN** the person presses and releases Alt, and then strikes `a`
- **THEN** no menu is open, and `hanji-app.exe` is told of the text `a`

#### Scenario: Items in their states

- **WHEN** the app of a test gives a menu `R&D` with an item `A&B` that has a check mark, a line and an item that is turned off
- **THEN** the name of the menu is shown as `R&D` and the first item as `A&B` with a check mark, and the last item is grey

#### Scenario: The title bar

- **WHEN** the person clicks the title bar with the secondary button, and in another case the icon in it with the primary one
- **THEN** each time the menu that opens ends with the menus of the app

### Requirement: An item of the menus names its key as Windows writes it

An item whose key the app gives shows behind its text the keys that a person presses for it on Windows, as the requirement on the keys of `cmd` counts them: the names `Ctrl`, `Alt` and `Shift` of those that are held, in this order, and the key, a letter in its upper case, with `+` between them. An item without a key, and one whose key has no keys on Windows, shows none.

#### Scenario: The keys of hanji

- **WHEN** the configuration binds no key of an item, and the person opens `편집` and `보기` in the menu of the window
- **THEN** `복사` shows `Ctrl+Shift+C` behind its text, `글자 크게` shows `Ctrl+Shift+=`, and `이모지 및 기호`, whose key is `cmd+ctrl+space`, shows none

#### Scenario: The keys that are held

- **WHEN** the app of a test gives items with the keys `cmd+shift+]`, `opt+b`, `ctrl+opt+x`, `ctrl+space` and `cmd+opt+w`, and one without a key
- **THEN** the items show `Ctrl+Alt+Shift+]`, `Alt+B`, `Ctrl+Alt+X`, `Ctrl+Space`, and the last two none

### Requirement: A chosen item of the menus runs on Windows

When the person chooses an item of a menu of the app, `hanji.exe` tells the app that item, and the app does what the spec `window` says of it. A text that an input method has in work when the menu opens is told before the item. The item `윈도우 닫기` does what the item of Windows that closes the window does: the window and the app end, and the holder and the programs of the tabs go on. An item of Windows does in the window of hanji what it does in each window, and the app is told of no chosen item.

#### Scenario: Pasting from the menu

- **WHEN** the clipboard holds `from-the-menu`, and the person opens the menu of the window with Alt and Space and chooses `붙여넣기` in `편집` with the arrows and Enter
- **THEN** the row of the prompt holds `from-the-menu`

#### Scenario: Pasting from the menu after a syllable

- **WHEN** the clipboard holds `ab`, `한` is in work at the prompt, and the person chooses `붙여넣기` in the menu of the window
- **THEN** the row of the prompt holds `한ab`

#### Scenario: Closing from the menu

- **WHEN** `echo before-the-close` was typed with Enter, the person chooses `윈도우 닫기` in `윈도우`, and `hanji.exe` is started again for the same folder
- **THEN** `hanji.exe` and `hanji-app.exe` ended with the choice, the holder is the same process as before, and the window shows the line `before-the-close`

#### Scenario: An item of Windows

- **WHEN** the person chooses the item of Windows that minimises the window
- **THEN** the window is minimised, and the app is told of no chosen item

### Requirement: The menus of the window follow the app

When the app gives other menus, the menu of the window holds them in place of the earlier ones when it opens the next time. A menu of the window that is open then stays open as it is. Windows puts its own menu back before the other menus are written, so an item that another program added to the menu of the window goes with the earlier ones.

#### Scenario: The default configuration is chosen

- **WHEN** the person chooses `기본 설정 사용` in the menu of the window and opens `hanji` there again
- **THEN** the item has a check mark, and the menu of the window holds each menu of hanji once

#### Scenario: Other menus under an open menu

- **WHEN** the menu of the window is open, and the app of a test gives other menus
- **THEN** the open menu is still open and holds the earlier ones until it ends, and the next one holds the other ones alone

#### Scenario: An item of another program

- **WHEN** another program added an item to the menu of the window, and the app of a test gives menus after it
- **THEN** the menu of the window that opens next holds the items of Windows and the menus of the app, and not that item

### Requirement: The item for the emoji opens the emoji panel of Windows

On the order to list the emoji, `hanji.exe` strikes the Windows key with the period, the keys on which Windows opens its emoji panel. An emoji that Windows gives the window as a character of two halves is told to the app once, as one text.

#### Scenario: The item is chosen

- **WHEN** the app of a test orders that the emoji are listed
- **THEN** the period goes down and up while the Windows key is held, and no key is held after it

#### Scenario: An emoji of two halves

- **WHEN** Windows gives the window the two halves of `😀` one after the other
- **THEN** the app is told of the text `😀` once, and of no other text

### Requirement: What hanji tells of its window on Windows is what Windows answers

After each message that it handled, `hanji.exe` asks Windows whether its window has the keyboard, whether it holds the mouse, whether one of its menus is open, whether the person moves or sizes the window, at which scale it is, how large its picture is and whether it is shown. When a part of the answer differs from the answer before, it does what this spec says of that change, also when the change came while it handled another message. It tells the app at its first answer, and then when one of these differs, whether the window is active, whether the person moves or sizes it, its scale, its size and whether it is shown. A change that came and went while it handled one message is not told.

#### Scenario: Each part changes while a message is handled

- **WHEN** Windows answers after a message that the window holds the mouse, is in a menu, has the keyboard, is at 150%, is shown with a picture of 1200 by 800 pixels and is being moved, and answered the opposite of each and 100% after the message before
- **THEN** `hanji.exe` does what belongs to each of the six changes, each once

#### Scenario: A message that changes nothing

- **WHEN** Windows answers after a message what it answered after the message before
- **THEN** the app is told nothing of the window

#### Scenario: hanji starts minimised

- **WHEN** `hanji.exe` is started by a program that asks for a minimised window
- **THEN** the app is told that the window is not shown, and that it is shown when the app has ordered to show it

#### Scenario: The window comes to the front while a message is handled

- **GIVEN** a window of hanji behind the window of another program
- **WHEN** the app orders the window to be shown, so that Windows gives it the keyboard while `hanji.exe` handles the message that brought the order
- **THEN** the app is told that the window is active, and then the next key that the person strikes

#### Scenario: Windows keeps the front from the window

- **GIVEN** a window of hanji behind the window of another program, and Windows lets no program take the front
- **WHEN** the app orders the window to be shown
- **THEN** the app is not told that the window is active

#### Scenario: An edge is dragged too far

- **WHEN** the person drags the corner of the window until its picture is 300 by 200 points and lets go, and `hanji.exe` gives it 480 by 320 points while it handles the end of the drag
- **THEN** the app is told that the person sizes the window, and after the end that they do not, with a size of 480 by 320 points

#### Scenario: The window is moved by its title

- **WHEN** the person presses on the title of the window, moves the pointer and lets go
- **THEN** the app is told that the person moves the window until the button goes up

#### Scenario: The window leaves the screen under a held button

- **GIVEN** a press of the left button on the picture that was told and is still held
- **WHEN** the window is minimised, and then shown again
- **THEN** the app is told that the button was let go, that the window is neither shown nor active, and then that it is both

#### Scenario: A menu opens with a key held

- **WHEN** the person opens the menu of the window with Alt and Space
- **THEN** the app is told that Alt was let go

#### Scenario: A menu ends

- **GIVEN** the menu of the window is open, and the app gave other menus since it opened
- **WHEN** the person closes the menu with Escape
- **THEN** the menu holds the other menus when it is opened again

### Requirement: What the person set in Windows is read again while hanji runs

At least once a second `hanji.exe` reads the time of a double click, whether the apps are light or dark, and how many lines a notch of the wheel is. A value that changed is used from then on, also when no message told of the change, and the app is told a changed time or look.

#### Scenario: A time of a double click that no message told

- **WHEN** another program sets another time of a double click, and Windows sends no message of it
- **THEN** the app is told that time within a second

#### Scenario: A look of the apps that no message told

- **WHEN** the value of Windows for the look of the apps changes from light to dark, and Windows sends no message of it
- **THEN** the app is told that the apps are dark

#### Scenario: The lines of a notch that no message told

- **WHEN** another program sets 7 lines for a notch of the wheel, and Windows sends no message of it
- **THEN** the next turn by one notch is told as 7 lines

### Requirement: The home folder of a distribution gives no place text

On Windows a prompt that the hook of the default commands reports from inside a distribution of WSL gives an empty place text when the agent works in the home folder that the shell of the hook has there, such as `/home/person`. Another folder of the distribution gives its last part, as the spec `tabs` says.

#### Scenario: The agent works in the home folder of the distribution

- **GIVEN** a user with a default distribution, and a tab with the place text `shop` of a prompt, whose command runs in the distribution
- **WHEN** a shell in that tab runs the command of the hooks for the folder of the holder, with a session, the prompt `로그인을 고쳐 줘` and the value of its `HOME` as the `cwd` of the input
- **THEN** the asked text of the tab is `로그인을 고쳐 줘`, and its place text is empty

#### Scenario: The agent works below the home folder of the distribution

- **GIVEN** a user with a default distribution, and a tab whose command runs in the distribution
- **WHEN** a shell in that tab runs the command of the hooks for the folder of the holder, with a session, the prompt `로그인을 고쳐 줘` and the folder `work/fix-login` of its `HOME` as the `cwd` of the input
- **THEN** the place text of the tab is `fix-login`

### Requirement: The home folder of Windows gives no place text from inside a distribution

On Windows `hanji-holder report` takes one more `cwd` as the home folder of the user: that folder as a distribution names it, which is `/mnt/`, the letter of its drive in lower case, and the rest of its path with `/` for each `\`, such as `/mnt/c/Users/person`. A prompt that is reported from there gives an empty place text, with `--home` and without it. A folder below it gives its last part. In a distribution that mounts the drives elsewhere than under `/mnt/`, the home folder of Windows has another name, and gives its last part.

#### Scenario: The agent works in the home folder of Windows from inside the distribution

- **GIVEN** a user whose home folder of Windows is `C:\Users\person`, with a default distribution, and a tab with the place text `shop` of a prompt, whose command runs in the distribution
- **WHEN** a shell in that tab runs the command of the hooks for the folder of the holder, with a session, the prompt `로그인을 고쳐 줘` and `/mnt/c/Users/person` as the `cwd` of the input, and then with `/mnt/c/Users/person/work`
- **THEN** the place text of the tab is empty after the first report, and `work` after the second

#### Scenario: A report without the home folder of its shell

- **GIVEN** a user whose home folder of Windows is `C:\Users\person`, and a tab with the place text `shop` of a prompt
- **WHEN** a program in its agent terminal runs `hanji-holder report` without `--home`, with a session, the prompt `로그인을 고쳐 줘` and `/mnt/c/Users/person` as the `cwd` of the input
- **THEN** the place text of the tab is empty

### Requirement: The guide on Windows names the program for an agent in WSL

On Windows the `AGENTS.md` that hanji writes holds, besides what the spec `settings` says of it, one line in Korean with the path by which an agent that runs in WSL starts the program: `/mnt/`, the letter of the drive in lower case, and the rest of the path of the program with `/` for each `\`. The path is written as one word in the single quotes of a POSIX shell. For a program that is on no drive, such as one on a share, the guide has no such line. On macOS the guide is as it was.

#### Scenario: A program on a drive

- **WHEN** hanji writes the guide on Windows for the program `C:\Users\person\hanji\hanji-app.exe`
- **THEN** the guide names everything that the scenario "The guide is written" of the spec `settings` names, the commands `lines`, `names` and `check` with that path, and has the one line ``- WSL 안에서는 위의 명령에 있는 프로그램 경로 대신 `'/mnt/c/Users/person/hanji/hanji-app.exe'`를 써 주세요.``

#### Scenario: A folder with a space and a quote in its name

- **WHEN** hanji writes the guide on Windows for the program `D:\my tools\it's here\hanji-app.exe`
- **THEN** the line for WSL names `'/mnt/d/my tools/it'\''s here/hanji-app.exe'`

#### Scenario: A program on a share

- **WHEN** hanji writes the guide on Windows for the program `\\server\share\hanji\hanji-app.exe`
- **THEN** the guide names the three commands with that path, and has no line for WSL

#### Scenario: A guide from before the line for WSL is written anew

- **GIVEN** an `AGENTS.md` that hanji wrote on Windows before it named a path in WSL, and that nobody changed
- **WHEN** the person opens the file of the configuration, or an agent for the settings
- **THEN** `AGENTS.md` has the line for WSL with the path of the program that runs

#### Scenario: The guide on macOS

- **WHEN** hanji writes the guide on macOS
- **THEN** the guide has the text that it had before this requirement, without a line for WSL

### Requirement: The window of Windows starts maximised when the option asks for it

When the option `:start-maximised` of the spec `lisp` is on, the window of Windows is maximised, as Windows does it, from the first moment that it is seen. A window that was asked to start minimised is maximised once it is shown. When the person restores the window that started maximised, it has the size that a start with the option off gives on that display. The option is read when hanji starts, and changes nothing of a window that is open.

#### Scenario: The option is on

- **WHEN** `hanji.exe` is started with the option on
- **THEN** the first that is seen of the window is maximised on the display on which it opens, and the taskbar is still shown

#### Scenario: The person restores the window

- **WHEN** `hanji.exe` was started with the option on, on a display of 2560 by 1440 pixels at 100%, and the person presses the button of the title that restores the window
- **THEN** its picture is 1200 by 800 pixels

#### Scenario: The window is restored on a display with less room

- **WHEN** `hanji.exe` was started with the option on, on a display of 1920 by 1080 pixels at 150%, and the person presses the button of the title that restores the window
- **THEN** the whole window, with its frame, lies on the display beside the taskbar, in the size that it has there after a start with the option off

#### Scenario: hanji is asked to start minimised

- **WHEN** `hanji.exe` is started with the option on by a program that asks for a minimised window, and the person then opens the window from the taskbar
- **THEN** the window is minimised until then, and maximised after that

#### Scenario: The option changes while hanji runs

- **WHEN** a configuration that turns the option on comes into force while the window is open with a picture of 1200 by 800 points, and in another run one that turns it off while the window is maximised from the start
- **THEN** the window keeps its size and its place each time, and at the next start of `hanji.exe` it is maximised in the first case and opens as with the option off in the second

### Requirement: The four programs for Windows hold the icon of hanji

`hanji.exe`, `hanji-app.exe`, `hanji-holder.exe` and `hanji-enclave.exe` each hold one icon and no other: the icon of hanji, with a picture of 16, 20, 24, 30, 32, 36, 40, 48, 64 and 256 pixels. Windows gives that icon for the file of each program.

#### Scenario: The icon in the programs of a build

- **WHEN** hanji is built on Windows and the resources of each of the four programs are read
- **THEN** each holds one icon, whose ten pictures, with the sides 16, 20, 24, 30, 32, 36, 40, 48, 64 and 256, are byte for byte those of the resource file of the repository

#### Scenario: Windows is asked for the icon of a file

- **GIVEN** a display with the scale 100 percent
- **WHEN** Windows is asked for the small and for the large icon of each of the four files
- **THEN** it gives the light sheet with the dark prompt sign, with 16 and with 32 pixels, and not the icon that it gives for a program without one

### Requirement: The button on the taskbar shows the icon of hanji

While the window of `hanji.exe` is open, its button on the taskbar shows the icon of hanji, also after the disc with the count was on the button. Windows takes the icon from the file of the program: the window sets no icon and answers no question of Windows for one, and its title bar shows the picture that Windows gives a window without an icon.

#### Scenario: The button of an open window

- **GIVEN** a taskbar that shows the light sheet of the icon nowhere
- **WHEN** the window of hanji opens
- **THEN** the taskbar shows the light sheet with the dark prompt sign, and not the picture that Windows gives a program without an icon

#### Scenario: The button after the disc with the count

- **GIVEN** an open window of hanji whose button on the taskbar shows the disc with a count
- **WHEN** the count goes back to none and the disc leaves the button
- **THEN** the button shows the light sheet with the dark prompt sign

#### Scenario: The title bar of an open window

- **WHEN** the window of hanji is open and the screen is read at the left end of its title bar
- **THEN** no dot there has the color of the light sheet

#### Scenario: The window is asked for its icon

- **WHEN** Windows asks the open window for its small and for its large icon
- **THEN** the window gives none

### Requirement: One command makes the resource file of the icon from the picture of the icon of macOS

The repository holds the resource file of the icon, in the form that the linker of Windows takes, which a command of the repository makes from `bundle/icon.png`. The file begins with an empty entry of 32 bytes, without which that linker refuses it, and holds the picture in the ten sizes. A dot of a smaller picture is the mean of the dots of `bundle/icon.png` that it covers, each weighted by the part of it that is covered, and rounded to the nearest value. From the same picture the command makes the same bytes on macOS and on Windows.

#### Scenario: The file of the repository

- **WHEN** the command is run in the repository, on macOS and on Windows
- **THEN** each time it ends with the status 0, and the resource file is byte for byte the one that the repository holds

#### Scenario: The start of the file

- **WHEN** the resource file is made from the `bundle/icon.png` of the repository
- **THEN** it begins with the bytes `00 00 00 00 20 00 00 00 ff ff 00 00 ff ff 00 00` and 16 bytes `00`, and the entry of a picture follows them

#### Scenario: The picture in each size

- **WHEN** the resource file is made from a picture whose upper left quarter is red and whose other dots are green
- **THEN** it holds ten pictures, with the sides 16, 20, 24, 30, 32, 36, 40, 48, 64 and 256, and each is red in its upper left quarter and green everywhere else

#### Scenario: A dot over more than one color

- **WHEN** the resource file is made from a picture whose left 48 columns are black and whose other columns are white
- **THEN** in the picture of 16 pixels each dot of the first column has the value 64 of 255 in red, green and blue, and every other dot is white

#### Scenario: A column that two dots share

- **WHEN** the resource file is made from a black picture whose 26th column from the left is white, of which in the picture of 40 pixels the first column covers three fifths and the second two fifths
- **THEN** in the picture of 40 pixels each dot of the first column has the value 6 of 255 in red, green and blue, each dot of the second column the value 4, and every other dot is black

#### Scenario: A row that two dots share

- **WHEN** the resource file is made from a black picture whose 26th row from the top is white
- **THEN** in the picture of 40 pixels each dot of the first row has the value 6 of 255 in red, green and blue, each dot of the second row the value 4, and every other dot is black

#### Scenario: A value below a half and one above it

- **WHEN** the resource file is made from a black picture whose dot in the upper left corner is white
- **THEN** the first dot of the picture of 16 pixels, whose exact value is below a half, is black, the first dot of the picture of 256 pixels has the value 16 of 255 in red, green and blue, and every other dot of both is black

### Requirement: The command for the resource file of the icon refuses a picture that it cannot use

When `bundle/icon.png` is missing, is cut off, is not a square of 1,024 pixels, holds a dot that is not opaque, or does not hold 8 bits for each of red, green and blue of a dot, the command ends with an error that names the picture, and leaves the resource file as it was. It converts no picture.

#### Scenario: A picture that cannot be used

- **WHEN** the command runs without a `bundle/icon.png`, and in other cases with one that ends in the middle of its data, with one of 512 by 512 pixels, with one of 1,024 by 512, with one of 1,024 by 1,024 in which one dot is half transparent, with one of 16 bits for each color, and with one in shades of gray
- **THEN** each time it ends with another status than 0 and an error that names `bundle/icon.png`, and the resource file is as it was

### Requirement: A centred text stands in the middle of its place on Windows

`hanji.exe` draws a text with `:text-align :center`, and a field in the place of such a text, as the spec `window` says of them, at each scale of the display.

#### Scenario: Words that fit on Windows

- **WHEN** a picture holds the centred text `닫기` of 12 points in a place 48 points wide, on a display at 100% and on one at 150%
- **THEN** the middle of the drawn words is at most 1 point from the middle of the place each time

#### Scenario: Words that do not fit on Windows

- **WHEN** a picture holds the text `다시 시작하기` of 12 points in a place 48 points wide, once centred and once not
- **THEN** both are drawn alike: they begin at the left edge of the place, close with an ellipsis, and leave no letter outside the place

#### Scenario: The field of a name over a centred text on Windows

- **GIVEN** a part `:agent-list` of the person that shows the name of the tab `결제` in a centred text
- **WHEN** the person edits that name on Windows
- **THEN** `결제` begins at the left edge of the place of its text while the field is open
- **AND** the name stands in the middle again after Escape

### Requirement: The name of a relay is read on Windows as on macOS

On Windows the option `:relay` of the spec `lisp` is read and checked in a line and in a Scheme file as on macOS.

#### Scenario: One file for both systems

- **WHEN** `%APPDATA%\hanji` holds a file of lines with `set relay relay.example.org` and `set font-size 15`, in another case an `init.scm` with `(set-options! :relay "relay.example.org" :font-size 15)`, and the app is opened
- **THEN** the configuration works, no line is left out, and the terminals are drawn at 15 points

#### Scenario: A name that cannot be a relay on Windows

- **WHEN** `%APPDATA%\hanji` holds a file of lines with `set relay https://relay.example.org` and `set font-size 15`, and the app is opened
- **THEN** the first line is left out with the fault that it has on macOS, and the terminals are drawn at 15 points

#### Scenario: A name that cannot be a relay in a Scheme file on Windows

- **WHEN** `%APPDATA%\hanji` holds an `init.scm` with `(set-options! :relay "https://relay.example.org")`, and the app is opened
- **THEN** loading ends with the error at that string that it has on macOS

### Requirement: A key of the quick terminal has the keys of its form on Windows

On Windows a key that the configuration writes with `global:` is pressed with the keys with which the same key is pressed in the window: `cmd` stands for Control and Shift, `cmd` with `shift` for Control, Shift and Alt, `ctrl` for Control alone and `opt` for Alt. A key that has no keys in the window, such as one of `cmd` with `opt` or with `ctrl`, has none in other programs either, and the notice of the spec `quick-terminal` is shown for it.

#### Scenario: Each form

- **GIVEN** files of lines that bind, one in each file, `global:cmd+k`, `global:cmd+shift+k`, `global:ctrl+k`, `global:ctrl+opt+k`, `global:opt+k` and `global:f5` to `toggle-quick-terminal`, and another program in front
- **WHEN** the person presses K with Control and Shift, K with Control, Shift and Alt, K with Control, K with Control and Alt, K with Alt, and F5, each with its file
- **THEN** the quick terminal is shown each time, and the other program gets no key K and no F5

#### Scenario: A form without keys

- **WHEN** hanji runs with a file of lines that binds `global:cmd+ctrl+k` to `toggle-quick-terminal`, or with one that binds `global:cmd+opt+k` to it, and the person presses K with Control, with Alt, with Control and Shift, and with Control, Shift and Alt in another program
- **THEN** that program gets each of them, and the main window shows the notice for a key that the quick terminal cannot have

### Requirement: F12 is no key of the quick terminal on Windows

Windows keeps F12 for a debugger. hanji does not ask Windows for it, with or without modifiers, and the notice of the spec `quick-terminal` is shown for each such key.

#### Scenario: F12

- **WHEN** hanji runs with a file of lines that binds `global:f12` to `toggle-quick-terminal`, and the person presses F12 in another program
- **THEN** that program gets F12, and the main window shows the notice for a key that the quick terminal cannot have

#### Scenario: F12 with modifiers

- **WHEN** hanji runs with a file of lines that binds `global:ctrl+opt+f12` to `toggle-quick-terminal`, and the person presses F12 with Control and Alt in another program
- **THEN** that program gets F12, and the main window shows the notice for a key that the quick terminal cannot have

### Requirement: The quick terminal is shown without the keyboard when Windows refuses it

When Windows does not let hanji come to the front at a press of a key of the quick terminal, the keyboard stays where it was. A quick terminal that was hidden is then shown, and one that was shown without the keyboard is hidden. A press while it is shown without the keyboard asks Windows again.

#### Scenario: The program in front holds the front

- **GIVEN** a file of lines that binds `global:cmd+enter` to `toggle-quick-terminal`, and another program in front that holds the front with `LockSetForegroundWindow`
- **WHEN** the person presses Enter with Control and Shift, and then types `a`
- **THEN** the quick terminal is shown above that program, which gets the `a`

#### Scenario: The next press

- **GIVEN** the quick terminal of the scenario before, and a program in front that no longer holds the front
- **WHEN** the person presses Enter with Control and Shift, and then types `a`
- **THEN** the quick terminal is still shown, and the quick shell gets the `a`

#### Scenario: Windows refuses the next press too

- **GIVEN** the quick terminal of the scenario "The program in front holds the front", and the same program, which still holds the front
- **WHEN** the person presses Enter with Control and Shift, and then types `a`
- **THEN** the quick terminal is hidden, and that program gets the `a`

### Requirement: The notice of a holder of the version before names signing out on Windows

On Windows an app ends no holder, and a holder hands its terminals to no newer one. Where the holder that runs is of a version that does not know the quick shell, the quick terminal shows `이전 버전의 터미널이 아직 돌고 있어요. Windows에서 로그아웃했다가 다시 로그인하면 쓸 수 있어요. 열려 있는 탭은 그때 끝나요`, in place of the text that the spec `quick-terminal` has for macOS.

#### Scenario: A holder of the version before runs on Windows

- **GIVEN** a holder that speaks the version 4 of the protocol and no later one runs for the folder
- **WHEN** hanji is started for that folder on Windows and the key of the quick terminal is pressed
- **THEN** the quick terminal shows `이전 버전의 터미널이 아직 돌고 있어요. Windows에서 로그아웃했다가 다시 로그인하면 쓸 수 있어요. 열려 있는 탭은 그때 끝나요`, and the tabs of the main window are as before

### Requirement: The terminal of a program that Windows lacks has the default distribution

On Windows the terminal of a command that the holder starts in the default distribution of WSL, because Windows lacks its program, has the name of that distribution as its distribution.

#### Scenario: Two distributions

- **GIVEN** a user with two distributions, of which the second is the default one
- **WHEN** the command of a tab is `cat`, which the second distribution holds and no folder of the `PATH`
- **THEN** a viewer is told the name of the second as the distribution of the terminal

#### Scenario: The default distribution changes

- **GIVEN** a user with two distributions, and a tab whose command Windows lacks and which runs in the default one
- **WHEN** the other one becomes the default distribution, and the program of the tab ends and is started again
- **THEN** the distribution of the terminal is the first one until the program ends, and the other one after the new start

### Requirement: The terminal of wsl.exe has the distribution that its words name

On Windows the terminal of a command whose program is a `wsl.exe` has a distribution, whether the command names the program with a folder and an ending or without them, and in whatever letter case. Its name is the word after `-d` or `--distribution`, and without either the name of the default distribution of the user. hanji reads the words of `wsl.exe` up to its command for the distribution, which begins after `--`, `-e` or `--exec`, or at the first word that is neither `~`, an option nor the value of one. The terminal has none when no distribution is named and the user has no default one, and when those words choose the distribution by another thing than its name: by an identifier as the first word, in curly brackets or without them, by `--distribution-id` or by `--system`.

#### Scenario: A named distribution

- **GIVEN** a user whose default distribution is `play`
- **WHEN** the command of a tab is `wsl` with `-d` and `dev`, `wsl.exe` with `--distribution` and `dev`, `C:\Windows\System32\WSL.EXE` with `-d` and `dev`, and `wsl` with `~`, `-u`, `person`, `--cd`, `/tmp`, `-d` and `dev`, each in turn
- **THEN** each time the distribution of the terminal is `dev`

#### Scenario: No distribution is named

- **GIVEN** a user whose default distribution is `play`
- **WHEN** the command of a tab is `wsl.exe` without another word
- **THEN** the distribution of the terminal is `play`

#### Scenario: A word of the command for the distribution

- **GIVEN** a user whose default distribution is `play`
- **WHEN** the command of a tab is `wsl` with `--`, `tool`, `-d` and `dev`, with `-e` or `--exec` in place of the `--`, with `tool`, `-d` and `dev` alone, and with `--`, `tool` and `--system`, each in turn
- **THEN** each time the distribution of the terminal is `play`

#### Scenario: A user without a default distribution

- **GIVEN** a user without a default distribution
- **WHEN** the command of a tab is `wsl.exe` without another word
- **THEN** the terminal has no distribution

#### Scenario: A distribution that is chosen by another thing than its name

- **GIVEN** a user whose default distribution is `play`
- **WHEN** the command of a tab is `wsl` with `{0c1f8a52-6f0e-4a39-9a55-3d1f3f0f7a11}` and `tool`, with that identifier without its curly brackets and `tool`, with `--distribution-id` and that identifier, with `--system`, and with `-d`, `dev` and `--system`, each in turn
- **THEN** each time the terminal has no distribution

### Requirement: The terminal of a program of Windows has no distribution

On Windows a terminal whose program is another one of Windows than `wsl.exe` has no distribution, also while a program that it started runs in one. The shell of a drawer is such a program, whatever the agent terminal of its tab runs.

#### Scenario: A program that Windows holds

- **GIVEN** a user with a default distribution
- **WHEN** the command of a tab is `cmd.exe`, and in another case a `.cmd` file that starts `wsl.exe`
- **THEN** the terminal has no distribution

#### Scenario: The person enters a distribution from a shell of Windows

- **GIVEN** a user with a default distribution, and a tab that runs `cmd.exe`
- **WHEN** the person types `wsl` and Enter, and a command of the distribution prints a line
- **THEN** the terminal has no distribution

#### Scenario: The drawer of a tab in a distribution

- **GIVEN** a tab whose agent terminal has the distribution `dev`
- **WHEN** the person opens its drawer
- **THEN** the terminal of the drawer has no distribution

### Requirement: A file is pasted into a terminal with a distribution as a path of that distribution

Into a terminal with a distribution the app pastes a file as the path by which a program of that distribution opens it. A path on a drive is `/mnt/`, the letter of the drive in lower case and the rest of the path with `/` for each `\`. A path of the share of that distribution, `\\wsl.localhost\` or `\\wsl$\` with its name, is the path inside it, and the letter case of the share and of the name makes no difference. Each path stands in the single quotes of a POSIX shell, and files stand one after another with a space between them.

#### Scenario: Files on drives

- **GIVEN** a tab whose terminal has the distribution `dev`
- **WHEN** the clipboard holds the files `C:\work\a file.txt`, `D:\it's\한글.txt` and `C:\work\b.txt`, as the Explorer copies them, and the person pastes
- **THEN** the program of the tab gets `'/mnt/c/work/a file.txt' '/mnt/d/it'\''s/한글.txt' '/mnt/c/work/b.txt'`

#### Scenario: Files of the distribution

- **GIVEN** a tab whose terminal has the distribution `dev`
- **WHEN** the clipboard holds the files `\\wsl.localhost\dev\home\person\a.png`, `\\wsl$\dev\etc\hosts`, `\\WSL.LOCALHOST\Dev\home\person\B.png` and `\\WSL$\DEV\etc\fstab`, and the person pastes
- **THEN** the program of the tab gets `'/home/person/a.png' '/etc/hosts' '/home/person/B.png' '/etc/fstab'`

#### Scenario: The folder that holds the whole distribution

- **GIVEN** a tab whose terminal has the distribution `dev`
- **WHEN** the clipboard holds the folder `\\wsl.localhost\dev\`, and the person pastes
- **THEN** the program of the tab gets `'/'`

#### Scenario: A program of the distribution opens the files

- **GIVEN** a user with a default distribution, a file on the drive `C:` with a space in its name, and a file of the distribution
- **WHEN** a shell in a tab that runs in the distribution gets `cat` and the two paths as they are pasted into its terminal
- **THEN** the screen holds the text of both files

### Requirement: A file that a distribution does not reach is pasted as Windows writes its path

Into a terminal with a distribution the app pastes a file that is neither on a drive nor in the share of that distribution as Windows writes its path, in the single quotes of a POSIX shell. hanji tells the person nothing of it.

#### Scenario: Files of other shares

- **GIVEN** a tab whose terminal has the distribution `dev`
- **WHEN** the clipboard holds the files `\\server\share\it's.txt`, `\\wsl.localhost\play\etc\hosts` and `C:\work\b.txt`, and the person pastes
- **THEN** the program of the tab gets `'\\server\share\it'\''s.txt' '\\wsl.localhost\play\etc\hosts' '/mnt/c/work/b.txt'`, and the window shows no notice

### Requirement: A text is pasted into a terminal with a distribution as it is

A text of the clipboard reaches the program of a terminal with a distribution as the spec `window` says of a paste, also when it reads as a path of Windows.

#### Scenario: A text that reads as a path

- **GIVEN** a tab whose terminal has the distribution `dev`
- **WHEN** the clipboard holds the text `C:\work\a.png` and no file, and the person pastes
- **THEN** the program of the tab gets `C:\work\a.png`

#### Scenario: Two lines that read as paths

- **GIVEN** a tab whose terminal has the distribution `dev`, and whose program asked for the marks of a paste
- **WHEN** the clipboard holds a text of the two lines `C:\work\a.png` and `C:\work\b.png` and no file, and the person pastes
- **THEN** the program of the tab gets the two lines with their letters unchanged between the marks

### Requirement: The holder on Windows does its part for other devices

A holder on Windows that is given the program of the keys of the computer and the name of a relay does what the spec `remote` says of the holder: of whom it trusts, of the acts on trust that it takes, of its connection to the relay, of the channels, and of the log of access. What that spec says of a new version that takes the devices along does not hold on Windows, where a holder hands nothing to a newer one. Where that spec has the holder ask a Secure Enclave, the holder on Windows asks the program that it was given, and serves every viewer while it waits for the answer. An answer that needs no person counts as failed after 10 seconds.

#### Scenario: Another device works in a terminal

- **GIVEN** a holder on Windows with keys and a relay, whose computer is open to other devices, and a device that its person approved
- **WHEN** that device opens a channel, opens a tab, and types a line in it
- **THEN** the program of the tab runs on the computer with Windows, and the device and the window of the computer both show what it answered

#### Scenario: The person changes whom the computer trusts

- **GIVEN** the same holder
- **WHEN** the person founds a group, approves a device, and takes a device off the list, each with an act that the program of the keys signed
- **THEN** the holder takes each act once, tells the app what holds then, and writes a line for each into the log of access
- **AND** it refuses the same act with the signature of another key

#### Scenario: A device that nobody approved

- **GIVEN** the same holder
- **WHEN** a device that its person did not approve asks for a channel
- **THEN** no channel opens, and the log of access holds a line about it with the identity of the device and the reason

#### Scenario: The device is removed

- **GIVEN** an open channel of an approved device
- **WHEN** the person removes that device
- **THEN** its channel ends within 1 second, and it opens no other one

#### Scenario: The connection to the relay is cut

- **GIVEN** a device that shows a terminal over a channel
- **WHEN** the connection between the holder and the relay is cut, the program of the terminal prints 10,000 lines, and the device comes back
- **THEN** the program ran on, and the device shows the screen that the window of the computer shows, with the same lines above it

#### Scenario: The network of the computer changes

- **GIVEN** a holder that made its last attempt to reach the relay more than 10 seconds ago and waits for the next one
- **WHEN** Windows tells that the network of the computer changed
- **THEN** the attempt starts at once

#### Scenario: A device on a slow line

- **GIVEN** a device that acknowledges 10 KiB a second and shows a terminal that prints 50 MiB
- **WHEN** the window of the computer shows the same terminal
- **THEN** the terminal and the window go on at their speed, and the device shows the present screen within 30 seconds after the output ended

#### Scenario: The program of the keys does not answer

- **WHEN** the holder asks the program of the keys for a signature that needs no person, and the program goes on without an answer
- **THEN** the terminals and the viewers go on meanwhile, and after 10 seconds the holder ends the program and counts the request as failed

#### Scenario: A second holder is started beside an open channel

- **GIVEN** a device that shows a terminal over a channel
- **WHEN** another holder is started for the same folder
- **THEN** it ends with 1 and says that a holder runs, and the device goes on typing into the terminal over the same channel

### Requirement: Acts on trust come over a pipe of their own on Windows

Each holder on Windows listens on a second named pipe for the acts on trust, and takes them from there alone. The name of that pipe is made anew at each start and written to the file `trust.pipe` of the folder of the holder. The pipe lets in whom the pipe of the viewers lets in, and nobody else.

#### Scenario: Who may connect to the pipe for acts

- **WHEN** the rights of the second pipe of a running holder are read, and a client opens it by the name of the computer, as `\\<computer>\pipe\<name>`
- **THEN** the rights name the user of the holder and the system with every right, and name nobody else, and the client is refused

#### Scenario: An act over the pipe for acts

- **GIVEN** a holder with keys
- **WHEN** a program of the user opens the pipe that `trust.pipe` names, and sends a signed act
- **THEN** the holder takes the act and answers over that pipe

#### Scenario: An act over the pipe of the viewers

- **WHEN** a viewer sends the bytes of an act on trust over the pipe of the viewers, or a viewer from another device sends them over its channel
- **THEN** it gets `closing` with `message-malformed`, and what the holder trusts is as it was

#### Scenario: The name of the pipe for acts

- **WHEN** a holder is started for a folder, ended, and started again
- **THEN** `trust.pipe` holds another name than before, and neither name is that of the pipe of the viewers

### Requirement: The holder asks Windows to stay awake while another device is attached

While at least one viewer from another device is attached, and at no other time but the one that the next requirement names, the holder asks Windows not to go to sleep for want of use, on the battery of the computer too. The screen may go off. When the last such viewer is gone, or the holder ends in whatever way, it asks no longer. When Windows refuses the request, the holder logs `not-kept-awake` once, serves the viewer all the same, and asks again. A computer with Modern Standby that runs on its battery may sleep all the same: Windows ends such a request 5 minutes after the time at which the computer would have gone to sleep.

#### Scenario: Devices on a computer on its battery

- **GIVEN** a computer with Windows on its battery
- **WHEN** two viewers from other devices attach, and leave one after the other
- **THEN** the holder asks Windows to stay awake until the second one left, and asks it no longer within 1 second after that

#### Scenario: Only this computer is attached

- **GIVEN** 다른 기기에서 열기 is off
- **WHEN** the window of the computer is attached, and `powercfg /requests` is read
- **THEN** it does not name the holder

#### Scenario: The screen of the computer

- **WHEN** a viewer from another device is attached, and `powercfg /requests` is read
- **THEN** it names the holder among what keeps the system awake, and not among what keeps the display on

#### Scenario: Windows refuses

- **WHEN** Windows refuses the request twice and then takes it
- **THEN** the log of the holder holds `not-kept-awake` once, and the computer is kept awake from then on

### Requirement: The holder asks Windows on a power adapter to stay awake while the computer is open to other devices

While 다른 기기에서 열기 is on and the computer runs on its power adapter, the holder asks Windows not to go to sleep for want of use, whether or not a device is attached. The screen may go off. A computer without a battery counts as one on its adapter. On the battery Windows sleeps as it is set when no device is attached. The holder follows a change from the one to the other within 10 seconds. When 다른 기기에서 열기 is turned off, or the holder ends in whatever way, it asks no longer. A refusal of Windows is treated as while a device is attached.

#### Scenario: The person opens the computer and closes it again

- **GIVEN** a computer with Windows on its power adapter
- **WHEN** the person turns 다른 기기에서 열기 on, a device attaches, and the person turns it off
- **THEN** `powercfg /requests` names the holder among what keeps the system awake, before the device attached too, and not among what keeps the display on
- **AND** it names the holder no longer 1 second after it was turned off

#### Scenario: The power adapter is pulled out

- **GIVEN** the same computer with 다른 기기에서 열기 on
- **WHEN** it runs on its battery for 10 seconds
- **THEN** the holder asks Windows to stay awake no longer, and asks it again within 10 seconds after the adapter is back

#### Scenario: The holder is killed

- **GIVEN** the same computer with 다른 기기에서 열기 on
- **WHEN** the process of the holder is ended from outside
- **THEN** `powercfg /requests` names it no longer

### Requirement: A computer with Windows opens other devices and is opened by them

`hanji-app.exe` and `hanji-holder.exe` do what the spec `remote` says of the app and of the holder, with `hanji-enclave.exe` of their own folder as the program of the keys and with the relay that the configuration names.

#### Scenario: Two computers of a person

- **GIVEN** two sets of the programs of hanji, each with a folder, with a `hanji-enclave.exe` beside its programs and with keys of its own, and a relay at a free port that the `hanjirc` of both names
- **WHEN** the person makes a personal group at the first, turns 다른 기기에서 열기 on there and shows a code, enters the code at the second, and confirms at both
- **THEN** the second lists the first, and choosing it shows the terminal of the first
- **AND** a line that is typed at the second runs in that terminal, and both windows show what it printed

### Requirement: Beside a holder without keys the app on Windows says to sign out

The holder of a hanji for Windows before the version 0.6.0 holds no keys and knows no relay, and an update leaves it running. Beside such a holder each press that makes a group, turns 다른 기기에서 열기 on, adds a device or enters a code says `터미널이 앱보다 이전 버전이라서 다른 컴퓨터와 연결할 수 없어요. Windows에서 로그아웃했다가 다시 로그인해 주세요. 열려 있는 탭은 그때 끝나요`, and does nothing else.

#### Scenario: The first presses after an update

- **GIVEN** a holder that speaks the version 5 of the protocol
- **WHEN** the person presses 내 기기 만들기, 켜기, 기기 추가 and 코드 입력, each in turn
- **THEN** each says that text, and nothing is asked of the holder

### Requirement: The app on Windows names the file of Windows for a relay

Where a text of the app names the file for the line of a relay, it names `%APPDATA%\hanji\hanjirc` on Windows.

#### Scenario: No relay is named

- **WHEN** no configuration names a relay, and the person presses 코드 입력
- **THEN** the notice is the one of macOS with `%APPDATA%\hanji\hanjirc` in the place of `~/.config/hanji/hanjirc`
- **AND** the settings of a computer that is open to other devices show the same text

### Requirement: The device key on Windows is held by the TPM

The TPM of the computer, its chip for keys, makes the device key, and nothing but that chip can use the private part. What the files of hanji hold of the key works on that computer alone. The key signs without a question. A device key that was replaced stays in the TPM until Windows is asked to take it away, and hanji does not ask.

#### Scenario: Where a device key lies

- **WHEN** a computer with a TPM makes a device key
- **THEN** the TPM holds the private part, and the files of hanji hold what the TPM finds the key by, and not the key

#### Scenario: The computer is set up anew

- **WHEN** the person has the keys of a computer made anew
- **THEN** hanji signs with the new device key, and asks Windows to take none away

#### Scenario: A device key signs

- **WHEN** the device key of a computer signs a message
- **THEN** the signature verifies with its public key, and nobody was asked

#### Scenario: A key that the computer does not know

- **WHEN** `hanji-enclave.exe` is given, in the place of a key that it made, nothing, bytes that begin otherwise, and the name of a key that this TPM does not hold, each in turn
- **THEN** it answers that the key was not restored, and signs nothing

### Requirement: The approval key on Windows comes from Windows Hello each time

No file and no store holds the private part of the approval key on Windows. `hanji-enclave.exe` has Windows Hello sign 32 random bytes, which were drawn when the key was made and which the files of hanji hold. It makes the approval key from that signature, signs one statement with it, and ends. Windows Hello gives that signature only after the person confirmed with a PIN, a face or a finger, and it gives the same one for the same bytes on that computer alone. While the statement is signed, the private part is in the memory of `hanji-enclave.exe`, so it does not stay in a chip as on macOS. Another program of the same person that has Windows Hello sign the 32 bytes, with a person who confirms it, can make the approval key too.

#### Scenario: What the files hold

- **WHEN** two approval keys are made one after the other
- **THEN** the files of hanji hold 32 bytes and a public key for each, others for the second than for the first, and neither a private part nor a signature of Windows Hello

#### Scenario: Two statements

- **WHEN** the person signs two statements one after the other
- **THEN** the person is asked for each, both signatures verify with the public key that was given when the key was made, and each `hanji-enclave.exe` that signed has ended

#### Scenario: The person does not confirm

- **WHEN** the person closes the question while a statement is signed
- **THEN** the statement is not signed

#### Scenario: Windows Hello gives another signature

- **WHEN** Windows Hello signs the 32 bytes with another key than the one that it had when the approval key was made, or holds no key of hanji any more, each in turn
- **THEN** nothing is signed, and the program ends with the exit status of a key that is not restored

### Requirement: Making an approval key on Windows asks the person

On Windows the setting up of remote access asks the person, because the approval key is made from a signature of Windows Hello. The app and the holder wait for the answer as long as the person takes. The person is asked twice when Windows Hello holds no key for hanji yet: for that key, and for its first signature.

#### Scenario: The person closes the question

- **WHEN** a person presses 내 기기 만들기 on a computer without keys, and closes the question of Windows Hello
- **THEN** no approval key is made, and the terminals of the computer work as before
- **AND** the app says `이 컴퓨터의 연결 설정을 만들지 못했어요. 다시 시도해 주세요`, and not that the computer has no Windows Hello

#### Scenario: The person takes longer than ten seconds

- **WHEN** the person confirms 12 seconds after Windows asked
- **THEN** the approval key is made, and the app has said nothing of an act that it could not learn of

#### Scenario: The count of the questions

- **WHEN** an approval key is made while Windows Hello holds no key of hanji, and then another one
- **THEN** the person is asked twice for the first and once for the second

### Requirement: A computer without Windows Hello or a TPM has no remote access

hanji sets up remote access on Windows only where a PIN of Windows Hello is set up and a TPM makes the device key. Where one of the two is missing, the result is `no secure enclave`, and no key takes its place that can be copied.

#### Scenario: Windows Hello is not set up

- **WHEN** a person presses 내 기기 만들기 on a computer without Windows Hello, and on one with Windows Hello and without a TPM, each in turn
- **THEN** the result is `no secure enclave`, and the app says `이 컴퓨터에서 Windows Hello나 보안 칩(TPM)을 쓸 수 없어서 다른 기기와 연결할 수 없어요. Windows 설정의 로그인 옵션에서 PIN을 만든 뒤 다시 시도해 주세요`
- **AND** no key is made, and the terminals of the computer work as before

### Requirement: The window of hanji names what Windows Hello asks for

The question of Windows Hello names neither an act nor a device. So `hanji-app.exe` shows a notice from the moment when it asks until it has the answer: `Windows의 확인 창에 답해 주세요. ` and after it the words that the question of macOS holds, which name the act and the device. While the keys of the computer are made, the words are `이 컴퓨터의 연결 설정 만들기`.

#### Scenario: The person turns 다른 기기에서 열기 on

- **WHEN** the person presses 켜기, and Windows asks
- **THEN** the window shows `Windows의 확인 창에 답해 주세요. 다른 기기에서 열기 켜기: ` with the name and the digits of this computer after it
- **AND** the notice is gone after the answer

#### Scenario: The person makes the first group

- **WHEN** the person presses 내 기기 만들기 on a computer without keys, and confirms each question
- **THEN** the window shows `Windows의 확인 창에 답해 주세요. 이 컴퓨터의 연결 설정 만들기`, and then `Windows의 확인 창에 답해 주세요. 내 기기 만들기: ` with the name and the digits of this computer after it

### Requirement: A question of Windows Hello comes in front of the window

Windows can open the question of Windows Hello behind the window that has the keyboard. While the app asks, `hanji.exe` gives each such question the front once, and only while a window of hanji is in front. At no other time does it touch a question. Windows does not tell which program a question is for, so one that another program asks while the app asks gets the front too.

#### Scenario: A question opens behind the window

- **WHEN** the app asks, and a question of Windows Hello is on the screen behind the window of hanji
- **THEN** the question gets the front

#### Scenario: The person goes back to hanji

- **GIVEN** a question that `hanji.exe` gave the front
- **WHEN** the person puts the window of hanji in front again
- **THEN** it stays there

#### Scenario: The person works in another program

- **WHEN** the app asks while the window of another program is in front, and the person then puts the window of hanji in front
- **THEN** the question is left where it is as long as the other window is in front, and gets the front after that

#### Scenario: Two questions one after the other

- **WHEN** a second question is on the screen after the first was answered, while the app still asks
- **THEN** the second one gets the front too

#### Scenario: A question of another program

- **WHEN** a question of Windows Hello is on the screen while the app does not ask, before its question and after the answer, each in turn
- **THEN** `hanji.exe` leaves it where it is

### Requirement: A computer that is open to other devices starts its holder at the sign-in

When 다른 기기에서 열기 is turned on, and when it starts with 다른 기기에서 열기 on, the holder of the folder `%LOCALAPPDATA%\hanji` writes the value `hanji` under `Software\Microsoft\Windows\CurrentVersion\Run` in the registry of the user, with the command of the start `"<the folder of the programs>\hanji.exe" "--start-the-holder"`. So Windows starts the holder at each sign-in of its person. When 다른 기기에서 열기 is turned off, by the person or because the computer joined a personal group or got new keys, the holder takes the value away, but not a value that holds another command. A holder of another folder leaves the value as it is. When Windows refuses a change, the holder logs `start-at-the-sign-in-not-changed` and goes on.

A person can turn that start off in the settings of Windows. hanji leaves that as it is and does not show it, and the computer is then reached after a restart only once its person opened hanji.

#### Scenario: The person turned the start off in the settings of Windows

- **WHEN** 다른 기기에서 열기 is turned on after the person turned the start `hanji` off there
- **THEN** the holder writes the value alone, and Windows does not start it at the next sign-in

#### Scenario: The value is gone or names another folder

- **GIVEN** a computer that is open to other devices, whose value was deleted, or holds the command of a hanji in another folder
- **WHEN** the holder starts
- **THEN** the value holds the command of the hanji of that holder

#### Scenario: Windows refuses the change

- **WHEN** 다른 기기에서 열기 is turned on, and Windows refuses to write the value
- **THEN** 다른 기기에서 열기 is on, and the log holds `start-at-the-sign-in-not-changed`

#### Scenario: The person opens the computer and closes it again

- **GIVEN** a computer without that value
- **WHEN** the person turns 다른 기기에서 열기 on, and later off
- **THEN** the value is there with that command after the first, and is not there after the second

#### Scenario: The computer is closed without a press

- **WHEN** a computer that is open to other devices joins a personal group, or gets new keys, each in turn
- **THEN** 다른 기기에서 열기 is off, and the value is not there

#### Scenario: Windows starts the holder

- **WHEN** the command of the value runs, and runs once more
- **THEN** one holder runs, no window opened, and a window that is opened later shows the tabs of that holder

#### Scenario: A value of another program

- **WHEN** 다른 기기에서 열기 is turned off while the value holds another command
- **THEN** the value is as it was

#### Scenario: A holder of a named folder

- **WHEN** 다른 기기에서 열기 is turned on, and later off, at a holder that was started for another folder
- **THEN** the value is as it was

### Requirement: The window program of Windows shows the shape that the app gives

`hanji.exe` shows over the picture of the main window and over that of the quick terminal the shape that the `hanji-app.exe` of that window gave last, and changes it also when the pointer stands still. When an app ends, its window goes back to the arrow, with which the next app of that window begins. The arrow, the hand and the text shape are those of Windows. Over the title and over the edges of the window, the shape is what Windows gives there.

#### Scenario: Each shape

- **WHEN** the app of a test gives the hand, the text shape and the arrow, one after the other, while the pointer stands still over the picture of an active window
- **THEN** Windows answers with its hand, its text shape and its arrow when it is asked which shape is shown

#### Scenario: Before the first shape

- **WHEN** a window is open and the app gave no shape yet
- **THEN** the shape over the picture is the arrow

#### Scenario: The quick terminal gets another app

- **GIVEN** the app of the quick terminal, which gave the hand and then ended
- **WHEN** the user opens the quick terminal again, and its new app gave no shape yet, and in another case the file of the app is missing by then
- **THEN** the shape is the arrow, over the picture and over the text on the missing file

#### Scenario: The title and the edges

- **WHEN** the app gave the hand, and the pointer moves to the title and to an edge of the window that sizes it
- **THEN** the shape is the arrow over the title, and over the edge the one that Windows has for it

#### Scenario: Two windows

- **WHEN** the app of the main window gave the hand, and that of the quick terminal the text shape, and the pointer moves from one picture to the other
- **THEN** each window shows the shape that its own app gave

#### Scenario: The window has another size

- **WHEN** the app gave the hand, the window is made larger, and the pointer moves to a place that the picture did not reach before
- **THEN** the shape is the hand there

### Requirement: The shape of the mouse takes nothing from the window of Windows

What `hanji.exe` tells its app of the mouse, of the keys and of the window is the same whichever shape is shown, and a change of the shape alone tells the app nothing.

#### Scenario: The mouse under each shape

- **WHEN** the person moves the pointer, presses and releases each of the three buttons, drags out of the window and turns the wheel, once under each shape
- **THEN** the app is told the same phases, buttons, counts and places each time

#### Scenario: The pointer leaves the window

- **WHEN** the pointer moves out of the window, once under each shape
- **THEN** the app is told once each time that the pointer left

#### Scenario: The shape changes under a pointer that stands still

- **WHEN** the app gives another shape and the pointer does not move
- **THEN** the app is told nothing: no move, no press and not that the pointer left, and the window stays active

#### Scenario: A press that activates

- **GIVEN** a window of another program that is active
- **WHEN** the person presses on the picture of hanji, once under each shape
- **THEN** the window is active each time, and the press is told as a press that activates

#### Scenario: The keys after a press

- **WHEN** the person presses on the picture under each shape and types a letter after each press
- **THEN** the app is told of each letter

### Requirement: The shape of the mouse leaves the picture on Windows as it is

What gives the window of Windows its shape is not seen: the picture on the screen is the same whichever shape is shown.

#### Scenario: The picture under each shape

- **WHEN** the window shows a picture, and the app gives each shape
- **THEN** each pixel of the picture on the screen is the same under the three shapes

### Requirement: Control edits a text field on Windows

While a text field of hanji has the keyboard on Windows, a key of the table does what stands beside it, and no program gets a byte of it. Another key with Control does in the field what it did without this requirement, and so does each of these keys where no text field has the keyboard: in a terminal its program gets it. On macOS no key of the table does what stands beside it here. What a field is, what a word is, and what a move does to a selection gives the requirement `Every text field of hanji takes the same keys` of the spec `window`.

| Pressed on Windows | Act in the field |
| --- | --- |
| Control with A, C, X, V or Z | that of `cmd` with the letter |
| Control with Y, Control and Shift with Z | that of `cmd+shift+z` |
| Control with Insert, Shift with Insert | that of `cmd+c`, and that of `cmd+v` |
| Control with the left arrow | moves the cursor back to the start of a word |
| Control with the right arrow | moves the cursor on to the start of the next word, and behind the last word to the end of the text |
| Control with Backspace, Control with Delete | deletes the selected part, and where no part is selected, what Control with the left or with the right arrow would pass |
| Control with Home, Control with End | moves the cursor to that side of the text |
| Control and Shift with an arrow to a side, Home or End | moves the cursor as Control with that key, and selects what it passes |

Control and Shift with A, C, X or V are `cmd` with that letter, and with Backspace or Delete `cmd` with that key. Delete with Shift does what Delete does, and the clipboard stays as it is. A syllable that is being composed is finished before one of these keys acts.

#### Scenario: The whole text is selected and written over

- **GIVEN** a find bar with `error` in its field
- **WHEN** the person presses A with Control and types `warn`
- **THEN** the field holds `warn`

#### Scenario: A text is carried from one field to another

- **WHEN** the person types `서랍` into the command palette, presses A and then X with Control, closes the palette, opens the field for the name of the shown tab, and presses V with Control
- **THEN** the field of the palette is empty after the second key, and the name that is being edited is `서랍`

#### Scenario: A part of the text is copied

- **GIVEN** a field that holds `fix the login` with the cursor at its end
- **WHEN** the person presses the left arrow with Control and Shift, and C with Control
- **THEN** the clipboard holds `login`, and the field holds `fix the login`

#### Scenario: Words and sides

- **GIVEN** a field that holds `fix the login` with the cursor at its end
- **WHEN** the person presses with Control the left arrow, Backspace, Home and Delete, one after the other
- **THEN** the field holds `fix login` after the second and `login` after the last

#### Scenario: On to the next word

- **GIVEN** a field that holds `fix the login` with the cursor at its start
- **WHEN** the person presses the right arrow with Control, then twice with Control and Shift, and types `a`
- **THEN** the cursor stands before `the` after the first, `the login` is selected after the third, and the field then holds `fix a`

#### Scenario: The sides with Shift

- **GIVEN** a field that holds `fix the login` with the cursor at its end
- **WHEN** the person presses Home with Control and Shift, and types `a`
- **THEN** the field holds `a`

#### Scenario: The configuration binds the key

- **WHEN** `init.scm` binds `ctrl+a` to `new-tab`, and the person presses A with Control while the command palette is open, and again after it is closed
- **THEN** the text of the palette is selected and no tab opens at the first, and a tab opens at the second

#### Scenario: The key is held

- **GIVEN** a field that holds `fix the login` with the cursor at its end
- **WHEN** the person holds the left arrow with Control until Windows has repeated it twice
- **THEN** the cursor stands before `fix`

#### Scenario: A terminal has the keyboard

- **WHEN** the tab runs a program that prints each byte that it reads, no text field is open, and the person presses with Control A, C, V, X, Z, Y, both arrows to a side, Backspace, Delete, Home, End and Insert, Insert with Shift, and with Control and Shift Z, both arrows to a side, Home and End
- **THEN** the program prints what it printed for each before this requirement, the bytes 1, 3, 22, 24, 26 and 25 for the letters among it

#### Scenario: A letter of AltGr

- **WHEN** the layout is Polish, and the person presses A with AltGr in a field that holds `b` with the cursor at its end
- **THEN** the field holds `bą`

#### Scenario: Each field

- **GIVEN** each of the five fields in turn, with `1234` in it, and a terminal behind it whose program prints each byte that it reads
- **WHEN** the person presses with Control A, C, X, Z, Y, Z and X, and then V
- **THEN** the clipboard holds `1234`, the field is empty after the third, the fifth and the seventh key, it holds `1234` after the fourth, the sixth and the last, and the program prints nothing

#### Scenario: The other keys and the program behind the field

- **GIVEN** the name of a tab that is being edited, with `fix the login` in it, and a terminal behind it whose program prints each byte that it reads
- **WHEN** the person presses with Control both arrows to a side, Backspace, Delete, Home, End and Insert, Insert with Shift, and with Control and Shift both arrows to a side, Home and End
- **THEN** the program prints nothing

#### Scenario: A move ends the selection

- **GIVEN** a field that holds `fix login` with the whole text selected
- **WHEN** the person presses with Control the left arrow, in other cases the right arrow, Home and End, and types `a`
- **THEN** the field holds `fix alogin`, and in the other cases `fix logina`, `afix login` and `fix logina`

#### Scenario: The keys of Insert

- **GIVEN** a field that holds `login` with the whole text selected
- **WHEN** the person presses Insert with Control, End, and Insert with Shift
- **THEN** the field holds `loginlogin`

#### Scenario: A selected part is deleted

- **GIVEN** a field that holds `fix the login`, with `the` selected
- **WHEN** the person presses Backspace with Control, and in another case Delete with Control
- **THEN** the field holds `fix ` and ` login` and nothing between them

#### Scenario: To the end

- **GIVEN** a field that holds `login` with the cursor at its start
- **WHEN** the person presses End with Control and types `a`, and in another case End with Control and Shift and types `a`
- **THEN** the field holds `logina`, and in the other case `a`

#### Scenario: Control and Shift go on being cmd

- **GIVEN** a field that holds `fix the login` with the cursor at its end
- **WHEN** the person presses with Control and Shift A, C, X and V, then Backspace, then Z and Home with Control alone, and then Delete with Control and Shift
- **THEN** the clipboard holds `fix the login`, and the field is empty after X, holds `fix the login` after V, is empty after Backspace, and is empty after Delete

#### Scenario: Delete with Shift

- **GIVEN** a clipboard with `ls`, and a field that holds `fix the login`, with `login` selected
- **WHEN** the person presses Delete with Shift
- **THEN** the field holds `fix the `, and the clipboard holds `ls`

#### Scenario: What was taken back is done again

- **GIVEN** a field that holds `login` with the cursor at its end
- **WHEN** the person presses Backspace, Z with Control, and Y with Control, and in another case Z with Control and Shift in the place of Y
- **THEN** the field holds `login` after the second key, and `logi` after the last in both cases

#### Scenario: A key that the table does not hold

- **WHEN** `init.scm` binds `ctrl+g` to `new-tab`, and the person presses G with Control while the command palette is open, and while the name of a tab is being edited
- **THEN** the palette closes and a tab opens, as without this requirement, and the name that is being edited stays as it is and no tab opens

#### Scenario: A syllable is being composed

- **GIVEN** the find bar on a Windows that types Korean, with `한` in its field that is still being composed
- **WHEN** the person presses A with Control, C with Control, and types `a`
- **THEN** the clipboard holds `한`, and the field `a`

#### Scenario: The keys on macOS

- **WHEN** the person presses on macOS with Control each key of the table, and Insert with Shift, while the find bar holds `서랍` after a Backspace that was taken back, and in another case with the whole text selected
- **THEN** the field holds `서랍` with the cursor where it was and what was selected, and the clipboard holds what it held

### Requirement: A sign that Unicode shows as text is drawn as text on Windows

Unicode gives some characters a form as text and one as an emoji. It names the form that such a character has by itself, and U+FE0E behind the character asks for the text and U+FE0F for the emoji. `hanji.exe` draws the form that is asked for, and the one that Unicode names where none is asked for: U+2699, U+2733 and U+23FA as text and U+2B50 as an emoji. A sign that has no form as an emoji, such as U+2717, is drawn as text. It does so in a label, in a text field and in a cell.

The form as text has the one colour of the text that it stands in. Its glyph is that of the family of the text, or of the first of the described families that has one, and where none of them has one that of Segoe UI Symbol. A character that is a part of an emoji of several, such as U+261D with a colour of the skin behind it, is drawn with the others as that emoji.

#### Scenario: The gear of the settings

- **WHEN** the window shows the line `설정` under the list of the tabs, in the light and in the dark look
- **THEN** each dot of the gear has the colour of the word `설정`, that of the ground or one between the two

#### Scenario: The signs of an agent

- **WHEN** a program writes U+23FA, U+2733, U+2714, U+2139 and U+26A0 in red, then U+2717 and U+273B, which have no form as an emoji, in red too, and the tab gets the title `✳ login`
- **THEN** each of the seven is drawn in red in its one cell, and the sign in the row of the tab in the colour of its name

#### Scenario: A text field

- **WHEN** the find bar holds U+2699, U+2B50 with U+FE0E, U+2B50, and U+2699 with U+FE0F
- **THEN** the first two are drawn in the colour of the text of the field, and the last two in the colours of their emoji

#### Scenario: An emoji

- **WHEN** a picture holds U+1F600, U+2B50, U+2699 with U+FE0F, U+25B6 with U+FE0F, U+261D with U+1F3FD, U+2764 with U+FE0F, U+200D and U+1F525, and `1` with U+FE0F and U+20E3, each once in a label and once in cells
- **THEN** each of them is drawn in the colours of its emoji, and U+2764 with the three characters behind it as one emoji and not as two beside each other

#### Scenario: An emoji that is asked for as text

- **WHEN** a picture holds U+2B50 with U+FE0E in a label and in a cell
- **THEN** both are drawn in the colour of their text

#### Scenario: The family of the text has the sign

- **WHEN** a cell holds U+25B6 in Cascadia Mono, which has a glyph for it, in another case the description names Consolas and then Cascadia Mono, of which only the second has one, and in a third case the cell holds U+2699, for which neither has one
- **THEN** it is drawn with the glyph of Cascadia Mono in the first two cases, and with that of Segoe UI Symbol in the third

#### Scenario: Two families have the sign

- **WHEN** the description names Cascadia Mono and then Segoe UI Symbol, in another case these two in the other order, and a cell holds U+25B6, for which both have a glyph
- **THEN** it is drawn with the glyph of the family that is named first, each time

#### Scenario: A letter and a digit

- **WHEN** a picture holds a label with `a1#`, and one with `a`, `1` and `#` each with U+FE0E behind it
- **THEN** the letters, digits and signs are drawn in the family of the label in both

### Requirement: A notification of Windows shows the icon of hanji

When the app asks what the system allows, the window program has the file `hanji.png` in the folder `%LOCALAPPDATA%\hanji` hold the picture of the notifications, and the value `IconUri` beside the name of hanji in the registry hold the path of that file, both before it answers. Windows shows that picture beside the name on the banner of each notification of hanji. The window program makes the folder when it is not there, and does not write a file that holds the picture already. It writes neither the file nor the value before the app asks. When the file or the value cannot be written, a value that is there stays, none is written where there is none, and the answer and the notifications are those that they are without the picture.

#### Scenario: A banner on the screen

- **GIVEN** a PC with Windows 11, and a hanji of which a version before gave notifications without the icon
- **WHEN** a tab calls, and after the person looked at it calls again
- **THEN** each of the two banners shows the light sheet with the dark prompt sign beside the name `hanji`, and not the picture that Windows gives a program without an icon

#### Scenario: The first question

- **GIVEN** a user whose registry holds the name of an identity and no value `IconUri`, and a folder for the picture that is not there
- **WHEN** a notifier with that identity is asked what the system allows
- **THEN** the file `hanji.png` in that folder holds the picture of the notifications, and the value `IconUri` of the identity holds the path of that file, when the answer is there

#### Scenario: The picture of another version

- **GIVEN** a file `hanji.png` in its folder that holds another picture
- **WHEN** a notifier is asked what the system allows
- **THEN** the file holds the picture of the notifications

#### Scenario: The picture is there already

- **GIVEN** a file `hanji.png` that holds the picture of the notifications and that nobody may write
- **WHEN** a notifier is asked what the system allows
- **THEN** the value `IconUri` holds the path of that file, and the file is as it was

#### Scenario: The picture cannot be written

- **GIVEN** a file that stands at the place of the folder for the picture
- **WHEN** a notifier is asked what the system allows and then given the notification 3
- **THEN** it answers that notifications and marks are allowed, and that the notification 3 was given, and the registry holds the name of hanji and no value `IconUri`

#### Scenario: The picture cannot be written over the one of another version

- **GIVEN** a file `hanji.png` that holds another picture and that nobody may write, and a value `IconUri` with its path
- **WHEN** a notifier is asked what the system allows
- **THEN** it answers that notifications and marks are allowed, and the value and the file are as they were

#### Scenario: The value cannot be written

- **GIVEN** a folder for the picture whose name holds half of a pair of UTF-16, which no text of the registry is written with
- **WHEN** a notifier is asked what the system allows
- **THEN** it answers that notifications and marks are allowed, and the registry holds the name of hanji and no value `IconUri`

#### Scenario: Nothing was asked yet

- **WHEN** a notifier starts and is given a notification, and was not asked what the system allows
- **THEN** there is no file `hanji.png` in its folder, and the registry holds no value `IconUri` for its identity

#### Scenario: The window program is asked

- **WHEN** the app of a test orders the window program to tell what the system allows
- **THEN** the key of `kr.co.salesmaker.hanji` holds the value `IconUri` with the path of `hanji.png` in the folder `hanji` of `%LOCALAPPDATA%`, and that file holds the picture of the notifications, when the app is told what is allowed

### Requirement: The command for the resource file makes the picture of the notifications

The repository holds the picture of the notifications, `crates/hanji-window/hanji.png`, which the command that makes the resource file of the icon makes with it from `bundle/icon.png`. It is a PNG of 256 by 256 pixels and of less than 50,000 bytes, each dot of which is that of the picture of 256 pixels in the resource file. When the command refuses `bundle/icon.png`, it leaves this picture as it was too.

#### Scenario: The picture of the repository

- **WHEN** the command is run with the `bundle/icon.png` of the repository in a folder that holds no picture of the notifications
- **THEN** it writes a PNG of 256 by 256 pixels and of less than 50,000 bytes, with the dots of the one that the repository holds, which are those of the picture of 256 pixels in the resource file

#### Scenario: A picture that the command refuses

- **WHEN** the command runs with each `bundle/icon.png` that it cannot use for the resource file, and without one
- **THEN** each time the picture of the notifications is as it was
