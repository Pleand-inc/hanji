## ADDED Requirements

### Requirement: Each target has a background for the pointer and one for a press

Each node of an example that names a command for a click has a `:hover-background` and a `:pressed-background`. In the components of the default configuration the second is `color-background-shown`, which is the background of a shown row and of a chosen choice, so that what is pressed looks as what is taken. The check of the targets fails on a node with such a command that lacks one of the two, and names the example, the command and the property.

#### Scenario: The targets as committed

- **WHEN** the check of the targets reads each example of the default configuration in both appearances
- **THEN** it passes, and the `:pressed-background` of each target is the value of `color-background-shown` of that appearance

#### Scenario: A target without one of the two

- **WHEN** the check runs, one at a time, on an example of a row with a command for a click that has no `:hover-background`, and on one that has no `:pressed-background`
- **THEN** it fails on each and names the example, the command and the property

## MODIFIED Requirements

### Requirement: A component in a slot is the component of its example

For each slot of a ready entry of the catalogue that holds a component, the check of joined components compares, in the light and in the dark appearance, what an example of the entry of the slot draws in that slot with an example of the held component: the nodes have the same properties, which are each value that the function of a node takes, the radius and the weight of a text among them, the texts, the signs, the labels, the commands for a click, a double click and a secondary click, and the tab that a drag moves. Where a slot holds its component more than once, as the rows of the agent list, each further one has the sizes of the first: as many children at each node, the size of each text, and the width, the height, the padding, the gap and the radius of each node. What stands in a slot of a further one is left out of this, because one row of a setting holds two choices and another three. So is the second line of a row of a setting, because a setting that tells no value has none. The further rows of the settings are those of each of their groups. The check compares the properties of the nodes and not where the layout puts them, because the region around a component differs from one example to the other. The pairs are these:

| Slot | In the example | The example of the component |
| --- | --- | --- |
| `mark` of `C-1` | the mark of `목록의 줄/오류` | `상태의 표시/오류` |
| `rows` of `C-4` | the first row of `에이전트 목록/탭 여럿` | `목록의 줄/작업 중` |
| `foot` of `C-4` | the first button of `에이전트 목록/탭 없음` | `단추/새 탭` |
| `end` of `C-5` | the button of `탭 줄/탭 셋` | `단추/새 탭` |
| `control` of `C-8`, for `C-7` | the first choice of `설정의 줄/여럿 중 하나` | `고르는 칸/고른 것` |
| `control` of `C-8`, for `C-3` | the button of `설정의 줄/고르는 창` | `단추/고르기` |
| `head` of `C-9` | the button at the top of `설정 화면/고를 수 있음` | `단추/닫기` |
| `rows` of `C-9` | the first row of `설정 화면/고를 수 있음` | `설정의 줄/고르는 창` |
| `list` of `P-1` | the agent list of `창/탭 여럿` | `에이전트 목록/탭 여럿` |

The check fails on a difference and names the two examples and the appearance, and it fails on a component that a slot of a ready entry holds and that has no pair, and names the entry and the slot. A proposed entry has no example to compare.

#### Scenario: The joined components as committed

- **WHEN** the check of joined components runs on the default configuration and the catalogue
- **THEN** it passes for the nine pairs, and each component that a slot of the catalogue holds has its pair

#### Scenario: A list that draws its rows by itself

- **WHEN** the check runs on a default configuration in which the agent list writes its rows itself and they differ from the row of the list, one at a time, in the size of the name, in the weight of the name, in the height, in the radius, in the background, in the place text, in the gap between the name and the place text, in the sign, in the colour of the place text, in the label, in the command for a click, in having no command for a double click, in having none for a secondary click, and in naming no tab that a drag moves
- **THEN** it fails on each and names `에이전트 목록/탭 여럿` and `목록의 줄/작업 중`

#### Scenario: The other properties of a row that the list draws by itself

- **WHEN** the check runs on a default configuration in which the agent list writes its rows itself and they differ from the row of the list, one at a time, in the `:width`, `:align`, `:hover-background`, `:pressed-background`, `:border`, `:border-top`, `:border-bottom`, `:border-left` and `:border-right` of the row, in the `:grow` of the column of its texts, and in the `:font`, `:text-align`, `:name-of` and `:find-field` of its name
- **THEN** it fails on each and names `에이전트 목록/탭 여럿` and `목록의 줄/작업 중`

#### Scenario: A further row that is not the row of the list

- **WHEN** the check runs on a default configuration in which the agent list builds its first row with the row of the list and writes each further row itself, one at a time, with another height and with another size of the name
- **THEN** it fails on each and names `에이전트 목록/탭 여럿`

#### Scenario: A further row with another count of children or another box

- **WHEN** the check runs on a default configuration in which the agent list builds its first row with the row of the list and writes each further row itself, one at a time, without the line of the place text, with another width, with another padding, with another gap and with another radius
- **THEN** it fails on each and names `에이전트 목록/탭 여럿`

#### Scenario: A further row of the settings

- **WHEN** the check runs on the default configuration as committed, whose rows of settings hold no, one, two or three choices or buttons and one line or two, and then on one in which the settings write each further row themselves with another height
- **THEN** it passes on the first, and fails on the second and names `설정 화면/고를 수 있음`

#### Scenario: A row of a further group of the settings

- **WHEN** the check runs on a default configuration in which the settings build each row of the first group with the row of a setting, and write the rows of the other groups themselves with another padding
- **THEN** it fails and names `설정 화면/고를 수 있음`

#### Scenario: Each other pair

- **WHEN** the check runs on a default configuration in which, one at a time, the row puts a button into the place of its mark, the agent list and the tab bar write a `새 탭` of their own with another padding, the row of a setting writes a choice and a button of its own with another radius, the settings write a `닫기` and a first row of their own with another padding, and the window draws a list without the buttons
- **THEN** it fails on each and names the two examples of the pair

#### Scenario: A difference in one appearance alone

- **WHEN** the check runs, one at a time, on a default configuration in which the agent list gives its rows another colour of the name when the appearance is dark, and on one in which it does so when the appearance is light
- **THEN** it fails on each and names the two examples and that appearance, and not the other

#### Scenario: A slot without a pair

- **WHEN** the check runs with a catalogue in which `C-1` has a second slot, `end`, that holds `C-3`
- **THEN** it fails and names `C-1` and `end`

#### Scenario: A slot of a proposed entry

- **WHEN** the check runs with a catalogue in which `C-1` stands as proposed and has a second slot, `end`, that holds `C-3`
- **THEN** it does not fail on that slot

### Requirement: The mark of a state is one sign in a place of a fixed width

The mark of a state takes a state, the name that is read for it, and the look. It is `size-mark` wide in every state. It shows `◆` for waiting for the person, `✕` for an error, `✓` for done, `○` for idle, `■` for a tab whose agent ended and `□` for one that is off, at `text-small`, a turning sign of that size while the agent works, and nothing for a tab without a status. Its colour is `color-text-waiting`, `color-text-error` and `color-text-done` for the first three states and `color-text-quiet` for every other. It carries the name as its `:label`, and it is no target.

#### Scenario: The four signs and the turning sign

- **WHEN** the mark is built for waiting, for an error, for done, for idle and for working, in the light appearance
- **THEN** it shows `◆` in `#8a4300`, `✕` in `#a8221b`, `✓` in `#1b642a`, `○` in `#55555c` and a turning sign in `#55555c`, each at 12 points in a place 14 points wide

#### Scenario: The signs of a tab whose agent does not run

- **WHEN** the mark is built for a tab whose agent ended and for one that is off, in the light appearance
- **THEN** it shows `■` for the first and `□` for the second, each in `#55555c` at 12 points in a place 14 points wide

#### Scenario: The states without a sign

- **WHEN** the mark is built for a tab without a status
- **THEN** it shows nothing, in a place 14 points wide

#### Scenario: The name of a mark

- **WHEN** the mark is built with the name `작업 중`
- **THEN** its label is `작업 중`, and no click runs a command on it

### Requirement: The row of the shown tab is told by its background and by the weight of its name

The row of the tab that the window shows has `color-background-shown`, under the pointer and while it is pressed too, and its name is bold. Every other row has `color-background-panel`, `color-background-hover` under the pointer, `color-background-shown` while it is pressed, and a name of regular weight.

#### Scenario: The shown row and another row

- **WHEN** the row is built for a shown tab and for another, in the dark appearance
- **THEN** the first has `#3f3f46` as its background, under the pointer and while it is pressed, and a bold name, and the second `#232326`, `#34343a` under the pointer, `#3f3f46` while it is pressed and a regular name

### Requirement: The button runs one command and is named by its words

The button takes its words, the command that it runs, the look, and in the row of a setting the name of that setting. It is `size-button` wide and `size-control` high, whatever its words, with a line of `color-border-edge` on each side, a padding of `spacing-control`, corners of `radius-control` and its words centred in its width and in its height at `text-small` in `color-text-primary`. Words that do not fit are cut with an ellipsis, as the spec `window` says of a text. It draws no background of its own, `color-background-hover` under the pointer, and `color-background-shown` while it is pressed. A click on it runs the command. The `:label` of a button with the name of a setting is that name, a space and its words.

#### Scenario: The button `새 탭`

- **WHEN** the button is built with the words `새 탭` and the command `new-tab`, in the light appearance
- **THEN** it is 56 by 28 with corners of 6 and a line of `#cfcfd6` on each side, shows `새 탭` at 12 points in `#1d1d1f`, has no background, `#dedee4` under the pointer and `#cfcfd8` while it is pressed, and its click names `new-tab`
- **AND** the place of its words starts 4 points from its left edge and ends 4 points from its right edge, with its middle at 14 points of the height, and the words are centred in it

#### Scenario: A button with other words

- **WHEN** the button is built with the words `닫기` and the command `close-tab`
- **THEN** it shows `닫기`, and its click names `close-tab`

#### Scenario: Words that do not fit

- **WHEN** the button is built with the words `다시 시작하기`
- **THEN** it is 56 by 28, and its document ends the words with an ellipsis

#### Scenario: A button of a setting

- **WHEN** the button is built with the words `고르기` and the command `choose-new-tab-folder`, once with the name `새 탭의 폴더` and once without a name
- **THEN** both show `고르기` alone, the first has the label `새 탭의 폴더 고르기`, and the second is read as `고르기`

### Requirement: The tab bar holds one tab for each tab and the button after them

The tab bar takes the view. It is a row with a padding of `spacing-bar` and `spacing-bar` between its children, which are centred in its height: one tab for each tab of the view, in their order, and after them the button with the words `새 탭`, which runs `new-tab`. A tab of the bar is `size-control` high, shares the width that the button leaves equally with the other tabs, and has a padding of `spacing-control` and corners of `radius-control`. It shows the name of its tab at `text-small` in `color-text-primary`. It has the backgrounds and the weight of the name of a shown row for the tab that the window shows, and those of another row otherwise, as the requirement `The row of the shown tab is told by its background and by the weight of its name` gives them. A click on it runs `select-tab` with the `:id` of its tab.

#### Scenario: A bar with three tabs

- **WHEN** the tab bar is built in a place of 480 by 40 points with the tabs `로그인`, `결제` and `정산`, in this order, of which the second is shown, in the light appearance
- **THEN** it holds the tabs `로그인`, `결제` and `정산` in this order, of equal width and 28 points height with corners of 6, and after them the button `새 탭` of 56 by 28, each 4 points from its neighbour and from the left and the right edge of the bar, and each from 6 to 34 points of the height
- **AND** the name of each tab starts 4 points from the left edge of its tab, at 12 points in `#1d1d1f`
- **AND** the tab `결제` has `#cfcfd8`, under the pointer and while it is pressed too, and a bold name, and the other two `#f3f3f5`, `#dedee4` under the pointer, `#cfcfd8` while they are pressed, and a regular name

#### Scenario: The clicks of the bar

- **WHEN** the tab bar is built with a tab with the `:id` 2
- **THEN** the click of that tab names `select-tab` with 2, and the click of the button `new-tab`

### Requirement: The find bar holds the text that is looked for and its count

The find bar takes the view and the table of the search that the spec `lisp` gives. It is a row as wide as its place on `color-background-panel`, with `color-border-edge` on each side and a padding of `spacing-control`, which makes it 36 points high. It holds, `spacing-in-row` apart, a box of `size-control` with `color-background-shown`, corners of `radius-control` and a padding of `spacing-control`, in which the field stands at `text-small` in `color-text-primary`, and the count at `text-small` in `color-text-quiet`, in a place that reaches to the padding at the right edge. The box and the count are centred in the height of the bar. The box takes three parts of the width and the count two, whatever they hold. The count shows the place of the current match, `/` and the number of the matches, with `+` after it when there are more, `없음` without a match, and nothing while the number is not known. The field is read as `찾을 글`. The bar holds no target.

#### Scenario: The bar with a match

- **WHEN** the find bar is built in a place 480 points wide for `error` with the second of three matches, in the light appearance
- **THEN** it is 480 by 36 on `#f3f3f5` with a line of `#cfcfd6` on each side, and shows `error` at 12 points in `#1d1d1f` in a box with `#cfcfd8` and corners of 6, and `2/3` at 12 points in `#55555c`, in a place that ends 4 points from the right edge

#### Scenario: The shares of the box and of the count

- **WHEN** the find bar is built in a place 476 points wide
- **THEN** the box is 276 by 28 and starts 4 points from the left and from the upper edge of the bar, the place of its words starts 4 points from the left edge of the box and ends 4 points from its right edge, and the place of the count starts 8 points after the box and is 184 wide

#### Scenario: The box and the count at one height

- **WHEN** the find bar is built for `error` with the second of three matches
- **THEN** the middle of the box and the middle of the place of the count are both 18 points under the upper edge of the bar

#### Scenario: A long text in the field

- **WHEN** the find bar is built in a place 476 points wide with a text of 200 letters in the field
- **THEN** the box is 276 wide and the place of the count 184, as with a short text

#### Scenario: What the count shows

- **WHEN** the find bar is built with an empty field, with `e` while the number of its matches is not known yet, with no match, with the first of three, and with the first of 10,000 when there are more
- **THEN** the count shows nothing, nothing, `없음`, `1/3` and `1/10000+`

#### Scenario: A longer count

- **WHEN** the find bar is built with the count `1/3` and with the count `9999/10000+`
- **THEN** the box of the field has the same place and size in both

#### Scenario: A narrow place

- **WHEN** the find bar is built in a place 240 points wide, which is the narrowest that a terminal gets, with the longest count, `10000/10000+`
- **THEN** the place of the count is wider than the 82.82 points that these words take at `text-small` in the font of macOS

#### Scenario: The name of the field

- **WHEN** the find bar is built for `error` with the second of three matches
- **THEN** VoiceOver reads the field as `찾을 글`, and no node of the bar names a command

### Requirement: The choice shows one value that can be chosen

The choice takes the name of what is chosen, the words of its value, whether it is the chosen one, the command with its arguments, and the look. It is `size-choice` wide, whatever its words, and as high as the inside of the frame around it, with a padding of `spacing-control` and corners of `radius-choice`, and shows its words centred in its width and in its height at `text-small` in `color-text-primary`. The chosen one has `color-background-shown`, under the pointer and while it is pressed too, and bold words, and each other no background, `color-background-hover` under the pointer, `color-background-shown` while it is pressed and words of regular weight. Its `:label` is the name, the words and, for the chosen one, `고름`, with a comma between two of them. A click runs the command, also on the chosen one.

#### Scenario: A chosen value and another one

- **WHEN** the choices `켬`, which is chosen, and `끔` are built for `알림` in their frame in the light appearance
- **THEN** both are 44 by 24, the first has `#cfcfd8`, under the pointer and while it is pressed too, bold words and the label `알림, 켬, 고름`, and the second no background, `#dedee4` under the pointer, `#cfcfd8` while it is pressed, regular words and the label `알림, 끔`
- **AND** both have corners of 4 and words at 12 points in `#1d1d1f`, centred in a place that starts 4 points from the left edge and ends 4 points from the right edge, with its middle at 12 points of the height

#### Scenario: Words that are wider than a choice

- **WHEN** the choices `켬` and `다시 시작하기` are built in one frame
- **THEN** both are 44 by 24

#### Scenario: The command of a choice

- **WHEN** the choices `켬`, which is chosen, and `끔` of `알림` are built with the command `save-setting` and the arguments `:notifications` and `#t`, and `:notifications` and `#f`
- **THEN** the click of each names `save-setting` with its two arguments

#### Scenario: The words of the settings fit

- **WHEN** a choice is built, chosen and not chosen, with each of the words that the spec `settings` offers
- **THEN** its document shows the words whole
