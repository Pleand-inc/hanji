## MODIFIED Requirements

### Requirement: The window program of macOS shows the shape that the app gives

The window program of macOS shows over the picture of the main window and over that of the quick terminal the shape that the `hanji-app` of that window gave last. It keeps that shape while the pointer moves on over the picture, and changes it at once also when the pointer stands still. When an app ends, its window goes back to the arrow, with which the next app of that window begins. The arrow is the one of macOS, the hand its pointing hand, and the text shape its I-beam. Over the title and the edges of the window, over a menu of macOS that lies over the picture, and outside the window, the shape is what macOS gives there.

#### Scenario: Each shape

- **WHEN** the app of a test gives the hand, the text shape and the arrow, one after the other, while the pointer stands still over the picture of an active window
- **THEN** the shape of the pointer is the pointing hand of macOS, its I-beam and its arrow, each half a second after it was given

#### Scenario: The pointer moves on

- **GIVEN** the main window, and in another case the quick terminal, whose place for typed text has the keyboard
- **WHEN** the app gave the hand, and then the arrow, and the pointer moves on over the picture after each, while the app gives no further shape
- **THEN** the shape stays the hand, and then the arrow

#### Scenario: The pointer leaves the picture

- **WHEN** the app gave the hand, and the pointer moves out of the window over the desktop, and in another case over a menu of macOS that lies over the picture
- **THEN** the shape is the arrow of macOS over both

#### Scenario: Before the first shape

- **WHEN** a window is open and the app gave no shape yet
- **THEN** the shape over the picture is the arrow

#### Scenario: The quick terminal gets another app

- **GIVEN** the app of the quick terminal, which gave the hand and then ended
- **WHEN** the user opens the quick terminal again, and its new app gave no shape yet, and in another case the file of the app is missing by then
- **THEN** the shape is the arrow, over the picture and over the text on the missing file

#### Scenario: The title and the edges

- **WHEN** the app gave the hand, and the pointer moves to the title and to an edge of the window that sizes it
- **THEN** the shape is the one that macOS has for each of the two

#### Scenario: Two windows

- **WHEN** the app of the main window gave the hand, and then that of the quick terminal the text shape
- **THEN** the shape is the hand over the picture of the main window, and the text shape over that of the quick terminal

#### Scenario: The place where a text is typed

- **WHEN** the app gives the arrow and then the hand, while the pointer stands over the place in the picture at which the window program takes typed text
- **THEN** the shape is the arrow and then the hand
