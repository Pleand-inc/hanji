# Design

## Who knows what

`Definitions` of `hanji-configuration` keeps the functions in the order of the files, each with its moment and its place in the text, as it keeps the commands. Loading checks the word of the moment and that the function takes one argument.

`Announcing` of `hanji-app` finds today which tab begins to ask and with what. It tells VoiceOver and the calls of `attention`. The functions of a moment take the same finding, so that one thing says when a tab asks. Its result gets the moment beside the words for a person, because the words are the same for no two kinds of `blocked` and the moment is one for all. The moments have an `Announcing` of their own: the one of `attention` passes over a `done` that the holder gives as seen, and a moment does not. The holder gives the `done` of a tab that has been shown for a second as seen in the same message that brings it, so a finding that passes over it would never see the `done` of the shown tab. It also knows which agents the holder told of since the window was attached, because the holder tells the list before the terminals, and a status from before would otherwise look new.

`person.rs` of the session, new, keeps the last act of the person and the lines that they began, for each terminal the time of the last text or key that its program got. `moments.rs`, new, keeps what waits: the tab, what it asks for, and the count of the functions that ran for it. It hands the runtime one function at a time, when no command and no expression runs or waits for its turn and the person is not busy. Before the first function of a tab it looks whether the tab still asks for the same.

The runtime runs a function of a moment as it runs a command, and the command that runs holds its moment. The refusals with the reasons `no-person` and `person-busy` look at it. What it asks of the window goes there as `Effect::DoInAMoment`, and the session then opens no question, gives a new drawer no keyboard and remembers what the window showed before.

## Why one at a time

A function that is handed to the row of the commands starts when its turn comes. The person may have begun to type by then, because the command before it waited for the holder. Handing over one function at the moment at which it can start keeps the promise on typing without a second rule in the row.

## When the person is busy

- The 2 seconds are counted from the last key, text, press or turn of the wheel that the window got. No record gives a number for it. The number is one constant, and the spec names it.
- Two seconds are no proof that a person stopped: many stop in the middle of a prompt. So a line that was begun and not sent holds the function back for a minute. The app does not see what stands in the line of a shell or of an agent, and the arrow up brings one back without a letter, so each key that the program gets counts. Escape and Control-C are left out, because they end what stands there. An answer to an agent is often one key without a Return, so the line of an agent that waited ends when the agent goes on. A program that takes single letters, such as `less`, leaves such a line too, which is why it ends by itself.
- A tab that is `blocked` and shown holds back the functions of other tabs. The person reads its question, and a Return that they are about to press would answer the question of another agent.
- What is open counts by itself, because a person who reads the command palette presses nothing for longer than 2 seconds.
- A person who begins to press a key at the moment at which the window changes cannot be seen before. The first key within a second brings back the tab and the keyboard that were there, and goes there. No record gives a number for this second either.
- A function may wait for the holder, and the person may begin to type in that time. The same look is taken again when the function would change the window, and the window stays. The function goes on, because what it does elsewhere, such as opening a tab, takes nothing from the person. Holding the function back instead would keep the keys of commands waiting behind it.
- The same holds for what the person types into: `close-tab` of the shown tab, `close-drawer` of the drawer with the keyboard and `close-settings` take it away as `select-tab` does.
- A shown tab that begins to wait for an answer while a function runs keeps the window too, for the reason for which it holds back a function that has not begun.
- While the panel of macOS for a folder is open, macOS gives the keyboard to that panel, and the app cannot tell this from another app in front. A function starts then. The panel stays, and what the person types goes to it.
- In a window that is not in front nobody types, so nothing is waited for. A question that stands in it is still waited for, because a function that shows another tab would take the question from its tab.

## Decisions

- **Three moments, one for each status that asks.** The approved drawing shows `:tab-blocked` and `:tab-done`. `:tab-error` is the third status with which a tab asks for the person, and a person who adds a function for the two meets the third. Left out: a tab that opens, closes or begins to work, and a change of the look of the system. No need for them is recorded, and a word can be added later.
- **The name `add-hook`** is the one of Emacs and of the drawing. The order is the order of the files. Emacs puts a new function first unless it is told otherwise; here the files are read from the top, and so do the functions run.
- **No text to an agent without a person.** An agent asks for a permission so that a person decides. With `send-text` in a function of `:tab-blocked`, one line in a file would answer each of these questions, also those of an agent that wrote that line itself. `(paste)` would do the same. And a function of `:tab-done` that gives the agent its next task would go on without an end. The refusal can be taken back later; an answer that was given cannot.
- **Nothing opens in which a person types or chooses.** The rule on a key right after the change brings back a tab and a terminal. It would have to close a field, a menu of macOS or a panel too, and a Return that reaches the question before a tab closes ends the programs of that tab. No use for such a call from a moment was named. The refusal can be taken back later, call by call.
- **`(toggle-quick-terminal)` is refused.** The quick terminal is another process, and the window does not know whether the person types there.
- **No text into a line that stands in a drawer.** `git status` behind `rm -rf build` runs something that neither the person nor the file wrote. After a minute the line counts as left, as it does for the window, because a program that takes single letters leaves such a line too, and the function would be refused for ever.
- **A closing that is refused shows a notice.** For a command the question is open and there is no notice. Here no question opens, so nothing else would tell of it.
- **A function that fails stays added.** Emacs takes a failing function off some hooks, because they run at each key. A tab asks far less often, and the notice says each time what is wrong until the file is mended.
- **What waits is dropped when a configuration comes into force.** The functions of the old one are gone, and those of the new one were written after the tab asked.

## Rejected

- Keys that go to the tab from before while the window goes on showing the new one. The person would type into a tab that they do not see, and the key of `탭 닫기` would close the new tab.
- A function for another tab that waits while the shown tab is `done`. Nothing says that the person is finished with a tab that is done, so the function would wait without an end. A tab that was shown for less than a second keeps its mark, as the spec `attention` says, so nothing is lost.
- A function that runs at once while the person types, with the keyboard left on the tab that they type into. The window would show one tab and the letters would go to another.
- The functions as commands by their names, `(add-hook :tab-done 'open-the-drawer)`. A command gets its values where a key or a click is written, and the number of the tab is known only at the moment. A lambda that calls the function of the command does the same.

## The questions of the design levels

- Screens: nothing new is drawn. The notices of a function are those of a command, and begin with the word of the moment.
- Data and services: none is touched. Nothing is kept on the disk.

## Scenario review

Two searches were made. The first read the 11 requirements of `events` and `lisp` in their first version: 55 clauses, of which 21 were not shown or in part, and 9 behaviors. `events` was then written anew for what this search and the look before the build returned. The second read the three requirements that the look changed: 18 clauses, of which 9 were not shown or in part, and 6 behaviors. A fourth search, after the build, read `A function of a moment waits while the person is busy in the window` and `A function that began before the person leaves the window to them`: 14 clauses, of which 4 were not shown in part, and 3 behaviors. A third search read two requirements: the one on a key right after the change, which was written anew after the second, and the one on what asks for a person, to which the calls that open something were added while the code was read. It returned 15 clauses, of which 5 were not shown or in part, and 4 behaviors. A fifth, after a trial of the built app, read `No function runs for a tab that asks no more`, to which the trial had added the `done` that was seen on another device: 6 clauses, of which 3 were not shown or in part, and 2 behaviors. A sixth, after the look at the built app, read `A function that fails ends alone`, whose notices the look had changed: 9 clauses, of which 4 were not shown or in part, and 2 behaviors.

Ended: 2027-01-01T12:26:29Z

Ended: 2027-01-01T12:38:45Z

Ended: 2027-01-01T13:53:20Z

Ended: 2027-01-01T14:47:23Z

Ended: 2027-01-01T15:09:59Z

Cut:

- `A function of a moment runs when its tab begins to ask` was split: what a tab asked for before is a requirement of its own.
- `What waits at the change` was written.
- `A command and a function of a moment add a function` was written in `lisp`, whose two requirements keep each scenario of the main spec.

Added after the first search:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that settles the behavior | What shows or rejects it now |
| --- | --- | --- |
| Each kind of `blocked`, and none | | Each moment |
| A function with two arguments | | A function that takes another count of arguments |
| One function added twice runs once | Each form adds one function more | One function twice |
| A closed or minimised window opens by itself | It opens none that is closed or minimised | The window is behind, closed or minimised |
| Attaching again | | What asked before |
| A notice for a function that was dropped | No notice says so | What waits at the change |
| A press, the wheel, what is open in a window behind, a question there, a click | | The mouse and the wheel; Another app is in front; A question stands in a window behind another app; A key and a click meanwhile |
| The tab changes under the letters while a function waits for the holder | The requirement on a key right after the change | The person types on |
| `(toggle-quick-terminal)` hides the quick terminal under the letters | The refusal `no-person` | The quick terminal |
| A tab that asks with something else by then | | The tab asks with something else |
| A `done` of the shown tab is seen before its turn; the second function after a seen `done` | Only a `done` whose tab is not shown any more starts none; functions whose first one started all run | A done that was seen in the shown tab; The first function takes long |
| The row with commands and expressions, the limits, tabs with several functions | | A command and an expression before it; A function that does not end; Two functions of two tabs |
| More than 64 functions wait | What waits is not counted among the commands that wait | Many wait |
| The sentence and the place of an error, what stays after it, a refusal | | An error in the first of two; A refusal |
| A called function that sends | In each function that it calls | An answer that no person gave |
| `(paste)` gives the agent an answer | The refusal `no-person` | An answer from the clipboard |
| The page that draws a configuration | | A configuration is checked and drawn |

Added after the second search:

| The clause or the behavior | The sentence that settles the behavior | What shows or rejects it now |
| --- | --- | --- |
| A pasted text, Shift-Return | A line is begun by text that was typed or pasted, until a Return without Shift or Option | A line that is pasted or goes on |
| A button held still; a line in another terminal; what else is open in a window behind | | The mouse and the wheel; A line that stands in another terminal; Another app is in front |
| The shown `blocked` tab holds back `:tab-done` and `:tab-error`; its own function starts; the person goes to another tab | | Others are done or report an error; The shown tab itself waits; The person goes to another tab |
| A window behind another app waits for its shown `blocked` tab | While a window in front shows such a tab | The window is behind another app |
| The end of the second; the key of a command | A key that a command is bound to does the same | The second is over; The key of a command |
| The key of `탭 닫기` closes the tab that a function just showed | The same sentence | The key of a command |
| A key after the person went to a third tab goes to the tab from before | The key of a command brings back what was there and then runs; a click ends this | The key of a command; A click |

Settled in the work, because nothing written answered them, and told in the report of the unit:

- One function that is added twice runs twice.
- A function opens no window that is closed or minimised.
- No notice tells of a function that was dropped.
- What waits has no limit of its own beside 64 functions and the count of the tabs.
- A line that was begun holds a function back for one minute, and not for ever. The sentence of the proposal was made to say it.
- Three tabs that are done at once are shown one after the other.
- A key without a letter, such as an arrow, begins a line as a letter does.
- A shown tab that begins to wait for an answer while a function for another tab runs is not left, and the call gives `person-busy`.
- A tab that asks anew before its first function started runs its functions once, also for a `done`.
- `scroll-to` and `set-font-size!` do what they do also while the person types, because they take neither the tab nor the keyboard.

Added after the third search:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that settles the behavior | What shows or rejects it now |
| --- | --- | --- |
| A text without a key, and a keyboard that was in the drawer | | The keyboard was in the drawer |
| The key of a command when the terminal from before is gone | When that terminal is gone, the key, the text or the item does nothing | The tab from before is closed |
| The refusal `needs-confirmation` | | A tab whose programs still run |
| The refusal of `toggle-quick-terminal`, and a quick terminal that is hidden | | The quick terminal; The quick terminal is hidden |
| The person begins a line while a function waits for the holder, and the rest of the line goes to another agent | The requirement `A function that began before the person leaves the window to them` | The person begins a line while the function waits; A drawer, the keyboard and the window |
| A key goes to the tab that the first of two functions showed | When functions changed the window one after the other, each less than a second after the one before, what was there before the first of them comes back | Two functions in a row |
| A function sends a line that the person began in the drawer | The requirement `A function of a moment adds nothing to a line of the person` | A command that was not sent; The line was sent, or left |
| A refused closing of which nothing tells | The notice is `실행 중인 작업이 있어서 탭을 닫지 않았어요` | A tab whose programs still run |

Added after the fourth search:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that settles the behavior | What shows or rejects it now |
| --- | --- | --- |
| A line in a drawer that has the keyboard | | A line in the drawer that has the keyboard |
| A composition, a menu, the panel of the computers and a held button in a window behind; a function that waits already when the person goes to another app | | Another app is in front; The person goes to another app while a function waits |
| A person who is busy without a line while a function waits for the holder | | The person is busy without a line |
| The refusal of `focus` and `close-window` | | A drawer, the keyboard and the window |
| The arrow up brings a line back, and the window changes 2 seconds later | A key begins a line too, but Return, Escape and Control-C; the line of an agent that waited ends when its tab gets another status | A line that a key brought back; Escape and Control-C; The person answers the first |
| The shown tab begins to wait for an answer, and a function that waited for the holder leaves it | The same holds when the window in front shows a tab that is `blocked`, and the function does not run for that tab | The shown tab begins to wait for an answer meanwhile |
| `scroll-to` and `set-font-size!` change the window while the person types | Every other call does what it does for a person who is away | The size of the letters and the place of the scrolling |

Added after the fifth search:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that settles the behavior | What shows or rejects it now |
| --- | --- | --- |
| Another kind of `blocked` | | The tab waits for another kind of answer |
| None of several functions runs | | The person answered meanwhile |
| A second function runs after the tab asks no more | | The tab works again after the first function started |
| The function of an `error` runs for an agent that ended and whose tab the person looked at, although its row shows `■`. The code did so, and was mended | The same holds for an `error` of an agent that has ended | An error of an ended agent that was seen in passing |
| A function runs twice for a tab that is done twice while it waits | The functions of a tab that asks anew before the first of them started run once | The same tab is done twice; The same tab asks anew |

Added after the sixth search:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that settles the behavior | What shows or rejects it now |
| --- | --- | --- |
| The error ends the function | | What stands after the error |
| The column and the words of the error | | An error in the first of two |
| A refusal that is not the result, and one on a lost connection | | A refusal that shows no notice |
| The log names the moment of a refusal too. The code names it for an error alone, and the line of a refusal has its place in the file | The line of the error in the log begins with the moment | An error in the first of two |

Dropped:

- The notice of a function that failed leaves after 6 seconds while nobody is at the window: the spec `window`, `A notice leaves by itself`. It is named in the limits.
- The notice of a second function that failed covers that of the first: the spec `window`, `The latest notice covers an earlier one`. It is named in the limits.
- `lisp`: the four places that are no functions, and the reasons that the specs `tabs` and `holder` give. Both are sentences that the unit does not change, and the specs `tabs` and `holder` show their own reasons.

Not searched: what the six reviews added, the requirement on a line in the drawer among it.

## Use as the user

### The look before the build

The run was handed the two users, what each came for, and the sections on what changes, what stays and the limits of the proposal in its first version. Not recorded were: what the developer uses today for a thing that runs by itself when an agent waits, and what the agent that writes `init.scm` uses. The run started nothing and compared with Emacs from general knowledge.

| What the run met | What was done |
| --- | --- |
| A stop of 2 seconds in the middle of a prompt is common, and the next Return reaches an agent that waits for a permission | A line that was begun holds the function back for a minute, and a key within a second after the change brings the tab back |
| Scrolling and selecting are not named | They count as pressing |
| Typing in another app, and whether the window comes forward | It comes forward never, and waits for nothing there |
| Whether the drawer takes the keyboard | It does as by a command; a key within a second goes back to the agent |
| Three agents that ask within a minute run past the person | While the shown tab is `blocked`, functions of other tabs wait |
| The way back after a jump | Left. The row of the tab in the list is there, and the person wrote the jump themselves |
| How a function learns that the tab is shown, its name or its folder | `(view)` gives it; the proposal says so |
| A look at a tab that is done within the wait | A `done` that was seen and left starts none |
| Saving again: what becomes of the earlier function | The saved file takes the place of what it held; the proposal says so |
| Which of three functions failed | The notice has the file and the line |
| A wrong word for a moment | An error when the file is read; the proposal says so |
| The first trial with an agent that waits already does nothing | The proposal says that a function runs when a tab asks the next time. That the spec `attention` treats the calls in the same way is why it stays |
| A sign that a function waits | Left, and named in the limits |
| Stopping for an hour of quiet work | Left. A command that sets a value of `define-value`, which the function reads, does it |
| A change to another computer whose agents wait | The list shows them, as the spec `attention` says |
| Fewer moments than the hooks of Emacs; none for all three together | Left. No need for another is recorded, and a word can be added later |
| Where an agent learns of `add-hook` | `hanji names`, which the guide in the folder of the configuration names, lists it |
| What an agent can read of a failure; whether saving is enough; the version | The guide names `hanji check` and the saving. The log names the moment. An older hanji ends the loading with the unknown name |
| A way to start a moment by hand | Left. `(f 2)` in the field of the commands runs a function that has a name |
| When the refusal of `send-text` comes | At the moment. The notice names the function |
| Which version has it, and what becomes of the running agents at an update | Not of this unit: the specs `releases` and `update-command` are the place for it |

No run looked at the mends.

### The look after the build

The run was handed the two users, what each came for, 12 pictures of the window on a Mac of GitHub in which another program typed, and what `hanji names` and `hanji check` printed with the guide of the folder. Not recorded was what each user uses today for a function that runs by itself. The built product was not started for it, as hanji for macOS takes the screen and the keyboard of the person at the computer.

| What the run met | What was done |
| --- | --- |
| The entry of `add-hook` in `hanji names` names `:tab-done` alone, and does not say which calls such a function may make | Mended. The entry names the three moments and what the function calls |
| The notice of a failed function speaks of a command that nobody gave, and the notice of a refused call does not say that a function made it | Mended. Both begin with the word of the moment: `:tab-error 함수를 끝내지 못했어요. init.scm:5:5 …` and `:tab-blocked 함수: 사람이 누른 명령에서만 …` |
| `hanji check` takes a function that answers an agent for good, and the entry of `send-text` does not say that it is refused | The entry says it now. That the check runs no command is the spec `lisp` |
| `open-drawer` gives the drawer the keys, and its entry does not say so | The entry says it now. That the drawer has the keyboard when it has opened is the spec `tabs` |
| The notice of a refused call has no file and no line | Left, as with a refused call of a command. The moment and the name of the call stand there |
| The notice of a failed function does not say what was expected and what was found | Left. The spec `lisp` has the log hold it |
| The guide of the folder does not name functions that run by themselves | Left. It names `hanji names` as the place of every name, as the spec `settings` says |
| The notice on a wrong word does not name the word and the three that stand for it | Left. The spec `lisp` has the log hold it, and `hanji check` prints it |
| `hanji check` prints the name of a good file alone | Left. The spec `lisp` has its status say it |
| A notice lies over lines of the terminal | Left. The spec `window` gives its place |
| Nothing says that a function changed the window, also after work in another app | Left. The approved drawing shows the change alone |
| Nothing shows that a function waits | Left, and named in the limits |
| The window leaves the first tab two seconds after a line was sent | Left. The approved drawing changes the window at once |
| A notification is in no picture | Left. The spec `attention` has it, and whether the Mac of the trial allowed one was not looked at |
| No entry of `hanji names` says what `(view)` holds, so a function for a permission alone cannot be written from it | Left as a finding of `lisp` |
| Neither the guide nor `hanji names` says where the log is | Left as a finding of `settings` |
| The way to the function in the window is in no picture | Left. It is written in a file |

Not tried by the run: several functions for one moment, several tabs that ask at once, the check of the function that failed, the window after a good file was saved, and the item that opens an agent in the folder. Tests hold the first two.

No run looked at the mends.

No look after the build was at the window of Windows 11. A user needs a PC with this version, and a function in `init.scm`.

Ended: 2027-01-01T15:05:29Z
