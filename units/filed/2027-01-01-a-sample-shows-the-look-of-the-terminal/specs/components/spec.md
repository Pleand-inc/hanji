## ADDED Requirements

### Requirement: The sample of the terminal is a box that the app fills

The sample of the terminal is the place `terminal-sample` of the spec `lisp`, as wide as its place and `size-sample` high, with corners of `radius-group`. A line of `color-border-edge` stands around it with the same corners, and takes no room. `color-background-accent` is its background, which is seen through that of the terminal where the opacity lets through. `spacing-sample` is the room between its edge and its letters. It holds no command, and is not read aloud.

#### Scenario: The sample in the settings

- **WHEN** the settings are built in a place of 960 by 1,152 points with every option free, and in another case with no option free
- **THEN** in each the sample stands under the title `모양`, 600 by 104 points large, with its left edge at 180 and its upper one 8 points under that title, and the card of `모양` starts 8 points under the sample
- **AND** no other group holds a sample

#### Scenario: The look of the sample

- **WHEN** the example `터미널 견본/빈 자리` is built in the light appearance and in the dark one
- **THEN** it has corners of 10, a padding of 16, a line of `#cfcfd6` in the light appearance and of `#3f3f46` in the dark one, and the background `#2f6bdb` in the first and `#3369cf` in the second
- **AND** its document is a region of 464 by 104 in the background of the terminal, without a text

#### Scenario: The sample is not read

- **WHEN** VoiceOver reads the elements of the settings
- **THEN** none of them is the sample, and between the title `모양` and the row `글꼴` nothing is read

## MODIFIED Requirements

### Requirement: The settings hold a head and a row for each setting

The settings take the view and the list of options that the spec `lisp` gives. They fill their place with `color-background-page`, and hold, in a region that is as large as the place and scrolls with a padding of `spacing-page`, one column in the middle of the width. The column is as wide as the inside of the region, and `size-page` at most. `spacing-groups` apart, it holds the head and the groups of the spec `settings` in its order, with the rows of the options and, in the group `모양`, the sample of the terminal over its rows, and a last group with the rows `Claude에게 맡기기` and `설정 파일`. The head holds the word `설정` at `text-title`, bold, in `color-text-primary`, and at the right the small button `✕`, which is read as `닫기` and runs `close-settings`.

#### Scenario: The settings of a person without a configuration

- **WHEN** the settings are built in a place of 960 by 1,152 points with every option free, in the light appearance
- **THEN** they show `설정` and `✕` at the top, and under them the twelve rows of the spec `settings` in its order and the rows `Claude에게 맡기기` and `설정 파일`, all fourteen whole
- **AND** the switch of the row `알림` is on, and the row `글자 크기` shows `14` between its steps
- **AND** `시작 폴더` shows `새 탭이 여기에서 열려요` in its second line, `꺼진 탭` `hanji를 다시 켰을 때`, and no other row of an option has a second line

#### Scenario: The places and the look of the settings

- **WHEN** the settings are built in a place of 960 by 1,152 points with every option free, in the light appearance
- **THEN** they are 960 by 1,152 on `#ffffff`, and the column is 600 points wide with its left edge at 180 and its upper one at 24
- **AND** `설정` stands at 24 points, bold, in `#1d1d1f` at the left edge of the column, and `✕` at the right edge of it, 28 by 32 points large
- **AND** the title of the first group starts 24 points under the head, and the title of each further group 24 points under the group before it

#### Scenario: A narrow window

- **WHEN** the settings are built in a place of 240 by 320 points
- **THEN** the column is 192 points wide and starts 24 points from the left and from the upper edge, each control is whole, and the head scrolls away with the rows

#### Scenario: The wheel beside the column

- **WHEN** the settings are built in a place of 960 by 320 points, and the person turns the wheel down over the page, 40 points from the left edge, until nothing moves any more
- **THEN** the rows scroll as they do under the pointer, and the last card ends 24 points from the lower edge

#### Scenario: The settings are closed with the small button

- **WHEN** the settings are built
- **THEN** the click of `✕` names `close-settings`, and it is read as `닫기`

### Requirement: The rows of a group stand on one raised surface

A group of the settings is a title and, `spacing-title` under it, a card. In the group `모양` the sample of the terminal stands between the two, `spacing-title` from each. The title is at `text-name`, bold, in `color-text-primary`, and starts at the left edge of the card. The card is a column as wide as its place on `color-background-raised`, with corners of `radius-group`. A line of `color-border-edge` stands around it with the same corners, and takes no room. Its rows stand under each other without a gap.

#### Scenario: A group in each appearance

- **WHEN** the settings are built in a place of 960 by 1,152 points with every option free, in the light appearance and in the dark one
- **THEN** each of the four cards has corners of 10, the background `#f6f6f8` in the light appearance and `#222226` in the dark one, and around it a line with corners of 10, of `#cfcfd6` in the light appearance and of `#3f3f46` in the dark one

#### Scenario: The places of the rows of a group

- **WHEN** the settings are built in a place of 960 by 1,152 points with every option free
- **THEN** the first card is 600 by 208 and starts 8 points under the title `시작`, its first row is 600 by 52 and starts at the left and at the upper edge of the card, and each further row starts where the row before it ends

#### Scenario: The titles of the groups

- **WHEN** the settings are built with every option free, in the light appearance
- **THEN** the titles `시작`, `모양`, `입력` and `직접 만들기` stand over the four cards in this order, each bold at 13 points in `#1d1d1f` at the left edge of its card

#### Scenario: A panel in a colour of the person

- **WHEN** the file of lines holds `set color-background-panel #1e1e2e` and `set color-border-edge #45475a`, and the person opens the settings
- **THEN** the page and the cards have the background `#1e1e2e`, and each card has a line of `#45475a` around it

### Requirement: Each component has an example of each of its states

The default configuration declares these examples in `examples.scm`, in the order of the table, each named with the Korean name of its entry, `/`, and the state.

| Entry | Size in points | States |
| --- | --- | --- |
| `목록의 줄` | 224 by 46 | `상태 없음`, `작업 중`, `쉬는 중`, `기다림`, the row of a tab that waits for a permission, `오류`, `완료`, `꺼짐`, `끝남`, each of a tab that the window does not show, then `보이는 탭`, the row of a shown tab without a status, `일하는 곳 없음`, the row of `상태 없음` without a place text, and `긴 이름`, the row of a tab with a name and a place text of 80 characters each that waits for a permission |
| `상태의 표시` | 30 by 30 | `없음`, `기다림`, `오류`, `완료`, `쉬는 중`, `작업 중`, `꺼짐`, `끝남` |
| `단추` | 60 by 40 | `새 탭` |
| `목록의 단추` | 184 by 32 | `새 탭`, `설정`, `보이는 설정`, that line while the settings are open, and `키 없음`, the line `새 탭` while no key runs `new-tab` |
| `작은 단추` | 40 by 40 | `다른 폴더`, and `닫기`, the button at the top of the settings |
| `에이전트 목록` | 240 by 480, and 240 by 320 for `넘치는 목록` | `탭 여럿`, the five tabs of `창/탭 여럿`, `탭 없음`, `넘치는 목록`, 64 tabs, and `설정이 열림`, the tabs of the first while the settings are open |
| `탭 줄` | 480 by 36 | `탭 셋`, three tabs of which the second is shown |
| `찾기 줄` | 480 by 36 | `빈 칸`, an empty field, `맞은 곳`, `error` with the second of three matches, `없음`, `zzz` without a match, and `너무 많음`, `e` with the first of more than 10,000 |
| `고르는 칸` | 90 by 40 | `고른 것`, the value `볼 때 시작` of `꺼진 탭`, which is chosen, and `고르지 않은 것`, its value `바로 시작`, which is not, each alone on the track that the row of a setting puts under its choices |
| `스위치` | 60 by 40 | `켬` and `끔`, each the switch of `알림` |
| `크기 조절` | 120 by 40 | `14`, the steps of `글자 크기` |
| `설정의 줄` | 464 by 52 | `켜고 끔`, the row `알림` with its switch on, `여럿 중 하나`, the row `꺼진 탭` with `볼 때 시작` chosen, `올리고 내림`, the row `글자 크기` with 14, `파일이 정한 값`, that row with 15 from `init.scm`, and `macOS가 막은 알림` |
| `여는 줄` | 464 by 52 | `시작 폴더`, the row of that name with `~/`, and `긴 값`, the same with a folder of 80 characters |
| `터미널 견본` | 464 by 104 | `빈 자리`, the sample without what the app draws in it |
| `설정 화면` | 960 by 1,152, and 240 by 320 for `좁은 화면` | `고를 수 있음`, every option free, `파일이 정한 값`, the size and the font from `init.scm`, `기본 설정을 쓰는 중`, and `좁은 화면`, the options of the first |
| `폴더의 줄` | 440 by 56 | `고른 폴더`, `shop` in `~/shop`, which is chosen, `고르지 않은 폴더`, the same that is not, `긴 경로`, a chosen folder with a path of 80 characters, and `다른 폴더 고르기`, the row under the folders of the first start |
| `으뜸 단추` | 440 by 40 | `시작` |
| `처음 화면` | 960 by 800, and 480 by 320 for `낮은 창` | `쓰던 폴더`, three folders used before and the home folder, `홈 폴더만`, and `낮은 창`, the folders of the first |
| `창` | that of its view | `탭 여럿`, five tabs, each with a place text: one that works, one that waits for a permission and is shown, one that is done and not seen, one that is idle, and one whose agent ended; `탭 없음`; `서랍 열림`, two tabs, the first with a place text and the second without one, with the drawer of the shown one open; and `좁은 창`, the tabs of `탭 여럿` in a window of 480 by 320 points |

Each tab of the examples of `목록의 줄`, of `에이전트 목록` and of `창` has a place text, but for that of `목록의 줄/일하는 곳 없음` and the second of `창/서랍 열림`. The examples of `창` are declared with `define-window-example`, and the others with `define-example`. An example of the mark, of the button, of the small button, of the agent list, of the tab bar and of the main button, none of which fills its place with a background of its own, stands on `color-background-panel`, and one of the row of a setting, of the row that opens something, of the choice, of the switch and of the steps of a size on `color-background-raised`, the surface of a group of the settings. The four kinds of waiting look the same, so one example shows them. The row whose name is being edited and the row that is dragged have no example: the app draws that field and the line of a drag outside the tree of the part, as the spec `window` says. What macOS draws has none either: the menus, the folder panel and the notifications.

#### Scenario: The examples of the default configuration

- **WHEN** `hanji draw --list` runs without a configuration of the user
- **THEN** the list holds the 11 names of `목록의 줄`, the 8 of `상태의 표시`, `단추/새 탭`, the 4 of `목록의 단추`, the 2 of `작은 단추`, the 4 of `에이전트 목록`, `탭 줄/탭 셋`, the 4 of `찾기 줄`, the 2 of `고르는 칸`, the 2 of `스위치`, `크기 조절/14`, the 5 of `설정의 줄`, the 2 of `여는 줄`, `터미널 견본/빈 자리`, the 4 of `설정 화면`, the 4 of `폴더의 줄`, `으뜸 단추/시작`, the 3 of `처음 화면` and the 4 of `창`, in the order of the table, and no other

#### Scenario: The forms and the sizes of the examples

- **WHEN** the forms of `examples.scm` are read
- **THEN** the four examples of `창` are declared with `define-window-example` and the 60 others with `define-example`, with the sizes of the table

#### Scenario: The rows of the other examples have place texts

- **WHEN** the documents of `목록의 줄/보이는 탭`, `에이전트 목록/탭 여럿`, `에이전트 목록/넘치는 목록` and `창/좁은 창` are written
- **THEN** each row of each of them shows a place text under its name

#### Scenario: Each state of a row

- **WHEN** the document of each of the first eight examples of `목록의 줄` is written in the light appearance
- **THEN** each shows the mark that the spec `tabs` gives the state, the name, the place text under it and no words of the state, on `color-background-panel`

#### Scenario: The shown row and the long name

- **WHEN** the documents of `목록의 줄/보이는 탭` and of `목록의 줄/긴 이름` are written
- **THEN** the first shows no mark, a bold name and `color-background-shown`, and the second the mark `◆`, and a name and a place text of 80 characters each that end with an ellipsis
- **AND** the second, and the row of `목록의 줄/기다림`, are read with `허락 필요`

#### Scenario: A row with a place text and one without

- **WHEN** the documents of `목록의 줄/상태 없음` and of `목록의 줄/일하는 곳 없음` are written
- **THEN** both show the same name at the same place, the first a place text under it and the second nothing

#### Scenario: Each mark

- **WHEN** the document of each example of `상태의 표시` is written
- **THEN** `없음` shows no sign, `기다림` shows `◆`, `오류` shows `✕`, `완료` shows `✓`, `쉬는 중` shows `○`, `작업 중` shows a turning sign, `꺼짐` shows `□`, and `끝남` shows `■`

#### Scenario: The examples of the agent list

- **WHEN** the four examples of `에이전트 목록` are built and their documents written
- **THEN** `탭 여럿` shows the five rows of `창/탭 여럿` between the line `새 탭` with the button `▾` and the line `설정`, the second row with `color-background-shown` and the mark `◆`; `탭 없음` shows the two lines and the button and no row; the tree of `넘치는 목록` holds 64 rows, of which its document shows those that fit between the lines in 320 points; and in `설정이 열림` the line `설정` alone has `color-background-shown`

#### Scenario: The example of the tab bar

- **WHEN** the document of `탭 줄/탭 셋` is written
- **THEN** it shows three tabs and the button `새 탭`, and the second tab alone has `color-background-shown`

#### Scenario: The examples of the window

- **WHEN** the documents of the four examples of `창` are written
- **THEN** `탭 여럿` shows five rows, each with a place text, the first with a turning sign, the second with `◆` and `color-background-shown`, the third with `✓`, the fourth with `○` and the fifth with `■`; `탭 없음` shows no row; `서랍 열림` shows two rows, the first with a place text and the second without, and the region of the drawer below that of the agent terminal; and `좁은 창` is 480 by 320 points with the first four rows whole

#### Scenario: The examples of the button, of the find bar and of the choice

- **WHEN** the documents of the examples of `단추`, `찾기 줄` and `고르는 칸` are written
- **THEN** the button shows its words `새 탭` whole; `빈 칸` shows no word, `맞은 곳` `error` and `2/3`, `없음` `zzz` and `없음`, and `너무 많음` `e` and `1/10000+`; and `고른 것` shows a bold `볼 때 시작` and `고르지 않은 것` a regular `바로 시작`, each alone on a track of 68 by 28 that is seen whole

#### Scenario: The examples of the settings

- **WHEN** the documents of the examples of `스위치`, `크기 조절`, `설정의 줄`, `여는 줄` and `설정 화면` are written
- **THEN** `켬` shows the knob at the right and `끔` at the left, and they are read as `알림, 켬` and `알림, 끔`; `14` stands between `−` and `+`, which are read as `글자 크기 작게` and `글자 크기 크게`; each row of a setting shows its name and what the table names, the row `시작 폴더` the value `~/`, and `긴 값` one of 80 characters that ends with an ellipsis
- **AND** `고를 수 있음` shows fourteen rows, each with its control or its arrow, `파일이 정한 값` the rows `글꼴` and `글자 크기` without one, which name `init.scm`, `기본 설정을 쓰는 중` twelve rows that offer nothing, each of these three an area of 600 by 104 in the background of the terminal under the title `모양`, and `좁은 화면` the head and the rows that fit under it, of the fourteen that the first shows

#### Scenario: The examples of the lines and of the first start

- **WHEN** the documents of the examples of `목록의 단추`, `작은 단추`, `폴더의 줄`, `으뜸 단추` and `처음 화면` are written
- **THEN** `새 탭` and `설정` show their sign, their words and their key, `보이는 설정` bold words on `color-background-shown`, `키 없음` `+` and `새 탭` and no key, `다른 폴더` `▾` alone and `닫기` `✕` alone; `고른 폴더` shows `✓` and `고르지 않은 폴더` none, `긴 경로` a path that ends with an ellipsis, and `다른 폴더 고르기` its words alone; `으뜸 단추/시작` shows `시작` whole; and of `처음 화면`, `쓰던 폴더` shows four folders, the last of them `~/`, `홈 폴더만` `~/` alone, and `낮은 창` the two lines of the title

#### Scenario: The examples that share what they hold

- **WHEN** the documents of `에이전트 목록/탭 여럿` and `에이전트 목록/설정이 열림`, and the trees of the examples of `폴더의 줄` and of `처음 화면`, are written
- **THEN** both lists hold the same five names in the same order, each with the same mark and the same place text; `고른 폴더` and `고르지 않은 폴더` both hold `shop` and `~/shop`, and `긴 경로` holds `✓`; and `낮은 창` holds the four folders of `쓰던 폴더`

#### Scenario: An example without a background of its own stands on the panel

- **WHEN** the documents of `상태의 표시/오류`, `단추/새 탭`, `작은 단추/다른 폴더`, `에이전트 목록/탭 없음`, `탭 줄/탭 셋` and `으뜸 단추/시작` are written in the dark appearance
- **THEN** the background of each document is `#232326`

#### Scenario: An example of a part of a group stands on the raised surface

- **WHEN** the documents of `고르는 칸/고른 것`, `스위치/켬`, `크기 조절/14`, `설정의 줄/여럿 중 하나` and `여는 줄/시작 폴더` are written in the dark appearance
- **THEN** the background of each document is `#222226`

### Requirement: An example takes its side from the token that gives it in the window

The height of each example of `목록의 줄` is the value of the token `size-row`, that of each example of `설정의 줄` and of `여는 줄` the value of `size-setting`, that of the example of `터미널 견본` the value of `size-sample`, that of each example of `목록의 단추`, of `폴더의 줄` and of `으뜸 단추` the value of `size-line`, of `size-folder` and of `size-main-button`, the width of each example of the last two that of `size-start`, and the width of each example of `에이전트 목록` the value of `size-list`. A change of one of these tokens changes these sides as it changes the window. Each other side stays as the table of "Each component has an example of each of its states" gives it, the width of an example of `목록의 줄` among them, also when the list is wider.

#### Scenario: A higher row and a wider list

- **WHEN** the default configuration is read with a `size-row` of 90, and in another case with a `size-list` of 300
- **THEN** in the first case the five rows of the window of `창/탭 여럿` and the 11 examples of `목록의 줄` are 90 points high and those examples 224 points wide; in the second the rows of that window are as wide as a list of 300 points lets them be, 284, the four examples of the agent list are 300 points wide, three of them 480 points high and one 320, and the examples of `목록의 줄` stay 224 by 46

#### Scenario: Higher rows of the settings

- **WHEN** the default configuration is read with a `size-setting` of 90
- **THEN** the five examples of `설정의 줄` and the two of `여는 줄` are 464 by 90, and so high are the rows of `설정 화면/고를 수 있음`

#### Scenario: A higher sample

- **WHEN** the default configuration is read with a `size-sample` of 150
- **THEN** `터미널 견본/빈 자리` is 464 by 150, and so high is the sample of `설정 화면/고를 수 있음`

#### Scenario: Other sizes of the lines and of the first start

- **WHEN** the default configuration is read with a `size-line` of 40, a `size-folder` of 70, a `size-main-button` of 50 and a `size-start` of 500
- **THEN** the four examples of `목록의 단추` are 184 by 40, the four of `폴더의 줄` 500 by 70, and `으뜸 단추/시작` is 500 by 50

#### Scenario: The tokens as committed

- **WHEN** the default configuration is read as committed
- **THEN** each example has the size of the table: those of `목록의 줄` 224 by 46, those of `설정의 줄` and of `여는 줄` 464 by 52, that of `터미널 견본` 464 by 104, and those of the agent list 240 by 480 and 240 by 320

### Requirement: A component in a slot is the component of its example

For each slot of a ready entry of the catalogue that holds a component, the check of joined components compares, in the light and in the dark appearance, what an example of the entry of the slot draws in that slot with an example of the held component: the nodes have the same properties, which are each value that the function of a node takes, the radius and the weight of a text among them, the texts, the signs, the labels, the commands for a click, a double click and a secondary click, and the tab that a drag moves. Where a slot holds its component more than once, as the rows of the agent list, each further one has the sizes of the first: as many children at each node, the size of each text, and the width, the height, the padding, the gap and the radius of each node. What stands in a slot of a further one is left out of this, because one row of a setting holds two choices, another three and another a switch. So is the second line of a row of a setting and of a row that opens something, because a setting that tells nothing has none. In the settings a further row is compared with the first row of its kind, the row of a setting or the row that opens something, and the further rows are those of each of their groups. The check compares the properties of the nodes and not where the layout puts them, because the region around a component differs from one example to the other. The pairs are these:

| Slot | In the example | The example of the component |
| --- | --- | --- |
| `mark` of `C-1` | the mark of `목록의 줄/오류` | `상태의 표시/오류` |
| `rows` of `C-4` | the first row of `에이전트 목록/탭 여럿` | `목록의 줄/작업 중` |
| `head` of `C-4`, for `C-10` | the first line of `에이전트 목록/탭 없음` | `목록의 단추/새 탭` |
| `head` of `C-4`, for `C-11` | the button beside it | `작은 단추/다른 폴더` |
| `foot` of `C-4` | the last line of `에이전트 목록/탭 없음` | `목록의 단추/설정` |
| `end` of `C-5` | the button of `탭 줄/탭 셋` | `단추/새 탭` |
| `control` of `C-8`, for `C-7` | the first choice of `설정의 줄/여럿 중 하나` | `고르는 칸/고른 것` |
| `control` of `C-8`, for `C-15` | the switch of `설정의 줄/켜고 끔` | `스위치/켬` |
| `control` of `C-8`, for `C-16` | the steps of `설정의 줄/올리고 내림` | `크기 조절/14` |
| `head` of `C-9` | the button at the top of `설정 화면/고를 수 있음` | `작은 단추/닫기` |
| `sample` of `C-9` | the sample of `설정 화면/고를 수 있음` | `터미널 견본/빈 자리` |
| `rows` of `C-9`, for `C-8` | the second row of `설정 화면/고를 수 있음` | `설정의 줄/여럿 중 하나` |
| `rows` of `C-9`, for `C-17` | the first row of `설정 화면/고를 수 있음` | `여는 줄/시작 폴더` |
| `folders` of `C-14` | the first folder of `처음 화면/쓰던 폴더` | `폴더의 줄/고른 폴더` |
| `other` of `C-14` | the row under the folders of `처음 화면/쓰던 폴더` | `폴더의 줄/다른 폴더 고르기` |
| `foot` of `C-14` | the button of `처음 화면/쓰던 폴더` | `으뜸 단추/시작` |
| `list` of `P-1` | the agent list of `창/탭 여럿` | `에이전트 목록/탭 여럿` |

The check fails on a difference and names the two examples and the appearance, and it fails on a component that a slot of a ready entry holds and that has no pair, and names the entry and the slot. A proposed entry has no example to compare.

#### Scenario: The joined components as committed

- **WHEN** the check of joined components runs on the default configuration and the catalogue
- **THEN** it passes for the 17 pairs, and each component that a slot of the catalogue holds has its pair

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

- **WHEN** the check runs on the default configuration as committed, whose rows of settings hold no control, a switch, steps, or two or three choices, and one line or two, and then, one at a time, on one in which the settings write each further row of a setting, and on one in which they write each further row that opens something, themselves with another height
- **THEN** it passes on the first, and fails on each of the two others and names `설정 화면/고를 수 있음`

#### Scenario: A row of a further group of the settings

- **WHEN** the check runs on a default configuration in which the settings build each row of the first group with the row of a setting and the row that opens something, and write the rows of the other groups themselves with another gap
- **THEN** it fails and names `설정 화면/고를 수 있음`

#### Scenario: Each other pair

- **WHEN** the check runs on a default configuration in which, one at a time, the row puts a button into the place of its mark, the agent list writes a line `새 탭`, a button `▾` and a line `설정` of its own with another padding, the tab bar writes a `새 탭` of its own with another padding, the row of a setting writes a choice, a switch and steps of its own with another radius, the settings write a `✕`, a sample, a first row and a second row of their own with another radius, padding or gap, the first start writes a folder, a row under the folders and a `시작` of its own with another padding, and the window draws a list without the lines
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
