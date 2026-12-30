# window

## ADDED Requirements

### Requirement: What the app draws by itself has the measures of the default configuration

The app draws four things without the parts of the configuration: the panel of the computers, a question, a text in the place of a terminal, and a window without a holder. Their measures are those that the default configuration gives to its parts:

| Measure | Value | Token of the default configuration |
| --- | --- | --- |
| The size of a text | 13 points | `text-name` |
| The size of the words of a button and of a supporting text | 12 points | `text-small` |
| The height of a button | 28 points | `size-control` |
| The least width of a button | 56 points | `size-button` |
| The least height of a row | 46 points | `size-row` |
| The gap between two buttons | 8 points | `spacing-in-row` |
| The radius of the corners of a button and of a field | 6 points | `radius-control` |
| The radius of the corners of a surface | 10 points | `radius-group` |

The title of the panel has 16 points and a title under it 13, both in bold, the digits of a code have 28 points in bold, and an edge is 1 point wide. The default configuration has no token for these.

A token that the person sets changes the parts of the configuration and none of these measures.

#### Scenario: The measures as committed

- **WHEN** each measure of the table is compared with its token in the default configuration
- **THEN** the two are equal

#### Scenario: The measures as drawn in the panel

- **WHEN** the panel of the computers is open on a device in a personal group with another computer
- **THEN** `컴퓨터 선택` has 16 points and `내 기기` 13, both in bold, the name of the other computer 13 and the words of `관리` 12
- **AND** each button is 28 points high and 56 or more wide, each row is 46 or more high, and two buttons beside each other stand 8 apart
- **AND** the corners of a button have a radius of 6 points and those of a surface of 10, and each edge is 1 point wide

#### Scenario: The digits of a code

- **WHEN** the panel shows a code for a new device
- **THEN** its digits have 28 points, in bold

#### Scenario: The other three as drawn

- **WHEN** the app asks whether to paste several lines, a text stands in the place of the terminal of a program that ended, and a window has no holder
- **THEN** each text has 13 points and the words of each button 12, each button is 28 points high, and the corners of a button have a radius of 6
- **AND** the question and the text in the place of the terminal stand on a surface whose corners have a radius of 10 points and whose edge is 1 wide

#### Scenario: Sizes that the person sets

- **GIVEN** a line `set` for each token of the table, with another value than that of the default configuration
- **WHEN** the panel of the computers is open, and after that a question
- **THEN** both have the measures of the table, and the button `새 탭` of the agent list has the height that the person set

### Requirement: A button that the app draws shows whether it is the first choice

A button of these four is wider than its words, with a blank at each side, and shows them in its middle. The first choice is filled with the colour of the text, and its words have the colour of the background. Another button has an edge and no fill, and its words have the colour of the text. While a try to reach the holder runs, `다시 시도` is filled with the colour halfway between the text and the background.

#### Scenario: A first choice and another button

- **WHEN** the app asks whether to paste several lines, and in another case the list of computers is open on a device in no group
- **THEN** `붙여넣기` and `내 기기 만들기` are filled with the colour of the text, with their words in the colour of the background
- **AND** `취소` and `조직 만들기` have an edge and no fill, with their words in the colour of the text
- **AND** the words of each stand in the middle of its button

#### Scenario: The only button

- **WHEN** a window shows that no tab is open, with `새 탭`, and in another case that it has no holder, with `다시 시도`
- **THEN** the button is filled with the colour of the text, with its words in the colour of the background and in its middle

#### Scenario: Words that are wider than the least width

- **WHEN** the panel shows `연결 설정 새로 하기`
- **THEN** the button is wider than its words by 24 points or more

#### Scenario: A try runs, and ends without a holder

- **WHEN** a window without a holder tries to reach it, and the try fails
- **THEN** `다시 시도` was filled with the colour halfway between the text and the background during the try, and is filled with the colour of the text after it
- **AND** its words had the colour of the background both times

### Requirement: The quiet colours of what the app draws are mixed from the text and the background

The colours of these four come from the text and the background of the terminals, so a look of the person reaches them. An edge and the line between two rows have 20% of the text in the background, a surface under rows 3%, and what is chosen 10%. A supporting text has 75%, or the full colour of the text where the mix would have a contrast below 4.5 to 1 with a surface or with what is chosen.

A supporting text is a note or a sentence of a row, the digits under the name of a device, and the line that names the relay. Digits that a person compares with those on another device and the code that a person types have the full colour of the text.

#### Scenario: Black on white

- **GIVEN** a look with the text `#000000` and the background `#ffffff`
- **WHEN** the panel of the computers is open
- **THEN** the edge of `닫기` and that of a surface are `#cccccc`, and so is the line between two rows
- **AND** the surface under its rows is `#f7f7f7`, the row that is chosen `#e6e6e6`, and the digits of this computer and the line that names the relay are `#404040`

#### Scenario: Black on white in the other three

- **GIVEN** a look with the text `#000000` and the background `#ffffff`
- **WHEN** the app asks a question, shows a text in the place of a terminal, and has a window without a holder
- **THEN** their texts are `#000000`, a first choice is filled with `#000000`, and the edges of `취소` and of a surface are `#cccccc`

#### Scenario: The field of a name

- **GIVEN** a look with the text `#000000` and the background `#ffffff`
- **WHEN** the panel asks for the name of an organization
- **THEN** the edge of the field is `#cccccc`

#### Scenario: The looks as shipped

- **WHEN** the panel of the computers is open in the light and in the dark appearance of the default configuration
- **THEN** the digits of this computer have a contrast of 4.5 to 1 or more with what they stand on, and are not in the full colour of the text

#### Scenario: A look whose mix cannot be read

- **GIVEN** the background `#ffffff` and the text `#767676`, whose mix cannot be read on a surface, or the text `#404040`, whose mix can be read there and not on what is chosen
- **WHEN** the panel of the computers is open
- **THEN** the digits of this computer have the colour of the text

#### Scenario: Digits that a person compares

- **WHEN** a person types a code on this computer, and another device shows the digits of this computer to compare
- **THEN** the digits of this computer have 13 points here, in the full colour of the text
