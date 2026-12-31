## ADDED Requirements

### Requirement: The right button over a terminal opens a menu for its text

A press of the right button over a terminal opens a menu at the pointer when the program of that terminal did not ask for the mouse, when the view of the terminal is in the history, or when Shift is held. No other button opens it, also not the left one with Control held. The menu holds `붙여넣기` and `찾기`, and `복사` before them while text of that terminal is selected. The press gives that terminal the keyboard and changes no selection. A chosen item does what the item of the same name in the menu `편집` does, and nothing when that terminal lost the keyboard while the menu was open. The menu takes the keys, holds up nothing else and gives way, as a menu of a command does.

#### Scenario: Nothing is selected

- **GIVEN** a tab with an open drawer, whose agent has the keyboard, and no selected text
- **WHEN** the user presses the right button over the drawer
- **THEN** a menu with `붙여넣기` and `찾기` stands at the pointer before the button is released, and the drawer has the keyboard

#### Scenario: A word is selected

- **WHEN** a word of the terminal is selected, the clipboard holds another text, and the user presses the right button beside the word and chooses `복사`
- **THEN** the menu holds `복사`, `붙여넣기` and `찾기` in this order, the clipboard holds the word, and the word is still selected

#### Scenario: Text of the other terminal is selected

- **WHEN** a word of the agent terminal is selected, and the user presses the right button over the drawer
- **THEN** the menu holds `붙여넣기` and `찾기`, and the word is still selected

#### Scenario: A paste and a search from the menu

- **GIVEN** a tab with an open drawer, whose agent has the keyboard
- **WHEN** the user presses the right button over the drawer and chooses `붙여넣기` while the clipboard holds `ls`, and then does the same with `찾기`
- **THEN** the program of the drawer gets `ls` and the agent gets nothing, and then the find bar stands over the drawer

#### Scenario: The program asked for the mouse

- **WHEN** the program asked for the mouse, and the user presses and releases the right button over it, and then does the same with Shift held
- **THEN** the program gets the first press and its release, and no menu opens for it
- **AND** the menu opens at the second press, of which the program gets nothing

#### Scenario: The program asked for the mouse, and another terminal has the keyboard

- **WHEN** the program of the drawer asked for the mouse, the agent has the keyboard, and the user presses and releases the right button over the drawer
- **THEN** the drawer has the keyboard, no menu opens, and its program gets nothing

#### Scenario: The view is in the history

- **WHEN** the program asked for the mouse, the user scrolled into the history, and presses the right button over the terminal
- **THEN** the menu opens, and the program gets nothing

#### Scenario: The left button with Control held

- **WHEN** the program did not ask for the mouse, and the user presses and releases the left button with Control held over the terminal
- **THEN** no menu opens

#### Scenario: Keys under the menu

- **WHEN** the menu is open, and the user presses `a`, the down arrow and Return
- **THEN** the arrow and Return choose an item of the menu, and no program gets a byte

#### Scenario: The agent prints under the menu

- **WHEN** the agent prints a line while the menu is open
- **THEN** the line is drawn, and the menu is still open

#### Scenario: The menu is left

- **WHEN** the user leaves the menu with Escape, and then holds Command with the pointer over a link of the terminal
- **THEN** no item ran, the program got no byte, and the address of the link is shown

#### Scenario: The drawer closes under the menu

- **WHEN** the menu of the drawer is open, the drawer is closed from another window, and the user chooses `붙여넣기`
- **THEN** no program gets the text of the clipboard

#### Scenario: A question comes

- **WHEN** the menu is open, and the app asks a question
- **THEN** the menu is closed, no item of it ran, and the question is shown

#### Scenario: Another holder and a saved configuration

- **WHEN** the menu is open, and the window changes to another holder, in another case a saved configuration comes into force
- **THEN** each time the menu is closed, and no item of it ran

#### Scenario: A question is open

- **WHEN** the app asks a question, and the user presses the right button over the terminal
- **THEN** no menu opens, and the question stays

## MODIFIED Requirements

### Requirement: A secondary click runs the command that a node has for it

A press of the right button, or of the left button with Control held, over a node with a command for a secondary click runs that command at the press. Where such nodes lie inside each other, the command of the innermost one under the pointer runs, and no other. VoiceOver runs it when it is asked for the menu of the node. The node keeps its place and its colour. Over a terminal such a press belongs to the terminal, as the requirements `A program that asks for the mouse gets it` and `The right button over a terminal opens a menu for its text` and those on the selection say.

#### Scenario: The two ways of a secondary click

- **WHEN** the user presses the right button over a row that has such a command, and then the left button with Control held
- **THEN** the command runs at each press, before the button is released, and the command for a click does not run

#### Scenario: A node without such a command

- **WHEN** the user presses the right button over the button `새 탭`
- **THEN** nothing happens

#### Scenario: A node inside a node

- **WHEN** a row with such a command holds a text without one, and the user presses the right button over the text
- **THEN** the command of the row runs

#### Scenario: A node inside a node, each with such a command

- **WHEN** a row with such a command holds a text with another one, and the user presses the right button over the text
- **THEN** the command of the text runs, and that of the row does not

#### Scenario: VoiceOver

- **WHEN** the user asks VoiceOver for the menu of a row that has such a command
- **THEN** the command runs as after a secondary click

#### Scenario: The look of the node

- **WHEN** the user makes a secondary click on a row that is not shown, and the pointer stays over it
- **THEN** the row has the background of a row under the pointer before, during and after the press, and the rectangles of all rows stay the same

#### Scenario: A press over a terminal

- **WHEN** modes 1000 and 1006 are set, and the user presses and releases the right button in column 2 of row 5, and then the left button with Control held
- **THEN** the program gets `CSI < 2;2;5 M` and `CSI < 2;2;5 m`, and then `CSI < 16;2;5 M` and `CSI < 16;2;5 m`, and no command for a secondary click runs

#### Scenario: A press over a terminal whose program did not ask for the mouse

- **GIVEN** a terminal in a node with a command for a secondary click, whose program did not ask for the mouse
- **WHEN** the user presses and releases the right button over a word of the terminal, and then drags over that word with the left button and Control held
- **THEN** the first selects nothing and opens the menu for the text, the second selects the word, the program gets no byte, and the command does not run
