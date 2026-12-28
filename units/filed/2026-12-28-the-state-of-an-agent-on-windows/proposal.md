# The state of an agent on Windows

## Why

The list of agents shows what each agent does: idle, working, blocked, done or failed. The state comes from the program of the tab, which writes it into its output as `OSC 7501`. Claude Code writes it only after the terminal answered its question `OSC 7501 ; ?`, and has no setting that makes it write the state without that answer.

On Windows the console host stands between the program and the holder. With the console host of Windows, a state that a program writes reaches the holder, and the answer of hanji to the question does not reach the program: the program reads the answer of the host to its other question alone. So Claude Code on Windows, and Claude Code in WSL, never tells its state, and the list shows none.

The console host that Microsoft gives out as a package passes the question and the answer. The crate that makes the pseudo console for the holder takes that host when its two files stand beside the program.

## What Changes

- **hanji for Windows comes with a console host.** The file to download holds `conpty.dll` and `OpenConsole.exe` of the package `Microsoft.Windows.Console.ConPTY` beside the three programs, with the license of the host. The workflow takes the package by its hash.
- **The holder holds its tabs in that host.** The question which states count reaches hanji and the answer reaches the program, for a program of Windows and for one in the default distribution of WSL. A state that a program tells reaches hanji as before. The process of the host ends with the program of its tab.
- **A holder without the two files goes on as today.** It holds its tabs in the console host of Windows: the program gets the keys and each new size, and its output reaches the screen.
- **The tests on Windows run with the host that is shipped.** One script takes the two files for x64 from one release of the package, for the tests and for the file to download. The workflow puts them beside the built holder before the tests, and a test of the app that copies the programs copies them too.

## What it costs

- The file to download grows by the two files, 1.2 MB before it is packed.
- hanji ships two files that it does not build. Their package is named by its release and its hash, and a newer release is taken by a change of the repository.
- A run of the workflow fetches the package, 1.8 MB, once for the tests and once more for a push to `develop`.
- A holder that is built on a PC and started without the two files uses the console host of Windows, and Claude Code in its tabs tells no state.

## What stays out

- The report of a session with `hanji-holder report`, which gives a tab the words of the request, `send-text`, `tell` and the notifications on Windows. They are the next unit.
- A console host for a processor other than x64. The programs to download are built for x64 alone.

## Capabilities

### Modified Capabilities

- `windows`

## Impact

- `.github/workflows/windows.yml`: two steps that put the console host beside the holder, and three more files in the artifact.
- `crates/hanji-system/console-host-for-windows.ts` and the license beside it: new.
- `crates/hanji-holder/tests/on_windows/`: tests of a state, of the question and of a holder that lacks a file of the host.
- `crates/hanji-app/tests/`: the stage of the tests carries the two files, a test of the libraries that the host loads, tests of the text of the workflow.
- No code of a program changes.
