# lisp

## RENAMED Requirements

- FROM: `### Requirement: Three parts describe the window`
- TO: `### Requirement: Five parts describe the window`

## ADDED Requirements

### Requirement: The app places the find bar and the settings

The app shows the part `:find-bar` over the terminal that is searched, as high as its node, while the find bar of the spec `finding` is open, and the part `:settings` in the place of the terminals while the settings of the spec `settings` are open. Apart from the check of a configuration it builds each only while it is shown.

#### Scenario: The user writes a find bar

- **WHEN** the files of the user define the part `:find-bar` alone, and the find bar is opened
- **THEN** that of the user stands over the terminal, as high as its node, and the rest of the window is that of the default configuration

#### Scenario: A window of the user and the settings

- **WHEN** the part `:window` of the user places the agent list at the right, and the user opens the settings
- **THEN** the settings stand where the terminals of that window were

#### Scenario: Neither of the two is open

- **WHEN** the name of a tab changes while neither the find bar nor the settings are open
- **THEN** neither the part `:find-bar` nor the part `:settings` is built

#### Scenario: One of the two is open

- **WHEN** the name of a tab changes while the find bar alone is open, and again while the settings alone are open
- **THEN** the first change builds the part `:find-bar` and not `:settings`, and the second `:settings` and not `:find-bar`

### Requirement: The part `:find-bar` gets a table of the search

The function of the part `:find-bar` takes the view and a table of the search.

| Name in the table of the search | Value |
| --- | --- |
| `:text` | the text of the field, a string |
| `:count` | the number of the matches, or `#f` with an empty field and while it is not known |
| `:place` | the place of the current match, counted from 1 for the newest, or `#f` without one |
| `:more` | `#t` when there are more matches than are counted |

#### Scenario: The table of a search

- **WHEN** the user types `error`, which stands three times in the output, and presses Enter once
- **THEN** the function of `:find-bar` gets a table with `:text` `"error"`, `:count` 3, `:place` 2 and `:more` `#f`

#### Scenario: The table of a search that found nothing, and of one that has not begun

- **WHEN** the user opens the find bar, and then types `zzz`, which the output does not hold
- **THEN** the function of `:find-bar` gets a table with `:text` `""`, `:count` `#f` and `:place` `#f`, and then one with `:text` `"zzz"`, `:count` 0 and `:place` `#f`

#### Scenario: The table of a search whose count is not known yet

- **WHEN** the user types `error`, and the holder has not yet sent the rows of the history
- **THEN** the function of `:find-bar` gets a table with `:text` `"error"`, `:count` `#f` and `:place` `#f`

#### Scenario: The table of a search with more matches than are counted

- **WHEN** the user types `e`, which stands 50,000 times in the output
- **THEN** the function of `:find-bar` gets a table with `:count` 10,000, `:place` 1 and `:more` `#t`

#### Scenario: The view of a find bar

- **WHEN** the part `:find-bar` of the user returns a row that holds, beside the place of the field, a text with the `:name` of the first of `:tabs` of its first argument, the first tab is named `결제`, and the find bar is opened
- **THEN** the find bar shows `결제`

### Requirement: The part `:settings` gets a table for each option

The function of the part `:settings` takes the view and a list with a table for each option that `set-options!` takes, in the order of its table.

| Name in the table of an option | Value |
| --- | --- |
| `:option` | the property of `set-options!` |
| `:value` | the value in force, which for a `:font-size` that can be chosen in the settings is the size that the window draws |
| `:set-in` | `#f` when the option can be chosen in the settings, the path in the folder of the configuration of the file of the user that sets it, or `:default-configuration` while the user told the app to use that one |
| `:refused` | `#t` for `:notifications` while macOS does not allow them, and else `#f` |

#### Scenario: The list of the options

- **WHEN** the user opens the settings, `init.scm` sets `:font-size` to 15 and loads `look/cursor.scm`, which sets `:cursor-shape` to `:bar`, and `settings.scm` sets `:opacity` to 0.9
- **THEN** the function of `:settings` gets a table for each property of `set-options!`, in the order of the table of that form, among them one with `:font-size`, 15 and `"init.scm"`, one with `:cursor-shape`, `:bar` and `"look/cursor.scm"`, and one with `:opacity`, 0.9 and `#f`

#### Scenario: The default configuration is chosen

- **WHEN** the user chose `기본 설정 사용` and opens the settings
- **THEN** each table holds the value of the default configuration and `:default-configuration` as `:set-in`

#### Scenario: macOS does not allow the notifications

- **WHEN** macOS does not allow the notifications, and the settings are open
- **THEN** `:refused` is `#t` in the table of `:notifications` and `#f` in each other

#### Scenario: macOS allows the notifications

- **WHEN** macOS allows the notifications, and the settings are open
- **THEN** `:refused` is `#f` in each table

#### Scenario: A key made the text larger

- **WHEN** the option `:font-size` is 14, and the user presses `cmd+=` twice and opens the settings
- **THEN** the table of `:font-size` holds 16 as its `:value`, and after a click on `크게` 17

#### Scenario: The view of the settings

- **WHEN** the part `:settings` of the user returns a text with the `:name` of the first of `:tabs` of its first argument, the first tab is named `결제`, and the settings are opened
- **THEN** the settings show `결제`

### Requirement: The find bar holds the place of its field once

The tree of the part `:find-bar` holds one text with `:find-field #t`, in whose rectangle the app draws the field with the size and the colour of that text. Another count is an error of the kind `value`. In another part and in the function of an example such a text shows its string.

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

### Requirement: A configuration is checked with the find bar and the settings as they open

Before a configuration comes into force, the part `:find-bar` is built with an empty field, and the part `:settings` with the settings that the configuration gives.

#### Scenario: A part that fails keeps the configuration out

- **WHEN** a file with a part `:settings` that fails with every argument, or with a part `:find-bar` that fails with an empty field, is saved while neither the settings nor the find bar are open
- **THEN** the configuration does not come into force, and the notice gives the place

#### Scenario: Settings that fail with an option of the same configuration

- **WHEN** 14 is the size in force, and the saved files set `:font-size` to 24 and a part `:settings` that fails with a size over 20 alone
- **THEN** the configuration does not come into force, and the notice gives the place

#### Scenario: A find bar that would fail with another search

- **WHEN** the part `:find-bar` of the saved files fails with a match alone
- **THEN** the configuration comes into force

### Requirement: `hanji check` builds the find bar and the settings with what they may get

`hanji check` builds the part `:find-bar` with each view and an empty field, and with one tab and the text `error` with a count that is not known yet, with no match, with the second of three matches, and with more matches than are counted. It builds the part `:settings` with each view and with every option free, and with one tab and every option set in `init.scm`, every option under `:default-configuration`, and the notifications refused. The error names the first of these with which the part fails.

#### Scenario: A find bar that fails without a match

- **WHEN** the part `:find-bar` of the user adds 1 to the `:place` without a test, and `hanji check` runs
- **THEN** the check ends with 1, and the error names the empty field

#### Scenario: Settings that fail when a file sets the options

- **WHEN** the part `:settings` of the user fails only when `:set-in` is a string, and `hanji check` runs
- **THEN** the check ends with 1, and the error says that every option is set in `init.scm`

#### Scenario: A part that fails with one of the other arguments

- **WHEN** a part `:find-bar` fails only with the text `error` and a count that is not known yet, only without a match, only with the second of three matches or only with more matches than are counted, or a part `:settings` fails only with every option free, only with every option under `:default-configuration` or only with the notifications refused, and `hanji check` runs
- **THEN** the check ends with 1, and the error names that argument

#### Scenario: A find bar or settings that fail with one view

- **WHEN** a part `:find-bar`, and in another configuration a part `:settings`, fails with one alone of the views that the requirement `The check draws views that the user may not have yet` names, each of them in turn, and `hanji check` runs
- **THEN** the check ends with 1 each time, and the error names that view

### Requirement: A secondary click names a command as a click does

`:on-secondary-click` holds a list of the name of a command and its arguments, which are data, with the same checks as `:on-click`. The spec `window` says when it runs.

#### Scenario: The command of a secondary click

- **WHEN** a row has `:on-secondary-click '(open-tab-menu 3)` and `:on-click '(select-tab 3)`, and the user makes a secondary click on it
- **THEN** `open-tab-menu` runs with 3, and `select-tab` does not run

#### Scenario: A command that does not exist, or that takes other arguments

- **WHEN** a part gives `:on-secondary-click` the name of no command, a command that takes no argument with one, or a `lambda`
- **THEN** its building ends with the error that `:on-click` gives there

### Requirement: `show-menu` offers commands in a menu of macOS

`(show-menu entries)` opens a menu of macOS and gives `#t` at once. The entries are a list of 1 to 64, each of them `:line`, a line between two items, or a list of the text of an item, a string, then the name of a command and its arguments. A choice runs that command as a click does. A menu that is left runs nothing. Another value as an entry is an error of the kind `type`, another count one of the kind `value`, and a command that does not exist or does not take the arguments the error that `:on-click` gives.

#### Scenario: An item is chosen

- **WHEN** a command calls `(show-menu (list (list "이름 바꾸기" 'rename-tab 3) :line (list "탭 닫기" 'close-tab 3)))`, and the user chooses `탭 닫기`
- **THEN** the menu held the two items with a line between them, and `close-tab` runs with 3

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

### Requirement: A menu and a panel close when a configuration comes into force

When a configuration comes into force, an open menu of `show-menu` or of `choose-font` and an open panel of `choose-folder` close, and no command runs for them.

#### Scenario: A file is saved under an open menu or panel

- **WHEN** a command opened a menu with `show-menu`, a menu of the fonts or a folder panel, and a configuration that a user saved meanwhile comes into force
- **THEN** the menu or the panel is closed, and neither a command of the old configuration nor one of the new runs for it

### Requirement: `open-find` opens the find bar

`(open-find)` opens the find bar and gives `#t`. While the settings are open, it closes them and opens the find bar over the terminal that had the keyboard before they were opened. Without a tab, also under open settings, it is refused with `no-tab-shown`.

#### Scenario: Another key opens the find bar

- **WHEN** a file binds `cmd+shift+f` to a command that calls `(open-find)`, and the user presses that key
- **THEN** the find bar opens, and the call gives `#t`

#### Scenario: There is no tab

- **WHEN** a command calls `(open-find)` in a window without a tab
- **THEN** the call gives a refusal with the reason `no-tab-shown`

#### Scenario: The settings are open beside a tab

- **WHEN** the drawer of the shown tab had the keyboard before the settings were opened, and a command calls `(open-find)`
- **THEN** the call gives `#t`, the settings are closed, and the find bar is open over the drawer

#### Scenario: The settings are open without a tab

- **WHEN** a command calls `(open-find)` while the settings are open in a window without a tab
- **THEN** the call gives a refusal with the reason `no-tab-shown`, and the settings stay open

### Requirement: `open-settings` and `close-settings` open and close the settings

`(open-settings)` opens the settings, and closes them when they are open. `(close-settings)` closes them. Each gives `#t`.

#### Scenario: Another key opens the settings over an open find bar

- **WHEN** a file binds `cmd+shift+s` to a command that calls `(open-settings)`, and the user presses that key while the find bar is open
- **THEN** the call gives `#t`, and the settings are open in place of the find bar

#### Scenario: The settings are open

- **WHEN** a command calls `(open-settings)` or `(close-settings)` while the settings are open
- **THEN** the call gives `#t`, and the terminals are shown

#### Scenario: The settings are closed already

- **WHEN** a command calls `(close-settings)` while the terminals are shown
- **THEN** the call gives `#t`, and the terminals are still shown

### Requirement: `used-folders` gives the folders used before

`(used-folders)` gives the folders that the spec `tabs` says the app keeps, as a list of strings, the last one first. While the window shows another computer it is refused with `other-computer`.

#### Scenario: The folders used before

- **WHEN** tabs were opened in `~/shop` and then in `~/blog`, and a command calls `(used-folders)`
- **THEN** the call gives `("~/blog" "~/shop")`

#### Scenario: The folders are asked for while the window shows another computer

- **WHEN** the window shows 회사 맥, and a command calls `(used-folders)`
- **THEN** the call gives a refusal with the reason `other-computer`

### Requirement: `choose-folder` lets the user choose a folder in the panel of macOS

`(choose-folder text 'command argument ...)` opens the folder panel with that text and gives `#t` at once. A choice runs the command with the arguments and, after them, the folder as a string, a folder in the home folder as one that starts with `~/` and the home folder itself as `~/`. When nothing is chosen, nothing runs. The name of a command that does not exist is the error that `:on-click` gives. While the window shows another computer it is refused with `other-computer`, and a panel that is open when the window changes to another computer closes, and the command does not run.

#### Scenario: A folder is chosen

- **WHEN** a command calls `(choose-folder "폴더를 골라 주세요" 'open-in "검토")`, and the user chooses `/Users/person/work` in the panel
- **THEN** the call gave `#t` before the choice, the panel showed `폴더를 골라 주세요`, and the command `open-in` runs with `"검토"` and `"~/work"`

#### Scenario: The home folder itself is chosen

- **WHEN** a command calls `(choose-folder "폴더를 골라 주세요" 'open-in)`, and the user chooses `/Users/person` in the panel
- **THEN** the command `open-in` runs with `"~/"`

#### Scenario: A folder outside the home folder is chosen

- **WHEN** a command calls `(choose-folder "폴더를 골라 주세요" 'open-in)`, and the user chooses `/usr/share` in the panel
- **THEN** the command `open-in` runs with `"/usr/share"`

#### Scenario: The panel is cancelled

- **WHEN** a command opened the panel, and the user cancels it
- **THEN** no command runs

#### Scenario: A folder is asked for while the window shows another computer

- **WHEN** the window shows 회사 맥, and a command calls `(choose-folder "폴더를 골라 주세요" 'open-in)`
- **THEN** the call gives a refusal with the reason `other-computer`, and no panel opens

#### Scenario: The window changes to another computer under an open panel

- **WHEN** a command opened the panel on this computer, and the window changes to 회사 맥
- **THEN** the panel is closed, and the command `open-in` does not run

#### Scenario: A folder is asked for with a command that does not exist

- **WHEN** a command calls `(choose-folder "폴더를 골라 주세요" 'opne-in)`, and only `open-in` is a command
- **THEN** the command ends with an error that names `open-in`, and no panel opens

### Requirement: `choose-font` lets the user choose a font of one width in a menu

`(choose-font 'command argument ...)` opens a menu of the installed font families whose letters all have one width and gives `#t` at once. A choice runs the command with the arguments and, after them, the family as a string. When nothing is chosen, nothing runs. The name of a command that does not exist is the error that `:on-click` gives.

#### Scenario: A font is chosen

- **WHEN** a command calls `(choose-font 'use-font "본문")`, and the user chooses `Monaco`
- **THEN** the call gave `#t` before the choice, the menu held `Menlo` and `Monaco` and not `Helvetica`, and the command `use-font` runs with `"본문"` and `"Monaco"`

#### Scenario: A font is asked for with a command that does not exist

- **WHEN** a command calls `(choose-font 'use-fnt)`, and only `use-font` is a command
- **THEN** the command ends with an error that names `use-font`, and no menu opens

#### Scenario: The menu of the fonts is left

- **WHEN** a command opened the menu of the fonts, and the user leaves it
- **THEN** no command runs

### Requirement: `save-option` keeps a value for the settings

`(save-option name value)` writes the value of an option into `settings.scm`, as the spec `settings` says, and gives `#t`. A name or a value that `set-options!` does not take is the error that it gives there. The operation is refused with `set-in-a-file` when another file of the user sets the option, with `default-configuration` while the user told the app to use that one, with `not-saved` when the file or its folder cannot be written, and with `not-read` when the file may not be read or holds something other than one `set-options!` form with written values, such as a call in the place of a value. While a file of the user fails to load, the value is written and the call gives `#t`. The configuration in force stays, as the requirement `A failing configuration at a reload leaves the one in force` says, and the value comes into force when the files load again.

#### Scenario: A value is saved

- **WHEN** a command calls `(save-option :font-size 16)`, and no file of the user sets that option
- **THEN** the call gives `#t`, and `settings.scm` holds `(set-options! :font-size 16)`

#### Scenario: A value that the option does not take

- **WHEN** commands call `(save-option :font-size 5)` and `(save-option :font-sise 16)`
- **THEN** each command ends with the error that `set-options!` gives for it, and `settings.scm` is as before

#### Scenario: Each refusal

- **WHEN** a command calls `(save-option :font-size 16)` while `init.scm` sets that option, while `기본 설정 사용` has its check mark, while the disk has no room for the file, and while the folder cannot be written to
- **THEN** the calls give refusals with the reasons `set-in-a-file`, `default-configuration`, `not-saved` and `not-saved`, and no file changes

#### Scenario: The file of the settings cannot be read

- **WHEN** a command calls `(save-option :font-size 16)` while `settings.scm` may not be read, while it holds a `bind-key` form, and while it holds `(set-options! :opacity (/ 9 10))`
- **THEN** each call gives a refusal with the reason `not-read`, and the file has the bytes that it had

#### Scenario: A value is saved while a file fails to load

- **WHEN** the size 14 is in force, the user saved an `init.scm` with a `)` missing, a command calls `(save-option :font-size 16)`, and the user then puts the `)` in its place
- **THEN** the call gives `#t` and `settings.scm` holds `(set-options! :font-size 16)`, while the terminals are drawn at 14 points, and they are drawn at 16 points after `init.scm` was put right

### Requirement: `edit-configuration` opens `init.scm` in an app

`(edit-configuration)` opens `init.scm` in the app that macOS opens plain text with, and gives `#t`. It makes first what is missing, as the spec `settings` says, and is refused with `not-saved` when that cannot be made.

#### Scenario: A key of the user opens the file

- **WHEN** a file binds a key to a command that calls `(edit-configuration)`, and the user presses it
- **THEN** the call gives `#t`, and the app for plain text is asked to open `~/.config/hanji/init.scm`

#### Scenario: The file is not there yet

- **WHEN** a command calls `(edit-configuration)`, and the folder of the configuration is missing
- **THEN** the folder and what the spec `settings` puts into it are made, and then the app for plain text is asked to open `~/.config/hanji/init.scm`

#### Scenario: The folder for the file cannot be made

- **WHEN** a command calls `(edit-configuration)`, the folder of the configuration is missing, and the user may not write to `~/.config`
- **THEN** the call gives a refusal with the reason `not-saved`, and no app is asked to open a file

### Requirement: `open-tab-in-configuration` opens a tab in the folder of the configuration

`(open-tab-in-configuration)` opens a tab in the folder of the configuration, with the start command and the resume command of the options, and gives its `:id`. It makes first what is missing, as the spec `settings` says, and is refused with `not-saved` when that cannot be made. While the window shows another computer it is refused with `other-computer`.

#### Scenario: A key of the user opens the tab

- **WHEN** a file binds a key to a command that calls `(open-tab-in-configuration)`, and the user presses it
- **THEN** the holder is asked for a tab with the folder `~/.config/hanji`, the start command and the resume command of the options, and the call gives the `:id` of that tab

#### Scenario: The folder is not there yet

- **WHEN** a command calls `(open-tab-in-configuration)`, and the folder of the configuration is missing
- **THEN** the folder and what the spec `settings` puts into it are made, and then the holder is asked for the tab

#### Scenario: The folder for the tab cannot be made

- **WHEN** a command calls `(open-tab-in-configuration)`, the folder of the configuration is missing, and the user may not write to `~/.config`
- **THEN** the call gives a refusal with the reason `not-saved`, and no tab is asked for

#### Scenario: The tab is asked for while the window shows another computer

- **WHEN** the window shows 회사 맥, and a command calls `(open-tab-in-configuration)`
- **THEN** the call gives a refusal with the reason `other-computer`, and no tab is asked for

## MODIFIED Requirements

### Requirement: Operations on the app act on this window only

These operations change what this window shows and ask the holder for no change of the tabs. Each gives `#t` or a refusal.

| Operation | Does |
| --- | --- |
| `(select-tab id)` | shows a tab |
| `(focus terminal)` | gives the keys to `:agent` or `:drawer` of the shown tab, and is refused with `drawer-closed` when the drawer is closed |
| `(copy)`, `(paste)` | what the spec `window` says of the clipboard |
| `(scroll-by rows)`, `(scroll-to place)` | moves the shown rows of the terminal with the focus, by a count or to `:start` or `:end`. A positive count moves towards `:end`, a negative one towards `:start` |
| `(set-font-size! size)` | sets the size of the terminal font from 6 to 72 points until the app ends, the option changes or a `:font-size` that `save-option` wrote comes into force |
| `(edit-name id)` | makes the name of a tab editable, as the spec `tabs` says, in the place of the text with `:name-of` that tab. Without such a text in the window it is refused with `no-name-shown` |
| `(close-window)` | closes the window |
| `(reload-configuration)` | reads the configuration again after the command has ended |

#### Scenario: Another viewer shows another tab

- **WHEN** a command calls `(select-tab 2)` while a second viewer of the same holder shows tab 1
- **THEN** this window shows tab 2, and the second viewer still shows tab 1

#### Scenario: The drawer is closed

- **WHEN** a command calls `(focus :drawer)` while the drawer is closed
- **THEN** the call gives a refusal with the reason `drawer-closed`, and the focus stays

#### Scenario: The keys are given to each terminal

- **WHEN** the drawer is open, and a command calls `(focus :drawer)` and a later one `(focus :agent)`
- **THEN** each call gives `#t`, and the next key goes to the drawer after the first and to the agent terminal after the second

#### Scenario: The holder is asked for no change

- **WHEN** each operation of the table is called where it is not refused
- **THEN** each gives `#t`, and the holder gets no request to open, close, move or name a tab or to open or close a drawer

#### Scenario: A name is edited in a list of the user

- **WHEN** the agent list of the user holds `(text :name-of 3 "review")`, and a command calls `(edit-name 3)`
- **THEN** the field to edit the name stands in the place of that text

#### Scenario: No text shows the name

- **WHEN** a command calls `(edit-name 3)` and no text of the window has `:name-of` 3
- **THEN** the call gives a refusal with the reason `no-name-shown`

#### Scenario: Text is copied and pasted

- **WHEN** a command calls `(copy)` while `ls` is selected in the terminal with the focus, and another command then calls `(paste)`
- **THEN** the clipboard holds `ls`, and the program of that terminal gets `ls` as a paste

#### Scenario: The rows are moved to an end

- **WHEN** a command calls `(scroll-to :start)`, and a later one `(scroll-to :end)`
- **THEN** the terminal with the focus shows the first rows of its history, and after the second command its last rows

#### Scenario: The rows are moved by a count

- **WHEN** the terminal with the focus shows its last rows, and a command calls `(scroll-by -5)` and a later one `(scroll-by 2)`
- **THEN** the terminal shows rows that lie 5 rows further back, and after the second command 3 rows further back

#### Scenario: The app ends after the size of the font was set

- **WHEN** a command calls `(set-font-size! 16)`, and the app is quit and started again
- **THEN** the terminals are drawn at the size of the option

#### Scenario: The size of the font is set

- **WHEN** a command calls `(set-font-size! 16)`, and later a configuration with another `:font-size` than before comes into force
- **THEN** the terminals of this window are drawn at 16 points, and after that at the size of the option

#### Scenario: The size that the option has already is chosen

- **WHEN** `settings.scm` holds the size 16, a command calls `(set-font-size! 15)`, and a later one `(save-option :font-size 16)`
- **THEN** the terminals of this window are drawn at 15 points, and after the second command at 16 points

#### Scenario: A command closes the window

- **WHEN** a command calls `(close-window)` while an agent works
- **THEN** the window is closed, and the agent works on

#### Scenario: A command reads the configuration again

- **WHEN** a command calls `(reload-configuration)` and then `(name-tab 3 "review")`
- **THEN** the tab is named first, and the configuration is read after the command has ended

### Requirement: A refusal that a command ends with is shown

When the result of a command is a refusal, a notice gives the text that the spec `tabs` or the spec `settings` has for that operation and reason, or else a sentence of this spec with the reason. For `needs-confirmation`, whose question is open, and for `disconnected`, which the window shows by itself, there is no notice. A refusal that is not the result of the command is in the log alone.

#### Scenario: The holder refuses a new tab

- **WHEN** the last form of `new-tab` is `(open-tab)`, and the holder answers `too-many-tabs`
- **THEN** a notice shows the text that the spec `tabs` has for `too-many-tabs`

#### Scenario: The app refuses to keep a value

- **WHEN** the last form of a command is `(save-option :font-size 16)`, and the file cannot be written
- **THEN** a notice shows the text that the spec `settings` has for a value that cannot be kept

#### Scenario: The app cannot read the file of the settings

- **WHEN** the last form of a command is `(save-option :font-size 16)`, and `settings.scm` may not be read or holds a `bind-key` form
- **THEN** a notice shows the text that the spec `settings` has for a `settings.scm` that holds something else

#### Scenario: The app refuses for another computer

- **WHEN** the window shows 회사 맥, the last form of one command is `(used-folders)`, and that of another is `(open-tab-in-configuration)`
- **THEN** a notice shows for the first the text of the spec `tabs` for the folders of another computer, and for the second that of the spec `settings` for the agent

#### Scenario: A reason without a text

- **WHEN** a command ends with a refusal of the reason `drawer-closed`
- **THEN** a notice shows `명령이 거절됐어요` and `drawer-closed`

#### Scenario: The user is asked

- **WHEN** a command ends with a refusal of the reason `needs-confirmation`
- **THEN** the question is open, and no notice appears

#### Scenario: The holder is not reached

- **WHEN** a command ends with a refusal of the reason `disconnected`
- **THEN** no notice appears for that command

#### Scenario: The command handled it

- **WHEN** a command tests the refusal and ends with another value
- **THEN** no notice appears

#### Scenario: A refusal before the end of the command

- **WHEN** a command calls `(open-tab :folder "~/a")` and then `(open-tab :folder "~/b")`, tests neither result, and the holder refuses the first and accepts the second
- **THEN** no notice appears, and the log has a line with the refusal of the first

### Requirement: The Lisp reaches nothing but the operations

No name of the language or of the app reads or writes a file, opens a connection, starts a program, reads a variable of the environment, reads a clock or gives a random number. The exceptions are:

- `load`, which reads the files of the configuration;
- `open-tab`, `open-drawer` and `open-tab-in-configuration`, which ask the holder to start a program in a terminal;
- `select-tab` and `close-tab`, after which the app asks the holder to start the agent of the tab that the window then shows when that tab is `off`, as the spec `tabs` says;
- `send-text` and `paste`, which give input to the program of a terminal, so that a shell runs the commands in it;
- `log-message`, which writes to the log;
- `save-option`, `edit-configuration` and `open-tab-in-configuration`, which write the files that the spec `settings` names, into the folder of the configuration;
- `edit-configuration`, which has macOS open `init.scm` in an app;
- `used-folders`, which gives folders that the app read from a file of its own, and `choose-folder` and `choose-font`, which give what the user chose among the folders and the fonts of the computer.

When an operation shows another tab of this computer, the app keeps the number of that tab in a file of its own, because it shows again the tab it showed last, as the spec `tabs` says. When one opens a tab of this computer, the app keeps the folder in another such file, as that spec says too.

#### Scenario: The names are listed

- **WHEN** the list of all names of `hanji names` is compared with the names in this spec
- **THEN** the two hold the same names

#### Scenario: What the names reach

- **WHEN** each name of the language and of the app is called with accepted arguments, with a holder of the tests
- **THEN** the app opens no file but those of the configuration, their copy, the files that the spec `settings` has it write, the log, the one in which it keeps the tab that it showed last and the one with the folders used before, opens no connection to another computer and none to a program of this computer but the holder, and starts no program
- **AND** the holder gets input for a terminal from `send-text` and `paste` alone, and macOS is asked to open a file by `edit-configuration` alone

#### Scenario: The environment, the time and chance change no result

- **WHEN** each name of the language and of the app is called with the same arguments in two runs of the app, which have different variables in their environment and start at different times, with the same holder of the tests and the same files of the app
- **THEN** each call gives the same in both runs

#### Scenario: The names after which the holder starts a program

- **WHEN** a command calls `(select-tab 3)` for a tab that is `off`, another closes the shown tab, after which the window shows the tab 4, which is `off` too, and each other name of the app is called while the agent of the shown tab runs
- **THEN** the holder is asked to start the agent of the tab 3 and that of the tab 4, and apart from these a program for `open-tab`, `open-drawer` and `open-tab-in-configuration` alone

#### Scenario: The number of the shown tab is kept

- **WHEN** a command calls `(select-tab 2)` while the window shows this computer, and another calls `(select-tab 3)` while it shows `회사 맥`
- **THEN** the file in which the app keeps the tab that it showed last holds 2 after the first command and after the second

#### Scenario: The folder of an opened tab is kept

- **WHEN** a command calls `(open-tab :folder "~/shop")` while the window shows this computer, and another calls `(open-tab :folder "~/blog")` while it shows `회사 맥`
- **THEN** the file in which the app keeps the folders used before holds `~/shop` and not `~/blog`

#### Scenario: What is given of the folders and the fonts of the computer

- **WHEN** commands call `(choose-folder "폴더를 골라 주세요" 'open-in)` and `(choose-font 'use-font)`, and the user chooses `/Users/person/work` in the panel and `Monaco` in the menu
- **THEN** `open-in` gets `"~/work"` and `use-font` gets `"Monaco"`, and neither the calls nor the two commands get another folder or font of the computer

### Requirement: A refusal is a value with a reason

An operation that the holder or the app refuses gives a refusal. `(refused? x)` tells it from other values, and `(refusal-reason x)` gives its reason as a symbol. The reasons are the results of the specs `tabs` and `holder`, and nine of the app: `disconnected` when the holder is not reached, `drawer-closed`, `no-name-shown`, `no-tab-shown`, `other-computer`, `set-in-a-file`, `default-configuration`, `not-saved` and `not-read`.

#### Scenario: A command handles a refusal

- **WHEN** the holder refuses a new tab, and the command tests the result with `refused?`
- **THEN** the command goes on with the branch that it wrote for this

#### Scenario: A command tests a result that is no refusal

- **WHEN** the holder accepts a new tab, and the command tests the result with `refused?`
- **THEN** the command goes on with the branch that it wrote for an opened tab

#### Scenario: Reasons of the holder and of the app

- **WHEN** commands call `refusal-reason` on the refusal of `(open-tab)` with too many tabs, of `(focus :drawer)` with a closed drawer, of `(edit-name 3)` without a text of that name, of `(open-find)` without a tab, of `(used-folders)` while the window shows 회사 맥, and of `(save-option :font-size 16)` while `init.scm` sets that option, while `기본 설정 사용` has its check mark, while the folder cannot be written to and while `settings.scm` may not be read
- **THEN** the calls give `too-many-tabs`, `drawer-closed`, `no-name-shown`, `no-tab-shown`, `other-computer`, `set-in-a-file`, `default-configuration`, `not-saved` and `not-read`

#### Scenario: The connection is lost

- **WHEN** a command calls `(open-tab)` while `:connection` is `:lost`
- **THEN** the call gives a refusal with the reason `disconnected` at once

### Requirement: Options set what is not drawn by a part

`(set-options! ...)` takes these properties. A property that it does not know, and a value outside the range, is an error at that property.

| Property | Value |
| --- | --- |
| `:new-tab-folder` | a string, an absolute path or one that starts with `~/`, the home folder on the computer of the holder |
| `:new-tab-command` | the start command of a new tab, a list of strings with the program and its arguments, 1,024 arguments at most; more are an error of the kind `value` that gives the limit, for the resume command and for the commands of `open-tab` too |
| `:new-tab-resume-command` | the resume command of a new tab, such a list with `{session}` where the session goes, or `#f` for none |
| `:start-agents` | `:when-shown` or `:at-once`, when the agents of the tabs that are `off` start, as the spec `tabs` says |
| `:notifications` | `#t` or `#f`, whether a tab calls for the person outside the window, as the spec `attention` says |
| `:font-families` | a list of strings, the fonts of the terminals in the order in which a letter is looked for |
| `:font-size` | a number from 6 to 72, in points |
| `:light-colors`, `:dark-colors` | a table with any of `:foreground`, `:background`, `:cursor`, `:selection` and `:palette`, a list of 16 colours |
| `:opacity` | a number from 0.2 to 1, of the default background |
| `:cursor-shape` | `:block`, `:bar` or `:underline`, while a program sets none |
| `:cursor-blink`, `:copy-on-select` | `#t` or `#f` |
| `:option-key` | `:alt`, or `:characters` for the characters that macOS gives |

`(claude-command)` and `(claude-resume-command)` give the two commands that hanji ships for Claude Code, whose work is in the spec `tabs`. The default configuration sets `:notifications` to `#t`.

#### Scenario: The folder and the command of a new tab

- **WHEN** a file holds `(set-options! :new-tab-folder "~/work" :new-tab-command '("claude"))` and a tab is opened without properties
- **THEN** the holder is asked for a tab with the folder `~/work` and the program `claude` without arguments

#### Scenario: The commands for Claude Code by their names

- **WHEN** a file sets `:new-tab-command` to `(claude-command)` and `:new-tab-resume-command` to `(claude-resume-command)`
- **THEN** a new tab has the start command and the resume command that hanji ships for Claude Code

#### Scenario: A property that does not exist

- **WHEN** a file holds `(set-options! :font-sise 14)`
- **THEN** loading ends with an error at `:font-sise`

#### Scenario: A value that is not among those of the option

- **WHEN** a file holds `(set-options! :start-agents #t)`
- **THEN** loading ends with an error at that value that names `:when-shown` and `:at-once`

#### Scenario: A command written as one string

- **WHEN** a file holds `(set-options! :new-tab-command "claude --resume")`
- **THEN** loading ends with an error that says that a list of strings is expected and shows `'("claude" "--resume")`

#### Scenario: A command with more arguments than the holder takes

- **WHEN** a file sets `:new-tab-command` or `:new-tab-resume-command` to a program with 1,025 arguments, or a command calls `open-tab` with such a command
- **THEN** it ends with an error of the kind `value` that gives 1,024, no tab is asked for, and a program with 1,024 arguments is taken

#### Scenario: A value that each of the other options refuses

- **WHEN** a file sets `:new-tab-folder` to `"work"`, `:new-tab-resume-command` to `"claude"`, `:notifications` to `:done`, `:font-families` to `"Menlo"`, `:font-size` to 5, `:light-colors` to a table with `:text`, `:dark-colors` to one whose `:palette` holds 15 colours, `:opacity` to 0.1, `:cursor-shape` to `:box`, `:cursor-blink` or `:copy-on-select` to 1, or `:option-key` to `:meta`
- **THEN** loading ends with an error at that value that gives what the option takes

#### Scenario: The ends of the size and of the opacity

- **WHEN** files set `:font-size` to 6, 72 and 73, and `:opacity` to 0.2, 1 and 1.1, one in each file
- **THEN** 6, 72, 0.2 and 1 are taken, and loading ends for 73 and for 1.1 with an error at that value that gives what the option takes

#### Scenario: A table with some of the colours

- **WHEN** a file sets `:dark-colors` to a table with `:foreground` and `:cursor` alone, and macOS is dark
- **THEN** the configuration comes into force, and the text and the cursor of the terminals have these two colours

#### Scenario: The home folder of another computer

- **WHEN** a file sets `:new-tab-folder` to `"~/work"`, the window shows 회사 맥, on which the home folder of the user has another path than on this computer, and a tab is opened without properties
- **THEN** the tab opens in the folder `work` of the home folder on 회사 맥

#### Scenario: An absolute folder and a resume command of the user

- **WHEN** a file holds `(set-options! :new-tab-folder "/usr/share" :new-tab-command '("codex") :new-tab-resume-command '("codex" "resume" "{session}"))` and a tab is opened without properties, and another file sets the resume command to `#f`
- **THEN** the holder is asked for a tab with that folder and these two commands, and with the other file for one without a resume command

#### Scenario: When the agents start

- **WHEN** the app starts with three tabs that are `off`, once with `:start-agents` `:when-shown` and once with `:at-once`
- **THEN** the agent of the shown tab alone starts the first time, and all three the second time

#### Scenario: The look of the terminals

- **WHEN** a file sets `:font-families` to `'("Hack" "Menlo")`, both of which are installed, `:font-size` to 16, `:opacity` to 0.8, and in the colours for the present appearance all five entries
- **THEN** the terminals are drawn in Hack at 16 points, a letter that Hack lacks and Menlo has is drawn in Menlo, and the default background is drawn at 0.8
- **AND** the text, the background, the cursor, the selection and the 16 named colours are those of the table

#### Scenario: The cursor, the copy and the Option key

- **WHEN** a file sets `:cursor-shape` to `:bar`, `:cursor-blink` to `#t`, `:copy-on-select` to `#f` and `:option-key` to `:characters`
- **THEN** the cursor of a program that sets none is a bar that blinks, the end of a selection leaves the clipboard as it was, and Option with a letter types the character that macOS gives

#### Scenario: The other values of the cursor, the copy and the Option key

- **WHEN** a file sets `:cursor-shape` to `:block` or `:underline`, `:cursor-blink` to `#f`, `:copy-on-select` to `#t` and `:option-key` to `:alt`
- **THEN** the cursor of a program that sets none has that shape and does not blink, the end of a selection copies it, and Option with a letter is sent as that letter with Alt

#### Scenario: The calling of a tab

- **WHEN** a tab begins to wait while another app is in front, once without a configuration of the user and once with a file that sets `:notifications` to `#f`
- **THEN** the tab calls the first time, as the spec `attention` says, and not the second time

#### Scenario: A program sets the shape of its cursor

- **WHEN** a file sets `:cursor-shape` to `:underline`, and a program sets a bar
- **THEN** the cursor of that program is a bar

### Requirement: Five parts describe the window

`(define-part name function)` sets the part `:window`, `:tab-bar`, `:agent-list`, `:find-bar` or `:settings`. The function takes the view, and that of the last two a second argument, and returns one node. The part `:window` places the tab bar and the agent list with `(tab-bar)` and `(agent-list)`, and a part of these two that it does not place is not shown and, once the configuration is in force, not built. So a part `:tab-bar` of the user is shown only with a part `:window` of the user that places `(tab-bar)`, because the default window places none. The app itself places the last two, as the requirement `The app places the find bar and the settings` says. Another name is an error of the kind `value`.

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
| `:width`, `:height` | points from 0 to 10,000, or `(percent n)` with `n` from 0 to 100, of the space inside the padding of the node around it | all |
| `:grow` | a number from 0 to 100, the share of the space that is left over | all |
| `:background` | a colour | all |
| `:border`, `:border-top`, `:border-bottom`, `:border-left`, `:border-right` | a colour, a line of one point that takes no room | all |
| `:padding`, `:gap` | points from 0 to 1,000 | `row`, `column`, `scroll` |
| `:align` | `:start`, `:center`, `:end` or `:stretch`, across the direction of the children | `row`, `column`, `scroll` |
| `:radius` | points from 0 to 1,000 | `row`, `column` |
| `:on-click`, `:on-double-click`, `:on-secondary-click` | a command with its arguments | `row`, `column`, `text` |
| `:moves-tab` | the `:id` of the tab that is moved when the node is dragged, as the spec `window` says | `row`, `column`, `text` |
| `:hover-background` | a colour | `row`, `column`, `text` |
| `:label` | the text that VoiceOver reads | `row`, `column`, `text`, `turning-sign` |
| `:color` | a colour | `text`, `turning-sign` |
| `:size` | points from 6 to 72 | `text`, `turning-sign` |
| `:weight` | `:regular` or `:bold` | `text` |
| `:font` | `:interface`, the font of macOS, or `:terminal` | `text` |
| `:name-of` | the `:id` of the tab whose name the text shows | `text` |
| `:find-field` | `#t` for the text in whose place the field of the find bar stands, or `#f` | `text` |

A `(percent n)` in a node that has the size of its children in that direction counts as no size, as the spec `window` says. A text without `:color` has the `:foreground` of the present appearance, without `:size` 13 points, and without `:weight` and `:font` the regular font of macOS.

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

#### Scenario: A percentage inside a padding

- **WHEN** a row of 1,000 points has `:padding 100` and holds a node with `:width (percent 50)`
- **THEN** the node is 400 points wide

#### Scenario: A percentage in a row without a width

- **WHEN** a row of 1,000 points holds a row without a `:width` and a `:grow`, whose one child has `:width (percent 50)` and holds a node of 100 points
- **THEN** the child and the row around it are 100 points wide

#### Scenario: A line takes no room

- **WHEN** two rows of 100 points, one with `:border "#ff0000"` and one with `:border-left "#ff0000"`, each hold a node with `:grow 1`
- **THEN** each node begins at the left edge of its row and is 100 points wide

#### Scenario: Children across the direction

- **WHEN** four rows of 40 points of height, with `:align` `:start`, `:center`, `:end` and `:stretch`, each hold a node that would be 20 points high
- **THEN** the node lies at the top, in the middle and at the bottom, and in the fourth row it is 40 points high

#### Scenario: The look of a text

- **WHEN** a part returns `(text :size 20 :color "#ff0000" :font :terminal "a")` and `(text :weight :regular :font :interface "a")`
- **THEN** the first is drawn red at 20 points in the font of the terminals, and the second in the regular font of macOS

#### Scenario: A text without properties in the dark appearance

- **WHEN** a part returns `(text "a")`, the `:foreground` is `"#010101"` in `:light-colors` and `"#eeeeee"` in `:dark-colors`, and macOS is dark
- **THEN** the text is drawn in `#eeeeee` at 13 points in the regular font of macOS

#### Scenario: A node that is used

- **WHEN** a row has `:label "검색"`, `:hover-background "#222222"`, `:on-click '(new-tab)` and `:on-double-click '(rename-tab 3)`, and a text in it has `:name-of 3`
- **THEN** VoiceOver reads `검색`, the row has that background while the pointer is over it, a click runs `new-tab` and a second click at once `rename-tab` with 3, and the name of the tab 3 is edited in the place of the text

#### Scenario: The other nodes that are used

- **WHEN** a `column` and a `text` each have `:label "검색"`, `:hover-background "#222222"`, `:on-click '(new-tab)` and `:on-double-click '(rename-tab 3)`, and a `turning-sign` has `:label "작업 중"`
- **THEN** VoiceOver reads `검색` for each of the first two and `작업 중` for the sign, and each of the two has that background while the pointer is over it, runs `new-tab` at a click and `rename-tab` with 3 at a second click at once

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

- **WHEN** a part calls `(scroll :radius 4)`, `(scroll :on-click '(new-tab))`, `(scroll :moves-tab 3)`, `(row :find-field #t)`, `(row :color "#ffffff")` or `(turning-sign :weight :bold)`
- **THEN** the error stands at that call, names the property, and lists the properties of that kind of node

#### Scenario: A value that each of the other properties refuses

- **WHEN** a part gives a node `:width -1`, `:height 10001`, `:width (percent 101)`, `:grow 101`, `:padding 1001`, `:gap -1`, `:radius 1001`, `:align :left`, `:weight :heavy`, `:font :serif`, `:moves-tab "결제"` or `:find-field 1`
- **THEN** its building ends with an error of the kind `value` at that call that gives what the property takes

#### Scenario: A value that looks like a node

- **WHEN** a part returns `(table :kind :row)` or `'(row "claude")`
- **THEN** its building ends with an error of the kind `type` that says that a node was expected

#### Scenario: A kind of node that does not exist

- **WHEN** a part calls `(button "new")`
- **THEN** loading ends with an error of the kind `unknown-name` at `button`

#### Scenario: A terminal in the tab bar

- **WHEN** the part `:tab-bar` calls `(agent-terminal)`, `(drawer)`, `(tab-bar)` or `(agent-list)`
- **THEN** its building ends with an error of the kind `not-allowed-here`

### Requirement: The configuration starts at `init.scm`

The app reads `~/.config/hanji/init.scm` and the files that it loads, then `settings.scm` of that folder, which the spec `settings` describes, as if `init.scm` loaded it on its last line, and no other file of the folder. Without the folder, or without both files, the default configuration is in force, and no failure is shown.

#### Scenario: A user without a configuration

- **WHEN** the folder does not exist and the app starts
- **THEN** the default configuration is in force, no notice is shown, and the folder is not made

#### Scenario: `init.scm` is deleted while the app runs

- **WHEN** the user deletes `init.scm`, and the folder holds no `settings.scm`
- **THEN** the default configuration comes into force, and no notice is shown

#### Scenario: A file that is not loaded

- **WHEN** the folder holds `old.scm`, which no file loads, with an error in it
- **THEN** the configuration works

#### Scenario: `init.scm` cannot be read

- **WHEN** `init.scm` exists and the user has no permission to read it
- **THEN** it is a failing configuration, and the notice names the file

#### Scenario: `settings.scm` alone

- **WHEN** the folder holds `settings.scm` with `(set-options! :font-size 16)` and no `init.scm`
- **THEN** the terminals are drawn at 16 points, and every other option is that of the default configuration

#### Scenario: `settings.scm` after `init.scm`

- **WHEN** `init.scm` ends with `(define text-size 16)`, and `settings.scm` holds `(set-options! :font-size text-size)`
- **THEN** the terminals are drawn at 16 points, and what `init.scm` sets is in force too

#### Scenario: `init.scm` loads `settings.scm` itself

- **WHEN** `init.scm` holds `(load "settings.scm")`, and `settings.scm` sets the size
- **THEN** the file is evaluated once, and the configuration works

#### Scenario: `settings.scm` holds an error

- **WHEN** `init.scm` works, and `settings.scm` holds `(set-options! :font-sise 16)`
- **THEN** it is a failing configuration, and the notice names `settings.scm` and the line

### Requirement: The default window has the agent list at the left

The part `:window` of the default configuration places the agent list at the left of the terminals of the shown tab, and no tab bar. The default agent list holds the rows of the tabs, as the spec `tabs` says, and at its foot the button `새 탭`, which opens a tab, and beside it the button `열기`, which opens the menu of the folders. The rows scroll above the buttons, which stay in view. The default tab bar holds one button for each tab, with the name of the tab, in the order of the tabs and without a heading, and after them the button `새 탭`. The button of a tab shows that tab and is marked while the window shows it. It is shown in a window of the user that places `(tab-bar)`.

#### Scenario: The window without a configuration of the user

- **WHEN** the app runs without a configuration of the user, two tabs are open, and the drawer of the shown one is open
- **THEN** the window shows the agent list at the left of the agent terminal and of the drawer, over the whole height of the window, and no tab bar

#### Scenario: The button of the default agent list

- **WHEN** the app runs without a configuration of the user, the tabs `로그인` and `결제` are open, and the user clicks the button `새 탭` of the agent list
- **THEN** the list holds the rows `로그인` and `결제` and at its foot the buttons `새 탭` and `열기` before the click, and a third row after it

#### Scenario: The second button of the default agent list

- **WHEN** the app runs without a configuration of the user, and the user clicks the button `열기` of the agent list
- **THEN** the menu of the folders opens, as the spec `tabs` says, and no tab opens

#### Scenario: More rows than the list is high

- **WHEN** the app runs without a configuration of the user, 64 tabs are open, and the user scrolls the rows of the list to the first and then to the last
- **THEN** the buttons `새 탭` and `열기` stand at the foot of the list at both ends, and no row is drawn over them

#### Scenario: The buttons of the default tab bar

- **WHEN** the part `:window` of the user places `(tab-bar)`, the user sets no part `:tab-bar`, and the tabs `로그인` in `~/a`, `결제` in `~/b` and `정산` in `~/a` are open
- **THEN** the tab bar holds the buttons `로그인`, `결제`, `정산` and `새 탭` in this order, and nothing else

#### Scenario: The buttons of the default tab bar are used

- **WHEN** the part `:window` of the user places `(tab-bar)`, the user sets no part `:tab-bar`, the window shows the tab `로그인`, and the user clicks the button `결제` and then the button `새 탭`
- **THEN** the first click shows the tab `결제`, whose button alone is then marked, and the second opens a tab

### Requirement: A request that gets no answer any more is refused at once

When the connection to the holder ends while a command waits, by a `closing` with `handed-over` or because the holder is lost, the operation gives a refusal with the reason `disconnected` at once, and the log says that the connection ended before the answer. The holder may have done what was asked. A request that the app sends again after a handover, because the holder did not handle it, goes on waiting for its answer.

#### Scenario: The answer did not come by the closing of a handover

- **GIVEN** a command that waits for the answer to `(open-tab)`, which the holder has handled
- **WHEN** the holder closes the viewer with `handed-over` before the answer
- **THEN** the call gives a refusal with the reason `disconnected` at once, and the command goes on
- **AND** the request is not sent again, and the log says that the connection ended before the answer

#### Scenario: The holder is lost while a command waits

- **WHEN** the holder ends while a command waits for the answer to `(open-tab)`
- **THEN** the call gives a refusal with the reason `disconnected` at once, and the command goes on
- **AND** the log says that the connection ended before the answer

#### Scenario: The request of a command is sent again after a handover

- **GIVEN** a command that waits for the answer to `(open-tab)`, which the holder has not handled
- **WHEN** the holder hands over, and the new version answers the request that is sent again
- **THEN** the call gives that answer

#### Scenario: A value that is no refusal

- **WHEN** `(refused? #f)`, `(refused? '())` and `(refused? 'no-such-tab)` are evaluated
- **THEN** each gives `#f`

#### Scenario: Each reason is read

- **WHEN** an operation is refused with each result of the specs `tabs` and `holder` that a request can get, and with each of the nine reasons of the app, and the command calls `refusal-reason` on the refusal
- **THEN** the call gives the name of that result or reason as a symbol, such as `folder-missing`

### Requirement: `hanji check` tells whether a configuration works

`hanji check [folder]` reads the configuration of `~/.config/hanji/`, or of the folder that is given, with the same rules and limits as the app. It opens no window, asks nothing of a holder or of a running app, runs no command, and writes nothing to the log of the app: the text of a `log-message` goes to the standard error output. Without an `init.scm` and a `settings.scm` it says that the default configuration is used and ends with 0. In a function that neither loading nor building calls it finds what loading finds without calling it, such as an unknown name, and not a fault that only a call shows, such as a wrong count of arguments. It ends with 0 when the configuration works, with 1 when it does not, and with 2 when it was called wrongly.

#### Scenario: A configuration that works

- **WHEN** `hanji check` runs on it while neither the app nor the holder runs
- **THEN** it prints the files that it read and ends with 0

#### Scenario: A configuration with an error

- **WHEN** `hanji check` runs on it
- **THEN** it prints a line that starts with `<file>:<line>:<column>: <kind>:`, then the line of the source, what was expected and what was found, and ends with 1

#### Scenario: A folder that does not exist

- **WHEN** `hanji check missing` is called
- **THEN** it says that the folder does not exist and ends with 2

#### Scenario: A folder that is given

- **WHEN** `hanji check ~/other` is called, the configuration in `~/other` works, and that in `~/.config/hanji/` does not
- **THEN** it prints the files of `~/other` that it read and ends with 0

#### Scenario: The rules and the limits of the app

- **WHEN** `hanji check` and the app each read a configuration that passes a limit of loading, one with a part that passes a limit of building, and one that calls `(open-tab)` at the top of a file
- **THEN** the check gives for each the error that the app gives, with the same kind and the same place

#### Scenario: The app and the holder run

- **WHEN** `hanji check` runs on a configuration with commands while the app and the holder run
- **THEN** no window opens, neither the app nor the holder gets a request, and no function of a command is called

#### Scenario: A fault in a function that nothing calls

- **WHEN** a function that nothing calls holds `(first-unknown)`, a name that no file defines, and in another configuration the function of a command holds `(car '())`
- **THEN** the check prints the error at `first-unknown` and ends with 1, and for the other configuration it ends with 0

#### Scenario: A file writes to the log while it is checked

- **WHEN** `hanji check` runs on a file with `(log-message "loaded")` at its top
- **THEN** `loaded` stands in the standard error output, and `configuration.log` is as before

#### Scenario: There is no configuration to check

- **WHEN** `hanji check` is called without a folder, and `~/.config/hanji/` does not exist or holds neither an `init.scm` nor a `settings.scm`, or `hanji check ~/other` is called, and `~/other` exists and holds neither
- **THEN** it says that the default configuration is used and ends with 0

#### Scenario: The folder holds what was chosen in the settings alone

- **WHEN** `hanji check` is called, and `~/.config/hanji/` holds a `settings.scm` that works and no `init.scm`
- **THEN** it prints `settings.scm` as the file that it read and ends with 0

#### Scenario: `hanji check` reads the same files

- **WHEN** `hanji check` runs on a folder whose `init.scm` and `settings.scm` both set `:font-size`
- **THEN** it ends with 1 and prints an error of the kind `duplicate` that gives the place in each

#### Scenario: The check is called with a wrong word

- **WHEN** `hanji check --fast` or `hanji check ~/a ~/b` is called
- **THEN** it names `--fast` or `~/b` as what it does not know, checks nothing and ends with 2

### Requirement: The check gives its result to a program

`hanji check --json` prints one JSON object with `version`, `works`, `files` and `errors`, and each error holds `kind`, `file`, `line`, `column`, `endLine`, `endColumn`, `message`, `expected`, `found` and `calls`. The end codes are the same. Without an `init.scm` and a `settings.scm` `works` is `true` and `files` is empty, and the sentence that the default configuration is used goes to the standard error output.

#### Scenario: An editor marks an error

- **WHEN** `hanji check --json` runs on a file with one unknown name
- **THEN** `works` is `false`, `errors` holds one object whose start and end surround that name, and the command ends with 1

#### Scenario: A program checks a configuration that works

- **WHEN** `hanji check --json` runs on a configuration that works
- **THEN** `works` is `true`, `files` names the files that were read, `errors` is empty, and the command ends with 0

#### Scenario: What the object holds of an error

- **WHEN** `hanji check --json` runs on a configuration whose part adds a string to a number inside a function `row-of`
- **THEN** the object holds a `version`, and its one error holds the `kind` `type`, the `file`, a `message`, that a number was `expected`, which string was `found`, and among its `calls` `row-of` with its place

#### Scenario: A program checks without a configuration

- **WHEN** `hanji check --json` is called without a folder, and `~/.config/hanji/` holds neither an `init.scm` nor a `settings.scm`
- **THEN** the standard output holds the JSON object alone, with `works` as `true` and `files` and `errors` empty, the standard error output says that the default configuration is used, and the command ends with 0

#### Scenario: A program calls the check wrongly

- **WHEN** `hanji check --json missing` is called, and the folder does not exist
- **THEN** the standard output is empty, the standard error output says that the folder does not exist, and the command ends with 2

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
- **THEN** the configuration works, and the keys, the commands, the options and the names of the examples are the same as without them, and so is the tree that each of the five parts builds from one view, and `:settings` from one list of the options as well
