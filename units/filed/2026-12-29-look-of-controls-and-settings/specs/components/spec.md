# components

## ADDED Requirements

### Requirement: The choices of one setting stand in one frame

The row of a setting puts its choices into one frame: a row `size-control` high with a line of `color-border-edge` on each side, corners of `radius-control` and a padding of `spacing-track`. The choices stand in it side by side without a gap, each as high as the inside of the frame, which is the height that the padding leaves and never less than 0. A line of the person that sets `spacing-track` or `size-control` to a value in its range is applied without a fault, also when it leaves no height. The frame is as wide as its choices and its padding. It has no background, and it is no target. A row without a choice has no frame.

#### Scenario: The frames of two and of three choices

- **WHEN** the row `알림` with `켬` chosen and the row `커서 모양` with `네모` chosen are built in the light appearance
- **THEN** the frame of `알림` is 92 by 28 and that of `커서 모양` 136 by 28, each with corners of 6 and a line of `#cfcfd6` on each side, and neither has a background or names a command
- **AND** in each frame the first choice starts 2 points from the left edge, each further one starts where the one before it ends, the last ends 2 points from the right edge, and each starts 2 points from the upper edge and ends 2 points from the lower one

#### Scenario: A row with buttons, and one with nothing to choose

- **WHEN** the row `글자 크기` is built with its two buttons, and once more with the size that `init.scm` sets
- **THEN** neither row holds a frame

#### Scenario: A frame that leaves its choices no height

- **WHEN** a file of lines holds `set spacing-track 14`, another one `set size-control 4`, and a third one both, and the settings are built with each
- **THEN** each time no line is left out, the configuration loads, and each choice of the settings is 0 points high

### Requirement: The rows of a group stand on one raised surface

A group of the settings is a column as wide as its place on `color-background-raised`, with corners of `radius-group` and a padding of `spacing-row`. Its rows stand under each other without a gap.

#### Scenario: A group in each appearance

- **WHEN** the settings are built in a place of 960 by 800 points with every option free, in the light appearance and in the dark one
- **THEN** each of the four groups has corners of 10, and the background `#fbfbfc` in the light appearance and `#2a2a2e` in the dark one

#### Scenario: The places of the rows of a group

- **WHEN** the settings are built in a place of 960 by 800 points with every option free
- **THEN** the first group is 196 points high, its first row is 932 by 46 and starts 6 points from the left and from the upper edge of the group, and each further row starts where the row before it ends

### Requirement: A line parts two rows of a group

A line of `color-border-edge` stands at the lower edge of each row of a group of the settings but the last one, and takes no height.

#### Scenario: The lines of a group

- **WHEN** the settings are built with every option free, in the light appearance
- **THEN** in each of the four groups each row but the last has a line of `#cfcfd6` at its lower edge, and `시작할 때 최대화`, `굵은 글자 밝게`, `Option 키` and `에이전트에게 맡기기`, the last rows of their groups, have none

#### Scenario: A group with one row

- **WHEN** the settings are built on Windows with every option free
- **THEN** the group of `선택하면 복사` is 58 points high and holds no line

## MODIFIED Requirements

### Requirement: Each component has an example of each of its states

The default configuration declares these examples in `examples.scm`, in the order of the table, each named with the Korean name of its entry, `/`, and the state.

| Entry | Size in points | States |
| --- | --- | --- |
| `목록의 줄` | 224 by 46 | `상태 없음`, `작업 중`, `쉬는 중`, `기다림`, the row of a tab that waits for a permission, `오류`, `완료`, `꺼짐`, `끝남`, each of a tab that the window does not show, then `보이는 탭`, the row of a shown tab without a status, `일하는 곳 없음`, the row of `상태 없음` without a place text, and `긴 이름`, the row of a tab with a name and a place text of 80 characters each that waits for a permission |
| `상태의 표시` | 30 by 30 | `없음`, `기다림`, `오류`, `완료`, `쉬는 중`, `작업 중`, `꺼짐`, `끝남` |
| `단추` | 60 by 40 | `새 탭`, `고르기`, the button of the row `새 탭의 폴더`, and `닫기` |
| `에이전트 목록` | 240 by 480, and 240 by 320 for `넘치는 목록` | `탭 여럿`, the five tabs of `창/탭 여럿`, `탭 없음`, and `넘치는 목록`, 64 tabs |
| `탭 줄` | 480 by 36 | `탭 셋`, three tabs of which the second is shown |
| `찾기 줄` | 480 by 36 | `빈 칸`, an empty field, `맞은 곳`, `error` with the second of three matches, `없음`, `zzz` without a match, and `너무 많음`, `e` with the first of more than 10,000 |
| `고르는 칸` | 60 by 40 | `고른 것`, the value `켬` of `알림`, which is chosen, and `고르지 않은 것`, its value `끔`, which is not, each alone in the frame that the row of a setting puts around its choices |
| `설정의 줄` | 464 by 46 | `여럿 중 하나`, the row `알림` with `켬` chosen, `고르는 창`, the row `새 탭의 폴더` with `~/`, `올리고 내림`, the row `글자 크기` with 14, `파일이 정한 값`, that row with 15 from `init.scm`, `macOS가 막은 알림`, and `긴 값`, the row `새 탭의 폴더` with a folder of 80 characters |
| `설정 화면` | 960 by 800, and 240 by 320 for `좁은 화면` | `고를 수 있음`, every option free, `파일이 정한 값`, the size and the font from `init.scm`, `기본 설정을 쓰는 중`, and `좁은 화면`, the options of the first |
| `창` | that of its view | `탭 여럿`, five tabs, each with a place text: one that works, one that waits for a permission and is shown, one that is done and not seen, one that is idle, and one whose agent ended; `탭 없음`; `서랍 열림`, two tabs, the first with a place text and the second without one, with the drawer of the shown one open; and `좁은 창`, the tabs of `탭 여럿` in a window of 480 by 320 points |

Each tab of the examples of `목록의 줄`, of `에이전트 목록` and of `창` has a place text, but for that of `목록의 줄/일하는 곳 없음` and the second of `창/서랍 열림`. The examples of `창` are declared with `define-window-example`, and the others with `define-example`. An example of the mark, of the button, of the agent list and of the tab bar, none of which draws a background of its own, stands on `color-background-panel`, and one of the row of a setting and of the choice on `color-background-raised`, the surface of a group of the settings. The four kinds of waiting look the same, so one example shows them. The row whose name is being edited and the row that is dragged have no example: the app draws that field and the line of a drag outside the tree of the part, as the spec `window` says. What macOS draws has none either: the menus, the folder panel and the notifications.

#### Scenario: The examples of the default configuration

- **WHEN** `hanji draw --list` runs without a configuration of the user
- **THEN** the list holds the 11 names of `목록의 줄`, the 8 of `상태의 표시`, the 3 of `단추`, the 3 of `에이전트 목록`, `탭 줄/탭 셋`, the 4 of `찾기 줄`, the 2 of `고르는 칸`, the 6 of `설정의 줄`, the 4 of `설정 화면` and the 4 of `창`, in the order of the table, and no other

#### Scenario: The forms and the sizes of the examples

- **WHEN** the forms of `examples.scm` are read
- **THEN** the four examples of `창` are declared with `define-window-example` and the 42 others with `define-example`, with the sizes of the table

#### Scenario: The rows of the other examples have place texts

- **WHEN** the documents of `목록의 줄/보이는 탭`, `에이전트 목록/탭 여럿`, `에이전트 목록/넘치는 목록` and `창/좁은 창` are written
- **THEN** each row of each of them shows a place text under its name

#### Scenario: Each state of a row

- **WHEN** the document of each of the first eight examples of `목록의 줄` is written in the light appearance
- **THEN** each shows the mark that the spec `tabs` gives the state, the name, the place text under it and no words of the state, on `color-background-panel`

#### Scenario: The shown row and the long name

- **WHEN** the documents of `목록의 줄/보이는 탭` and of `목록의 줄/긴 이름` are written
- **THEN** the first shows no mark, a bold name and `color-background-shown`, and the second the mark `◆`, and a name and a place text that each end with an ellipsis

#### Scenario: A row with a place text and one without

- **WHEN** the documents of `목록의 줄/상태 없음` and of `목록의 줄/일하는 곳 없음` are written
- **THEN** both show the same name at the same place, the first a place text under it and the second nothing

#### Scenario: Each mark

- **WHEN** the document of each example of `상태의 표시` is written
- **THEN** `없음` shows no sign, `기다림` shows `◆`, `오류` shows `✕`, `완료` shows `✓`, `쉬는 중` shows `○`, `작업 중` shows a turning sign, `꺼짐` shows `□`, and `끝남` shows `■`

#### Scenario: The examples of the agent list

- **WHEN** the three examples of `에이전트 목록` are built and their documents written
- **THEN** `탭 여럿` shows five rows above the buttons `새 탭` and `열기`, the second with `color-background-shown` and the mark `◆`; `탭 없음` shows the two buttons and no row; and the tree of `넘치는 목록` holds 64 rows, of which its document shows those that fit above the buttons in 320 points

#### Scenario: The example of the tab bar

- **WHEN** the document of `탭 줄/탭 셋` is written
- **THEN** it shows three tabs and the button `새 탭`, and the second tab alone has `color-background-shown`

#### Scenario: The examples of the window

- **WHEN** the documents of the four examples of `창` are written
- **THEN** `탭 여럿` shows five rows, each with a place text, the first with a turning sign, the second with `◆` and `color-background-shown`, the third with `✓`, the fourth with `○` and the fifth with `■`; `탭 없음` shows no row; `서랍 열림` shows two rows, the first with a place text and the second without, and the region of the drawer below that of the agent terminal; and `좁은 창` is 480 by 320 points with the five rows, each whole

#### Scenario: The examples of the buttons, of the find bar and of the choice

- **WHEN** the documents of the examples of `단추`, `찾기 줄` and `고르는 칸` are written
- **THEN** the three buttons show their words whole; `빈 칸` shows no word, `맞은 곳` `error` and `2/3`, `없음` `zzz` and `없음`, and `너무 많음` `e` and `1/10000+`; and `고른 것` shows a bold `켬` and `고르지 않은 것` a regular `끔`, each alone in a frame of 48 by 28 that is seen whole

#### Scenario: The examples of the settings

- **WHEN** the documents of the examples of `설정의 줄` and of `설정 화면` are written
- **THEN** each row of a setting shows its name and what the table names, `긴 값` a second line that ends with an ellipsis, `고를 수 있음` fourteen rows, `파일이 정한 값` two rows without a button that name `init.scm`, `기본 설정을 쓰는 중` twelve rows without a choice and a button, and `좁은 화면` the head and the rows that fit under it

#### Scenario: An example without a background of its own stands on the panel

- **WHEN** the documents of `상태의 표시/오류`, `단추/새 탭`, `에이전트 목록/탭 없음` and `탭 줄/탭 셋` are written in the dark appearance
- **THEN** the background of each document is `#232326`

#### Scenario: An example of a part of a group stands on the raised surface

- **WHEN** the documents of `고르는 칸/고른 것` and `설정의 줄/여럿 중 하나` are written in the dark appearance
- **THEN** the background of each document is `#2a2a2e`

### Requirement: Each target is 24 by 24 points or more

In each example, each target has a box of 24 points or more in its width and in its height. The box is the one that the layout gives the node: a target that a region which scrolls cuts counts by its whole box, because scrolling shows it whole. The check of the components fails on a smaller box and names the example and the command of the target.

#### Scenario: The targets as committed

- **WHEN** the check runs on the examples of the default configuration
- **THEN** it passes: a row of the list is 224 by 46, the button 56 by 28, a choice 44 by 24, and a tab of the tab bar 28 high and wider than 24

#### Scenario: A target that is too low, and one that is too narrow

- **WHEN** the check runs on a default configuration in which `size-control` is 20, and on one in which `size-button` is 20
- **THEN** it fails on each and names `단추/새 탭` with the command `new-tab`

#### Scenario: A choice that its frame makes too low

- **WHEN** the check runs on a default configuration in which `spacing-track` is 3, so that a choice is 22 points high
- **THEN** it fails and names `고르는 칸/고른 것` with the command `save-setting`

#### Scenario: A row that the list cuts

- **WHEN** the check runs on a default configuration in which `spacing-rows` is 6, so that the region of the rows of `에이전트 목록/넘치는 목록` cuts the sixth row after 8 of its 46 points
- **THEN** it does not fail on that row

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

- **WHEN** the check runs on a default configuration in which the agent list writes its rows itself and they differ from the row of the list, one at a time, in the `:width`, `:align`, `:hover-background`, `:border`, `:border-top`, `:border-bottom`, `:border-left` and `:border-right` of the row, in the `:grow` of the column of its texts, and in the `:font`, `:text-align`, `:name-of` and `:find-field` of its name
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

### Requirement: The button runs one command and is named by its words

The button takes its words, the command that it runs, the look, and in the row of a setting the name of that setting. It is `size-button` wide and `size-control` high, whatever its words, with a line of `color-border-edge` on each side, a padding of `spacing-control`, corners of `radius-control` and its words centred in its width and in its height at `text-small` in `color-text-primary`. Words that do not fit are cut with an ellipsis, as the spec `window` says of a text. It draws no background of its own, and `color-background-hover` under the pointer. A click on it runs the command. The `:label` of a button with the name of a setting is that name, a space and its words.

#### Scenario: The button `새 탭`

- **WHEN** the button is built with the words `새 탭` and the command `new-tab`, in the light appearance
- **THEN** it is 56 by 28 with corners of 6 and a line of `#cfcfd6` on each side, shows `새 탭` at 12 points in `#1d1d1f`, has no background and `#e8e8ec` under the pointer, and its click names `new-tab`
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

### Requirement: The agent list holds one row a tab above its buttons

The agent list takes the view. It is a column as high and as wide as its place. Its rows stand in a region that scrolls, with a padding of `spacing-list` and `spacing-rows` between them, one row of the list for each tab in the order of the tabs, each as wide as the region less the padding. Under that region stand, at the left of a row with a padding of `spacing-list` and `spacing-in-row` apart, the button with the words `새 탭`, which runs `new-tab`, and the button with the words `열기`, which runs `open-folders`. The region of the rows takes the height that this row leaves.

#### Scenario: A list with two tabs

- **WHEN** the agent list is built in a place of 240 by 800 points with the tabs `로그인` and then `결제`
- **THEN** the row `로그인` is 224 by 46 at 8 points from the left and from the top, the row `결제` starts 2 points under it, and the button is 56 by 28 with its left edge at 8 and its lower edge at 792
- **AND** the button shows `새 탭`, and its click names `new-tab`

#### Scenario: The second button

- **WHEN** the agent list is built in a place of 240 by 800 points
- **THEN** a button of 56 by 28 that shows `열기` has its left edge at 72 and its lower edge at 792, and its click names `open-folders`

#### Scenario: A list with more rows than fit

- **WHEN** the agent list is built in a place of 240 by 320 points with 64 tabs
- **THEN** its tree holds 64 rows in a `scroll`, the region of the rows is 276 points high and cuts the rows that do not fit, and the button stands under it at 8 points from the left and from the lower edge

#### Scenario: The rows scroll under the pointer

- **WHEN** the app shows that list of 64 tabs, and the user scrolls the rows to the last
- **THEN** the row of the 64th tab is shown above the button, which has not moved

#### Scenario: A list without a tab

- **WHEN** the agent list is built with no tab
- **THEN** it holds the two buttons and no row

### Requirement: The tab bar holds one tab for each tab and the button after them

The tab bar takes the view. It is a row with a padding of `spacing-bar` and `spacing-bar` between its children, which are centred in its height: one tab for each tab of the view, in their order, and after them the button with the words `새 탭`, which runs `new-tab`. A tab of the bar is `size-control` high, shares the width that the button leaves equally with the other tabs, and has a padding of `spacing-control` and corners of `radius-control`. It shows the name of its tab at `text-small` in `color-text-primary`. It has the backgrounds and the weight of the name of a shown row for the tab that the window shows, and those of another row otherwise, as the requirement `The row of the shown tab is told by its background and by the weight of its name` gives them. A click on it runs `select-tab` with the `:id` of its tab.

#### Scenario: A bar with three tabs

- **WHEN** the tab bar is built in a place of 480 by 40 points with the tabs `로그인`, `결제` and `정산`, in this order, of which the second is shown, in the light appearance
- **THEN** it holds the tabs `로그인`, `결제` and `정산` in this order, of equal width and 28 points height with corners of 6, and after them the button `새 탭` of 56 by 28, each 4 points from its neighbour and from the left and the right edge of the bar, and each from 6 to 34 points of the height
- **AND** the name of each tab starts 4 points from the left edge of its tab, at 12 points in `#1d1d1f`
- **AND** the tab `결제` has `#dcdce2`, under the pointer too, and a bold name, and the other two `#f3f3f5`, `#e8e8ec` under the pointer, and a regular name

#### Scenario: The clicks of the bar

- **WHEN** the tab bar is built with a tab with the `:id` 2
- **THEN** the click of that tab names `select-tab` with 2, and the click of the button `new-tab`

### Requirement: The find bar holds the text that is looked for and its count

The find bar takes the view and the table of the search that the spec `lisp` gives. It is a row as wide as its place on `color-background-panel`, with `color-border-edge` on each side and a padding of `spacing-control`, which makes it 36 points high. It holds, `spacing-in-row` apart, a box of `size-control` with `color-background-shown`, corners of `radius-control` and a padding of `spacing-control`, in which the field stands at `text-small` in `color-text-primary`, and the count at `text-small` in `color-text-quiet`, in a place that reaches to the padding at the right edge. The box and the count are centred in the height of the bar. The box takes three parts of the width and the count two, whatever they hold. The count shows the place of the current match, `/` and the number of the matches, with `+` after it when there are more, `없음` without a match, and nothing while the number is not known. The field is read as `찾을 글`. The bar holds no target.

#### Scenario: The bar with a match

- **WHEN** the find bar is built in a place 480 points wide for `error` with the second of three matches, in the light appearance
- **THEN** it is 480 by 36 on `#f3f3f5` with a line of `#cfcfd6` on each side, and shows `error` at 12 points in `#1d1d1f` in a box with `#dcdce2` and corners of 6, and `2/3` at 12 points in `#55555c`, in a place that ends 4 points from the right edge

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

The choice takes the name of what is chosen, the words of its value, whether it is the chosen one, the command with its arguments, and the look. It is `size-choice` wide, whatever its words, and as high as the inside of the frame around it, with a padding of `spacing-control` and corners of `radius-choice`, and shows its words centred in its width and in its height at `text-small` in `color-text-primary`. The chosen one has `color-background-shown`, under the pointer too, and bold words, and each other no background, `color-background-hover` under the pointer and words of regular weight. Its `:label` is the name, the words and, for the chosen one, `고름`, with a comma between two of them. A click runs the command, also on the chosen one.

#### Scenario: A chosen value and another one

- **WHEN** the choices `켬`, which is chosen, and `끔` are built for `알림` in their frame in the light appearance
- **THEN** both are 44 by 24, the first has `#dcdce2`, under the pointer too, bold words and the label `알림, 켬, 고름`, and the second no background, `#e8e8ec` under the pointer, regular words and the label `알림, 끔`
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

### Requirement: The row of a setting shows a name, what holds and what can be done

The row of a setting takes the name of the setting, the words of the second line, the choices or the buttons, and the look. It is `size-row` high and as wide as its place, with a padding of `spacing-row` and its children centred in its height. It holds, `spacing-in-row` apart, a column of its lines, which takes the width that is left, and at the right its choices in one frame or its buttons, `spacing-control` apart. The lines are `spacing-lines` apart: the name at `text-name` in `color-text-primary` and under it the words at `text-small` in `color-text-quiet`. Without words the name is the only line. A line that is too long is cut with an ellipsis. The buttons are built with the name of the setting, so that each is read as the button of its row. The row itself is no target.

#### Scenario: A row with choices

- **WHEN** the row is built in a place 464 points wide for `알림` with the choices `켬`, which is chosen, and `끔`, in the light appearance
- **THEN** it is 464 by 46 without a line of its own, shows `알림` at 13 points in `#1d1d1f` at 6 points from the left edge, and the two choices in one frame that ends 6 points from the right edge
- **AND** the place of the name ends 8 points before the frame, and the name and each choice have their middle at 23 points of the height

#### Scenario: A row with a button

- **WHEN** the row is built for `새 탭의 폴더` with the words `~/` and the button `고르기`
- **THEN** it shows `~/` at 12 points in `#55555c`, starting 2 points under the name, and the button at the right
- **AND** the two lines taken together and the button have their middle at 23 points of the height

#### Scenario: A row with two buttons

- **WHEN** the row is built for `글자 크기` with the words `14` and the buttons `작게` and `크게`
- **THEN** `작게` ends 4 points before `크게`, and `크게` ends 6 points from the right edge

#### Scenario: A row without words

- **WHEN** the row is built for `새 탭의 폴더` with the button `고르기`, once with the words `~/` and once without words
- **THEN** both are 46 high, and the button has the same place and size in both
- **AND** the second holds the name as its only line, with its middle at 23 points of the height, as the button has

#### Scenario: What a click on a row does

- **WHEN** the row is built with the button `고르기`
- **THEN** the button names its command, and the row names none

#### Scenario: The names of the buttons

- **WHEN** VoiceOver goes through the rows `새 탭의 폴더` with the button `고르기`, `글자 크기` with `작게` and `크게`, and `설정 파일` with `열기`
- **THEN** it reads the buttons as `새 탭의 폴더 고르기`, `글자 크기 작게`, `글자 크기 크게` and `설정 파일 열기`

#### Scenario: Words that do not fit

- **WHEN** the row is built with a name of 80 characters, and with a second line of 80 characters
- **THEN** each is cut with an ellipsis, and the choices have the place and the size that they have with short words

### Requirement: The settings hold a head and a row for each setting

The settings take the view and the list of options that the spec `lisp` gives. They are a column as high and as wide as their place on `color-background-panel`. At the top stands a row with a padding of `spacing-list`, which holds the word `설정` at `text-name`, bold, in `color-text-primary`, and at the right the button `닫기`. Under it, in a region that scrolls, with a padding of `spacing-list` and `spacing-groups` between them, stand the groups of the spec `settings` in its order, with the rows of the options, and the rows `설정 파일` and `에이전트에게 맡기기`, each with the button `열기`.

#### Scenario: The settings of a person without a configuration

- **WHEN** the settings are built in a place of 960 by 800 points with every option free, in the light appearance
- **THEN** they show `설정` and `닫기` at the top, and under them the twelve rows of the spec `settings` in its order and the rows `설정 파일` and `에이전트에게 맡기기`, all fourteen whole
- **AND** `켬` is the chosen one in the row `알림`, and the second line of the row `글자 크기` shows `14`
- **AND** the rows `설정 파일` and `에이전트에게 맡기기` each hold the button `열기` and no other

#### Scenario: The places and the look of the settings

- **WHEN** the settings are built in a place of 960 by 800 points with every option free, in the light appearance
- **THEN** they are 960 by 800 on `#f3f3f5`, `설정` stands at 13 points, bold, in `#1d1d1f` with its place 8 points from the left edge, and `닫기` 8 points from the upper and from the right edge
- **AND** the first group is 944 wide and starts 8 points from the left edge and 52 from the upper one, and each further group starts 16 points under the group before it

#### Scenario: A low window

- **WHEN** the settings are built in a place of 240 by 320 points
- **THEN** the head keeps its height, the rows scroll under it, and each choice and each button is whole

