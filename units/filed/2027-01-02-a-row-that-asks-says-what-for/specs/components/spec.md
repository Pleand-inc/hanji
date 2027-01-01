## MODIFIED Requirements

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
| `명령의 줄` | 552 by 36 | `키 있음`, the row `새 탭` of another command than the chosen one, `키 없음`, the row `글자 크게`, `고른 명령`, the row `새 탭` of the chosen one, and `긴 제목`, a title of 80 characters with a key |
| `명령 찾기` | 560 by 344, 560 by 164 for `찾은 명령`, 560 by 92 for `없음`, 560 by 48 for `식`, 560 by 100 for `식의 값`, and 560 by 134 for `식의 오류` | `모든 명령`, an empty field over ten commands of which the first is chosen, `찾은 명령`, `서랍` over three, `없음`, `zzz` without a command, `식`, `(iota 40)` without an answer, `식의 값`, the same with its value in two lines, and `식의 오류`, `(length 3)` with its sentence and three lines |
| `창` | that of its view | `탭 여럿`, five tabs, each with a place text: one that works, one that waits for a permission and is shown, one that is done and not seen, one that is idle, and one whose agent ended; `탭 없음`; `서랍 열림`, two tabs, the first with a place text and the second without one, with the drawer of the shown one open; and `좁은 창`, the tabs of `탭 여럿` in a window of 480 by 320 points |

Each tab of the examples of `목록의 줄`, of `에이전트 목록` and of `창` has a place text, but for that of `목록의 줄/일하는 곳 없음` and the second of `창/서랍 열림`. The examples of `창` are declared with `define-window-example`, and the others with `define-example`. An example of the mark, of the button, of the small button, of the agent list, of the tab bar and of the main button, none of which fills its place with a background of its own, stands on `color-background-panel`, and one of the row of a setting, of the row that opens something, of the choice, of the switch and of the steps of a size on `color-background-raised`, the surface of a group of the settings. The four kinds of waiting differ in their words alone, so one example shows them. The row whose name is being edited and the row that is dragged have no example: the app draws that field and the line of a drag outside the tree of the part, as the spec `window` says. What macOS draws has none either: the menus, the folder panel and the notifications.

#### Scenario: The examples of the default configuration

- **WHEN** `hanji draw --list` runs without a configuration of the user
- **THEN** the list holds the 11 names of `목록의 줄`, the 8 of `상태의 표시`, `단추/새 탭`, the 4 of `목록의 단추`, the 2 of `작은 단추`, the 4 of `에이전트 목록`, `탭 줄/탭 셋`, the 4 of `찾기 줄`, the 2 of `고르는 칸`, the 2 of `스위치`, `크기 조절/14`, the 5 of `설정의 줄`, the 2 of `여는 줄`, `터미널 견본/빈 자리`, the 4 of `설정 화면`, the 4 of `폴더의 줄`, `으뜸 단추/시작`, the 3 of `처음 화면`, the 4 of `명령의 줄`, the 6 of `명령 찾기` and the 4 of `창`, in the order of the table, and no other

#### Scenario: The forms and the sizes of the examples

- **WHEN** the forms of `examples.scm` are read
- **THEN** the four examples of `창` are declared with `define-window-example` and the 70 others with `define-example`, with the sizes of the table

#### Scenario: The rows of the other examples have place texts

- **WHEN** the documents of `목록의 줄/보이는 탭`, `에이전트 목록/탭 여럿`, `에이전트 목록/넘치는 목록` and `창/좁은 창` are written
- **THEN** each row of each of them shows a place text under its name

#### Scenario: Each state of a row

- **WHEN** the document of each of the first eight examples of `목록의 줄` is written in the light appearance
- **THEN** each shows the mark that the spec `tabs` gives the state, the name and the place text under it, on `color-background-panel`
- **AND** `기다림` shows `허락 필요 · ` before the place text, `오류` `오류 · ` and `완료` `완료 · `, and each other shows no words of the state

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

#### Scenario: The examples of an expression

- **WHEN** the documents of `식`, `식의 값` and `식의 오류` of `명령 찾기` are written
- **THEN** `식` shows `(iota 40)` and nothing under it, `식의 값` the same text over two lines that start with `(0 1 2` and end with `39)`, and `식의 오류` `(length 3)` over `1번째 글자: 값의 종류가 맞지 않아요` and three lines, of which the last names the integer 3

#### Scenario: The examples that share what they hold

- **WHEN** the documents of `에이전트 목록/탭 여럿` and `에이전트 목록/설정이 열림`, and the trees of the examples of `폴더의 줄` and of `처음 화면`, are written
- **THEN** both lists hold the same five names in the same order, each with the same mark and the same place text; `고른 폴더` and `고르지 않은 폴더` both hold `shop` and `~/shop`, and `긴 경로` holds `✓`; and `낮은 창` holds the four folders of `쓰던 폴더`

#### Scenario: An example without a background of its own stands on the panel

- **WHEN** the documents of `상태의 표시/오류`, `단추/새 탭`, `작은 단추/다른 폴더`, `에이전트 목록/탭 없음`, `탭 줄/탭 셋` and `으뜸 단추/시작` are written in the dark appearance
- **THEN** the background of each document is `#232326`

#### Scenario: An example of a part of a group stands on the raised surface

- **WHEN** the documents of `고르는 칸/고른 것`, `스위치/켬`, `크기 조절/14`, `설정의 줄/여럿 중 하나` and `여는 줄/시작 폴더` are written in the dark appearance
- **THEN** the background of each document is `#222226`

### Requirement: A state is told by more than colour

Each two examples of one entry differ in something other than colours: a text, a sign, the weight of a text, the count of the nodes, or the place or the size of a node. The check of the components compares each two of them with every colour left out, in the light and in the dark appearance, fails on two that differ in colours alone or in nothing in one of the appearances, and names the two examples and the appearance.

#### Scenario: The states as committed

- **WHEN** the check runs on the examples of the default configuration
- **THEN** it passes: each two rows differ in the mark, in the weight or the length of the name, or in the place text, each two marks in the sign, and each two examples of the agent list and of the window in their rows or their regions

#### Scenario: A state that differs from the default one in colour alone

- **WHEN** the check runs on a default configuration in which the row of the shown tab differs from another row in its background alone
- **THEN** it fails and names `목록의 줄/보이는 탭` and `목록의 줄/상태 없음`

#### Scenario: Two other states that differ in colour alone

- **WHEN** the check runs on a default configuration in which the marks of an error and of done are one sign in two colours
- **THEN** it fails and names `상태의 표시/오류` and `상태의 표시/완료`

#### Scenario: Two kinds of waiting as two examples

- **WHEN** the check runs on a default configuration that declares one more example of the row, of a tab that waits for an answer and is else that of `목록의 줄/기다림`
- **THEN** it passes: the two differ in the words under the name

#### Scenario: A state that differs in nothing

- **WHEN** the check runs on a default configuration in which the example `상태의 표시/쉬는 중` builds what `상태의 표시/없음` builds
- **THEN** it fails and names the two

#### Scenario: A state that is told by colour in one appearance alone

- **WHEN** the check runs on a default configuration in which the name of the shown row is bold in the light appearance and regular in the dark one
- **THEN** it fails and names `목록의 줄/보이는 탭`, `목록의 줄/상태 없음` and the dark appearance

#### Scenario: A state that is told by colour in the light appearance alone

- **WHEN** the check runs on a default configuration in which the name of the shown row is regular in the light appearance and bold in the dark one
- **THEN** it fails and names `목록의 줄/보이는 탭`, `목록의 줄/상태 없음` and the light appearance

### Requirement: The row of the list shows the mark, the name and the place text of one tab

The row of the list takes a tab, whether the window shows it, and the look. It is `size-row` high and as wide as its place, with a padding of `spacing-row`, corners of `radius-control` and its children centred in its height. It holds, `spacing-in-row` apart, the mark of the state of the tab and a column of two lines, which takes the width that is left. The lines are `spacing-lines` apart: the name of the tab at `text-name` in `color-text-primary`, which is the text that the field of a new name stands in, and under it one text at `text-small` and in a regular weight. That second line is the place text of the tab in `color-text-quiet`. In a row that asks for the person, as the spec `tabs` says, it is the words of the state, and ` · ` and the place text after them for a tab that has one, all in the colour of the mark. The second line is there, and empty, where it has nothing to show. Which state a tab has is in the spec `tabs`. The `:label` of the row is the name, the place text of a tab that has one, and the accessible name that the spec `tabs` gives the state of a tab that has one, in that order and with a comma between two of them. A click on the row runs `select-tab`, a double click `rename-tab` and a secondary click `open-tab-menu`, each with the `:id` of the tab, and a drag of the row moves that tab.

#### Scenario: A row of a tab that waits

- **WHEN** the row is built in a place 224 points wide for the tab `결제` with the `:id` 3 and the place text `payment`, which waits for a permission and is not shown, in the light appearance
- **THEN** the row is 224 by 46 with corners of 6 and the label `결제, payment, 허락 필요`, and shows no words but `결제` and `허락 필요 · payment`
- **AND** the mark `◆` starts 6 points from the left edge, and the name `결제`, at 13 points in `#1d1d1f`, and the one text `허락 필요 · payment`, at 12 points in `#8a4300`, each start at 28 points and are 190 wide
- **AND** the second line starts 2 points under that of the name, and the mark and the two lines taken together each have their middle at 23 points of the height

#### Scenario: A row of a tab without words

- **WHEN** the row is built for a tab that works, for one that is idle and for one without a status, each named `정산` and without a place text
- **THEN** the labels are `정산, 작업 중`, `정산, 쉬는 중` and `정산`, and no words of a state are shown

#### Scenario: The label of each other state

- **WHEN** the row is built for a tab named `정산`, without a place text, that waits for an answer, for a sign-in and without a kind, for one with an error, for one that is done and not seen, for one that is off and for one whose agent ended
- **THEN** the labels are `정산, 답변 필요`, `정산, 로그인 필요`, `정산, 확인 필요`, `정산, 오류`, `정산, 완료`, `정산, 꺼짐` and `정산, 끝남`
- **AND** the second lines of the first five are `답변 필요`, `로그인 필요`, `확인 필요`, `오류` and `완료`, and the last two show no words of a state
- **AND** the first three, and the row of the same tab that waits for a permission, differ from each other in the text of the second line and in the labels of the row and of its mark, and in nothing else

#### Scenario: The colour of the second line

- **WHEN** the row is built with the place text `payment` for a tab that waits for a permission, for one with an error, for one that is done and not seen and for one that works, in the light and in the dark appearance
- **THEN** the second line is `허락 필요 · payment` in `#8a4300` and `#f0a35c`, `오류 · payment` in `#a8221b` and `#ff8a80`, `완료 · payment` in `#1b642a` and `#7fd08a`, and `payment` in `#55555c` and `#adadb5`, each of the four at 12 points and in a regular weight

#### Scenario: A row of a tab without a place text

- **WHEN** the row is built for the tab `결제`, which works, with the place text `payment` and for the same tab with the place text `""`
- **THEN** both rows are 46 high, the mark and the name have the same places and sizes in both, and the second shows nothing under the name

#### Scenario: A row that asks, of a tab without a place text

- **WHEN** the row is built for the tab `결제`, which waits for a permission, with the place text `payment` and for the same tab with the place text `""`
- **THEN** the mark, the name and the second line have the same places and sizes in both, and the second row shows `허락 필요` alone under the name

#### Scenario: The place text of a shown row

- **WHEN** the row is built for the tab `결제` with the place text `payment`, once as the tab that the window shows and once as another
- **THEN** the place text has a regular weight in both, also where the name is bold

#### Scenario: The label of a row with a place text and without a state

- **WHEN** the row is built for a running tab named `정산` with the place text `settle` and without a status, and for the same tab while it works
- **THEN** the labels are `정산, settle` and `정산, settle, 작업 중`

#### Scenario: The clicks of a row

- **WHEN** the row of the tab with the `:id` 3 is built
- **THEN** its click names `select-tab` with 3, its double click `rename-tab` with 3, its secondary click `open-tab-menu` with 3, the tab that a drag moves is 3, and its name is the text of the name of the tab 3

### Requirement: A name that does not fit moves nothing in its row

The name and the second line of a row keep the width that is left for them, whatever their lengths. Each of them that is longer is cut with an ellipsis, as the spec `window` says of a text, and the mark keeps its place and its size.

#### Scenario: A row with a long name

- **WHEN** the row is built in a place 224 points wide for a tab with a name of 80 characters and the place text `payment` that waits for a permission, and for the tab `결제` with the same place text in the same state
- **THEN** the mark, the name and the second line have the same places and sizes in both, and the document of the first ends the name with an ellipsis and shows `허락 필요 · payment` whole

#### Scenario: A row with a long place text

- **WHEN** the row is built in a place 224 points wide for the tab `결제` with a place text of 80 characters, and for the same tab with the place text `payment`
- **THEN** the mark, the name and the place text have the same places and sizes in both, and the document of the first ends the place text with an ellipsis and shows `결제` whole

#### Scenario: A row that asks, with a long place text

- **WHEN** the row is built in a place 224 points wide for the tab `결제`, which waits for a permission, with a place text of 80 characters, and for the same tab with the place text `payment`
- **THEN** the mark, the name and the second line have the same places and sizes in both, and the document of the first starts the second line with `허락 필요 · ` and ends it with an ellipsis
