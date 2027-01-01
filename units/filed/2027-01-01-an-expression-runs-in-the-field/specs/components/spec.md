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

Each tab of the examples of `목록의 줄`, of `에이전트 목록` and of `창` has a place text, but for that of `목록의 줄/일하는 곳 없음` and the second of `창/서랍 열림`. The examples of `창` are declared with `define-window-example`, and the others with `define-example`. An example of the mark, of the button, of the small button, of the agent list, of the tab bar and of the main button, none of which fills its place with a background of its own, stands on `color-background-panel`, and one of the row of a setting, of the row that opens something, of the choice, of the switch and of the steps of a size on `color-background-raised`, the surface of a group of the settings. The four kinds of waiting look the same, so one example shows them. The row whose name is being edited and the row that is dragged have no example: the app draws that field and the line of a drag outside the tree of the part, as the spec `window` says. What macOS draws has none either: the menus, the folder panel and the notifications.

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
