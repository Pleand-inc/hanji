## MODIFIED Requirements

### Requirement: A menu of a command is a menu of macOS

A menu that a command opens is one of macOS. It opens at the pointer when the command came from a click, and else at the upper left corner of the terminals.

#### Scenario: A menu that does not fit into the window

- **WHEN** a command opens a menu with more items than fit between the pointer and the lower edge of the window
- **THEN** macOS draws the menu past the edge of the window, VoiceOver reads its items as those of a menu, and the window draws no node for it

#### Scenario: A menu of a click

- **WHEN** a secondary click on a row, or a click on the button `폴더…`, runs a command that opens a menu
- **THEN** the menu stands at the pointer

#### Scenario: A menu of a key or of VoiceOver

- **WHEN** a key, or VoiceOver on a row that is not under the pointer, runs a command that opens a menu
- **THEN** the menu stands at the upper left corner of the terminals

### Requirement: A notice stands in a box at the top of the terminals

A notice stands in a box of its own in the middle of the place of the terminals, 8 points below its upper edge, or 8 points below the find bar when that stands there. The box is as wide as its words need. Words that need more than 480 points, or more than the place gives, go on in a further line, and are cut with `…` only where one word alone is too wide. The box has the colour of the text of the terminals, and its words have the colour of their background, in the font of the app. When the description of the window places no terminal, the whole window is that place.

#### Scenario: A short sentence beside the list

- **WHEN** the notice `복사하지 못했어요` appears in a window that is 1,200 points wide and shows the list beside a tab
- **THEN** the box stands in the middle between the list and the right edge of the window, 8 points below its upper edge
- **AND** it is as wide as these words with 14 points on each side, has the colour of the text of the terminals, and shows the words in the colour of their background and in the font of the app

#### Scenario: The buttons under the list

- **GIVEN** a window with the default configuration and a tab whose agent has ended
- **WHEN** a notice appears
- **THEN** the buttons `새 탭` and `폴더…` under the list and the box that tells of the end are drawn whole

#### Scenario: A long sentence

- **WHEN** a notice says `명령을 찾지 못했어요: claude. 설치하거나 설정 파일에서 새 탭의 명령을 바꿔 주세요` in a window that is 480 points wide
- **THEN** its words are read whole, in more than one line

#### Scenario: A long sentence in a wide window

- **WHEN** a notice whose words need 700 points in one line appears in a window that is 1,200 points wide
- **THEN** its words stand in two lines, neither of them wider than 480 points

#### Scenario: A word that is wider than the box

- **WHEN** a notice holds the path of a folder that needs 600 points, and words after it
- **THEN** the path stands in a line of its own that closes with `…`, and the words after it are read whole in the next line

#### Scenario: The find bar is open

- **WHEN** the find bar stands over the first rows of the terminal, and a notice appears
- **THEN** the box stands 8 points below the find bar, and the text of the find bar can be read

#### Scenario: A window without a terminal

- **WHEN** the description of the window places no terminal, and a notice appears
- **THEN** the box stands in the middle of the width of the window, 8 points below its upper edge
