# Design

## The causes

- **The keys.** `DoesInAField::of` of `crates/hanji-app/src/text_field.rs` knew `cmd` alone, and a field refused each key with Control. The window program of Windows tells Control alone as Control, and Control with Shift as `cmd`. The specs name the keys of the fields with `cmd`, and no spec says what Control does in a field on Windows.
- **The name of a tab and the panel.** Their two fields did not go through `DoesInAField`. The session looked for the items `복사` and `붙여넣기` of the menu, and every other key with `cmd` reached a field that does nothing with a letter that is pressed with `cmd`. `copy` did not look at the field of the panel.
- **The signs.** Segoe UI and Cascadia Mono have no glyph for U+2699, U+2733 or U+23FA, and the fallback of Windows takes Segoe UI Emoji for them, also where U+FE0E stands behind them. `windows-canvas` draws its glyphs in their colours: its two calls that draw a text always allow coloured glyphs. On macOS CoreText gives the form that Unicode names: asked for the font of each of twelve signs, it gave one without colours for the ten that are text by themselves, and the emoji for U+2B50, for U+231A and for each with U+FE0F.
- **An emoji of several characters.** The first form of the mend named no family for a base with two forms that has a colour of the skin behind it, such as ☝🏽, and left it to the fallback of Windows. That drew it in one colour, in a test on a Windows of GitHub and on Windows 11.

## The change

- `text_field.rs` holds what a key does in a field as one value: pastes, copies, cuts, selects all, takes back, writes, or moves, selects or deletes up to a place. One function reads it from a key as macOS has it, and one from a key as Windows has it, which asks the first for the keys that both have.
- A field keeps what it held before each of its last 50 changes.
- Each of the five fields is asked in one way: the session finds the field that has the keyboard, and the same function writes in it, composes in it, pastes into it and copies from it.
- `hanji-window` asks `hanji-engine`, which has the tables of Unicode, which characters of a text are drawn as text and which as an emoji, and gives each of them its family in the layout of the text. Labels are drawn from a layout too, as cells and fields are.

## Decisions

- **The keys of Windows are read where a field reads its keys, and not in the window program.** The window program does not know whether a field has the keyboard. Rejected: to tell Control with A as `cmd` with A. A terminal would then not get it.
- **`Ctrl` with the right arrow goes to the start of the next word.** That is where [the list of the keys of Windows](https://support.microsoft.com/en-us/windows/keyboard-shortcuts-in-windows-dcc61a57-8ff0-cffe-9796-cb9706c75eec) has it: "Move the cursor forward to the beginning of the next word". `opt` with that arrow goes to the end of a word, as on macOS. Rejected: one stride for both systems.
- **`Ctrl+Insert` and `Shift+Insert` are taken, `Shift+Delete` is not.** The list names the first two beside `Ctrl+C` and `Ctrl+V`, and terminals take them too. For `Shift+Delete` it names the deleting of a file alone.
- **The five fields are mended together.** One set of keys for all fields is what keeps a key from working in one field and not in another.
- **A field takes back its changes.** With a key that selects everything, one more letter loses the whole text, and both systems have `cmd+z` or `Ctrl+Z` for that. Fifty changes are kept, which for the greatest text of a field are 200 KiB, and they are gone when the field closes. Rejected: a key that does again what was taken back. The texts are one line long, and nobody named a need for it.
- **A paste into the name of a tab and into a field of the panel takes the first line**, as the find bar and the palette do. Before, the line ends were left out and the lines stood behind one another as one word.
- **The form of a sign is that which Unicode names, and not that of U+FE0E alone.** An agent writes `✳` and `⏺` without U+FE0E, and macOS draws them as text. Rejected: a list of the signs that agents use. The tables of Unicode are in the repository, and the window program takes them from `hanji-engine`, which depends on `hanji-engine-rules` alone.
- **The glyph comes from Segoe UI Symbol.** On Windows 11 it has a glyph for each of the 371 characters that Unicode 18 lists with two forms. A family of the text that has a glyph goes first, as `▶` of Cascadia Mono, so that a sign looks like the letters beside it.
- **What is selected in a field of the panel stands on the colour of the selection.** It stood on the grey of a chosen row, which on white is `#e5e5e5` and is hard to see behind a word. Rejected: a stronger grey. The three other fields have the colour of the selection.
- **The README names the keys**, because no screen of hanji lists the keys of a field.

## Scenario review

The first run searched 3 requirements with 22 scenarios, and returned 36 clauses, 23 of them not shown or shown in part, and 4 behaviors. After the look as its user and a look at the built app on Windows 11, the three requirements were changed and a fourth was added. The second run searched these 4 with 45 scenarios, and returned 55 clauses, 15 not shown or shown in part, and 5 behaviors. The fields of the find bar and of the palette have a requirement each that lists their keys, and both were changed to name the new ones. The third run searched these 2 with 17 scenarios, and returned 12 clauses, 7 not shown or shown in part, and 4 behaviors, which are the same two for each. After the build a requirement on the colour of what is selected was added, and the scenario of the emoji was made wider. The fourth run searched that requirement and the one on the signs, and returned 11 clauses, 3 not shown or shown in part, and 3 behaviors.

Ended: 2027-01-01T17:14:18Z

Ended: 2027-01-01T17:43:22Z

Ended: 2027-01-01T18:26:49Z

Cut:

- Before the first search: none.
- After it, the requirement on the signs was written again, because the signs in a terminal are drawn as emoji too. Its scenario of a character that Segoe UI Symbol lacks was taken out: the font has each of the 371. The way back of a field was written as a requirement of its own.

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| The keys in each of the five fields; no program gets a byte | | "Each field is selected, copied and pasted over", "Each field is moved through and deleted in", and "Each field" on Windows |
| A bound key other than `cmd+a`, and in each field | | "The configuration binds the key" |
| Arrows by a character, on by words, with `cmd`; Backspace and Delete in their forms; `shift` in its forms | | "One character at a time", "On by words, and to the sides with cmd", "Shift selects to a side", "A selected part is deleted whole" |
| A part stays selected after an arrow without `shift` | "A move without `shift` leaves nothing selected" | "A move ends the selection", in both specs |
| A second move with `shift` drops what the first selected | "A move with `shift` while a part is selected moves the end at which the cursor stands, and the other end stays" | "A selection grows and shrinks", "A selection of everything is made smaller" |
| A selection between two changes; a deletion after a move | | "A selection between two changes", "A deletion after a move" |
| `cmd+shift+z` does again what was taken back | "No key does again what was taken back" | "What was taken back stays so" |
| What `cmd+z` does after `cmd+f` emptied the find bar | "neither has the find bar after `cmd+f` in it, which opens it anew" | "The find bar is opened anew" |
| Control deletes a selected part, and goes to the end | | "A selected part is deleted", "To the end" |
| Control and Shift with each letter and with Backspace and Delete | | "Control and Shift go on being cmd" |
| Another key with Control; the keys in a terminal | | "A key that the table does not hold", "A terminal has the keyboard" |
| The table holds on macOS too | "On macOS no key of the table does what stands beside it here" | "The keys on macOS" |
| A word ends at a space alone | "A word is one of the words that the rules of Unicode part a text into and that holds a letter or a digit" | "The signs between words" |
| Control with C copies, and the program behind gets the byte 3 | "no program gets a byte of it" | "Each field" on Windows |
| A syllable that is being composed is thrown away | "A syllable that is being composed is finished before one of these keys acts" | "A syllable is being composed" |
| A sign with U+FE0E stays a coloured emoji where Segoe UI Symbol lacks it | The sentence that allowed it was taken out | "An emoji that is asked for as text" |
| The other forms in a text field; the font of a sign that no described family has | | "A text field", "The family of the text has the sign" |
| A typed letter, and that another key changes neither the text nor what is selected nor the clipboard, in the find bar | | "A key that nothing takes" names them, and a key that no field takes on Windows either |
| Which goes first, a binding or an item of the menu with the same key, in the find bar | | "A binding and an item of the menu have one key" |
| The other bound keys in the find bar and in the palette; a letter typed into a full field of the palette | | "The configuration binds the keys of the field", "The configuration binds the other keys of the field", "A letter is typed into a full field" |
| `cmd+c` with nothing selected in the find bar or in the palette copies what is selected in the terminal behind | Both requirements point to those of `window` for what a key does | "Nothing is selected in the field", in both specs |
| A second `cmd+z` there does again what the first took back | The same sentence | "Two changes are taken back", in both specs |
| A field draws its whole text on the colour of the selection when a part is selected | "What is selected is seen alike in each field" of the proposal | "A part of the text" |
| The first of two described families that both have the sign | | "Two families have the sign" |
| A character that is a part of an emoji of several is drawn with the others as that emoji | | "An emoji" names that U+2764 with the three behind it is one |
| A sign without a form as an emoji is drawn in the colours of an emoji | "A sign that has no form as an emoji, such as U+2717, is drawn as text" | "The signs of an agent" names two of them |

Asked:

- None. The keys of macOS stay as they are by the proposal, and a field of Windows does as the fields of Windows do.

Dropped:

- The keys of Windows that the scenarios of the find bar and of the palette do not name. Both requirements take them from `Control edits a text field on Windows`, whose scenarios name each of them.
- That the other colours of the two fields of the panel are mixed from the text and the background. The requirement `The quiet colours of what the app draws are mixed from the text and the background` of `window` has it, and its scenario "The field of a name" shows it.
- A sign for which neither the described families nor Segoe UI Symbol have a glyph is drawn as an empty box. On Windows 11 that font has a glyph for each character that Unicode lists with two forms, so no such sign is there to draw.

Not searched: what was added after each run.

## Use as the user

### The look before the build

The run was handed a developer with agents on Windows 11 and the same one on a Mac, what each uses today, what they came for, and the sections on what changes and what stays of the proposal in its first version. Not recorded were which window the terminal of today has on Windows, and what the developer came for in these fields beyond "try hanji yourself and improve the UX".

| What the run met | What was done |
| --- | --- |
| There is no undo in a field, and `Ctrl+A` and one letter lose the whole text (heaviest, both users) | `cmd+z`, and `Ctrl+Z` on Windows, take back the last changes |
| What `Ctrl+C` does where nothing is selected, also while a part of the terminal behind is | Nothing, and the clipboard stays. The proposal says so, and "Nothing is selected" shows it |
| What `cmd+c` and `cmd+v` do in the other fields than the two of `컴퓨터 선택` | The proposal names the five fields and the keys of each |
| Which sign is a text, and whether the output of a program is meant | The form that Unicode names, in the output of a program too |
| `Home`, `End`, `Shift` with them, `Shift+Insert` | The table holds the first ones. `Ctrl+Insert` and `Shift+Insert` were added |
| A Korean syllable that is being composed when `Ctrl+A` is pressed | It is finished first; the requirement says so, and "A syllable is being composed" shows it |
| A paste of several lines | The first line, in each field |
| Where a user reads the keys of a field | The README names them |
| `Ctrl+C` interrupts the agent when the terminal has the keyboard, and `Ctrl+V` does not paste there (heaviest) | Left. The spec `windows` has it: in a terminal a key with Control goes to its program, and `Ctrl+Shift` is `cmd` |
| Where the keys go when a field closes, or when the person clicks the output; which key keeps a name and which drops it | Left. The specs `finding`, `command-palette` and `tabs` have it: Enter keeps, Escape drops, and a click into a terminal closes the field and gives it the keyboard |
| `Ctrl+W`, `Ctrl+U`, `Ctrl+K` and `Ctrl+E` of a shell | Left. Another key with Control does in a field what it did |
| Selecting with the mouse | Left. The spec `command-palette` says that a press leaves the cursor of its field where it is, and this unit changes no press |
| Whether hanji takes the place of herdr and Ghostty, how it is updated, whether the agents go on meanwhile, and what is new after an update | Not of this unit: the README and the specs `update-command` and `releases` are the place for it |

No run looked at the mends. Nothing was built at that time, so the run read the text of the proposal alone and tried no key.

Ended: 2027-01-01T17:10:31Z

## The questions of the design levels

- Screens: no text and no size changes. The gear takes the colour of the text beside it.
- Code: the functions that read a key as each system has it take the key alone, and the one that finds the signs of a text takes the text alone, so that their tests run on each system.
- Data, calls and services: none is touched.
