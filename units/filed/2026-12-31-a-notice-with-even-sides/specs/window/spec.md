## MODIFIED Requirements

### Requirement: A notice stands in a box at the top of the terminals

A notice stands in a box of its own in the middle of the place of the terminals, 8 points below its upper edge, or 8 points below the find bar when that stands there. The box is as wide as its widest line needs, with 8 points or more of its colour on each side of that line. The width that words need is reckoned from the kinds of their letters, and gives no letter of ASCII and no syllable of Hangul less than it is drawn with. Each line stands in the middle of the width of the box. Words that need more than 480 points, or more than the place gives, go on in a further line, and are cut with `…` only where one word alone is too wide. The box has the colour of the text of the terminals, and its words have the colour of their background, in the font of the app. When the description of the window places no terminal, the whole window is that place.

#### Scenario: A short sentence beside the list

- **WHEN** the notice `복사하지 못했어요` appears in a window that is 1,200 points wide and shows the list beside a tab
- **THEN** the box stands in the middle between the list and the right edge of the window, 8 points below its upper edge
- **AND** it shows these words whole, with as much room before them as after them, between 8 and 30 points
- **AND** it has the colour of the text of the terminals, and shows the words in the colour of their background and in the font of the app

#### Scenario: The buttons under the list

- **GIVEN** a window with the default configuration and a tab whose agent has ended
- **WHEN** a notice appears
- **THEN** the two buttons under the list and the box that tells of the end are drawn whole

#### Scenario: A long sentence

- **WHEN** a notice says `명령을 찾지 못했어요: claude. 설치하거나 설정 파일에서 새 탭의 명령을 바꿔 주세요` in a window that is 480 points wide
- **THEN** its words are read whole, in more than one line

#### Scenario: A long sentence in a wide window

- **WHEN** a notice whose words need 700 points in one line appears in a window that is 1,200 points wide
- **THEN** its words stand in two lines, neither of them wider than 480 points
- **AND** the middle of each line is the middle of the box, and the longer one has between 8 and 30 points on each side

#### Scenario: A long sentence in one line

- **WHEN** the notice `폴더를 열 수 없어요: ~/work/gone. 설정에서 새 탭의 폴더를 바꿔 주세요` appears in a window that is 1,200 points wide
- **THEN** it is read whole in one line, with as much room before it as after it, between 8 and 30 points

#### Scenario: A word of the widest letters

- **WHEN** a notice holds the name of a folder of 20 letters `W`
- **THEN** the name is read whole

#### Scenario: A word that is wider than the box

- **WHEN** a notice holds the path of a folder that needs 600 points, and words after it
- **THEN** the path stands in a line of its own that closes with `…`, and the words after it are read whole in the next line

#### Scenario: The find bar is open

- **WHEN** the find bar stands over the first rows of the terminal, and a notice appears
- **THEN** the box stands 8 points below the find bar, and the text of the find bar can be read

#### Scenario: A window without a terminal

- **WHEN** the description of the window places no terminal, and a notice appears
- **THEN** the box stands in the middle of the width of the window, 8 points below its upper edge
