## MODIFIED Requirements

### Requirement: The default window has the agent list at the left

The part `:window` of the default configuration places the agent list at the left of the terminals of the shown tab, and no tab bar. The default agent list holds the rows of the tabs, as the spec `tabs` says, and at its foot the button `새 탭`, which opens a tab. The rows scroll above the button, which stays in view. The default tab bar holds one button for each tab, with the name of the tab, in the order of the tabs and without a heading, and after them the button `새 탭`. The button of a tab shows that tab and is marked while the window shows it. It is shown in a window of the user that places `(tab-bar)`.

#### Scenario: The window without a configuration of the user

- **WHEN** the app runs without a configuration of the user, two tabs are open, and the drawer of the shown one is open
- **THEN** the window shows the agent list at the left of the agent terminal and of the drawer, over the whole height of the window, and no tab bar

#### Scenario: The button of the default agent list

- **WHEN** the app runs without a configuration of the user, the tabs `로그인` and `결제` are open, and the user clicks the button `새 탭` of the agent list
- **THEN** the list holds the rows `로그인` and `결제` and at its foot the button `새 탭` before the click, and a third row after it

#### Scenario: More rows than the list is high

- **WHEN** the app runs without a configuration of the user, 64 tabs are open, and the user scrolls the rows of the list to the first and then to the last
- **THEN** the button `새 탭` stands at the foot of the list at both ends, and no row is drawn over it

#### Scenario: The buttons of the default tab bar

- **WHEN** the part `:window` of the user places `(tab-bar)`, the user sets no part `:tab-bar`, and the tabs `로그인` in `~/a`, `결제` in `~/b` and `정산` in `~/a` are open
- **THEN** the tab bar holds the buttons `로그인`, `결제`, `정산` and `새 탭` in this order, and nothing else

#### Scenario: The buttons of the default tab bar are used

- **WHEN** the part `:window` of the user places `(tab-bar)`, the user sets no part `:tab-bar`, the window shows the tab `로그인`, and the user clicks the button `결제` and then the button `새 탭`
- **THEN** the first click shows the tab `결제`, whose button alone is then marked, and the second opens a tab

### Requirement: Three parts describe the window

`(define-part name function)` sets the part `:window`, `:tab-bar` or `:agent-list`. The function takes the view and returns one node. The part `:window` places the others with `(tab-bar)` and `(agent-list)`, and a part that it does not place is not shown and, once the configuration is in force, not built. So a part `:tab-bar` of the user is shown only with a part `:window` of the user that places `(tab-bar)`, because the default window places none. Another name is an error of the kind `value`.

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

#### Scenario: A part returns something else

- **WHEN** a part returns a string
- **THEN** its building ends with an error of the kind `type` that says that a node was expected

#### Scenario: A part of another name

- **WHEN** a file holds `(define-part :status-bar row-of)`
- **THEN** loading ends with an error of the kind `value` at `:status-bar`

### Requirement: A configuration works when it loads and draws

A configuration works when its files are read, its names are known, its loading ends without an error, and each of its parts, one that the part `:window` does not place now included, builds once with the present view. A part of the default configuration that the user does not replace counts too. A configuration that does not work never comes into force, in whole or in part.

#### Scenario: The third of three files fails

- **WHEN** `init.scm` binds keys, defines a command and a part, declares a value, sets an option and loads three files, and the third holds an error
- **THEN** none of these keys, and neither the command, the part, the value nor the option, is in force

#### Scenario: Each way in which loading fails

- **WHEN** a file of the configuration cannot be read, holds an unknown name, or holds `(car '())` at its top
- **THEN** the configuration does not come into force

#### Scenario: A part that is hidden now fails

- **WHEN** the part `:window` leaves the agent list out because a value of the configuration is `#f`, and the part `:agent-list` fails with the present view
- **THEN** the configuration does not come into force, and the error gives the place in that part

#### Scenario: Only a part fails

- **WHEN** a file loads without an error and its part `:agent-list` reads a name that a tab does not have
- **THEN** the configuration does not come into force, and the error gives the place in the part

#### Scenario: A part of the default configuration fails

- **WHEN** the files of the user set no part and define the command `select-tab`, which a default part gives the `:id` of a tab, with a function without a parameter, and a tab is open
- **THEN** the configuration does not come into force, and the error of the kind `arguments` names that part

#### Scenario: A part that would fail with another view

- **WHEN** the part `:agent-list` of the user reads the `:name` of `(car (get view :tabs))` without a test, and the tab `결제` is open
- **THEN** the configuration comes into force, and the agent list shows `결제`

### Requirement: Each kind of evaluation may call its own functions only

A call in another kind of evaluation is an error of the kind `not-allowed-here` that names the kind in which the call is allowed. The functions on values and `log-message` are allowed in all three. The function of an example is called as a part is built that is not `:window`: what building such a part allows is allowed in it, and nothing else, so the four places `tab-bar`, `agent-list`, `agent-terminal` and `drawer` are not.

| Functions | Loading | Building a part | Running a command |
| --- | --- | --- | --- |
| `load`, `define-command`, `define-part`, `define-value`, `define-example`, `define-window-example`, `bind-key`, `unbind-key`, `set-options!` | yes | no | no |
| `row`, `column`, `scroll`, `text`, `turning-sign`, `percent`, `tab-bar`, `agent-list`, `agent-terminal`, `drawer` | no | yes | no |
| `claude-command`, `claude-resume-command` | yes | no | yes |
| `value` | no | yes | yes |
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

### Requirement: The configuration sets each thing once

A name, a command, a part, an example, a value of the configuration, a key or an option that the files of the user set in two places is an error of the kind `duplicate` that gives both places. What the default configuration sets does not count as one of them. The two forms that declare an example share their names.

#### Scenario: Two files set the same thing

- **WHEN** `keys.scm` and `init.scm` both hold `(define-command 'close-tab ...)`, or both set the same name, part, value, key or option
- **THEN** loading ends with an error of the kind `duplicate` that gives the file and the line of each

#### Scenario: One file sets a thing twice

- **WHEN** `init.scm` defines the command `review` on line 3 and again on line 9
- **THEN** loading ends with an error of the kind `duplicate` that gives both lines

#### Scenario: The user sets what the default configuration sets

- **WHEN** the files of the user set a command, a part, a key and an option once each, all of which the default configuration sets too
- **THEN** loading ends without an error

#### Scenario: Two examples of one name

- **WHEN** the files of the user hold `(define-example "줄" ...)` on line 2 and `(define-window-example "줄" ...)` on line 7, or the same form of the two twice with one name
- **THEN** loading ends with an error of the kind `duplicate` that gives both lines

#### Scenario: The user declares an example that the default configuration declares

- **WHEN** the files of the user declare, once, an example with the name of an example of the default configuration, and define, once, a name that the default configuration defines for itself
- **THEN** loading ends without an error

## ADDED Requirements

### Requirement: An example is a node with a name that no window shows

`(define-example name :width points :height points function)` declares an example. The name is a string of 1 to 80 characters, none of them a line end or another control character, and does not begin with `-`, so that `hanji draw` takes no name for an option. The width and the height are points from 1 to 10,000, and both have to be there. A wrong name or size is an error of the kind `value` at that argument. The function takes the appearance, `:light` or `:dark`, and returns one node. Another value is an error of the kind `type` that says that a node was expected, when the example is built. The function is no part `:window`, so a call of `(tab-bar)`, `(agent-list)`, `(agent-terminal)` or `(drawer)` in it is an error of the kind `not-allowed-here`, as in a part that is not `:window`. The node is laid out in a rectangle of that width and height as the tree of a part is laid out in its region, so that it fills the rectangle. An example of the user takes the place of one of the default configuration that has its name.

#### Scenario: An example of a row

- **WHEN** a file holds `(define-example "줄" :width 240 :height 30 (lambda (appearance) (row (text "결제"))))`
- **THEN** loading accepts it, and `hanji draw --list` holds the name `줄`

#### Scenario: An example without one of its sizes

- **WHEN** a file declares an example without `:width`, or one without `:height`
- **THEN** loading ends with an error of the kind `value` that names the size that is missing

#### Scenario: A name or a size outside its range

- **WHEN** a file declares an example with the name `""`, with a name of 81 characters, with the name `"줄\n단추"`, with the name `"줄\t단추"`, with the name `"--list"`, with the number 1 as its name, or with 0 or 10,001 as its `:width` or as its `:height`
- **THEN** loading ends with an error of the kind `value` at that argument

#### Scenario: A name and a size at the ends of their ranges

- **WHEN** a file declares an example with a name of 80 characters, `:width 1` and `:height 10000`, and one with a name of one character, `:width 10000` and `:height 1`
- **THEN** loading accepts both

#### Scenario: An example of a node calls a place

- **WHEN** the function of an example returns, one in each example, `(tab-bar)`, `(agent-list)`, `(agent-terminal)` or `(drawer)`, and `hanji check` runs
- **THEN** the check prints an error of the kind `not-allowed-here` for each that names the example

#### Scenario: The example gets the appearance

- **WHEN** the function of an example returns a text with the string `밤` for `:dark` and `낮` for `:light`, and `hanji draw` writes it once for each appearance
- **THEN** the document of the dark appearance holds `밤` and that of the light one `낮`

#### Scenario: An example returns something else

- **WHEN** the function of an example returns a string, or a list of two nodes, and `hanji check` runs
- **THEN** the check prints an error of the kind `type` that says that a node was expected and names the example

#### Scenario: The node fills the rectangle

- **WHEN** an example of 240 by 60 points returns a row without a size, with `:background "#dcdce2"`
- **THEN** the document is filled with that colour over its 240 by 60 CSS pixels

#### Scenario: An example of the user with a name of the default configuration

- **WHEN** the files of the user declare an example with the name of an example of the default configuration
- **THEN** loading ends without an error, and `hanji draw` writes that of the user under the name

### Requirement: The app builds no example

The app loads the forms that declare examples, with their checks, and calls the function of none and builds the window of none. `hanji check` and `hanji draw` build them.

#### Scenario: The running app and an example that fails

- **WHEN** the function of an example of the user ends with an error whenever it is called, the part `:window` fails with the view of a window example of the user, and the app loads the configuration
- **THEN** the configuration comes into force, and no notice is shown

#### Scenario: The running app does not call the function

- **WHEN** the function of an example of the user calls `(log-message "예시")`, and the app loads the configuration and shows the window
- **THEN** the log of the app does not hold `예시`

#### Scenario: The check and the drawing call the function

- **WHEN** the function of the example `줄` calls `(log-message "예시")`, and `hanji check` and then `hanji draw 줄` run
- **THEN** the standard error output of each holds `예시`

#### Scenario: The running app and a form that is wrong

- **WHEN** a file of the user declares an example without a height, and the app loads the configuration
- **THEN** the configuration does not come into force, and the notice gives the error of the kind `value` with its place

### Requirement: An example of the window is the part `:window` with a written view

`(define-window-example name view)` declares an example that is the part `:window` of the configuration in force for the command, with the parts that it places, those of the user where the user sets them, built with the view that the form gives. The name follows the rule of the name of `define-example`. The view is a table with any of the names of the requirement `The view is one table`, each tab of its `:tabs` is a table with any of the names of a tab, and its `:window` is a table with any of `:width`, from 480 to 10,000 points, `:height`, from 320 to 10,000 points, and `:focused`. A name that a table leaves out has this value:

| Name | Value |
| --- | --- |
| `:tabs` | no tab |
| `:selected` | the `:id` of the first tab, or `#f` without a tab |
| `:focus` | `:agent` |
| `:window` | `:width` 1,200, `:height` 800, `:focused` `#t`, each by itself |
| `:appearance` | `:light` |
| `:connection` | `:attached` |
| `:device` | `이 컴퓨터` |
| `:font-size` | the size of the option `:font-size` |
| of a tab: `:id` | the place of the tab in the list, counted from 1 |
| of a tab: `:name`, `:folder` | `탭` with that number, and `~/` |
| of a tab: `:condition` | `:running` |
| of a tab: `:status`, `:kind`, `:message` | `#f` |
| of a tab: `:seen`, `:drawer` | `#f` |

A name that the view does not have, a value outside what the requirement or this one allows for its name, two tabs with one `:id`, and a `:selected` that is the `:id` of no tab are errors of the kind `value` at the form.

#### Scenario: A window with three tabs

- **WHEN** a file holds `(define-window-example "창" (table :tabs (list (table :name "로그인") (table :name "결제" :status :blocked :kind :permission) (table :name "정산"))))`, and `hanji draw 창` runs with the default configuration below it
- **THEN** the document shows the agent list with the rows `로그인`, `결제` with `허락 필요`, and `정산`, the first of them as the shown tab, in a window of 1,200 by 800 points in the light appearance

#### Scenario: The parts of the user are the ones that are built

- **WHEN** the files of the user set the part `:agent-list` to a function that returns the text `내 목록` and declare a window example, and `hanji draw` writes it
- **THEN** the document shows `내 목록` in the place of the agent list

#### Scenario: Each name that the view gives reaches the parts

- **WHEN** the view of an example gives each name of the view, of its `:window` and of a tab a value other than the one of the table, the parts of the user show each value that they get as a text, and `hanji draw` writes the example
- **THEN** the document holds each given value

#### Scenario: Each name that the view leaves out

- **WHEN** the view of an example is `(table :tabs (list (table)))`, the parts of the user show each value that they get as a text, and `hanji draw` writes the example
- **THEN** the document holds each value of the table, with `1` as the `:id` and as `:selected`, and `탭 1` as the name

#### Scenario: A window with one of its sizes

- **WHEN** the view of an example holds `:window (table :width 480)`
- **THEN** the document is 480 by 800 points

#### Scenario: A view with a name that it does not have

- **WHEN** the table of the view holds `:colour :dark`, a tab of it holds `:state :done`, or its `:window` holds `:depth 3`
- **THEN** loading ends with an error of the kind `value` that names it

#### Scenario: A value that its name does not allow

- **WHEN** each name of the view, of its `:window` and of a tab is given, one in each file, a value that it does not allow, such as `:appearance :sepia`, `:status :waiting`, a `:width` of 479 or of 10,001, a `:height` of 319, a number as `:name`, or a string as `:drawer`
- **THEN** loading of each file ends with an error of the kind `value` at the form

#### Scenario: Two tabs of one number, and a shown tab that is not there

- **WHEN** the view holds two tabs with `:id 3`, or `:selected 9` without a tab of that `:id`
- **THEN** loading ends with an error of the kind `value` at the form

#### Scenario: A narrow dark window with an open drawer

- **WHEN** the view of an example holds `:appearance :dark`, `:window (table :width 480 :height 320)`, `:focus :drawer` and one tab with `:drawer #t`
- **THEN** the document is 480 by 320 points, in the dark colours, and holds the region of the drawer below that of the agent terminal

### Requirement: `hanji draw` writes an example as one document

`hanji draw [--appearance light|dark] <name> [folder]` reads the configuration of `~/.config/hanji/`, or of the folder that is given, as `hanji check` does, builds the example of that name, and writes one HTML document to the standard output. Without `--appearance` an example of a node is drawn light, and one of the window in the appearance of its view. With it, both are drawn in the appearance that it gives. The command opens no window, asks nothing of a holder or of a running app, runs no command of the configuration, and writes no file: the text of a `log-message` goes to the standard error output. It ends with 0 when the document was written, with 1 and nothing on the standard output when the configuration does not load, when no example has the name or when the example fails to build, and with 2 when it was called wrongly, which a call without a name is. An error names its place as that of `hanji check` does, and a name that no example has is answered with the nearest name.

#### Scenario: An example is drawn

- **WHEN** `hanji draw 줄 <folder>` runs, and the configuration of that folder declares the example `줄`
- **THEN** the standard output holds one document that begins with `<!DOCTYPE html>`, and the command ends with 0

#### Scenario: No folder is given

- **WHEN** `hanji draw 줄` runs, the configuration of `~/.config/hanji/` declares the example `줄`, and the present folder holds a folder named `줄` with another configuration
- **THEN** the document is that of the example `줄` of `~/.config/hanji/`

#### Scenario: A name without an example

- **WHEN** `hanji draw 줄임` runs, and the configuration declares `줄` and no `줄임`
- **THEN** the standard output is empty, the standard error output says that no example has the name `줄임` and names `줄`, and the command ends with 1

#### Scenario: An example that fails to build

- **WHEN** the function of the example `줄` reads a name that its table does not have, and `hanji draw 줄` runs
- **THEN** the standard output is empty, the error gives the file and the line of the fault, and the command ends with 1

#### Scenario: A configuration that does not load

- **WHEN** `init.scm` of the folder holds an unknown name, and `hanji draw 줄 <folder>` runs
- **THEN** the standard output is empty, the error is the one that `hanji check` prints for the folder, and the command ends with 1

#### Scenario: No appearance is given

- **WHEN** `hanji draw` writes, without `--appearance`, an example of a node whose text is the appearance that its function gets, and an example of the window whose view holds `:appearance :dark`
- **THEN** the first document holds `light`, and the second is drawn in the dark colours

#### Scenario: The appearance is given

- **WHEN** `hanji draw --appearance dark` writes that example of a node, and an example of the window whose view holds `:appearance :light`, and `hanji draw --appearance light` writes an example of the window whose view holds `:appearance :dark`
- **THEN** the first document holds `dark`, the second is drawn in the dark colours, and the third in the light colours

#### Scenario: A wrong call

- **WHEN** `hanji draw` runs without a name, or `hanji draw --appearance sepia 줄`, or `hanji draw --every 줄`, or `hanji draw --appearance dark -줄`, or `hanji draw 줄 folder more`
- **THEN** the command writes how it is called to the standard error output and ends with 2

#### Scenario: Nothing outside is touched

- **WHEN** `hanji draw 창` runs while the app and a holder run, and a node of the example has a command for a click
- **THEN** the holder gets no connection and no request from the app, the command of the node does not run, the app goes on running, and the folder of the configuration, the home folder with the log of the app, and the present folder hold the files that they held, unchanged

#### Scenario: Neither a holder nor an app runs

- **WHEN** `hanji draw 창` runs while no holder and no app run
- **THEN** the document is written, the command ends with 0, and no holder and no app was started

### Requirement: `hanji draw --list` lists the examples

`hanji draw --list [folder]` prints the name of each example of the configuration, one on a line, those of the default configuration first, each group in the order in which the files declare them, and ends with 0. An example of the user that takes the place of a default one stands at the place of the default one. Each line is a name that `hanji draw <name>` takes. When the configuration does not load, which is when a file is not read, a name is not known or the loading ends with an error, the command prints the error that `hanji check` prints, nothing on the standard output, and ends with 1.

#### Scenario: The list of a configuration of the user

- **WHEN** the files of the user declare the examples `내 줄` and then `내 창`, and `hanji draw --list` runs
- **THEN** the output holds the names of the default configuration in their order, then `내 줄` and `내 창`

#### Scenario: The list without a configuration of the user

- **WHEN** the folder holds no `init.scm`, and `hanji draw --list <folder>` runs
- **THEN** the output holds the names of the examples of the default configuration, and the command ends with 0

#### Scenario: An example of the user in the place of a default one

- **WHEN** the files of the user declare an example with the name of the third example of the default configuration, and then the example `내 줄`
- **THEN** the list has that name once, at the third place, and `내 줄` after the names of the default configuration

#### Scenario: Each line is drawn

- **WHEN** `hanji draw` runs once for each line of the output of `hanji draw --list`, with the line as the name
- **THEN** each run writes a document and ends with 0

#### Scenario: The list of a configuration that does not load

- **WHEN** `hanji draw --list <folder>` runs, one at a time, on a folder whose `init.scm` holds an unknown name, on one whose `init.scm` loads a file that is not there, and on one whose `init.scm` calls `(open-tab)` at its top
- **THEN** the standard output is empty, the error is the one that `hanji check` prints for the folder, and the command ends with 1

#### Scenario: The list of a configuration whose example fails to build

- **WHEN** the files of the user load, the function of their example `줄` reads a name that its table does not have, and `hanji draw --list` runs
- **THEN** the output holds `줄` among the names, and the command ends with 0

### Requirement: A document shows what the app would draw

The document shows the tree of the example with the layout that the app gives a tree, one point as one CSS pixel. Each node stands at the place and with the size that the layout gives it, with its background, its borders and its radius. A text has its string, its size, its weight and its colour, in the font of macOS for `:interface` and in the families of the option `:font-families` for `:terminal`. What the app cuts at the edge of a node is cut there, and a text that the app closes with an ellipsis closes with one. A `scroll` shows its children from the first: the document does not move a list to the row of the shown tab, as the app does, and it holds no child that lies wholly past the edge of the `scroll`, so nothing in it scrolls. A node with a `:hover-background` shows it while the pointer of the reader is over it. A node with a `:label` carries the label as its accessible name. A turning sign stands still. The body of the document has the width and the height of the example, no margin, and the `:background` of the terminal colours of the appearance, which is what the window shows behind a node without a background.

In an example of the window, the regions of the agent terminal and of the drawer are filled with that `:background` too, whatever `:background` the place has, and hold no text. They have the size that the layout gives them: the document does not round them to whole cells of the terminal font, as the app does.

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

### Requirement: A document loads nothing

A document is UTF-8 text, says so in itself, and has its styles in itself. It holds no script, no picture, no font, no frame and no address, so that a page that shows it loads no other file and runs nothing. Its title is the name of the example. Each string that comes from the configuration, which are the texts, the labels, the name of the example and the families of the fonts, stands in it as text or as a value, and never becomes markup or a rule of a style.

#### Scenario: A document is read for what it loads

- **WHEN** the document of each example of the default configuration is read
- **THEN** it holds none of the elements `script`, `img`, `picture`, `svg`, `canvas`, `video`, `audio`, `object`, `embed`, `iframe` and `link`, no attribute and no style that names a file or an address, and no rule that loads a font

#### Scenario: The document says its encoding

- **WHEN** the document of an example with the name `줄` and the text `결제` is read as bytes
- **THEN** the bytes are UTF-8, the document names that encoding before its title, and its title is `줄`

#### Scenario: A string with markup

- **WHEN** a text and a `:label` of an example hold `<script>alert(1)</script>` and `"><img src=x>`, and the name of the example holds `</title>`
- **THEN** the document shows these characters as text and holds them in the accessible name, and holds no `script` and no `img` element

#### Scenario: A family with markup

- **WHEN** the option `:font-families` holds the family `x</style><script>alert(1)</script>` and the family `x;} body {display:none`, and an example with a text in the font of the terminal is written
- **THEN** the document holds no `script` element, its style holds no rule beside those that the command writes, and the text is shown

### Requirement: The check builds each example

`hanji check` builds each example of the configuration in the light and then in the dark appearance, an example of the window too, whatever the appearance of its view. It prints the errors of the examples after those of the parts. Of an example it reports the first appearance in which it fails, with the name of the example, and goes on with the next example. The count of the nodes and the length of a string of an example have the limits of the tree of a part.

#### Scenario: An example that fails in the dark appearance

- **WHEN** the function of the example `줄` reads a colour that the dark look lacks, and `hanji check` runs
- **THEN** the check prints one error that names the example `줄` and the dark appearance, and ends with 1

#### Scenario: An example that fails in both appearances

- **WHEN** the function of the example `줄` fails whatever it gets, and `hanji check` runs
- **THEN** the check prints one error for the example, which names the light appearance

#### Scenario: A window example in the appearance that its view does not give

- **WHEN** the view of the example `창` holds `:appearance :light`, and the part `:window` fails with that view in the dark appearance alone and with no view of the check
- **THEN** the check prints an error that names the example `창` and the dark appearance, and ends with 1

#### Scenario: Two examples that fail

- **WHEN** the examples `줄` and `단추` both fail, and `hanji check` runs
- **THEN** the check prints an error for each

#### Scenario: A part and an example fail

- **WHEN** the part `:agent-list` fails with a view of the check, and the example `줄` fails
- **THEN** the check prints the error of the part and after it the error of the example

#### Scenario: An example of the window with a part that fails

- **WHEN** the part `:window` fails with the view of the example `창` and with no view of the check
- **THEN** the check prints an error that names the example `창`, and ends with 1

#### Scenario: An example over a limit of a tree

- **WHEN** the function of one example returns a tree of 10,001 nodes, and that of another a text whose string is one byte longer than 4 KiB
- **THEN** the check prints for each an error of the kind `value` that gives the limit and names the example
