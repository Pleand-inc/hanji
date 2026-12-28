# The reports of an agent on Windows

## Why

On macOS a tab shows what its agent was asked: Claude Code runs `hanji-holder report` as a hook at the start of a session and at each prompt, and the holder keeps the session and the words of the request with the tab. With the session a tab is resumed after its program ended, and `hanji-holder send-text` sends a text to the agent of a session. A program in an agent terminal tells the texts of its tab with `hanji-holder tell`.

On Windows none of the three commands is there. `hanji-holder.exe` knows no such word, an agent terminal gets no secret, and the default command of a tab is `claude` without the settings of the reports. So a tab on Windows shows no request, keeps no session to resume, and takes no text from outside. The same holds for Claude Code in a distribution of WSL, which is how a tab runs `claude` on a PC that has it in WSL alone.

## What Changes

- **`hanji-holder.exe` takes `report`, `tell` and `send-text`.** Each does on Windows what the spec `holder` says of it, and reaches the holder over the pipe of the folder.
- **An agent terminal on Windows gets its secret and the path of the holder.** `HANJI_AGENT_SECRET` and `HANJI_HOLDER` are in the environment of the program of an agent terminal, and of no drawer.
- **A program in WSL gets the two as well.** The `WSLENV` of an agent terminal names both, `HANJI_HOLDER` as a path, so that inside the distribution it is the path by which a program of Linux starts `hanji-holder.exe`.
- **The default commands on Windows hold the settings of the reports.** The hook is `"$HANJI_HOLDER" report --folder` with the folder of hanji, which the shell of a hook reads on Windows with Git for Windows and inside a distribution of WSL alike.

## What it costs

- Claude Code that runs on Windows itself without Git for Windows gives the command of a hook to PowerShell, which does not read it. Such a tab reports nothing, and the documents of Claude Code say that Claude Code goes on after a hook that failed. What the person sees of the failed hook is not documented.
- A program in a distribution that may not start programs of Windows reaches no holder: its `report`, `tell` and `send-text` do not start.
- The path of `hanji-holder.exe` inside a distribution is made by WSL from the path of Windows. A distribution that mounts the drives of Windows elsewhere gets the path of its own mount.

## What stays out

- The notifications, the mark of the icon and the menus on Windows.
- A text that is sent from another computer, which needs the remote side on Windows.
- A hook for PowerShell.
- The place text of a home folder that a distribution names. An agent that works in the home folder of its user in a distribution, or in the home folder of Windows as the distribution names it, gets the name of the account as its place text, where a home folder gives none on macOS and on Windows itself. It is left to a later change of the work on Windows.

## Capabilities

### Modified Capabilities

- `windows`

## Impact

- `crates/hanji-holder/src/main/on_windows.rs`: the three words.
- `crates/hanji-holder/src/agent_commands.rs`, `src/send_text.rs`, `src/serving/reporting.rs`, `src/serving/sending_a_text.rs`: built on Windows too, over a line to the holder that each system makes in its own way.
- `crates/hanji-holder/src/programs/`: the secret and the two variables of an agent terminal on Windows, and their names in `WSLENV`.
- `crates/hanji-app/src/main/on_windows.rs`, `src/holder/installation_on_windows.rs`: the commands of Claude Code with the hook.
- `crates/hanji-holder/tests/on_windows/`, `crates/hanji-app/tests/`: tests of the three commands, of the variables, of an agent in a distribution and of the default commands.
