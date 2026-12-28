# Design: the state of an agent on Windows

## Context

The engine of hanji reads `OSC 7501` in the output of a tab. A state that a program tells becomes a record of the terminal, which the holder tells each viewer, and the question `OSC 7501 ; ?` is answered with the states that count. Claude Code writes its state only after it read that answer, which it asks for together with the question `ESC [ c`. Its documents name no setting that makes it write the state without the answer.

On Windows the holder makes the pseudo console of a tab with the crate `conpty-oxide` (`crates/hanji-system/src/windows/pseudo_terminal.rs`, `SessionOptions::new()`). That crate takes a console host whose two files, `conpty.dll` and `OpenConsole.exe`, stand beside the program, and the console host of Windows otherwise.

Two trials ran on a Windows computer of GitHub (`windows-latest`), each with a program of Windows and with a program in a distribution of Alpine that was imported as WSL 1.

| The console host | A program writes `OSC 7501 ; state=working` | A program writes `OSC 7501 ; ?` with `ESC [ c` and reads its input |
| --- | --- | --- |
| That of Windows (run 52250958459, and the first half of run 52254724524) | The viewer is told the state | The program reads `ESC [ ? 61 ; 6 ; 7 ; 21 ; 22 ; 23 ; 24 ; 28 ; 32 ; 42 c` alone, which is the answer of the host and not that of hanji |
| That of the package `Microsoft.Windows.Console.ConPTY` 1.25.261218001, beside the holder (the second half of run 52254724524) | The viewer is told the state | The program reads the answer of hanji |

With the host of the package beside the holder, every test of the holder on Windows passed in that run (33 passed, 14 ignored), and each of the 11 tests of a program in a distribution passed. No code of the holder changed between the two halves.

The package is 1,758,854 bytes. Its file `conpty.dll` for x64 is 117,048 bytes and its `OpenConsole.exe` for x64 is 1,084,256 bytes. Its page names the license MIT and no dependency, and the repository that it is built from is `microsoft/terminal`.

## Decisions

### hanji for Windows comes with the console host of the package

The file to download holds the two files beside the three programs, and the holder holds its tabs in that host. It is the one way found that lets Claude Code tell its state on Windows: the host of Windows drops the answer that Claude Code waits for, and Claude Code has no setting that skips the question.

Against it: hanji ships two files that it does not build, the file to download grows by 1.2 MB before it is packed, and a newer release of the host is taken by a change of the repository. A fault of the host is a fault of every tab.

Rejected: reading the state from the hooks of Claude Code, which start a command at the events of a session. It needs the command `report` of the holder on Windows and, for Claude Code in WSL, a way from inside the distribution to the holder, neither of which is there. It covers Claude Code alone, and it leaves every other question of a program for its terminal with the answer of the host of Windows. It stays open for the unit that brings the reports to Windows.

Rejected: answering the question inside the holder before the pseudo console. The question never leaves the host of Windows, so the holder does not see it.

Rejected: writing to Claude Code that the terminal answers, without the question. No such setting is documented.

### The package is named by its release and its hash

`crates/hanji-system/console-host-for-windows.ts` fetches the package of one release from the address of NuGet, compares its SHA-256 with the one that it holds, and copies the two files for x64 and the license into the folder that it is given. A package with another hash stops the run. The files of the distributions of the tests are taken the same way (`import-the-distributions.ts`).

The script stands in the crate that makes the pseudo console, beside the license of the host, because that crate is what takes the two files.

Rejected: keeping the two files in the repository. They are 1.2 MB of files that a tool cannot compare, and each release adds as much to the history.

Rejected: building the host from its source. The repository of the host builds with the tools of Visual Studio and takes far longer than the whole run.

### A holder without both files goes on with the host of Windows

The holder does not refuse to start, and does not tell a notice, when a file of the host is missing. A holder that a person built is started from the folder of the build, which holds neither file, and its tabs work as before this unit, without the state of Claude Code.

The choice between the two hosts is made by `conpty-oxide`, which takes the pair only when both files are there. hanji adds no code for it, and a test starts a copy of the holder from a folder that lacks both files, one that holds the library alone and one that holds the host alone.

### The tests on Windows run with the host that is shipped

The workflow puts the two files beside the built holder right after the build, so that each later test of the holder and of the three programs runs with the host that a person gets. The tests of the app copy the two files onto their stage beside the two programs that they copy.

A test that starts the holder from the folder of the build on a PC without the two files runs with the host of Windows, and the test of the question fails there. The tests of the app say which file is missing.

### The libraries of the host are checked as those of the three programs

A person without anything installed starts the host with each tab, so the two files are held to what the three programs are held to: each library that they load is in the list of the libraries of Windows that the test holds, or is an API set of Windows, which Windows resolves by itself. A release of the host that loads another library fails the test, and the library is then looked at before the release is taken.

`conpty.dll` of the release that is shipped loads API sets alone. `OpenConsole.exe` loads six libraries that the three programs do not: `d3dcompiler_47.dll`, `icu.dll`, `imm32.dll`, `propsys.dll`, `usp10.dll` and `winmm.dll` (run 52261267296). On a PC with Windows 11 each of the six is in `System32` and is signed as a file of Windows itself. The test holds them in a list of their own, so that the three programs are not allowed them.

Rejected: checking the two files for the runtime of Visual C++ alone. It lets through a library of another kind that a Windows 11 without anything installed lacks.

### The process of the host ends with the program of its tab

The host of the package is a process of its own, `OpenConsole.exe`, that the holder starts for a tab. A test counts the processes of that name whose parent is the holder: one while the program of a tab runs, none after the end of the tab was told, and none at all for a holder that lacks a file. Without it a host that stays would pass every other test, and a person would find the processes after a day of tabs.

### The requirements name the question that was tried

The trial and the tests write the question which states count. That another question of a program, such as one for the colours or the size in pixels, passes the host is what its makers say and was not tried, so the requirement does not promise it.

## The questions of the design levels

This unit touches the levels code and architecture. It changes no picture.

| Level | Question | Answer | Where it is checked |
| --- | --- | --- | --- |
| Code | Is the responsibility clear? | The crate of the pseudo console chooses the host. The script takes the files of one release. The workflow decides where they stand | `windows`: "A holder that lacks a file of the console host", "The console host of a run" |
| Code | Are external values kept apart? | The package is compared with its hash before a file of it is used | `windows`: "A run that fails" |
| Code | Does success also hold on the combined path? | The tests start the real holder with the real host, a real program of Windows and a real distribution | `windows`: "A program of Windows asks which states count", "A program in a distribution asks which states count" |
| Architecture | Who owns the data and the rules? | The program of a tab owns its state. The engine owns the answer to the question. The host carries both and changes neither | `windows`: "A program of Windows", "A program in a distribution" |
| Architecture | What is compatible? | A holder without the two files holds its tabs as before this unit | `windows`: "A holder that lacks a file of the console host" |
| Architecture | How far does a failure reach? | A package that cannot be fetched, or that has another hash, fails the run of the workflow and reaches no person. A missing file on a PC costs the state of Claude Code and nothing else | `windows`: "A run that fails", "A holder that lacks a file of the console host" |
| Architecture | Does a later step put right in silence what the product itself sent unfinished? | No. The holder does not make up a state that the program did not tell | `windows`: "A program of Windows" |

## Risks

- A fault of the host of the package shows in every tab of hanji on Windows, where the host of Windows would have none. The run of the trial passed every test of the holder with it, and no person used it yet.
- The two files and the holder are a pair of one release of the host and one release of `conpty-oxide`. A newer release of one of them is taken with a run of the tests on Windows.
- A person who copies `hanji-holder.exe` alone out of the file to download gets the host of Windows, and no state of Claude Code, without a word from hanji.

## Not verified

| What is not known | What shows it |
| --- | --- |
| That Claude Code writes its state once it read the answer on Windows, and from inside WSL 2. The computer of GitHub has no Claude Code, and its distribution is WSL 1 | A look on a Windows PC with Claude Code |
| That the host of the package behaves as the host of Windows did for the keys, the Korean input and the size of a window, beyond the tests of the workflow | That look |
| That a question other than the one which states count passes the host of the package | A test that writes it |
| That the state reaches hanji from a distribution that is not the default one, and from WSL 2 | That look |

## Domains read

`domains/pty` of Home: the console host of Windows. `domains/wsl` of Home: starting a program.

## Scenario review

One run searched the 6 requirements and 16 scenarios of the delta `windows`. It returned 28 clauses, 8 of them not shown (1 by no scenario, 7 in part), and 7 behaviors. The delta holds 7 requirements and 19 scenarios now.

Ended: 2026-12-28T08:42:14Z

Cut:

- Merged: the scenarios "A program of Windows" and "A program in a distribution" of "A state that a program tells reaches each viewer on Windows" into "A program that tells a state". One clause lists the two kinds of program and treats them alike.
- Merged: the scenarios "A program of Windows asks which states count" and "A program in a distribution asks which states count" into "A program that asks which states count", for the same reason.
- Split: the requirement "The holder makes the pseudo console with the console host beside it" stated two behaviors. The sentence on a holder with both files went into "A question of a program reaches hanji through the console host beside the holder", whose scenario is what shows it. The sentence on a holder that lacks a file is now the requirement "A holder that lacks a file of the console host holds its tabs in the one of Windows".
- Kept under their names: the scenarios "A run of the workflow", "The program of the picture", "What starts the workflow", "A run that fails" and "The distributions of a run" of "Each pull request is built, checked and tested on Windows", "The libraries of the three" of "The programs to download need nothing installed", and "A push to develop", "A change of the default configuration", "A run whose tests fail" and "A pull request" of "The programs of develop are kept as a file to download", which the delta modifies.
- Written: "The console host of a run", "The libraries of the console host" and "The console host of the programs to download", one under each of those three, for the sentences that the delta adds to them.

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| "is told to each viewer": no second viewer, no later viewer, one state, the default distribution alone | | The sentence now says that the `OSC 7501` reaches the terminal of hanji, from the default distribution, and that what the terminal does with it is the same on each system. The requirement is named "A state that a program tells reaches hanji on Windows" |
| "a question that the program of the tab writes for its terminal", and its answer: one question, the default distribution alone | | The sentence now names the question which states count and the default distribution |
| "makes the pseudo console of a tab with the console host of Windows": the scenario held in the host of the package too | | "A holder that lacks a file of the console host" now says that no `OpenConsole.exe` that the holder started runs |
| A holder that lacks a file gives its program neither the keys nor a new size | "A holder without the two files goes on as today." (proposal) | The same scenario types a command and gives a size, and the sentence names both |
| The `OpenConsole.exe` of a tab stays when the tab ended | "It ends each program that the program of the terminal started and that still runs" (`windows`, "The end of a program is told on Windows") speaks of the programs of the tab and not of the host. The sentence is new | The requirement "The console host of a tab ends with the program of the tab" and its scenario "A program that ends" |
| "runs on a Windows computer of GitHub": no scenario named the computer | | "What starts the workflow" names `windows-latest` |
| "It then imports two distributions": no scenario put the import after the picture | | "The distributions of a run" |
| "The run fails when one of these fails": other causes of the check, other crates, a package that is not fetched or lacks a file, a distribution that is not imported | | "A run that fails" names them |
| The step of the tests and the step of the file to download name two releases of the package | "The tests on Windows run with the host that is shipped." (proposal) | "The script of the console host", and the sentence on the one script |
| A test that copies the holder into a folder of its own runs in the host of Windows | The same sentence | "The programs of a test of the app", and its sentence |
| A file of the host loads a library that is not of the runtime of Visual C++ and that Windows 11 lacks | The requirement "The programs to download need nothing installed" spoke of the three programs alone. The sentence now holds the two files to the same | "The libraries of the console host" |
| "The artifact is kept only when every step before it passed": a failing test alone | | "A run whose tests fail" names the check, the picture, the step of the console host and the import |
| The step of the file to download takes the package without comparing its hash | "The workflow takes the package by its hash." (proposal) | "The console host of the programs to download" says that the step runs the script of the tests |
| The files of the artifact are for another processor than x64 | "The programs to download are built for x64 alone." (proposal) | "The script of the console host", and the sentence of the artifact names x64 |

Asked:

- none

Dropped:

- none

Not searched: the requirement "The console host of a tab ends with the program of the tab" and each scenario and sentence of the table above.
