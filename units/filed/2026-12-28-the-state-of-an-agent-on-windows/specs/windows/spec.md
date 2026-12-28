## ADDED Requirements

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

## MODIFIED Requirements

### Requirement: Each pull request is built, checked and tested on Windows

A workflow of the repository runs on a Windows computer of GitHub for each pull request and each push to `develop` that changes a file under `crates/` or `configuration/`, `Cargo.toml`, `Cargo.lock` or the file of the workflow. It builds the three programs, runs the check of the Rust code for Windows, and puts the two files of the console host beside the built holder. The step that does so and the step that puts them beside the programs to download run one script, which names one release of the package, its hash and the files for x64. A test of the app that starts the programs from a folder of its own has the two files in that folder. The workflow then runs the tests of the crates without system calls and the tests that are written for Windows, starts `hanji.exe` once with `cmd.exe` in its tab, types a command, and keeps a picture of the window with the run. It then imports two distributions of WSL, and runs the tests of the holder that start a program in a distribution. The run fails when one of these fails.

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

- **WHEN** a pull request holds code that does not compile for Windows, code that the check of the Rust code refuses, such as code with `unsafe`, a test of a crate without system calls that fails on Windows, such as one of `hanji-engine`, a test written for Windows that fails, a `hanji.exe` that shows no window, a screen that does not hold the output of the typed command, a picture that is not written, a file of a distribution whose hash is not the one that the workflow names, a distribution that is not imported, a package of the console host that is not fetched, whose hash is not the one that the script names or that lacks one of the two files, or a test of a program in a distribution that fails, each in turn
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

### Requirement: The programs to download need nothing installed

The three programs of the artifact `hanji-for-windows`, and the two files of the console host in it, load no library but those that Windows 11 has without anything installed.

#### Scenario: The libraries of the three

- **WHEN** the libraries that each of the three programs of the artifact loads are listed
- **THEN** none of them is a library of the runtime of Visual C++, which a Windows 11 without anything installed lacks, and each of them is in the list of the libraries of Windows that the test holds

#### Scenario: The libraries of the console host

- **WHEN** the libraries that `conpty.dll` and `OpenConsole.exe` of the artifact load are listed
- **THEN** each of them is in the list of the libraries of Windows that the test holds for the three programs, is one of the six more libraries of Windows that the test holds for the console host alone, or is an API set of Windows, whose name begins with `api-ms-win-` or `ext-ms-win-`

### Requirement: The programs of develop are kept as a file to download

A run of the workflow that a push to `develop` starts builds the three programs with the profile `release` and keeps them as the artifact `hanji-for-windows` of the run. The artifact holds at its top `hanji.exe`, `hanji-app.exe` and `hanji-holder.exe`, the two files of the console host for x64, `conpty.dll` and `OpenConsole.exe`, and the license of the console host, and nothing else. The artifact is kept only when every step before it passed. A run for a pull request keeps no such artifact.

#### Scenario: A push to develop

- **WHEN** a change of the code is pushed to `develop`
- **THEN** the run keeps the artifact `hanji-for-windows` with the three programs, the two files of the console host and its license at its top and no other file, the three programs are the files that the build with the profile `release` gave, and each of them prints the commit of the push with `--version`

#### Scenario: A change of the default configuration

- **WHEN** a push to `develop` changes a file of `configuration/` alone
- **THEN** a run starts, and the programs of its artifact hold the changed configuration

#### Scenario: A run whose tests fail

- **WHEN** a test, the check of the Rust code, the picture, the step of the console host or the import of a distribution fails in the run of a push to `develop`, each in turn
- **THEN** the run keeps no artifact `hanji-for-windows`

#### Scenario: A pull request

- **WHEN** the workflow runs for a pull request
- **THEN** the run keeps no artifact `hanji-for-windows`

#### Scenario: The console host of the programs to download

- **WHEN** the steps of a push are read in their order
- **THEN** the step that puts the two files of the console host and its license beside the programs to download runs the script that the step of the tests runs, follows their build, and stands before the test of their libraries and before the step that keeps the artifact
