# components

## MODIFIED Requirements

### Requirement: Each component has an example of each of its states

The default configuration declares these examples in `examples.scm`, in the order of the table, each named with the Korean name of its entry, `/`, and the state.

| Entry | Size in points | States |
| --- | --- | --- |
| `목록의 줄` | 224 by 46 | `상태 없음`, `작업 중`, `쉬는 중`, `기다림`, the row of a tab that waits for a permission, `오류`, `완료`, `꺼짐`, `끝남`, each of a tab that the window does not show, then `보이는 탭`, the row of a shown tab without a status, `일하는 곳 없음`, the row of `상태 없음` without a place text, and `긴 이름`, the row of a tab with a name and a place text of 80 characters each that waits for a permission |
| `상태의 표시` | 30 by 30 | `없음`, `기다림`, `오류`, `완료`, `쉬는 중`, `작업 중`, `꺼짐`, `끝남` |
| `단추` | 60 by 40 | `새 탭`, `고르기`, the button of the row `새 탭의 폴더`, and `닫기` |
| `에이전트 목록` | 240 by 480, and 240 by 320 for `넘치는 목록` | `탭 여럿`, the five tabs of `창/탭 여럿`, `탭 없음`, and `넘치는 목록`, 64 tabs |
| `탭 줄` | 480 by 32 | `탭 셋`, three tabs of which the second is shown |
| `찾기 줄` | 480 by 32 | `빈 칸`, an empty field, `맞은 곳`, `error` with the second of three matches, `없음`, `zzz` without a match, and `너무 많음`, `e` with the first of more than 10,000 |
| `고르는 칸` | 60 by 40 | `고른 것`, the value `켬` of `알림`, which is chosen, and `고르지 않은 것`, its value `끔`, which is not |
| `설정의 줄` | 464 by 46 | `여럿 중 하나`, the row `알림` with `켬` chosen, `고르는 창`, the row `새 탭의 폴더` with `~/`, `올리고 내림`, the row `글자 크기` with 14, `파일이 정한 값`, that row with 15 from `init.scm`, `macOS가 막은 알림`, and `긴 값`, the row `새 탭의 폴더` with a folder of 80 characters |
| `설정 화면` | 960 by 800, and 240 by 320 for `좁은 화면` | `고를 수 있음`, every option free, `파일이 정한 값`, the size and the font from `init.scm`, `기본 설정을 쓰는 중`, and `좁은 화면`, the options of the first |
| `창` | that of its view | `탭 여럿`, five tabs, each with a place text: one that works, one that waits for a permission and is shown, one that is done and not seen, one that is idle, and one whose agent ended; `탭 없음`; `서랍 열림`, two tabs, the first with a place text and the second without one, with the drawer of the shown one open; and `좁은 창`, the tabs of `탭 여럿` in a window of 480 by 320 points |

Each tab of the examples of `목록의 줄`, of `에이전트 목록` and of `창` has a place text, but for that of `목록의 줄/일하는 곳 없음` and the second of `창/서랍 열림`. The examples of `창` are declared with `define-window-example`, and the others with `define-example`. An example of the mark, of the button, of the agent list, of the tab bar and of the row of a setting, none of which draws a background of its own, and of the choice, which is smaller than its example, stands on `color-background-panel`, as the component does in the window. The four kinds of waiting look the same, so one example shows them. The row whose name is being edited and the row that is dragged have no example: the app draws that field and the line of a drag outside the tree of the part, as the spec `window` says. What macOS draws has none either: the menus, the folder panel and the notifications.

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
- **THEN** the three buttons show their words whole; `빈 칸` shows no word, `맞은 곳` `error` and `2/3`, `없음` `zzz` and `없음`, and `너무 많음` `e` and `1/10000+`; and `고른 것` shows a bold `켬` and `고르지 않은 것` a regular `끔`

#### Scenario: The examples of the settings

- **WHEN** the documents of the examples of `설정의 줄` and of `설정 화면` are written
- **THEN** each row of a setting shows its name and what the table names, `긴 값` a second line that ends with an ellipsis, `고를 수 있음` fourteen rows, `파일이 정한 값` two rows without a button that name `init.scm`, `기본 설정을 쓰는 중` twelve rows without a choice and a button, and `좁은 화면` the head and the rows that fit under it

#### Scenario: An example without a background of its own stands on the panel

- **WHEN** the documents of `상태의 표시/오류`, `단추/새 탭`, `에이전트 목록/탭 없음`, `탭 줄/탭 셋`, `고르는 칸/고른 것` and `설정의 줄/여럿 중 하나` are written in the dark appearance
- **THEN** the background of each document is `#232326`

### Requirement: The settings hold a head and a row for each setting

The settings take the view and the list of options that the spec `lisp` gives. They are a column as high and as wide as their place on `color-background-panel`. At the top stands a row with a padding of `spacing-list`, which holds the word `설정` at `text-name`, bold, in `color-text-primary`, and at the right the button `닫기`. Under it, in a region that scrolls, with a padding of `spacing-list` and `spacing-rows` between them, stand the rows of the options in the order of the spec `settings`, then `설정 파일` and `에이전트에게 맡기기`, each with the button `열기`.

#### Scenario: The settings of a person without a configuration

- **WHEN** the settings are built in a place of 960 by 800 points with every option free, in the light appearance
- **THEN** they show `설정` and `닫기` at the top, and under them the twelve rows of the spec `settings` in its order and the rows `설정 파일` and `에이전트에게 맡기기`, all fourteen whole
- **AND** `켬` is the chosen one in the row `알림`, and the second line of the row `글자 크기` shows `14`
- **AND** the rows `설정 파일` and `에이전트에게 맡기기` each hold the button `열기` and no other

#### Scenario: The places and the look of the settings

- **WHEN** the settings are built in a place of 960 by 800 points with every option free, in the light appearance
- **THEN** they are 960 by 800 on `#f3f3f5`, `설정` stands at 13 points, bold, in `#1d1d1f` with its place 8 points from the left edge, and `닫기` 8 points from the upper and from the right edge
- **AND** the first row is 944 wide and starts 8 points from the left edge and 48 from the upper one, and each further row starts 2 points under the row before it

#### Scenario: A low window

- **WHEN** the settings are built in a place of 240 by 320 points
- **THEN** the head keeps its height, the rows scroll under it, and each choice and each button is whole

