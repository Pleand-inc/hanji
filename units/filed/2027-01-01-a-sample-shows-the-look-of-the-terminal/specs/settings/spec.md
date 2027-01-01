## ADDED Requirements

### Requirement: A sample shows the look of the terminal over the rows of `모양`

Between the title `모양` and its rows stands a sample of a terminal. The app draws it with what is in force: the fonts, the size of the text that the window draws, the colours of the appearance, the opacity, the shape of the cursor, its blinking and the bright bold letters. It holds these three rows, of which `통과` is bold and green, and the cursor after the last `$ `:

```text
$ pnpm run test
통과 84개, 한글과 English 123
$
```

#### Scenario: The sample of a person without a configuration

- **WHEN** a person without a configuration opens the settings
- **THEN** between the title `모양` and the row `글꼴` the sample shows the three rows at the size of the terminals, 14 points, in the colours of the appearance, `통과` bold in its green, and a filled block cursor after the last `$ ` that does not blink

#### Scenario: A choice shows in the sample

- **GIVEN** the open settings
- **WHEN** the person clicks `+`, chooses `막대`, and turns on `커서 깜빡임` and `굵은 글자 밝게`, one after the other
- **THEN** after each choice the sample shows it: its letters at 15 points, a bar as the cursor, a cursor that comes and goes, and `통과` in the bright green
- **AND** the sample is as large as before and stands where it stood

#### Scenario: Another font

- **WHEN** the person chooses another font in the row `글꼴`
- **THEN** the sample shows its letters in the fonts in which the terminals show theirs, the Korean ones too

#### Scenario: A size and a colour that no row of the settings gave

- **GIVEN** a file of the person that gives the terminals the `:background` `#123456`
- **WHEN** the person presses `cmd+=` twice, and then opens the settings
- **THEN** the letters of the sample are as large as those of the terminals, 16 points, on `#123456`

#### Scenario: A background that lets through

- **WHEN** the person chooses `80%` in the row `배경의 진하기`
- **THEN** the background of the sample has an opacity of 0.8 over the colour behind it, and its letters are whole

### Requirement: The sample keeps the row with the cursor in view

Where the three rows are higher than the room in the sample, the upper ones are left out, and the row with the cursor stays. A single row that is higher than that room is shown whole, and reaches into the space under it. A row that is wider than that room is cut at its end. The room between the edge of the sample and its letters is its own, and does not follow `:window-padding-x`.

#### Scenario: A large size

- **WHEN** the size makes a row 24, then 25, then 72 and then 84 points high
- **THEN** the sample is as high as before in each case, and shows the three rows, then the two lower ones, and then twice the row with the cursor alone, whole, and draws nothing outside itself

#### Scenario: A narrow window

- **WHEN** the sample is 192 points wide
- **THEN** it shows the beginning of each row, as far as its room goes, and the whole of the last one with the cursor

#### Scenario: A margin of the terminals

- **WHEN** the description gives a `:window-padding-x` of 40
- **THEN** the letters of the sample stand where they stand with one of 0

### Requirement: The cursor of the sample is that of a terminal which has the keys

While the window is active, the cursor of the sample has the shape of the option and blinks when the option says so, also while the settings or a question take the keys. In a window that is not active it is an outline that stands still. It blinks as long as the cursor of a terminal does, and what a program asked of its own cursor changes nothing of it.

#### Scenario: The window is not active

- **WHEN** another app is in front while the settings are open and `커서 깜빡임` is on
- **THEN** the cursor of the sample is an outline that stands still

#### Scenario: The blinking rests

- **GIVEN** open settings in which no key was pressed for 11 s
- **WHEN** the person turns on `커서 깜빡임`, and then does nothing for 11 s
- **THEN** the cursor of the sample comes and goes for 10 s from the choice, and then stays drawn

#### Scenario: A question takes the keys

- **WHEN** a question of the app opens over the settings, and the options give a block
- **THEN** the cursor of the sample is still a filled block

#### Scenario: A program asked for another cursor

- **WHEN** the settings open over a terminal whose program asked for a bar that blinks, and in another case hid its cursor, and the options give a block that does not blink
- **THEN** the cursor of the sample is a filled block that does not blink in both
- **AND** it blinks over a program that asked for a steady cursor while `커서 깜빡임` is on

### Requirement: The sample takes no input

The sample takes no click, no key and no selection, and the wheel over it scrolls the settings. It scrolls with the rows, is cut at the edge of their place, and is covered by what covers the settings.

#### Scenario: A press on the sample

- **WHEN** the person clicks the sample, drags over it and types a letter
- **THEN** nothing is selected, no program gets a byte, the sample shows what it showed, and the arrow is the shape of the mouse over it

#### Scenario: The sample scrolls with the rows

- **WHEN** the wheel is turned over the sample until a part of it is over the upper edge of the place of the settings, and then until all of it is
- **THEN** the lower part of the sample is drawn at its place in the first case, and nothing of it over that edge; and in the second no row and no cursor of it is drawn

#### Scenario: A window that ends in the sample

- **WHEN** the window is so low that its lower edge lies in the middle of the sample
- **THEN** the upper part of the sample is drawn at its place, and nothing of it under the edge of the place of the settings

#### Scenario: Something over the settings

- **WHEN** a question of the app, a notice or the panel for other computers stands over the settings
- **THEN** it covers the sample where the two meet
