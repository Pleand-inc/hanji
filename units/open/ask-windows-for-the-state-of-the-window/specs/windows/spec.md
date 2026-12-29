# windows

## ADDED Requirements

### Requirement: What hanji tells of its window on Windows is what Windows answers

After each message that it handled, `hanji.exe` asks Windows whether its window has the keyboard, whether it holds the mouse, whether one of its menus is open, whether the person moves or sizes the window, at which scale it is, how large its picture is and whether it is shown. When a part of the answer differs from the answer before, it does what this spec says of that change, also when the change came while it handled another message. It tells the app at its first answer, and then when one of these differs, whether the window is active, whether the person moves or sizes it, its scale, its size and whether it is shown. A change that came and went while it handled one message is not told.

#### Scenario: Each part changes while a message is handled

- **WHEN** Windows answers after a message that the window holds the mouse, is in a menu, has the keyboard, is at 150%, is shown with a picture of 1200 by 800 pixels and is being moved, and answered the opposite of each and 100% after the message before
- **THEN** `hanji.exe` does what belongs to each of the six changes, each once

#### Scenario: A message that changes nothing

- **WHEN** Windows answers after a message what it answered after the message before
- **THEN** the app is told nothing of the window

#### Scenario: hanji starts minimised

- **WHEN** `hanji.exe` is started by a program that asks for a minimised window
- **THEN** the app is told that the window is not shown, and that it is shown when the app has ordered to show it

#### Scenario: The window comes to the front while a message is handled

- **GIVEN** a window of hanji behind the window of another program
- **WHEN** the app orders the window to be shown, so that Windows gives it the keyboard while `hanji.exe` handles the message that brought the order
- **THEN** the app is told that the window is active, and then the next key that the person strikes

#### Scenario: Windows keeps the front from the window

- **GIVEN** a window of hanji behind the window of another program, and Windows lets no program take the front
- **WHEN** the app orders the window to be shown
- **THEN** the app is not told that the window is active

#### Scenario: An edge is dragged too far

- **WHEN** the person drags the corner of the window until its picture is 300 by 200 points and lets go, and `hanji.exe` gives it 480 by 320 points while it handles the end of the drag
- **THEN** the app is told that the person sizes the window, and after the end that they do not, with a size of 480 by 320 points

#### Scenario: The window is moved by its title

- **WHEN** the person presses on the title of the window, moves the pointer and lets go
- **THEN** the app is told that the person moves the window until the button goes up

#### Scenario: The window leaves the screen under a held button

- **GIVEN** a press of the left button on the picture that was told and is still held
- **WHEN** the window is minimised, and then shown again
- **THEN** the app is told that the button was let go, that the window is neither shown nor active, and then that it is both

#### Scenario: A menu opens with a key held

- **WHEN** the person opens the menu of the window with Alt and Space
- **THEN** the app is told that Alt was let go

#### Scenario: A menu ends

- **GIVEN** the menu of the window is open, and the app gave other menus since it opened
- **WHEN** the person closes the menu with Escape
- **THEN** the menu holds the other menus when it is opened again

### Requirement: What the person set in Windows is read again while hanji runs

At least once a second `hanji.exe` reads the time of a double click, whether the apps are light or dark, and how many lines a notch of the wheel is. A value that changed is used from then on, also when no message told of the change, and the app is told a changed time or look.

#### Scenario: A time of a double click that no message told

- **WHEN** another program sets another time of a double click, and Windows sends no message of it
- **THEN** the app is told that time within a second

#### Scenario: A look of the apps that no message told

- **WHEN** the value of Windows for the look of the apps changes from light to dark, and Windows sends no message of it
- **THEN** the app is told that the apps are dark

#### Scenario: The lines of a notch that no message told

- **WHEN** another program sets 7 lines for a notch of the wheel, and Windows sends no message of it
- **THEN** the next turn by one notch is told as 7 lines
