# events

## Purpose

A person writes into the files of their configuration what hanji is to do by itself when an agent waits for them or has ended its work. This spec says which moments there are, when a function that was added to one runs, when it does not, and what it may not do because no person pressed for it.

The words of this spec:

- A moment is the change of a tab to a status that asks for the person, as the spec `attention` says it of a call.
- A function of a moment is one that `add-hook` added to it.
- A line is begun in a terminal when its program got a text, typed or pasted, or a key from the person after the last Return that they pressed there without Shift or Option. That Return, Escape and Control-C begin none. It stands there until that Return, and for less than a minute after the last text or key. In the agent terminal of a tab that is `blocked` it ends also when the tab gets another status, because the agent took the answer.

## ADDED Requirements

### Requirement: `add-hook` adds a function to a moment

`(add-hook moment function)` adds a function to one of the moments of the table. Any other word is an error of the kind `value` that names the three. A function that cannot be called with one argument is an error of the kind `arguments` at that form. Each form adds one function more, also when it names a function that was added before. A configuration adds at most 64.

| Moment | The tab begins to ask with the status |
| --- | --- |
| `:tab-blocked` | `blocked`, of any kind or of none |
| `:tab-done` | `done` |
| `:tab-error` | `error` |

#### Scenario: Each moment

- **GIVEN** a configuration that adds to each of the three moments a function that logs the moment and its argument
- **WHEN** the agent of the tab 2 reports `working` and then `blocked` without a kind, and the same with the kinds `permission`, `question` and `auth`, with `done` and with `error`
- **THEN** the log has four lines of `:tab-blocked`, one of `:tab-done` and one of `:tab-error`, in this order, each with the 2

#### Scenario: A word that is no moment

- **WHEN** a file holds `(add-hook :tab-bloked (lambda (id) id))`
- **THEN** loading ends with an error of the kind `value` at `:tab-bloked` that names `:tab-blocked`, `:tab-done` and `:tab-error`

#### Scenario: A function that takes another count of arguments

- **WHEN** a file holds `(add-hook :tab-done (lambda () 1))`, and another `(add-hook :tab-done (lambda (id name) 1))`
- **THEN** loading ends with an error of the kind `arguments` at that form each time

#### Scenario: One function twice

- **WHEN** a file holds `(add-hook :tab-done note)` twice, and a tab reports `done`
- **THEN** `note` runs twice

#### Scenario: A function too many

- **WHEN** the files add 64 functions, and one more
- **THEN** loading ends with an error of the kind `value` at the last one that gives the limit of 64

### Requirement: A function of a moment runs when its tab begins to ask

The functions of a moment run when a tab turns to its status, whether the tab is shown or not, whether the window is in front or not, and whether the option `:notifications` is on or off. Another kind of `blocked` is a moment of its own.

#### Scenario: The tab that is shown

- **GIVEN** a window in front that has shown the tab 1 for a minute, whose drawer is closed, and `(add-hook :tab-done (lambda (id) (open-drawer id)))`
- **WHEN** the agent of the tab 1 reports `done`, and the person does nothing
- **THEN** the drawer of the tab 1 is open

#### Scenario: Another tab while another app is in front

- **GIVEN** a window that shows the tab 1 behind another app, and `(add-hook :tab-blocked (lambda (id) (select-tab id)))`
- **WHEN** the agent of the tab 2 reports `blocked`
- **THEN** the window shows the tab 2, and the tab 2 calls as the spec `attention` says

#### Scenario: The notifications are off

- **GIVEN** the option `:notifications` with `#f`, and a function of `:tab-done`
- **WHEN** the agent of a tab reports `done`
- **THEN** the function runs, and no notification is sent

#### Scenario: Another kind of waiting

- **GIVEN** a function of `:tab-blocked` that ran for a tab that is `blocked` with the kind `permission`
- **WHEN** the agent of that tab reports `blocked` with the kind `question`
- **THEN** the function runs again for that tab

#### Scenario: The same status again

- **GIVEN** a function of `:tab-blocked` that ran for a tab that is `blocked` with the kind `question`
- **WHEN** the agent of that tab reports `blocked` with the kind `question` and another message
- **THEN** the function does not run again

### Requirement: What a tab asked for before starts no function

What a tab asks for already starts no function when the app attaches or attaches again, when a configuration comes into force and when the window changes to another computer. A function that waits at one of these does not run any more, and no notice says so.

#### Scenario: What asked before

- **GIVEN** a tab that is `blocked`, and a configuration that adds a function to `:tab-blocked`
- **WHEN** the app starts, and in other cases that configuration comes into force while the app runs, the app attaches again after a lost connection in which the tab turned to `blocked`, and the window changes to the computer of that tab
- **THEN** the function does not run

#### Scenario: What waits at the change

- **GIVEN** a function of `:tab-done` that waits because the person types
- **WHEN** a configuration with another function of `:tab-done` comes into force, and in another case the window changes to another computer, and the person then types nothing for two minutes
- **THEN** neither the old function nor the new one runs for that `done`, and no notice appears

### Requirement: A function of a moment waits while the person is busy in the window

In a window in front a function of a moment starts only when all of these hold. A function that waits keeps no key, click or command from doing what it does.

- The last key, text, press of a button of the mouse, drag and turn of the wheel is 2 seconds ago or more, and no button is held.
- No line stands in the terminal that has the keyboard.
- No composition, field for text, menu, panel or question is open, and the settings are not.

In a window that is not in front nothing is waited for but the end of a question that is open. The panel of macOS in which a folder is chosen is a window of its own, and while it is open the window of hanji is not in front.

#### Scenario: The person types

- **GIVEN** `(add-hook :tab-blocked (lambda (id) (select-tab id)))`, and a person who types a letter each half a second into the tab 1
- **WHEN** the agent of the tab 2 reports `blocked`, and the person types on for 10 seconds and then presses Return
- **THEN** each letter goes to the program of the tab 1, and the window shows the tab 2 two seconds after the Return

#### Scenario: A pause in the middle of a line

- **GIVEN** the same function, and a person who typed `fix the` into the tab 1
- **WHEN** the agent of the tab 2 reports `blocked`, and the person types `bug` and Return 20 seconds later
- **THEN** the program of the tab 1 gets the whole line, and the window shows the tab 2 two seconds after the Return

#### Scenario: A line that is left

- **GIVEN** the same function, and a person who typed `fix the` into the tab 1
- **WHEN** the agent of the tab 2 reports `blocked`, and the person does nothing more
- **THEN** the window shows the tab 2 a minute after the last letter

#### Scenario: A line that a key brought back

- **GIVEN** the same function, and a person who pressed the arrow up in the tab 1, which brings back their last line, and typed nothing
- **WHEN** the agent of the tab 2 reports `blocked` 3 seconds later, and the person presses Return 10 seconds after that
- **THEN** the program of the tab 1 gets the Return, and the window shows the tab 2 two seconds after it

#### Scenario: Escape and Control-C

- **GIVEN** a function of `:tab-done`, and a person who typed nothing for an hour and then pressed Escape in the tab 1, and in another case Control-C
- **WHEN** the agent of the tab 2 reports `done` 3 seconds later
- **THEN** the function runs at once

#### Scenario: A line that is pasted or goes on

- **GIVEN** the same function, and a person who pasted `fix the bug` into the tab 1, and in another case typed `fix` and pressed Shift-Return
- **WHEN** the agent of the tab 2 reports `blocked`, and the person presses Return 20 seconds later
- **THEN** the window shows the tab 2 two seconds after that Return

#### Scenario: A line in the drawer that has the keyboard

- **GIVEN** a function of `:tab-done`, and a person who typed `git` into the drawer of the tab 1
- **WHEN** the agent of the tab 2 reports `done` 3 seconds later
- **THEN** the function runs a minute after the last letter

#### Scenario: A line that stands in another terminal

- **GIVEN** a person who typed `git` into the drawer of the tab 1 and then clicked into its agent terminal, and a function of `:tab-done`
- **WHEN** the agent of the tab 2 reports `done` 3 seconds after the click
- **THEN** the function runs at once

#### Scenario: The mouse and the wheel

- **GIVEN** a function of `:tab-done`, and a person who typed nothing for an hour
- **WHEN** the agent of a tab reports `done` a second after a click, and in other cases a second after a turn of the wheel, during a drag over a text and while a button is held still for 5 seconds
- **THEN** the function runs 2 seconds after the click, the turn and the release of the button

#### Scenario: Each thing that is open

- **GIVEN** a function of `:tab-done`, and a window in front in which the person typed nothing for an hour
- **WHEN** the agent of a tab reports `done` while a letter is being composed, and in other cases while the command palette, the find bar, the field of a tab's name, a menu, the panel of the computers, the question before a tab closes and the settings are open
- **THEN** the function does not run while that is open, and runs once after it is closed

#### Scenario: Another app is in front

- **GIVEN** a person who typed a letter into the window and went to another app a moment later, with the command palette open, and in other cases with the find bar, the field of a tab's name, the settings, a menu, the panel of the computers and a composition open and with a button held
- **WHEN** the agent of a tab reports `done`
- **THEN** its function runs at once

#### Scenario: The person goes to another app while a function waits

- **GIVEN** a function of `:tab-done` that waits because a line is begun
- **WHEN** the person goes to another app
- **THEN** the function runs at once

#### Scenario: The panel for a folder is open

- **GIVEN** a person who opened the panel of macOS for the folder of a new tab
- **WHEN** the agent of a tab reports `done`
- **THEN** its function runs at once, and the panel stays open

#### Scenario: A question stands in a window behind another app

- **GIVEN** a window behind another app in which the question before a tab closes is open
- **WHEN** the agent of a tab reports `done`
- **THEN** its function runs after the question is answered, and not before

#### Scenario: A key and a click meanwhile

- **GIVEN** a function that waits because a line is begun
- **WHEN** the person presses the key of `새 탭`, and in another case clicks the row of another tab
- **THEN** the tab opens at once, and the other tab is shown at once

### Requirement: A function for another tab waits while the shown tab is blocked

While a window in front shows a tab that is `blocked`, a function of a moment starts for that tab alone. Those for other tabs start when the person answered, or went to a tab that is not `blocked`. No other status of the shown tab holds a function back.

#### Scenario: Three agents wait

- **GIVEN** `(add-hook :tab-blocked (lambda (id) (select-tab id)))`, and a window in front that shows the tab 1, whose agent works
- **WHEN** the agents of the tabs 2, 3 and 4 report `blocked` within a second, and the person does nothing for an hour
- **THEN** the window shows the tab 2

#### Scenario: The person answers the first

- **GIVEN** that window, which shows the tab 2
- **WHEN** the person answers with `1` and Return, and in another case with `1` alone, and the agent of the tab 2 reports `working`
- **THEN** the window shows the tab 3 two seconds after the last key

#### Scenario: The person goes to another tab

- **GIVEN** that window, which shows the tab 2
- **WHEN** the person clicks the row of the tab 1, whose agent works
- **THEN** the window shows the tab 1, and the tab 3 two seconds after the click

#### Scenario: The shown tab itself waits

- **GIVEN** `(add-hook :tab-blocked (lambda (id) (open-drawer id)))`, and a window in front that shows the tab 1
- **WHEN** the agent of the tab 1 reports `blocked`
- **THEN** the drawer of the tab 1 opens

#### Scenario: Others are done or report an error

- **GIVEN** functions of `:tab-done` and `:tab-error`, and a window in front that shows the tab 1, which is `blocked`
- **WHEN** the agent of the tab 2 reports `done` and that of the tab 3 `error`, and the person answers the tab 1 a minute later
- **THEN** neither function runs before the answer, and both run after it

#### Scenario: Three agents are done

- **GIVEN** `(add-hook :tab-done (lambda (id) (select-tab id)))`, and a window in front that shows the tab 1, whose agent works
- **WHEN** the agents of the tabs 2, 3 and 4 report `done` within a second, and the person does nothing
- **THEN** the window shows the tab 4, and the tabs 2 and 3 are not marked as seen

#### Scenario: The window is behind another app

- **GIVEN** the function of the first scenario, and a window behind another app that shows the tab 1, which is `blocked`
- **WHEN** the agents of the tabs 2 and 3 report `blocked`
- **THEN** the window shows the tab 3

### Requirement: A function that began before the person leaves the window to them

When the person is busy in the window, as `A function of a moment waits while the person is busy in the window` names it, at the moment at which a function of a moment that runs would change it, the tab that is shown and the terminal that has the keyboard stay. The same holds when the window in front shows a tab that is `blocked`, and the function does not run for that tab. `select-tab`, `focus`, `close-window`, `close-settings`, `close-tab` of the tab that is shown and `close-drawer` of the drawer that has the keyboard then give a refusal with the reason `person-busy`. A tab that the function opens comes into the list and is not shown, and a drawer that it opens does not get the keyboard. Every other call does what it does for a person who is away, such as `set-font-size!` and `scroll-to`. No notice tells of it, and the log names the function that was refused.

#### Scenario: The person begins a line while the function waits

- **GIVEN** a function of `:tab-blocked` that opens a tab and then calls `(select-tab id)`, and a holder that answers after 5 seconds
- **WHEN** the agent of the tab 2 reports `blocked`, the person types `fix the` into the tab 1 two seconds later, and ` bug` and Return 20 seconds after that
- **THEN** the window shows the tab 1 all the time, whose program gets the whole line, the new tab stands in the list, `(select-tab id)` gives `person-busy`, the log names `select-tab`, and no notice appears

#### Scenario: A drawer, the keyboard and the window

- **GIVEN** a function of `:tab-done` that calls `(open-drawer id)` for the shown tab and then `(focus :drawer)` and `(close-window)`, and a holder that answers after 5 seconds
- **WHEN** the person begins a line in the agent terminal 2 seconds after the tab reports `done`
- **THEN** the drawer opens, the agent terminal gets each letter, the window stays, and `focus` and `close-window` give `person-busy`

#### Scenario: The person is busy without a line

- **GIVEN** a function of `:tab-done` that opens a tab and then calls `(select-tab id)`, and a holder that answers after 5 seconds
- **WHEN** the agent of the tab 2 reports `done`, and a second before the answer the person clicks into the tab 1, and in other cases turns the wheel, holds a button, composes a syllable, and opens the command palette
- **THEN** the window shows the tab 1, and `(select-tab id)` gives `person-busy`

#### Scenario: The shown tab begins to wait for an answer meanwhile

- **GIVEN** the same function, and a window in front that shows the tab 1
- **WHEN** the agent of the tab 2 reports `done`, and that of the tab 1 `blocked` before the holder answers, and the person does nothing
- **THEN** the window shows the tab 1, and `(select-tab id)` gives `person-busy`

#### Scenario: The size of the letters and the place of the scrolling

- **GIVEN** a function of `:tab-done` that opens a tab and then calls `(set-font-size! 18)` and `(scroll-to :start)`, and a holder that answers after 5 seconds
- **WHEN** the agent of the tab 2 reports `done`, and the person begins a line in the tab 1 two seconds later
- **THEN** the letters are 18 points high, the terminal of the tab 1 shows its first rows, and its next letter brings the last ones back

#### Scenario: What the person types into is not closed

- **GIVEN** a function of `:tab-done` that opens a tab and then calls `(close-tab 1)`, and in other cases `(close-drawer 1)` and `(close-settings)`, and a holder that answers after 5 seconds
- **WHEN** the agent of the tab 2 reports `done`, and the person begins a line in the tab 1 two seconds later, and in the other cases one in its drawer, and opens the settings
- **THEN** the tab 1, its drawer and the settings stay, the call gives `person-busy`, and the program of that terminal gets the whole line

#### Scenario: Another tab is closed meanwhile

- **GIVEN** a function of `:tab-done` that opens a tab and then calls `(close-tab id)`, and a holder that answers after 5 seconds
- **WHEN** the agent of the tab 2 reports `done`, and the person begins a line in the tab 1 two seconds later
- **THEN** the tab 2 is closed, and the program of the tab 1 gets the whole line

#### Scenario: The person stays away

- **GIVEN** the function of the first scenario
- **WHEN** the agent of the tab 2 reports `blocked`, and the person does nothing
- **THEN** the window shows the tab 2 after the answer of the holder

### Requirement: A function of a moment adds nothing to a line of the person

While a line stands in the drawer of a tab, `(send-text id :drawer text)` in a function of a moment sends nothing and gives a refusal with the reason `person-busy`. The text of its refusal is `서랍에 치던 줄이 있어서 글을 보내지 않았어요`.

#### Scenario: A command that was not sent

- **GIVEN** `(add-hook :tab-done (lambda (id) (send-text id :drawer "git status\n")))`, and a person who typed `rm -rf build` into the drawer of the tab 1 and then clicked into its agent terminal
- **WHEN** the tab 1 reports `done` 10 seconds after the last letter
- **THEN** the shell gets nothing, and a notice shows `:tab-done 함수: 서랍에 치던 줄이 있어서 글을 보내지 않았어요`

#### Scenario: The line was sent, or left

- **GIVEN** the same function, and a person who pressed Return after the line, and in another case typed its last letter a minute ago
- **WHEN** the tab 1 reports `done`
- **THEN** the shell gets `git status`

### Requirement: A key right after a function changed the window brings back what was there

A key or a text that the person gives less than a second after a function of a moment showed another tab, or moved the keyboard to another terminal, first brings back the tab and the terminal with the keyboard that were there before, and then does there what it does. A key that a command is bound to does the same, and so does an item of the menu bar. When functions changed the window one after the other, each less than a second after the one before, what was there before the first of them comes back. When that terminal is gone, the key, the text or the item does nothing. A click that the person made since ends this. Nothing else that the function did is taken back.

#### Scenario: Return is pressed as the tab changes

- **GIVEN** a window that shows the tab 1, and a tab 2 whose agent asks for a permission
- **WHEN** a function of `:tab-blocked` shows the tab 2, and the person presses Return 300 milliseconds later
- **THEN** the window shows the tab 1, whose program gets the Return, and that of the tab 2 gets nothing

#### Scenario: The person types on

- **WHEN** a function shows the tab 2, and the person types a letter 300 milliseconds later and one more each 300 milliseconds after it
- **THEN** the window shows the tab 1 from the first letter on, and its program gets each letter

#### Scenario: The second is over

- **WHEN** a function shows the tab 2, and the person types `l` 900 milliseconds later, and in another case 1,100 milliseconds later
- **THEN** the program of the tab 1 gets the first `l`, and that of the tab 2 the second

#### Scenario: The key of a command

- **GIVEN** a function of `:tab-done` that shows the tab 2
- **WHEN** the person presses the key of `탭 닫기` 300 milliseconds later, and in another case the key that shows the tab 3 and then `l`
- **THEN** the command closes the tab 1 as it does without the function, and in the other case the program of the tab 3 gets the `l`

#### Scenario: Two functions in a row

- **WHEN** a function shows the tab 2 and the next one the tab 3 within half a second, and the person types `l` 300 milliseconds after that, and in another case the next one comes after 900 milliseconds and the `l` 600 milliseconds after it
- **THEN** the window shows the tab 1, whose program gets the `l`

#### Scenario: The tab from before is closed

- **WHEN** a function shows the tab 2 and closes the tab 1, and the person presses Return 300 milliseconds later, and in another case the key of `탭 닫기`
- **THEN** no program gets the Return, no tab is closed by the key, and the window shows the tab 2

#### Scenario: The keyboard was in the drawer

- **GIVEN** a person whose keyboard is in the drawer of the tab 1
- **WHEN** a function shows the tab 2, and 300 milliseconds later the person dictates `ls`, and in another case chooses `붙여넣기` from the menu bar with `ls` on the clipboard
- **THEN** the window shows the tab 1, the shell of its drawer gets `ls`, and the drawer has the keyboard

#### Scenario: The drawer opens by itself

- **WHEN** a function of `:tab-done` opens the drawer of the shown tab, and the person presses `l` 300 milliseconds after it opened
- **THEN** the agent terminal gets the `l`, the shell of the drawer gets nothing, and the drawer stays open

#### Scenario: A click

- **WHEN** a function shows the tab 2, and the person clicks into its terminal, and in another case the row of the tab 3, and presses `l` at once
- **THEN** the program of the tab 2 gets the `l`, and in the other case that of the tab 3

### Requirement: No function runs for a tab that asks no more

When the first function for a tab can start, and the tab is closed, or has another status or another kind of `blocked` than the one with which it began to ask, none of its functions runs for that moment. The same holds for a `done`, and for an `error` of an agent that has ended, that the person saw, in this window or on another device, while the window does not show its tab. Functions whose first one started all run. The functions of a tab that asks anew before the first of them started run once.

#### Scenario: The person answered meanwhile

- **GIVEN** two functions of `:tab-blocked` that wait because a line is begun
- **WHEN** the agent of their tab gets its answer on another device and reports `working`, and the person then types nothing for two minutes
- **THEN** neither runs

#### Scenario: The tab asks with something else

- **GIVEN** functions of `:tab-blocked` and `:tab-error` that wait because a line is begun
- **WHEN** the agent of their tab, which is `blocked`, reports `error`, and the person then types nothing for two minutes
- **THEN** the function of `:tab-error` runs, and that of `:tab-blocked` does not

#### Scenario: The tab waits for another kind of answer

- **GIVEN** a function of `:tab-blocked` that waits because a line is begun, for a tab that is `blocked` with the kind `permission`
- **WHEN** the agent of that tab reports `blocked` with the kind `question`, and the person then types nothing for two minutes
- **THEN** the function runs once

#### Scenario: The tab is closed

- **WHEN** the tab of a function that waits is closed
- **THEN** the function does not run

#### Scenario: A done that was seen in passing

- **GIVEN** a function of `:tab-done` that waits for the tab 3, because the person clicks through the tabs
- **WHEN** the person shows the tab 3 for 1.5 seconds, then the tab 1, and then does nothing
- **THEN** the function does not run

#### Scenario: An error of an ended agent that was seen in passing

- **GIVEN** a function of `:tab-error` that waits for the tab 3, whose agent reported `error` and ended, because the person clicks through the tabs
- **WHEN** the person shows the tab 3 for 1.5 seconds, then the tab 1, and then does nothing
- **THEN** the function does not run

#### Scenario: A done that was seen on another device

- **GIVEN** a function of `:tab-done`, a window that shows the tab 1, and a viewer on another device that has looked at the tab 2 for a minute
- **WHEN** the agent of the tab 2 reports `done`
- **THEN** the function does not run

#### Scenario: A done that was seen in the shown tab

- **GIVEN** a function of `:tab-done`, and a person who pressed Return in the tab 1 a moment before its agent reports `done`
- **WHEN** the person looks at the tab 1 and does nothing
- **THEN** the function runs 2 seconds after the Return

#### Scenario: The first function takes long

- **GIVEN** two functions of `:tab-done`, of which the first shows the tab and waits 3 seconds for the holder
- **WHEN** a tab that is not shown reports `done` in a window in front
- **THEN** the second runs too

#### Scenario: The tab works again after the first function started

- **GIVEN** two functions of `:tab-done`, of which the first waits for the holder
- **WHEN** the agent of the tab reports `working` in that time
- **THEN** the second runs too

#### Scenario: The same tab is done twice

- **GIVEN** a function of `:tab-done` that waits for a tab, whose agent then reports `working` and `done` again while the person types
- **WHEN** the person is not busy any more
- **THEN** the function runs once for that tab

#### Scenario: The same tab asks anew

- **GIVEN** a function of `:tab-blocked` that waits for a tab, whose agent then reports `working` and `blocked` again while the person types
- **WHEN** the person is not busy any more
- **THEN** the function runs once for that tab

### Requirement: The functions of a moment run one after the other

The functions that are added to one moment run in the order in which the files add them. Those of a tab that began to ask earlier run first, whatever the moment. A function starts when no command and no expression runs or waits for its turn. Each runs as a command of its own, within the limits of a command. What waits is not counted among the commands that wait.

#### Scenario: Two functions of two tabs

- **GIVEN** two functions of `:tab-done` and one of `:tab-error`, each of which logs its name and its argument, and a person who is busy
- **WHEN** the tab 3 reports `done` and then the tab 1 `error`, and the person is not busy any more
- **THEN** the log has the first function with the 3, the second with the 3, and that of `:tab-error` with the 1

#### Scenario: The first waits for the holder

- **GIVEN** two functions of `:tab-done`, of which the first opens a tab and logs `first` and the second logs `second`
- **WHEN** a tab reports `done`, and the holder takes 2 seconds to answer the opening
- **THEN** the log has `first` and then `second`

#### Scenario: A command and an expression before it

- **GIVEN** a command that waits for the holder, and in another case an expression that does
- **WHEN** a tab reports `done`
- **THEN** its function runs after the command and after the expression have ended

#### Scenario: A function that does not end

- **WHEN** the first of two functions of `:tab-done` calls itself without an end
- **THEN** it ends with the error `limit-steps` of a command, and the second runs

#### Scenario: Many wait

- **GIVEN** three functions of `:tab-done`, a person who is busy, and 30 tabs that report `done`
- **WHEN** the person presses the key of a command, and is then not busy any more
- **THEN** the command runs, no notice says that too many commands wait, and each function runs for each tab

### Requirement: A function that fails ends alone

An error in a function of a moment ends that function and shows a notice. What it did before stays, the other functions run, and the function runs again when a tab begins to ask anew. The notice is the word of the moment, `함수를 끝내지 못했어요`, and the place and the words that the notice of a command that fails has. A refusal that the function ends with shows a notice where that of a command does: the word of the moment, `함수:`, and the text of the refusal. The line of the error in the log begins with the moment.

#### Scenario: An error in the first of two

- **GIVEN** two functions of `:tab-blocked`, of which the first opens the drawer and then divides by zero, and the second logs its argument
- **WHEN** a tab reports `blocked`, then `working`, and then `blocked`
- **THEN** the drawer is open, and each time a notice shows `:tab-blocked 함수를 끝내지 못했어요.`, the file, the line and the column of the division and `계산할 수 없는 수예요`, the log names `:tab-blocked`, and the second function logs its line

#### Scenario: What stands after the error

- **GIVEN** a function of `:tab-blocked` that divides by zero and then opens the drawer
- **WHEN** a tab reports `blocked`
- **THEN** the drawer stays closed

#### Scenario: A refusal

- **WHEN** the last form of a function of `:tab-done` is `(open-tab)`, and the holder answers `too-many-tabs`
- **THEN** a notice shows `:tab-done 함수:` and the text that the spec `tabs` has for `too-many-tabs`

#### Scenario: A refusal that shows no notice

- **WHEN** a function of `:tab-done` calls `(open-tab)` and then `(log-message "after")`, and the holder answers `too-many-tabs`; and in another case the last form is `(open-tab)`, and the connection to the holder ends before its answer
- **THEN** no notice speaks of the function, and in the first case the log has the line `after`

### Requirement: A function of a moment does nothing that asks for a person

In a function of a moment, and in each function that it calls, a call that gives an agent text, or that opens something in which a person types or chooses, gives a refusal with the reason `no-person` and does nothing else. These calls are `(send-text id :agent text)`, `paste`, `open-find`, `open-command-palette`, `open-settings`, `edit-name`, `show-menu`, `choose-folder`, `choose-font`, `edit-configuration` and `toggle-quick-terminal`. Text for the drawer is sent as the spec `lisp` says. A tab whose programs still run is not closed: `close-tab` gives the refusal `needs-confirmation`, no question opens, and the text of the refusal is `실행 중인 작업이 있어서 탭을 닫지 않았어요`. The text of the reason `no-person` is `사람이 누른 명령에서만 할 수 있어요`, with the name of the function after a colon.

#### Scenario: An answer that no person gave

- **GIVEN** `(define (answer id) (send-text id :agent "1\n"))` and `(add-hook :tab-blocked (lambda (id) (answer id)))`
- **WHEN** an agent reports `blocked` with the kind `permission`
- **THEN** the agent gets no input, and a notice shows `:tab-blocked 함수: 사람이 누른 명령에서만 할 수 있어요: send-text`

#### Scenario: An answer from the clipboard

- **GIVEN** a function of `:tab-blocked` that shows the tab, gives the keyboard to its agent and calls `(paste)`, and a clipboard that holds `1`
- **WHEN** an agent reports `blocked` with the kind `permission`
- **THEN** the agent gets no input, and a notice names `paste`

#### Scenario: The quick terminal

- **GIVEN** a person who types into the quick terminal, and a function of `:tab-done` that calls `(toggle-quick-terminal)`
- **WHEN** a tab of the main window reports `done`
- **THEN** the quick terminal stays shown, its program gets each letter, and a notice of the main window shows `:tab-done 함수: 사람이 누른 명령에서만 할 수 있어요: toggle-quick-terminal`

#### Scenario: The quick terminal is hidden

- **GIVEN** a hidden quick terminal, and the same function
- **WHEN** a tab of the main window reports `done`
- **THEN** the quick terminal stays hidden, and the same notice appears

#### Scenario: Something in which a person types or chooses

- **GIVEN** a function of `:tab-done` whose one form is `(open-find)`, and in other cases `(open-command-palette)`, `(open-settings)`, `(edit-name id)`, `(show-menu (list "메뉴"))`, `(choose-folder "폴더" (quote open))`, `(choose-font (quote use))` and `(edit-configuration)`
- **WHEN** a tab reports `done`
- **THEN** nothing opens, the keyboard stays where it is, and a notice names the function

#### Scenario: A tab whose programs still run

- **GIVEN** `(add-hook :tab-blocked (lambda (id) (close-tab id)))`
- **WHEN** the agent of a tab reports `blocked`
- **THEN** the tab stays, no question opens, and a notice shows `:tab-blocked 함수: 실행 중인 작업이 있어서 탭을 닫지 않았어요`

#### Scenario: A tab whose agent has ended

- **GIVEN** `(add-hook :tab-done (lambda (id) (close-tab id)))`
- **WHEN** the holder takes the closing of a tab that reports `done` without a question
- **THEN** the tab is closed

#### Scenario: The same by a key

- **GIVEN** a command that calls `answer` of the first scenario for the shown tab
- **WHEN** the person presses its key
- **THEN** the agent gets the text

#### Scenario: A line for the drawer

- **GIVEN** `(add-hook :tab-done (lambda (id) (send-text id :drawer "git status\n")))`, and a tab whose drawer has a shell
- **WHEN** the agent of that tab reports `done`
- **THEN** the shell runs `git status`

### Requirement: A function of a moment leaves the window where it is

A function of a moment brings no window in front of another app, and opens none that is closed or minimised. What it changes is there when the person comes to the window.

#### Scenario: The window is behind, closed or minimised

- **GIVEN** `(add-hook :tab-blocked (lambda (id) (select-tab id)))`, and a window that shows the tab 1 behind another app, and in other cases is closed and minimised
- **WHEN** the agent of the tab 2 reports `blocked`, and the person opens the window a minute later
- **THEN** the other app stays in front and no window opens before the person opens it, and then the window shows the tab 2

### Requirement: The functions run in the main window alone

The functions of a moment run for the tabs of the main window. The quick terminal runs none. The check of a configuration and the page that draws it run none.

#### Scenario: The quick terminal stands beside the window

- **GIVEN** a function of `:tab-done` that logs its argument, and a quick terminal that is shown
- **WHEN** the agent of a tab of the main window reports `done`
- **THEN** the log has one line of it

#### Scenario: A configuration is checked and drawn

- **WHEN** `hanji-app check` reads a configuration that adds to `:tab-done` a function that divides by zero, and the page draws that configuration
- **THEN** both end as they do without that form
