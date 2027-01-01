## MODIFIED Requirements

### Requirement: A pattern and a component name their function

The `function` of a ready pattern or component is the name of the function of the default configuration that builds it. The form that declares each example of a component holds a call of the function of that component. Each part that the default configuration sets is set to the function of an entry: `:window` to that of `P-1`, `:agent-list` to that of `C-4`, `:tab-bar` to that of `C-5`, `:find-bar` to that of `C-6`, `:settings` to that of `C-9`, `:first-start` to that of `C-14` and `:command-palette` to that of `C-20`. The check of entries fails on a name that the default configuration does not define, when two entries name one function, on an example of a component that does not call its function, and on a default part whose function no entry names, and names the entries and the name.

#### Scenario: The functions as committed

- **WHEN** the check reads the catalogue with the default configuration
- **THEN** the function of each of the 21 entries is a name that the default configuration defines, no two are the same, each of the 67 examples of the components calls the function of its component, and the seven default parts are set to the functions of `P-1`, `C-4`, `C-5`, `C-6`, `C-9`, `C-14` and `C-20`

#### Scenario: A function that is not there, and one that is named twice

- **WHEN** the check reads a catalogue in which `C-3` names the function `knob-of`, which the default configuration does not define, and one in which `C-2` and `C-3` name one function
- **THEN** it returns a fault that names `C-3` and `knob-of`, and one that names `C-2`, `C-3` and the function

#### Scenario: Two entries with their functions exchanged

- **WHEN** the check reads a catalogue in which `C-2` names the function of the button and `C-3` that of the mark
- **THEN** it returns faults that name `C-2` and `C-3`, because the examples of `상태의 표시` do not call the function of the button, and those of `단추` not that of the mark

#### Scenario: A default part of a function that no entry names

- **WHEN** the check reads the catalogue with a default configuration that sets the part `:agent-list` to a new function, which no entry names
- **THEN** it returns a fault that names the part and the function

### Requirement: A pattern and a component name their examples

The `examples` of a pattern or a component are the states of its examples, in the order in which the default configuration declares them. The name of an example is the Korean name of its entry, `/`, and the state. A component names examples that `define-example` declares, and a pattern examples that `define-window-example` declares. Each example that the default configuration declares is named by one entry, and each name that an entry gives is an example of the default configuration. The check of entries fails otherwise and names the entry and the example.

#### Scenario: The examples as committed

- **WHEN** the check reads the catalogue with the default configuration
- **THEN** each of the 71 examples of the default configuration is named by one entry, in the order of their declaration, and no entry names another

#### Scenario: An example without an entry, and an entry without its example

- **WHEN** the check reads the catalogue with a default configuration that declares one more example, `단추/지우기`, and then a catalogue whose `C-3` names the state `지우기` with the default configuration as committed
- **THEN** it returns a fault that names `단추/지우기` in each case, the second with `C-3`

#### Scenario: The states in another order

- **WHEN** the check reads a catalogue whose `C-2` names `기다림` before `없음`, which the default configuration declares first
- **THEN** it returns a fault that names `C-2` and `상태의 표시/없음`, the first example that stands after one that is declared later

#### Scenario: An example of the wrong kind

- **WHEN** the check reads the catalogue with a default configuration that declares `단추/새 탭` with `define-window-example`, and with one that declares `창/탭 없음` with `define-example`
- **THEN** it returns a fault that names `C-3` and `단추/새 탭`, and one that names `P-1` and `창/탭 없음`

### Requirement: A pattern and a component name the tokens that change their examples

The `tokens` of a ready pattern or component are the tokens under which the check of the probe of the spec `design-tokens` finds a property of an example of the entry changed, those that reach it through a component that it holds, and that of the background on which its example stands, among them. The check of the components fails on a token that an entry names and that changes none of its examples, and on a token that changes one and that the entry does not name, and names the entry and the token.

#### Scenario: The tokens as committed

- **WHEN** the check runs on the catalogue and the default configuration
- **THEN** it passes: for the pattern and for each of the 20 components the tokens that it names are those that change its examples

#### Scenario: The tokens of the button and of the frame

- **WHEN** the entries of `C-3` and of `P-1` are read
- **THEN** the tokens of `C-3` are `T-size-button`, `T-size-control`, `T-spacing-control`, `T-radius-control`, `T-text-small`, `T-color-text-primary`, `T-color-border-edge`, `T-color-background-hover`, `T-color-background-shown` and `T-color-background-panel`, and those of `P-1` hold `T-size-list`, `T-size-drawer` and `T-color-border-edge` among those of the agent list, and not `T-spacing-bar`

#### Scenario: The tokens of the command palette

- **WHEN** the entries of the pattern and of the 20 components are read
- **THEN** `C-20` alone names `T-size-command-palette` and `T-size-command-field`, and `C-19` and `C-20` alone `T-size-command`

#### Scenario: The token of the gap between the lines of a row

- **WHEN** the entries of the pattern and of the 20 components are read
- **THEN** `C-1`, `C-4`, `C-8`, `C-9`, `C-12`, `C-14`, `C-17` and `P-1` name `T-spacing-lines`, and `C-2`, `C-3`, `C-5`, `C-6`, `C-7`, `C-10`, `C-11`, `C-13`, `C-15`, `C-16`, `C-18`, `C-19` and `C-20` do not

#### Scenario: The tokens of the groups and of the choices

- **WHEN** the entries of the pattern and of the 20 components are read
- **THEN** `C-9` alone names `T-spacing-groups`, `T-spacing-title` and `T-size-page`, `C-9` and `C-18` alone name `T-size-sample` and `T-spacing-sample`, `C-9`, `C-12`, `C-13`, `C-14`, `C-17`, `C-18` and `C-20` alone `T-radius-group`, `C-7` and `C-9` alone `T-size-choice`, `C-8` and `C-9` alone `T-size-wide-choice`, `C-7`, `C-8`, `C-9` and `C-16` alone `T-radius-choice` and `T-color-background-track`, those four and `C-15` alone `T-spacing-track`, `C-8`, `C-9` and `C-15` alone `T-size-switch`, and `C-7`, `C-8`, `C-9`, `C-12`, `C-14`, `C-15`, `C-16`, `C-17`, `C-19` and `C-20` alone `T-color-background-raised`
- **AND** neither `C-7` nor `C-9` names `T-size-button`, and `C-9` does not name `T-spacing-rows`

#### Scenario: A token that is named and not read, and one that is read and not named

- **WHEN** the check runs on a catalogue whose `C-3` names `T-size-row` too, on one whose `C-3` leaves out `T-radius-control`, and on one whose `P-1` leaves out `T-size-list`
- **THEN** it fails and names `C-3` with `T-size-row`, `C-3` with `T-radius-control`, and `P-1` with `T-size-list`

### Requirement: The token layer is the tokens of `tokens.scm`

The list `tokens` holds one entry for each token of `tokens.scm` and no other, each with its `name` and with `use`, a text that says what the token is used for. An entry of a token of `color-text-` holds `standsOn`, and no other entry does. The check of entries fails on a token of `tokens.scm` without an entry, on an entry without such a token, on a `use` without a letter, and on a `standsOn` that is missing or misplaced, and names the token.

#### Scenario: The tokens as committed

- **WHEN** the check reads the catalogue with the default configuration
- **THEN** the list holds the 66 tokens of `tokens.scm`, each with a text of its use, and the six colours of text with what they stand on

#### Scenario: A token on one side alone

- **WHEN** the check reads the catalogue with a `tokens.scm` that holds one more token, `size-dial`, and then a catalogue with an entry `size-dial` with `tokens.scm` as committed
- **THEN** it returns a fault that names `size-dial` in each case

#### Scenario: A token without a use, and a misplaced `standsOn`

- **WHEN** the check reads three catalogues whose token `size-row` has the `use` `""`, `—` and `12` in turn, one whose `size-row` holds `standsOn`, and one whose `color-text-quiet` holds none
- **THEN** it returns a fault for each that names the token

### Requirement: The catalogue holds the window, its scenarios and its components

The lists `services`, `screens`, `scenarios`, `patterns`, `components` and `joiningRules` hold these entries and no other, each standing as ready.

| Number | Name | What it is made of |
| --- | --- | --- |
| `G-1` | hanji (한지) | the screen `V-1` |
| `V-1` | Window (창) | the pattern `P-1` |
| `S-1` | Show another tab (다른 탭 보기) | a step on `C-1` with `R-4`, in `P-1` |
| `S-2` | Open a tab (새 탭 열기) | a step on `C-10` with `R-5`, in `P-1` |
| `S-3` | Rename a tab (탭 이름 바꾸기) | a step on `C-1` with `R-6`, in `P-1` |
| `S-4` | Open a tab in another folder (다른 폴더에 탭 열기) | a step on `C-11` with `R-5`, in `P-1` |
| `S-5` | Move a tab (탭 옮기기) | a step on `C-1` with `R-13`, in `P-1` |
| `S-6` | Choose an act for a tab (탭에 할 일 고르기) | a step on `C-1` with `R-14`, in `P-1` |
| `S-7` | Find a word (글 찾기) | a step on `C-6` with `R-15`, in `P-1` |
| `S-8` | Change a setting (설정 바꾸기) | a step on `C-7` with `R-5`, in `P-1` |
| `S-9` | Choose the folder of Claude (Claude 를 시작할 폴더 고르기) | a step on `C-12` and one on `C-13`, each with `R-5`, in `P-1` |
| `S-10` | Find a command (명령 찾기) | a step on `C-20` with `R-15` and one on `C-19` with `R-5`, in `P-1` |
| `P-1` | Window frame (창) | the slot `list`, which holds `C-4` and allows `R-4`, `R-5`, `R-6`, `R-13` and `R-14`, and the slots `terminal` and `drawer`, which hold no component and allow no meaning |
| `C-1` | Row of the list (목록의 줄) | the slot `mark`, which holds `C-2` and allows no meaning. It takes `R-4`, `R-6`, `R-13` and `R-14` |
| `C-2` | Mark of a state (상태의 표시) | no slot. It takes no meaning |
| `C-3` | Button (단추) | no slot. It takes `R-5` |
| `C-4` | Agent list (에이전트 목록) | the slot `rows`, which holds `C-1` and allows `R-4`, `R-6`, `R-13` and `R-14`, the slot `head`, which holds `C-10` and `C-11` and allows `R-5`, and the slot `foot`, which holds `C-10` and allows `R-5`. It takes `R-4`, `R-5`, `R-6`, `R-13` and `R-14` |
| `C-5` | Tab bar (탭 줄) | the slot `end`, which holds `C-3` and allows `R-5`. It takes `R-4` and `R-5` |
| `C-6` | Find bar (찾기 줄) | no slot. It takes `R-15` |
| `C-7` | Choice (고르는 칸) | no slot. It takes `R-5` |
| `C-8` | Row of a setting (설정의 줄) | the slot `control`, which holds `C-7`, `C-15` and `C-16` and allows `R-5`. It takes `R-5` |
| `C-9` | Settings (설정 화면) | the slot `head`, which holds `C-11` and allows `R-5`, the slot `sample`, which holds `C-18` and allows no meaning, and the slot `rows`, which holds `C-8` and `C-17` and allows `R-5`. It takes `R-5` |
| `C-10` | Line of the list (목록의 단추) | no slot. It takes `R-5` |
| `C-11` | Small button (작은 단추) | no slot. It takes `R-5` |
| `C-12` | Row of a folder (폴더의 줄) | no slot. It takes `R-5` |
| `C-13` | Main button (으뜸 단추) | no slot. It takes `R-5` |
| `C-14` | First start (처음 화면) | the slot `folders`, which holds `C-12` and allows `R-5`, the slot `other`, which holds `C-12` and allows `R-5`, and the slot `foot`, which holds `C-13` and allows `R-5`. It takes `R-5` |
| `C-15` | Switch (스위치) | no slot. It takes `R-5` |
| `C-16` | Steps of a size (크기 조절) | no slot. It takes `R-5` |
| `C-17` | Row that opens something (여는 줄) | no slot. It takes `R-5` |
| `C-18` | Sample of the terminal (터미널 견본) | no slot. It takes no meaning |
| `C-19` | Row of a command (명령의 줄) | no slot. It takes `R-5` |
| `C-20` | Command palette (명령 찾기) | the slot `rows`, which holds `C-19` and allows `R-5`. It takes `R-5` and `R-15` |
| `J-1` | Slot and meaning (자리와 입력의 뜻) | joins `P-1`, `C-1`, `C-4`, `C-5`, `C-8`, `C-9`, `C-14` and `C-20` |

The face on behavior of `P-1` says that the keys and the clicks in the regions of its slots `terminal` and `drawer` go to the program of that terminal, as the spec `window` says, because what is drawn there is no component, and that the app lays `C-6` over a terminal, `C-9` in the place of the terminals, `C-14` over the whole window and `C-20` over the upper half of it. The face on use of `C-5` says that the default window does not place it. The face on states of `C-1` names the row whose name is being edited and the row that is dragged and says that no example shows them. The face on content of `C-1` says that the row shows the name and the place text and no words of the state, and its face on accessibility that the row is read with the name of the tab, its place text and the name of its state, in that order. The face on what the user of the part must keep of `C-2` says that the thing that holds the mark has the words of the state in its own name, because the mark shows none and the four kinds of waiting share one sign. The face on what the user of the part must keep of `C-3` and of `C-7` says that its words have to fit its width, that of `C-13` that a screen holds one at most, and that of `C-15` that a switch stands for a setting with two values that are read as on and off. The text of `J-1` says that a component goes into a slot only when the slot allows each meaning that the component takes.

#### Scenario: The entries as committed

- **WHEN** the six lists are read
- **THEN** they hold the 34 entries of the table and no other, each ready, with its two names and what the table says it is made of

#### Scenario: What the faces and the joining rule say

- **WHEN** the face on behavior of `P-1`, the face on use of `C-5`, the face on states of `C-1`, the face on what the user must keep of `C-3` and that of `C-7`, and the text of `J-1` are read
- **THEN** the first says of the terminal and of the drawer that the keys and the clicks in its region go to its program, and points to no component for either; the second says that the default window does not place the tab bar; the third names the row whose name is being edited and the row that is dragged and says that no example shows them; the fourth says that the words of a button have to fit its width, and the fifth the same of a choice; and the last says that a component goes into a slot only when the slot allows each meaning that it takes

#### Scenario: What the frame says of what the app lays over it

- **WHEN** the face on behavior of `P-1` is read
- **THEN** it points to `C-6` and says that the app lays it over a terminal, to `C-9` and says that the app lays it in the place of the terminals, to `C-14` and says that the app lays it over the whole window, and to `C-20` and says that the app lays it over the upper half of the window

#### Scenario: What the main button says

- **WHEN** the face on what the user must keep of `C-13` is read
- **THEN** it says that a screen holds one at most

#### Scenario: What the switch says

- **WHEN** the face on what the user must keep of `C-15` is read
- **THEN** it says that a switch stands for a setting with two values that are read as on and off, and points to `C-7` for a setting with other values

#### Scenario: What the faces of the row and of the mark say

- **WHEN** the faces on content and on accessibility of `C-1` and the face on what the user must keep of `C-2` are read
- **THEN** the first says that the row shows the name and the place text and no words of the state; the second says that the row is read with the name, the place text and the words of the state, in that order; and the third says that the thing that holds the mark has the words of the state in its own name
