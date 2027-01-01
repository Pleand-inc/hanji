## RENAMED Requirements

- FROM: `### Requirement: The agent list holds one row a tab above its buttons`
- TO: `### Requirement: The agent list holds one row a tab between its two lines`

## MODIFIED Requirements

### Requirement: Each component has an example of each of its states

The default configuration declares these examples in `examples.scm`, in the order of the table, each named with the Korean name of its entry, `/`, and the state.

| Entry | Size in points | States |
| --- | --- | --- |
| `목록의 줄` | 224 by 46 | `상태 없음`, `작업 중`, `쉬는 중`, `기다림`, the row of a tab that waits for a permission, `오류`, `완료`, `꺼짐`, `끝남`, each of a tab that the window does not show, then `보이는 탭`, the row of a shown tab without a status, `일하는 곳 없음`, the row of `상태 없음` without a place text, and `긴 이름`, the row of a tab with a name and a place text of 80 characters each that waits for a permission |
| `상태의 표시` | 30 by 30 | `없음`, `기다림`, `오류`, `완료`, `쉬는 중`, `작업 중`, `꺼짐`, `끝남` |
| `단추` | 60 by 40 | `새 탭`, `고르기`, the button of the row `새 탭의 폴더`, and `닫기` |
| `목록의 단추` | 184 by 32 | `새 탭`, `설정`, `보이는 설정`, that line while the settings are open, and `키 없음`, the line `새 탭` while no key runs `new-tab` |
| `작은 단추` | 40 by 40 | `다른 폴더` |
| `에이전트 목록` | 240 by 480, and 240 by 320 for `넘치는 목록` | `탭 여럿`, the five tabs of `창/탭 여럿`, `탭 없음`, `넘치는 목록`, 64 tabs, and `설정이 열림`, the tabs of the first while the settings are open |
| `탭 줄` | 480 by 36 | `탭 셋`, three tabs of which the second is shown |
| `찾기 줄` | 480 by 36 | `빈 칸`, an empty field, `맞은 곳`, `error` with the second of three matches, `없음`, `zzz` without a match, and `너무 많음`, `e` with the first of more than 10,000 |
| `고르는 칸` | 60 by 40 | `고른 것`, the value `켬` of `알림`, which is chosen, and `고르지 않은 것`, its value `끔`, which is not, each alone in the frame that the row of a setting puts around its choices |
| `설정의 줄` | 464 by 46 | `여럿 중 하나`, the row `알림` with `켬` chosen, `고르는 창`, the row `새 탭의 폴더` with `~/`, `올리고 내림`, the row `글자 크기` with 14, `파일이 정한 값`, that row with 15 from `init.scm`, `macOS가 막은 알림`, and `긴 값`, the row `새 탭의 폴더` with a folder of 80 characters |
| `설정 화면` | 960 by 800, and 240 by 320 for `좁은 화면` | `고를 수 있음`, every option free, `파일이 정한 값`, the size and the font from `init.scm`, `기본 설정을 쓰는 중`, and `좁은 화면`, the options of the first |
| `폴더의 줄` | 440 by 56 | `고른 폴더`, `shop` in `~/shop`, which is chosen, `고르지 않은 폴더`, the same that is not, `긴 경로`, a chosen folder with a path of 80 characters, and `다른 폴더 고르기`, the row under the folders of the first start |
| `으뜸 단추` | 440 by 40 | `시작` |
| `처음 화면` | 960 by 800, and 480 by 320 for `낮은 창` | `쓰던 폴더`, three folders used before and the home folder, `홈 폴더만`, and `낮은 창`, the folders of the first |
| `창` | that of its view | `탭 여럿`, five tabs, each with a place text: one that works, one that waits for a permission and is shown, one that is done and not seen, one that is idle, and one whose agent ended; `탭 없음`; `서랍 열림`, two tabs, the first with a place text and the second without one, with the drawer of the shown one open; and `좁은 창`, the tabs of `탭 여럿` in a window of 480 by 320 points |

Each tab of the examples of `목록의 줄`, of `에이전트 목록` and of `창` has a place text, but for that of `목록의 줄/일하는 곳 없음` and the second of `창/서랍 열림`. The examples of `창` are declared with `define-window-example`, and the others with `define-example`. An example of the mark, of the button, of the small button, of the agent list, of the tab bar and of the main button, none of which fills its place with a background of its own, stands on `color-background-panel`, and one of the row of a setting and of the choice on `color-background-raised`, the surface of a group of the settings. The four kinds of waiting look the same, so one example shows them. The row whose name is being edited and the row that is dragged have no example: the app draws that field and the line of a drag outside the tree of the part, as the spec `window` says. What macOS draws has none either: the menus, the folder panel and the notifications.

#### Scenario: The examples of the default configuration

- **WHEN** `hanji draw --list` runs without a configuration of the user
- **THEN** the list holds the 11 names of `목록의 줄`, the 8 of `상태의 표시`, the 3 of `단추`, the 4 of `목록의 단추`, `작은 단추/다른 폴더`, the 4 of `에이전트 목록`, `탭 줄/탭 셋`, the 4 of `찾기 줄`, the 2 of `고르는 칸`, the 6 of `설정의 줄`, the 4 of `설정 화면`, the 4 of `폴더의 줄`, `으뜸 단추/시작`, the 3 of `처음 화면` and the 4 of `창`, in the order of the table, and no other

#### Scenario: The forms and the sizes of the examples

- **WHEN** the forms of `examples.scm` are read
- **THEN** the four examples of `창` are declared with `define-window-example` and the 56 others with `define-example`, with the sizes of the table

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

- **WHEN** the four examples of `에이전트 목록` are built and their documents written
- **THEN** `탭 여럿` shows five rows between the line `새 탭` with the button `▾` and the line `설정`, the second row with `color-background-shown` and the mark `◆`; `탭 없음` shows the two lines and the button and no row; the tree of `넘치는 목록` holds 64 rows, of which its document shows those that fit between the lines in 320 points; and in `설정이 열림` the line `설정` alone has `color-background-shown`

#### Scenario: The example of the tab bar

- **WHEN** the document of `탭 줄/탭 셋` is written
- **THEN** it shows three tabs and the button `새 탭`, and the second tab alone has `color-background-shown`

#### Scenario: The examples of the window

- **WHEN** the documents of the four examples of `창` are written
- **THEN** `탭 여럿` shows five rows, each with a place text, the first with a turning sign, the second with `◆` and `color-background-shown`, the third with `✓`, the fourth with `○` and the fifth with `■`; `탭 없음` shows no row; `서랍 열림` shows two rows, the first with a place text and the second without, and the region of the drawer below that of the agent terminal; and `좁은 창` is 480 by 320 points with the first four rows whole

#### Scenario: The examples of the buttons, of the find bar and of the choice

- **WHEN** the documents of the examples of `단추`, `찾기 줄` and `고르는 칸` are written
- **THEN** the three buttons show their words whole; `빈 칸` shows no word, `맞은 곳` `error` and `2/3`, `없음` `zzz` and `없음`, and `너무 많음` `e` and `1/10000+`; and `고른 것` shows a bold `켬` and `고르지 않은 것` a regular `끔`, each alone in a frame of 48 by 28 that is seen whole

#### Scenario: The examples of the settings

- **WHEN** the documents of the examples of `설정의 줄` and of `설정 화면` are written
- **THEN** each row of a setting shows its name and what the table names, `긴 값` a second line that ends with an ellipsis, `고를 수 있음` fourteen rows, `파일이 정한 값` two rows without a button that name `init.scm`, `기본 설정을 쓰는 중` twelve rows without a choice and a button, and `좁은 화면` the head and the rows that fit under it

#### Scenario: The examples of the lines and of the first start

- **WHEN** the documents of the examples of `목록의 단추`, `작은 단추`, `폴더의 줄`, `으뜸 단추` and `처음 화면` are written
- **THEN** `새 탭` and `설정` show their sign, their words and their key, `보이는 설정` bold words on `color-background-shown`, `키 없음` no key, and `다른 폴더` `▾` alone; `고른 폴더` shows `✓` and `고르지 않은 폴더` none, `긴 경로` a path that ends with an ellipsis, and `다른 폴더 고르기` its words alone; `시작` shows its word whole; and of `처음 화면`, `쓰던 폴더` shows four folders, `홈 폴더만` one, and `낮은 창` the two lines of the title

#### Scenario: The examples that share what they hold

- **WHEN** the documents of `에이전트 목록/탭 여럿` and `에이전트 목록/설정이 열림`, and the trees of the examples of `폴더의 줄` and of `처음 화면`, are written
- **THEN** both lists hold the same five names in the same order; `고른 폴더` and `고르지 않은 폴더` both hold `shop` and `~/shop`, and `긴 경로` holds `✓`; and `낮은 창` holds the four folders of `쓰던 폴더`

#### Scenario: An example without a background of its own stands on the panel

- **WHEN** the documents of `상태의 표시/오류`, `단추/새 탭`, `작은 단추/다른 폴더`, `에이전트 목록/탭 없음`, `탭 줄/탭 셋` and `으뜸 단추/시작` are written in the dark appearance
- **THEN** the background of each document is `#232326`

#### Scenario: An example of a part of a group stands on the raised surface

- **WHEN** the documents of `고르는 칸/고른 것` and `설정의 줄/여럿 중 하나` are written in the dark appearance
- **THEN** the background of each document is `#2a2a2e`

### Requirement: A component in a slot is the component of its example

For each slot of a ready entry of the catalogue that holds a component, the check of joined components compares, in the light and in the dark appearance, what an example of the entry of the slot draws in that slot with an example of the held component: the nodes have the same properties, which are each value that the function of a node takes, the radius and the weight of a text among them, the texts, the signs, the labels, the commands for a click, a double click and a secondary click, and the tab that a drag moves. Where a slot holds its component more than once, as the rows of the agent list, each further one has the sizes of the first: as many children at each node, the size of each text, and the width, the height, the padding, the gap and the radius of each node. What stands in a slot of a further one is left out of this, because one row of a setting holds two choices and another three. So is the second line of a row of a setting, because a setting that tells no value has none. The further rows of the settings are those of each of their groups. The check compares the properties of the nodes and not where the layout puts them, because the region around a component differs from one example to the other. The pairs are these:

| Slot | In the example | The example of the component |
| --- | --- | --- |
| `mark` of `C-1` | the mark of `목록의 줄/오류` | `상태의 표시/오류` |
| `rows` of `C-4` | the first row of `에이전트 목록/탭 여럿` | `목록의 줄/작업 중` |
| `head` of `C-4`, for `C-10` | the first line of `에이전트 목록/탭 없음` | `목록의 단추/새 탭` |
| `head` of `C-4`, for `C-11` | the button beside it | `작은 단추/다른 폴더` |
| `foot` of `C-4` | the last line of `에이전트 목록/탭 없음` | `목록의 단추/설정` |
| `end` of `C-5` | the button of `탭 줄/탭 셋` | `단추/새 탭` |
| `control` of `C-8`, for `C-7` | the first choice of `설정의 줄/여럿 중 하나` | `고르는 칸/고른 것` |
| `control` of `C-8`, for `C-3` | the button of `설정의 줄/고르는 창` | `단추/고르기` |
| `head` of `C-9` | the button at the top of `설정 화면/고를 수 있음` | `단추/닫기` |
| `rows` of `C-9` | the first row of `설정 화면/고를 수 있음` | `설정의 줄/고르는 창` |
| `folders` of `C-14` | the first folder of `처음 화면/쓰던 폴더` | `폴더의 줄/고른 폴더` |
| `other` of `C-14` | the row under the folders of `처음 화면/쓰던 폴더` | `폴더의 줄/다른 폴더 고르기` |
| `foot` of `C-14` | the button of `처음 화면/쓰던 폴더` | `으뜸 단추/시작` |
| `list` of `P-1` | the agent list of `창/탭 여럿` | `에이전트 목록/탭 여럿` |

The check fails on a difference and names the two examples and the appearance, and it fails on a component that a slot of a ready entry holds and that has no pair, and names the entry and the slot. A proposed entry has no example to compare.

#### Scenario: The joined components as committed

- **WHEN** the check of joined components runs on the default configuration and the catalogue
- **THEN** it passes for the 14 pairs, and each component that a slot of the catalogue holds has its pair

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

- **WHEN** the check runs on a default configuration in which, one at a time, the row puts a button into the place of its mark, the agent list writes a line `새 탭`, a button `▾` and a line `설정` of its own with another padding, the tab bar writes a `새 탭` of its own with another padding, the row of a setting writes a choice and a button of its own with another radius, the settings write a `닫기` and a first row of their own with another padding, the first start writes a folder, a row under the folders and a `시작` of its own with another padding, and the window draws a list without the lines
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

### Requirement: The row of the shown tab is told by its background and by the weight of its name

The row of the tab that the window shows has `color-background-shown`, under the pointer and while it is pressed too, and its name is bold. While the settings stand in the place of the terminals no row is the shown one. Every other row has `color-background-panel`, `color-background-hover` under the pointer, `color-background-shown` while it is pressed, and a name of regular weight.

#### Scenario: The shown row and another row

- **WHEN** the row is built for a shown tab and for another, in the dark appearance
- **THEN** the first has `#3f3f46` as its background, under the pointer and while it is pressed, and a bold name, and the second `#232326`, `#34343a` under the pointer, `#3f3f46` while it is pressed and a regular name

### Requirement: The agent list holds one row a tab between its two lines

The agent list takes the view. It is a column as high and as wide as its place. At its top stands a row with a padding of `spacing-list`, which holds the line of the list with the sign `+`, the words `새 탭` and the command `new-tab`, and `spacing-control` at its right the small button with the sign `▾` and the command `open-folders`, which is read as `다른 폴더에서 새 탭 열기`. Under it the rows stand in a region that scrolls, with a padding of `spacing-list` and `spacing-rows` between them, one row of the list for each tab in the order of the tabs, each as wide as the region less the padding. At the foot stands, in a row with a padding of `spacing-list`, the line of the list with the sign `⚙︎`, the words `설정` and the command `open-settings`, which is the marked one while the settings are open. The region of the rows takes the height that the two lines leave.

#### Scenario: A list with two tabs

- **WHEN** the agent list is built in a place of 240 by 800 points with the tabs `로그인` and then `결제`
- **THEN** the line `새 탭` is 192 by 32 at 8 points from the left and from the top, the row `로그인` is 224 by 46 at 8 points from the left and 56 from the top, the row `결제` starts 2 points under it, and the line `설정` is 224 by 32 with its left edge at 8 and its lower edge at 792
- **AND** the first line shows `+` before its words and its click names `new-tab`, and the second shows `⚙︎` and its click names `open-settings`

#### Scenario: The second button

- **WHEN** the agent list is built in a place of 240 by 800 points
- **THEN** a button of 28 by 32 that shows `▾` has its left edge at 204 and its upper edge at 8, is read as `다른 폴더에서 새 탭 열기`, and its click names `open-folders`

#### Scenario: A list with more rows than fit

- **WHEN** the agent list is built in a place of 240 by 320 points with 64 tabs
- **THEN** its tree holds 64 rows in a `scroll`, the region of the rows is 224 points high and cuts the rows that do not fit, and the line `설정` stands under it at 8 points from the left and from the lower edge

#### Scenario: The rows scroll under the pointer

- **WHEN** the app shows that list of 64 tabs, and the user scrolls the rows to the last
- **THEN** the row of the 64th tab is shown above the line `설정`, and neither line has moved

#### Scenario: A list without a tab

- **WHEN** the agent list is built with no tab
- **THEN** it holds the two lines and the button `▾`, and no row

#### Scenario: The settings are open

- **WHEN** the agent list is built with the tabs `로그인` and `결제`, of which the second is shown, while the settings are open
- **THEN** the line `설정` has `color-background-shown` and bold words, and neither row has them

### Requirement: The tab bar holds one tab for each tab and the button after them

The tab bar takes the view. It is a row with a padding of `spacing-bar` and `spacing-bar` between its children, which are centred in its height: one tab for each tab of the view, in their order, and after them the button with the words `새 탭`, which runs `new-tab`. A tab of the bar is `size-control` high, shares the width that the button leaves equally with the other tabs, and has a padding of `spacing-control` and corners of `radius-control`. It shows the name of its tab at `text-small` in `color-text-primary`. It has the backgrounds and the weight of the name of a shown row for the tab that the window shows, and those of another row otherwise, also for that tab while the settings stand in the place of the terminals, as the requirement `The row of the shown tab is told by its background and by the weight of its name` gives them. A click on it runs `select-tab` with the `:id` of its tab.

#### Scenario: A bar with three tabs

- **WHEN** the tab bar is built in a place of 480 by 40 points with the tabs `로그인`, `결제` and `정산`, in this order, of which the second is shown, in the light appearance
- **THEN** it holds the tabs `로그인`, `결제` and `정산` in this order, of equal width and 28 points height with corners of 6, and after them the button `새 탭` of 56 by 28, each 4 points from its neighbour and from the left and the right edge of the bar, and each from 6 to 34 points of the height
- **AND** the name of each tab starts 4 points from the left edge of its tab, at 12 points in `#1d1d1f`
- **AND** the tab `결제` has `#cfcfd8`, under the pointer and while it is pressed too, and a bold name, and the other two `#f3f3f5`, `#dedee4` under the pointer, `#cfcfd8` while they are pressed, and a regular name

#### Scenario: The clicks of the bar

- **WHEN** the tab bar is built with a tab with the `:id` 2
- **THEN** the click of that tab names `select-tab` with 2, and the click of the button `new-tab`

#### Scenario: The settings are open

- **WHEN** the tab bar is built with three tabs, of which the second is shown, while the settings are open
- **THEN** each of the three has the background and the regular name of another row

### Requirement: An example takes its side from the token that gives it in the window

The height of each example of `목록의 줄` and of `설정의 줄` is the value of the token `size-row`, that of each example of `목록의 단추`, of `폴더의 줄` and of `으뜸 단추` the value of `size-line`, of `size-folder` and of `size-main-button`, the width of each example of the last two that of `size-start`, and the width of each example of `에이전트 목록` the value of `size-list`. A change of one of these tokens changes these sides as it changes the window. Each other side stays as the table of "Each component has an example of each of its states" gives it, the width of an example of `목록의 줄` among them, also when the list is wider.

#### Scenario: A higher row and a wider list

- **WHEN** the default configuration is read with a `size-row` of 90, and in another case with a `size-list` of 300
- **THEN** in the first case the five rows of the window of `창/탭 여럿` and the 17 examples of the rows are 90 points high, and the examples of `목록의 줄` are 224 points wide and those of `설정의 줄` 464; in the second the rows of that window are as wide as a list of 300 points lets them be, 284, the four examples of the agent list are 300 points wide, three of them 480 points high and one 320, and the examples of `목록의 줄` stay 224 by 46

#### Scenario: Other sizes of the lines and of the first start

- **WHEN** the default configuration is read with a `size-line` of 40, a `size-folder` of 70, a `size-main-button` of 50 and a `size-start` of 500
- **THEN** the four examples of `목록의 단추` are 184 by 40, the four of `폴더의 줄` 500 by 70, and `으뜸 단추/시작` is 500 by 50

#### Scenario: The tokens as committed

- **WHEN** the default configuration is read as committed
- **THEN** each example has the size of the table: those of `목록의 줄` 224 by 46, those of `설정의 줄` 464 by 46, and those of the agent list 240 by 480 and 240 by 320

### Requirement: Each target has a background for the pointer and one for a press

Each node of an example that names a command for a click has a `:hover-background` and a `:pressed-background`. In the components of the default configuration but the main button the second is `color-background-shown`, which is the background of a shown row and of a chosen choice, so that what is pressed looks as what is taken. The main button has `color-background-accent-hover` and `color-background-accent-pressed`, so that it keeps its colour. The check of the targets fails on a node with such a command that lacks one of the two, and names the example, the command and the property.

#### Scenario: The targets as committed

- **WHEN** the check of the targets reads each example of the default configuration in both appearances
- **THEN** it passes, and the `:pressed-background` of each target but `시작` is the value of `color-background-shown` of that appearance, and that of `시작` the value of `color-background-accent-pressed`

#### Scenario: A target without one of the two

- **WHEN** the check runs, one at a time, on an example of a row with a command for a click that has no `:hover-background`, and on one that has no `:pressed-background`
- **THEN** it fails on each and names the example, the command and the property

## ADDED Requirements

### Requirement: The line of the list shows its words and the key that does the same

The line of the list takes a sign, its words, the command that it runs, whether it is the marked one, and the look. It is `size-line` high, with a padding of `spacing-row`, corners of `radius-control` and `spacing-in-row` between its children, which are centred in its height. It holds the sign at `text-small` in `color-text-quiet` in the width of a mark, the words at `text-name` in `color-text-primary`, and at its right edge, at `text-small` in `color-text-quiet`, the key that `key-of` of the spec `lisp` gives for its command, or nothing. It has the backgrounds and the weight of a shown row when it is the marked one, and those of another row otherwise. A click on it runs the command, and its words are its label.

#### Scenario: The line of a new tab

- **WHEN** the line is built 184 points wide on macOS with `+`, `새 탭` and `new-tab`, in the light appearance
- **THEN** it is 32 points high with corners of 6, shows `+` at 6 points from the left edge, `새 탭` at 28 at 13 points in `#1d1d1f`, and `⌘T`, which ends 6 points from the right edge, at 12 points in `#55555c`
- **AND** `+` is at 12 points in `#55555c`, the words are of regular weight, and each of the three has as much room over it as under it
- **AND** it has `#f3f3f5`, `#dedee4` under the pointer and `#cfcfd8` while it is pressed, is read as `새 탭`, and its click names `new-tab`

#### Scenario: The marked line

- **WHEN** the line is built as the marked one with `⚙︎`, `설정` and `open-settings`
- **THEN** it has `color-background-shown`, under the pointer and while it is pressed too, and its words are bold

#### Scenario: No key runs the command

- **WHEN** the line is built with a command that no key runs
- **THEN** it shows its sign and its words where they stand with a key, and nothing at the right

### Requirement: The small button shows one sign and is read by its words

The small button takes a sign, the words that it is read by, the command that it runs, and the look. It is `size-control` wide and `size-line` high, with corners of `radius-control`, and its sign centred in it at `text-small` in `color-text-quiet`. It draws no background of its own, `color-background-hover` under the pointer, and `color-background-shown` while it is pressed.

#### Scenario: The button for another folder

- **WHEN** the small button is built with `▾`, `다른 폴더에서 새 탭 열기` and `open-folders`, in the light appearance
- **THEN** it is 28 by 32 with corners of 6, shows `▾` alone in its middle at 12 points in `#55555c`, is read as `다른 폴더에서 새 탭 열기`, and its click names `open-folders`
- **AND** it has no background, `#dedee4` under the pointer and `#cfcfd8` while it is pressed

### Requirement: The row of a folder shows its name, its path and whether it is the chosen one

The row of a folder takes the folder, whether it is the chosen one, and the look. It is `size-folder` high, with corners of `radius-group` and `spacing-folder` before, between and after its children, which are centred in its height. It holds the name of the folder, as the spec `tabs` names it in the menu, at `text-body` in `color-text-primary`, `spacing-lines` under it the path at `text-small` in `color-text-quiet`, and at the right, in the width of a mark, `✓` for the chosen one and nothing for another. The chosen one stands on `color-background-raised`, under the pointer too, with a line of `color-border-accent` on each side, and its name is bold. Another has `color-background-panel`, `color-background-hover` under the pointer, no line and a name of regular weight. A click runs `choose-start-folder` with the folder. It is read as its name and its path, and the chosen one with `고름` after them.

#### Scenario: The chosen folder and another one

- **WHEN** the row is built 440 points wide for `~/work/shop`, once as the chosen one and once not, in the dark appearance
- **THEN** both are 440 by 56 and show `shop` and `~/work/shop` at the same places, the first with `✓`, a bold name, `#2a2a2e` and a line of `#5b8def` on each of its four sides, and the second with no sign, `#232326`, and `#34343a` under the pointer
- **AND** the first has `#2a2a2e` under the pointer too, and the second no line and a name of regular weight
- **AND** the first is read as `shop, ~/work/shop, 고름` and the second as `shop, ~/work/shop`, and the click of each names `choose-start-folder` with `~/work/shop`

#### Scenario: The places and the texts of the row

- **WHEN** the row is built 440 points wide for `~/work/shop` as the chosen one, in the dark appearance
- **THEN** it has corners of 10, its name starts 16 points from the left edge at 14 points in `#e6e6e8`, the path starts 2 points under the name at 12 points in `#adadb5`, and `✓` stands in the 14 points that end 16 points from the right edge
- **AND** the two lines together, and `✓`, have as much room over them as under them

#### Scenario: A folder that is not chosen in the light appearance

- **WHEN** the row is built 440 points wide for `~/work/shop` and not as the chosen one, in the light appearance
- **THEN** it has corners of 10 and `#f3f3f5`, and `#dedee4` under the pointer, and shows `shop` at 14 points in `#1d1d1f` and under it `~/work/shop` at 12 points in `#55555c`

#### Scenario: The home folder

- **WHEN** the row is built for `~/`
- **THEN** it shows `홈 폴더` and `~/`

#### Scenario: A path that does not fit

- **WHEN** the row is built with a path of 80 characters
- **THEN** the path ends with an ellipsis, its line ends 16 points before the place of `✓`, and `✓` stands where it stands with a short one

### Requirement: The row of other folders opens the folder panel

The row of other folders takes the look. It has the height, the distances, the corners and the backgrounds of the row of a folder that is not the chosen one, and no line around it. It holds `다른 폴더 고르기…` alone, at `text-body` in `color-text-primary` and of regular weight, centred in its height. A click runs `choose-other-start-folder`, and its words are its label.

#### Scenario: The row under the folders

- **WHEN** the row of other folders is built 440 points wide, in the light appearance
- **THEN** it is 440 by 56 with corners of 10 and no line around it, and shows `다른 폴더 고르기…` alone, which starts 16 points from the left edge, at 14 points in `#1d1d1f`, of regular weight and with as much room over it as under it
- **AND** it has `#f3f3f5`, `#dedee4` under the pointer and `#cfcfd8` while it is pressed, is read as `다른 폴더 고르기…`, and its click names `choose-other-start-folder`

#### Scenario: The row under the folders in the dark appearance

- **WHEN** the row of other folders is built 440 points wide, in the dark appearance
- **THEN** it has `#232326`, and `#34343a` under the pointer, and its words have `#e6e6e8`

### Requirement: The main button runs the one act of its screen

The main button takes its words, the command that it runs, and the look. It is as wide as its place and `size-main-button` high, with corners of `radius-group`, and its words centred in it, bold, at `text-body` in `color-text-on-accent`. It has `color-background-accent`, `color-background-accent-hover` under the pointer, and `color-background-accent-pressed` while it is pressed.

#### Scenario: The button `시작`

- **WHEN** the main button is built 440 points wide with `시작` and `start-in-chosen-folder`, in the light appearance
- **THEN** it is 440 by 40 with corners of 10, shows `시작` in the middle, bold, at 14 points in `#ffffff` on `#2f6bdb`, has `#2258c4` under the pointer and `#1a47a1` while it is pressed, and its click names `start-in-chosen-folder`

### Requirement: The first start asks one thing in the middle of the window

The first start takes the view and the list of folders that the spec `lisp` gives. It fills its place with `color-background-panel` and holds, in a region that scrolls with a padding of `spacing-page`, one column in the middle of the width and of the height. The column is as wide as the region, and `size-start` at most. `spacing-page` apart, it holds the title, the folders and the main button `시작`. The title is `Claude를 어느 폴더에서` and `시작할까요?` on two lines, bold, at `text-title` in `color-text-primary`, and `spacing-in-row` under them `한 번만 고르면 돼요. 새 탭도 이 폴더에서 열려요.` at `text-body` in `color-text-quiet`. The folders are one row of a folder for each folder of the list, in its order, `spacing-rows` apart, and as far under them the row of other folders. Each line of the title and the sentence start at the left edge of the column.

#### Scenario: Two folders in a large window

- **WHEN** the first start is built in a place of 960 by 800 points with `~/shop` and `~/`, in the light appearance
- **THEN** the column is 440 points wide with its left edge at 260, and as much room stands over it as under it, on `#f3f3f5`
- **AND** it shows the two lines of the title, the sentence, `shop`, which is the chosen one, `홈 폴더`, `다른 폴더 고르기…` and `시작` in this order from the top

#### Scenario: The texts and the distances of the first start

- **WHEN** the first start is built in a place of 960 by 800 points with `~/shop` and `~/`, in the light appearance
- **THEN** the title is bold at 24 points in `#1d1d1f`, and the sentence stands 8 points under it at 14 points in `#55555c`
- **AND** the first folder starts 24 points under the sentence, each of the two folders and `다른 폴더 고르기…` 2 points under the one before, and `시작` 24 points under the last of them
- **AND** the two lines of the title, `Claude를 어느 폴더에서` and `시작할까요?`, and the sentence `한 번만 고르면 돼요. 새 탭도 이 폴더에서 열려요.` start at the left edge of the column, and the names of the folders and the words `다른 폴더 고르기…` 16 points from it

#### Scenario: Four folders in the dark appearance

- **WHEN** the first start is built in a place of 960 by 800 points with `~/shop`, `~/work/blog`, `/usr/share` and `~/`, in the dark appearance
- **THEN** it shows `shop`, which is the chosen one, `blog`, `share` and `홈 폴더` in this order, on `#232326`, with the title in `#e6e6e8` and the sentence in `#adadb5`

#### Scenario: The first start in a small window

- **WHEN** the first start is built in a place of 480 by 320 points with four folders, and the person turns the wheel down over it
- **THEN** the column is 432 points wide and starts 24 points from the upper edge, and after the wheel `시작` is whole, 24 points from the lower edge

#### Scenario: Another folder is the chosen one

- **WHEN** the first start is built with `~/shop` and `~/`, and `~/` was pressed
- **THEN** `홈 폴더` is the chosen one, `shop` is not, and no row stands at another place than before
