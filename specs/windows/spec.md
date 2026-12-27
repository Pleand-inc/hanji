# windows

## Purpose

hanji on Windows is the same three programs as on macOS: the window program, `hanji-app` and the holder. This spec says what holds on Windows 11 for a processor of the kind x86_64, where the form differs from the other specs: the programs and how they are built, how the holder holds the program of a tab, how an app reaches the holder, where the files are, and what the window program draws and sends.

What a tab is, what the bytes of a program do to a screen and what `hanji-app` draws are in the specs `tabs`, `engine`, `holder` and `window`. A requirement of those specs that this spec does not name is not promised for Windows yet.

## Requirements

### Requirement: hanji for Windows is three programs

The build for the target `x86_64-pc-windows-msvc` gives `hanji.exe`, the window program, `hanji-app.exe` and `hanji-holder.exe`. `hanji-app.exe` and `hanji-holder.exe` are built from the crates that give `hanji-app` and `hanji-holder` on macOS. Each of the three, started with `--version`, prints its name, the version of the crates and the commit of the build, and ends with 0.

#### Scenario: The programs of a build

- **WHEN** hanji is built on Windows and each of the three programs is started with `--version`
- **THEN** each prints `<its name> <the version> <the commit>` and ends with 0

#### Scenario: The crates of the two programs

- **WHEN** the packages of the workspace that give `hanji-app.exe` and `hanji-holder.exe` are listed
- **THEN** they are `hanji-app` and `hanji-holder`, the packages that give the two programs on macOS

### Requirement: hanji opens one window on Windows

Started without a console, such as from the Explorer, hanji shows its one window. None of the three programs opens a console window.

#### Scenario: A start from the Explorer

- **WHEN** `hanji.exe` is started by a program without a console, for a folder for which no holder runs
- **THEN** the three programs run, and the windows of their processes that are on screen are the one window of `hanji.exe`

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

The holder looks for the program of a command in the folders of its `PATH`, with the endings of its `PATHEXT`. A file that the command interpreter runs, with the ending `.cmd` or `.bat`, is started through `cmd.exe`. A command whose program is not found starts nothing, and the start fails with its reason as the spec `holder` says of a start that fails.

#### Scenario: A program that the PATH alone gives

- **WHEN** the `PATH` of the holder names a folder that holds `only-here.exe`, which prints `found`, and the command of a tab is `only-here`
- **THEN** the screen holds `found`

#### Scenario: A file of the command interpreter

- **WHEN** a folder of the `PATH` holds `shim.cmd`, which prints `from-a-shim`, and the command of a tab is `shim`
- **THEN** the screen holds `from-a-shim`

#### Scenario: No such program

- **WHEN** the command of a new tab names a program that no folder of the `PATH` holds
- **THEN** no program is started, and the opening fails with a reason that names the program

### Requirement: The start command on Windows is claude without the settings of the reports

On Windows the default command of a new tab is `claude`, and the default command that resumes a session is `claude --resume` with the session. Neither holds the settings that make Claude Code run `hanji-holder report`, which the holder of Windows does not take yet.

#### Scenario: The default commands

- **WHEN** `hanji-app.exe lines` prints the default configuration on Windows
- **THEN** it holds the lines `set new-tab-command claude` and `set new-tab-resume-command claude --resume {session}`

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

`hanji.exe` starts the `hanji-app.exe` that stands beside it and reads each message that the window program of macOS reads. It answers the messages that a picture waits for: it tells the room of the window, the measures of the fonts that it was told to use, and each picture that it drew. A message of a kind that it does not act on yet is read whole and passed over. When one of the two programs ends, the other ends within 1 s, as the spec `window` says of macOS. When no `hanji-app.exe` stands beside `hanji.exe`, the window says so in the words that the window program of macOS has for a missing file.

#### Scenario: The first pictures

- **WHEN** `hanji.exe` is started while a folder of the `PATH` holds another `hanji-app.exe`, and the program of the tab then writes a line
- **THEN** the app that runs is the file beside `hanji.exe`, it is told the room and the measures of the fonts, and it is told of the first picture and of the picture with the line that each was drawn

#### Scenario: A message that is not acted on yet

- **WHEN** `hanji-app.exe` sends a message of a kind that this window program does not act on, such as one that opens a menu, and a picture after it
- **THEN** the window program draws that picture

#### Scenario: One of the two ends

- **WHEN** `hanji-app.exe` is ended from outside while the window shows a tab, and in another start `hanji.exe` is ended from outside
- **THEN** each time the other of the two ends within 1 s, and the holder and the program of the tab run on

#### Scenario: A missing app

- **WHEN** `hanji.exe` is started and no `hanji-app.exe` stands beside it
- **THEN** the window shows the words that the window program of macOS shows when a file of the app is missing

### Requirement: The window program of Windows draws the picture that hanji-app sends

`hanji.exe` draws the fills, the cells, the lines, the labels, the cursor and the clips of a picture at the places that the picture gives, and reads past the items of the other kinds. A cell is drawn with the colours of its text and of its ground, and bold, italic, underlined or struck through, as the picture says.

#### Scenario: A shell in the window

- **WHEN** `hanji.exe` is started on Windows with a configuration whose command for a new tab is `cmd.exe`
- **THEN** the window shows the list of the tabs with the name of one tab on its ground, cut at the edge of the list, the line beside the list, and the prompt of `cmd.exe` in cells with the cursor behind it

#### Scenario: An item of another kind

- **WHEN** a picture holds an item of a kind that this window program does not draw, between two fills
- **THEN** both fills are drawn

#### Scenario: Colours and faces

- **WHEN** the program of the tab writes one word in red on a blue ground, one bold, one italic, one underlined and one struck through
- **THEN** the window shows the first in those two colours, and each of the others in its face, apart from a plain word beside it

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

`hanji.exe` sends each pressed key to `hanji-app.exe` with the number that the key at that place of the keyboard has in the messages of hanji, whatever the layout, and with Shift, Control and Alt as the bits of shift, control and option. A key that is held is sent again as Windows repeats it. It sends a letter that Windows gives for the key, and a finished syllable of an input method, as text, in the order in which they were typed: a syllable that a key finishes is sent before that key. A new size of the window is sent as the new room.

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

A workflow of the repository runs on a Windows computer of GitHub for each pull request and each push to `develop` that changes a file under `crates/`, `Cargo.toml`, `Cargo.lock` or the file of the workflow. It builds the three programs, runs the check of the Rust code for Windows, runs the tests of the crates without system calls and the tests that are written for Windows, starts `hanji.exe` once with `cmd.exe` in its tab, types a command, and keeps a picture of the window with the run. The run fails when one of these fails.

#### Scenario: A run of the workflow

- **WHEN** a pull request changes a file of `crates/`
- **THEN** the workflow runs on Windows, its run shows the check and the tests of both kinds with their results, and it holds a picture of the window that shows the typed command and its output

#### Scenario: What starts the workflow

- **WHEN** the file of the workflow is read
- **THEN** it names pull requests and pushes to `develop`, and the paths `crates/`, `Cargo.toml`, `Cargo.lock` and its own

#### Scenario: A run that fails

- **WHEN** a pull request holds code that does not compile for Windows, code with `unsafe`, a test of `hanji-engine` that fails on Windows, a test written for Windows that fails, or a `hanji.exe` that shows no window, each in turn
- **THEN** each run of the workflow fails
