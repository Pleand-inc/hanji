# The keyboard after a notification on Windows

## Why

A tab calls for the person, Windows shows a notification, and the person presses it. The window of hanji comes to the front and shows the tab. The person types, and nothing appears. The cursor of the tab is still an outline, as in a window that is not active. It was filled again after the person went to another window and came back.

The spec `windows` promises that the line that the person types then reaches the terminal of that tab.

## What Changes

- **The window that hanji brings to the front has the keyboard.** The cursor of the tab is filled, a letter reaches the tab, and an input method composes at the prompt.
- **hanji reads who has the keyboard after each order of the app and at each tick**, and no longer relies on the message of Windows alone.

## What it costs

- One question to Windows for each picture and for each tick of the window program, which comes twice a second.

## What stays out

- What Windows does when it does not give the front to hanji. The button on the taskbar flashes then, and the window stays as it was.
- macOS. Its window program is not built on the library whose rule causes the fault.

## Capabilities

### Modified Capabilities

- `windows`

## Impact

- `crates/hanji-window/src/windows/desk.rs`
- `crates/hanji-window/tests/typing_on_windows.rs`
