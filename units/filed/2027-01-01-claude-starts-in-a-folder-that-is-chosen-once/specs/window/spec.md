## MODIFIED Requirements

### Requirement: A notice leaves open settings and an open panel usable

While the settings or the panel for other computers is open, a notice stands 8 points above the lower edge of the place of the terminals, whichever side it had before. While the first start stands, it stands 8 points above the lower edge of the window, and covers what lies there until it goes or is clicked away. After they are closed, it stands on its own side again.

#### Scenario: A choice that cannot be saved

- **WHEN** the settings are open in a narrow window, and a choice cannot be saved
- **THEN** the notice stands at the lower edge, and the title of the settings and the button `닫기` can be read and pressed

#### Scenario: The panel for other computers opens under a notice

- **GIVEN** a notice at the top that says that the tabs cannot be saved
- **WHEN** the person opens the panel for other computers, and closes it later
- **THEN** the notice stands at the lower edge while the panel is open, and at the top after that

#### Scenario: A notice over the first start

- **WHEN** the first start stands in a window of 960 by 800 points, and a notice comes
- **THEN** the notice stands 8 points above the lower edge of the window, and the title, the folders and `시작` can be read and pressed

#### Scenario: A notice over the first start in a low window

- **WHEN** a notice stands over the first start in a window of 480 by 320 points, whose wheel was turned to the end, and the person clicks the notice and then `시작`
- **THEN** the notice is gone after the first click, and the second does what `시작` does

### Requirement: A key goes to one place

A pressed key goes to the first of these that takes it, and to no other:

1. a drag of a tab that goes on, which takes Escape alone;
2. an open menu of a command, an open question or an open text field of the app, of which the field of the find bar takes the keys that the spec `finding` names;
3. a binding of the configuration that holds in every app;
4. the first start, which leaves a key with Command to the menu, takes every other key, and does something for Return alone;
5. a binding of the configuration;
6. the menu, when Command is held;
7. the open settings, which take every key that is left and do something for Escape alone, and the open find bar, which does nothing with it;
8. the program, when Control is held;
9. the input method, except for a key with Option that stands for Alt while no composition is open;
10. the program.

On macOS the key that the person gave to the service of hanji comes before all of these, as the spec `quick-terminal` says.

A key with Command that nothing takes does nothing, and no program gets a key with Command.

#### Scenario: A question is open

- **WHEN** the app asks whether to paste several lines, and the user presses Escape
- **THEN** the question closes as if `취소` was pressed, and the program gets nothing

#### Scenario: A text field is open

- **WHEN** the field for the name of a tab is open, and the user presses `a`
- **THEN** the field takes the `a`, and no program gets it

#### Scenario: The configuration binds a key that the field uses

- **WHEN** the configuration binds Option with the left arrow, and the user presses it in the field for the name of a tab
- **THEN** the cursor of the field goes back by a word, and the command does not run

#### Scenario: The configuration binds a key of the menu

- **WHEN** the configuration binds Command-C to an action of its own, and the user presses it
- **THEN** that action runs, and nothing is copied

#### Scenario: The configuration binds keys of the program and of the input method

- **WHEN** the configuration binds Control-G and Option-Return, and the user presses the first, and the second while the composition is `한`
- **THEN** the command of each runs, the program gets `한` and neither key, and no choice of Hanja opens

#### Scenario: The menu takes a key

- **WHEN** Command-C is not bound by the configuration, and the user presses it with a selection
- **THEN** the selection is copied, and the program gets nothing

#### Scenario: A Command key that nothing is bound to

- **WHEN** the user presses Command-U, which neither the configuration nor the menu knows, while the program uses the kitty keyboard protocol
- **THEN** the program gets no byte

#### Scenario: Control goes past the input method

- **WHEN** the input source is Korean and the user presses Control-C
- **THEN** the program gets Control-C, and the input method gets no key

#### Scenario: Option goes past the input method

- **WHEN** Option stands for Alt, the input source is Korean, no composition is open, and the user presses Option-B
- **THEN** the program gets the key, and the input method gets none

#### Scenario: The input method takes a key

- **WHEN** the input source is Korean and the user presses the key `ㅎ`
- **THEN** a composition begins, and the program gets nothing

#### Scenario: The input method leaves a key

- **WHEN** no composition is open and the user presses the up arrow
- **THEN** the program gets the up arrow once

#### Scenario: The settings are open

- **WHEN** the settings are open, and the user presses `a`, Control-C, Return and the key `ㅎ`, and then `cmd+t`
- **THEN** no program gets a byte and no composition begins for the first four, and `cmd+t` opens a tab

#### Scenario: Escape while the settings are open

- **WHEN** the settings are open, and the user presses Escape
- **THEN** the settings close, and no program gets a byte

#### Scenario: Keys under the first start

- **GIVEN** a holder with one tab, and a window that shows the first start
- **WHEN** the user presses `a`, Control-C, Escape, the key `ㅎ`, `cmd+t` and `cmd+o`, and then `cmd+,`
- **THEN** nothing happens for the first six: no program gets a byte, no composition begins, no tab and no menu opens, and the first start stands. `cmd+,` opens the settings

#### Scenario: Return under the first start

- **WHEN** the first start stands, and the user presses Return with Shift held, and then Return alone
- **THEN** the first does nothing, and the second does what `시작` does

#### Scenario: The key of the quick terminal under the first start

- **WHEN** the first start stands, and the user presses the key that the configuration binds to the quick terminal in every app
- **THEN** the quick terminal is shown

#### Scenario: Keys during a drag

- **WHEN** the user drags a row while the settings are open and presses Escape, and in another drag beside a terminal with the keyboard presses `a` and then Escape
- **THEN** each Escape ends the drag, the settings stay open after the first, and the program of the terminal gets the `a` and no byte for Escape

#### Scenario: The find bar is open

- **WHEN** the find bar is open, and the user presses `a` and then Control-C
- **THEN** the field of the find bar holds `a`, nothing happens for Control-C, and no program gets a byte

### Requirement: The menu holds what the app does itself

The menu of the app consists of the menus `hanji`, `탭`, `편집`, `보기` and `윈도우`. `탭` holds commands of the configuration, as its own requirement says. The others hold an item for quitting, opening the settings, opening the file of the configuration, asking an agent for the settings, copying, pasting, finding, each change of the size of the text, minimising the window and closing it. The items of the settings are in `hanji`: `설정…`, `설정 파일 열기` and `에이전트에게 설정 맡기기`. The item for finding is `찾기` in `편집`. The items for the size of the text are in `보기`: `글자 크게`, `글자 작게` and `글자 크기 되돌리기`, which gives the text the described size. The keys are `cmd+,` for the settings, `cmd+f` for finding, and `cmd+=`, `cmd+-` and `cmd+0` for the size, unless the configuration binds them. While the settings are open or the first start stands, an item that sends something to a terminal or reads from one, such as `붙여넣기` and `복사`, does nothing. Over open settings `찾기` is the exception: it closes the settings and opens the find bar over the terminal that had the keyboard before them, and without such a terminal the settings stay and nothing opens.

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

#### Scenario: Copying, pasting and finding under the first start

- **GIVEN** a holder with one tab, a window that shows the first start, and a clipboard that holds `ls`
- **WHEN** the user presses `cmd+v`, `cmd+c` and `cmd+f`, chooses the three items in the menu, and then presses Return
- **THEN** no program gets a byte, the clipboard still holds `ls`, no find bar opens, and Return does what `시작` does

### Requirement: A menu of a command is a menu of macOS

A menu that a command opens is one of macOS. It opens at the pointer when the command came from a click, and else at the upper left corner of the terminals.

#### Scenario: A menu that does not fit into the window

- **WHEN** a command opens a menu with more items than fit between the pointer and the lower edge of the window
- **THEN** macOS draws the menu past the edge of the window, VoiceOver reads its items as those of a menu, and the window draws no node for it

#### Scenario: A menu of a click

- **WHEN** a secondary click on a row, or a click on the button `▾`, runs a command that opens a menu
- **THEN** the menu stands at the pointer

#### Scenario: A menu of a key or of VoiceOver

- **WHEN** a key, or VoiceOver on a row that is not under the pointer, runs a command that opens a menu
- **THEN** the menu stands at the upper left corner of the terminals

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

An item is off, which means that it is grey and does nothing, while a key that is bound to its command would not run it, because a question, a panel or a field for a name is open or the first start stands. The items from `이전 탭` to `이름 바꾸기` are off too while the window shows no tab. While no part of the window can be seen, as when it is closed, only `새 탭` and `다른 폴더에서 새 탭…` are on, and none when the first start stood in it.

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

#### Scenario: The first start stands

- **WHEN** the first start stands, and the user opens the menu `탭`, and in another case closes the window first
- **THEN** each item is off

#### Scenario: The settings are open

- **GIVEN** open settings in a window with a tab
- **WHEN** the user chooses `닫기` in the menu `탭`
- **THEN** the settings are closed, and the tab stays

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

## ADDED Requirements

### Requirement: A text can end at the right edge of its place

The app draws a text with `:text-align :end` so that its words end at the right edge of its place. One that is longer than its place begins at the left edge and closes with an ellipsis, as every other text does.

#### Scenario: Words that fit at the right

- **WHEN** the text `⌘T` of 12 points with `:text-align :end` is drawn in a place 48 points wide
- **THEN** the drawn words end at most 1 point from the right edge of the place, and the room before them is empty

#### Scenario: Words that do not fit at the right

- **WHEN** the text `Ctrl+Shift+T` of 12 points is drawn in a place 48 points wide, once with `:text-align :end` and once without
- **THEN** both are drawn alike: they begin at the left edge, close with `…`, and leave no letter outside the place

### Requirement: A title in a menu of a command cannot be chosen

The title of an entry of `show-menu` stands in the menu as the title of a section on macOS, and on Windows as a grey item. No click and no key chooses it.

#### Scenario: A menu with a title

- **WHEN** a command opens a menu with the title `다른 폴더에서 새 탭` over one item, and the user clicks the title, and in another case presses the down arrow until the item is marked and then Return
- **THEN** the first runs no command, and the second runs the command of the item
- **AND** the title stands as the title of a section on macOS, and grey on Windows, where the down arrow marks it before the item and Return on it runs no command

### Requirement: Nothing under the first start is reached

While the first start stands, the mouse and VoiceOver reach its nodes, a notice and what the system draws, and nothing of the list, of the tab bar and of the terminals.

#### Scenario: A click where a row was

- **GIVEN** a holder with the tabs `로그인` and `결제`, a part `:window` of the person that places `(tab-bar)` too, and a window that shows the first start
- **WHEN** the user clicks where the row `결제` and where its tab of the bar stand without the first start, and turns the wheel where the terminal stands
- **THEN** nothing happens, and no program gets a byte

#### Scenario: A notice and the title bar over the first start

- **WHEN** a notice stands over the first start, and the user clicks the notice and then the button of the title bar that closes the window
- **THEN** the notice is gone, and the window is closed

#### Scenario: VoiceOver under the first start

- **WHEN** VoiceOver reads the window while the first start stands over two tabs
- **THEN** it reads the lines of the title, the sentence, each folder, `다른 폴더 고르기…` and `시작`, and no row of a tab and no terminal
