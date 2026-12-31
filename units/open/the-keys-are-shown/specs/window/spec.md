## ADDED Requirements

### Requirement: A button of a question names the key that presses it

A question of the app shows behind the title of each button the key that does what the button does: `⌘↩` behind `닫기` and `붙여넣기`, and `esc` behind `취소` and `계속 입력`. On Windows they are `Ctrl+Shift+Enter` and `Esc`. In a window that is too narrow for the buttons with their keys, the buttons show their titles alone. The accessible name of a button is its title without the key.

#### Scenario: The question before closing

- **WHEN** the app asks whether to close a tab, and the user presses the key behind `닫기`, and in another case the one behind `취소`
- **THEN** the buttons show `닫기 ⌘↩` and `취소 esc` on macOS, and `닫기 Ctrl+Shift+Enter` and `취소 Esc` on Windows
- **AND** the first key closes the tab and the second leaves it, and the accessible names of the buttons are `닫기` and `취소`

#### Scenario: The question on several lines

- **WHEN** the app asks whether to paste three lines
- **THEN** the buttons show `붙여넣기 ⌘↩` and `취소 esc` on macOS, and `붙여넣기 Ctrl+Shift+Enter` and `취소 Esc` on Windows

#### Scenario: Input that was dropped

- **WHEN** the app says that input was dropped while the connection was cut, and the user presses Escape
- **THEN** the button showed `계속 입력 esc` on macOS and `계속 입력 Esc` on Windows, and the question is closed

#### Scenario: A narrow quick terminal

- **WHEN** a quick terminal that is 236 points wide asks whether to paste three lines
- **THEN** the buttons show `붙여넣기` and `취소`, both whole in the window

### Requirement: The menu `탭` runs the commands for tabs

The menu `탭` holds the items of the table, in its order. An item runs its command as a key does that is bound to it: the command of the configuration in force, also when the person defined it anew.

| Item | Command |
| --- | --- |
| `새 탭` | `new-tab` |
| `다른 폴더에서 새 탭…` | `open-folders` |
| a line | |
| `이전 탭` | `select-tab-before` |
| `다음 탭` | `select-tab-after` |
| `확인할 다음 탭` | `select-tab-to-check` |
| a line | |
| `서랍 열기`, and `서랍 닫기` while the drawer of the shown tab is open | `toggle-drawer` |
| `이름 바꾸기` | `rename-tab` |
| a line | |
| `닫기` | `close-tab` |

An item is off, which means that it is grey and does nothing, while a key that is bound to its command would not run it, because a question, a panel or a field for a name is open. The items from `이전 탭` to `이름 바꾸기` are off too while the window shows no tab. While no part of the window can be seen, as when it is closed, only `새 탭` and `다른 폴더에서 새 탭…` are on.

#### Scenario: The items are read

- **GIVEN** a window with the default configuration that shows a tab with a closed drawer
- **WHEN** the user opens the menu `탭`
- **THEN** it holds, with a line where the table has one, `새 탭` with Command-T, `다른 폴더에서 새 탭…` with Command-O, `이전 탭` with Command-Shift-[, `다음 탭` with Command-Shift-], `확인할 다음 탭` with Command-Shift-U, `서랍 열기` with Command-J, `이름 바꾸기` with Command-Shift-R and `닫기` with Command-W, and none is off

#### Scenario: Each item is chosen

- **WHEN** the user chooses an item of the menu `탭`, and in another case presses the key that it shows
- **THEN** both do the same

#### Scenario: The drawer is open

- **GIVEN** a shown tab whose drawer is open
- **WHEN** the user opens the menu, and chooses `서랍 닫기`
- **THEN** the drawer is closed, and the menu holds `서랍 열기` in the place of that item

#### Scenario: The person defined a command anew

- **WHEN** the `init.scm` of the person defines `new-tab` with a function that opens the tab in `~/shop`, and the user chooses `새 탭`
- **THEN** a tab opens in `~/shop`

#### Scenario: Another configuration comes into force

- **GIVEN** an `init.scm` of the person that defines `new-tab` anew for `~/shop` and binds Command-N to it
- **WHEN** the user chooses `기본 설정 사용`, and then `새 탭`
- **THEN** `새 탭` showed Command-T, and the tab opens in the home folder

#### Scenario: The window is closed

- **GIVEN** a window that showed a tab and was closed on macOS, while hanji is the active app
- **WHEN** the user opens the menu, or presses Command-W
- **THEN** `새 탭` and `다른 폴더에서 새 탭…` are on, the other items are off, and no tab closes

#### Scenario: The window shows no tab

- **WHEN** the window shows no tab, and the user opens the menu
- **THEN** `이전 탭`, `다음 탭`, `확인할 다음 탭`, `서랍 열기` and `이름 바꾸기` are off, and `새 탭`, `다른 폴더에서 새 탭…` and `닫기` are not

#### Scenario: The quick terminal has the keyboard

- **WHEN** the quick terminal has the keyboard, and the user chooses `새 탭`, and in another case `닫기`
- **THEN** the first shows the notice that the key of a new tab shows there and opens no tab, and the second hides the quick terminal
- **AND** the items from `이전 탭` to `이름 바꾸기` are off

#### Scenario: The keys are taken

- **WHEN** the app asks whether to close a tab, and in other cases the list of computers is open or the name of a tab is edited
- **THEN** each item of the menu `탭` is off, and the choice of one that was made before the app turned it off does nothing

#### Scenario: The settings are open

- **GIVEN** open settings in a window with a tab
- **WHEN** the user chooses `닫기` in the menu `탭`
- **THEN** the settings are closed, and the tab stays

### Requirement: A menu item brings back the window that it puts something into

While no part of the window can be seen, as when it is closed or minimised, an item that puts something into it shows the window again and then does its act. These items are `새 탭`, `다른 폴더에서 새 탭…`, `설정…`, `에이전트에게 설정 맡기기`, `컴퓨터 선택`, `붙여넣기` and `찾기`. `설정…` then opens the settings, also when they were open in the window before. Every other item leaves the window as it is.

#### Scenario: A new tab without a window

- **GIVEN** a window that was closed on macOS, while hanji is the active app
- **WHEN** the user chooses `새 탭`, and in another case `다른 폴더에서 새 탭…`
- **THEN** the window is shown again, with a new tab in the first case, and with the menu of the folders in the second

#### Scenario: The other items that put something into the window

- **GIVEN** a closed window that showed a tab
- **WHEN** the user chooses `설정…`, and in other cases `에이전트에게 설정 맡기기`, `컴퓨터 선택`, `붙여넣기` or `찾기`
- **THEN** the window is shown again each time

#### Scenario: The settings were open

- **GIVEN** a window that was closed while the settings were open in it
- **WHEN** the user chooses `설정…`
- **THEN** the window is shown again with the settings open

#### Scenario: An item that needs no window

- **GIVEN** a closed window that showed a tab
- **WHEN** the user chooses `글자 크게`, `복사` or `기본 설정 사용`
- **THEN** the window stays closed

## MODIFIED Requirements

### Requirement: The menu holds what the app does itself

The menu of the app consists of the menus `hanji`, `탭`, `편집`, `보기` and `윈도우`. `탭` holds commands of the configuration, as its own requirement says. The others hold an item for quitting, opening the settings, opening the file of the configuration, asking an agent for the settings, copying, pasting, finding, each change of the size of the text, minimising the window and closing it. The items of the settings are in `hanji`: `설정…`, `설정 파일 열기` and `에이전트에게 설정 맡기기`. The item for finding is `찾기` in `편집`. The items for the size of the text are in `보기`: `글자 크게`, `글자 작게` and `글자 크기 되돌리기`, which gives the text the described size. The keys are `cmd+,` for the settings, `cmd+f` for finding, and `cmd+=`, `cmd+-` and `cmd+0` for the size, unless the configuration binds them. While the settings are open, an item that sends something to a terminal or reads from one, such as `붙여넣기` and `복사`, does nothing. `찾기` is the exception: it closes the settings and opens the find bar over the terminal that had the keyboard before them, and without such a terminal the settings stay and nothing opens.

#### Scenario: The items are read

- **WHEN** the user opens the menus of the app
- **THEN** the menus are `hanji`, `탭`, `편집`, `보기` and `윈도우`, and they hold an item for quitting, copying, pasting, making the text larger, making it smaller, giving it the described size, minimising the window and closing it

#### Scenario: The items for the settings and for finding

- **WHEN** the configuration binds neither `cmd+,` nor `cmd+f`, and the user opens the menus `hanji` and `편집`
- **THEN** the first holds `설정…` with Command-comma, and `설정 파일 열기` and `에이전트에게 설정 맡기기` without a key, and the second `찾기` with Command-F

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

### Requirement: A menu item names the key that runs it

An item of the menu shows a key only when that key does what the item does. A key that the configuration binds runs a command and no item, so no item of `hanji`, `편집`, `보기` and `윈도우` shows it, whatever the command does. An item of `탭` shows the key that the configuration binds to its command, given without a value. Of several such keys it shows the first one that a menu can write, and looks for it in the `init.scm` of the person, then in the file of lines, then in the default configuration. A menu can write a letter, a digit, a sign and the space bar, with the keys that are held. It cannot write another key, such as F5 or the up arrow, nor on Windows a key that has no keys there, such as `cmd+opt+n`. An item without a key that a menu can write shows none.

#### Scenario: The key runs the item

- **WHEN** the configuration does not bind Command-C
- **THEN** the item `복사` shows Command-C

#### Scenario: The configuration takes a key

- **WHEN** the configuration binds Command-C to an action of its own
- **THEN** the item `복사` shows no key, and a click on it still copies

#### Scenario: The configuration binds another key to copying

- **WHEN** the configuration binds Command-Shift-C to a command that copies, and does not bind Command-C
- **THEN** the item `복사` shows Command-C alone

#### Scenario: The person binds another key to a command for tabs

- **WHEN** the `init.scm` of the person binds Command-N to `new-tab`, and the default configuration binds Command-T to it
- **THEN** the item `새 탭` shows Command-N

#### Scenario: Several keys of one command

- **WHEN** the `init.scm` of the person binds Command-I and then Command-E to `new-tab`, and the file of lines binds Command-N to it
- **THEN** the item `새 탭` shows Command-I, and without that `init.scm` it shows Command-N

#### Scenario: The key of an item for tabs is pressed

- **WHEN** the item `새 탭` shows Command-T, and the user presses it
- **THEN** one tab opens

#### Scenario: The configuration takes keys of each menu

- **WHEN** the configuration binds `cmd+,`, `cmd+=` and `cmd+m` to commands of its own
- **THEN** `설정…`, `글자 크게` and `윈도우 최소화` show no key

#### Scenario: The key of a command for tabs is taken

- **WHEN** the `init.scm` of the person binds Command-T to `select-tab-at` with the value 1, and Command-E to `close-tab` with the value 3
- **THEN** the item `새 탭` shows no key and still opens a tab, and the item `닫기` shows Command-W

#### Scenario: The keys that a menu can write

- **WHEN** the `init.scm` of the person binds `cmd+9`, and in other cases `ctrl+space` or `cmd+;`, to `new-tab`
- **THEN** the item `새 탭` shows that key

#### Scenario: A key that a menu cannot write

- **WHEN** the `init.scm` of the person binds F5, and in another case `cmd+up`, to `select-tab-after`
- **THEN** the item `다음 탭` shows Command-Shift-], and F5 shows the tab after
- **AND** when the `init.scm` also takes Command-Shift-] away, the item shows no key

#### Scenario: A key without keys on Windows

- **WHEN** hanji runs on Windows, and the `init.scm` of the person binds `cmd+opt+n` or `cmd+ctrl+n` to `new-tab`
- **THEN** the item `새 탭` shows `Ctrl+Shift+T`
