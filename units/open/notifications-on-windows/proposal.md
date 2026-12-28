# Notifications on Windows

## Why

A person works in another program while their agents run in hanji. On macOS a tab that begins to ask for them calls: macOS shows a notification, the icon in the Dock gets the count of the tabs that call, and a click on the notification shows the tab. The spec `attention` says when a tab calls.

On Windows nothing of this happens. `hanji-app` sends the same orders to the window program of Windows as to that of macOS, and the window program of Windows reads them and does nothing: it does not answer what the person allows, so no call ever gets its notification. A person on Windows sees that a tab asks only while they look at the list.

## What Changes

- **A tab that calls gets a notification of Windows.** It shows the name of the tab, its place text when there is one, and the state, without a sound, under the name `hanji`, as a banner on the screen and in the notification center, also while hanji is in front. A tab has one notification at a time, and hanji takes it away when the call ends.
- **The button of hanji on the taskbar shows the count of the tabs that call.** A red disc with the digit stands on the icon, and `9+` for more than nine. No tab that calls, no disc. The disc comes back when Explorer made the button anew.
- **A click on a notification shows its tab.** The window comes to the front, also when it was minimised, and shows the tab with the keyboard in its agent terminal, as the spec `attention` says.
- **hanji tells what Windows allows.** A person who turned the notifications of hanji off in the settings of Windows gets no notification and no disc from the next call on, as the spec `attention` says of a permission that is taken away.
- **hanji writes its name for the notifications into the registry of the user** when a tab calls for the first time. Windows shows no notification of a program that has neither that name nor a shortcut in the Start menu.
- **What an earlier run left is taken away** when hanji starts, and a run takes its own notifications away when it ends.

## What it costs

- hanji writes one key outside its folder, `HKCU\Software\Classes\AppUserModelId\kr.co.salesmaker.hanji`, and Windows then keeps settings of its own for that name. A person who deletes the folder of hanji keeps both.
- The window program depends on one more crate, `windows`, for the notifications, and on two more features of `winsafe` for the taskbar.
- The notification shows the icon that Windows gives a program without one. The programs to download have no icon yet.
- The tests of the window program act on the notifications of hanji of the signed-in user: a run of them on a PC where hanji is in use takes its notifications away.
- Windows gives no setting for hanji before the first notification of hanji was shown on a computer. Until then hanji takes the notifications as allowed: a person who turned them off before that gets the disc of the first call.
- A second hanji that starts beside one that runs, for another folder, takes the notifications of the first away. Its tabs still call in the list and on the taskbar.

## What stays out

- The row `알림` of the settings on Windows, with the sentence for notifications that the system does not allow. The settings on Windows are a later unit.
- A notification that Windows takes out of the notification center by itself. Whether and when it does so was not read.
- A notification that is clicked after hanji ended. hanji takes its notifications away when it ends.
- An installer, a shortcut in the Start menu and an icon of the programs.
- The words `macOS` in the names of the orders and in the line that `hanji-app` writes when a notification was not taken.

## Capabilities

### Modified Capabilities

- `windows`

## Impact

- `crates/hanji-window/src/`: the text of a notification, the picture of the disc and the three messages to the app, each without a call of Windows.
- `crates/hanji-window/src/windows/`: a notifier on a thread of its own, the name in the registry, the disc on the taskbar, and the window that comes to the front.
- `crates/hanji-window/Cargo.toml`: the crate `windows` with the notifications, and the features `shell` and `gdi` of `winsafe`.
- `crates/hanji-window/tests/`: tests of the text, of the disc and of the messages, and tests of the program on Windows.
- No code of `hanji-app` or of `hanji-holder` changes.
