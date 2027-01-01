# components

## Purpose

The components that the default configuration of hanji draws its window with: what each is made of, what it shows in each state, what a click on it means, its examples, and the checks that make a component ready.

The words of this spec:

- A component is a function of the default configuration that takes values and returns a node, and that has an entry in the catalogue, which the spec `catalog` describes. The pattern `창` is the default part `:window`.
- A token is a value of the spec `design-tokens`, named here by its name.
- An example is what the spec `lisp` declares with `define-example` and `define-window-example`, and what an example shows is what its document shows, as that spec says.
- A target is a node that a click runs a command on.
- The checks of the components are tests of the repository. They build the examples of the default configuration in both appearances, and read no configuration of a user.

What a row says of a tab in each state of its agent, and what a click on it does, is in the spec `tabs`. How the app draws a node, reads it to VoiceOver and takes a click is in the spec `window`.

## Requirements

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
- **AND** `탭 여럿` and `설정이 열림`, in which the third tab is done and not seen, show the line `확인할 탭 1개` over the line `설정`, and `탭 없음` and `넘치는 목록` show no such line

#### Scenario: The example of the tab bar

- **WHEN** the document of `탭 줄/탭 셋` is written
- **THEN** it shows three tabs and the button `새 탭`, and the second tab alone has `color-background-shown`

#### Scenario: The examples of the window

- **WHEN** the documents of the four examples of `창` are written
- **THEN** `탭 여럿` shows five rows, each with a place text, the first with a turning sign, the second with `◆` and `color-background-shown`, the third with `✓`, the fourth with `○` and the fifth with `■`; `탭 없음` shows no row; `서랍 열림` shows two rows, the first with a place text and the second without, and the region of the drawer below that of the agent terminal; and `좁은 창` is 480 by 320 points with the first three rows whole; and `탭 여럿` and `좁은 창`, in which the third tab is done and not seen, show the line `확인할 탭 1개` over the line `설정`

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

### Requirement: Each target is 24 by 24 points or more

In each example, each target has a box of 24 points or more in its width and in its height. The box is the one that the layout gives the node: a target that a region which scrolls cuts counts by its whole box, because scrolling shows it whole. The check of the components fails on a smaller box and names the example and the command of the target.

#### Scenario: The targets as committed

- **WHEN** the check runs on the examples of the default configuration
- **THEN** it passes: a row of the list is 224 by 46, the button 56 by 28, a choice 44 by 24, a switch 40 by 24, a step of a size 28 by 24, a row that opens something 464 by 52, and a tab of the tab bar 28 high and wider than 24

#### Scenario: A target that is too low, and one that is too narrow

- **WHEN** the check runs on a default configuration in which `size-control` is 20, and on one in which `size-button` is 20
- **THEN** it fails on each and names `단추/새 탭` with the command `new-tab`

#### Scenario: A choice that its frame makes too low

- **WHEN** the check runs on a default configuration in which `spacing-track` is 3, so that a choice is 22 points high
- **THEN** it fails and names `고르는 칸/고른 것` with the command `save-setting`

#### Scenario: A switch whose knob makes it too low

- **WHEN** the check runs on a default configuration in which `size-knob` is 18, so that the switch is 22 points high
- **THEN** it fails and names `스위치/켬` with the command `save-setting`

#### Scenario: A row that the list cuts

- **WHEN** the check runs on a default configuration in which `spacing-rows` is 6, so that the region of the rows of `에이전트 목록/넘치는 목록` cuts the fourth row after 22 of its 46 points
- **THEN** it does not fail on that row

### Requirement: Each target has a name

In each example, each target has a `:label` that holds a letter, or has no `:label` and holds a text that holds a letter, so that the app reads it with a name, as the spec `window` says of a node: the app takes the label of a node that has one, and leaves out a node whose name is empty. The check of the components fails on any other target and names the example and the command of the target.

#### Scenario: The names as committed

- **WHEN** the check runs on the examples of the default configuration
- **THEN** it passes: each row has a label, and the button and each tab of the tab bar hold their words

#### Scenario: A target without a name

- **WHEN** the check runs on a default configuration in which the button holds no text and has no label, on one in which it holds no text and has the label `""`, and on one in which it holds its words and has the label `""`
- **THEN** it fails on each and names `단추/새 탭` with the command `new-tab`

#### Scenario: A label or a text without a letter

- **WHEN** the check runs on an example of a row with a command for a click that has no label and holds the text `+`, on one that holds the text `닫기` and has the label `1`, and on one that holds that text and has the label of one space
- **THEN** it fails on each and names the example with the command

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
| `rows` of `C-20` | the first row of `명령 찾기/모든 명령` | `명령의 줄/고른 명령` |
| `list` of `P-1` | the agent list of `창/탭 여럿` | `에이전트 목록/탭 여럿` |

The check fails on a difference and names the two examples and the appearance, and it fails on a component that a slot of a ready entry holds and that has no pair, and names the entry and the slot. A proposed entry has no example to compare.

#### Scenario: The joined components as committed

- **WHEN** the check of joined components runs on the default configuration and the catalogue
- **THEN** it passes for the 18 pairs, and each component that a slot of the catalogue holds has its pair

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

- **WHEN** the check runs on a default configuration in which, one at a time, the row puts a button into the place of its mark, the agent list writes a line `새 탭`, a button `▾` and a line `설정` of its own with another padding, the tab bar writes a `새 탭` of its own with another padding, the row of a setting writes a choice, a switch and steps of its own with another radius, the settings write a `✕`, a sample, a first row and a second row of their own with another radius, padding or gap, the first start writes a folder, a row under the folders and a `시작` of its own with another padding, the command palette writes a row of its own with another padding, and the window draws a list without the lines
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

### Requirement: The row of the shown tab is told by its background and by the weight of its name

The row of the tab that the window shows has `color-background-shown`, under the pointer and while it is pressed too, and its name is bold. While the settings stand in the place of the terminals no row is the shown one. Every other row has `color-background-panel`, `color-background-hover` under the pointer, `color-background-shown` while it is pressed, and a name of regular weight.

#### Scenario: The shown row and another row

- **WHEN** the row is built for a shown tab and for another, in the dark appearance
- **THEN** the first has `#3f3f46` as its background, under the pointer and while it is pressed, and a bold name, and the second `#232326`, `#34343a` under the pointer, `#3f3f46` while it is pressed and a regular name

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

### Requirement: The button runs one command and is named by its words

The button takes its words, the command that it runs and the look. It is `size-button` wide and `size-control` high, whatever its words, with a line of `color-border-edge` on each side, a padding of `spacing-control`, corners of `radius-control` and its words centred in its width and in its height at `text-small` in `color-text-primary`. Words that do not fit are cut with an ellipsis, as the spec `window` says of a text. It draws no background of its own, `color-background-hover` under the pointer, and `color-background-shown` while it is pressed. A click on it runs the command.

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

- **WHEN** the settings are built with every option free
- **THEN** they hold no button with words: a click is taken by a switch, a choice, a step of a size, a row that opens something or the small button at the top

### Requirement: The agent list holds one row a tab between its two lines

The agent list takes the view. It is a column as high and as wide as its place. At its top stands a row with a padding of `spacing-list`, which holds the line of the list with the sign `+`, the words `새 탭` and the command `new-tab`, and `spacing-control` at its right the small button with the sign `▾` and the command `open-folders`, which is read as `다른 폴더에서 새 탭 열기`. Under it the rows stand in a region that scrolls, with a padding of `spacing-list` and `spacing-rows` between them, one row of the list for each tab in the order of the tabs, each as wide as the region less the padding. At the foot stands, with a padding of `spacing-list`, the line of the list with the sign `⚙︎`, the words `설정` and the command `open-settings`, which is the marked one while the settings are open, and `spacing-rows` over it a place that is `size-line` high and as wide as that line. While the spec `tabs` has the list count the other tabs that ask for the person, that place holds the line of the list with the sign, the words and the command that the spec `tabs` gives it, which is never the marked one, and otherwise it holds nothing and takes no click. The region of the rows takes the height that the top and the foot leave, which is the same with that line and without it.

#### Scenario: A list with two tabs

- **WHEN** the agent list is built in a place of 240 by 800 points with the tabs `로그인` and then `결제`
- **THEN** the line `새 탭` is 192 by 32 at 8 points from the left and from the top, the row `로그인` is 224 by 46 at 8 points from the left and 56 from the top, the row `결제` starts 2 points under it, and the line `설정` is 224 by 32 with its left edge at 8 and its lower edge at 792
- **AND** the first line shows `+` before its words and its click names `new-tab`, and the second shows `⚙︎` and its click names `open-settings`

#### Scenario: The second button

- **WHEN** the agent list is built in a place of 240 by 800 points
- **THEN** a button of 28 by 32 that shows `▾` has its left edge at 204 and its upper edge at 8, is read as `다른 폴더에서 새 탭 열기`, and its click names `open-folders`

#### Scenario: A list with more rows than fit

- **WHEN** the agent list is built in a place of 240 by 320 points with 64 tabs
- **THEN** its tree holds 64 rows in a `scroll`, the region of the rows is 190 points high and cuts the rows that do not fit, and the line `설정` stands under it at 8 points from the left and from the lower edge

#### Scenario: The rows scroll under the pointer

- **WHEN** the app shows that list of 64 tabs, and the user scrolls the rows to the last
- **THEN** the row of the 64th tab is shown above the line `설정`, and neither line has moved

#### Scenario: A list without a tab

- **WHEN** the agent list is built with no tab
- **THEN** it holds the two lines and the button `▾`, and no row

#### Scenario: The settings are open

- **WHEN** the agent list is built with the tabs `로그인` and `결제`, of which the second is shown, while the settings are open
- **THEN** the line `설정` has `color-background-shown` and bold words, and neither row has them

#### Scenario: A list with a tab to check

- **WHEN** the agent list is built in a place of 240 by 800 points with the tabs `로그인`, which is shown, and `결제`, which is `blocked`; and in another run while the settings are open
- **THEN** the line `확인할 탭 1개` is 224 by 32 with its left edge at 8 and its lower edge at 758, shows `→` before its words, and its click names `select-tab-to-check`; in the other run the line `설정` has `color-background-shown`; and in neither run has the line `확인할 탭 1개` that background or bold words

#### Scenario: The place of the line with and without a tab to check

- **WHEN** the agent list is built in a place of 240 by 320 points with 64 tabs, of which none is `blocked`; and in another run with the 60th `blocked`
- **THEN** in both runs the region of the rows is 190 points high, each row and the lines `새 탭` and `설정` stand at the same places, and in the first run nothing between the region of the rows and the line `설정` shows a sign or a word or takes a click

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

### Requirement: The window places the agent list beside the terminals

The pattern `창` takes the view. It places the agent list at the left, `size-list` wide and as high as the window, on `color-background-panel` and with `color-border-edge` at its right edge. The agent terminal takes the rest of the width, and the drawer of the shown tab, while it is open, the lower `size-drawer` of that region, with `color-border-edge` at its upper edge.

#### Scenario: The window at 1,200 by 800 points

- **WHEN** the window is built for 1,200 by 800 points with two tabs and a closed drawer, in the light appearance
- **THEN** the agent list takes the points 0 to 240 of the width and the whole height, on `#f3f3f5` with a line of `#cfcfd6` at its right edge, and the region of the agent terminal the points 240 to 1,200 and the whole height

#### Scenario: The window with an open drawer

- **WHEN** the window is built for 1,200 by 800 points with the drawer of the shown tab open
- **THEN** the region of the drawer is 960 by 320 under the region of the agent terminal, with a line of `#cfcfd6` at its upper edge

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

The choice takes the name of what is chosen, its width, the look, the words of its value, whether it is the chosen one, and the command with its arguments. It is as wide as it is told, whatever its words, and as high as the inside of the track that it stands on, with a padding of `spacing-control` and corners of `radius-choice`, and shows its words centred in its width and in its height at `text-small` in `color-text-primary`. The chosen one has `color-background-thumb`, under the pointer too, and bold words, and each other no background, `color-background-shown` under the pointer and words of regular weight. Each has `color-background-thumb` while it is pressed. Its `:label` is the name, the words and, for the chosen one, `고름`, with a comma between two of them. A click runs the command, also on the chosen one.

#### Scenario: A chosen value and another one

- **WHEN** the choices `네모`, which is chosen, and `막대` are built for `커서 모양` with the width `size-choice` on their track in the light appearance
- **THEN** both are 44 by 24, the first has `#ffffff`, under the pointer and while it is pressed too, bold words and the label `커서 모양, 네모, 고름`, and the second no background, `#cfcfd8` under the pointer, `#ffffff` while it is pressed, regular words and the label `커서 모양, 막대`
- **AND** both have corners of 4 and words at 12 points in `#1d1d1f`, centred in a place that starts 4 points from the left edge and ends 4 points from the right edge, with its middle at 12 points of the height

#### Scenario: Words that are wider than a choice

- **WHEN** the choices `네모` and `다시 시작하기` are built on one track with the width `size-choice`
- **THEN** both are 44 by 24

#### Scenario: The command of a choice

- **WHEN** the choices `Alt`, which is chosen, and `글자` of `Option 키` are built with the command `save-setting` and the arguments `:option-key` and `:alt`, and `:option-key` and `:characters`
- **THEN** the click of each names `save-setting` with its two arguments

#### Scenario: The words of the settings fit

- **WHEN** a choice is built, chosen and not chosen, with each of the words that the spec `settings` offers and the width that its row gives it
- **THEN** its document shows the words whole

### Requirement: The row of a setting shows a name, what holds and what can be done

The row of a setting takes the name of the setting, the words of the second line, the look, and its controls. It is `size-setting` high and as wide as its place, with its children `spacing-setting` apart, as far from the left and from the right edge, and centred in its height. It holds a column of its lines, which takes the width that is left, and at the right its control, which is a switch, a track with choices or a track with the steps of a size. The lines are `spacing-lines` apart: the name at `text-body` in `color-text-primary` and under it the words at `text-small` in `color-text-quiet`. Without words the name is the only line. A line that is too long is cut with an ellipsis. The row itself is no target.

#### Scenario: A row with choices

- **WHEN** the row is built in a place 464 points wide for `커서 모양` with the choices `네모`, which is chosen, `막대` and `밑줄`, in the light appearance
- **THEN** it is 464 by 52 without a line of its own, shows `커서 모양` at 14 points in `#1d1d1f` at 12 points from the left edge, and the three choices on one track that ends 12 points from the right edge
- **AND** the place of the name ends 12 points before the track, and the name and each choice have their middle at 26 points of the height

#### Scenario: A row with the steps of a size

- **WHEN** the row is built in a place 464 points wide for `글자 크기` with the steps around `14`
- **THEN** it is 464 by 52, and the track with the steps ends 12 points from the right edge and has its middle at 26 points of the height

#### Scenario: A row with a second line

- **WHEN** the row is built for `꺼진 탭` with the words `hanji를 다시 켰을 때` and its two choices, in the light appearance
- **THEN** it shows `hanji를 다시 켰을 때` at 12 points in `#55555c`, starting 2 points under the name, and the choices at the right
- **AND** the two lines taken together and the track have their middle at 26 points of the height

#### Scenario: A row without words

- **WHEN** the row is built for `알림` with its switch, once with the words `시스템 설정의 알림에서 hanji를 켜 주세요` and once without words
- **THEN** both are 52 high, and the switch ends 12 points from the right edge and has the same place and size in both
- **AND** the second holds the name as its only line, with its middle at 26 points of the height, as the switch has

#### Scenario: What a click on a row does

- **WHEN** the row is built with a switch
- **THEN** the switch names its command, and the row names none

#### Scenario: Words that do not fit

- **WHEN** the row is built with a name of 80 characters, and with a second line of 80 characters
- **THEN** each is cut with an ellipsis, and the control has the place and the size that it has with short words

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

### Requirement: The second line of a setting says what holds

The second line of the row of an option shows the first of these that holds: for refused notifications that are on, `시스템 설정의 알림에서 hanji를 켜 주세요`; for `:default-configuration` the words `기본 설정을 쓰고 있어요: ` and the value; for a file of the person its path, `에서 정한 값이에요: ` and the value; the value, when the row has choices and none stands for it; the words of the row in the table of the spec `settings`; and else nothing. Under `:default-configuration` and for an option that a file of the person sets the row has no control and opens nothing, whatever its second line shows. A value is written with the words of its choice, a switch with `켬` and `끔`, a folder as it is, the fonts by the first of their list, the size as a number, and the opacity in percent.

#### Scenario: An option that a file sets

- **WHEN** the settings are built with the size 15 set in `init.scm`
- **THEN** the row `글자 크기` shows `init.scm에서 정한 값이에요: 15` and no steps, and each other row what it shows without that

#### Scenario: The default configuration is chosen

- **WHEN** the settings are built with every option under `:default-configuration`
- **THEN** the row `알림` shows `기본 설정을 쓰고 있어요: 켬` and the row `꺼진 탭` `기본 설정을 쓰고 있어요: 볼 때 시작`, no row of an option has a control, a value or an arrow at the right, or opens anything, and the last two rows open what they name

#### Scenario: macOS does not allow the notifications

- **WHEN** the settings are built with refused notifications, once with `:notifications` `#t` and once with `#f`
- **THEN** the row `알림` shows `시스템 설정의 알림에서 hanji를 켜 주세요` the first time and no second line the second time, and its switch each time

#### Scenario: A value that no choice stands for

- **WHEN** the settings are built with the opacity 0.85 in `settings.scm`
- **THEN** the row `배경의 진하기` shows `85%` in its second line and three choices of which none is chosen

#### Scenario: A value that a choice stands for

- **WHEN** the settings are built with the opacity 0.9 in `settings.scm`
- **THEN** `90%` is the chosen one in the row `배경의 진하기`, and its second line shows nothing

#### Scenario: The folder and the font in force

- **WHEN** the settings are built with the folder `~/work` and the fonts `Monaco` and `Apple SD Gothic Neo` in `settings.scm`
- **THEN** the row `시작 폴더` shows `~/work` before its arrow and `새 탭이 여기에서 열려요` in its second line, and the row `글꼴` shows `Monaco` before its arrow and no second line

#### Scenario: A folder that a file sets

- **WHEN** the settings are built with the folder `~/work` set in `init.scm`, and the fonts `Monaco` and `Apple SD Gothic Neo` in `hanjirc`
- **THEN** the second line of the row `시작 폴더` shows `init.scm에서 정한 값이에요: ~/work` and that of the row `글꼴` `hanjirc에서 정한 값이에요: Monaco`, both rows show neither a value nor an arrow at the right, and neither is a target

#### Scenario: Refused notifications that the settings cannot turn off

- **WHEN** the settings are built with refused notifications and `:notifications` `#t`, once set in `init.scm` and once under `:default-configuration`
- **THEN** the row `알림` shows `시스템 설정의 알림에서 hanji를 켜 주세요` and nothing else in its second line each time, and has no switch

#### Scenario: Refused notifications that a file turns off

- **WHEN** the settings are built with refused notifications and `:notifications` `#f` set in `init.scm`
- **THEN** the row `알림` shows `init.scm에서 정한 값이에요: 끔`

#### Scenario: The line of the file

- **WHEN** the settings are built for a person without a file, and for one who has a `hanjirc` and no other file
- **THEN** each time the second line of the row `설정 파일` shows `Lisp로 직접 바꿔요. 저장하면 바로 적용돼요`, and the value before its arrow is `init.scm`, the file that a click opens

### Requirement: An example takes its side from the token that gives it in the window

The height of each example of `목록의 줄` is the value of the token `size-row`, that of each example of `설정의 줄` and of `여는 줄` the value of `size-setting`, that of the example of `터미널 견본` the value of `size-sample`, that of each example of `명령의 줄` the value of `size-command`, the width of each example of `명령 찾기` that of `size-command-palette`, that of each example of `목록의 단추`, of `폴더의 줄` and of `으뜸 단추` the value of `size-line`, of `size-folder` and of `size-main-button`, the width of each example of the last two that of `size-start`, and the width of each example of `에이전트 목록` the value of `size-list`. A change of one of these tokens changes these sides as it changes the window. Each other side stays as the table of "Each component has an example of each of its states" gives it, the width of an example of `목록의 줄` among them, also when the list is wider.

#### Scenario: A higher row and a wider list

- **WHEN** the default configuration is read with a `size-row` of 90, and in another case with a `size-list` of 300
- **THEN** in the first case the five rows of the window of `창/탭 여럿` and the 11 examples of `목록의 줄` are 90 points high and those examples 224 points wide; in the second the rows of that window are as wide as a list of 300 points lets them be, 284, the four examples of the agent list are 300 points wide, three of them 480 points high and one 320, and the examples of `목록의 줄` stay 224 by 46

#### Scenario: Higher rows of the settings

- **WHEN** the default configuration is read with a `size-setting` of 90
- **THEN** the five examples of `설정의 줄` and the two of `여는 줄` are 464 by 90, and so high are the rows of `설정 화면/고를 수 있음`

#### Scenario: A higher sample

- **WHEN** the default configuration is read with a `size-sample` of 150
- **THEN** `터미널 견본/빈 자리` is 464 by 150, and so high is the sample of `설정 화면/고를 수 있음`

#### Scenario: Higher rows of the commands and a wider palette

- **WHEN** the default configuration is read with a `size-command` of 50 and a `size-command-palette` of 700
- **THEN** the four examples of `명령의 줄` are 552 by 50, and the six of `명령 찾기` are 700 wide

#### Scenario: Other sizes of the lines and of the first start

- **WHEN** the default configuration is read with a `size-line` of 40, a `size-folder` of 70, a `size-main-button` of 50 and a `size-start` of 500
- **THEN** the four examples of `목록의 단추` are 184 by 40, the four of `폴더의 줄` 500 by 70, and `으뜸 단추/시작` is 500 by 50

#### Scenario: The tokens as committed

- **WHEN** the default configuration is read as committed
- **THEN** each example has the size of the table: those of `목록의 줄` 224 by 46, those of `설정의 줄` and of `여는 줄` 464 by 52, that of `터미널 견본` 464 by 104, and those of the agent list 240 by 480 and 240 by 320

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

### Requirement: A line parts two rows of a group

A line of `color-border-edge` stands at the lower edge of each row of a group of the settings but the last one, and takes no height.

#### Scenario: The lines of a group

- **WHEN** the settings are built with every option free, in the light appearance
- **THEN** in each of the four groups each row but the last has a line of `#cfcfd6` at its lower edge, and `알림`, `굵은 글자 밝게`, `Option 키` and `설정 파일`, the last rows of their groups, have none

#### Scenario: A group with one row

- **WHEN** the settings are built on Windows with every option free
- **THEN** the card of `선택하면 복사` is 52 points high and holds no line

### Requirement: Each target has a background for the pointer and one for a press

Each node of an example that names a command for a click has a `:hover-background` and a `:pressed-background`. What is pressed looks as what is taken: the second is `color-background-shown`, the background of a shown row, and for the choice and the steps of a size `color-background-thumb`, that of a chosen choice. A switch has the background that it gets with the click. The main button has `color-background-accent-hover` and `color-background-accent-pressed`, so that it keeps its colour. The check of the targets fails on a node with such a command that lacks one of the two, and names the example, the command and the property.

#### Scenario: The targets as committed

- **WHEN** the check of the targets reads each example of the default configuration in both appearances
- **THEN** it passes, and the `:pressed-background` of each choice and of each step of a size is the value of `color-background-thumb` of that appearance, that of a switch the value of `color-background-off` while it is on and of `color-background-accent` while it is off, that of `시작` the value of `color-background-accent-pressed`, and that of each other target the value of `color-background-shown`

#### Scenario: A target without one of the two

- **WHEN** the check runs, one at a time, on an example of a row with a command for a click that has no `:hover-background`, and on one that has no `:pressed-background`
- **THEN** it fails on each and names the example, the command and the property

### Requirement: The line of the list shows its words and the key that does the same

The line of the list takes a sign, its words, the command that it runs, whether it is the marked one, and the look. It is `size-line` high, with a padding of `spacing-row`, corners of `radius-control` and `spacing-in-row` between its children, which are centred in its height. It holds the sign at `text-sign` in `color-text-quiet` in the width of a mark, the words at `text-name` in `color-text-primary`, and at its right edge, at `text-small` in `color-text-quiet`, the key that `key-of` of the spec `lisp` gives for its command, or nothing. It has the backgrounds and the weight of a shown row when it is the marked one, and those of another row otherwise. A click on it runs the command, and its words are its label.

#### Scenario: The line of a new tab

- **WHEN** the line is built 184 points wide on macOS with `+`, `새 탭` and `new-tab`, in the light appearance
- **THEN** it is 32 points high with corners of 6, shows `+` at 6 points from the left edge, `새 탭` at 28 at 13 points in `#1d1d1f`, and `⌘T`, which ends 6 points from the right edge, at 12 points in `#55555c`
- **AND** `+` is at 16 points in `#55555c`, the words are of regular weight, and each of the three has as much room over it as under it
- **AND** it has `#f3f3f5`, `#dedee4` under the pointer and `#cfcfd8` while it is pressed, is read as `새 탭`, and its click names `new-tab`

#### Scenario: The marked line

- **WHEN** the line is built as the marked one with `⚙︎`, `설정` and `open-settings`
- **THEN** it has `color-background-shown`, under the pointer and while it is pressed too, and its words are bold

#### Scenario: No key runs the command

- **WHEN** the line is built with a command that no key runs
- **THEN** it shows its sign and its words where they stand with a key, and nothing at the right

### Requirement: The small button shows one sign and is read by its words

The small button takes a sign, the words that it is read by, the command that it runs, and the look. It is `size-control` wide and `size-line` high, with corners of `radius-control`, and its sign centred in it at `text-sign` in `color-text-quiet`. It draws no background of its own, `color-background-hover` under the pointer, and `color-background-shown` while it is pressed.

#### Scenario: The button for another folder

- **WHEN** the small button is built with `▾`, `다른 폴더에서 새 탭 열기` and `open-folders`, in the light appearance
- **THEN** it is 28 by 32 with corners of 6, shows `▾` alone in its middle at 16 points in `#55555c`, is read as `다른 폴더에서 새 탭 열기`, and its click names `open-folders`
- **AND** it has no background, `#dedee4` under the pointer and `#cfcfd8` while it is pressed

### Requirement: The row of a folder shows its name, its path and whether it is the chosen one

The row of a folder takes the folder, whether it is the chosen one, and the look. It is `size-folder` high, with corners of `radius-group` and `spacing-folder` before, between and after its children, which are centred in its height. It holds the name of the folder, as the spec `tabs` names it in the menu, at `text-body` in `color-text-primary`, `spacing-lines` under it the path at `text-small` in `color-text-quiet`, and at the right, in the width of a mark, `✓` for the chosen one and nothing for another. The chosen one stands on `color-background-raised`, under the pointer too, with a line of `color-border-accent` on each side, and its name is bold. Another has `color-background-page`, `color-background-hover` under the pointer, no line and a name of regular weight. A click runs `choose-start-folder` with the folder. It is read as its name and its path, and the chosen one with `고름` after them.

#### Scenario: The chosen folder and another one

- **WHEN** the row is built 440 points wide for `~/work/shop`, once as the chosen one and once not, in the dark appearance
- **THEN** both are 440 by 56 and show `shop` and `~/work/shop` at the same places, the first with `✓`, a bold name, `#222226` and a line of `#6f9cf3` on each of its four sides, and the second with no sign, `#18181a`, and `#34343a` under the pointer
- **AND** the first has `#222226` under the pointer too, and the second no line and a name of regular weight
- **AND** the first is read as `shop, ~/work/shop, 고름` and the second as `shop, ~/work/shop`, and the click of each names `choose-start-folder` with `~/work/shop`

#### Scenario: The places and the texts of the row

- **WHEN** the row is built 440 points wide for `~/work/shop` as the chosen one, in the dark appearance
- **THEN** it has corners of 10, its name starts 16 points from the left edge at 14 points in `#e6e6e8`, the path starts 2 points under the name at 12 points in `#adadb5`, and `✓` stands in the 14 points that end 16 points from the right edge
- **AND** the two lines together, and `✓`, have as much room over them as under them

#### Scenario: A folder that is not chosen in the light appearance

- **WHEN** the row is built 440 points wide for `~/work/shop` and not as the chosen one, in the light appearance
- **THEN** it has corners of 10 and `#ffffff`, and `#dedee4` under the pointer, and shows `shop` at 14 points in `#1d1d1f` and under it `~/work/shop` at 12 points in `#55555c`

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
- **AND** it has `#ffffff`, `#dedee4` under the pointer and `#cfcfd8` while it is pressed, is read as `다른 폴더 고르기…`, and its click names `choose-other-start-folder`

#### Scenario: The row under the folders in the dark appearance

- **WHEN** the row of other folders is built 440 points wide, in the dark appearance
- **THEN** it has `#18181a`, and `#34343a` under the pointer, and its words have `#e6e6e8`

### Requirement: The main button runs the one act of its screen

The main button takes its words, the command that it runs, and the look. It is as wide as its place and `size-main-button` high, with corners of `radius-group`, and its words centred in it, bold, at `text-body` in `color-text-on-accent`. It has `color-background-accent`, `color-background-accent-hover` under the pointer, and `color-background-accent-pressed` while it is pressed.

#### Scenario: The button `시작`

- **WHEN** the main button is built 440 points wide with `시작` and `start-in-chosen-folder`, in the light appearance
- **THEN** it is 440 by 40 with corners of 10, shows `시작` in the middle, bold, at 14 points in `#ffffff` on `#2f6bdb`, has `#2258c4` under the pointer and `#1a47a1` while it is pressed, and its click names `start-in-chosen-folder`

### Requirement: The first start asks one thing in the middle of the window

The first start takes the view and the list of folders that the spec `lisp` gives. It fills its place with `color-background-page` and holds, in a region that scrolls with a padding of `spacing-page`, one column in the middle of the width and of the height. The column is as wide as the region, and `size-start` at most. `spacing-page` apart, it holds the title, the folders and the main button `시작`. The title is `Claude를 어느 폴더에서` and `시작할까요?` on two lines, bold, at `text-title` in `color-text-primary`, and `spacing-in-row` under them `한 번만 고르면 돼요. 새 탭도 이 폴더에서 열려요.` at `text-body` in `color-text-quiet`. The folders are one row of a folder for each folder of the list, in its order, `spacing-rows` apart, and as far under them the row of other folders. Each line of the title and the sentence start at the left edge of the column.

#### Scenario: Two folders in a large window

- **WHEN** the first start is built in a place of 960 by 800 points with `~/shop` and `~/`, in the light appearance
- **THEN** the column is 440 points wide with its left edge at 260, and as much room stands over it as under it, on `#ffffff`
- **AND** it shows the two lines of the title, the sentence, `shop`, which is the chosen one, `홈 폴더`, `다른 폴더 고르기…` and `시작` in this order from the top

#### Scenario: The texts and the distances of the first start

- **WHEN** the first start is built in a place of 960 by 800 points with `~/shop` and `~/`, in the light appearance
- **THEN** the title is bold at 24 points in `#1d1d1f`, and the sentence stands 8 points under it at 14 points in `#55555c`
- **AND** the first folder starts 24 points under the sentence, each of the two folders and `다른 폴더 고르기…` 2 points under the one before, and `시작` 24 points under the last of them
- **AND** the two lines of the title, `Claude를 어느 폴더에서` and `시작할까요?`, and the sentence `한 번만 고르면 돼요. 새 탭도 이 폴더에서 열려요.` start at the left edge of the column, and the names of the folders and the words `다른 폴더 고르기…` 16 points from it

#### Scenario: Four folders in the dark appearance

- **WHEN** the first start is built in a place of 960 by 800 points with `~/shop`, `~/work/blog`, `/usr/share` and `~/`, in the dark appearance
- **THEN** it shows `shop`, which is the chosen one, `blog`, `share` and `홈 폴더` in this order, on `#18181a`, with the title in `#e6e6e8` and the sentence in `#adadb5`

#### Scenario: The first start in a small window

- **WHEN** the first start is built in a place of 480 by 320 points with four folders, and the person turns the wheel down over it
- **THEN** the column is 432 points wide and starts 24 points from the upper edge, and after the wheel `시작` is whole, 24 points from the lower edge

#### Scenario: Another folder is the chosen one

- **WHEN** the first start is built with `~/shop` and `~/`, and `~/` was pressed
- **THEN** `홈 폴더` is the chosen one, `shop` is not, and no row stands at another place than before

### Requirement: The switch turns one setting on and off

The switch takes the name of a setting, whether it is on, the look, and the command with its arguments. It is `size-switch` wide and as high as its knob and a padding of `spacing-track` around it, with corners of `radius-switch`. The knob is `size-knob` wide and high, with corners of `radius-knob`, in `color-background-knob`, and stands at the right while the switch is on and at the left while it is off. The switch has `color-background-accent` and `color-background-accent-hover` under the pointer while it is on, and `color-background-off` and `color-background-off-hover` while it is off. While it is pressed it has the background that it gets with the click. Its `:label` is the name, a comma and `켬` or `끔`. A click runs the command.

#### Scenario: A switch that is on and one that is off

- **WHEN** the switch is built for `알림`, once on and once off, in the light appearance
- **THEN** both are 40 by 24 with corners of 12, and the knob is 20 by 20 with corners of 10 in `#ffffff`, 2 points from the upper and from the lower edge
- **AND** the one that is on has `#2f6bdb`, `#2258c4` under the pointer and `#8a8a94` while it is pressed, its knob ends 2 points from the right edge, and it is read as `알림, 켬`
- **AND** the one that is off has `#8a8a94`, `#74747e` under the pointer and `#2f6bdb` while it is pressed, its knob starts 2 points from the left edge, and it is read as `알림, 끔`

#### Scenario: The switch in the dark appearance

- **WHEN** the switch is built for `알림`, once on and once off, in the dark appearance
- **THEN** the first has `#3369cf` and the second `#7c7c86`, and both knobs are `#ffffff`

#### Scenario: The command of a switch

- **WHEN** the switch of the row `알림` is built, once on and once off
- **THEN** the click of the first names `save-setting` with `:notifications` and `#f`, and that of the second with `:notifications` and `#t`

### Requirement: A track holds what belongs to one setting

The choices of one setting, and the steps of a size, stand on one track: a row `size-control` high on `color-background-track`, with corners of `radius-control` and a padding of `spacing-track`. They stand on it side by side without a gap, each as high as the inside of the track, which is the height that the padding leaves and never less than 0. A line of the person that sets `spacing-track` or `size-control` to a value in its range is applied without a fault, also when it leaves no height. The track is as wide as what it holds and its padding, and it is no target. A row with a switch and a row without a control have no track.

#### Scenario: The tracks of two and of three choices

- **WHEN** the row `Option 키` with `Alt` chosen and the row `커서 모양` with `네모` chosen are built in the light appearance
- **THEN** the track of `Option 키` is 92 by 28 and that of `커서 모양` 136 by 28, each with corners of 6 on `#e6e6ea` and without a line, and neither names a command
- **AND** on each track the first choice starts 2 points from the left edge, each further one starts where the one before it ends, the last ends 2 points from the right edge, and each starts 2 points from the upper edge and ends 2 points from the lower one

#### Scenario: A track in the dark appearance

- **WHEN** the row `커서 모양` is built with `네모` chosen, in the dark appearance
- **THEN** the track has `#2e2e34` and `네모` `#4b4b54`

#### Scenario: A row with a switch, and one with nothing to choose

- **WHEN** the row `알림` is built, and the row `글자 크기` with the size that `init.scm` sets
- **THEN** neither row holds a track

#### Scenario: A track that leaves its choices no height

- **WHEN** a file of lines holds `set spacing-track 14`, another one `set size-control 4`, and a third one both, and the settings are built with each
- **THEN** each time no line is left out, the configuration loads, and each choice of the settings and each step of the size is 0 points high

### Requirement: The steps of a size stand around it

The steps of a size take the name of the setting, the size and the look. They stand on a track: `−`, which runs `make-font-smaller`, the size in a place `size-number` wide, and `+`, which runs `make-font-larger`. Each step is `size-control` wide, with corners of `radius-choice` and its sign centred at `text-body` in `color-text-primary`. It has no background, `color-background-shown` under the pointer and `color-background-thumb` while it is pressed. The size is bold, centred in its place at `text-small` in `color-text-primary`, and no target. The steps are read as the name of the setting and `작게` or `크게`.

#### Scenario: The steps around 14

- **WHEN** the steps are built for `글자 크기` with `14`, in the light appearance
- **THEN** the track is 92 by 28 and holds `−` in 28 by 24, `14` in 32 by 24 and `+` in 28 by 24, in this order from the left
- **AND** `−` and `+` are at 14 points and `14` bold at 12 points, each in `#1d1d1f` and in the middle of its place
- **AND** each step has corners of 4 and no background, `#cfcfd8` under the pointer and `#ffffff` while it is pressed
- **AND** the click of `−` names `make-font-smaller` and that of `+` `make-font-larger`, they are read as `글자 크기 작게` and `글자 크기 크게`, and `14` names no command

#### Scenario: Another size moves no step

- **WHEN** the steps are built with `6` and with `72`
- **THEN** `−` and `+` have the same places and sizes in both

### Requirement: The row that opens something is one target with an arrow

The row that opens something takes the name, the words of the second line, the look, the value and the command that it runs. It has the height, the distances and the lines of the row of a setting, and at the right, in place of a control, the value at `text-name` in `color-text-quiet`, which ends `spacing-in-row` before the place of the arrow, and `›` at `text-body` in `color-text-quiet`, which ends at the right edge of a place as wide as a mark. The lines take one half of the width that is left, and the value with the place of its arrow the other. A name, words and a value that do not fit are cut with an ellipsis. The whole row is the target, with corners of `radius-group`, `color-background-hover` under the pointer and `color-background-shown` while it is pressed. Its `:label` is the name, a comma and the value.

The settings have these rows that open something:

| Row | Second line | Value | Command |
| --- | --- | --- | --- |
| `시작 폴더` | that of the spec `settings` | the folder in force | `choose-new-tab-folder` |
| `글꼴` | that of the spec `settings` | the first font in force | `choose-font-family` |
| `Claude에게 맡기기` | `화면, 명령, 단축키를 말로 바꿔요` | `새 탭에서 열기` | `open-settings-agent` |
| `설정 파일` | `Lisp로 직접 바꿔요. 저장하면 바로 적용돼요` | `init.scm`, the file that the click opens, also when the person has no such file | `open-settings-file` |

#### Scenario: The row of the folder

- **WHEN** the row `시작 폴더` is built 464 points wide with the folder `~/work`, in the light appearance
- **THEN** it is 464 by 52 with corners of 10, shows `시작 폴더`, which starts 12 points from the left edge, `새 탭이 여기에서 열려요` under it, `~/work` at 13 points in `#55555c`, and `›`, which ends 12 points from the right edge
- **AND** it has `#dedee4` under the pointer and `#cfcfd8` while it is pressed, and is read as `시작 폴더, ~/work`

#### Scenario: The lines and the arrow of a row that opens something

- **WHEN** the row `시작 폴더` is built 464 points wide with the folder `~/work`, in the light appearance
- **THEN** its name is regular at 14 points in `#1d1d1f`, and its second line at 12 points in `#55555c`, 2 points under the name
- **AND** the lines are 214 points wide, and the value with the place of the arrow as wide, 12 points after them
- **AND** the value ends 8 points before the place of the arrow, which is 14 points wide, and `›` is at 14 points in `#55555c`

#### Scenario: The commands of the rows

- **WHEN** the settings are built with every option free
- **THEN** the click of each row of the table names its command, and each shows its second line and its value

#### Scenario: A value that does not fit

- **WHEN** the row `시작 폴더` is built 464 points wide with a folder of 80 characters
- **THEN** the value ends with an ellipsis, and the name, the second line and `›` stand where they stand with a short one

#### Scenario: Lines that do not fit

- **WHEN** a row that opens something is built 464 points wide with a name of 80 characters, and with a second line of 80 characters
- **THEN** each is cut with an ellipsis, and the value and `›` stand where they stand with short ones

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

### Requirement: The row of a command shows its title and its key

The row of a command takes the table of the command that the spec `lisp` gives, and the look. It is `size-command` high, with a padding of `spacing-list`, corners of `radius-control` and `spacing-in-row` between its two texts, which are centred in its height. It holds the title at `text-name` in `color-text-primary`, which takes two parts of the width, and at its right edge, in the third part, at `text-small` in `color-text-quiet`, the key that `key-of` gives for the command, or nothing. A title or a key that is wider than its part is cut, and does not move the other. The row of the chosen command has `color-background-shown`, under the pointer too, and a bold title. Each other row has no background, and `color-background-hover` under the pointer. A click on it runs the command. Its label is the title, with `, 고름` after it for the chosen one.

#### Scenario: The row of a command with a key

- **WHEN** the row is built 552 points wide on macOS for `새 탭` and `new-tab`, which is not chosen, in the light appearance
- **THEN** it is 36 high with corners of 6, shows `새 탭` 8 points from the left edge at 13 points in `#1d1d1f` and of regular weight, and `⌘T`, which ends 8 points from the right edge, at 12 points in `#55555c`, both in the middle of its height
- **AND** the title has a place of 352 points and the key one of 176, with 8 between them
- **AND** it has no background, `#dedee4` under the pointer and `#cfcfd8` while it is pressed, is read as `새 탭`, and its click names `new-tab`

#### Scenario: The chosen row

- **WHEN** the row is built for the same command as the chosen one
- **THEN** it has `#cfcfd8`, under the pointer and while it is pressed too, its title is bold, and it is read as `새 탭, 고름`

#### Scenario: A command without a key, and a long title

- **WHEN** the row is built for `글자 크게`, which no key runs, and in another case for a title of 80 characters with a key
- **THEN** the title starts at the same place in both, nothing stands at the right edge of the first, and the title of the second is cut before the place of the key, which it does not move

### Requirement: The command palette holds a field over a list of commands

The command palette takes the view and the table of the commands that the spec `lisp` gives. It is `size-command-palette` wide on `color-background-raised`, with corners of `radius-group` and `color-border-edge` on each side. It holds from the top the row of the field and the list. The row of the field is `size-command-field` high with a padding of `spacing-setting` and `color-border-edge` under it, and the field stands in it at `text-body`, centred in its height, in `color-text-primary`, or as `명령 이름이나 (식)` in `color-text-quiet` while it is empty. The field is read as `명령 이름이나 (식)`. The list scrolls, has a padding of `spacing-control`, and holds the row of each command without room between two rows, or, without a command, `맞는 명령이 없어요` at `text-name` in `color-text-quiet` in a row of `size-command` with a padding of `spacing-list`. While the field holds an expression it stands in the font of the terminals, no command and no such words stand under it, and the answer stands there: a place that scrolls, with a padding of `spacing-setting`, that holds the sentence of an error or of a refusal at `text-name` in `color-text-error`, and under it, `spacing-control` apart, each line at `text-small` in the font of the terminals, in `color-text-primary` for a value and in `color-text-quiet` for what the Lisp says of an error. Without an answer the row of the field stands alone, without the line under it.

#### Scenario: The palette with every command

- **WHEN** the palette is built with an empty field and ten commands in a place of 560 by 344 points, in the light appearance
- **THEN** it asks for a width of 560, is `#f6f6f8` with corners of 10 and a line of `#cfcfd6` on each side, and holds a row of 48 points with a line of `#cfcfd6` under it, in whose middle `명령 이름이나 (식)` stands 12 points from its left edge at 14 points in `#55555c`
- **AND** eight whole rows stand under it, whose titles start 12 points from its left edge too, and the list scrolls to the other two

#### Scenario: The palette with a text

- **WHEN** it is built with `서랍` and three commands, as high as it is by itself
- **THEN** it is 164 high, shows `서랍` in `#1d1d1f`, and the field is read as `명령 이름이나 (식)`

#### Scenario: The palette without a command

- **WHEN** it is built with `zzz` and no command, as high as it is by itself
- **THEN** it is 92 high, and shows `맞는 명령이 없어요` at 13 points in `#55555c` where the title of the first row stands, which is no target

#### Scenario: The palette with an expression

- **WHEN** it is built with the expression `(length (get (view) :tabs))` without an answer, as high as it is by itself, in the light appearance
- **THEN** it is 48 high, shows the expression in the font of the terminals at 14 points in `#1d1d1f`, and has no line under the field

#### Scenario: The palette with a value and with an error

- **WHEN** it is built with an expression and a value of two lines, in another case with the sentence `1번째 글자: 값의 종류가 맞지 않아요` and three lines, and in a third with the sentence `1번째 글자: 파일에서만 쓸 수 있어요. init.scm에 적어 주세요` alone
- **THEN** two lines stand 12 points from its left edge at 12 points in `#1d1d1f` in the font of the terminals, in the other case the sentence at 13 points in `#a8221b` with the three lines 4 points under it at 12 points in `#55555c` in the font of the terminals, in the third the sentence alone, and nothing under the field is a target

#### Scenario: The palette with more lines than fit

- **WHEN** it is built with an expression and a value of 130 lines, and is 344 high
- **THEN** the field stands where it stood, and the lines scroll under it
