## ADDED Requirements

### Requirement: The window of Windows shows the text that an input method has in work

`hanji.exe` tells `hanji-app` the text that an input method has in work each time it changes, and when nothing of it is left. `hanji-app` draws it as the spec `window` says of a composition: underlined at the cursor of the terminal, or in the field that is open. Backspace takes the letters of a syllable back one by one in both. The program in the tab gets nothing of the text in work. What the input method finished is sent as text at once, also while the next syllable is in work.

#### Scenario: A syllable in work and the one before it

- **WHEN** the Korean input method is on, and the person types the keys of `한` and then `ㅏ` at the prompt
- **THEN** after the keys of `한` a line stands under the two cells from the cursor on, and the row of the prompt holds nothing after the prompt
- **AND** after `ㅏ` the row of the prompt holds `하`, and the line stands under the two cells after it alone

#### Scenario: The letters of a syllable in work

- **WHEN** the person types the keys of `한` at the prompt, and then a space
- **THEN** the two cells above the line show before the space what they show after it, when the row of the prompt holds `한`

#### Scenario: A last letter that moves

- **WHEN** the Korean input method is on, and the person types the keys of `하난` and a space
- **THEN** the row of the prompt holds `하난`

#### Scenario: Backspace in a syllable

- **WHEN** the row of the prompt holds `ab`, and the person types the keys of `안` and presses Backspace four times
- **THEN** a line stands under the two cells after `ab` until the third press takes the last letter of the syllable
- **AND** the row of the prompt holds `ab` after the third press and `a` after the fourth

#### Scenario: A name in its field

- **WHEN** the person presses the key that renames a tab, types the keys of `한글` in the field and presses Enter
- **THEN** a line stands under the first syllable in the field while it is in work
- **AND** the tab has the name `한글` at the end, and the row of the prompt holds nothing after the prompt

#### Scenario: Backspace in a field

- **WHEN** the field for the name of a tab holds `ab`, and the person types the keys of `한`, presses Backspace once and presses Enter
- **THEN** the tab has the name `ab하`

### Requirement: The Hanja key replaces the syllable in work alone

`hanji.exe` tells Windows where on the screen the text in work stands, and the list of characters that the Hanja key opens stands below it. The character that the person chooses takes the place of the syllable in work. When the person leaves the list without a choice, the syllable stays as it was typed. A syllable that was sent stays as it is. Neither hanji nor the program in the tab gets a key that the list takes. The list closes when the person turns to something else, such as another tab.

#### Scenario: The second of two syllables

- **WHEN** the person types the keys of `한국`, presses the Hanja key and chooses the first character of the list
- **THEN** the list stands below the cells of `국`
- **AND** the row of the prompt holds `한國`

#### Scenario: Escape in the list

- **WHEN** the list of the Hanja key is open for `국` after a sent `한`, and the person presses Escape
- **THEN** no list stands on the screen, and the row of the prompt holds `한국`

#### Scenario: An arrow in the list

- **GIVEN** a shell that ran a command, which the up arrow brings back
- **WHEN** the list of the Hanja key is open for `국` after a sent `한`, and the person presses the up arrow and Escape
- **THEN** the row of the prompt holds `한국`

#### Scenario: Enter in the list below a field

- **WHEN** the field for the name of a tab is open, and the person types the keys of `한국`, presses the Hanja key, chooses the first character of the list with Enter, types `1` and presses Enter
- **THEN** the list stands below the field
- **AND** the tab has the name `한國1`

#### Scenario: Another tab while the list is open

- **WHEN** the list of the Hanja key is open for `국` after a sent `한` in the second of two tabs, and the person presses the first tab
- **THEN** no list stands on the screen
- **AND** the row of the prompt of the second tab holds `한국`

#### Scenario: Nothing in work

- **WHEN** the person types the keys of `한` and a space, presses the Hanja key, and types the keys of `안` and a space
- **THEN** no list opens, and the row of the prompt holds `한 안`

### Requirement: The text in work is sent once, to the tab where it began

When the person turns to something else, such as another tab, another window, a field of hanji or a paste, `hanji.exe` sends the text in work as text before anything else is done, and tells the input method that nothing is in work. The next letter begins a new syllable, also when the window is in front again.

#### Scenario: A press on another tab

- **WHEN** `한` is in work in the second tab, and the person presses the first tab and types the keys of `하난` and a space
- **THEN** the row of the prompt holds `한` in the second tab and `하난` in the first

#### Scenario: A key that opens a tab

- **WHEN** `한` is in work, and the person presses the key that opens a tab
- **THEN** the row of the prompt holds `한` in the tab where it was typed, and nothing after the prompt in the new tab

#### Scenario: The key that renames the tab

- **WHEN** `한` is in work at the prompt, and the person presses the key that renames the tab, types the keys of `하난` and presses Enter
- **THEN** the row of the prompt holds `한`, and the tab has the name `하난`

#### Scenario: A paste

- **WHEN** `한` is in work, the clipboard holds `ab`, and the person presses the key that pastes
- **THEN** the row of the prompt holds `한ab`

#### Scenario: Another window in front

- **WHEN** `한` is in work, a window of another program comes to the front and goes, and the person types the keys of `한` and a space
- **THEN** the row of the prompt holds `한` while the other window is in front
- **AND** a line stands under the two cells after it while the second `한` is in work, and the row of the prompt holds `한한` at the end
