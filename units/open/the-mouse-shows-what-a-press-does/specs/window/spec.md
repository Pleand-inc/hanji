## ADDED Requirements

### Requirement: The shape of the mouse tells what a press does

While the window is active, the shape of the mouse tells what a press of the left button at the pointer does. It is the hand where the press runs something: over a node with a command for a click, over a button or a row that the app draws and that takes a press, over a notice, and over a link while Command is held. It is the text shape, an upright bar, over a field and over a terminal in which the press begins a selection. It is the arrow over everything else, and everywhere in a window that is not active. A text that the app shows over a terminal has the arrow too: a press on it gives that terminal the keys and does nothing else, so what is selected stays, and nothing that the text covers is selected or opened. Where things lie over each other, the shape is that of the one that the press reaches. It follows what is under the pointer also when the pointer stands still.

#### Scenario: What the configuration draws

- **WHEN** the pointer moves in turn over a row of the agent list, a tab of a tab bar, the button `새 탭`, and in the open settings the button `닫기` and a choice, once the chosen one and once another
- **THEN** the shape is the hand over each

#### Scenario: What the app draws by itself

- **WHEN** the pointer moves over `취소` of a question, over a row of another computer and over `관리` in the panel of the computers, over `새 탭` in a window that shows that no tab is open, and over `다시 시도` in a window without a holder
- **THEN** the shape is the hand over each

#### Scenario: A node that a person gave a command

- **WHEN** a part of the person holds a text with a command for a click and without a colour for the pointer, and the pointer moves over it
- **THEN** the shape is the hand

#### Scenario: A notice

- **WHEN** a notice stands over a terminal and the pointer moves over it, and in another case the notice stands over a row of the settings
- **THEN** the shape is the hand both times

#### Scenario: A link

- **WHEN** the pointer stands on a link in a terminal, and the user holds Command and lets it go
- **THEN** the shape is the hand while Command is held, and the text shape before and after

#### Scenario: A field

- **WHEN** the pointer moves over the field of the find bar, over that of the name of a tab, and over that of the name of an organization in the panel of the computers
- **THEN** the shape is the text shape over each

#### Scenario: A terminal

- **WHEN** the pointer moves over the text and over an empty cell of an agent terminal, of a drawer and of the quick terminal, in each of which a shell waits for a command
- **THEN** the shape is the text shape over each

#### Scenario: A program that asked for the mouse

- **GIVEN** a terminal whose program asked for the mouse
- **WHEN** the pointer moves over it, the user holds Shift and lets it go, and then turns the view into the history
- **THEN** the shape is the arrow, the text shape while Shift is held, the arrow again, and the text shape in the history

#### Scenario: What takes no press

- **WHEN** the pointer moves over the ground of the agent list below its rows, over the name of a row of the settings, over the count of the find bar, over a sentence of the panel of the computers, and over `다시 시도` while a try to reach the holder runs
- **THEN** the shape is the arrow over each

#### Scenario: A question and the panel over the window

- **WHEN** a question is open, and in another case the panel of the computers, and the pointer moves beside its box over a row of the agent list and over a terminal
- **THEN** the shape is the arrow over both each time

#### Scenario: A text of the app in the place of a terminal

- **WHEN** the program of a tab ended, so that a text stands over its last rows, and the user presses on the text and moves over the rows above it with the button held, and in another case presses on the text with Command held where it covers a link
- **THEN** the shape is the arrow, nothing is selected, and no link is opened

#### Scenario: A press on a text that stands over a terminal

- **GIVEN** a tab whose program ended, so that a text stands over its last rows
- **WHEN** the user presses and releases on the text while the open drawer has the keys, and in another case while letters above the text are selected
- **THEN** the terminal of the agent has the keys, and the letters stay selected

#### Scenario: Something else comes under a pointer that stands still

- **WHEN** the user presses and releases `닫기` of the settings, a terminal takes their place, and the pointer does not move
- **THEN** the shape becomes that of the terminal

#### Scenario: A window that is not active

- **GIVEN** the pointer on a row of the agent list
- **WHEN** another app becomes active, and in another case the quick terminal takes the keyboard, and then the user clicks the row, which makes the window active again
- **THEN** the shape is the arrow while the window is not active, and the hand after the click

### Requirement: The shape of the mouse stays from a press to its release

While a button of the mouse that was pressed in the window is held, the shape stays the one that the press found, wherever the pointer is. After the release it is that of the place of the pointer.

#### Scenario: A selection that leaves its terminal

- **WHEN** the user presses in a terminal, moves with the button held over a row of the agent list, and releases there
- **THEN** the shape is the text shape until the release, and the hand after it

#### Scenario: A tab that is dragged

- **WHEN** the user drags a row of the agent list over a terminal and releases there
- **THEN** the shape is the hand until the release, and the text shape after it

### Requirement: A node that is pressed shows its colour for that

While the left button, pressed over a node that runs a command on a click, is held without Control and a release at the pointer would run that command, the background of the node is its colour for a press. A node without such a colour keeps the one that it has for the pointer. Nothing moves.

#### Scenario: A row is pressed and released

- **WHEN** the user presses the left button over a row that is not shown and has both colours, holds it, and releases it
- **THEN** the row has its colour for a press until the release, and the rectangles of all nodes stay the same

#### Scenario: The pointer leaves the button and comes back

- **WHEN** the user presses the button `새 탭`, moves off it with the button of the mouse held, and moves back
- **THEN** `새 탭` has its colour for a press, then the background that it has without the pointer, and then its colour for a press again

#### Scenario: A node without a colour for a press

- **WHEN** a node has a command for a click and a colour for the pointer alone, and the user presses it
- **THEN** it keeps its colour for the pointer

#### Scenario: A press that is not a click

- **WHEN** the user presses the right button over a row, and in another case the left button with Control held
- **THEN** the row keeps its colour for the pointer

#### Scenario: A press that began elsewhere

- **WHEN** the user presses the left button in a terminal and moves with the button held over a row that has both colours
- **THEN** the row has its colour for the pointer, and not the one for a press

#### Scenario: A drag of the pressed row begins

- **WHEN** the user presses a row that names a tab and moves off it with the button held
- **THEN** the row has its colour for the pointer, as the requirement `A drag shows where the tab will stand` says

### Requirement: What the app draws by itself shows the pointer and a press

A button and a row that the app draws and that take a press, and a notice, have another ground while the pointer is over them, and a button and a row have a further one while the left button, pressed over them, is held and the pointer is over them. The words, the edges and the places stay.

| What | At rest | Under the pointer | Pressed |
| --- | --- | --- | --- |
| A row, and a button that is not the first choice | no fill, or that of a chosen row | 15% of the text in the background | 20% of the text in the background |
| The first choice | the colour of the text | 15% of the background in the text | 25% of the background in the text |
| A notice | the colour of the text | 15% of the background in the text | none, because it goes at the press |

Where a button lies on a row, a press reaches the button, and the row keeps its ground. A thing over which something lies that a press would reach in its place, which are a question, the panel of the computers and a notice, keeps the ground that it has at rest, and so does each thing while the window is not active.

A ground on which the words would have a contrast below 4.5 to 1 in the full colour of the text, or of the background for a first choice and a notice, is not taken. Under the pointer the thing then keeps the ground that it has at rest, and pressed the one that it has under the pointer.

#### Scenario: A button that is not the first choice

- **GIVEN** a look with the text `#000000` and the background `#ffffff`
- **WHEN** the pointer moves over `취소` of a question, and the user presses it and holds the button
- **THEN** `취소` is filled with `#d9d9d9` and then with `#cccccc`, its words stay `#000000`, its edge and its rectangle stay, and the other button and the question keep their look

#### Scenario: The first choice

- **GIVEN** a look with the text `#000000` and the background `#ffffff`
- **WHEN** the pointer moves over `붙여넣기` of a question, and the user presses it and holds the button
- **THEN** `붙여넣기` is filled with `#262626` and then with `#404040`, and its words stay `#ffffff`

#### Scenario: A row of the panel, and a button on it

- **GIVEN** a look with the text `#000000` and the background `#ffffff`, and the panel of the computers with a row of another computer that is chosen and one that is not
- **WHEN** the pointer moves over each of the two rows beside their buttons, the user presses there and holds the button, and in another case the pointer moves over `관리` of a row and the user presses it and holds the button
- **THEN** each row has `#d9d9d9` under the pointer and `#cccccc` while it is pressed, and in the other case `관리` has `#d9d9d9` and then `#cccccc`, and its row the ground that it has at rest

#### Scenario: A row that takes no press

- **WHEN** the pointer moves over a row of the panel that nothing happens at
- **THEN** the row keeps its ground

#### Scenario: A notice

- **GIVEN** a look with the text `#000000` and the background `#ffffff`
- **WHEN** the pointer moves over a notice, off it again and back, and the user presses it and holds the button
- **THEN** the notice has `#262626` while the pointer is over it and `#000000` otherwise, and it is gone at the press

#### Scenario: A press that leaves its button

- **WHEN** the user presses `취소` of a question and moves off it with the button held
- **THEN** `취소` has the look that it has at rest

#### Scenario: A press that is not one of the button

- **WHEN** the user presses the right button over `취소` of a question, and in another case presses the left button beside the buttons and moves onto `취소` with it held
- **THEN** `취소` has the ground for the pointer both times, and not the one for a press

#### Scenario: Something lies over a button

- **WHEN** the pointer moves over `새 탭` of a window that shows that no tab is open while the panel of the computers is open, and in another case over a notice that covers a button of a text in the place of a terminal
- **THEN** each of the two buttons has the look that it has at rest

#### Scenario: Another app is active

- **WHEN** the pointer stands on `취소` of a question, on a row of the panel and on a notice, each in turn, and another app becomes active
- **THEN** each has the ground that it has at rest

#### Scenario: The looks as shipped

- **WHEN** each ground of the table is computed for the light and for the dark appearance of the default configuration
- **THEN** the words on it have a contrast of 4.5 to 1 or more, a supporting text on it too, and none is left out

#### Scenario: A look whose words could not be read on the ground

- **GIVEN** the background `#ffffff` and the text `#767676`
- **WHEN** the pointer moves over `취소` and over `붙여넣기` of a question, over a row of the panel and over a notice
- **THEN** each keeps the look that it has at rest

#### Scenario: A look whose words could not be read on the ground of a press alone

- **GIVEN** the background `#ffffff` and the text `#666666`
- **WHEN** the pointer moves over `취소` of a question, and the user presses it and holds the button
- **THEN** `취소` is filled with `#e8e8e8` both times

### Requirement: The window program of macOS shows the shape that the app gives

The window program of macOS shows over the picture of the main window and over that of the quick terminal the shape that the `hanji-app` of that window gave last, and changes it at once also when the pointer stands still. When an app ends, its window goes back to the arrow, with which the next app of that window begins. The arrow is the one of macOS, the hand its pointing hand, and the text shape its I-beam. Over the title and over the edges of the window, the shape is what macOS gives there.

#### Scenario: Each shape

- **WHEN** the app of a test gives the hand, the text shape and the arrow, one after the other, while the pointer stands still over the picture of an active window
- **THEN** the shape of the pointer is the pointing hand of macOS, its I-beam and its arrow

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

## MODIFIED Requirements

### Requirement: A node under the pointer shows its colour for that

While the pointer is over a node with a colour for that, and the window is active, its background has that colour, and nothing moves. A node over which something lies that a press would reach in its place, which are a question, the panel of the computers and a notice, is not under the pointer.

#### Scenario: The pointer passes a row

- **WHEN** the pointer moves over a row of the agent list that has a colour for this, and off it again
- **THEN** the background of the row has that colour while the pointer is over it
- **AND** the rectangles of all nodes stay the same

#### Scenario: Something lies over the row

- **WHEN** the pointer moves over a row of the agent list while a question is open, and in another case while the panel of the computers is open, and in a third case over a notice that covers a button of the settings
- **THEN** the row and the button keep the background that they have without the pointer

#### Scenario: The window is not active any more

- **WHEN** the pointer stands on a row that has its colour for this, and another app becomes active
- **THEN** the row has the background that it has without the pointer

### Requirement: A button that the app draws shows whether it is the first choice

A button of these four is wider than its words, with a blank at each side, and shows them in its middle. At rest the first choice is filled with the colour of the text, and its words have the colour of the background. Another button has at rest an edge and no fill, and its words have the colour of the text. What the pointer and a press change is in the requirement `What the app draws by itself shows the pointer and a press`. While a try to reach the holder runs, `다시 시도` is filled with the colour halfway between the text and the background, under the pointer too.

#### Scenario: A first choice and another button

- **WHEN** the app asks whether to paste several lines, and in another case the list of computers is open on a device in no group
- **THEN** `붙여넣기` and `내 기기 만들기` are filled with the colour of the text, with their words in the colour of the background
- **AND** `취소` and `조직 만들기` have an edge and no fill, with their words in the colour of the text
- **AND** the words of each stand in the middle of its button

#### Scenario: The only button

- **WHEN** a window shows that no tab is open, with `새 탭`, and in another case that it has no holder, with `다시 시도`
- **THEN** the button is filled with the colour of the text, with its words in the colour of the background and in its middle

#### Scenario: Words that are wider than the least width

- **WHEN** the panel shows `연결 설정 새로 하기`
- **THEN** the button is wider than its words by 24 points or more

#### Scenario: A try runs, and ends without a holder

- **WHEN** a window without a holder tries to reach it, and the try fails
- **THEN** `다시 시도` was filled with the colour halfway between the text and the background during the try, and is filled with the colour of the text after it
- **AND** its words had the colour of the background both times

#### Scenario: The pointer is over the button of a try that runs

- **WHEN** the pointer stands on `다시 시도` while a try to reach the holder runs
- **THEN** the button is filled with the colour halfway between the text and the background

### Requirement: The quiet colours of what the app draws are mixed from the text and the background

The colours of these four come from the text and the background of the terminals, so a look of the person reaches them. An edge and the line between two rows have 20% of the text in the background, a surface under rows 3%, and what is chosen 10%. A supporting text has 75%, or the full colour of the text where the mix would have a contrast below 4.5 to 1 with a surface, with what is chosen, or with the ground of a row under the pointer or of a pressed one.

A supporting text is a note or a sentence of a row, the digits under the name of a device, and the line that names the relay. Digits that a person compares with those on another device and the code that a person types have the full colour of the text.

#### Scenario: Black on white

- **GIVEN** a look with the text `#000000` and the background `#ffffff`
- **WHEN** the panel of the computers is open
- **THEN** the edge of `닫기` and that of a surface are `#cccccc`, and so is the line between two rows
- **AND** the surface under its rows is `#f7f7f7`, the row that is chosen `#e6e6e6`, and the digits of this computer and the line that names the relay are `#404040`

#### Scenario: Black on white in the other three

- **GIVEN** a look with the text `#000000` and the background `#ffffff`
- **WHEN** the app asks a question, shows a text in the place of a terminal, and has a window without a holder
- **THEN** their texts are `#000000`, a first choice is filled with `#000000`, and the edges of `취소` and of a surface are `#cccccc`

#### Scenario: The field of a name

- **GIVEN** a look with the text `#000000` and the background `#ffffff`
- **WHEN** the panel asks for the name of an organization
- **THEN** the edge of the field is `#cccccc`

#### Scenario: The looks as shipped

- **WHEN** the panel of the computers is open in the light and in the dark appearance of the default configuration
- **THEN** the digits of this computer have a contrast of 4.5 to 1 or more with what they stand on, and are not in the full colour of the text

#### Scenario: A look whose mix cannot be read

- **GIVEN** the background `#ffffff` and the text `#767676`, whose mix cannot be read on a surface, or the text `#404040`, whose mix can be read there and not on what is chosen
- **WHEN** the panel of the computers is open
- **THEN** the digits of this computer have the colour of the text

#### Scenario: A look whose mix cannot be read on a pressed row

- **GIVEN** the background `#ffffff` and the text `#333333`, whose mix can be read on a surface and on what is chosen, and not on the ground of a row under the pointer, or the text `#2a2a2a`, whose mix can be read there too, and not on the ground of a pressed row
- **WHEN** the panel of the computers is open
- **THEN** the digits of this computer have the colour of the text, before and while a row is pressed

#### Scenario: A sentence of a row, and a typed code

- **GIVEN** a look with the text `#000000` and the background `#ffffff`
- **WHEN** the panel shows a row with a sentence under its name, and in another case the field with a code that a person types
- **THEN** the sentence is `#404040`, and the code `#000000`

#### Scenario: Digits that a person compares

- **WHEN** a person types a code on this computer, and another device shows the digits of this computer to compare
- **THEN** the digits of this computer have 13 points here, in the full colour of the text
