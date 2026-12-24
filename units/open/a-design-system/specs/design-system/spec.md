## Purpose

The window of hanji is drawn by the default configuration. This spec says how that configuration holds its look, so that a person or an agent changes a value in one place, builds a new region from parts that exist, and sees each part in each of its states without running the app.

The words of this spec:

- A token is a value of the look with a name: a colour, a size of text, a width, a height, a padding, a gap or a radius.
- A component is a function of the default configuration that takes values and returns a node, and that the parts and the other components call.
- An example is what the spec `lisp` declares with `define-example` and `define-window-example`.
- The catalogue is the file `docs/catalog.md` of the repository.

The forms, the command `hanji draw` and the document that it writes are in the spec `lisp`. What a row of the agent list says of a tab, and what a click on it does, is in the spec `tabs`.

## ADDED Requirements

### Requirement: A value of the look is written once, under a name

The file `tokens.scm` of the default configuration holds every token. A token whose value follows from others, such as the width of a row from the width of the list and its padding, is computed there. In every other file of the default configuration the value of `:size`, `:width`, `:height`, `:padding`, `:gap` and `:radius`, each colour, and each `(percent n)` is a token that is read by its name as it is: no other file writes such a value, defines one, or computes one. A value of `:grow` is no token, and neither is a value in the view of a window example, which is no look. A colour has one name with a value for each appearance. `tokens.scm` holds no token that no file reads.

#### Scenario: The files are read for written values

- **WHEN** each file of the default configuration but `tokens.scm` is read
- **THEN** none holds a colour or a `(percent n)`, and the value of each of the six properties in it is a read of a token by its name, not a number, not a name that the file defines, and not a call that computes
- **AND** a number as the value of `:grow`, and one in the view of a window example, is not counted

#### Scenario: A token that follows from others

- **WHEN** the token of the width of a row is read, and the width of the list is 240 and its padding 8
- **THEN** it is 224, and it is 220 when the padding is set to 10 in `tokens.scm`

#### Scenario: A token that nothing reads

- **WHEN** the names of `tokens.scm` are compared with the names that the other files read
- **THEN** each name of `tokens.scm` is read by a file

#### Scenario: A colour in each appearance

- **WHEN** the names of the colours of the light and of the dark appearance are compared, and the token of the colour of the panel is read for each
- **THEN** both hold the same names, and the panel gives `#f3f3f5` and `#232326`

### Requirement: The window keeps its look when the values get names

The default window, with the same view, draws the agent list, each node of its rows and each terminal region with the colours, the sizes of text, the paddings, the gaps and the radius that it drew before the tokens were named. The agent list keeps its width of 240 points and a row its height of 30 points. The list is higher by the 32 points of the tab bar that the window no longer places. The default part `:tab-bar` returns the tree that it returned before.

#### Scenario: The list and its rows before and after

- **WHEN** the default window is built with three tabs, of which the second waits for a permission and is the shown one and has its drawer open, in each appearance
- **THEN** the list has its background, its right edge, its padding and the gap between its rows, each row has its place across the list, its size, its background, its mark, its texts and their colours and sizes, and the drawer has its share of the height and its top edge, each as the default configuration of the commit before this unit gives it for the same view

#### Scenario: The list takes the height of the window

- **WHEN** the default window is built for a window of 1,200 by 800 points
- **THEN** the agent list is 240 points wide and 800 high, and the terminals take the other 960 points of the width over the whole height

#### Scenario: The default tab bar before and after

- **WHEN** the default part `:tab-bar` is built with three tabs, of which the second is shown, in each appearance
- **THEN** its tree is the one that the default configuration of the commit before this unit gives for the same view

### Requirement: The default configuration has three components

| Component | It takes | It shows |
| --- | --- | --- |
| The row of the list | a tab, whether the window shows it, and the look | the mark of the state, the name, and the words of the state where the state has words, with the click and the double click of a row, all as the spec `tabs` says |
| The mark of a state | a state, the name that is read for it, and its colour | one sign of its own shape for each of waiting for the person, error, done and idle, a turning sign while the agent works, and an empty place of the same width otherwise |
| The button | its words, the command that it runs, and the look | the words, and the background of a node under the pointer while the pointer is over it. A click runs the command |

Each is written in one place, in the file of the components, and that file and the file of the default tab bar are the only ones of the default configuration that call `text` or `turning-sign`. The part `:agent-list` builds each of its rows with the row of the list and its button with the button, and the default part `:tab-bar` builds `새 탭` with the button. The row of the list builds its mark with the mark of a state. The buttons of the tabs in the default tab bar are written in that part and are no component, because the default window does not show them.

#### Scenario: A row of a tab that waits

- **WHEN** the row of the list is built for the tab `결제`, which waits for a permission and is not shown
- **THEN** the row holds the sign `◆`, the name `결제` and the words `허락 필요`

#### Scenario: The four signs differ

- **WHEN** the mark of a state is built for waiting for the person, for error, for done and for idle
- **THEN** the four signs are `◆`, `✕`, `✓` and `○`

#### Scenario: A button with other words

- **WHEN** the button is built with the words `닫기` and the command `close-tab`, shown in a window, and clicked
- **THEN** it shows `닫기`, and the click runs `close-tab`

#### Scenario: A row in the list is the row of the example

- **WHEN** the default agent list is built with a tab that waits for a permission and is not shown, and the example of the row in that state is built, in the same appearance
- **THEN** the nodes of the row in the list and those of the example have the same sizes, backgrounds, texts, colours and labels, and differ in their place alone

#### Scenario: The button of the list and of the tab bar

- **WHEN** the default agent list and the default tab bar are built in the same appearance
- **THEN** the node `새 탭` of each has the size, the padding, the radius, the size of text and the colours of the example of the button

#### Scenario: The mark in a row is the mark of the example

- **WHEN** the row of a tab whose agent works is built, and the example of the mark `작업 중` is built, in the same appearance
- **THEN** the mark of the row and that of the example are a turning sign of the same size and colour

#### Scenario: The mark keeps its place without a sign

- **WHEN** the row of a tab without a status and the row of a tab that waits are built
- **THEN** the name starts at the same distance from the left edge in both

#### Scenario: The files are read for texts

- **WHEN** each file of the default configuration is read for calls of `text` and of `turning-sign`
- **THEN** the file of the components and the file of the default tab bar hold them, and no other file does

### Requirement: Each state of a component has an example

The default configuration declares these examples, each named with the name of its component, `/`, and the state.

| Component | Examples |
| --- | --- |
| `목록의 줄` | one for each of `작업 중`, `쉬는 중`, `상태 없음`, `허락 필요`, `답변 필요`, `로그인 필요`, `확인 필요`, `오류`, `완료`, `꺼짐` and `끝남`, each of a tab that the window does not show, then `보이는 탭`, the row of the shown tab, and `긴 이름`, a row whose name does not fit |
| `상태의 표시` | one for each of `기다림`, `오류`, `완료`, `쉬는 중`, `작업 중` and `없음` |
| `단추` | `새 탭` |

An example of the row has the width of a row in the default window, which is the width of the list less its padding on both sides, and the height of a row. An example of the mark and of the button stands on the background of the panel, as the component does in the window. The row whose name is being edited has no example: the app draws that field outside the tree of the part, as the spec `window` says.

#### Scenario: The examples of the default configuration

- **WHEN** `hanji draw --list` runs without a configuration of the user
- **THEN** the list holds the 13 names of `목록의 줄`, the 6 of `상태의 표시` and `단추/새 탭`

#### Scenario: Each state of a row

- **WHEN** the document of each example of `목록의 줄` but `보이는 탭` and `긴 이름` is written in the light appearance
- **THEN** each shows the words of its state where the spec `tabs` gives the state words, the mark of its state, and the background of the panel

#### Scenario: The size of an example of the row

- **WHEN** the document of each of the 13 examples of `목록의 줄` is written, the width of the list is 240 points and its padding 8
- **THEN** each document is 224 by 30 CSS pixels

#### Scenario: Each mark

- **WHEN** the document of each example of `상태의 표시` is written
- **THEN** `기다림` shows `◆`, `오류` shows `✕`, `완료` shows `✓`, `쉬는 중` shows `○`, `작업 중` shows a turning sign, and `없음` shows no sign in a place of the same width, each on the background of the panel

#### Scenario: The button

- **WHEN** the document of `단추/새 탭` is written
- **THEN** it shows the words `새 탭` on the background of the panel, and a reader who moves the pointer over it sees the background of a node under the pointer

#### Scenario: The row of the shown tab

- **WHEN** the document of `목록의 줄/보이는 탭` is written
- **THEN** the row has the background of the shown row and its name is bold

#### Scenario: A name that does not fit

- **WHEN** the document of `목록의 줄/긴 이름` is written
- **THEN** the name ends with an ellipsis before the place of the words of the state, and the row is 30 points high

### Requirement: The window has an example for each of its states

The default configuration declares these examples of the window.

| Name | View |
| --- | --- |
| `창/탭 없음` | no tab |
| `창/탭 여럿` | five tabs: one that works, one that waits for a permission, one that is done and not seen, one that is idle, and one whose agent ended. The second is shown |
| `창/서랍 열림` | two tabs, the drawer of the shown one open |
| `창/어두운 모습` | the view of `창/탭 여럿` in the dark appearance |
| `창/좁은 창` | the view of `창/탭 여럿` in a window of 480 by 320 points |
| `창/탭 64개` | 64 tabs, the first one shown |

#### Scenario: The examples of the window

- **WHEN** `hanji draw --list` runs without a configuration of the user
- **THEN** the list holds the six names of `창`

#### Scenario: The window without a tab

- **WHEN** the document of `창/탭 없음` is written
- **THEN** the agent list holds the button `새 탭` and no row

#### Scenario: The window with several tabs

- **WHEN** the document of `창/탭 여럿` is written
- **THEN** the agent list holds five rows, of which the first has a turning sign, the second the words `허락 필요` and the background of the shown row, the third `완료`, the fourth the sign of an idle agent, and the fifth `끝남`

#### Scenario: The window with an open drawer

- **WHEN** the document of `창/서랍 열림` is written
- **THEN** the agent list holds two rows, and the region of the drawer takes 40 percent of the height below that of the agent terminal

#### Scenario: The dark window

- **WHEN** the documents of `창/탭 여럿` and of `창/어두운 모습` are written
- **THEN** each node has the same place and size in both, and the second has the dark colour of each token where the first has the light one

#### Scenario: The narrow window

- **WHEN** the document of `창/좁은 창` is written
- **THEN** it is 480 by 320 points, the agent list holds the five rows of `창/탭 여럿`, and the region of the agent terminal keeps the columns and the rows that the spec `window` gives it

#### Scenario: The window with 64 tabs

- **WHEN** the example `창/탭 64개` is built and its document is written
- **THEN** the tree of the agent list holds 64 rows, the document shows them from the first on as far as they fit above the button `새 탭`, and the first row has the background of the shown row

### Requirement: A colour of text can be read on each background that it stands on

Each token of a colour of text, which are the text, the quiet text and the colours of waiting, of error and of done, has a contrast of 4.5 to 1 or more against each token of a background of the list, which are the panel, the shown row and the node under the pointer, in the light and in the dark appearance. The contrast is the one that WCAG 2 defines.

#### Scenario: Each pair of a text and a background

- **WHEN** the contrast of each of the five colours of text against each of the three backgrounds is computed for each appearance
- **THEN** each of the 30 values is 4.5 or more

### Requirement: The catalogue lists each token, each component and each example

`docs/catalog.md` holds one entry for each token of `tokens.scm`, with its name and a sentence on what it is for, one entry for each component, written in the eight faces of a component, and one for each of the two patterns that the default window is made of, `에이전트 목록` and `창`. An entry names the examples whose names begin with its own: the entry of a component those of the component, and the entry `창` those of the window. Each example of the default configuration is named by that one entry. The entry of the row of the list says that the row whose name is being edited has no example.

#### Scenario: The catalogue against the configuration

- **WHEN** the names of the tokens and of the examples of the default configuration are compared with the catalogue
- **THEN** each token has one entry, each example is named once, by the entry whose name stands before the `/` of its own, and the catalogue names no token and no example that the configuration lacks

#### Scenario: What a token is for

- **WHEN** the entry of each token is read
- **THEN** it holds a sentence beside the name

#### Scenario: The entries of the patterns

- **WHEN** the catalogue is read for the patterns
- **THEN** it holds the entries `에이전트 목록` and `창`, and the entry `창` names the six examples of the window

#### Scenario: The faces of a component

- **WHEN** the entry of each of the three components is read
- **THEN** it holds the faces structure, use, content, states, behavior, accessibility, what the user of the part must keep, and checks, in this order

#### Scenario: The row that is being renamed

- **WHEN** the entry of the row of the list is read
- **THEN** its face on states names the row whose name is being edited and says that no example shows it
