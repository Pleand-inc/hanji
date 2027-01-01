# Design

## Who knows what

The configuration knows the commands. `Definitions` keeps the title that `define-command` gave beside the function, and the layers give the list of the commands that run without a value: those of the default configuration in their order, each with what a file of the person puts in its place, and then the others of the person. Whether a function can be called without an argument is asked of the function itself, as the check of a key does.

`hanji-app` knows the field and the choice. `command_palette.rs` of the session holds a `TextField`, as the find bar does, and the place of the chosen command. It finds the commands for the text at each turn, so a saved file changes an open list, and gives the part a table. The comparison is a function of two texts in `letters.rs` of `hanji-configuration`: it makes each text a row of letters, in which a syllable stands as the letters that are typed for it.

The part `:command-palette` builds the look, as the other parts do. The row of a command names its command for a click, so a part of a person runs a command in the same way. The key of a row comes from `key-of`, which the line `새 탭` of the agent list uses too.

Whether the palette can open is known to the app alone, and `(open-command-palette)` has to answer at once. So the app tells the runtime before each slice of work that the palette is closed, is open or cannot open, and the runtime also counts a menu, a folder panel and the menu of the fonts that the same slice asked for.

The app gives the place, because the part cannot know the size of the window. Of the numbers of the place, the 72 points over the palette, the 24 beside it and the 344 that it is high at most stand in `hanji-app`. The width stands in the tokens, because the root of the part asks for it.

## More than one part over the window

`LaidOut` held one part over the window: the first start, the find bar or the settings. The palette lies over open settings, which stay, so it holds a list now, and lays the parts out in its order. The pictures, the pointer and VoiceOver read the order from the layout.

## The field

The field of the palette is the field of the find bar: one text with `:find-field #t`, whose rectangle the app fills. One property serves both, because a tree holds the field of its own part, and the find bar and the palette are never open together. The name stays as it is, because files of persons use it.

An empty field showed nothing but the cursor. The palette has to say what is typed there, so the app draws the string of that text while the field is empty. The find bar gives an empty string there and looks as before.

## The keys among the others

The palette stands where the find bar stands in the order of the spec `window`, before the bindings of the configuration. It takes what its field uses, the arrows up and down, Return and Escape. Another key that a binding or an item of the menu has closes it first and then goes its way, so that `cmd+t` is never lost on a person who forgot that the palette is open. The Return that runs a command belongs to the palette until it is let go, so its repeats reach no program.

## What differs from the approved drawing

The approved drawing showed the palette with expressions and with functions on events too, which the next two units build.

- The corners are 10 and the field is 14 points, where the drawing had 12 and 15: these are the tokens that the settings and the first start use.
- The empty field says `명령 이름` and not `명령 이름이나 (식)`, until expressions run there.
- `이름 바꾸기` is `탭 이름 바꾸기`, and `탭 닫기` is `탭이나 서랍 닫기`, because the command closes the drawer when that has the keyboard. Three commands that the drawing left out are in the list: `에이전트와 서랍 오가기`, `새 탭의 폴더 고르기…` and `글꼴 고르기…`.
- The title of the chosen row is bold, because the spec `components` asks that a state is told by more than colour.

## Decisions

| Decision | Reason | Not chosen |
| --- | --- | --- |
| `open-command-palette`, `:command-palette`, in Korean `명령 찾기` | Ghostty, Windows Terminal and VS Code call it a command palette. `찾기` is the word of hanji for finding a text, and the item stands in the same menus | `M-x`, which tells only who knows Emacs; `명령 팔레트`, which says nothing of what it is for |
| `cmd+shift+p`, and `cmd+p` on Windows | The first is the key of Ghostty and of VS Code. On Windows hanji puts Shift to each `cmd`, so `cmd+shift+p` would be Ctrl, Alt, Shift and P there, and `cmd+p` is Ctrl, Shift and P, the key of Windows Terminal | One name for both systems |
| The title is a property of `define-command` | It belongs to the command, and the formatter and `hanji check` read that form already | A form of its own, or a table in the part |
| A default command without a title is not in the list | Those are steps of another command, such as the one that a menu of folders runs, and do nothing useful by themselves | Every command with its name |
| A command of the person without a title is in the list with its name | They wrote it, and the name is theirs | Asking for a title first |
| A command that needs a value is left out | The palette asks for none, and a row that ends in an error helps nobody | The row, which opens a second field |
| The order of the definitions | The same place each time. The default order goes by what is done: opening, showing, moving, closing, the look, the settings | The alphabet; the last used first, which needs something kept on disk |
| Letters as they are typed are compared | A person who types `서랍` sees the list at each letter. The find bar compares whole syllables, because there a beginning of a syllable would light up words that are not meant | The composed form, in which `설` while writing `설정` finds nothing at `서` in `서랍`; the initial consonants of several syllables, which is another way to search |
| A move of the pointer chooses, a resting pointer does not | The arrows would fight with a pointer that happens to lie over the list | The pointer alone, or never |
| A press beside it closes it and does nothing else, and neither does the second click of a double click | So does a menu of the system. A press that also chose a tab would do two things | Closing and pressing what lies there |
| A call of `open-command-palette` by the key or the item that closed the palette leaves it closed | The person who chooses `명령 찾기` while it is open wants it gone, and the key closes it too. Opening it again would empty the field for nothing | The palette opens again, empty |
| VoiceOver gets the title of the chosen command | Return runs a command that a person who does not see the list has to know. The app has the sentence for VoiceOver already, for a tab that asks | Silence, as in the settings, where the cursor of VoiceOver goes to each place by itself |
| The palette closes before the command runs | What the command opens, such as a menu or the settings, takes the keyboard, and a command that looks at what has the keyboard finds what had it before | Closing after it |
| No notice where the palette does not open | A question or a menu is in front of the person | A sentence |
| The chosen command at the same place after a saved file | The list changes under a person only when they save a file, and the row shows what Return runs | The same command, wherever it went |
| The first command is chosen when a saved file brings one into an empty list | Return then runs what the person sees first, as after each change of the text | No choice until an arrow is pressed |
| A click on a notification closes it | The person asked for the tab that calls, and the palette would take what they type there | The palette stays over the other tab |
| It opens over the settings and leaves them open | A person who looks for a command did not ask to close them. `cmd+w` of the list closes them, as the key does | Closing them, as the find bar has to |

## The questions of the design levels

| Level | Question | Answer | Its check |
| --- | --- | --- | --- |
| Screen | Does a change of state move only what the user asked to move? | The palette moves nothing under it, keeps its upper edge while the list grows shorter, and the chosen row moves no text | `command-palette`: "A wide window"; `components`: "The chosen row" |
| Screen | Is there a way back from each state? | Escape, the same key and a press beside it | `command-palette`: "The palette closes without running a command" |
| Screen | What stands there when there is nothing? | `맞는 명령이 없어요` | `components`: "The palette without a command" |
| Content | Does each name say what happens? | The titles are the words of the menus where the menus have the command, and end with `…` where the command asks for something more | `command-palette`: "The list without a configuration" |
| Look | Are the values those of the tokens? | Three new sizes, and for the rest the tokens that are there | `design-tokens`: "The tokens as committed" |
| Catalogue | Does each component name its states and tokens? | `C-19` and `C-20` | `catalog` |

## Scenario review

One run searched the 37 requirements by reading alone: 156 clauses, of which 47 had no scenario in their requirement or were shown in part, and 8 behaviors. Of a requirement that the unit changes in a sentence or a row, it read what is new. It also named two passages that the new entries touch: the text of `J-1`, which joins each entry with a slot, and the scenario of `lisp` that lists the parts which refuse a sample. Both hold the palette now.

Ended: 2027-01-01T09:07:33Z

A second run searched six requirements of `command-palette` that the building had changed: "The command palette opens over the window", "The list holds the commands that run without a value", "A row shows the title of its command and its key", "One command of the list is chosen", "The palette closes without running a command" and "The palette has its place in the upper half of the window". It returned 50 clauses, 8 of them not shown or shown in part, and 4 behaviors.

Ended: 2027-01-01T10:12:22Z

Cut:

- `command-palette` / `The palette does not open over what waits for the person`: written as a requirement of its own, apart from `The command palette opens over the window`, because one says where the key leads to the palette and the other where it does not.
- `command-palette` / `A row shows the title of its command and its key`: taken out of `The list holds the commands that run without a value`, which had held both.
- `command-palette` / `The wheel scrolls what the pointer is over`: written, because neither the choice nor the closing said what a turn of the wheel does.
- `command-palette` / `Return while a syllable is composed`: written, because the spec `finding` lets the first Return end a composition and go on at once, and the palette has to say the same.
- `lisp` / `The command palette holds the place of its field once`: the words of an empty field were put there and not into `components`, because the find bar gets them too.
- No scenario of a main spec was taken out.

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| An open composition ends at the opening | | `command-palette`: "A field of the window is open" |
| No notice where the palette does not open | | "Something waits for the person" |
| Each command has the title of the table | | "The list without a configuration" |
| The name of a command without a title, and a key that carries a value | | "A command without a title, with a key that carries a value" |
| A capital in the title; spaces and hyphens alone | | "A capital in the title", "Spaces and hyphens alone" |
| The arrow up chooses the one before; the list scrolls to its start; the same place after a saved file | | "The arrows", "The text changes", "The list changes by a saved file" |
| The Return of the keypad | | "Return" |
| `복사` and `이모지 및 기호` leave the palette open | | "Items of the menu" |
| A menu, a folder panel, the find bar, the settings and the field of a name close it | | "Something else opens" |
| Keys that delete and that move the cursor, `cmd+c`, and a key of the field that the configuration binds | | "The cursor moves, and a letter is deleted", "The configuration binds a key of the field" |
| The width of the window where the node asks for none; nothing under the palette moves; a sentence under it | | "A palette that asks for no width", "A wide window", "A text and a button under it" |
| Titles of 1 and of 80 characters | | `lisp`: "The shortest and the longest title" |
| The check with an empty field, with `zzz`, with the chosen one of one and of 64 | | "A command palette that fails with the empty field alone", "A part that fails with one of the other arguments" |
| What is composed stands in `:text`; the size and the colour of the field | | "The table of an open palette", "The look of the field of a palette" |
| The call gives `#f` over a question, a folder panel, the panel of the computers and the first start | | "The palette does not open" |
| The item of the menu runs the command that the person defined anew | | `window`: "The item for finding a command" |
| The pair of the rows | | `components`: "Each other pair" |
| The gap, the middle of the height and the shares of a row; the line under the field, its label, its middle, and the look of `맞는 명령이 없어요` | | "The row of a command with a key", "The palette with every command", "The palette with a text", "The palette without a command" |
| VoiceOver says nothing while the arrows choose | "When another command becomes the chosen one, VoiceOver gets its title" | "The title is said" |
| The second click of a double click goes to what lay under the palette | "The second click of a double click whose first one closed the palette does nothing." | "A double click" |
| The item `명령 찾기`, or a key of a command that calls the operation, closes the palette and opens it again | "Where what closed the palette then calls `(open-command-palette)`, as the item `명령 찾기` does, the palette stays closed." | "The item that opens it, and a command of the person" |
| The keyboard goes to the agent when the drawer had it | "After the closing the keyboard is where it was before the opening" | "The drawer had the keyboard" |
| A program on the alternate screen gets cursor keys from the wheel beside the palette | "No program gets a byte for a turn of the wheel while the palette is open." | "A program that takes the mouse" |
| A click on a place without a command closes the palette or moves the cursor | "A press on a place of the palette without a command does nothing" | "A place without a command" |
| The words of the empty field are drawn under a letter that is being composed | `lisp`: "holds nothing, not even a letter that is being composed" | "A letter that is being composed" |
| A selection that is dragged ends at the opening | | "Something is being dragged" |
| The program gets the syllable that was composed | | "A field of the window is open" |
| The first command is chosen at the opening | | "The arrows" |
| `복사` and `이모지 및 기호` act on the field | | "Items of the menu" |
| The panel of the computers closes the palette | | "Something else opens" |
| The distance from the lower edge, and the texts and buttons under the palette, in a window that a person can make | | "A narrow and low window", "A text and a button under it", now in a window of 320 points, the lowest that `window` allows |
| The item `명령 찾기` leaves a closed window away | `window`: "While no part of the window can be seen, as when it is closed or minimised, an item that puts something into it shows the window again and then does its act." The item stands in its list now | `window`: "The other items that put something into the window" |
| No command is chosen when a saved file brings one into an empty list | "or the first one when the list was empty" | "A command comes into an empty list" |
| The palette stays over the tab that a click on a notification shows | "and so does a click on a notification, which shows its tab as the spec `attention` says" | "A notification is clicked" |

Settled by the session, as a rare case, and told in the report:

- A key that is wider than its part of the row is cut. The sentence "A title or a key that is wider than its part is cut" allows it. The part of the key is the third of the row and not the fourth, so that `Ctrl+Alt+Shift+Backspace` fits into the palette of 560 points.

Asked:

- none

Dropped:

- "every command of its list" of "The command palette opens over the window": "The list without a configuration" shows it.
- A default command without a title that the person defines anew without one is not in the list: the requirement says so, and the proposal says it now too.
- The three clauses of "Seven parts describe the window", the one of "A node is made by a function of its kind", the order in "The app places the command palette", the field in "A key goes to one place" and the row of "The default keys act on tabs": scenarios of the requirements that they point to show them.
- What the states of `명령의 줄` and of `명령 찾기` hold: the scenarios of the two requirements on these components build each of them.

Not searched: the scenarios and the sentences that this review added, among them the requirements "VoiceOver says which command is chosen" and "An empty field shows the string of its text".
