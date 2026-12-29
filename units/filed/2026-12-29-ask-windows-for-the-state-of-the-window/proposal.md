# The state of the window of Windows is asked of Windows

## Why

The window program of Windows keeps what it knows of its window: whether it has the keyboard, whether it holds the mouse, whether a menu is open, whether it is dragged, how large it is, whether it is shown, at which scale, and what the person set for a double click. It learned each of these from a message of Windows.

A message that arrives while the window program handles another one does not reach it. The crate that makes the window gives such a message to Windows and tells the program nothing. So what the program knows can differ from what is so, and it stays different until the next message of the same kind. That is what stood behind the keys that no tab got after a click on a notification. It was mended there for the keyboard alone, and each other part of the state could be missed in the same way.

A setting that another program changes without a message was never learned at all.

## What Changes

- **After each message that it handled, `hanji.exe` asks Windows for the state of its window**, and follows what differs from the answer before. The messages about the state say only that it is time to ask.
- **What a person set for a double click and for the look of the apps, and the lines of a notch of the wheel, are read again at least once a second**, and a change is followed also when no message told of it.
- **The app is told the state of the window at the first answer**, so that a window that starts minimised is told as one that is not shown.

## What it costs

- One more question a message. On a PC with Windows 11 the question took 0.6 microseconds.
- One more drawing of the same picture after a message about the state.

## What stays out

- The window program of macOS. It is written on another library, and whether it can miss a change was not looked at.
- The dialogs and the menus that the window program opens. It closes them by its own record of what it opened.

## Capabilities

### Modified Capabilities

- `windows`

## Impact

- `crates/hanji-window/src/state_in_windows.rs`: which part of an answer is a change, decided without Windows.
- `crates/hanji-window/src/windows/state_now.rs`: the question.
- `crates/hanji-window/src/windows/desk.rs`: what follows from each change, in one place.
- `crates/hanji-window/src/happening.rs`: eight messages become one.
- No code of `hanji-app`, of `hanji-holder` and no Swift code changes.
