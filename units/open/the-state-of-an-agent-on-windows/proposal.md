# The state of an agent on Windows

## Why

The list of agents shows what each agent does: idle, working, blocked, done or failed. The state comes from the program of the tab, which writes it into its output as `OSC 7501`, and Claude Code writes it only after the terminal answered its question `OSC 7501 ; ?`. The holder reads the state and answers the question on every system, in code that Windows compiles as well.

On Windows the output of a program reaches the holder through the console host of the pseudo console, and what the terminal answers reaches the program through it. No test shows that either of the two passes that host, for a program of Windows or for a program of WSL. The notifications, the mark of a tab that calls and `send-text` rest on the state, so they wait for this.

## What Changes

This first save of the unit holds the trial alone: four tests of the holder on Windows, which the workflow of Windows runs.

- A program of a tab that writes a state (`cmd.exe`), and a program inside a distribution of WSL that does (`sh`): the viewer is told the state.
- A program of a tab that asks which states count and reads what comes back (`powershell.exe`), and one inside a distribution (`sh`): the answer arrives.

What the unit changes is written after the trial ran.

## Capabilities

### Modified Capabilities

- `windows`
