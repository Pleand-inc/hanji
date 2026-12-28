# A program of WSL in a tab on Windows

## Why

On Windows the default command of a new tab is `claude`, and the holder looks for the program of a command in the folders of the `PATH` of Windows alone. On a Windows PC of a developer the agent is often installed inside WSL and nowhere else. A first start of hanji on such a PC, without a configuration, showed no tab and the notice that `claude` was not found. The person has to know that `set new-tab-command wsl.exe` makes a tab, and then gets a shell and not the agent.

A tab whose command was `wsl.exe` ran the shell of the distribution on that PC, in the build as it is. So the pseudo console already carries a program of WSL. What is missing is that the holder looks there.

## What Changes

- **A program that Windows lacks is run in WSL.** When a command names its program without a folder, no folder of the `PATH` holds that program, and the user has a default distribution of WSL, the tab runs the program inside that distribution: in the folder of the tab, with the arguments as they were given, found as the interactive login shell of the user of the distribution finds it. This holds for the command of a new tab, for the command that resumes a session, and for a command that opens a tab.
- **Without a distribution nothing changes.** A PC without WSL, or without a distribution, gets the reason that names the program, as today.
- **A program of WSL gets the variables that hanji gives.** `COLORTERM`, `TERM_PROGRAM` and `TERM_PROGRAM_VERSION` reach the inside, also in a tab whose command is `wsl.exe` itself. Without them a program inside does not know that the terminal shows every colour. A name that the person already wrote into `WSLENV` stays as they wrote it.
- **The workflow of Windows tests it with real distributions.** It imports two for the run and starts programs in the default one through the holder, the one that reads the variables inside among them.

## What it costs

- The holder does not ask the distribution whether it holds the program before it starts the tab. A program that neither side holds gives a tab in which the shell of the distribution says that the command was not found, and which ends with the status of that shell. On a PC without a distribution the start still fails with the reason that names the program.
- A tab of WSL starts as fast as WSL answers. On 2026-12-28 a `wsl.exe` on a PC under load ended after 30 to 61 seconds with a timeout of its service. Such a tab shows nothing until then, and no other tab waits for it.
- A program of the same name on the `PATH` of Windows wins. A person who has `claude` on both sides and wants the one of WSL names `wsl.exe` in the command.
- A command that names its program with a folder is looked for on Windows alone, also when the folder is one of Linux, such as `/usr/local/bin/claude`. A person names `wsl.exe` in such a command.
- A login shell that is no shell of POSIX, such as fish, does not start the program: the tab shows what that shell says and ends.
- Each run of the workflow of Windows downloads the root file system of Alpine, about 4 MB, and fails when that download fails.

## What stays out

- The reports of an agent in WSL to the holder, the settings of Claude Code that make it send them, and the state of an agent in the list. The holder of Windows takes no report yet.
- A distribution other than the default one, and another user than its default user. A person names them with a command that starts with `wsl.exe`.
- A folder of a new tab inside the distribution by default. The default stays the folder of the user on Windows, which the distribution sees under `/mnt`. A person sets a folder of the share `\\wsl.localhost`.
- The notice that covers the two buttons under the list, and the names of the tabs on Windows.
- Keeping the tabs across an upgrade, and the quotes that the shell of a tab needs for a pasted path.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `windows`: a command whose program Windows lacks runs in the default distribution of WSL, a program of WSL gets the variables that hanji gives, and the workflow tests both with a distribution. The requirement on finding a command gets scenarios for the endings of the `PATHEXT` and for a file with the ending `.bat`, and the one on the workflow for the program of its picture.

## Impact

- `crates/hanji-system/src/windows/`: the command of a program that is not found on Windows, and the read of the registry.
- `crates/hanji-holder/src/programs/environment.rs`: `WSLENV` on Windows.
- `.github/workflows/windows.yml`: the import of a distribution and the step of its tests.
- A look on a Windows PC whose agent is in WSL alone.
