# A program of WSL in a tab on Windows

## Why

On Windows the default command of a new tab is `claude`, and the holder looks for the program of a command in the folders of the `PATH` of Windows alone. On a Windows PC of a developer the agent is often installed inside WSL and nowhere else. A first start of hanji on such a PC, without a configuration, showed no tab and the notice that `claude` was not found. The person has to know that `set new-tab-command wsl.exe` makes a tab, and then gets a shell and not the agent.

A tab whose command was `wsl.exe` ran the shell of the distribution on that PC, in the build as it is. So the pseudo console already carries a program of WSL. What is missing is that the holder looks there.

## What Changes

- **A program that Windows lacks is run in WSL.** When no folder of the `PATH` holds the program of a command, and the user has a default distribution of WSL, the tab runs the program inside that distribution: in the folder of the tab, with the arguments as they were given, found as the login shell of the user of the distribution finds it after its startup files. This holds for the command of a new tab, for the command that resumes a session, and for a command that opens a tab.
- **Without a distribution nothing changes.** A PC without WSL, or without a distribution, gets the reason that names the program, as today.

## What it costs

- The holder does not ask the distribution whether it holds the program before it starts the tab. A program that neither side holds gives a tab in which the shell of the distribution says that the command was not found, and which ends with the status of that shell. On a PC without a distribution the start still fails with the reason that names the program.
- A tab of WSL starts as fast as WSL answers. On 2026-12-28 a `wsl.exe` on a PC under load ended after 30 to 61 seconds with a timeout of its service. Such a tab shows nothing until then, and no other tab waits for it.
- A program of the same name on the `PATH` of Windows wins. A person who has `claude` on both sides and wants the one of WSL names `wsl.exe` in the command.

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

- `windows`: a command whose program Windows lacks is looked for in the default distribution of WSL.

## Impact

- `crates/hanji-system/src/windows/command.rs`: the command of a program that is not found on Windows.
- The tests of Windows, with a program in the place of `wsl.exe`.
- A look on a Windows PC with a distribution, which no computer of GitHub has.
