# lisp

## ADDED Requirements

### Requirement: A key with `global:` is a key of the quick terminal

A key with `global:` before it, as in `(bind-key "global:ctrl+opt+enter" 'toggle-quick-terminal)`, is a key that hanji takes from every app, as the spec `quick-terminal` says. It is bound to `toggle-quick-terminal` alone, and with another command it is an error of the kind `value` at that command that names `toggle-quick-terminal`. A press of it does what the operation `(toggle-quick-terminal)` does. It runs no function of the configuration, also where the configuration defines a command of that name, and it waits for no command of the main window.

#### Scenario: The key is bound

- **WHEN** a file holds `(bind-key "global:ctrl+opt+enter" 'toggle-quick-terminal)`
- **THEN** loading accepts it, and `ctrl+opt+enter` is a key of the quick terminal

#### Scenario: Another command

- **WHEN** a file holds `(bind-key "global:ctrl+opt+t" 'new-tab)`
- **THEN** loading ends with an error of the kind `value` at `'new-tab` that names `toggle-quick-terminal`

#### Scenario: The configuration defines the command anew

- **WHEN** a file holds `(define-command 'toggle-quick-terminal (lambda () (open-tab)))` and `(bind-key "global:ctrl+opt+enter" 'toggle-quick-terminal)`, and the person presses that key in another app
- **THEN** the quick terminal is shown, and no tab opens

#### Scenario: A command of the main window waits

- **GIVEN** a command of the main window that waits for the answer to `(open-tab)`, which the holder gives after 10 seconds
- **WHEN** the person presses a key with `global:` in that time
- **THEN** the quick terminal is shown before the holder answers, and the command goes on after the answer

### Requirement: A key with `global:` and the same key without it are one key

The key after `global:` follows the rules of a key without it, and the two are one key: both in the files of the user are an error of the kind `duplicate`, and `cmd+q` stays with the app.

#### Scenario: The rules of a key

- **WHEN** a file holds `(bind-key "global:a" 'toggle-quick-terminal)`, `(bind-key "global:super+t" 'toggle-quick-terminal)`, `(bind-key "everywhere:cmd+t" 'toggle-quick-terminal)` or `(bind-key "global:cmd+q" 'toggle-quick-terminal)`
- **THEN** loading ends with an error of the kind `value` that says for the first that `cmd`, `ctrl` or `opt` is needed, names `super` and `everywhere:` for the second and the third, and says for the fourth that the app keeps it

#### Scenario: A function key without a modifier

- **WHEN** a file holds `(bind-key "global:f5" 'toggle-quick-terminal)`
- **THEN** `f5` is a key of the quick terminal

#### Scenario: One key with `global:` and without it

- **WHEN** the files of the user hold `(bind-key "global:ctrl+opt+t" 'toggle-quick-terminal)` and `(bind-key "ctrl+opt+t" 'new-tab)`
- **THEN** loading ends with an error of the kind `duplicate` that gives both places

#### Scenario: A default key is bound with `global:`

- **WHEN** a file holds `(bind-key "global:cmd+j" 'toggle-quick-terminal)`, and the person presses `cmd+j` in a main window that shows a tab with a closed drawer
- **THEN** the quick terminal is shown, and the drawer stays closed

#### Scenario: A default key is taken away with `global:`

- **WHEN** a file holds `(unbind-key "global:cmd+t")`
- **THEN** loading accepts it, and `cmd+t` runs no command

### Requirement: Options set the place of the quick terminal

`(set-options! ...)` takes these properties for the quick terminal. What each of them does is in the spec `quick-terminal`.

| Property | Value | In the default configuration |
| --- | --- | --- |
| `:quick-terminal-position` | `:top`, `:bottom`, `:left` or `:right`, the edge of the screen | `:top` |
| `:quick-terminal-size` | a number from 10 to 100, the percentage of the free room that the side away from the edge takes | 40 |
| `:quick-terminal-autohide` | `#t` or `#f`, whether it hides when it loses the keyboard | `#t` |

#### Scenario: Each property

- **WHEN** a file holds `(set-options! :quick-terminal-position :bottom :quick-terminal-size 25 :quick-terminal-autohide #f)`
- **THEN** the quick terminal stands at the bottom with 25 percent of the height, and stays shown when it loses the keyboard

#### Scenario: No file sets them

- **WHEN** a person has no configuration
- **THEN** the three have `:top`, 40 and `#t`

#### Scenario: The other values and the ends of the size

- **WHEN** files set, one in each file, `:quick-terminal-position` to `:top`, `:left` and `:right`, `:quick-terminal-size` to 10, 33.5 and 100, and `:quick-terminal-autohide` to `#t`
- **THEN** loading accepts each, and the option has that value

#### Scenario: A value that a property refuses

- **WHEN** a file sets `:quick-terminal-position` to `:center`, `:quick-terminal-size` to 9 or 101, or `:quick-terminal-autohide` to 1
- **THEN** loading ends with an error at that value that gives what the option takes

### Requirement: A command in the quick terminal sees a window without a tab

In a command that a key in the quick terminal runs, each entry of `(view)` tells of the quick terminal, which is a window of this computer without a tab. `:window`, `:font-size` and `:connection` are its own and not those of the main window, `:device` names this computer, and `:focus` is `:agent`, as in a main window without a tab.

#### Scenario: The view of such a command

- **GIVEN** a main window of 1,200 by 800 points that shows two tabs of 회사 맥 at 14 points and has lost the connection to it, and a quick terminal of 1,600 by 400 points that has the keyboard and draws its text at 20 points, while macOS is dark
- **WHEN** a command that a key in the quick terminal runs calls `(view)`
- **THEN** `:tabs` is the empty list, `:selected` is `#f`, `:focus` is `:agent`, `:window` holds 1600, 400 and `#t`, `:appearance` is `:dark`, `:connection` is `:attached`, `:device` is the name of this computer, `:font-size` is 20 and `:first-file` is `"~/.config/hanji/init.scm"`

### Requirement: A command in the quick terminal acts on the quick terminal

In a command that a key in the quick terminal runs, `(copy)`, `(paste)`, `(scroll-by rows)`, `(scroll-to place)`, `(set-font-size! size)` and `(open-find)` act on the terminal of the quick terminal, also without a tab, `(close-window)` hides the quick terminal, and `(toggle-quick-terminal)`, `(reload-configuration)` and `log-message` do what they do in the main window.

#### Scenario: What acts on the terminal

- **WHEN** commands in the quick terminal call `(paste)`, `(scroll-by -5)`, `(scroll-to :end)`, `(set-font-size! 16)`, `(open-find)` and, with a selection, `(copy)`
- **THEN** each gives `#t` and acts on the quick terminal, and the main window stays as it is

#### Scenario: What hides the quick terminal

- **WHEN** a command in the quick terminal calls `(close-window)`, and in another run `(toggle-quick-terminal)`
- **THEN** each gives `#t` and hides the quick terminal, and the main window stays open

#### Scenario: What does the same as in the main window

- **WHEN** a command in the quick terminal calls `(reload-configuration)` and then `(log-message "from the quick terminal")`
- **THEN** the log has a line with that text, and the configuration is read again after the command has ended

#### Scenario: The quick terminal reads the configuration again for both windows

- **WHEN** a command in the quick terminal calls `(reload-configuration)`
- **THEN** the main window and the quick terminal each read the files of the configuration again

### Requirement: An operation that needs the main window is refused in the quick terminal

In a command that a key in the quick terminal runs, each operation on tabs and on the app that the requirement "A command in the quick terminal acts on the quick terminal" does not name is refused with the reason `quick-terminal`, whose text is in the spec `quick-terminal`.

#### Scenario: Each operation that needs the main window

- **GIVEN** a main window with two tabs that shows the second
- **WHEN** commands in the quick terminal call `(open-tab)`, `(close-tab 1)`, `(move-tab 1 2)`, `(name-tab 1 "review")`, `(open-drawer 1)`, `(close-drawer 1)`, `(send-text 1 :agent "ls")`, `(select-tab 1)`, `(focus :drawer)`, `(edit-name 1)`, `(open-settings)`, `(close-settings)`, `(show-menu (list (list "새 탭" 'new-tab)))`, `(used-folders)`, `(choose-folder "폴더를 골라 주세요" 'open-tab-in)`, `(choose-font 'use-font-family)`, `(save-option :font-size 16)`, `(edit-configuration)` and `(open-tab-in-configuration)`
- **THEN** each call gives a refusal with the reason `quick-terminal`, the holder gets no request and no input, no menu, no panel and no app opens, no file is written, and the main window stays as it is

### Requirement: A value that a command sets holds in the window of that command

A value of `define-value` that a command sets holds in the window in which the command runs, the main window or the quick terminal, and in no other.

#### Scenario: A value that the quick terminal sets

- **GIVEN** a configuration with `(define-value 'wide #f)`
- **WHEN** a command in the quick terminal calls `(set-value! 'wide #t)`
- **THEN** `(value 'wide)` is `#t` in the quick terminal and `#f` in the main window

#### Scenario: A value that the main window sets

- **GIVEN** a configuration with `(define-value 'wide #f)`
- **WHEN** a command in the main window calls `(set-value! 'wide #t)`
- **THEN** `(value 'wide)` is `#t` in the main window and `#f` in the quick terminal

## MODIFIED Requirements

### Requirement: A refusal is a value with a reason

An operation that the holder or the app refuses gives a refusal. `(refused? x)` tells it from other values, and `(refusal-reason x)` gives its reason as a symbol. The reasons are the results of the specs `tabs` and `holder`, and ten of the app: `disconnected` when the holder is not reached, `drawer-closed`, `no-name-shown`, `no-tab-shown`, `other-computer`, `set-in-a-file`, `default-configuration`, `not-saved`, `not-read` and `quick-terminal`.

#### Scenario: A command handles a refusal

- **WHEN** the holder refuses a new tab, and the command tests the result with `refused?`
- **THEN** the command goes on with the branch that it wrote for this

#### Scenario: A command tests a result that is no refusal

- **WHEN** the holder accepts a new tab, and the command tests the result with `refused?`
- **THEN** the command goes on with the branch that it wrote for an opened tab

#### Scenario: Reasons of the holder and of the app

- **WHEN** commands call `refusal-reason` on the refusal of `(open-tab)` with too many tabs, of `(focus :drawer)` with a closed drawer, of `(edit-name 3)` without a text of that name, of `(open-find)` without a tab, of `(used-folders)` while the window shows 회사 맥, of `(open-tab)` in the quick terminal, and of `(save-option :font-size 16)` while `init.scm` sets that option, while `기본 설정 사용` has its check mark, while the folder cannot be written to and while `settings.scm` may not be read
- **THEN** the calls give `too-many-tabs`, `drawer-closed`, `no-name-shown`, `no-tab-shown`, `other-computer`, `quick-terminal`, `set-in-a-file`, `default-configuration`, `not-saved` and `not-read`

#### Scenario: The connection is lost

- **WHEN** a command calls `(open-tab)` while `:connection` is `:lost`
- **THEN** the call gives a refusal with the reason `disconnected` at once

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

- **WHEN** an operation is refused with each result of the specs `tabs` and `holder` that a request can get, and with each of the ten reasons of the app, and the command calls `refusal-reason` on the refusal
- **THEN** the call gives the name of that result or reason as a symbol, such as `folder-missing`

### Requirement: Operations on the app act on this window only

These operations change what this window shows, the last two also the quick terminal beside it, and ask the holder for no change of the tabs. Each gives `#t` or a refusal.

| Operation | Does |
| --- | --- |
| `(select-tab id)` | shows a tab |
| `(focus terminal)` | gives the keys to `:agent` or `:drawer` of the shown tab, and is refused with `drawer-closed` when the drawer is closed |
| `(copy)`, `(paste)` | what the spec `window` says of the clipboard |
| `(scroll-by rows)`, `(scroll-to place)` | moves the shown rows of the terminal with the focus, by a count or to `:start` or `:end`. A positive count moves towards `:end`, a negative one towards `:start` |
| `(set-font-size! size)` | sets the size of the terminal font from 6 to 72 points until the app ends, the option changes or a `:font-size` that `save-option` wrote comes into force |
| `(edit-name id)` | makes the name of a tab editable, as the spec `tabs` says, in the place of the text with `:name-of` that tab. Without such a text in the window it is refused with `no-name-shown` |
| `(close-window)` | closes the window |
| `(reload-configuration)` | reads the configuration again after the command has ended, for the main window and for the quick terminal, whichever of the two the command runs in |
| `(toggle-quick-terminal)` | shows or hides the quick terminal, as a press of its key does |

#### Scenario: Another viewer shows another tab

- **WHEN** a command calls `(select-tab 2)` while a second viewer of the same holder shows tab 1
- **THEN** this window shows tab 2, and the second viewer still shows tab 1

#### Scenario: Another viewer shows the same tab

- **GIVEN** two viewers of one holder that both show tab 1 with its drawer open, with the keys in the agent terminal, at the last rows of both terminals and at 14 points
- **WHEN** commands of the first call `(focus :drawer)`, `(scroll-to :start)`, `(set-font-size! 16)`, `(edit-name 1)` and `(close-window)`
- **THEN** the second is still open, with the keys in the agent terminal, at the last rows, at 14 points and without a field to edit the name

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

#### Scenario: The ends of the size of the font

- **WHEN** commands call `(set-font-size! 6)`, `(set-font-size! 72)`, `(set-font-size! 5)` and `(set-font-size! 73)`, one after the other
- **THEN** the terminals of this window are drawn at 6 points and then at 72, each of the last two commands ends with an error of the kind `value`, and the size stays at 72

#### Scenario: The size that the option has already is chosen

- **WHEN** `settings.scm` holds the size 16, a command calls `(set-font-size! 15)`, and a later one `(save-option :font-size 16)`
- **THEN** the terminals of this window are drawn at 15 points, and after the second command at 16 points

#### Scenario: A command closes the window

- **WHEN** a command calls `(close-window)` while an agent works
- **THEN** the window is closed, and the agent works on

#### Scenario: A command reads the configuration again

- **WHEN** a command calls `(reload-configuration)` and then `(name-tab 3 "review")`
- **THEN** the tab is named first, and the configuration is read after the command has ended

#### Scenario: The main window reads the configuration again for both windows

- **GIVEN** a quick terminal that was shown since hanji was started
- **WHEN** a command in the main window calls `(reload-configuration)`
- **THEN** the main window and the quick terminal each read the files of the configuration again

#### Scenario: A command shows and hides the quick terminal

- **WHEN** a command in the main window calls `(toggle-quick-terminal)` while the quick terminal is hidden, and a later one in the quick terminal calls it again
- **THEN** each call gives `#t`, and the quick terminal is shown with the keyboard after the first and hidden after the second

### Requirement: A key is written as modifiers and a name

A key is a string of the modifiers `cmd`, `ctrl`, `opt` and `shift` in any order and one key, joined by `+`. The key is a letter, a digit, a sign of the keyboard, or one of `enter`, `tab`, `space`, `escape`, `backspace`, `delete`, `up`, `down`, `left`, `right`, `home`, `end`, `page-up`, `page-down` and `f1` to `f20`. A digit and a sign are written as the key gives them without Shift, so `cmd+shift+1` is written and not `cmd+!`, and the sign `+` stands after the `+` that joins it, as in `cmd++`. A key other than `f1` to `f20` needs `cmd`, `ctrl` or `opt`. Before the whole may stand `global:`, of which the requirement "A key with `global:` is a key of the quick terminal" tells. Another string is an error of the kind `value` that says which part was not understood.

#### Scenario: The order of the modifiers

- **WHEN** one file binds `shift+cmd+d` and another binds `cmd+shift+d`
- **THEN** the two are the same key, and loading ends with an error of the kind `duplicate`

#### Scenario: Each modifier

- **WHEN** a file binds `cmd+e`, `ctrl+e`, `opt+e` and `cmd+ctrl+opt+shift+e`, each to a command of its own, and the user presses `e` with the modifiers of each in turn
- **THEN** loading accepts the four, and each press runs the command of its own key alone

#### Scenario: A plain letter

- **WHEN** a file holds `(bind-key "a" 'new-tab)` or `(bind-key "shift+enter" 'new-tab)`
- **THEN** loading ends with an error of the kind `value` that says that `cmd`, `ctrl` or `opt` is needed

#### Scenario: Each key that can be named

- **WHEN** a file binds a digit, the sign `[` and each named key, from `enter` to `page-down`, with `cmd`, and `f1` to `f20` without a modifier
- **THEN** loading accepts each, and each runs its command when macOS gives the key to the app

#### Scenario: The sign `+` and a key with Shift

- **WHEN** a file binds `cmd++` and `cmd+shift+1`, and the user has a layout in which one key gives `+` and another `1` without Shift
- **THEN** the first of these keys with Command runs the first command, and the second with Command and Shift the other

#### Scenario: A sign that the key gives with Shift

- **WHEN** a file holds `(bind-key "cmd+!" 'new-tab)`, the user has a layout in which one key gives `1` without Shift and `!` with it, and presses that key with Command and Shift
- **THEN** no tab opens

#### Scenario: A modifier of another program

- **WHEN** a file holds `(bind-key "super+t" 'new-tab)`
- **THEN** loading ends with an error of the kind `value` that names `super` and lists the four modifiers

#### Scenario: Another part that is not understood

- **WHEN** a file holds `(bind-key "cmd+retrun" 'new-tab)`, `(bind-key "cmd+" 'new-tab)` or `(bind-key "everywhere:cmd+t" 'new-tab)`
- **THEN** loading ends with an error of the kind `value` that names `retrun` for the first, says for the second that no key stands after `cmd+`, and names `everywhere:` for the third

#### Scenario: `global:` before the whole and inside it

- **WHEN** a file holds `(bind-key "global:shift+ctrl+enter" 'toggle-quick-terminal)`, and another file `(bind-key "ctrl+global:enter" 'toggle-quick-terminal)`
- **THEN** loading accepts the first, and ends for the second with an error of the kind `value` that names `global:enter`

#### Scenario: A function key without a modifier

- **WHEN** a file holds `(bind-key "f5" 'new-tab)`
- **THEN** `f5` runs `new-tab`

### Requirement: Options set what is not drawn by a part

`(set-options! ...)` takes these properties and those of the requirement "Options set the place of the quick terminal". A property that it does not know, and a value outside the range, is an error at that property.

| Property | Value |
| --- | --- |
| `:new-tab-folder` | a string, an absolute path or one that starts with `~/`, the home folder on the computer of the holder |
| `:new-tab-command` | the start command of a new tab, a list of strings with the program and its arguments, 1,024 arguments at most; more are an error of the kind `value` that gives the limit, for the resume command and for the commands of `open-tab` too |
| `:new-tab-resume-command` | the resume command of a new tab, such a list with `{session}` where the session goes, or `#f` for none |
| `:start-agents` | `:when-shown` or `:at-once`, when the agents of the tabs that are `off` start, as the spec `tabs` says |
| `:start-maximised` | `#t` or `#f`, whether the window fills its screen when the app starts, as the specs `window` and `windows` say |
| `:notifications` | `#t` or `#f`, whether a tab calls for the person outside the window, as the spec `attention` says |
| `:font-families` | a list of strings, the fonts of the terminals in the order in which a letter is looked for |
| `:font-size` | a number from 6 to 72, in points |
| `:bright-bold` | `#t` or `#f`, whether bold text in one of the named colours 0 to 7 is drawn in the bright one, as the spec `window` says |
| `:light-colors`, `:dark-colors` | a table with any of `:foreground`, `:bold`, `:background`, `:cursor`, `:cursor-text`, `:selection`, `:selection-text` and `:palette`, a list of 16 colours |
| `:opacity` | a number from 0.2 to 1, of the default background |
| `:cursor-shape` | `:block`, `:bar` or `:underline`, while a program sets none |
| `:cursor-blink`, `:copy-on-select` | `#t` or `#f` |
| `:option-key` | `:alt`, or `:characters` for the characters that macOS gives |
| `:relay` | a string, the host of the relay of the spec `remote`, as the requirement "The option `:relay` takes the name of a host" says, or `#f` for none |

`(claude-command)` and `(claude-resume-command)` give the two commands that hanji ships for Claude Code, whose work is in the spec `tabs`. The default configuration sets `:notifications` to `#t`, and `:start-maximised`, `:bright-bold` and `:relay` to `#f`.

#### Scenario: The folder and the command of a new tab

- **WHEN** a file holds `(set-options! :new-tab-folder "~/work" :new-tab-command '("claude"))` and a tab is opened without properties
- **THEN** the holder is asked for a tab with the folder `~/work` and the program `claude` without arguments

#### Scenario: The commands for Claude Code by their names

- **WHEN** a file sets `:new-tab-command` to `(claude-command)` and `:new-tab-resume-command` to `(claude-resume-command)`
- **THEN** a new tab has the start command and the resume command that hanji ships for Claude Code

#### Scenario: An option of the quick terminal beside another

- **WHEN** a file holds `(set-options! :font-size 16 :quick-terminal-size 25)`
- **THEN** loading accepts it, and the two options have 16 and 25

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

- **WHEN** a file sets `:new-tab-folder` to `"work"`, `:new-tab-resume-command` to `"claude"`, `:notifications` to `:done`, `:font-families` to `"Menlo"`, `:font-size` to 5, `:light-colors` to a table with `:text`, `:dark-colors` to one whose `:palette` holds 15 colours, `:opacity` to 0.1, `:cursor-shape` to `:box`, `:start-maximised`, `:bright-bold`, `:cursor-blink` or `:copy-on-select` to 1, `:option-key` to `:meta`, or `:relay` to `:off` or to `#t`
- **THEN** loading ends with an error at that value that gives what the option takes

#### Scenario: No relay in a Scheme file

- **WHEN** a file sets `:relay` to `#f`
- **THEN** the configuration works, and names no relay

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

- **WHEN** a file sets `:font-families` to `'("Hack" "Menlo")`, both of which are installed, `:font-size` to 16, `:opacity` to 0.8, and in the colours for the present appearance `:foreground`, `:bold`, `:background`, `:cursor`, `:cursor-text`, `:selection`, `:selection-text` and `:palette`
- **THEN** the terminals are drawn in Hack at 16 points, a letter that Hack lacks and Menlo has is drawn in Menlo, and the default background is drawn at 0.8
- **AND** the text, bold text without a colour of the program, the background, the cursor, the character under a filled block cursor, the selection, selected text and the 16 named colours are those of the table

#### Scenario: The maximised start and the bright bold text are on

- **WHEN** a file sets `:start-maximised` and `:bright-bold` to `#t`, the app starts, and a program writes bold text in each of the named colours 0 to 7
- **THEN** the window fills its screen from the first moment that it is seen, and the text is drawn in the named colours 8 to 15, in the same order

#### Scenario: The maximised start and the bright bold text are off

- **WHEN** the app starts on a screen with room for a window of 1200 by 800 points, once without a configuration of the user and once with a file that sets `:start-maximised` and `:bright-bold` to `#f`, and a program writes bold text in the named colour 1
- **THEN** each time the window opens at 1200 by 800 points, and the text is drawn in the named colour 1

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

### Requirement: The Lisp reaches nothing but the operations

No name of the language or of the app reads or writes a file, opens a connection, starts a program, reads a variable of the environment, reads a clock or gives a random number. The exceptions are:

- `load`, which reads the files of the configuration;
- `open-tab`, `open-drawer` and `open-tab-in-configuration`, which ask the holder to start a program in a terminal;
- `select-tab` and `close-tab`, after which the app asks the holder to start the agent of the tab that the window then shows when that tab is `off`, as the spec `tabs` says;
- `toggle-quick-terminal`, after which `hanji` starts the `hanji-app` of the quick terminal, which asks the holder to start the quick shell, as the spec `quick-terminal` says;
- `send-text` and `paste`, which give input to the program of a terminal, so that a shell runs the commands in it;
- `log-message`, which writes to the log;
- `save-option`, `edit-configuration` and `open-tab-in-configuration`, which write the files that the spec `settings` names, into the folder of the configuration;
- `edit-configuration`, which has macOS open `init.scm` in an app;
- `used-folders`, which gives folders that the app read from a file of its own, and `choose-folder` and `choose-font`, which give what the user chose among the folders and the fonts of the computer.

When an operation shows another tab of this computer, the app keeps the number of that tab in a file of its own, because it shows again the tab it showed last, as the spec `tabs` says. When one opens a tab of this computer, the app keeps the folder in another such file, as that spec says too. When a configuration of the person comes into force, the app keeps the relay that it names, or that it names none, in a file of its own beside the copy of that configuration, because what the person named last goes on while the default configuration is in force, as the spec `remote` says.

#### Scenario: The names are listed

- **WHEN** the list of all names of `hanji names` is compared with the names in this spec
- **THEN** the two hold the same names

#### Scenario: What the names reach

- **WHEN** each name of the language and of the app is called with accepted arguments, with a holder of the tests
- **THEN** the app opens no file but those of the configuration, their copy, the file with the relay beside that copy, the files that the spec `settings` has it write, the log, the one in which it keeps the tab that it showed last and the one with the folders used before, opens no connection to another computer and none to a program of this computer but the holder, and starts no program
- **AND** the holder gets input for a terminal from `send-text` and `paste` alone, and macOS is asked to open `init.scm` and no other file, by `edit-configuration` alone

#### Scenario: The environment, the time and chance change no result

- **WHEN** each name of the language and of the app is called with the same arguments in two runs of the app, which have different variables in their environment and start at different times, with the same holder of the tests and the same files of the app
- **THEN** each call gives the same in both runs

#### Scenario: The names after which the holder starts a program

- **WHEN** a command calls `(select-tab 3)` for a tab that is `off`, another closes the shown tab, after which the window shows the tab 4, which is `off` too, and each other name of the app is called while the agent of the shown tab runs
- **THEN** the holder is asked to start the agent of the tab 3 and that of the tab 4, and apart from these a program for `open-tab`, `open-drawer` and `open-tab-in-configuration`, and the quick shell after `toggle-quick-terminal`, alone

#### Scenario: The number of the shown tab is kept

- **WHEN** a command calls `(select-tab 2)` while the window shows this computer, and another calls `(select-tab 3)` while it shows `회사 맥`
- **THEN** the file in which the app keeps the tab that it showed last holds 2 after the first command and after the second

#### Scenario: The folder of an opened tab is kept

- **WHEN** a command calls `(open-tab :folder "~/shop")` while the window shows this computer, and another calls `(open-tab :folder "~/blog")` while it shows `회사 맥`
- **THEN** the file in which the app keeps the folders used before holds `~/shop` and not `~/blog`

#### Scenario: The relay of the person is kept

- **WHEN** a configuration of the person that names `relay.example.org` came into force, and the app is started with the default configuration
- **THEN** that app uses `relay.example.org`

#### Scenario: That the person names no relay is kept

- **WHEN** a configuration of the person that names `relay.example.org` came into force, after it one whose file of lines holds `set relay off`, and the app is then started with the default configuration
- **THEN** that app uses no relay

#### Scenario: What is given of the folders and the fonts of the computer

- **WHEN** commands call `(choose-folder "폴더를 골라 주세요" 'open-in)` and `(choose-font 'use-font)`, and the user chooses `/Users/person/work` in the panel and `Monaco` in the menu
- **THEN** `open-in` gets `"~/work"` and `use-font` gets `"Monaco"`, and neither the calls nor the two commands get another folder or font of the computer

#### Scenario: The operation of the quick terminal starts no program by itself

- **WHEN** a command calls `(toggle-quick-terminal)` for the first time since hanji was started
- **THEN** the app that ran the command starts no program, `hanji` starts one more `hanji-app`, and that one asks the holder for the quick shell
