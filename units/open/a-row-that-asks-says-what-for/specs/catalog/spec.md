## MODIFIED Requirements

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

The face on behavior of `P-1` says that the keys and the clicks in the regions of its slots `terminal` and `drawer` go to the program of that terminal, as the spec `window` says, because what is drawn there is no component, and that the app lays `C-6` over a terminal, `C-9` in the place of the terminals, `C-14` over the whole window and `C-20` over the upper half of it. The face on use of `C-5` says that the default window does not place it. The face on states of `C-1` names the row whose name is being edited and the row that is dragged and says that no example shows them. The face on content of `C-1` says that the row shows the name and the place text, before the place text the words of a state that asks for the person, and no words of another state, and its face on accessibility that the row is read with the name of the tab, its place text and the name of its state, in that order. The face on what the user of the part must keep of `C-2` says that the thing that holds the mark has the words of the state in its own name, because the mark shows none and the four kinds of waiting share one sign. The face on what the user of the part must keep of `C-3` and of `C-7` says that its words have to fit its width, that of `C-13` that a screen holds one at most, and that of `C-15` that a switch stands for a setting with two values that are read as on and off. The text of `J-1` says that a component goes into a slot only when the slot allows each meaning that the component takes.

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
- **THEN** the first says that the row shows the name and the place text, before the place text the words of a state that asks for the person, and no words of another state; the second says that the row is read with the name, the place text and the words of the state, in that order; and the third says that the thing that holds the mark has the words of the state in its own name
