## RENAMED Requirements

- FROM: `### Requirement: Six parts describe the window`
- TO: `### Requirement: Seven parts describe the window`

## MODIFIED Requirements

### Requirement: A command is a function with a name

`(define-command 'name function)` makes a command. A key or a click runs it with the arguments that they carry. `:title` and a string between the name and the function give it a title, which the command palette of the spec `command-palette` shows. A title has 1 to 80 characters, one of them no space at least, and no control character; another string is an error of the kind `value`, and another value one of the kind `type`.

#### Scenario: A command of the user

- **WHEN** a file defines the command `review` that opens a tab in another folder, and binds `cmd+r` to it
- **THEN** the key opens that tab

#### Scenario: A command with a title

- **WHEN** a file holds `(define-command 'review :title "리뷰 탭 열기" (lambda () (open-tab :folder "~/review")))` and binds `cmd+r` to it
- **THEN** the key opens that tab, and the command palette shows `리뷰 탭 열기`

#### Scenario: The shortest and the longest title

- **WHEN** a file gives one command the title `a`, and another one of 80 characters
- **THEN** the command palette shows both

#### Scenario: A title that is none

- **WHEN** files give a command the title `""`, `"  "`, one of 81 characters, one with a line end, and `'review`, one in each file
- **THEN** loading ends with an error of the kind `value` for the first four and of the kind `type` for the last, each at the title

#### Scenario: A command that is no function, and another property

- **WHEN** one file holds `(define-command 'review :title "리뷰")`, and another `(define-command 'review :name "리뷰" (lambda () #t))`
- **THEN** loading ends with an error at each of the two forms, and the second names `:name`

#### Scenario: A key and a click with an argument

- **WHEN** `(bind-key "cmd+2" 'select-tab-at 2)` stands in a file, a node has `:on-click '(select-tab-at 2)`, and the user presses the key and then clicks the node
- **THEN** the function of `select-tab-at` is called with 2 each time

### Requirement: Seven parts describe the window

`(define-part name function)` sets the part `:window`, `:tab-bar`, `:agent-list`, `:find-bar`, `:settings`, `:first-start` or `:command-palette`. The function takes the view, and that of the last four a second argument, and returns one node. The part `:window` places the tab bar and the agent list with `(tab-bar)` and `(agent-list)`, and a part of these two that it does not place is not shown and, once the configuration is in force, not built. So a part `:tab-bar` of the user is shown only with a part `:window` of the user that places `(tab-bar)`, because the default window places none. The app itself places the last four, as the requirements `The app places the find bar and the settings`, `The app places the first start` and `The app places the command palette` say. Another name is an error of the kind `value`.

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
| `:find-field` | `#t` for the text in whose place the field of the find bar or of the command palette stands, or `#f` | `text` |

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

- **WHEN** the part `:window`, `:tab-bar`, `:agent-list`, `:find-bar`, `:first-start` or `:command-palette` calls `(terminal-sample)`
- **THEN** its building ends with an error of the kind `not-allowed-here` that names the part `:settings`

#### Scenario: A property that a sample does not take

- **WHEN** the part `:settings` calls `(terminal-sample :on-click '(new-tab))` or `(terminal-sample (text "a"))`
- **THEN** its building ends with an error at that call, as for another place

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
- **THEN** the configuration works, and the keys, the commands, the options and the names of the examples are the same as without them, and so is the tree that each of the seven parts builds from one view, `:settings` from one list of the options as well, `:first-start` from one list of folders, and `:command-palette` from the list of its commands, which is the same too

### Requirement: A configuration is checked with the parts over the window as they open

Before a configuration comes into force, the part `:find-bar` is built with an empty field, the part `:settings` with the settings that the configuration gives, the part `:first-start` with the home folder alone, and the part `:command-palette` with an empty field and the commands that the configuration gives.

#### Scenario: A part that fails keeps the configuration out

- **WHEN** a file with a part `:settings`, `:first-start` or `:command-palette` that fails with every argument, or with a part `:find-bar` that fails with an empty field, is saved while none of the four is shown
- **THEN** the configuration does not come into force, and the notice gives the place

#### Scenario: Settings that fail with an option of the same configuration

- **WHEN** 14 is the size in force, and the saved files set `:font-size` to 24 and a part `:settings` that fails with a size over 20 alone
- **THEN** the configuration does not come into force, and the notice gives the place

#### Scenario: A command palette that fails with a command of the same configuration

- **WHEN** the saved files define a command with the title `리뷰 탭 열기`, and a part `:command-palette` that fails with that title alone
- **THEN** the configuration does not come into force, and the notice gives the place

#### Scenario: A command palette that fails with the empty field alone

- **WHEN** the part `:command-palette` of the saved files fails while its `:text` is empty
- **THEN** the configuration does not come into force, and the notice gives the place

#### Scenario: A command palette that would fail with another list

- **WHEN** the part `:command-palette` of the saved files fails with an empty list alone
- **THEN** the configuration comes into force

#### Scenario: A find bar that would fail with another search

- **WHEN** the part `:find-bar` of the saved files fails with a match alone
- **THEN** the configuration comes into force

#### Scenario: A first start that would fail with more folders

- **WHEN** the part `:first-start` of the saved files fails with a list of two folders or more alone
- **THEN** the configuration comes into force

### Requirement: `hanji check` builds the parts over the window with what they may get

`hanji check` builds the part `:find-bar` with each view and an empty field, and with one tab and the text `error` with a count that is not known yet, with no match, with the second of three matches, and with more matches than are counted. It builds the part `:settings` with each view and with every option free, and with one tab and every option set in `init.scm`, every option under `:default-configuration`, and the notifications refused. It builds the part `:first-start` with each view and the home folder alone, and with one tab and three folders used before with the home folder after them. It builds the part `:command-palette` with each view and an empty field with every command of its list, and with one tab and the text `zzz` with an empty list, with one command that is chosen, and with 64 commands with titles of 80 characters of which the last is chosen. The error names the first of these with which the part fails.

#### Scenario: A find bar that fails without a match

- **WHEN** the part `:find-bar` of the user adds 1 to the `:place` without a test, and `hanji check` runs
- **THEN** the check ends with 1, and the error names the empty field

#### Scenario: Settings that fail when a file sets the options

- **WHEN** the part `:settings` of the user fails only when `:set-in` is a string, and `hanji check` runs
- **THEN** the check ends with 1, and the error says that every option is set in `init.scm`

#### Scenario: A part that fails with one of the other arguments

- **WHEN** a part `:find-bar` fails only with the text `error` and a count that is not known yet, only without a match, only with the second of three matches or only with more matches than are counted, or a part `:settings` fails only with every option free, only with every option under `:default-configuration` or only with the notifications refused, or a part `:first-start` fails only with one folder or only with four, or a part `:command-palette` fails only with an empty field, only with the text `zzz`, only with one command that is chosen or only when the last of 64 commands is chosen, and `hanji check` runs
- **THEN** the check ends with 1, and the error names that argument

#### Scenario: A find bar or settings that fail with one view

- **WHEN** a part `:find-bar`, and in three other configurations a part `:settings`, a part `:first-start` and a part `:command-palette`, fails with one alone of the views that the requirement `The check draws views that the user may not have yet` names, each of them in turn, and `hanji check` runs
- **THEN** the check ends with 1 each time, and the error names that view

### Requirement: The find bar holds the place of its field once

The tree of the part `:find-bar` holds one text with `:find-field #t`, in whose rectangle the app draws the field with the size and the colour of that text. Another count is an error of the kind `value`. The requirement `The command palette holds the place of its field once` says the same of the part `:command-palette`. In another part and in the function of an example such a text shows its string.

#### Scenario: A find bar without the place

- **WHEN** the part `:find-bar` of the user returns a row without such a text, one whose only text has `:find-field #f`, or one with two such texts
- **THEN** its building ends with an error of the kind `value` that names `:find-field`

#### Scenario: The field takes the place of the text

- **WHEN** the find bar is open with `error` in its field
- **THEN** the field with `error` and its cursor stands in the rectangle of that text, and moves no other node

#### Scenario: The look of the field

- **WHEN** the part `:find-bar` of the user holds `(text :find-field #t :size 20 :color "#ff0000" "")`, and the user opens the find bar and types `error`
- **THEN** the field shows `error` at 20 points in red

#### Scenario: The place in another part and in an example

- **WHEN** the part `:agent-list` of the user returns `(text :find-field #t "error")`, and the function of an example, which `hanji draw` writes, returns it too
- **THEN** the agent list and the document show `error`

## ADDED Requirements

### Requirement: The part `:command-palette` gets a table of the commands

The function of the part `:command-palette` takes the view and a table with `:text`, the text of the field with what is being composed in it, a string, and `:commands`, a list with one table for each command of the list of the spec `command-palette`, in its order.

| Name in the table of a command | Value |
| --- | --- |
| `:name` | the name of the command, a symbol |
| `:title` | its title, or its name when it has none, a string |
| `:chosen` | `#t` for the chosen one, `#f` for each other |

#### Scenario: The table of an open palette

- **WHEN** the user opens the palette without a configuration, and then types `글자`, whose second syllable is still composed, and presses the arrow down
- **THEN** the function gets a table with `:text` `""` and 19 commands, the first with `:name` `new-tab`, `:title` `"새 탭"` and `:chosen` `#t`, and at the end one with `:text` `"글자"` and two commands, `make-font-smaller` with `:chosen` `#f` and `make-font-larger` with `#t`

#### Scenario: A command without a title, and no command

- **WHEN** a file of the user defines `tidy` without a title, and the user types `tidy`, and then `zzz`
- **THEN** the function gets a list of one table with `:name` `tidy` and `:title` `"tidy"`, and then an empty list

### Requirement: The app places the command palette

The app shows the part `:command-palette` at the place that the spec `command-palette` gives while the palette is open. Apart from the check of a configuration it builds the part only while it is shown. A click on a node of the part closes the palette and then runs the command of the node with its values.

#### Scenario: The user writes a palette

- **WHEN** the files of the user define the part `:command-palette` with one that returns a column of 300 points with the place of the field and under it the text `명령`, and the user opens the palette
- **THEN** it stands 300 points wide in the middle of the width of the window, 72 points under its upper edge and as high as that column

#### Scenario: A click with a value

- **WHEN** a node of the part `:command-palette` of the user has `:on-click '(select-tab-at 2)`, and the user clicks it with two tabs
- **THEN** the palette is gone, and the second tab is shown

#### Scenario: The palette is not open

- **WHEN** the name of a tab changes while the palette is not open
- **THEN** the part `:command-palette` is not built

### Requirement: The command palette holds the place of its field once

The tree of the part `:command-palette` holds one text with `:find-field #t`, in whose rectangle the app draws the field with the size and the colour of that text. Another count is an error of the kind `value`.

#### Scenario: A palette without the place

- **WHEN** the part `:command-palette` of the user returns a column without such a text, and in another case one with two
- **THEN** its building ends with an error of the kind `value` that names `:find-field`

#### Scenario: The look of the field of a palette

- **WHEN** the part `:command-palette` of the user holds `(text :find-field #t :size 20 :color "#ff0000" "")`, and the user opens the palette and types `a`
- **THEN** the field shows `a` at 20 points in red

### Requirement: An empty field shows the string of its text

While the field of the command palette or of the find bar holds nothing, not even a letter that is being composed, the app draws the string of the text with `:find-field #t` in its place, with the cursor before it.

#### Scenario: The words of an empty field

- **WHEN** the part `:command-palette` of the user, and in another case the part `:find-bar`, gives that text the string `무엇을 할까요?`, and the user opens it, types `a` and deletes it
- **THEN** the place shows those words with the cursor before them, then `a` alone, and then those words again

#### Scenario: A letter that is being composed

- **WHEN** the user opens the palette without a configuration and types `ㅇ` with the Korean input method
- **THEN** the place shows `ㅇ` alone, without `명령 이름`

### Requirement: `open-command-palette` opens the command palette

`(open-command-palette)` opens the command palette and gives `#t`. When the palette is open, or the key, the click or the item of the menu that ran the command has just closed it, the call leaves it closed and gives `#t`. Where the spec `command-palette` says that the palette does not open, the call gives `#f`. In a command that a key in the quick terminal runs it is refused with the reason `quick-terminal`. The command `open-command-palette` of the default configuration calls it and has no title.

#### Scenario: A command of the user opens the palette

- **WHEN** a command calls `(open-command-palette)`, and a later one calls it again
- **THEN** each call gives `#t`, and the palette is open after the first and gone after the second

#### Scenario: The palette does not open

- **WHEN** a command calls `show-menu` with an entry and then `(open-command-palette)`, and in other cases a command calls it while a folder panel, a question, the panel of the computers or the first start stands
- **THEN** the call gives `#f`, what stands there stays, and no palette is open

#### Scenario: The quick terminal

- **WHEN** a command that a key in the quick terminal runs calls `(open-command-palette)`
- **THEN** the call gives a refusal with the reason `quick-terminal`
