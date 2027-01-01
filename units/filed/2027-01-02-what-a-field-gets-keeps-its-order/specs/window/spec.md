## ADDED Requirements

### Requirement: What is typed into a text field after a paste comes after it

From the moment in which a person pastes into a text field until the window has told what the clipboard holds, what they type waits: each key, also one that the field does not take, each text, each letter that is being composed, and `복사`, `붙여넣기` and `이모지 및 기호` of the menu. Then each acts in the order in which it was given, as if it had been given after the pasted text stood in the field, also when the person has gone to another app meanwhile. What comes after a key that closes the field goes where the keys go then, and so into a field that this key opened.

An Enter that waited behind a paste does nothing when the paste put no text into the field. Nothing that waited reaches a question of the app, and a key or a text whose turn comes while one stands does nothing. What the person types at a question does not wait: it goes to the question. A click of the mouse does not wait either.

#### Scenario: Letters and keys after a paste

- **GIVEN** each of the five fields in turn, with `1` in it and the cursor at its end
- **WHEN** the person presses `cmd+v`, types `2`, chooses `3` in the list of characters of the system, and presses the left arrow twice and Backspace, and then the window tells that the clipboard holds `ab`
- **THEN** the field holds `1a23` with the cursor behind `a`, and no program got a byte

#### Scenario: Enter right after a paste

- **GIVEN** the name of a tab is being edited and holds `fix ` with the cursor at its end
- **WHEN** the person presses `cmd+v` and Enter, and then the window tells that the clipboard holds `the login`
- **THEN** the field is closed, and the tab is named `fix the login`

#### Scenario: A key that the field does not take

- **GIVEN** the command palette is open over a terminal
- **WHEN** the person presses `cmd+v`, Enter and `cmd+t`, and then the window tells that the clipboard holds the name of a command
- **THEN** no tab was asked for before the window told it, and then that command runs and a new tab is asked for, in this order

#### Scenario: A command is pasted and run, and the person types on

- **GIVEN** the command palette is open over a terminal
- **WHEN** the person presses `cmd+v` and Enter, types `ls` and presses `cmd+v` and Enter, and the window tells for the first paste that the clipboard holds the name of a command, and for the second that it holds ` -la`
- **THEN** that command runs once, and the program of the terminal gets `ls -la` and Enter

#### Scenario: A pasted command opens another field

- **GIVEN** the command palette is open over a terminal
- **WHEN** the person presses `cmd+v` and Enter, types `ab` and presses Enter, and then the window tells that the clipboard holds `탭 이름 바꾸기`
- **THEN** the tab is named `ab`, and the program of the terminal gets no byte

#### Scenario: Two pastes

- **GIVEN** each of the five fields in turn, empty
- **WHEN** the person presses `cmd+v`, types `-`, chooses `붙여넣기` in the menu `편집` and types `+`, and the window tells for the first paste that the clipboard holds `a` and for the second that it holds `b`
- **THEN** the field holds `a-b+`

#### Scenario: A cut between two pastes

- **GIVEN** the find bar is open with `1` and the cursor at its end
- **WHEN** the person presses `cmd+v`, `cmd+a`, `cmd+x` and `cmd+v`, and then the window tells for the first paste that the clipboard holds `a`
- **THEN** the field is empty, the clipboard holds `1a`, and only then does the app ask for the clipboard of the second paste

#### Scenario: The menu after a paste

- **GIVEN** the find bar is open with `1` and the cursor at its end
- **WHEN** the person presses `cmd+v` and `cmd+a` and chooses `복사` and `이모지 및 기호` in the menu `편집`, and then the window tells that the clipboard holds `a`
- **THEN** the clipboard holds `1a`, and the list of characters of the system opens only after the window told it

#### Scenario: The clipboard holds no text for the field

- **GIVEN** the name of a tab is being edited and holds `a` with the cursor at its end, and in another case the command palette is open and empty
- **WHEN** the person presses `cmd+v` and Enter and types `b`, and the window tells that the clipboard holds neither text nor files, in another case that it holds a line end alone, and in a third that it holds more than a paste may hold
- **THEN** the field stays open and holds `ab`, and `b` in the palette, the tab keeps its name, and no command runs

#### Scenario: A syllable is composed after a paste

- **GIVEN** the find bar is open and empty, and the input source is Korean
- **WHEN** the person presses `cmd+v`, `ㅎ` and `ㅏ`, the window tells that the clipboard holds `a`, and the person presses `ㄴ` and an arrow
- **THEN** the field shows `a하` when the window told it, and holds `a한` at the end

#### Scenario: A syllable is composed after a key that closes the field

- **GIVEN** the command palette is open over a terminal, and the input source is Korean
- **WHEN** the person presses `cmd+v`, Enter, `ㅎ` and `ㅏ`, the window tells that the clipboard holds the name of a command, and the person presses `ㄴ` and an arrow
- **THEN** that command runs, and the program of the terminal gets `한`

#### Scenario: A question stands when the clipboard is told

- **GIVEN** the find bar is open with `a` and the cursor at its end, and the person pressed the key of a command that closes a tab whose agent works
- **WHEN** the person presses `cmd+v` and `cmd` with Enter and chooses `c` in the list of characters of the system, then the question whether to close the tab opens, and then the window tells that the clipboard holds `b`
- **THEN** the question stands without an answer, the tab stays, and the field of the find bar holds `ab`

#### Scenario: A key at a question

- **GIVEN** the find bar is open with `a` and the cursor at its end, and the person pressed `cmd+v`
- **WHEN** a question of the app opens, the person presses `n` and Escape, and then the window tells that the clipboard holds `b`
- **THEN** the question was closed by Escape before the window told it, and the find bar is open and holds `ab`

#### Scenario: The person goes to another app before the clipboard is told

- **GIVEN** the name of a tab is being edited and holds `a` with the cursor at its end
- **WHEN** the person presses `cmd+v` and Enter and goes to another app, and then the window tells that the clipboard holds `b`
- **THEN** the tab is named `ab`

#### Scenario: A click before the clipboard is told

- **GIVEN** the command palette is open and empty over a terminal
- **WHEN** the person presses `cmd+v` and Enter and clicks a row of the palette, and then the window tells that the clipboard holds the name of another command
- **THEN** the command of the clicked row runs at the click, and the other does not run

### Requirement: A notice says that the clipboard gave no text

When the window tells for a paste that the clipboard holds neither text nor files, a notice says `클립보드에서 붙여넣을 글을 찾지 못했어요. 글을 복사하고 다시 붙여넣어 주세요`. It does so for a paste into a terminal and for one into a text field, and also where the window could not read the clipboard, as on Windows while another program holds it open. For a paste into a text field it says the same when the first line of the text in the clipboard is empty.

#### Scenario: An image in a terminal

- **WHEN** the clipboard holds an image alone, and the person presses `cmd+v` in a terminal
- **THEN** the notice stands over the window, and the program of the terminal gets nothing

#### Scenario: A command that could not be read

- **GIVEN** the command palette is open and empty, and the clipboard of Windows holds the name of a command
- **WHEN** another program holds the clipboard open for longer than the window tries to read it, and the person presses `Ctrl+V` and Enter in that time
- **THEN** the notice stands over the window, no command runs, and the palette stays open and empty

#### Scenario: A line end alone in a field

- **WHEN** the clipboard holds a line end alone, and the person presses `cmd+v` in the command palette
- **THEN** the notice stands over the window, and the field of the palette stays empty

### Requirement: A paste goes into the text field for which it was asked

A text that the window tells for a paste into a text field goes into that field alone. When the field was closed since, also when it was opened again, the text goes nowhere, and neither does what waited for it. What the person types after the closing goes at once where the keys go then. When the window went to another computer since, the text and what waited go nowhere, also where the field stays open. While the holder is lost, the paste stays.

#### Scenario: Another name is edited by then

- **GIVEN** two tabs, and the name of the first is being edited
- **WHEN** the person presses `cmd+v`, types `b`, clicks into the terminal and edits the name of the second tab, and in another case that of the first again, and then the window tells that the clipboard holds `a`
- **THEN** the field holds the name of that tab, and no program got a byte of `a` or `b`

#### Scenario: The other field of the panel

- **GIVEN** the panel `컴퓨터 선택` shows the field for the name of an organization
- **WHEN** the person presses `cmd+v`, types `b`, goes back by a click and opens the field for a code, and then the window tells that the clipboard holds `a`
- **THEN** the field for a code is empty

#### Scenario: The person types on after a click

- **GIVEN** the command palette is open over a terminal
- **WHEN** the person presses `cmd+v`, types `a`, clicks beside the palette and types `c`, and then the window tells that the clipboard holds `b`
- **THEN** the program of the terminal got `c` before the window told it, and gets nothing of `a` and `b`

#### Scenario: The window goes to another computer

- **GIVEN** the command palette is open, and the window is about to go to another computer
- **WHEN** the person presses `cmd+v` and Enter, the window goes there, and then the window tells that the clipboard holds the name of a command
- **THEN** no command runs, and the field of the palette is empty

#### Scenario: The holder is lost before the clipboard is told

- **GIVEN** the command palette is open
- **WHEN** the person presses `cmd+v` and types `b`, the holder is lost, and then the window tells that the clipboard holds `a`
- **THEN** the field of the palette holds `ab`
