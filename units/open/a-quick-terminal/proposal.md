# A quick terminal

## Why

A person who works in another app and needs one command has to go to hanji, find a tab or open a drawer, and go back. Other terminals have a window for this that one key shows and hides from any app. A person who is used to it misses it in hanji, and keeps the other terminal for it.

hanji takes no key while another app is active. The spec `window` says so, and nothing in hanji can be reached from outside with the keyboard.

## What Changes

- **One key shows a window with one shell at an edge of the screen, in every app, and the same key hides it.** It is no tab, the agent list does not show it, and the main window stays as it is.
- **The person chooses the key.** A line `bind global:ctrl+opt+enter toggle-quick-terminal` in `hanjirc`, or the same with `bind-key` in Scheme. Until then hanji takes no key from another app. `global:` says that the key holds in every app.
- **Three options set the window**: `quick-terminal-position` (`top`, `bottom`, `left`, `right`), `quick-terminal-size` (from 10 to 100 percent of the screen), and `quick-terminal-autohide` (whether it hides when it loses the keyboard). Their defaults are `top`, `40%` and `on`.
- **The shell lives on while the window is hidden**, and also when hanji is quit. When the shell ends, the window goes, and the next press starts a new one.
- **The fonts, the colours, the cursor, copying, pasting and finding are those of the other terminals of hanji.**
- **A key that hanji could not take is told** in a notice of the main window.
- **The same on macOS with Apple silicon and on Windows.** On macOS the key needs no permission.

## What it costs

- A second `hanji-app` from the first press on, until hanji is quit. Its memory is measured by the trial, before the code. Without a press nothing is added.
- Version 4 of the protocol between the app and the holder, and version 0.4.0 of the programs.
- On Windows the key ends with the main window, because `hanji.exe` ends with it.

## What stays out

- A key that brings the main window to the front.
- Tabs or a drawer in the quick terminal, and a second quick terminal.
- An animation, a place in the middle of the screen, a size along the edge, and a size that the person drags.
- A choice of the screen, and a choice of whether the window goes along to another Space.
- Rows in the settings. The key is written in a file, and without a key the options do nothing.
- A key of a modifier alone, such as a double press of Option.
- A start of hanji by the key, and a start of hanji when the person signs in.
- A Mac with an Intel processor.

## Capabilities

### New Capabilities

- `quick-terminal`

### Modified Capabilities

- `holder`
- `lines`
- `lisp`
- `settings`
- `tabs`
- `window`
- `windows`

## Impact

- `swift/hanji/Sources`: a new file for the key, one for the panel and one for the presses. `Desk.swift`, `AppProgram.swift`, `Menus.swift` and `main.swift` learn that there can be two windows, and `FromApp.swift` and `ToApp.swift` the new messages.
- `crates/hanji-window/src`: the same three parts. `happening.rs` gets the message of the key, and `windows.rs`, `windows/desk.rs`, `windows/placing.rs` and `windows/app_program.rs` a second window. No new crate.
- `crates/hanji-configuration`: `keys.rs`, `options.rs`, `definitions.rs`, `operations.rs`, `lines/meaning.rs`, `lines/meaning/keys.rs`, `pipe/order.rs` and `pipe/told.rs`.
- `configuration/commands.scm` and `configuration/options.scm`: the command and the three defaults.
- `crates/hanji-app`: `main.rs` and `session.rs` with its parts, for a window with one terminal and no tab.
- `crates/hanji-protocol` and `crates/hanji-holder`: the request, and a terminal that belongs to no tab.
- `models`: a new model of the presses, and the quick shell in `handover.qnt`.
- `README.md`: the line for the key.
