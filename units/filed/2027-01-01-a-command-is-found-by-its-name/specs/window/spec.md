## MODIFIED Requirements

### Requirement: A key goes to one place

A pressed key goes to the first of these that takes it, and to no other:

1. a drag of a tab that goes on, which takes Escape alone;
2. an open menu of a command, an open question or an open text field of the app, of which the field of the find bar takes the keys that the spec `finding` names, and that of the command palette those that the spec `command-palette` names;
3. a binding of the configuration that holds in every app;
4. the first start, which leaves a key with Command to the menu, takes every other key, and does something for Return and for the keys of the spec `moving-by-keys` alone;
5. a binding of the configuration;
6. the menu, when Command is held;
7. the open settings, which take every key that is left and do something for Escape and for the keys of the spec `moving-by-keys` alone, and the open find bar, which does nothing with it;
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

### Requirement: A menu item brings back the window that it puts something into

While no part of the window can be seen, as when it is closed or minimised, an item that puts something into it shows the window again and then does its act. These items are `새 탭`, `다른 폴더에서 새 탭…`, `설정…`, `Claude에게 설정 맡기기`, `컴퓨터 선택`, `붙여넣기`, `찾기` and `명령 찾기`. `설정…` then opens the settings, also when they were open in the window before. Every other item leaves the window as it is.

#### Scenario: A new tab without a window

- **GIVEN** a window that was closed on macOS, while hanji is the active app
- **WHEN** the user chooses `새 탭`, and in another case `다른 폴더에서 새 탭…`
- **THEN** the window is shown again, with a new tab in the first case, and with the menu of the folders in the second

#### Scenario: The other items that put something into the window

- **GIVEN** a closed window that showed a tab
- **WHEN** the user chooses `설정…`, and in other cases `Claude에게 설정 맡기기`, `컴퓨터 선택`, `붙여넣기`, `찾기` or `명령 찾기`
- **THEN** the window is shown again each time

#### Scenario: The settings were open

- **GIVEN** a window that was closed while the settings were open in it
- **WHEN** the user chooses `설정…`
- **THEN** the window is shown again with the settings open

#### Scenario: An item that needs no window

- **GIVEN** a closed window that showed a tab
- **WHEN** the user chooses `글자 크게`, `복사` or `기본 설정 사용`
- **THEN** the window stays closed

### Requirement: The menu holds what the app does itself

The menu of the app consists of the menus `hanji`, `탭`, `편집`, `보기` and `윈도우`. `탭` holds commands of the configuration, as its own requirement says. The others hold an item for quitting, opening the settings, opening the file of the configuration, asking an agent for the settings, copying, pasting, finding, each change of the size of the text, minimising the window and closing it. The items of the settings are in `hanji`: `설정…`, `설정 파일 열기` and `Claude에게 설정 맡기기`. The item for finding is `찾기` in `편집`. The item `명령 찾기` in `보기` runs the command `open-command-palette` of the configuration in force and shows the key that `key-of` of the spec `lisp` gives for it. The items for the size of the text are in `보기` too: `글자 크게`, `글자 작게` and `글자 크기 되돌리기`, which gives the text the described size. The keys are `cmd+,` for the settings, `cmd+f` for finding, and `cmd+=`, `cmd+-` and `cmd+0` for the size, unless the configuration binds them. While the settings are open or the first start stands, an item that sends something to a terminal or reads from one, such as `붙여넣기` and `복사`, does nothing. Over open settings `찾기` is the exception: it closes the settings and opens the find bar over the terminal that had the keyboard before them, and without such a terminal the settings stay and nothing opens.

#### Scenario: The items are read

- **WHEN** the user opens the menus of the app
- **THEN** the menus are `hanji`, `탭`, `편집`, `보기` and `윈도우`, and they hold an item for quitting, copying, pasting, making the text larger, making it smaller, giving it the described size, minimising the window and closing it

#### Scenario: The items for the settings and for finding

- **WHEN** the configuration binds neither `cmd+,` nor `cmd+f`, and the user opens the menus `hanji` and `편집`
- **THEN** the first holds `설정…` with Command-comma, and `설정 파일 열기` and `Claude에게 설정 맡기기` without a key, and the second `찾기` with Command-F

#### Scenario: The item for finding a command

- **WHEN** the user opens `보기` without a configuration, in another case with one that binds `cmd+k` to `open-command-palette` after the default key, and in both chooses `명령 찾기`, and in a third with one that defines `open-command-palette` anew with a function that opens a tab
- **THEN** the item shows Command-Shift-P in the first case and Command-K in the second, and the command palette opens, and in the third case a tab is opened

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
