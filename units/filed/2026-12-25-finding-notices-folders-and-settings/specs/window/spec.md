# window

## ADDED Requirements

### Requirement: A secondary click runs the command that a node has for it

A press of the right button, or of the left button with Control held, over a node with a command for a secondary click runs that command at the press. Where such nodes lie inside each other, the command of the innermost one under the pointer runs, and no other. VoiceOver runs it when it is asked for the menu of the node. The node keeps its place and its colour. Over a terminal such a press belongs to the terminal, as the requirement `A program that asks for the mouse gets it` and those on the selection say.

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
- **THEN** the first selects nothing, the second selects the word, the program gets no byte, and the command does not run

### Requirement: A menu of a command is a menu of macOS

A menu that a command opens is one of macOS. It opens at the pointer when the command came from a click, and else at the upper left corner of the terminals.

#### Scenario: A menu that does not fit into the window

- **WHEN** a command opens a menu with more items than fit between the pointer and the lower edge of the window
- **THEN** macOS draws the menu past the edge of the window, VoiceOver reads its items as those of a menu, and the window draws no node for it

#### Scenario: A menu of a click

- **WHEN** a secondary click on a row, or a click on the button `열기`, runs a command that opens a menu
- **THEN** the menu stands at the pointer

#### Scenario: A menu of a key or of VoiceOver

- **WHEN** a key, or VoiceOver on a row that is not under the pointer, runs a command that opens a menu
- **THEN** the menu stands at the upper left corner of the terminals

### Requirement: An open menu takes the keys and holds up nothing else

While a menu of a command is open it takes the keys, and the programs, the list, the terminals and the calls of the spec `attention` go on.

#### Scenario: Keys under an open menu

- **WHEN** a menu is open, and the user presses `a`, the down arrow and Return
- **THEN** the arrow and Return choose an item of the menu, and no program gets a byte

#### Scenario: An agent prints under an open menu

- **WHEN** a menu is open for 10 s while the shown agent prints a line each second, and the agent of another tab begins to wait
- **THEN** each line is drawn, and the row of the other tab gets its mark, while the menu is open

#### Scenario: A tab begins to call under an open menu

- **GIVEN** a person who allows the notifications and the marks, and no tab that calls
- **WHEN** a menu is open for 10 s, and a tab that nobody looks at begins to call in that time
- **THEN** its notification is given and the mark in the Dock shows `1` while the menu is open

### Requirement: An open menu gives way to another holder and to a question

A menu of a command closes without a choice when the window changes to another holder, when an open question comes, and when a saved configuration comes into force. The folder panel that a command opened does the same.

#### Scenario: The window changes to another holder

- **WHEN** a menu is open, and the window changes to the holder of 회사 맥
- **THEN** the menu is closed, and no command of it runs

#### Scenario: A question comes

- **WHEN** a menu is open, and the app asks a question
- **THEN** the menu is closed, no command of it runs, and the question is shown

#### Scenario: A configuration comes into force

- **WHEN** a menu is open, and the user saves a file of the configuration that loads
- **THEN** the menu is closed, and no command of it runs

#### Scenario: The folder panel is open

- **WHEN** the folder panel is open with a folder selected in it, and the window changes to the holder of 회사 맥, the app asks a question, or a saved configuration comes into force
- **THEN** the panel is closed, and the command that it was opened for does not run

### Requirement: A drag of a node that names a tab moves the tab

A drag begins when the pointer leaves a node that names a tab while the left button, pressed over it without Control, is held. The nodes in the same `scroll`, `column` or `row` that name a tab are the places. When the button is released over the node around them, the app moves the tab to the place that is marked, as the command for moving a tab does. A release elsewhere, one at the place where the tab is, and one after the tab was closed, moves nothing and shows no notice. Escape ends the drag, and so do a change of the window to another holder and a question that the app opens: the line goes away, and the release does nothing more. After a drag began, no command for a click runs at the release.

#### Scenario: A row is dragged to another place

- **GIVEN** the rows A, B, C and D
- **WHEN** the user presses on D, moves the pointer over the upper half of B and releases
- **THEN** the order is A, D, B, C, and no tab is switched

#### Scenario: Nodes in two columns, and a node that names no tab

- **GIVEN** the tabs A, B, C and D, and a configuration whose part draws A and B in one `column`, and in another one a text that names no tab and under it C and D
- **WHEN** the user drags D over the upper half of A and releases, and then drags D over the upper half of C and releases
- **THEN** the first drag shows no line and moves no tab, and after the second the order is A, B, D, C

#### Scenario: The pointer stays in the row

- **WHEN** the user presses on a row, moves the pointer inside it and releases
- **THEN** the tab of the row is shown, and no tab is moved

#### Scenario: The left button with Control is held

- **WHEN** the user presses the left button with Control held on the row D, moves the pointer over the upper half of B and releases
- **THEN** no tab is moved, and no line is shown

#### Scenario: The release is outside the list

- **WHEN** the user drags the row D over the agent terminal and releases
- **THEN** the order stays, no tab is switched, no notice is shown, and the program of the terminal gets no press and no release

#### Scenario: The row comes back to its place

- **WHEN** the user drags the row B over C and back over the upper half of B, and releases
- **THEN** the order stays, no tab is switched, and no notice is shown

#### Scenario: A question opens during the drag

- **WHEN** the user drags the row D over the upper half of B, the app asks a question, and the user presses Escape and releases
- **THEN** the line went away when the question came, Escape answers the question as the question says, and no tab is moved

#### Scenario: Escape is pressed during the drag

- **WHEN** the user drags the row D over the upper half of B, presses Escape and releases there
- **THEN** the line goes away at the key, the order stays, no tab is switched, and no notice is shown

#### Scenario: The window changes to another holder during the drag

- **WHEN** the user drags the row D over the upper half of B, the window changes to the holder of 회사 맥, and the user releases over a row of its list
- **THEN** the line goes away at the change, no tab is moved on either computer, no tab is switched, and no notice is shown

#### Scenario: Another viewer changes the list during the drag

- **GIVEN** the rows A, B, C and D, and a drag of D that marks the place before B
- **WHEN** another viewer closes A, and the user releases over the upper half of B
- **THEN** the order is D, B, C

#### Scenario: The dragged tab is closed during the drag

- **WHEN** another viewer closes the tab of the dragged row, and the user releases over another row
- **THEN** no tab is moved, and no notice is shown

### Requirement: A drag shows where the tab will stand

During a drag the dragged node has its colour for the pointer, and a line of the colour of the text stands between the two places where the tab would come, before the first or after the last one at an end. Where the nodes stand one under the other, the pointer marks the place before a node over the upper half of that node, the place after it over the lower half, the place between two nodes in the gap between them, the first place in the padding above the first node, and the last place below the last node. Where they stand side by side, the left half, the right half, the padding at the left of the first node and the room at the right of the last node take the place of these, and the line stands upright. The other nodes keep their places until the tab was moved. No line stands where a release moves nothing.

#### Scenario: The line between two rows

- **WHEN** the user drags the row D over the upper half of B
- **THEN** a line stands between A and B, D has the background of a row under the pointer, and the rectangles of all rows are as before

#### Scenario: The line at an end

- **WHEN** the user drags the first row over the lower half of the last row, or below it inside the list, and in another drag the last row over the upper half of the first
- **THEN** the line stands under the last row in the first drag, and above the first row in the second

#### Scenario: The pointer is between two rows or above the first

- **GIVEN** the rows A, B, C and D
- **WHEN** the user drags D into the gap between A and B and releases, and in another drag from the same order into the padding above A and releases
- **THEN** the line stands between A and B in the first drag, after which the order is A, D, B, C, and above A in the second, after which it is D, A, B, C

#### Scenario: The colour of the line

- **GIVEN** a description that gives the default text `#1f2328` in the light appearance and `#e6e6e6` in the dark one
- **WHEN** the user drags a row to another place in each appearance
- **THEN** the line is `#1f2328` in the light and `#e6e6e6` in the dark one

#### Scenario: A place that changes nothing

- **WHEN** the user drags the row B over the lower half of A, over the upper half of C, back over B itself, into the gap above or under B, or over the agent terminal
- **THEN** no line is shown

#### Scenario: The tab of the drag is closed under the line

- **WHEN** a drag of the row D shows a line between A and B, and another viewer closes D
- **THEN** the line goes away, and none is shown until the release

#### Scenario: The nodes stand side by side

- **GIVEN** a configuration whose part draws the tabs A, B, C and D as nodes in a `row`, each of which moves its tab
- **WHEN** the user drags the node D over the left half of B, then the node A over the right half of C, then D into the padding at the left of A, and then A into the room at the right of D, each in a drag of its own that ends with Escape
- **THEN** an upright line stands between A and B in the first drag, between C and D in the second, at the left of A in the third and at the right of D in the fourth

### Requirement: A list scrolls while a tab is dragged to its edge

While a drag is over the first or the last shown row of a `scroll` that has more nodes on that side, the list moves by one row four times a second.

#### Scenario: A tab is dragged to a place out of view

- **GIVEN** 40 tabs of which the rows 1 to 20 are in view
- **WHEN** the user drags the row 1 to the row at the lower edge and holds it there for 2 s
- **THEN** the list has moved down by 8 rows, and the line stands at the pointer
- **AND** when the user then holds the row 1 over the row at the upper edge for 1 s, the list moves up by 4 rows

#### Scenario: The end of the list

- **WHEN** the last row is in view and the user holds a dragged row over it, or the first row is in view and the user holds a dragged row over that one
- **THEN** the list does not move

### Requirement: Hanji.app has an icon

The bundle holds an icon, which its property list names, with a picture for each of the sizes 16, 32, 128, 256 and 512 points at scale 1 and 2. The icon shows a sheet of light paper with a dark prompt sign on it.

#### Scenario: The icon of a build

- **WHEN** the bundle is built
- **THEN** its property list names a file of its folder for resources, which holds the ten pictures

#### Scenario: The icon is seen

- **WHEN** a person looks at the app in the Dock, in the Finder and in a notification
- **THEN** each shows the sheet with the prompt sign, and not the general icon of an app

### Requirement: The build makes the icon from a picture in the repository

The build of the bundle makes the icon from one picture in the repository, with the tools of macOS alone. Without that picture the build ends with an error that names the file, and leaves the bundle from before in place.

#### Scenario: The computer has no Xcode

- **WHEN** the bundle is built on a Mac on which neither Xcode nor a program for pictures beside those of macOS is installed
- **THEN** the build ends without an error, and the icon holds the ten pictures

#### Scenario: The picture is another one

- **WHEN** the bundle was built, the picture of the repository is replaced by another one, and the bundle is built again
- **THEN** each of the ten pictures of the icon shows the new one

#### Scenario: The picture is missing

- **WHEN** the bundle is built without the picture of the repository
- **THEN** the build ends with an error that names the file, and leaves the bundle from before in place

### Requirement: The two programs without a window take less memory than herdr

In the state that the memory of the app is measured in, the footprints of `hanji-app` and of `hanji-holder` add up to less than those of the processes of herdr that hold the same 11 recordings. These two programs do the work of herdr, and `hanji` that of the terminal around it.

#### Scenario: Beside herdr alone

- **WHEN** herdr holds the same 11 recordings in a window of the same size
- **THEN** the sum of `hanji-app` and `hanji-holder` is smaller than the sum of the processes of herdr

### Requirement: A command of the repository compares the memory

A command of the repository reads the footprints of the running programs of hanji, of Ghostty and of herdr, finds them by their names, and prints each with the sum of each side of the two comparisons of this spec. It reads each program three times, 10 s apart, and takes the largest value. It ends with 0 when both comparisons hold and with 1 when one does not. It ends with 2, names the program and prints no comparison when a program is missing, when more processes of a program run than the state of the comparison has, or when a value cannot be read.

#### Scenario: Both comparisons hold

- **GIVEN** the footprints of 60, 9 and 6 MB for `hanji`, `hanji-app` and `hanji-holder`, of 120 MB for Ghostty, and of 50 and 25 MB for herdr
- **WHEN** the command runs
- **THEN** it prints each value, 75 MB beside 195 MB and 15 MB beside 75 MB, and ends with 0

#### Scenario: One comparison does not hold

- **GIVEN** the same footprints, but 80 MB for `hanji-holder`, or 200 MB for `hanji`
- **WHEN** the command runs
- **THEN** it says for the first that hanji without its window takes more than herdr, and for the second that hanji takes more than Ghostty and herdr together, and ends with 1 each time

#### Scenario: The three readings differ

- **WHEN** a program has a footprint of 50 MB when the command starts, of 58 MB 10 s later and of 52 MB 20 s later
- **THEN** the command counts 58 MB for it, and has read it at these three times and at no other

#### Scenario: A program is missing, runs twice or cannot be read

- **WHEN** no Ghostty runs, two programs with the name `hanji-holder` run, or the footprint of `hanji-app` cannot be read
- **THEN** the command names the program, prints no comparison and ends with 2

#### Scenario: Another Ghostty or another session of herdr runs

- **WHEN** the state of the comparison is reached, and a second Ghostty, or a second session of herdr, runs beside it
- **THEN** the command names Ghostty, or herdr, prints no comparison and ends with 2

### Requirement: The command that compares the memory leaves the programs alone

The command that compares the memory starts and stops no program, and sends none a request.

#### Scenario: The programs after the command

- **GIVEN** running programs of hanji, of Ghostty and of herdr
- **WHEN** the command ran to its end
- **THEN** the same processes of the three run, no other one of them was started, and none of them got a request from the command

### Requirement: The guide says how the state of the comparison is reached

The guide of the repository says how the state in which the memory is compared is reached, and how many processes of each program that state has.

#### Scenario: A person follows the guide

- **WHEN** a person follows the steps of `README.md` with hanji, Ghostty and herdr
- **THEN** each side holds the same 11 recordings in a window of the same size, with one tab shown and 60 s without a change, and the command prints both comparisons

#### Scenario: The processes of the state are counted

- **WHEN** a person has reached the state by the guide, and counts the running processes of `hanji`, `hanji-app`, `hanji-holder`, Ghostty and herdr
- **THEN** the guide gives for each of the five the number that they counted

### Requirement: The product does not name herdr

No program of the bundle holds the name of herdr. The names of its processes stand in the command that compares the memory alone.

#### Scenario: The product does not know herdr

- **WHEN** the files of the four programs of hanji are searched for the name `herdr`
- **THEN** none of them holds it

#### Scenario: The code of the repository is searched

- **WHEN** the files of code of the repository, apart from the tests, are searched for the names of the processes of herdr
- **THEN** the files of the command that compares the memory hold them, and no other file does

## MODIFIED Requirements

### Requirement: A click is a press and a release on one node

A node that runs a command on a click runs it when the left button was pressed without Control and released over that node, and no drag of a tab began between them. The middle button runs nothing, and what the right button and the left one with Control run is in the requirement `A secondary click runs the command that a node has for it`. When its part was built again between the press and the release, the node under the release counts as that node only when it runs the same command with the same arguments.

#### Scenario: A part is built again under a held button

- **GIVEN** three tabs, and a button pressed over the node that closes the second
- **WHEN** the first tab closes, the tab bar is built again so that the node that closes the third is under the pointer, and the user releases
- **THEN** no tab is closed

#### Scenario: The same node is built again under a held button

- **GIVEN** a button pressed over the tab `결제`, which is not shown
- **WHEN** the status of another tab changes, so that the part is built again with `결제` in its place, and the user releases
- **THEN** `결제` is shown

#### Scenario: The release is over the same node

- **WHEN** the user presses on a tab that is not shown, and releases over it
- **THEN** that tab is shown

#### Scenario: The pointer leaves before the release

- **WHEN** the user presses on a tab, moves off it and releases
- **THEN** no tab is switched

#### Scenario: Another button

- **WHEN** the user presses and releases the right or the middle button over a tab that is not shown
- **THEN** no tab is switched

#### Scenario: The left button with Control

- **WHEN** the user presses and releases the left button with Control held over a tab that is not shown
- **THEN** no tab is switched

### Requirement: A key goes to one place

A pressed key goes to the first of these that takes it, and to no other:

1. a drag of a tab that goes on, which takes Escape alone;
2. an open menu of a command, an open question or an open text field of the app, of which the field of the find bar takes the keys that the spec `finding` names;
3. a binding of the configuration;
4. the menu, when Command is held;
5. the open settings, which take every key that is left and do something for Escape alone, and the open find bar, which does nothing with it;
6. the program, when Control is held;
7. the input method, except for a key with Option that stands for Alt while no composition is open;
8. the program.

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

#### Scenario: Keys during a drag

- **WHEN** the user drags a row while the settings are open and presses Escape, and in another drag beside a terminal with the keyboard presses `a` and then Escape
- **THEN** each Escape ends the drag, the settings stay open after the first, and the program of the terminal gets the `a` and no byte for Escape

#### Scenario: The find bar is open

- **WHEN** the find bar is open, and the user presses `a` and then Control-C
- **THEN** the field of the find bar holds `a`, nothing happens for Control-C, and no program gets a byte

### Requirement: The app holds only the rows near the view

The app keeps, for each shown terminal, the shown rows and at most as many again above and below them. While the user selects a word or a line, or points at an address with `cmd` held, the app also keeps the rows over which that word, line or address wraps, and asks the holder for those that it does not have. When they have not come 5 s after the app asked, nothing is selected, copied or opened, and the app shows `글을 모두 불러오지 못해서 선택하지 못했어요. 다시 시도해 주세요` for a selection and `주소를 모두 불러오지 못해서 열지 못했어요. 다시 시도해 주세요` for an address. A later click, selection or copy drops the selection or the click that waits for rows, and rows that come then change nothing. While the user finds a text, the app also reads the history in pieces of at most 1,000 rows, keeps at most two pieces at a time, and of the pieces that it has read the places of the matches alone, which it drops when the find bar closes. The app keeps no row of a terminal that is not shown.

#### Scenario: A long way back

- **WHEN** the user scrolls through 10,000 rows of a history
- **THEN** the app holds at no time more than three times the shown rows of that terminal

#### Scenario: A word begins above the kept rows

- **GIVEN** a word, a line and an address, each of which wraps over more rows than the app keeps above the view
- **WHEN** the user double-clicks the end of the word, triple-clicks the end of the line, or clicks the end of the address with `cmd` held
- **THEN** the whole word or the whole line is selected, and the whole address is opened

#### Scenario: The pointer rests on an address that begins above the kept rows

- **WHEN** an address wraps over more rows than the app keeps above the view, and the user points at its end with `cmd` held and does not click
- **THEN** the notice shows the address from its beginning

#### Scenario: The rows above do not come

- **GIVEN** a word, a line and an address that begin above the kept rows, and a holder that does not answer a request to read
- **WHEN** the user double-clicks the word, triple-clicks the line, or clicks the address with `cmd` held, and 5 s pass
- **THEN** nothing is selected, copied or opened, and the app shows `글을 모두 불러오지 못해서 선택하지 못했어요. 다시 시도해 주세요` for the word and for the line, and `주소를 모두 불러오지 못해서 열지 못했어요. 다시 시도해 주세요` for the address

#### Scenario: The user selects something else before the rows come

- **GIVEN** a word that begins above the kept rows, and a holder that answers a request to read after 3 s
- **WHEN** the user double-clicks the end of that word, selects `ls` in another row 1 s later and copies it, and the rows come
- **THEN** `ls` is still selected, and the clipboard holds `ls`

#### Scenario: The user clicks elsewhere before the rows come

- **GIVEN** a word and an address that begin above the kept rows, and a holder that answers a request to read after 3 s
- **WHEN** the user double-clicks the end of the word, or clicks the end of the address with `cmd` held, clicks in another row 1 s later, and the rows come
- **THEN** nothing is selected, the clipboard stays as it was, and no address is opened

#### Scenario: Another tab is shown

- **WHEN** the user switches from one tab to another
- **THEN** the app holds no row of the first one any more

#### Scenario: The drawer is not shown any more

- **WHEN** the user closes the drawer of the shown tab
- **THEN** the app holds no row of the drawer any more

#### Scenario: The user finds a text in a long history

- **WHEN** the user finds a text in a history of 10,000 rows, goes through its matches and closes the find bar
- **THEN** no request of the app asks for more than 1,000 rows, the app holds at no time more than 2,000 rows beside those near the view, and after the close it holds those near the view alone and the place of no match

### Requirement: The menu holds what the app does itself

The menu of the app consists of the menus `hanji`, `편집`, `보기` and `윈도우`, which hold an item for quitting, opening the settings, opening the file of the configuration, asking an agent for the settings, copying, pasting, finding, each change of the size of the text, minimising the window and closing it. The items of the settings are in `hanji`: `설정…`, `설정 파일 열기` and `에이전트에게 설정 맡기기`. The item for finding is `찾기` in `편집`. The items for the size of the text are in `보기`: `글자 크게`, `글자 작게` and `글자 크기 되돌리기`, which gives the text the described size. The keys are `cmd+,` for the settings, `cmd+f` for finding, and `cmd+=`, `cmd+-` and `cmd+0` for the size, unless the configuration binds them. While the settings are open, an item that sends something to a terminal or reads from one, such as `붙여넣기` and `복사`, does nothing. `찾기` is the exception: it closes the settings and opens the find bar over the terminal that had the keyboard before them, and without such a terminal the settings stay and nothing opens.

#### Scenario: The items are read

- **WHEN** the user opens the menus of the app
- **THEN** the menus are `hanji`, `편집`, `보기` and `윈도우`, and they hold an item for quitting, copying, pasting, making the text larger, making it smaller, giving it the described size, minimising the window and closing it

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
