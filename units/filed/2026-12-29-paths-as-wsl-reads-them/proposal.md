# Paths for a reader in WSL are written as WSL reads them

## Why

On Windows a tab runs its agent on Windows or, when Windows lacks the program, in the default distribution of WSL. An agent in WSL names folders as Linux does and starts a program of Windows by a path such as `/mnt/c/work/a.exe`. In two places hanji treats such an agent as one of Windows:

- The row of a tab shows the last part of the folder that the agent works in, and nothing for the home folder of the user, because the last part of that is the name of the account. The holder knows the home folder of Windows alone, so for an agent that works in `/home/person` the row shows `person`.
- The guide that hanji writes for an agent that changes the settings names `hanji-app.exe` by its path of Windows. An agent in WSL cannot start the program by it, and so cannot list the names or test a change.

## What Changes

- **The hook of the default commands on Windows names the home folder of its shell**, with `--home "$HOME"` at its end.
- **`hanji-holder report` takes `--home`**, and reports an agent that works in that folder as one that works in the home folder of the user. The row of its tab then shows no place text.
- **`hanji-holder report` on Windows knows the home folder of Windows as a distribution names it**, such as `/mnt/c/Users/person`, and reports it as the home folder of the user too. A new tab opens there unless the configuration sets another folder, so an agent in WSL starts there.
- **The guide on Windows has one more line**, with the path by which an agent in WSL starts the program.

## What it costs

- A tab keeps the commands that it was opened with. A tab from before this change, and a command that a person copied into their own configuration, go on reporting without `--home`, and show the name of the account as before for the home folder of the distribution. For the home folder of Windows they show none from now on, because the holder knows that folder without being told.
- A holder from before this change refuses a `report` with `--home`, and on Windows the app does not replace a holder that runs. When a person starts this version from another folder while an older holder runs, the tabs that they then open report neither a session nor a prompt, until that holder ends and this version starts its own.
- In a distribution whose `/etc/wsl.conf` mounts the drives elsewhere than under `/mnt/`, the path of the new line names no file, and an agent that works in the home folder of Windows there shows the name of the account.

## What stays out

- A file that is pasted or dropped into a tab that runs in WSL. It gets its path as Windows writes it. Only the holder knows whether a tab runs in WSL. Telling the app needs a new version of the protocol between the two, which the spec `holder` ties to a new version of the programs.
- The guide and the hook on macOS, which stay as they are.

## Capabilities

### Modified Capabilities

- `holder`
- `windows`

## Impact

- `crates/hanji-app/src/holder/installation_on_windows.rs`: the command of the hook.
- `crates/hanji-holder/src/main/for_an_agent.rs`, `crates/hanji-holder/src/agent_commands.rs`: the option `--home` of `report`, and the folder that is reported.
- `crates/hanji-app/src/configuration/guide.rs`: the line for WSL on Windows, and the guides that hanji knows as its own.
- `crates/hanji-holder/tests/`, `crates/hanji-app/tests/`: the tests of the three.
- No message of the protocol and no Swift code changes.
