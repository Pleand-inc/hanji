## RENAMED Requirements

- FROM: `### Requirement: The Hanja key replaces the syllable in work alone`
- TO: `### Requirement: The Hanja key replaces the word before the cursor`

## MODIFIED Requirements

### Requirement: The window of Windows shows the text that an input method has in work

`hanji.exe` tells `hanji-app` the text that an input method has in work each time it changes, and when nothing of it is left. `hanji-app` draws it as the spec `window` says of a composition: underlined at the cursor of the terminal, or in the field that is open. Backspace takes the letters of a syllable back one by one in both. The program in the tab gets nothing of the text in work. What the input method finished is sent as text at once, also while the next syllable is in work, and the next syllable stays whole.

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

#### Scenario: A word on two builds of Windows

- **WHEN** the person types the keys of `한글` and a space, on Windows Server 2025 and on Windows 11 with the build 26300
- **THEN** each time the row of the prompt holds `한글`

#### Scenario: Backspace in a syllable

- **WHEN** the row of the prompt holds `ab`, and the person types the keys of `안` and presses Backspace four times
- **THEN** a line stands under the two cells after `ab` until the third press takes the last letter of the syllable
- **AND** the letters in work are `아` after the first press, `ㅇ` after the second and none after the third
- **AND** the row of the prompt holds `ab` after the third press and `a` after the fourth

#### Scenario: A name in its field

- **WHEN** the person presses the key that renames a tab, types the keys of `한글` in the field and presses Enter
- **THEN** a line stands under the first syllable in the field while it is in work
- **AND** the tab has the name `한글` at the end, and the row of the prompt holds nothing after the prompt

#### Scenario: Backspace in a field

- **WHEN** the field for the name of a tab holds `ab`, and the person types the keys of `한`, presses Backspace once and presses Enter
- **THEN** the tab has the name `ab하`

### Requirement: The Hanja key replaces the word before the cursor

`hanji.exe` tells Windows where on the screen the text in work stands, and the list of characters that the Hanja key opens stands below it. The list is for what Windows takes from the syllables that were written one after the other and of which the last is in work, as in each text box of Windows. What the person chooses takes the place of the syllables that Windows took, and of no other: `hanji.exe` tells Backspace once for each character of them that was sent, and then the choice as text. When the person leaves the list without a choice, the syllables stay as they were typed. A key other than those of the input method, a press of a button of the mouse, another window, and another terminal or field that gets the keys end the word: what stands before them is not replaced. Neither hanji nor the program in the tab gets a key that the list takes. The list closes when the person turns to another window or to another tab.

#### Scenario: The second of two syllables

- **WHEN** the person types the keys of `한국`, presses the Hanja key and chooses the first word of the list
- **THEN** the list stands below the cells of `국`, which is in work
- **AND** the program in the tab gets one Backspace and then `寒國`, and the row of the prompt holds `寒國`

#### Scenario: A syllable before the end of a word

- **WHEN** the person types the keys of `한`, then types a space, in other cases presses the End key, presses in the terminal, or goes to another window and back, and then types the keys of `국`, presses the Hanja key and chooses the first character of the list
- **THEN** each time `한` stays as it is, and `國` stands where `국` was in work

#### Scenario: A list for a part of three syllables

- **WHEN** `나한국` was typed with `국` in work, Windows takes `한국` for its list, and the person chooses `寒國`
- **THEN** the program in the tab gets one Backspace and then `寒國`
- **AND** when Windows takes all three syllables, the program gets two Backspaces and then the choice

#### Scenario: Another device closes the tab of a word

- **WHEN** `한` was sent to the shown tab, another device closes that tab, and the person types the keys of `국` in the tab that is shown next, presses the Hanja key and chooses the first character of the list
- **THEN** the program in that tab gets `國` and no Backspace

#### Scenario: Escape in the list

- **WHEN** the list of the Hanja key is open for `한국`, and the person presses Escape
- **THEN** no list stands on the screen, and the row of the prompt holds `한국`

#### Scenario: An arrow in the list

- **GIVEN** a shell that ran a command, which the up arrow brings back
- **WHEN** the list of the Hanja key is open for `한국`, and the person presses the up arrow and Escape
- **THEN** the row of the prompt holds `한국`

#### Scenario: Enter in the list below a field

- **WHEN** the field for the name of a tab is open, and the person types the keys of `한국`, presses the Hanja key, chooses the first word of the list with Enter, types `1` and presses Enter
- **THEN** the list stands below the field
- **AND** the tab has the name `寒國1`

#### Scenario: Another tab while the list is open

- **WHEN** the list of the Hanja key is open for `한국` in the second of two tabs, and the person presses the first tab
- **THEN** no list stands on the screen
- **AND** the row of the prompt of the second tab holds `한국`

#### Scenario: Another window while the list is open

- **WHEN** the list of the Hanja key is open for `한국`, and the person goes to another window
- **THEN** no list stands on the screen
- **AND** the row of the prompt holds `한국`

#### Scenario: Nothing in work

- **WHEN** the person types the keys of `한` and a space, presses the Hanja key, and types the keys of `안` and a space
- **THEN** no list opens, and the row of the prompt holds `한 안`
