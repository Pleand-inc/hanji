# catalog

## MODIFIED Requirements

### Requirement: The catalogue holds the window, its scenarios and its components

The lists `services`, `screens`, `scenarios`, `patterns`, `components` and `joiningRules` hold these entries and no other, each standing as ready.

| Number | Name | What it is made of |
| --- | --- | --- |
| `G-1` | hanji (한지) | the screen `V-1` |
| `V-1` | Window (창) | the pattern `P-1` |
| `S-1` | Show another tab (다른 탭 보기) | a step on `C-1` with `R-4`, in `P-1` |
| `S-2` | Open a tab (새 탭 열기) | a step on `C-3` with `R-5`, in `P-1` |
| `S-3` | Rename a tab (탭 이름 바꾸기) | a step on `C-1` with `R-6`, in `P-1` |
| `P-1` | Window frame (창) | the slot `list`, which holds `C-4` and allows `R-4`, `R-5` and `R-6`, and the slots `terminal` and `drawer`, which hold no component and allow no meaning |
| `C-1` | Row of the list (목록의 줄) | the slot `mark`, which holds `C-2` and allows no meaning. It takes `R-4` and `R-6` |
| `C-2` | Mark of a state (상태의 표시) | no slot. It takes no meaning |
| `C-3` | Button (단추) | no slot. It takes `R-5` |
| `C-4` | Agent list (에이전트 목록) | the slot `rows`, which holds `C-1` and allows `R-4` and `R-6`, and the slot `foot`, which holds `C-3` and allows `R-5`. It takes `R-4`, `R-5` and `R-6` |
| `C-5` | Tab bar (탭 줄) | the slot `end`, which holds `C-3` and allows `R-5`. It takes `R-4` and `R-5` |
| `J-1` | Slot and meaning (자리와 입력의 뜻) | joins `P-1`, `C-1`, `C-4` and `C-5` |

The face on behavior of `P-1` says that the keys and the clicks in the regions of its slots `terminal` and `drawer` go to the program of that terminal, as the spec `window` says, because what is drawn there is no component. The face on use of `C-5` says that the default window does not place it. The face on states of `C-1` names the row whose name is being edited and says that no example shows it. The face on content of `C-1` says that the row shows the name and the place text and no words of the state, and its face on accessibility that the row is read with the name of the tab, its place text and the name of its state, in that order. The face on what the user of the part must keep of `C-2` says that the thing that holds the mark has the words of the state in its own name, because the mark shows none and the four kinds of waiting share one sign. The face on what the user of the part must keep of `C-3` says that its words have to fit its width. The text of `J-1` says that a component goes into a slot only when the slot allows each meaning that the component takes.

#### Scenario: The entries as committed

- **WHEN** the six lists are read
- **THEN** they hold the twelve entries of the table and no other, each ready, with its two names and what the table says it is made of

#### Scenario: What the faces and the joining rule say

- **WHEN** the face on behavior of `P-1`, the face on use of `C-5`, the face on states of `C-1`, the face on what the user must keep of `C-3` and the text of `J-1` are read
- **THEN** the first says of the terminal and of the drawer that the keys and the clicks in its region go to its program, and points to no component for either; the second says that the default window does not place the tab bar; the third names the row whose name is being edited and says that no example shows it; the fourth says that the words of a button have to fit its width; and the last says that a component goes into a slot only when the slot allows each meaning that it takes

#### Scenario: What the faces of the row and of the mark say

- **WHEN** the faces on content and on accessibility of `C-1` and the face on what the user must keep of `C-2` are read
- **THEN** the first says that the row shows the name and the place text and no words of the state; the second says that the row is read with the name, the place text and the words of the state, in that order; and the third says that the thing that holds the mark has the words of the state in its own name

### Requirement: A pattern and a component name the tokens that change their examples

The `tokens` of a ready pattern or component are the tokens under which the check of the probe of the spec `design-tokens` finds a property of an example of the entry changed, those that reach it through a component that it holds, and that of the background on which its example stands, among them. The check of the components fails on a token that an entry names and that changes none of its examples, and on a token that changes one and that the entry does not name, and names the entry and the token.

#### Scenario: The tokens as committed

- **WHEN** the check runs on the catalogue and the default configuration
- **THEN** it passes: for the pattern and for each of the five components the tokens that it names are those that change its examples

#### Scenario: The tokens of the button and of the frame

- **WHEN** the entries of `C-3` and of `P-1` are read
- **THEN** the tokens of `C-3` are `T-size-button`, `T-size-control`, `T-spacing-control`, `T-radius-control`, `T-text-small`, `T-color-text-primary`, `T-color-background-hover` and `T-color-background-panel`, and those of `P-1` hold `T-size-list`, `T-size-drawer` and `T-color-border-edge` among those of the agent list, and not `T-spacing-bar`

#### Scenario: The token of the gap between the lines of a row

- **WHEN** the entries of the pattern and of the five components are read
- **THEN** `C-1`, `C-4` and `P-1` name `T-spacing-lines`, and `C-2`, `C-3` and `C-5` do not

#### Scenario: A token that is named and not read, and one that is read and not named

- **WHEN** the check runs on a catalogue whose `C-3` names `T-size-row` too, on one whose `C-3` leaves out `T-radius-control`, and on one whose `P-1` leaves out `T-size-list`
- **THEN** it fails and names `C-3` with `T-size-row`, `C-3` with `T-radius-control`, and `P-1` with `T-size-list`
