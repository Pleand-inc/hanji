## ADDED Requirements

### Requirement: The window program of macOS tells where the pointer stands when its window becomes active

When the main window or the quick terminal of macOS becomes active while the pointer stands on its picture, the window program tells the `hanji-app` of that window the place of the pointer within half a second, also when the pointer does not move. So the `hanji-app` gives the shape and the colour for the pointer as after a move. The `hanji-app` that starts as the quick terminal opens is told the place too. While the pointer stands beside the picture, or another window lies between the two, a window that becomes active tells no place.

#### Scenario: The quick terminal opens over another app

- **GIVEN** another app that is active, and a pointer that stands still where the quick terminal is going to stand
- **WHEN** the user opens the quick terminal with its key for the first time, and in another case once more after it was hidden
- **THEN** the shape of the mouse is the text shape both times, half a second after the quick terminal became active and its terminal was drawn

#### Scenario: The main window comes forward

- **GIVEN** the pointer on the row of a tab that is not shown, in a main window behind another app, and in another case where that row stands once hanji was started again
- **WHEN** the user brings hanji forward with Command-Tab, and in the other case starts hanji, and does not move the pointer
- **THEN** half a second after the window became active and its picture was drawn, the shape of the mouse is the hand, and the row has its colour for the pointer

#### Scenario: A window becomes active again and again

- **WHEN** the main window, and in another case the quick terminal, becomes active under a pointer that stands still, another window takes the keyboard, and the window becomes active once more
- **THEN** the `hanji-app` of the window is told the place of the pointer once each time, within half a second

#### Scenario: The pointer stands beside the window

- **WHEN** the main window, and in another case the quick terminal, becomes active while the pointer stands on the desktop beside it
- **THEN** its `hanji-app` is told no place of the pointer, and the shape stays the arrow

#### Scenario: Another window covers the row

- **GIVEN** a window that floats over the row of a tab that is not shown, and the pointer on that window
- **WHEN** the user brings hanji forward with Command-Tab
- **THEN** the `hanji-app` is told no place of the pointer, and the row has the background that it has without the pointer

### Requirement: The window program of macOS tells when the pointer stands on its picture no more

The window program of macOS tells the `hanji-app` of a window that the pointer left when the pointer moves off the picture of the active window, and when the window is not active any more. A place that was told while the window was not active, as by a press of the right button, ends when the window becomes active: the window program tells that the pointer left before it tells anything else of the pointer. So no row and no button has its colour for a pointer that stands elsewhere. One case stays: a pointer that leaves with its first move after the press that made the window active is not told to have left until the window is not active any more.

#### Scenario: The pointer moves off the picture

- **GIVEN** the pointer on the row of a tab that is not shown, in an active main window, after a move on that row
- **WHEN** the pointer moves to the desktop
- **THEN** the `hanji-app` is told that the pointer left, and the row has the background that it has without the pointer

#### Scenario: The pointer leaves a window that is not active

- **GIVEN** the pointer on the row of a tab that is not shown, in an active main window
- **WHEN** another app becomes active, the pointer moves from the row to the desktop, and hanji comes forward again
- **THEN** the `hanji-app` was told that the pointer left as the other app became active, and the row has the background that it has without the pointer

#### Scenario: The press that brought the window forward was the last of the pointer

- **GIVEN** the main window behind another app, and a press on the row of a tab that is not shown, which brought it forward
- **WHEN** the pointer does not move, the user goes to the other app with Command-Tab, moves the pointer to the desktop, and comes back with Command-Tab
- **THEN** the `hanji-app` was told that the pointer left as the other app became active, and the row has the background that it has without the pointer

#### Scenario: The right button in a window that is not active

- **GIVEN** the main window behind another app, and a press of the right button on the row of a tab that is not shown, which leaves the other app in front
- **WHEN** the pointer moves to the desktop, and the user brings hanji forward with Command-Tab
- **THEN** the `hanji-app` is told that the pointer left and no place after it, and the row has the background that it has without the pointer
