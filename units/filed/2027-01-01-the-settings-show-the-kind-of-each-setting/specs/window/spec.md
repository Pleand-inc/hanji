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
- **THEN** the line `새 탭` and the button `▾` over the tabs, the line `설정` under them and the box that tells of the end are drawn whole

#### Scenario: A long sentence

- **WHEN** a notice says `명령을 찾지 못했어요: claude. 설치하거나 설정 파일에서 새 탭의 명령을 바꿔 주세요` in a window that is 480 points wide
- **THEN** its words are read whole, in more than one line

#### Scenario: A long sentence in a wide window

- **WHEN** a notice whose words need 700 points in one line appears in a window that is 1,200 points wide
- **THEN** its words stand in two lines, neither of them wider than 480 points
- **AND** the middle of each line is the middle of the box, and the longer one has between 8 and 30 points on each side

#### Scenario: A long sentence in one line

- **WHEN** the notice `폴더를 열 수 없어요: ~/work/gone. 설정에서 시작 폴더를 바꿔 주세요` appears in a window that is 1,200 points wide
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

### Requirement: The menu holds what the app does itself

The menu of the app consists of the menus `hanji`, `탭`, `편집`, `보기` and `윈도우`. `탭` holds commands of the configuration, as its own requirement says. The others hold an item for quitting, opening the settings, opening the file of the configuration, asking an agent for the settings, copying, pasting, finding, each change of the size of the text, minimising the window and closing it. The items of the settings are in `hanji`: `설정…`, `설정 파일 열기` and `Claude에게 설정 맡기기`. The item for finding is `찾기` in `편집`. The items for the size of the text are in `보기`: `글자 크게`, `글자 작게` and `글자 크기 되돌리기`, which gives the text the described size. The keys are `cmd+,` for the settings, `cmd+f` for finding, and `cmd+=`, `cmd+-` and `cmd+0` for the size, unless the configuration binds them. While the settings are open or the first start stands, an item that sends something to a terminal or reads from one, such as `붙여넣기` and `복사`, does nothing. Over open settings `찾기` is the exception: it closes the settings and opens the find bar over the terminal that had the keyboard before them, and without such a terminal the settings stay and nothing opens.

#### Scenario: The items are read

- **WHEN** the user opens the menus of the app
- **THEN** the menus are `hanji`, `탭`, `편집`, `보기` and `윈도우`, and they hold an item for quitting, copying, pasting, making the text larger, making it smaller, giving it the described size, minimising the window and closing it

#### Scenario: The items for the settings and for finding

- **WHEN** the configuration binds neither `cmd+,` nor `cmd+f`, and the user opens the menus `hanji` and `편집`
- **THEN** the first holds `설정…` with Command-comma, and `설정 파일 열기` and `Claude에게 설정 맡기기` without a key, and the second `찾기` with Command-F

#### Scenario: The items for the size of the text

- **WHEN** the configuration binds none of `cmd+=`, `cmd+-` and `cmd+0`, the description gives 14 points, and the user opens `보기`
- **THEN** it holds `글자 크게` with Command-=, `글자 작게` with Command-- and `글자 크기 되돌리기` with Command-0
- **AND** choosing `글자 크게` twice, `글자 작게` once and `글자 크기 되돌리기` once gives the text 15, 16, 15 and 14 points

#### Scenario: The configuration binds the keys of the items

- **WHEN** the configuration binds `cmd+,`, `cmd+f`, `cmd+=`, `cmd+-` and `cmd+0` to commands of its own, and the user opens the menus and then presses each of the five
- **THEN** `설정…`, `찾기` and the three items for the size of the text show no key, and each press runs the command of the configuration and no item

#### Scenario: Copying and pasting while the settings are open

- **GIVEN** a terminal with a selection, over which the settings were opened, and a clipboard that holds `ls`
- **WHEN** the user presses `cmd+c` and `cmd+v`, and then chooses `복사` and `붙여넣기` in the menu
- **THEN** the clipboard still holds `ls`, no program gets a byte, and the settings stay open

#### Scenario: Finding while the settings are open

- **GIVEN** open settings beside a tab whose open drawer had the keyboard before them
- **WHEN** the user chooses `찾기`, or presses `cmd+f`
- **THEN** the settings are closed, and the find bar is open over the drawer

#### Scenario: Finding while the settings are open without a tab

- **GIVEN** open settings in a window without a tab
- **WHEN** the user chooses `찾기`, or presses `cmd+f`
- **THEN** the settings stay open, and no find bar opens

#### Scenario: Copying, pasting and finding under the first start

- **GIVEN** a holder with one tab, a window that shows the first start, and a clipboard that holds `ls`
- **WHEN** the user presses `cmd+v`, `cmd+c` and `cmd+f`, chooses the three items in the menu, and then presses Return
- **THEN** no program gets a byte, the clipboard still holds `ls`, no find bar opens, and Return does what `시작` does

### Requirement: A menu item brings back the window that it puts something into

While no part of the window can be seen, as when it is closed or minimised, an item that puts something into it shows the window again and then does its act. These items are `새 탭`, `다른 폴더에서 새 탭…`, `설정…`, `Claude에게 설정 맡기기`, `컴퓨터 선택`, `붙여넣기` and `찾기`. `설정…` then opens the settings, also when they were open in the window before. Every other item leaves the window as it is.

#### Scenario: A new tab without a window

- **GIVEN** a window that was closed on macOS, while hanji is the active app
- **WHEN** the user chooses `새 탭`, and in another case `다른 폴더에서 새 탭…`
- **THEN** the window is shown again, with a new tab in the first case, and with the menu of the folders in the second

#### Scenario: The other items that put something into the window

- **GIVEN** a closed window that showed a tab
- **WHEN** the user chooses `설정…`, and in other cases `Claude에게 설정 맡기기`, `컴퓨터 선택`, `붙여넣기` or `찾기`
- **THEN** the window is shown again each time

#### Scenario: The settings were open

- **GIVEN** a window that was closed while the settings were open in it
- **WHEN** the user chooses `설정…`
- **THEN** the window is shown again with the settings open

#### Scenario: An item that needs no window

- **GIVEN** a closed window that showed a tab
- **WHEN** the user chooses `글자 크게`, `복사` or `기본 설정 사용`
- **THEN** the window stays closed
