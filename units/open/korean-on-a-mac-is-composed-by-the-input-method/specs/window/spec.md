## MODIFIED Requirements

### Requirement: The first key after a switch begins a composition

The first letter that is typed after the input source, the active app or the focused terminal changed is part of the first syllable. When the input method of macOS confirms one letter of Hangul at the key that types it, with no composition open before or after, the window program hands that key to the input method once more, and the answer to that takes the place of the first answer.

#### Scenario: After a switch from English

- **WHEN** the user switches the input source from English to Korean and types `ㅎ`, `ㅏ`, `ㄴ`, Space
- **THEN** the program gets `한` and a space

#### Scenario: After a switch from another app

- **WHEN** the input source is Korean, the user comes from another app and types `ㅎ`, `ㅏ`, `ㄴ`, Space
- **THEN** the program gets `한` and a space

#### Scenario: After the focus moved to another terminal

- **WHEN** the input source is Korean, the user opens the drawer or shows another tab with a key, and types `ㅎ`, `ㅏ`, `ㄴ`, Space once it has the focus
- **THEN** the program of the terminal that has the focus gets `한` and a space

#### Scenario: The first key after the app started

- **WHEN** the app starts while the input source is Korean, and the user types `ㅎ`, `ㅏ`, `ㄴ`, Space
- **THEN** the program gets `한` and a space

#### Scenario: A letter that is meant alone

- **WHEN** the user types `ㅋ`, `ㅋ`, `ㅋ`, Space in Korean
- **THEN** the program gets `ㅋㅋㅋ` and a space

#### Scenario: The input method confirms the first letter

- **GIVEN** a Mac on which the Korean input method of Apple was not used yet, and hanji, which was started just now
- **WHEN** the user types `ㅎ`, `ㅏ`, `ㄴ`, Space, and the input method confirms `ㅎ` at its key and begins a composition with `ㅎ` when it gets that key once more
- **THEN** the program gets `한` and a space, and no `ㅎ`

#### Scenario: The input method confirms the letter again

- **WHEN** no composition is open, and the input method confirms `ㅎ` at its key and again when it gets that key once more
- **THEN** the program gets one `ㅎ`, and the key is not handed over a third time

#### Scenario: Another text that is confirmed at its key

- **WHEN** no composition is open and the input method confirms `1`, `a` or `한` at a key, and in another case the composition is `ㅋ` and the input method confirms it at the next `ㅋ`
- **THEN** the key is handed over once, and the program gets the confirmed text once

### Requirement: Backspace takes a composition back letter by letter

Backspace removes the last letter of a composition down to nothing. The program gets a Backspace only when no composition was open at the press.

#### Scenario: A syllable of three letters

- **WHEN** the composition is `안` and the user presses Backspace three times
- **THEN** `아`, `ㅇ` and nothing are shown in turn, and the program gets nothing

#### Scenario: One more Backspace

- **WHEN** the last letter of a composition was taken back and the user presses Backspace again
- **THEN** the program gets the byte 0x7F once

#### Scenario: The input method confirms the last letter and asks to delete it

- **WHEN** the composition is `ㅇ`, and the input method answers Backspace with the confirmed text `ㅇ` and the command to delete the character before the cursor
- **THEN** nothing is shown at the cursor, and the program gets nothing

### Requirement: Hanja is chosen at the cursor

The window of the input method for Hanja opens beside the composition, and the choice takes the place of the composition. When the user leaves that window without a choice, the program gets the composition as it was typed, and it does not get the key that closed the window.

#### Scenario: A choice

- **WHEN** the composition is `한`, the user presses Option-Return and chooses `韓`
- **THEN** the window of the choices opens beside the cell of the cursor
- **AND** the program gets `韓` and no `한`

#### Scenario: No choice is made

- **WHEN** the choices are open for the composition `한`, and the user presses Escape
- **THEN** the choices close, and the program gets `한` once and no Escape

#### Scenario: A screen of another scale

- **WHEN** the window of the app moves to a screen of scale 1, and the user asks for Hanja there
- **THEN** the choices open beside the cell of the cursor on that screen

#### Scenario: The second syllable of a word

- **WHEN** the user types the letters of `한글`, presses Option-Return and chooses `契`
- **THEN** the program gets `한契`

## ADDED Requirements

### Requirement: The window program of macOS tells an input method only of the text that it holds

The window program of macOS holds the open composition and, while the input method works on a key, the text that it confirmed at that key, which stands before the composition. It tells the input method the letters of that text, the composition, the part of it that the input method chose, and where each letter stands on the screen. A text that the input method puts in the place of one that it confirmed at the same key replaces it. While the window program holds nothing, it tells of an empty text whose cursor stands at its start. Neither what a program or a field got already, nor what a terminal shows, nor what is selected in one is told.

#### Scenario: No composition is open

- **WHEN** the window was opened just now, and in another case the program got `한` and no composition is open
- **THEN** the input method is told that no composition is open, and of an empty text whose cursor stands at its start

#### Scenario: A composition is open

- **WHEN** the input method gave the composition `한글` and chose its second syllable
- **THEN** it is told that `한글` is the composition, that its second letter is `글` and that the second syllable is chosen
- **AND** the first syllable stands at the cell of the cursor on the screen, and the second as far to its right as `한` is wide

#### Scenario: A text that was confirmed at the same key

- **WHEN** the input method confirms the composition `한` at a key, asks for the letter before the cursor while it works on that key, and puts the composition `韓` in the place of that letter
- **THEN** it is told `한`, with the cursor behind it
- **AND** the composition is `韓`, and the program gets no `한`

#### Scenario: The app ended the composition

- **WHEN** the composition is `다`, and the user clicks in the terminal
- **THEN** the input method is told that no composition is open, and of an empty text whose cursor stands at its start

#### Scenario: A text is selected in the terminal

- **WHEN** `abc` is selected in the terminal, and no composition is open
- **THEN** the input method is told of an empty text, and of no `abc`

#### Scenario: A word of two syllables

- **WHEN** the input source is the 2-Set Korean of Apple, and the user types the letters of `한글` and presses Enter
- **THEN** `ㅎ`, `하`, `한`, `ㄱ`, `그` and `글` are the compositions in turn, with `한` confirmed before `ㄱ`
- **AND** the program gets `한글` and one Enter
