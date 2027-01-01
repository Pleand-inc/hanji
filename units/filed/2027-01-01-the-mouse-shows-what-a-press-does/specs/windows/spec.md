## ADDED Requirements

### Requirement: The window program of Windows shows the shape that the app gives

`hanji.exe` shows over the picture of the main window and over that of the quick terminal the shape that the `hanji-app.exe` of that window gave last, and changes it also when the pointer stands still. When an app ends, its window goes back to the arrow, with which the next app of that window begins. The arrow, the hand and the text shape are those of Windows. Over the title and over the edges of the window, the shape is what Windows gives there.

#### Scenario: Each shape

- **WHEN** the app of a test gives the hand, the text shape and the arrow, one after the other, while the pointer stands still over the picture of an active window
- **THEN** Windows answers with its hand, its text shape and its arrow when it is asked which shape is shown

#### Scenario: Before the first shape

- **WHEN** a window is open and the app gave no shape yet
- **THEN** the shape over the picture is the arrow

#### Scenario: The quick terminal gets another app

- **GIVEN** the app of the quick terminal, which gave the hand and then ended
- **WHEN** the user opens the quick terminal again, and its new app gave no shape yet, and in another case the file of the app is missing by then
- **THEN** the shape is the arrow, over the picture and over the text on the missing file

#### Scenario: The title and the edges

- **WHEN** the app gave the hand, and the pointer moves to the title and to an edge of the window that sizes it
- **THEN** the shape is the arrow over the title, and over the edge the one that Windows has for it

#### Scenario: Two windows

- **WHEN** the app of the main window gave the hand, and that of the quick terminal the text shape, and the pointer moves from one picture to the other
- **THEN** each window shows the shape that its own app gave

#### Scenario: The window has another size

- **WHEN** the app gave the hand, the window is made larger, and the pointer moves to a place that the picture did not reach before
- **THEN** the shape is the hand there

### Requirement: The shape of the mouse takes nothing from the window of Windows

What `hanji.exe` tells its app of the mouse, of the keys and of the window is the same whichever shape is shown, and a change of the shape alone tells the app nothing.

#### Scenario: The mouse under each shape

- **WHEN** the person moves the pointer, presses and releases each of the three buttons, drags out of the window and turns the wheel, once under each shape
- **THEN** the app is told the same phases, buttons, counts and places each time

#### Scenario: The pointer leaves the window

- **WHEN** the pointer moves out of the window, once under each shape
- **THEN** the app is told once each time that the pointer left

#### Scenario: The shape changes under a pointer that stands still

- **WHEN** the app gives another shape and the pointer does not move
- **THEN** the app is told nothing: no move, no press and not that the pointer left, and the window stays active

#### Scenario: A press that activates

- **GIVEN** a window of another program that is active
- **WHEN** the person presses on the picture of hanji, once under each shape
- **THEN** the window is active each time, and the press is told as a press that activates

#### Scenario: The keys after a press

- **WHEN** the person presses on the picture under each shape and types a letter after each press
- **THEN** the app is told of each letter

### Requirement: The shape of the mouse leaves the picture on Windows as it is

What gives the window of Windows its shape is not seen: the picture on the screen is the same whichever shape is shown.

#### Scenario: The picture under each shape

- **WHEN** the window shows a picture, and the app gives each shape
- **THEN** each pixel of the picture on the screen is the same under the three shapes
