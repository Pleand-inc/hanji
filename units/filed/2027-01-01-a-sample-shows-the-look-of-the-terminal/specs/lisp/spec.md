## ADDED Requirements

### Requirement: The settings hold at most one sample

The tree of the part `:settings`, and that of an example, holds `(terminal-sample)` at most once. A second one is an error of the kind `value` that says how many there are. A tree without one is no error, and the app draws no sample then.

#### Scenario: Two samples

- **WHEN** the part `:settings` returns a column with `(terminal-sample)` twice, or the function of an example does
- **THEN** its building ends with an error of the kind `value` that says that `(terminal-sample)` stands 2 times

#### Scenario: Settings without a sample

- **WHEN** a file of the person sets the part `:settings` to a function that returns a text alone, and the settings are opened
- **THEN** the settings show the text, no sample is drawn, and no notice is shown
- **AND** an example that holds no sample is built without an error

## MODIFIED Requirements

### Requirement: Each kind of evaluation may call its own functions only

A call in another kind of evaluation is an error of the kind `not-allowed-here` that names the kind in which the call is allowed. The functions on values and `log-message` are allowed in all three. The function of an example is called as a part is built that is not `:window`: what building such a part allows is allowed in it, and nothing else, so the four places `tab-bar`, `agent-list`, `agent-terminal` and `drawer` are not. `terminal-sample`, which the part `:settings` alone may hold, is allowed in it.

| Functions | Loading | Building a part | Running a command |
| --- | --- | --- | --- |
| `load`, `define-command`, `define-part`, `define-value`, `define-example`, `define-window-example`, `bind-key`, `unbind-key`, `set-options!` | yes | no | no |
| `row`, `column`, `scroll`, `text`, `turning-sign`, `percent`, `at-most`, `tab-bar`, `agent-list`, `agent-terminal`, `drawer`, `terminal-sample` | no | yes | no |
| `claude-command`, `claude-resume-command` | yes | no | yes |
| `value`, `key-of` | no | yes | yes |
| `view`, `set-value!`, the operations on tabs and on the app | no | no | yes |

A definition at the top of a file may hold a function whose body calls what a later evaluation allows.

#### Scenario: A file opens a tab while it loads

- **WHEN** a form at the top of a file calls `(open-tab)`
- **THEN** loading ends with an error of the kind `not-allowed-here`, and no tab opens

#### Scenario: A part changes something

- **WHEN** a part calls `(set-value! 'wide #t)` or `(close-tab 1)`
- **THEN** its building ends with an error of the kind `not-allowed-here`, and nothing changes

#### Scenario: A command binds a key

- **WHEN** a command calls `bind-key`
- **THEN** the command ends with an error of the kind `not-allowed-here`, and the keys are as they were

#### Scenario: Each function of the table where it is not allowed

- **WHEN** each function of the table is called in each kind of evaluation that has a no for it
- **THEN** the evaluation ends with an error of the kind `not-allowed-here` that names the kinds that have a yes

#### Scenario: Each function where it is allowed

- **WHEN** each function of the table is called in each kind of evaluation that has a yes for it, and a function on values in all three
- **THEN** no call is an error of the kind `not-allowed-here`

#### Scenario: A function for a later evaluation

- **WHEN** a file defines a function whose body calls `(open-tab)`, and a command calls that function
- **THEN** loading accepts the file, and the command opens a tab

#### Scenario: The log is written from each kind of evaluation

- **WHEN** a form at the top of a file, a part and a command each call `log-message`
- **THEN** no call is an error, and the log holds the three texts

#### Scenario: The function of an example calls what a part may not

- **WHEN** the function of an example calls each function of the table that has a no for building a part, one in each run of `hanji check`
- **THEN** the check ends with an error of the kind `not-allowed-here` each time, for `load` when the file is loaded and for each other when the example is built

#### Scenario: The function of an example calls what a part may

- **WHEN** the function of an example calls each function of the table that has a yes for building a part but the four places, a function on values and `log-message`
- **THEN** no call is an error of the kind `not-allowed-here`

### Requirement: A node is made by a function of its kind

These functions make a node. No other value is a node, so a tree holds no kind that the app does not know.

| Function | Node |
| --- | --- |
| `(row property ... child ...)`, `(column property ... child ...)` | its children beside or below each other |
| `(scroll property ... child ...)` | a column that scrolls when its children are higher than it |
| `(text property ... string)` | one line of text, in which a line end is drawn as a space |
| `(turning-sign property ...)` | a sign that turns, at the pace that the spec `window` gives |
| `(tab-bar property ...)`, `(agent-list property ...)` | the place of the part of that name, in the part `:window` only |
| `(agent-terminal property ...)`, `(drawer property ...)` | the place of the terminals of the shown tab, in the part `:window` only |
| `(terminal-sample property ...)` | the place of a sample of a terminal, which the app draws as the spec `settings` says, in the part `:settings` and in the function of an example only |

The properties come first, each a name and a value:

| Properties | Value | Nodes |
| --- | --- | --- |
| `:width`, `:height` | points from 0 to 10,000, or `(percent n)` with `n` from 0 to 100, of the space inside the padding of the node around it, or `(at-most n)`, that whole space and `n` points at most, with `n` from 0 to 10,000 | all |
| `:grow` | a number from 0 to 100, the share of the space that is left over | all |
| `:background` | a colour | all |
| `:border`, `:border-top`, `:border-bottom`, `:border-left`, `:border-right` | a colour, a line of one point that takes no room | all |
| `:padding` | points from 0 to 1,000 | `row`, `column`, `scroll`, and `terminal-sample`, whose letters it keeps from the edge |
| `:gap` | points from 0 to 1,000 | `row`, `column`, `scroll` |
| `:align` | `:start`, `:center`, `:end` or `:stretch`, across the direction of the children | `row`, `column`, `scroll` |
| `:radius` | points from 0 to 1,000 | `row`, `column`, `terminal-sample` |
| `:on-click`, `:on-double-click`, `:on-secondary-click` | a command with its arguments | `row`, `column`, `text` |
| `:moves-tab` | the `:id` of the tab that is moved when the node is dragged, as the spec `window` says | `row`, `column`, `text` |
| `:hover-background`, `:pressed-background` | a colour, the background under the pointer and the one while the node is pressed, as the spec `window` says | `row`, `column`, `text` |
| `:label` | the text that VoiceOver reads | `row`, `column`, `text`, `turning-sign` |
| `:color` | a colour | `text`, `turning-sign` |
| `:size` | points from 6 to 72 | `text`, `turning-sign` |
| `:weight` | `:regular` or `:bold` | `text` |
| `:font` | `:interface`, the font of macOS, or `:terminal` | `text` |
| `:text-align` | `:start`, `:center` or `:end`, whether the words begin at the left edge of the text, stand in the middle of its width or end at its right edge, as the spec `window` says | `text` |
| `:name-of` | the `:id` of the tab whose name the text shows | `text` |
| `:find-field` | `#t` for the text in whose place the field of the find bar stands, or `#f` | `text` |

A `(percent n)` in a node that has the size of its children in that direction counts as no size, as the spec `window` says, and an `(at-most n)` there as `n` points. A `(terminal-sample)` without a size in the direction of the node around it takes a share of the space that is left over, with a `:grow` of 1, and without `:background` what lies under it is seen where the background of the terminal lets through. A text without `:color` has the `:foreground` of the present appearance, without `:size` 13 points, without `:weight` and `:font` the regular font of macOS, and without `:text-align` its words at the left edge.

#### Scenario: A row of an agent

- **WHEN** a part returns `(row :gap 8 (text :weight :bold "claude"))`
- **THEN** the region shows the word `claude` in bold letters

#### Scenario: The places in the window

- **WHEN** the part `:window` returns `(column (tab-bar :height 30) (row :grow 1 (agent-list :width 200) (column :grow 1 (agent-terminal :grow 1) (drawer :height (percent 40)))))` and the drawer is open
- **THEN** the tab bar lies over the whole width at the top, the agent list below it at the left, 200 points wide, and beside the list the agent terminal of the shown tab with its drawer below it

#### Scenario: Sizes and shares

- **WHEN** a row of 1,000 points holds a node with `:width 200`, one with `:width (percent 30)`, one with `:grow 1` and one with `:grow 3`
- **THEN** they are 200, 300, 125 and 375 points wide

#### Scenario: A column that is higher than its place

- **WHEN** a `scroll` of 100 points of height holds ten texts of 20 points, and the user turns the wheel down over it
- **THEN** the first five texts are shown, and after the wheel later ones

#### Scenario: A text with a line end

- **WHEN** a part returns `(text "a\nb")`
- **THEN** one line is drawn that reads `a b`

#### Scenario: A sign that turns

- **WHEN** a part returns `(turning-sign :size 12 :color "#ff0000")`
- **THEN** a red sign of 12 points turns at the pace that the spec `window` gives

#### Scenario: The background, the edges and the corners of a row

- **WHEN** a part returns three rows with a `:background`, of which the first has `:border`, the second a `:border-top`, `:border-bottom`, `:border-left` and `:border-right` of four colours, and the third `:radius 6`
- **THEN** each is drawn on its background, the first with a line of one point in one colour on all sides, the second with one of its colour on each side, and the third with corners rounded by 6 points

#### Scenario: The background and the edges of the other nodes

- **WHEN** the part `:window` gives a `:background` and a `:border` to a `column` with `:radius 6`, a `scroll`, a `text`, a `turning-sign`, `(tab-bar)`, `(agent-list)`, `(agent-terminal)` and `(drawer)`
- **THEN** each is drawn on its background with a line of one point on all sides, and the column has corners rounded by 6 points

#### Scenario: The children of a column and of a scroll

- **WHEN** a `column` and a `scroll`, each 100 points wide with `:gap 8` and `:align :end`, hold two nodes of 50 by 20 points
- **THEN** in each the second node begins 8 points below the first, and both nodes end at the right edge

#### Scenario: The room around and between the children

- **WHEN** a row has `:padding 10` and `:gap 8` and holds two nodes of 50 points
- **THEN** the first begins 10 points from the left edge of the row, and the second 8 points after the first

#### Scenario: The room around the children of a column and of a scroll

- **WHEN** a `column` and a `scroll`, each 100 points wide with `:padding 10`, hold a row of 20 points of height without a `:width`
- **THEN** in each the row begins 10 points from the left and from the upper edge, and is 80 points wide

#### Scenario: A percentage inside a padding

- **WHEN** a row of 1,000 points has `:padding 100` and holds a node with `:width (percent 50)`
- **THEN** the node is 400 points wide

#### Scenario: A percentage in a row without a width

- **WHEN** a row of 1,000 points holds a row without a `:width` and a `:grow`, whose one child has `:width (percent 50)` and holds a node of 100 points
- **THEN** the child and the row around it are 100 points wide

#### Scenario: A greatest width

- **WHEN** a column with `:padding 10` and `:align :center` holds a row with `:width (at-most 440)`, in a place 960 points wide and in one 300 points wide
- **THEN** the row is 440 points wide with its left edge at 260 in the first, and 280 points wide with its left edge at 10 in the second

#### Scenario: A greatest height, and one in a node that has the size of its children

- **WHEN** a row of 100 points of height holds a column with `:height (at-most 40)` and one with `:height (at-most 400)`, and a row without a `:width` and a `:grow` in a row holds a column with `:width (at-most 50)`
- **THEN** the first two are 40 and 100 points high, and the last is 50 points wide

#### Scenario: A line takes no room

- **WHEN** two rows of 100 points, one with `:border "#ff0000"` and one with `:border-left "#ff0000"`, each hold a node with `:grow 1`
- **THEN** each node begins at the left edge of its row and is 100 points wide

#### Scenario: Children across the direction

- **WHEN** four rows of 40 points of height, with `:align` `:start`, `:center`, `:end` and `:stretch`, each hold a node that would be 20 points high
- **THEN** the node lies at the top, in the middle and at the bottom, and in the fourth row it is 40 points high

#### Scenario: The look of a text

- **WHEN** a part returns `(text :size 20 :color "#ff0000" :font :terminal "a")` and `(text :weight :regular :font :interface "a")`
- **THEN** the first is drawn red at 20 points in the font of the terminals, and the second in the regular font of macOS

#### Scenario: Where the words of a text stand in its width

- **WHEN** a part returns a column 100 points wide with `(text :text-align :center "가")`, `(text :text-align :end "가")`, `(text :text-align :start "가")` and `(text "가")`
- **THEN** each text is 100 points wide, the words of the first stand in the middle of that width, those of the second end at its right edge, and those of the other two begin at its left edge

#### Scenario: A text without properties in the dark appearance

- **WHEN** a part returns `(text "a")`, the `:foreground` is `"#010101"` in `:light-colors` and `"#eeeeee"` in `:dark-colors`, and macOS is dark
- **THEN** the text is drawn in `#eeeeee` at 13 points in the regular font of macOS

#### Scenario: A node that is used

- **WHEN** a row has `:label "검색"`, `:hover-background "#222222"`, `:on-click '(new-tab)` and `:on-double-click '(rename-tab 3)`, and a text in it has `:name-of 3`
- **THEN** VoiceOver reads `검색`, the row has that background while the pointer is over it, a click runs `new-tab` and a second click at once `rename-tab` with 3, and the name of the tab 3 is edited in the place of the text

#### Scenario: The other nodes that are used

- **WHEN** a `column` and a `text` each have `:label "검색"`, `:hover-background "#222222"`, `:on-click '(new-tab)` and `:on-double-click '(rename-tab 3)`, and a `turning-sign` has `:label "작업 중"`
- **THEN** VoiceOver reads `검색` for each of the first two and `작업 중` for the sign, and each of the two has that background while the pointer is over it, runs `new-tab` at a click and `rename-tab` with 3 at a second click at once

#### Scenario: A background while a node is pressed

- **WHEN** a `row`, a `column` and a `text` each have `:hover-background "#222222"`, `:pressed-background "#333333"` and `:on-click '(new-tab)`, and the user presses each and holds the button
- **THEN** each has the background `#222222` under the pointer and `#333333` while it is pressed

#### Scenario: A secondary click and a drag on each node that takes them

- **WHEN** a `row`, a `column` and a `text` each have `:on-secondary-click '(new-tab)` and `:moves-tab 3`
- **THEN** a secondary click on each runs `new-tab`, and a drag of each to another place moves the tab 3

#### Scenario: The text in whose place the field stands

- **WHEN** the part `:find-bar` returns `(row (text :find-field #t "error") (text :find-field #f "2/3"))`, and the find bar is open
- **THEN** the field stands in the place of the first text, and the second shows `2/3`

#### Scenario: A property after a child

- **WHEN** a part calls `(row (text "a") :gap 8)`, `(column (text "a") :gap 8)` or `(scroll (text "a") :gap 8)`
- **THEN** its building ends with an error of the kind `arguments` that says that properties stand before the children

#### Scenario: A property without a value

- **WHEN** a part calls `(row :gap)`
- **THEN** its building ends with an error of the kind `arguments` that says that `:gap` has no value

#### Scenario: A property after the string

- **WHEN** a part returns `(row :gap 8 (text "claude" :weight :bold))`
- **THEN** its building ends with an error of the kind `arguments` that says that properties stand before the string

#### Scenario: A property that the node does not have

- **WHEN** a part calls `(row :colour "#ffffff")`
- **THEN** the error stands at that call, names `:colour`, and lists the properties of `row`

#### Scenario: A value out of the range of a property

- **WHEN** a part calls `(text :size 200 "claude")`
- **THEN** its building ends with an error of the kind `value` at that call that gives the range from 6 to 72

#### Scenario: A property of another kind of node

- **WHEN** a part calls `(scroll :radius 4)`, `(scroll :on-click '(new-tab))`, `(scroll :moves-tab 3)`, `(scroll :hover-background "#ffffff")`, `(scroll :pressed-background "#ffffff")`, `(turning-sign :hover-background "#ffffff")`, `(turning-sign :pressed-background "#ffffff")`, `(row :find-field #t)`, `(row :color "#ffffff")`, `(row :text-align :center)` or `(turning-sign :weight :bold)`
- **THEN** the error stands at that call, names the property, and lists the properties of that kind of node

#### Scenario: A value that each of the other properties refuses

- **WHEN** a part gives a node `:width -1`, `:height 10001`, `:width (percent 101)`, `:width (at-most 10001)`, `:width (at-most -1)`, `:grow 101`, `:padding 1001`, `:gap -1`, `:radius 1001`, `:align :left`, `:weight :heavy`, `:font :serif`, `:text-align :middle`, `:moves-tab "결제"` or `:find-field 1`
- **THEN** its building ends with an error of the kind `value` at that call that gives what the property takes

#### Scenario: A value that is no colour

- **WHEN** a part gives a node `"#33669"` as its `:background`, `:hover-background`, `:pressed-background`, `:border`, `:border-top`, `:border-bottom`, `:border-left`, `:border-right` or `:color`
- **THEN** its building ends with an error at that value that gives the two forms of a colour

#### Scenario: A value that is no command, no text and no tab

- **WHEN** a part gives a node 3 as its `:on-click`, `:on-double-click`, `:on-secondary-click` or `:label`, or `"결제"` as its `:name-of`
- **THEN** its building ends with an error at that call that gives what the property takes

#### Scenario: A value that looks like a node

- **WHEN** a part returns `(table :kind :row)` or `'(row "claude")`
- **THEN** its building ends with an error of the kind `type` that says that a node was expected

#### Scenario: A kind of node that does not exist

- **WHEN** a part calls `(button "new")`
- **THEN** loading ends with an error of the kind `unknown-name` at `button`

#### Scenario: A terminal in the tab bar

- **WHEN** the part `:tab-bar` calls `(agent-terminal)`, `(drawer)`, `(tab-bar)` or `(agent-list)`
- **THEN** its building ends with an error of the kind `not-allowed-here`

#### Scenario: The look of a sample

- **WHEN** the part `:settings` returns a column with `(terminal-sample :width 300 :height 80 :radius 6 :padding 12)`
- **THEN** the app draws a sample of 300 by 80 points with corners of 6 there, whose letters stand 12 points from its edge, and no colour stands behind it

#### Scenario: A sample without a height

- **WHEN** the part `:settings` returns a column that has 750 points for its children, and holds a row of 50 points and `(terminal-sample)`
- **THEN** the sample is 700 points high

#### Scenario: A sample in another part than the settings

- **WHEN** the part `:window`, `:tab-bar`, `:agent-list`, `:find-bar` or `:first-start` calls `(terminal-sample)`
- **THEN** its building ends with an error of the kind `not-allowed-here` that names the part `:settings`

#### Scenario: A property that a sample does not take

- **WHEN** the part `:settings` calls `(terminal-sample :on-click '(new-tab))` or `(terminal-sample (text "a"))`
- **THEN** its building ends with an error at that call, as for another place

### Requirement: A document shows what the app would draw

The document shows the tree of the example with the layout that the app gives a tree, one point as one CSS pixel. Each node stands at the place and with the size that the layout gives it, with its background, its borders and its radius. A text has its string, its size, its weight and its colour, in the font of macOS for `:interface` and in the families of the option `:font-families` for `:terminal`, and its words stand in its width where the app draws them. What the app cuts at the edge of a node is cut there, and a text that the app closes with an ellipsis closes with one. A `scroll` shows its children from the first: the document does not move a list to the row of the shown tab, as the app does, and it holds no child that lies wholly past the edge of the `scroll`, so nothing in it scrolls. A node with a `:hover-background` shows it while the pointer of the reader is over it, and one with a `:pressed-background` shows that where the app would: while the reader holds a press that began on it, the pointer is over it, and it is the innermost node there with an `:on-click`. A node with a `:label` carries the label as its accessible name. A turning sign stands still. The body of the document has the width and the height of the example, no margin, and the `:background` of the terminal colours of the appearance, which is what the window shows behind a node without a background.

In an example of the window, the regions of the agent terminal and of the drawer are filled with that `:background` too, whatever `:background` the place has, and hold no text. They have the size that the layout gives them: the document does not round them to whole cells of the terminal font, as the app does. The region of a sample of a terminal is filled with that `:background` in the same way, with the corners of its `:radius`, and holds no text.

#### Scenario: A row at its place

- **WHEN** an example of 240 by 60 points returns a column with `:padding 8` that holds a row of `:height 30` with `:background "#dcdce2"` and `:radius 6`
- **THEN** the document holds a box of 224 by 30 CSS pixels, 8 from the left and 8 from the top, with that background and corners of 6

#### Scenario: A text with its look

- **WHEN** the row holds `(text :size 13 :weight :bold :color "#1d1d1f" "결제")`
- **THEN** the document shows `결제` at 13 CSS pixels, bold, in that colour, in the font of macOS

#### Scenario: A text in the font of the terminal

- **WHEN** a text has `:font :terminal`, and the option `:font-families` is `'("Menlo" "Apple SD Gothic Neo")`
- **THEN** the text of the document names the families Menlo and Apple SD Gothic Neo in this order

#### Scenario: A text that does not fit

- **WHEN** a text of 2,000 letters stands in a row of 240 points
- **THEN** the document cuts the text at the edge of its node and closes it with an ellipsis

#### Scenario: A text that is not centred in a document

- **WHEN** the document of an example with the text `닫기` of 12 points in a place 48 points wide, once without `:text-align` and once with `:start`, is opened in a browser
- **THEN** the words begin at the left edge of the place each time

#### Scenario: A centred text in a document

- **WHEN** the document of an example with the centred text `닫기` of 12 points in a place 48 points wide is opened in a browser
- **THEN** the middle of the words is at most 1 CSS pixel from the middle of the place

#### Scenario: A centred text that does not fit in a document

- **WHEN** the document of an example with the centred text `다시 시작하기` of 12 points in a place 48 points wide is opened in a browser
- **THEN** the words begin at the left edge of the place and close with an ellipsis

#### Scenario: A border of one side

- **WHEN** a node has, one in each example, `:border-top`, `:border-bottom`, `:border-left` or `:border-right` with `"#cfcfd6"`
- **THEN** the document shows a line of one CSS pixel in that colour at that edge of the node and at no other, inside its rectangle

#### Scenario: A border around a node with round corners

- **WHEN** a row of 224 by 30 points has `:border "#cfcfd6"` and `:radius 6`
- **THEN** the document shows a line of one CSS pixel in that colour around the row, inside its rectangle, with corners of 6, and the box of the row is 224 by 30

#### Scenario: The size of the document

- **WHEN** the document of an example of 240 by 60 points is opened in a browser
- **THEN** its body is 240 by 60 CSS pixels with no margin, and nothing of the example stands outside it

#### Scenario: A node without a background in the dark appearance

- **WHEN** an example returns a text in a light colour and no node with a background, the option `:dark-colors` gives the `:background` `#1c1c1e`, and `hanji draw --appearance dark` writes it
- **THEN** the text stands on `#1c1c1e`

#### Scenario: A node without a background in the light appearance

- **WHEN** an example returns a text and no node with a background, the option `:light-colors` gives the `:background` `#fafafa`, and `hanji draw --appearance light` writes it
- **THEN** the text stands on `#fafafa`

#### Scenario: A child that is larger than its node

- **WHEN** an example of 240 by 60 points returns a column that holds a row of `:width 100` and `:height 30`, which holds a row of `:width 300` with a background
- **THEN** the inner row is 300 CSS pixels wide, and the document cuts it at the edge of the outer one, 100 CSS pixels from the left

#### Scenario: The pointer over a row

- **WHEN** a row has `:background "#f3f3f5"` and `:hover-background "#e8e8ec"`, and a reader moves the pointer over it in a browser
- **THEN** the row shows `#e8e8ec` while the pointer is over it and `#f3f3f5` otherwise

#### Scenario: A press on a row

- **WHEN** a row has `:hover-background "#dedee4"`, `:pressed-background "#cfcfd8"` and `:on-click '(new-tab)`, and a reader presses it in a browser, holds the button and releases it
- **THEN** the row shows `#cfcfd8` while the button is held, and `#dedee4` before and after

#### Scenario: A press that leaves its row

- **WHEN** a reader presses the row of the scenario before, and moves off it with the button held
- **THEN** the row has the background that it has without the pointer

#### Scenario: A press on a node in a row

- **WHEN** a row with a `:pressed-background` and an `:on-click` holds a text with both, and a reader presses the text
- **THEN** the text shows its colour for a press, and the row its colour for the pointer

#### Scenario: A press on a node without a command

- **WHEN** a row has a `:hover-background` and a `:pressed-background` and no `:on-click`, and a reader presses it
- **THEN** the row shows its colour for the pointer

#### Scenario: A label

- **WHEN** a row has `:label "결제, 허락 필요"`
- **THEN** the element of the row has that accessible name

#### Scenario: A turning sign

- **WHEN** an example holds a turning sign
- **THEN** the document shows the sign in its colour and size, and nothing of the document moves

#### Scenario: The terminals of a window

- **WHEN** an example of the window with an open drawer is drawn in each appearance, and the options give the `:background` `#ffffff` for the light and `#1c1c1e` for the dark one
- **THEN** the regions of the agent terminal and of the drawer are filled with the background of that appearance, neither holds text, and at 1,200 by 800 points the agent terminal is 1,000 by 462 and the drawer 1,000 by 308 CSS pixels

#### Scenario: A terminal with a background of its own

- **WHEN** an example of the window with an open drawer is drawn whose `(agent-terminal)` and `(drawer)` each have the `:background` `#dcdce2`, and the options give the `:background` `#ffffff`
- **THEN** both regions are filled with `#ffffff`

#### Scenario: A terminal region that no whole cells fill

- **WHEN** an example of the window of 1,201 by 801 points, without a drawer, is drawn with the default configuration
- **THEN** the region of the agent terminal is 961 CSS pixels wide and 801 high, 240 from the left

#### Scenario: A list that is longer than its region

- **WHEN** an example of the window holds 64 tabs, `:selected 64` and a window of 320 points height
- **THEN** the document shows the rows from the first on as far as they fit and cuts the list at the edge of its region, and neither a later row nor the row of the shown tab is in it

#### Scenario: A sample of a terminal in a document

- **WHEN** an example returns `(terminal-sample :height 104 :radius 12 :background "#dcdce2")`, and the options give the `:background` `#ffffff` in the light appearance and `#1a1a1e` in the dark one
- **THEN** the document of each appearance shows a region 104 CSS pixels high with the `:background` of that appearance and corners of 12, and no text in it
