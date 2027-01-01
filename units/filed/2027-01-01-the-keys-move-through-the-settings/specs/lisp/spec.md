## MODIFIED Requirements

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
| `:focus-border` | a colour, that of the line that the spec `moving-by-keys` draws around the node or around a node in it | `row`, `column`, `scroll` |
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

- **WHEN** a part calls `(scroll :radius 4)`, `(scroll :on-click '(new-tab))`, `(scroll :moves-tab 3)`, `(scroll :hover-background "#ffffff")`, `(scroll :pressed-background "#ffffff")`, `(turning-sign :hover-background "#ffffff")`, `(turning-sign :pressed-background "#ffffff")`, `(row :find-field #t)`, `(row :color "#ffffff")`, `(row :text-align :center)`, `(text :focus-border "#ffffff" "a")`, `(turning-sign :focus-border "#ffffff")` or `(turning-sign :weight :bold)`
- **THEN** the error stands at that call, names the property, and lists the properties of that kind of node

#### Scenario: A value that each of the other properties refuses

- **WHEN** a part gives a node `:width -1`, `:height 10001`, `:width (percent 101)`, `:width (at-most 10001)`, `:width (at-most -1)`, `:grow 101`, `:padding 1001`, `:gap -1`, `:radius 1001`, `:align :left`, `:weight :heavy`, `:font :serif`, `:text-align :middle`, `:moves-tab "결제"` or `:find-field 1`
- **THEN** its building ends with an error of the kind `value` at that call that gives what the property takes

#### Scenario: A value that is no colour

- **WHEN** a part gives a node `"#33669"` as its `:background`, `:hover-background`, `:pressed-background`, `:border`, `:border-top`, `:border-bottom`, `:border-left`, `:border-right`, `:focus-border` or `:color`
- **THEN** its building ends with an error at that value that gives the two forms of a colour

#### Scenario: A value that is no command, no text and no tab

- **WHEN** a part gives a node 3 as its `:on-click`, `:on-double-click`, `:on-secondary-click` or `:label`, or `"결제"` as its `:name-of`
- **THEN** its building ends with an error at that call that gives what the property takes

#### Scenario: A place of the app with the colour of the line

- **WHEN** the part `:window` gives `tab-bar`, `agent-list`, `agent-terminal` or `drawer`, or the part `:settings` gives `terminal-sample`, the `:focus-border` `"#ffffff"`
- **THEN** the error stands at that call and names the property

#### Scenario: The nodes around a place give the line its colour

- **WHEN** a `scroll`, in another case a `column` and in a third a `row` has the `:focus-border` `"#00ff00"`, and the keys of the spec `moving-by-keys` reach a row in it that has none
- **THEN** the line around that row is `#00ff00` in each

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
