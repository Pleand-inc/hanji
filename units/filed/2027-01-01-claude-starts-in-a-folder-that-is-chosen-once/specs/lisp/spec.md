## RENAMED Requirements

- FROM: `### Requirement: Five parts describe the window`
- TO: `### Requirement: Six parts describe the window`
- FROM: `### Requirement: A configuration is checked with the find bar and the settings as they open`
- TO: `### Requirement: A configuration is checked with the parts over the window as they open`
- FROM: `### Requirement: `hanji check` builds the find bar and the settings with what they may get`
- TO: `### Requirement: `hanji check` builds the parts over the window with what they may get`

## MODIFIED Requirements

### Requirement: Each kind of evaluation may call its own functions only

A call in another kind of evaluation is an error of the kind `not-allowed-here` that names the kind in which the call is allowed. The functions on values and `log-message` are allowed in all three. The function of an example is called as a part is built that is not `:window`: what building such a part allows is allowed in it, and nothing else, so the four places `tab-bar`, `agent-list`, `agent-terminal` and `drawer` are not.

| Functions | Loading | Building a part | Running a command |
| --- | --- | --- | --- |
| `load`, `define-command`, `define-part`, `define-value`, `define-example`, `define-window-example`, `bind-key`, `unbind-key`, `set-options!` | yes | no | no |
| `row`, `column`, `scroll`, `text`, `turning-sign`, `percent`, `at-most`, `tab-bar`, `agent-list`, `agent-terminal`, `drawer` | no | yes | no |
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

### Requirement: The view is one table

A part gets the view as its argument, and `(view)` gives it to a command. It holds:

| Name | Value |
| --- | --- |
| `:tabs` | a list of tabs in their order |
| `:selected` | the `:id` of the tab that the window shows, or `#f` without a tab |
| `:focus` | `:agent` or `:drawer`, the terminal that takes the keys |
| `:settings` | `#t` while the settings stand in the place of the terminals |
| `:window` | a table with `:width` and `:height` in points and `:focused` |
| `:appearance` | `:light` or `:dark`, the appearance of macOS |
| `:connection` | `:attached` or `:lost`, the connection to the holder |
| `:device` | the name of the one computer whose holder the window shows, this computer or another device |
| `:font-size` | the size of the terminal font in points |
| `:first-file` | the path of the `init.scm` in the folder of the configuration of this computer, whether that file is there or not, from `~/` when it is in the folder of the user |

Each tab is a table of these, whose meaning is in the spec `tabs`:

| Name | Value |
| --- | --- |
| `:id` | the number that the holder gives the tab, as the spec `holder` says. It means a tab of the computer in `:device` and of no other |
| `:name`, `:folder` | strings |
| `:place` | the place text of the tab, a string that is `""` when there is none |
| `:condition` | `:running`, `:ended` or `:off` |
| `:status` | `:idle`, `:working`, `:done`, `:blocked`, `:error`, or `#f` when the tab has no status |
| `:kind` | the kind of a `:blocked` status, `:permission`, `:question` or `:auth`, or `#f` when there is none |
| `:seen` | `#t` when a `:done`, or an `:error` of an agent that ended, was seen |
| `:message` | the message of the record that decides the status, or `#f` when it has none |
| `:drawer` | `#t` while the drawer is open |

While `:connection` is `:lost`, the view keeps the tabs and the statuses that the holder told last.

#### Scenario: Each entry of the view

- **WHEN** the second of two tabs is shown with its drawer open and the keys in the drawer, the window has the focus and 1,200 by 800 points, macOS is dark, the font of the terminals has 13 points, and the first tab, whose agent runs, has a seen `done` without a message
- **THEN** `:selected` is the `:id` of the second tab, `:focus` is `:drawer`, `:window` holds 1200, 800 and `#t`, `:appearance` is `:dark`, `:connection` is `:attached` and `:font-size` is 13
- **AND** the first table of `:tabs` holds `:condition` `:running`, `:status` `:done`, `:kind` `#f`, `:seen` `#t`, `:message` `#f` and `:drawer` `#f`, and the second holds `:drawer` `#t`

#### Scenario: The other values of the window

- **WHEN** the window has no focus, its keys go to the agent terminal, it shows the holder of this computer, and macOS is light
- **THEN** `:focused` in `:window` is `#f`, `:focus` is `:agent`, `:device` is the name of this computer and `:appearance` is `:light`

#### Scenario: The settings are opened and closed

- **WHEN** the user opens the settings beside a shown tab and closes them
- **THEN** `:settings` is `#f` before, `#t` while they are open and `#f` after that, and `:selected` is the `:id` of the tab all the time

#### Scenario: The path of the first file

- **WHEN** hanji starts on macOS without an `init.scm`, in another case with one, and in a third the window shows the holder of another device
- **THEN** `:first-file` is `"~/.config/hanji/init.scm"` in each case

#### Scenario: The number, the name and the folder of a tab

- **WHEN** the holder tells of a tab with the number 7, the name `결제` and the folder `~/work`
- **THEN** its table holds `:id` 7, `:name` `"결제"` and `:folder` `"~/work"`

#### Scenario: The place text of a tab

- **WHEN** the holder tells of two tabs, the first with the place text `fix-login` and the second with none
- **THEN** `:place` is `"fix-login"` for the first and `""` for the second

#### Scenario: The name of a tab with an asked text

- **WHEN** the holder tells of two tabs with the asked text `로그인 고치기`, of which a person named the second `로그인`
- **THEN** `:name` is `"로그인 고치기"` for the first and `"로그인"` for the second

#### Scenario: Each other status and kind

- **WHEN** the agents of seven tabs reported `idle`, `working`, a `done` that nobody saw, `error`, `blocked` with the kind `question`, `blocked` with the kind `auth`, and nothing
- **THEN** their `:status` is `:idle`, `:working`, `:done`, `:error`, `:blocked`, `:blocked` and `#f`, their `:kind` is `:question` and `:auth` for the two that are blocked and `#f` for the others, and `:seen` is `#f` for each

#### Scenario: An error that was looked at

- **WHEN** the agents of two tabs reported `error`, that of the first ended and that of the second runs, and the user then looked at both tabs
- **THEN** `:seen` is `#t` for the first tab and `#f` for the second

#### Scenario: A status with a message

- **WHEN** the record that decides the status of a tab has the message `테스트 실행`
- **THEN** `:message` of that tab is `"테스트 실행"`

#### Scenario: The view without a holder

- **WHEN** the connection to the holder is lost while three tabs are open and the second is shown
- **THEN** `:connection` is `:lost`, `:tabs` holds the three tabs as before, and `:selected` is the `:id` of the second

#### Scenario: Two tabs whose agents do not run

- **WHEN** the agent of one tab has ended, and that of another was not started since the holder began
- **THEN** their `:condition` is `:ended` and `:off`

#### Scenario: An agent waits for a permission

- **WHEN** the status of the second tab is `blocked` with the kind `permission`
- **THEN** the second table of `:tabs` holds `:status` `:blocked` and `:kind` `:permission`

#### Scenario: The window shows another device

- **WHEN** the user chooses another device, and the window shows the holder of that device
- **THEN** `:device` is the name of that device, and `:tabs` holds the tabs of its holder alone

#### Scenario: Two computers have a tab with the same number

- **WHEN** this computer and `회사 맥` each have a tab with the `:id` 3, the window shows `회사 맥`, and a command calls `(name-tab 3 "review")`
- **THEN** the tab 3 of `회사 맥` has the name `review`, and that of this computer keeps its name

#### Scenario: There is no tab

- **WHEN** a part is built while no tab is open
- **THEN** `:tabs` is the empty list and `:selected` is `#f`

#### Scenario: The view is kept in a name

- **WHEN** a command binds `(view)`, closes a tab and reads the binding again
- **THEN** the binding still holds the closed tab, and a new `(view)` does not

### Requirement: Six parts describe the window

`(define-part name function)` sets the part `:window`, `:tab-bar`, `:agent-list`, `:find-bar`, `:settings` or `:first-start`. The function takes the view, and that of the last three a second argument, and returns one node. The part `:window` places the tab bar and the agent list with `(tab-bar)` and `(agent-list)`, and a part of these two that it does not place is not shown and, once the configuration is in force, not built. So a part `:tab-bar` of the user is shown only with a part `:window` of the user that places `(tab-bar)`, because the default window places none. The app itself places the last three, as the requirements `The app places the find bar and the settings` and `The app places the first start` say. Another name is an error of the kind `value`.

#### Scenario: The user writes the agent list alone

- **WHEN** the files of the user define the part `:agent-list` and no other
- **THEN** the window is that of the default configuration, with the agent list of the user in its place

#### Scenario: The user writes a tab bar that reads the view

- **WHEN** the files of the user define the part `:tab-bar` with a function that returns a text with the `:name` of the first of `:tabs`, their part `:window` places `(tab-bar)`, and the first tab is named `결제`
- **THEN** the tab bar shows `결제`

#### Scenario: The user writes a tab bar and no window

- **WHEN** the files of the user define the part `:tab-bar` and no part `:window`
- **THEN** the configuration comes into force without a notice, and the window shows no tab bar

#### Scenario: A window without a tab bar

- **WHEN** the part `:window` of the user holds no `(tab-bar)`
- **THEN** the window shows no tab bar, and the part `:tab-bar` is not built

#### Scenario: A window without an agent list

- **WHEN** the part `:window` of the user holds no `(agent-list)`, the configuration is in force, and the name of a tab changes
- **THEN** the window shows no agent list, and the part `:agent-list` is not built

#### Scenario: The user writes the find bar and the settings

- **WHEN** the files of the user define the part `:find-bar` with a function that returns the place of the field beside a text with the `:text` of its second argument, and the part `:settings` with one that returns a text with the `:option` of the first table of its second argument as a string, and the user finds `error` and then opens the settings
- **THEN** the find bar shows `error` in that text, and the settings show `:new-tab-folder`

#### Scenario: A part returns something else

- **WHEN** a part returns a string
- **THEN** its building ends with an error of the kind `type` that says that a node was expected

#### Scenario: A part of another name

- **WHEN** a file holds `(define-part :status-bar row-of)`
- **THEN** loading ends with an error of the kind `value` at `:status-bar`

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

The properties come first, each a name and a value:

| Properties | Value | Nodes |
| --- | --- | --- |
| `:width`, `:height` | points from 0 to 10,000, or `(percent n)` with `n` from 0 to 100, of the space inside the padding of the node around it, or `(at-most n)`, that whole space and `n` points at most, with `n` from 0 to 10,000 | all |
| `:grow` | a number from 0 to 100, the share of the space that is left over | all |
| `:background` | a colour | all |
| `:border`, `:border-top`, `:border-bottom`, `:border-left`, `:border-right` | a colour, a line of one point that takes no room | all |
| `:padding`, `:gap` | points from 0 to 1,000 | `row`, `column`, `scroll` |
| `:align` | `:start`, `:center`, `:end` or `:stretch`, across the direction of the children | `row`, `column`, `scroll` |
| `:radius` | points from 0 to 1,000 | `row`, `column` |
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

A `(percent n)` in a node that has the size of its children in that direction counts as no size, as the spec `window` says, and an `(at-most n)` there as `n` points. A text without `:color` has the `:foreground` of the present appearance, without `:size` 13 points, without `:weight` and `:font` the regular font of macOS, and without `:text-align` its words at the left edge.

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

### Requirement: The default window has the agent list at the left

The part `:window` of the default configuration places the agent list at the left of the terminals of the shown tab, and no tab bar. The default agent list holds at its top the line `새 탭`, which opens a tab, and beside it the button `▾`, which opens the menu of the folders, then the rows of the tabs, as the spec `tabs` says, and at its foot the line `설정`, which opens the settings, and closes them when they are open. Each line shows the key that does the same. The rows scroll between the two lines, which stay in view. The default tab bar holds one button for each tab, with the name of the tab, in the order of the tabs and without a heading, and after them the button `새 탭`. The button of a tab shows that tab and is marked while the window shows it. It is shown in a window of the user that places `(tab-bar)`.

#### Scenario: The window without a configuration of the user

- **WHEN** the app runs without a configuration of the user, two tabs are open, and the drawer of the shown one is open
- **THEN** the window shows the agent list at the left of the agent terminal and of the drawer, over the whole height of the window, and no tab bar

#### Scenario: The button of the default agent list

- **WHEN** the app runs without a configuration of the user, the tabs `로그인` and `결제` are open, and the user clicks the line `새 탭` of the agent list
- **THEN** the list holds, from the top, `새 탭` with the button `▾`, the rows `로그인` and `결제`, and at its foot `설정` before the click, and a third row after it

#### Scenario: The second button of the default agent list

- **WHEN** the app runs without a configuration of the user, and the user clicks the button `▾`, which stands at the right of `새 탭` at the top of the agent list
- **THEN** the menu of the folders opens, as the spec `tabs` says, and no tab opens

#### Scenario: More rows than the list is high

- **WHEN** the app runs without a configuration of the user, 64 tabs are open, and the user scrolls the rows of the list to the first and then to the last
- **THEN** `새 탭` stands at the top of the list and `설정` at its foot at both ends, and no row is drawn over them

#### Scenario: The line of the settings

- **WHEN** the app runs without a configuration of the user, and the user clicks `설정` at the foot of the agent list, and clicks it again
- **THEN** the settings stand in the place of the terminals and `설정` is the marked line after the first click, and the terminals are shown after the second

#### Scenario: The keys of the lines

- **WHEN** the app runs on macOS without a configuration of the user, on Windows, and on macOS with an `init.scm` that binds `cmd+n` to `new-tab`
- **THEN** the line `새 탭` shows `⌘T`, `Ctrl+Shift+T` and `⌘N`, and the line `설정` `⌘,`, `Ctrl+Shift+,` and `⌘,`

#### Scenario: The buttons of the default tab bar

- **WHEN** the part `:window` of the user places `(tab-bar)`, the user sets no part `:tab-bar`, and the tabs `로그인` in `~/a`, `결제` in `~/b` and `정산` in `~/a` are open
- **THEN** the tab bar holds the buttons `로그인`, `결제`, `정산` and `새 탭` in this order, and nothing else

#### Scenario: The buttons of the default tab bar are used

- **WHEN** the part `:window` of the user places `(tab-bar)`, the user sets no part `:tab-bar`, the window shows the tab `로그인`, and the user clicks the button `결제` and then the button `새 탭`
- **THEN** the first click shows the tab `결제`, whose button alone is then marked, and the second opens a tab

### Requirement: The check draws views that the user may not have yet

`hanji check` builds each part with these views: no tab, one tab, 64 tabs among which each `:condition`, each `:status`, each `:kind`, each value of `:seen`, a tab with and one without a `:message`, and a tab with a `:place` of 80 characters occur, a name of 1 KiB with Korean letters and emoji, an open drawer that has the keys, a window of 480 by 320 points, the dark appearance, open settings, and a lost connection. In the other views the agent terminal has the keys, the appearance is light, the settings are closed, and the `:place` of each tab is `""`. Of each part it reports the first of these views that fails, and the error names that view.

#### Scenario: A part that fails without a tab

- **WHEN** a part calls `(car (get view :tabs))` without a test
- **THEN** the check ends with 1, and the error gives the call and says that the view has no tab

#### Scenario: A part that fails with one of the other views

- **WHEN** a part fails only with one tab, with 64 tabs, with the long name, with the open drawer, in the small window, with the open settings or with the lost connection
- **THEN** the check ends with 1, and the error names that view

#### Scenario: A part that fails with one state or one kind of letter

- **WHEN** a part fails only on one `:condition`, one `:status` or one `:kind`, or only on a name with Korean letters or with emoji
- **THEN** the check ends with 1, and the error names the view with the 64 tabs or the one with the long name

#### Scenario: A part that fails on a message, on what was seen, on the focus or on the appearance

- **WHEN** a part fails only on a tab with a `:message` or only on one without, or only on one value of `:seen`, `:focus` or `:appearance`
- **THEN** the check ends with 1, and the error names the view with the 64 tabs for a `:message` and for a `:seen` that is `#t`, the one with the open drawer for the `:focus` `:drawer`, and the dark one for the `:appearance` `:dark`

#### Scenario: A part that fails on a place text

- **WHEN** a part fails only on a tab whose `:place` is not empty, in another configuration only on one whose `:place` has 80 characters, and in a third only on one whose `:place` is `""`
- **THEN** the check ends with 1 for each, and the error names the view with the 64 tabs for the first two and the one with one tab for the third

#### Scenario: Two parts that fail with several views

- **WHEN** the part `:tab-bar` fails with each view that has a tab, and the part `:agent-list` with every view
- **THEN** the check prints one error for each part, that of `:tab-bar` names the view with one tab, and that of `:agent-list` the view without a tab

### Requirement: A configuration is checked with the parts over the window as they open

Before a configuration comes into force, the part `:find-bar` is built with an empty field, the part `:settings` with the settings that the configuration gives, and the part `:first-start` with the home folder alone.

#### Scenario: A part that fails keeps the configuration out

- **WHEN** a file with a part `:settings` or `:first-start` that fails with every argument, or with a part `:find-bar` that fails with an empty field, is saved while none of the three is shown
- **THEN** the configuration does not come into force, and the notice gives the place

#### Scenario: Settings that fail with an option of the same configuration

- **WHEN** 14 is the size in force, and the saved files set `:font-size` to 24 and a part `:settings` that fails with a size over 20 alone
- **THEN** the configuration does not come into force, and the notice gives the place

#### Scenario: A find bar that would fail with another search

- **WHEN** the part `:find-bar` of the saved files fails with a match alone
- **THEN** the configuration comes into force

#### Scenario: A first start that would fail with more folders

- **WHEN** the part `:first-start` of the saved files fails with a list of two folders or more alone
- **THEN** the configuration comes into force

### Requirement: `hanji check` builds the parts over the window with what they may get

`hanji check` builds the part `:find-bar` with each view and an empty field, and with one tab and the text `error` with a count that is not known yet, with no match, with the second of three matches, and with more matches than are counted. It builds the part `:settings` with each view and with every option free, and with one tab and every option set in `init.scm`, every option under `:default-configuration`, and the notifications refused. It builds the part `:first-start` with each view and the home folder alone, and with one tab and three folders used before with the home folder after them. The error names the first of these with which the part fails.

#### Scenario: A find bar that fails without a match

- **WHEN** the part `:find-bar` of the user adds 1 to the `:place` without a test, and `hanji check` runs
- **THEN** the check ends with 1, and the error names the empty field

#### Scenario: Settings that fail when a file sets the options

- **WHEN** the part `:settings` of the user fails only when `:set-in` is a string, and `hanji check` runs
- **THEN** the check ends with 1, and the error says that every option is set in `init.scm`

#### Scenario: A part that fails with one of the other arguments

- **WHEN** a part `:find-bar` fails only with the text `error` and a count that is not known yet, only without a match, only with the second of three matches or only with more matches than are counted, or a part `:settings` fails only with every option free, only with every option under `:default-configuration` or only with the notifications refused, or a part `:first-start` fails only with one folder or only with four, and `hanji check` runs
- **THEN** the check ends with 1, and the error names that argument

#### Scenario: A find bar or settings that fail with one view

- **WHEN** a part `:find-bar`, and in two other configurations a part `:settings` and a part `:first-start`, fails with one alone of the views that the requirement `The check draws views that the user may not have yet` names, each of them in turn, and `hanji check` runs
- **THEN** the check ends with 1 each time, and the error names that view

### Requirement: `show-menu` offers commands in a menu of macOS

`(show-menu entries)` opens a menu of macOS and gives `#t` at once. The entries are a list of 1 to 64, each of them `:line`, a line between two items, `(list :title text)`, a title that cannot be chosen, or a list of the text of an item, a string, then the name of a command and its arguments. A choice runs that command as a click does. A menu that is left runs nothing. Another value as an entry is an error of the kind `type`, another count one of the kind `value`, and a command that does not exist or does not take the arguments the error that `:on-click` gives.

#### Scenario: An item is chosen

- **WHEN** a command calls `(show-menu (list (list "이름 바꾸기" 'rename-tab 3) :line (list "탭 닫기" 'close-tab 3)))`, and the user chooses `탭 닫기`
- **THEN** the menu held the two items with a line between them, and `close-tab` runs with 3

#### Scenario: A menu with a title

- **WHEN** a command calls `(show-menu (list (list :title "탭") (list "탭 닫기" 'close-tab 3)))`
- **THEN** the menu holds the title `탭` and under it the item `탭 닫기`

#### Scenario: A title that is not so

- **WHEN** a command calls `show-menu` with the entry `(list :title)`, with `(list :title 3)` and with `(list :title "탭" 'close-tab)`
- **THEN** the command ends with an error of the kind `type` each time, and no menu opens

#### Scenario: The menu is left

- **WHEN** a command opened a menu, and the user presses Escape
- **THEN** no command of the menu runs

#### Scenario: The command does not wait for the user

- **WHEN** a command calls `(show-menu ...)` and then `(log-message "열림")`, and the user leaves the menu open for a minute
- **THEN** the call gives `#t` and the log holds `열림` at once, and the next key that is bound runs its command after the menu closed

#### Scenario: Entries that are not so

- **WHEN** a command calls `show-menu` with the entry `"탭 닫기"`, with the entry `(list "탭 닫기" 'clsoe-tab)`, with the entry `(list "탭 닫기" 'close-tab)`, which lacks the argument, with an empty list, and with 65 entries
- **THEN** the command ends with an error of the kind `type`, with one that names `close-tab`, with one of the kind `arguments`, and with two of the kind `value`, and no menu opens

#### Scenario: The least and the greatest count of entries

- **WHEN** a command calls `show-menu` with 1 entry, and another with 64
- **THEN** each call gives `#t`, and the menus hold 1 and 64 entries

### Requirement: An operation that needs the main window is refused in the quick terminal

In a command that a key in the quick terminal runs, each operation on tabs and on the app that the requirement "A command in the quick terminal acts on the quick terminal" does not name is refused with the reason `quick-terminal`, whose text is in the spec `quick-terminal`.

#### Scenario: Each operation that needs the main window

- **GIVEN** a main window with two tabs that shows the second
- **WHEN** commands in the quick terminal call `(open-tab)`, `(close-tab 1)`, `(move-tab 1 2)`, `(name-tab 1 "review")`, `(open-drawer 1)`, `(close-drawer 1)`, `(send-text 1 :agent "ls")`, `(select-tab 1)`, `(focus :drawer)`, `(edit-name 1)`, `(open-settings)`, `(close-settings)`, `(show-menu (list (list "새 탭" 'new-tab)))`, `(used-folders)`, `(choose-folder "폴더를 골라 주세요" 'open-tab-in)`, `(choose-font 'use-font-family)`, `(save-option :font-size 16)`, `(start-in "~/")`, `(edit-configuration)` and `(open-tab-in-configuration)`
- **THEN** each call gives a refusal with the reason `quick-terminal`, the holder gets no request and no input, no menu, no panel and no app opens, no file is written, and the main window stays as it is

### Requirement: `hanji write-default` writes the default configuration as files

`hanji write-default <folder>` writes the default configuration as files into a folder that is empty or missing, and refuses another folder with 1. None of these files is named `settings.scm`.

#### Scenario: The folder holds a file

- **WHEN** `hanji write-default ~/.config/hanji` is called while `init.scm` is there
- **THEN** it writes nothing, says that the folder is not empty and ends with 1

#### Scenario: The names of the written files

- **WHEN** `hanji write-default ~/default` is called, once while that folder is missing and once while it is there and empty
- **THEN** it holds an `init.scm` and no `settings.scm` afterwards each time

#### Scenario: The written files are used as a configuration

- **WHEN** `hanji write-default ~/.config/hanji` wrote the files and the app reads them
- **THEN** the configuration works, and the keys, the commands, the options and the names of the examples are the same as without them, and so is the tree that each of the six parts builds from one view, `:settings` from one list of the options as well, and `:first-start` from one list of folders

## ADDED Requirements

### Requirement: The app places the first start

The app shows the part `:first-start` in the place of the whole window while the first start of the spec `first-start` stands. Apart from the check of a configuration it builds the part only while it is shown.

#### Scenario: The user writes a first start

- **WHEN** the files of the user define the part `:first-start` with one that returns `(text "어디서 시작할까요?")`, and no folder is chosen
- **THEN** the window shows that text and nothing else

#### Scenario: The first start does not stand

- **WHEN** a folder is chosen, and the name of a tab changes
- **THEN** the part `:first-start` is not built

### Requirement: The part `:first-start` gets the folders that are offered

The function of the part `:first-start` takes the view and a list of the folders that the spec `first-start` offers, as strings, in their order, a folder in the home folder as one that starts with `~/` and the home folder itself as `~/`.

#### Scenario: The list of the folders

- **WHEN** tabs were opened in `~/shop` and then in `/usr/share`, no folder is chosen, and the app starts
- **THEN** the function of `:first-start` gets the view, whose `:tabs` are the two tabs, and `("/usr/share" "~/shop" "~/")`

### Requirement: `start-in` keeps the folder in which Claude starts

`(start-in folder)` keeps the folder for `:new-tab-folder` as `save-option` does, and gives what it gives. When that is a refusal, the first start does not stand again before the app is started again, and, when the holder has no tab, one opens in the folder. A folder that `:new-tab-folder` does not take is the error that `set-options!` gives for it.

#### Scenario: The folder is kept

- **WHEN** a command calls `(start-in "~/shop")` while the first start stands over a holder without a tab
- **THEN** the call gives `#t`, `settings.scm` holds `(set-options! :new-tab-folder "~/shop")`, and one tab opens, in `~/shop`

#### Scenario: The folder cannot be kept

- **WHEN** a command calls `(start-in "~/shop")` while the first start stands and the folder of the configuration cannot be written to, once without a tab and once with one
- **THEN** each call gives a refusal with the reason `not-saved` and the first start goes, and a tab opens in `~/shop` in the first case and none in the second
- **AND** the first start does not come back when the files are read again

#### Scenario: The first start does not stand

- **WHEN** a command calls `(start-in "~/shop")` while the window shows a tab and `settings.scm` sets the folder `~/`
- **THEN** the call gives `#t`, `settings.scm` sets `~/shop`, and no tab opens

#### Scenario: A folder that the option does not take

- **WHEN** a command calls `(start-in 3)`
- **THEN** the command ends with the error that `set-options!` gives for it, and no file changes

### Requirement: `key-of` gives the key that runs a command

`(key-of 'command)` gives the key that the menu bar shows for the command, given without a value, as the spec `window` says of an item of the menu `탭`, as a string in the form of the menus of the system: on macOS the signs of the held keys and the key, on Windows their names joined by `+`. For `open-settings` without a key of the configuration it gives the key of the item `설정…`, as long as that item shows one. When there is no key it gives `""`. The name of a command that does not exist is the error that `:on-click` gives.

#### Scenario: Keys with each held key

- **WHEN** `init.scm` binds `cmd+n`, and in other cases `cmd+shift+n`, `ctrl+n`, `ctrl+opt+n` and `ctrl+space`, to `new-tab`, and a part calls `(key-of 'new-tab)`
- **THEN** it gives `"⌘N"`, `"⇧⌘N"`, `"⌃N"`, `"⌃⌥N"` and `"⌃Space"` on macOS

#### Scenario: The same on Windows

- **WHEN** the part runs on Windows with `cmd+n`, `ctrl+opt+n` and `ctrl+space`
- **THEN** it gives `"Ctrl+Shift+N"`, `"Ctrl+Alt+N"` and `"Ctrl+Space"`

#### Scenario: The key of the settings

- **WHEN** a part calls `(key-of 'open-settings)` without a configuration of the user, with an `init.scm` that binds `cmd+;` to `open-settings`, and with one that binds `cmd+,` to `new-tab`
- **THEN** it gives `"⌘,"`, `"⌘;"` and `""` on macOS

#### Scenario: A command without a key, and a name without a command

- **WHEN** a part calls `(key-of 'choose-tab-folder)`, which no key runs, and another `(key-of 'nwe-tab)`
- **THEN** the first gives `""`, and the building of the second ends with the error that `:on-click` gives for `nwe-tab`

#### Scenario: A key that gives its command a value

- **WHEN** `init.scm` binds `cmd+y` to `open-tab-in` with `~/shop` alone, and a part calls `(key-of 'open-tab-in)`
- **THEN** it gives `""`

#### Scenario: Another key comes into force

- **WHEN** the agent list shows `⌘T` beside `새 탭`, and the user saves an `init.scm` that binds `cmd+n` to `new-tab`
- **THEN** the list shows `⌘N` there, and so does the menu
