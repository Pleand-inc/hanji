## ADDED Requirements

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

On Windows a program that runs in a distribution of WSL has `COLORTERM`, `TERM_PROGRAM` and `TERM_PROGRAM_VERSION` with the values that hanji gives the program of a tab. For that, the `WSLENV` of the program of a tab names the three, each once, after what the `WSLENV` of the holder holds. A name that the `WSLENV` of the holder holds stays as it is written there, with its flags.

#### Scenario: A holder without the variable

- **WHEN** the holder has no `WSLENV`, and the command of a tab prints its `WSLENV`
- **THEN** the screen holds `COLORTERM:TERM_PROGRAM:TERM_PROGRAM_VERSION`

#### Scenario: Names of the person

- **WHEN** the `WSLENV` of the holder is `KEPT/p`, and the command of a tab prints its `WSLENV`
- **THEN** the screen holds `KEPT/p:COLORTERM:TERM_PROGRAM:TERM_PROGRAM_VERSION`

#### Scenario: A name that is there

- **WHEN** the `WSLENV` of the holder is `COLORTERM/u:TERM_PROGRAM_VERSION`, and the command of a tab prints its `WSLENV`
- **THEN** the screen holds `COLORTERM/u:TERM_PROGRAM_VERSION:TERM_PROGRAM`

#### Scenario: Inside the distribution

- **WHEN** the user has a default distribution, the holder has no `WSLENV`, and the command of a tab is `printenv` with the arguments `COLORTERM` and `TERM_PROGRAM`, which runs in the distribution
- **THEN** the screen holds the lines `truecolor` and `hanji`

## MODIFIED Requirements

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

### Requirement: Each pull request is built, checked and tested on Windows

A workflow of the repository runs on a Windows computer of GitHub for each pull request and each push to `develop` that changes a file under `crates/` or `configuration/`, `Cargo.toml`, `Cargo.lock` or the file of the workflow. It builds the three programs, runs the check of the Rust code for Windows, runs the tests of the crates without system calls and the tests that are written for Windows, starts `hanji.exe` once with `cmd.exe` in its tab, types a command, and keeps a picture of the window with the run. It then imports two distributions of WSL, and runs the tests of the holder that start a program in a distribution. The run fails when one of these fails.

#### Scenario: A run of the workflow

- **WHEN** a pull request changes a file of `crates/`
- **THEN** the workflow runs on Windows, its run shows the check and the tests of both kinds with their results, and it holds a picture of the window that shows the typed command and its output

#### Scenario: The program of the picture

- **WHEN** the workflow starts `hanji.exe` for the picture
- **THEN** the command of its tab is `cmd.exe`, and the command that is typed is one of `cmd.exe`

#### Scenario: What starts the workflow

- **WHEN** the file of the workflow is read
- **THEN** it names pull requests and pushes to `develop`, and the paths `crates/`, `configuration/`, `Cargo.toml`, `Cargo.lock` and its own

#### Scenario: A run that fails

- **WHEN** a pull request holds code that does not compile for Windows, code with `unsafe`, a test of `hanji-engine` that fails on Windows, a test written for Windows that fails, a `hanji.exe` that shows no window, a screen that does not hold the output of the typed command, a picture that is not written, a file of a distribution whose hash is not the one that the workflow names, or a test of a program in a distribution that fails, each in turn
- **THEN** each run of the workflow fails

#### Scenario: The distributions of a run

- **WHEN** a pull request changes a file of `crates/`
- **THEN** the run imports two distributions of WSL from a file whose hash the workflow names, after the tests that need none, makes the second the default one, and shows the tests of the holder that start a program in a distribution, the one that reads the variables inside among them, with their results
