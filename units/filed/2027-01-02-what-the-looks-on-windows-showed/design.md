# Design

## The causes

- **The keys.** `DoesInAField::of` of `crates/hanji-app/src/text_field.rs` knew `cmd` alone, and a field refused each key with Control. The window program of Windows tells Control alone as Control, and Control with Shift as `cmd`. The specs name the keys of the fields with `cmd`, and no spec says what Control does in a field on Windows.
- **The name of a tab and the panel.** Their two fields did not go through `DoesInAField`. The session looked for the items `복사` and `붙여넣기` of the menu, and every other key with `cmd` reached a field that does nothing with a letter that is pressed with `cmd`. `copy` did not look at the field of the panel.
- **The signs.** Segoe UI and Cascadia Mono have no glyph for U+2699, U+2733 or U+23FA, and the fallback of Windows takes Segoe UI Emoji for them, also where U+FE0E stands behind them. `windows-canvas` draws its glyphs in their colours: its two calls that draw a text always allow coloured glyphs. On macOS CoreText gives the form that Unicode names: asked for the font of each of twelve signs, it gave one without colours for the ten that are text by themselves, and the emoji for U+2B50, for U+231A and for each with U+FE0F.
- **An emoji of several characters.** The first form of the mend named no family for a base with two forms that has a colour of the skin behind it, such as ☝🏽, and left it to the fallback of Windows. That drew it in one colour, in a test on a Windows of GitHub and on Windows 11.

## The change

- `text_field.rs` holds what a key does in a field as one value: pastes, copies, cuts, selects all, takes back, does again, writes, or moves, selects or deletes up to a place. One function reads it from a key as macOS has it, and one from a key as Windows has it, which asks the first for the keys that both have.
- A field keeps what it held before each of its last 50 changes, and what it held when each of them was taken back, until its text changes in another way.
- The order of a field holds whether its cursor stands before the selected part, and both window programs draw the cursor there, scroll a long text to it and give it to the input of the system as its place.
- Each of the five fields is asked in one way: the session finds the field that has the keyboard, and the same function writes in it, composes in it, pastes into it and copies from it.
- `hanji-window` asks `hanji-engine`, which has the tables of Unicode, which characters of a text are drawn as text and which as an emoji, and gives each of them its family in the layout of the text. Labels are drawn from a layout too, as cells and fields are.

## Decisions

- **The keys of Windows are read where a field reads its keys, and not in the window program.** The window program does not know whether a field has the keyboard. Rejected: to tell Control with A as `cmd` with A. A terminal would then not get it.
- **`Ctrl` with the right arrow goes to the start of the next word.** That is where [the list of the keys of Windows](https://support.microsoft.com/en-us/windows/keyboard-shortcuts-in-windows-dcc61a57-8ff0-cffe-9796-cb9706c75eec) has it: "Move the cursor forward to the beginning of the next word". `opt` with that arrow goes to the end of a word, as on macOS. Rejected: one stride for both systems.
- **`Ctrl+Insert` and `Shift+Insert` are taken, `Shift+Delete` is not.** The list names the first two beside `Ctrl+C` and `Ctrl+V`, and terminals take them too. For `Shift+Delete` it names the deleting of a file alone.
- **The five fields are mended together.** One set of keys for all fields is what keeps a key from working in one field and not in another.
- **A field takes back its changes.** With a key that selects everything, one more letter loses the whole text, and both systems have `cmd+z` or `Ctrl+Z` for that. Fifty changes are kept, which for the greatest text of a field are 200 KiB, and they are gone when the field closes.
- **What was taken back can be done again.** One `cmd+z` too many loses a text as one letter too many does, and the run that looked at the built fields missed the key on both systems. On macOS it is `cmd+shift+z`. On Windows it is `Ctrl+Y`, which [the list of the keys of Windows](https://support.microsoft.com/en-us/windows/keyboard-shortcuts-in-windows-dcc61a57-8ff0-cffe-9796-cb9706c75eec) has as "Redo an action that was previously undone with Ctrl+Z". `Ctrl+Shift+Z` does it there too: with `cmd` read as `Ctrl+Shift` it would take back a second time, and `Shift` beside `Ctrl+Z` would change nothing. Rejected: only to keep what was taken back until the field closes, with no key for it.
- **The cursor stands at the end of the selected part that moves.** It was drawn behind the selected part always, so that after `Shift` with the left arrow a person could not see where the next arrow goes on from. The order of a field tells the window program whether the cursor stands before the selected part. Rejected: to tell the place of the cursor as a number of bytes. The parts of the order are cut there already.
- **The cursor of a field is one point wide and begins on the pixel in which the letter before it ends.** It was two points wide and began on the nearest pixel. On a screen at 100 percent it covered the stroke of an `l` behind it, and `login`, selected back from its end, was read as `ogin`. In the enlarged picture the stroke of that `l` begins one pixel behind the end of the space before it. The selected part and the line under a syllable begin on the same pixel, so that no gap is left. Rejected: a cursor of two points over the boundary, whose half the edge of the field cuts off at the start of the text. The bar of a terminal stays two points wide, because its cells leave more room beside a letter.
- **A paste into the name of a tab and into a field of the panel takes the first line**, as the find bar and the palette do. Before, the line ends were left out and the lines stood behind one another as one word.
- **The form of a sign is that which Unicode names, and not that of U+FE0E alone.** An agent writes `✳` and `⏺` without U+FE0E, and macOS draws them as text. Rejected: a list of the signs that agents use. The tables of Unicode are in the repository, and the window program takes them from `hanji-engine`, which depends on `hanji-engine-rules` alone.
- **The glyph comes from Segoe UI Symbol.** On Windows 11 it has a glyph for each of the 371 characters that Unicode 18 lists with two forms. A family of the text that has a glyph goes first, as `▶` of Cascadia Mono, so that a sign looks like the letters beside it.
- **What is selected in a field of the panel stands on the colour of the selection.** It stood on the grey of a chosen row, which on white is `#e5e5e5` and is hard to see behind a word. Rejected: a stronger grey. The three other fields have the colour of the selection.
- **The README names the keys**, because no screen of hanji lists the keys of a field.

## Scenario review

The first run searched 3 requirements with 22 scenarios, and returned 36 clauses, 23 of them not shown or shown in part, and 4 behaviors. After the look as its user and a look at the built app on Windows 11, the three requirements were changed and a fourth was added. The second run searched these 4 with 45 scenarios, and returned 55 clauses, 15 not shown or shown in part, and 5 behaviors. The fields of the find bar and of the palette have a requirement each that lists their keys, and both were changed to name the new ones. The third run searched these 2 with 17 scenarios, and returned 12 clauses, 7 not shown or shown in part, and 4 behaviors, which are the same two for each. After the build a requirement on the colour of what is selected was added, and the scenario of the emoji was made wider. The fourth run searched that requirement and the one on the signs, and returned 11 clauses, 3 not shown or shown in part, and 3 behaviors. After the look at the built app two requirements were added, on the place of the cursor and on doing again, and five were changed for them. The fifth run searched these 7, and returned 85 clauses, 14 shown in part, and 4 behaviors. After a picture from Windows 11 one requirement was added, on the width of the cursor. The sixth run searched it, and returned 4 clauses, 3 shown in part and 1 not shown, and 1 behavior.

Ended: 2027-01-01T17:14:18Z

Ended: 2027-01-01T17:43:22Z

Ended: 2027-01-01T18:26:49Z

Ended: 2027-01-01T18:53:14Z

Ended: 2027-01-01T19:03:25Z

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
| A second `cmd+z` there does again what the first took back | "pressed again those before the change before it" | "Two changes are taken back", in both specs |
| A field draws its whole text on the colour of the selection when a part is selected | "What is selected is seen alike in each field" of the proposal | "A part of the text" |
| The first of two described families that both have the sign | | "Two families have the sign" |
| A character that is a part of an emoji of several is drawn with the others as that emoji | | "An emoji" names that U+2764 with the three behind it is one |
| The other moves and deletions in each of the five fields, where the configuration binds them, and that no program gets a byte | | "Each field takes the other moves and deletions". "Nothing is selected" names each field |
| `cmd+v` with a picture in the clipboard deletes the selected part | "When it holds neither text nor files, nothing is pasted" of the spec `window`. The table says now that the selected part stays | "A picture is in the clipboard" |
| A long text whose cursor stands behind the selected part | | "A text that is longer than its field" names `cmd+a` too |
| What is deleted after a selection, and after a change that was done again | | "A deletion after a selection", "A deletion after a change that was done again" |
| A letter that is typed after `cmd+z` joins the letters typed before it | "`cmd+z` takes back the last change of a field" of the proposal. The requirement says now that it is a change of its own | "A letter after a change that was taken back" |
| The keys with `opt` and `cmd` in the palette where the configuration binds them | | "The configuration binds the other keys of the field" names them |
| The other keys of Windows give the program behind a byte; `Ctrl+Shift` with Z, an arrow, Home or End in a terminal | | "The other keys and the program behind the field"; "A terminal has the keyboard" names them |
| Control on macOS with a part selected, and with a change that was taken back | | "The keys on macOS" names both |
| `Ctrl+Shift+V` alone, and `Ctrl+Shift+Delete` as the deleting up to the end | | "Control and Shift go on being cmd" has the field after V, and Delete with nothing selected |
| Delete with Shift cuts on Windows | "`Shift+Delete` is not taken" of the decisions above. The requirement says now that it does what Delete does | "Delete with Shift" |
| The cursor begins before the last stroke of the letter before it | | "Between two thin letters" |
| The width of the cursor where a point is a whole number of pixels, or holds more than one | | "The scale of the screen" names 100, 200 and 250 percent |
| A sign without a form as an emoji is drawn in the colours of an emoji | "A sign that has no form as an emoji, such as U+2717, is drawn as text" | "The signs of an agent" names two of them |

Asked:

- None. The keys of macOS stay as they are by the proposal, and a field of Windows does as the fields of Windows do.

Dropped:

- The keys of Windows that the scenarios of the find bar and of the palette do not name. Both requirements take them from `Control edits a text field on Windows`, whose scenarios name each of them.
- That the cursor is at least one pixel wide. No screen has less than one pixel in a point, and the words were taken out of the requirement.
- That a letter whose stroke begins less than a point from its left edge is covered in part. The width of the cursor allows it. The requirement was named for covering no stroke, and the proposal said so of each letter; both speak now of the width and of a thin letter.
- That two words deleted one after the other come back together. The requirement allowed it, as one change of characters that are deleted one after another, and now names words too, with the scenario "Two words are deleted".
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

### The look after the build

The run was handed the two users with what each uses today and what they came for, the section of the README on the keys of a field, and 38 pictures of the built app, 18 from a computer with Windows 11 and 20 from a Mac of GitHub, each with the keys that were pressed before it. It started nothing itself: the app cannot be started for it without taking the screen and the keyboard of the person who works there. Not recorded were the same two things as at the first look.

It said that selecting, copying, cutting, pasting and taking back did in each field what the section says, where they were pressed.

| What the run met | What was done |
| --- | --- |
| No key brings back what was taken back (both users) | `cmd+shift+z`, and `Ctrl+Y` and `Ctrl+Shift+Z` on Windows, do it again |
| After `Shift` with an arrow to the left the cursor stands at the right end of the selected part, and not at the one that moved | The cursor is drawn at the end that moves |
| Two times `cmd+z` after a Backspace emptied the field, because the whole typed text was one change, and the section does not say what one change is | The README says it. The change itself stays: letters that are typed one after another are one |
| Two rows are marked in the command palette, one darker than the other | Left. The spec `components` has it: the chosen row has the colour of what is shown, and another row a lighter one under the pointer |
| The find bar lies over the first rows of the output | Left. The spec `finding` has it: the bar stands over the first rows, goes to the last ones when it would cover the match at hand, and no program is told of another room |
| `n` and `drawer` list rows in Korean that do not show why they match | Left. The spec `command-palette` has it: the list holds the commands whose title or name holds the text, and a row shows the title |
| `참여` and `만들기` look with an empty field as they do with a text in it | Left. The spec `remote` has what a press then says: that a name has 1 to 64 characters, and that the code is not right |
| Signs are small in their cell and hard to tell from each other, such as U+2611, U+2139 and U+2699 as text | Left. The spec `window` has it: a glyph that is wider than its cells is scaled down until it fits |

No run looked at the mends of the first three rows. A picture of the second mend on Windows 11 showed that the cursor before `login` covered its `l`. The cursor is one point wide since then, and no run looked at that either.

The run could not try an install, Korean text in a field, `Home`, `End` and the arrows with `cmd`, moves to the right, Delete, the limit of 50 changes, selecting with the mouse, cutting and taking back on Windows in the find bar and in the name of a tab, a text carried between a terminal and a field, signs from a program in WSL and on the Mac, a search that finds something, and what `참여` and `만들기` do. The pictures of Windows were taken from several builds.

Ended: 2027-01-01T18:53:23Z

## The questions of the design levels

- Screens: no text and no size changes. The gear takes the colour of the text beside it.
- Code: the functions that read a key as each system has it take the key alone, and the one that finds the signs of a text takes the text alone, so that their tests run on each system.
- Data, calls and services: none is touched.
