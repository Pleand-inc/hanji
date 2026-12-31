## ADDED Requirements

### Requirement: The text of a terminal stands apart from its sides

The cells of a terminal begin the points of the option `:window-padding-x` right of the left edge of its place, and end at least as many points left of its right edge. The columns that fit are those between the two. This holds for the terminal of an agent, for that of a drawer and for the quick terminal. Where fewer than 20 columns would fit so, that terminal has no margin, also where the app chose the place for 20 columns. Nothing is drawn in the margin, so that it has the background of the terminal, and a press or the pointer in it counts for the nearest cell. The rows begin at the upper edge of the place.

#### Scenario: A tab beside the list

- **GIVEN** the default configuration, and a cell that is 8 points wide
- **WHEN** a tab with an open drawer stands beside the list of 240 points in a window that is 1,000 points wide
- **THEN** the first letters of the agent and of the drawer stand 248 points from the left edge of the window, in the first row at the upper edge of their places
- **AND** the holder is told 93 columns for each of the two
- **AND** a row of the agent with a coloured background in all its columns has that colour from 248 to 992 points, and the background of the terminal beside it

#### Scenario: The quick terminal

- **WHEN** the quick terminal is shown with the default configuration, 600 points wide, and a cell is 10 points wide
- **THEN** its first letter stands 8 points right of its left edge, at its upper edge
- **AND** the holder is told 58 columns for it

#### Scenario: Another margin

- **WHEN** the file of lines gets `set window-padding-x 20` while a tab is shown, and later `set window-padding-x 0`
- **THEN** the text moves to 20 points from the left edge of its place and then to the edge, without a restart, and the holder is told the columns that fit each time

#### Scenario: A text is marked from the margin

- **WHEN** the person presses in the left margin beside the third row and drags to its fifth letter
- **THEN** the first five letters of the third row are selected

#### Scenario: The pointer in the right margin

- **GIVEN** a row whose last column holds the end of a link
- **WHEN** the pointer stands in the right margin beside that row while Command is held
- **THEN** the link is underlined, as when the pointer stands on its last letter

#### Scenario: A narrow terminal

- **GIVEN** the default configuration, and a cell that is 8 points wide
- **WHEN** the place of a terminal is 170 points wide, and later 176
- **THEN** its text begins at the left edge of the place with 21 columns at first, and 8 points right of it with 20 columns later
