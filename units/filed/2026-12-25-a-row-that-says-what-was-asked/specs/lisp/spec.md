# lisp

## MODIFIED Requirements

### Requirement: The view is one table

A part gets the view as its argument, and `(view)` gives it to a command. It holds:

| Name | Value |
| --- | --- |
| `:tabs` | a list of tabs in their order |
| `:selected` | the `:id` of the tab that the window shows, or `#f` without a tab |
| `:focus` | `:agent` or `:drawer`, the terminal that takes the keys |
| `:window` | a table with `:width` and `:height` in points and `:focused` |
| `:appearance` | `:light` or `:dark`, the appearance of macOS |
| `:connection` | `:attached` or `:lost`, the connection to the holder |
| `:device` | the name of the one computer whose holder the window shows, this computer or another device |
| `:font-size` | the size of the terminal font in points |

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

### Requirement: The check draws views that the user may not have yet

`hanji check` builds each part with these views: no tab, one tab, 64 tabs among which each `:condition`, each `:status`, each `:kind`, each value of `:seen`, a tab with and one without a `:message`, and a tab with a `:place` of 80 characters occur, a name of 1 KiB with Korean letters and emoji, an open drawer that has the keys, a window of 480 by 320 points, the dark appearance, and a lost connection. In the other views the agent terminal has the keys, the appearance is light, and the `:place` of each tab is `""`. Of each part it reports the first of these views that fails, and the error names that view.

#### Scenario: A part that fails without a tab

- **WHEN** a part calls `(car (get view :tabs))` without a test
- **THEN** the check ends with 1, and the error gives the call and says that the view has no tab

#### Scenario: A part that fails with one of the other views

- **WHEN** a part fails only with one tab, with 64 tabs, with the long name, with the open drawer, in the small window or with the lost connection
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
| of a tab: `:place` | `""` |
| of a tab: `:condition` | `:running` |
| of a tab: `:status`, `:kind`, `:message` | `#f` |
| of a tab: `:seen`, `:drawer` | `#f` |

A name that the view does not have, a value outside what the requirement or this one allows for its name, two tabs with one `:id`, and a `:selected` that is the `:id` of no tab are errors of the kind `value` at the form.

#### Scenario: A window with three tabs

- **WHEN** a file holds `(define-window-example "창" (table :tabs (list (table :name "로그인" :place "fix-login") (table :name "결제" :status :blocked :kind :permission) (table :name "정산"))))`, and `hanji draw 창` runs with the default configuration below it
- **THEN** the document shows the agent list with the rows `로그인` with `fix-login` under the name, `결제` with the mark `◆`, and `정산`, the first of them as the shown tab, in a window of 1,200 by 800 points in the light appearance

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

#### Scenario: A name or a height that the example does not allow

- **WHEN** a file declares, one in each file, a window example with an empty name, with a name of 81 characters, with a name that holds a line end, with a name that begins with `-`, and with a `:height` of 10,001
- **THEN** loading of each file ends with an error of the kind `value` at that argument or at the form

#### Scenario: A value that its name does not allow

- **WHEN** each name of the view, of its `:window` and of a tab is given, one in each file, a value that it does not allow, such as `:appearance :sepia`, `:status :waiting`, a `:width` of 479 or of 10,001, a `:height` of 319, a number as `:name`, `#f` as `:place`, or a string as `:drawer`
- **THEN** loading of each file ends with an error of the kind `value` at the form

#### Scenario: Two tabs of one number, and a shown tab that is not there

- **WHEN** the view holds two tabs with `:id 3`, or `:selected 9` without a tab of that `:id`
- **THEN** loading ends with an error of the kind `value` at the form

#### Scenario: A narrow dark window with an open drawer

- **WHEN** the view of an example holds `:appearance :dark`, `:window (table :width 480 :height 320)`, `:focus :drawer` and one tab with `:drawer #t`
- **THEN** the document is 480 by 320 points, in the dark colours, and holds the region of the drawer below that of the agent terminal
