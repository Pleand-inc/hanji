## ADDED Requirements

### Requirement: The window of Windows is active while it has the keyboard

`hanji.exe` tells `hanji-app.exe` that the window is active while Windows gives the keys of the person to it, and that it is not active at any other time, also when no window gets them. It tells a change without waiting for a key, and also when the change comes while it follows an order of the app, as when the order to show the window brings it to the front. The keys that the person strikes in the active window reach the app, and an input method composes in it.

#### Scenario: The order to show the window behind another one

- **GIVEN** a window of hanji behind another window that has the keyboard, and Windows lets hanji come to the front
- **WHEN** the app of a test orders the window program to show the window, and the person then strikes A
- **THEN** the app is told that the window is active before the key is struck, and is then told of the letter `a`

#### Scenario: Windows keeps the other window in front

- **GIVEN** a window of hanji behind another window that has the keyboard, and Windows does not let hanji come to the front
- **WHEN** the app of a test orders the window program to show the window
- **THEN** the app is not told that the window is active

#### Scenario: The person goes back to the window

- **GIVEN** a window of hanji behind another window that has the keyboard
- **WHEN** the person brings the window of hanji to the front, without an order of the app
- **THEN** the app is told that the window is active

#### Scenario: Another window gets the keyboard

- **GIVEN** a window of hanji that has the keyboard
- **WHEN** another window comes to the front
- **THEN** the app is told that the window is not active

#### Scenario: The order to minimise the window

- **GIVEN** a window of hanji that has the keyboard
- **WHEN** the app of a test orders the window program to minimise the window
- **THEN** the app is told that the window is not active

#### Scenario: Hangul after a press on a notification

- **GIVEN** the window of another program in front, the Korean input method with Hangul on, and the notification of a tab of PowerShell
- **WHEN** the person presses the notification and types the keys of `한`
- **THEN** the window shows that tab with `한` in work at its prompt
