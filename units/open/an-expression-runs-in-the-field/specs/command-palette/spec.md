## MODIFIED Requirements

### Requirement: A typed text leaves the commands that hold it

The list holds the commands whose title or name holds the text of the field, the text that is being composed included. Capital and small letters count as the same, and spaces and hyphens do not count. A syllable of Hangul is compared letter by letter, in the order in which the letters are typed, whether the text has it as one sign or as several. An empty text, and one of spaces and hyphens alone, leaves every command. A text that starts with `(`, spaces before it not counted, is an expression, and the spec `expressions` says what the palette shows for it. Nothing that the field holds is evaluated before a Return.

#### Scenario: A part of a title and a part of a name

- **WHEN** the person types `서랍`, in another case `drawer`, and in a third `DRAWER`
- **THEN** the list holds `서랍 열고 닫기`, `에이전트와 서랍 오가기` and `탭이나 서랍 닫기` for the first, and `서랍 열고 닫기` alone for the others

#### Scenario: A capital in the title

- **WHEN** the person types `claude`
- **THEN** the list holds `Claude에게 설정 맡기기`

#### Scenario: Spaces and hyphens

- **WHEN** the person types `새탭`, `new tab` or `newtab`
- **THEN** the list holds `새 탭` each time

#### Scenario: Spaces and hyphens alone

- **WHEN** the person types a space and a hyphen
- **THEN** the list holds every command

#### Scenario: A syllable that is not finished

- **WHEN** the person writes `이름` with the Korean input method, whose composition is `ㅇ`, `이`, `일` and then `르` after `이`
- **THEN** the list holds `탭 이름 바꾸기` after each of these letters

#### Scenario: A double vowel and a double final consonant

- **WHEN** `init.scm` defines commands with the titles `화면 나누기` and `읽기`, and the person types `호`, and in another case `일`
- **THEN** the list holds `화면 나누기` in the first case and `읽기` in the second

#### Scenario: Hangul in several signs

- **WHEN** a paste gives the field `설정` as its six single letters, as macOS writes names of files
- **THEN** the list holds the same commands as for `설정` in two signs

#### Scenario: Nothing is found

- **WHEN** the person types `zzz`
- **THEN** the list is empty, and the palette says `맞는 명령이 없어요`

#### Scenario: A form in the field

- **WHEN** the person types `(close-tab 1)`, and in another case two spaces and the same
- **THEN** no command is shown, no tab is closed, and the palette stays open

### Requirement: Return and a click run a command

Return, also that of the keypad, runs the chosen command, or the expression that the field holds, as the spec `expressions` says. This requirement speaks of a command: a click on a row runs the command of that row. The palette closes first, and the command then does what it does when a key that is bound to it is pressed. A menu that a click opens in this way stands at the pointer. A Return that ends a composition runs the command too, with the text that it ended. Return with an empty list does nothing. No program gets the Return, also not while the person holds it.

#### Scenario: Return

- **WHEN** the person types `새 탭` and presses Return, and in another case the Return of the keypad
- **THEN** the palette is gone, and one new tab is shown

#### Scenario: Return while a syllable is composed

- **WHEN** the person types `새 탭` with the Korean input method and presses Return once while `탭` is still composed
- **THEN** the palette is gone, and one new tab is shown

#### Scenario: A click

- **WHEN** the person clicks the row `서랍 열고 닫기` while another command is chosen
- **THEN** the palette is gone, and the drawer of the shown tab opens

#### Scenario: A command that opens something

- **WHEN** the person runs `다른 폴더에서 새 탭…` by Return, in another case by a click, and in a third runs `설정`
- **THEN** the menu of the folders stands at the upper left corner of the terminals, in the second case at the pointer, and in the third the settings are open

#### Scenario: A command that looks at what has the keyboard

- **WHEN** the drawer had the keyboard before the palette was opened, and the person runs `탭이나 서랍 닫기`, and in another case the settings were open
- **THEN** the drawer is closed and the tab stays, and in the other case the settings are closed

#### Scenario: Return is held

- **GIVEN** a shown tab whose program writes what it gets
- **WHEN** the person runs `다음 탭` in a window with one tab by a Return that they hold for 2 s
- **THEN** the command runs once, and the program gets no byte

#### Scenario: The list is empty

- **WHEN** the person types `zzz` and presses Return
- **THEN** no command runs, and the palette stays open with `zzz`

### Requirement: The field of the palette takes the keys that write

The field takes each key that writes, deletes, moves its cursor to a side or selects in it, `cmd+a`, `cmd+c`, `cmd+x` and `cmd+v` among them, also where the configuration binds one of them. Of a pasted text of several lines it takes the first line alone, and it holds at most 1,000 characters.

#### Scenario: The text is changed

- **GIVEN** a clipboard with `서랍`, a line end and `탭`
- **WHEN** the person types `zz`, presses `cmd+a` and then `cmd+v`
- **THEN** the field holds `서랍`, and the list is that of `서랍`

#### Scenario: The cursor moves, and a letter is deleted

- **WHEN** the person types `탭a`, presses the arrow to the left, deletes the letter before the cursor, and presses `cmd+a` and `cmd+c`
- **THEN** the field holds `a`, and the clipboard holds `a`

#### Scenario: The configuration binds a key of the field

- **WHEN** `init.scm` binds `cmd+a` to `new-tab`, and the person types `탭` into the palette and presses `cmd+a`
- **THEN** the text is selected, the palette stays open, and no tab is opened

#### Scenario: The text is cut

- **WHEN** the person types `탭`, presses `cmd+a` and then `cmd+x`
- **THEN** the clipboard holds `탭`, the field is empty, and the list holds every command

#### Scenario: A longer text

- **WHEN** the person pastes a line of 1,200 letters, and in another case one of 1,200 syllables of Hangul
- **THEN** the field holds the first 1,000
