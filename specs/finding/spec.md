# finding

## Purpose

A person finds a word in the output of a terminal: how the find bar opens and closes, what counts as a match, how far back is looked, and how the matches are gone through and shown.

The words of this spec:

- The find bar is one line over a terminal, with the field for the text and the count. How it looks is in the spec `components`, and the part that draws it in the spec `lisp`.
- A match is a place of the terminal at which the text of the field stands.
- The current match is the one that the count names and the view shows.
- The searched terminal is the one over which the find bar stands.

What a text field does with a composition of Korean, how the view of a history moves and which rows the app keeps is in the spec `window`.

## Requirements

### Requirement: The find bar opens over the terminal that has the keyboard

`cmd+f` and the item `찾기` of the menu `편집` open the find bar with an empty field that takes the keys. It stands over the first rows of the terminal that had the keyboard, over its whole width, and no program is told of another room. Without a tab nothing opens. While the name of a tab is edited, the item ends the renaming without a change of the name and opens the find bar. While the settings are open, both close them and open the find bar over the terminal that had the keyboard before the settings were opened. Without such a terminal the settings stay and nothing opens.

#### Scenario: The name of a tab is being edited

- **GIVEN** the row of the shown tab `결제` with its field for the name open, holding `정산`
- **WHEN** the person chooses `찾기` in the menu `편집`
- **THEN** the tab is still named `결제`, the field for the name is gone, and the find bar is open over the terminal that had the keyboard before the renaming

#### Scenario: The agent terminal has the keyboard

- **GIVEN** a tab with an open drawer, and the keyboard in its agent terminal
- **WHEN** the person presses `cmd+f` and types `error`
- **THEN** the find bar stands over the first rows of the agent terminal and its field holds `error`
- **AND** no program gets a byte, and none is told of another room

#### Scenario: The drawer has the keyboard

- **GIVEN** a tab with an open drawer that has the keyboard
- **WHEN** the person presses `cmd+f`, or chooses `찾기` in the menu `편집`
- **THEN** the find bar stands over the first rows of the drawer, over its whole width, with an empty field

#### Scenario: The find bar is open already

- **GIVEN** an open find bar whose field holds `error`
- **WHEN** the person presses `cmd+f` and types `warning`
- **THEN** the field holds `warning` alone

#### Scenario: There is no tab

- **WHEN** the person presses `cmd+f` in a window without a tab
- **THEN** no find bar opens

#### Scenario: The settings are open over a tab

- **GIVEN** settings that were opened while the drawer of the shown tab had the keyboard
- **WHEN** the person presses `cmd+f`, or chooses `찾기` in the menu `편집`, and types `error`
- **THEN** the settings are closed, and the find bar stands over the first rows of the drawer with `error` in its field

#### Scenario: The settings are open without a tab

- **GIVEN** open settings in a window without a tab
- **WHEN** the person presses `cmd+f`, or chooses `찾기` in the menu `편집`
- **THEN** the settings are still shown, and no find bar opens

### Requirement: The newest match is shown while the person types

At each change of the text the matches are looked for anew, and the newest one, which is the last in the output, becomes the current match. While a composition is open its letters count as typed.

#### Scenario: A word that stands three times in the output

- **GIVEN** an output that holds `error` in the rows 10, 200 and 900, and a view that shows the screen at the row 1,000
- **WHEN** the person types `error` into the find bar
- **THEN** the match in the row 900 is the current one and is in view, and the count shows `1/3`

#### Scenario: The text gets another letter

- **GIVEN** an output that holds `error` in the row 10 and `era` in the row 900, and a field with `er`
- **WHEN** the person types `r`
- **THEN** the match in the row 10 is the current one, and the count shows `1/1`

#### Scenario: A syllable in composition

- **GIVEN** an output that holds `결제`
- **WHEN** the person types `결제` in Korean, with `제` still in composition
- **THEN** the count shows `1/1`

### Requirement: Without a match the bar says so

When the text of the field stands nowhere, the count shows `없음` and the view stays where it is. With an empty field the count shows nothing.

#### Scenario: A text that is not there

- **WHEN** the person types `zzz`, which the output does not hold
- **THEN** the count shows `없음`, and the same rows are in view as before

#### Scenario: The field is emptied

- **GIVEN** a field with `error` and the count `1/3`
- **WHEN** the person deletes the five letters
- **THEN** the count shows nothing, and no place of the terminal is marked

### Requirement: A match is the text itself, whatever its case

A match is the text of the field, letter by letter. A capital and a small letter match each other, and so do a Hangul syllable in one code point and the same syllable in its letters: both texts are compared in their composed form, so a syllable does not match the beginning of another one. No sign has a meaning of its own. Matches do not overlap: the search goes on behind the end of a match.

#### Scenario: Another case

- **WHEN** the output holds `Error`, `ERROR` and `error`, and the person types `eRRor`
- **THEN** the count shows `1/3`

#### Scenario: A file name in decomposed Hangul

- **WHEN** a program wrote the name `결제.txt` in decomposed form, and the person types `결제`
- **THEN** the count shows `1/1`

#### Scenario: Decomposed Hangul in the field

- **GIVEN** an output that holds `결제` in composed form, and a clipboard that holds `결제` in decomposed form
- **WHEN** the person presses `cmd+v` in the empty field
- **THEN** the count shows `1/1`

#### Scenario: A syllable that begins as another one

- **WHEN** the output holds `각` and no `가`, in composed or in decomposed form, and the person types `가`
- **THEN** the count shows `없음`

#### Scenario: A sign that other tools read as a pattern

- **WHEN** the output holds `a.c` and `abc`, and the person types `a.c`
- **THEN** the count shows `1/1`, for `a.c`

#### Scenario: Places that overlap

- **WHEN** the output holds `aaaaa` once and no other `a`, and the person types `aa`
- **THEN** the count shows `1/2`, the first four letters are marked, and the fifth is not

### Requirement: A line that wraps is searched as one line

A text that goes on over the end of a row in a line that the terminal wrapped is a match. A text does not go on over the end of a line that the program ended.

#### Scenario: A wrapped word

- **GIVEN** a terminal of 80 columns, and a line of 100 letters in which `error` begins in the column 78
- **WHEN** the person types `error`
- **THEN** the count shows `1/1`, and the letters in both rows are marked

#### Scenario: Two lines

- **WHEN** a program wrote `err`, a line end and `or`, and the person types `error`
- **THEN** the count shows `없음`

### Requirement: The whole history that is kept is searched

The matches are looked for from the newest row of the searched terminal back to the oldest row that the holder keeps. While a program uses the alternate screen, which has no history, that screen alone is searched.

#### Scenario: The oldest kept row

- **GIVEN** a history of 10,000 rows whose oldest row holds `begin`
- **WHEN** the person types `begin`
- **THEN** the count shows `1/1`, and that row is in view

#### Scenario: The newest row

- **GIVEN** a view of the oldest rows of a history of 10,000 rows, and a screen that holds `end` in its last row alone
- **WHEN** the person types `end`
- **THEN** the count shows `1/1`, and that row is in view

#### Scenario: A program uses the alternate screen

- **GIVEN** a program on the alternate screen that shows `error` once, and a history of the main screen that holds `error` twice
- **WHEN** the person types `error`
- **THEN** the count shows `1/1`

### Requirement: The search stays in its terminal

The other terminal of the tab and the other tabs are not searched.

#### Scenario: The word stands in the other terminal

- **GIVEN** an agent terminal without `error`, and an open drawer and another tab that show `error`
- **WHEN** the person finds `error` in the agent terminal
- **THEN** the count shows `없음`

### Requirement: At most 10,000 matches are counted

The search ends at the match 10,000, counted from the newest, and the count then shows `10000+` as the number of the matches. The steps go through the counted matches alone and go round among them, so the older ones are not reached.

#### Scenario: A letter that stands everywhere

- **GIVEN** an output that holds the letter `e` 50,000 times
- **WHEN** the person types `e`
- **THEN** the last `e` of the output is the current match, and the count shows `1/10000+`

#### Scenario: The steps at the limit

- **GIVEN** an output that holds the letter `e` 50,000 times, of which the last is the current match
- **WHEN** the person presses Shift with Enter, and then Enter
- **THEN** the `e` that is the 10,000th from the end of the output is the current match with the count `10000/10000+`, and then the last one with the count `1/10000+`

#### Scenario: The number of the limit

- **GIVEN** an output that holds the letter `e` 10,000 times
- **WHEN** the person types `e`
- **THEN** the count shows `1/10000`

### Requirement: Enter goes to the older match and Shift with Enter to the newer one

Enter in the field makes the next older match the current one, and Shift with Enter the next newer one.

#### Scenario: The older match

- **GIVEN** three matches in the rows 10, 200 and 900, of which that in the row 900 is the current one
- **WHEN** the person presses Enter
- **THEN** the match in the row 200 is the current one and is in view, and the count shows `2/3`

#### Scenario: The newer match

- **GIVEN** the same three matches, of which that in the row 200 is the current one
- **WHEN** the person presses Shift with Enter
- **THEN** the match in the row 900 is the current one and is in view, and the count shows `1/3`

#### Scenario: Enter ends a composition

- **GIVEN** a field with `결제`, of which `제` is still in composition, and two matches
- **WHEN** the person presses Enter once
- **THEN** the composition is confirmed, and the older match is the current one

### Requirement: The steps go round at the ends

After the oldest match comes the newest, and before the newest the oldest.

#### Scenario: After the oldest

- **GIVEN** three matches in the rows 10, 200 and 900, of which that in the row 10 is the current one
- **WHEN** the person presses Enter
- **THEN** the match in the row 900 is the current one, and the count shows `1/3`

#### Scenario: Before the newest

- **GIVEN** the same three matches, of which that in the row 900 is the current one
- **WHEN** the person presses Shift with Enter
- **THEN** the match in the row 10 is the current one, and the count shows `3/3`

### Requirement: New output leaves the count and the view until the next step

New output changes neither the count, nor the current match, nor the view while the find bar is open. The marks follow the output: a mark stands only where the text of its match stands in the rows as they are drawn. Text that was written since the count gets no mark before the next step.

#### Scenario: The agent writes the word again

- **GIVEN** the matches in the rows 10 and 200, of which that in the row 200 is the current one, with the count `1/2`
- **WHEN** the agent writes `error` into the row 300
- **THEN** the count shows `1/2` and the same rows are in view

#### Scenario: The program writes over a match in view

- **GIVEN** two matches in view, of which the newer one is the current one, with the count `1/2`
- **WHEN** the program writes `ready` over the newer one
- **THEN** `ready` has neither the underline nor the colour of a selection, the older match is still underlined, and the count shows `1/2`

#### Scenario: The program writes the word into the view

- **GIVEN** two matches of `error` in view, with the count `1/2`
- **WHEN** the program writes `error` into another row in view
- **THEN** the new `error` has no underline, and the count shows `1/2`

### Requirement: A step takes in what was written meanwhile

A step counts the matches as the output is then, and goes on from the place of the current match. When that place holds the text no more, or cannot be found again because the rows got another numbering, the step makes the newest match the current one.

#### Scenario: The person steps after the agent wrote the word again

- **GIVEN** the matches in the rows 10 and 200, of which that in the row 200 is the current one, and an agent that then wrote `error` into the row 300
- **WHEN** the person presses Enter
- **THEN** the match in the row 10 is the current one, and the count shows `3/3`

#### Scenario: The program wrote over the current match

- **GIVEN** the matches in the rows 10, 200 and 900, of which that in the row 200 is the current one
- **WHEN** the program writes other text over the row 200, and the person presses Enter
- **THEN** the match in the row 900 is the current one, and the count shows `1/2`

#### Scenario: The rows get another numbering

- **GIVEN** three matches, of which the middle one is the current one with the count `2/3`
- **WHEN** the terminal gets other columns, and the person presses Enter
- **THEN** the newest match is the current one, and the count shows `1/3`

### Requirement: The current match is in view and not under the bar

The view moves only when the current match is not in view or lies under the find bar, and then shows it in the middle of the terminal, or as near to the middle as the ends of the history allow.

#### Scenario: The match is in view already

- **GIVEN** two matches in the rows 940 and 960, and a view of the rows 921 to 960 whose first two rows the bar covers
- **WHEN** the person goes from the one to the other
- **THEN** the same rows stay in view

#### Scenario: The match is far away

- **GIVEN** a terminal of 40 rows that shows the screen, and a match 500 rows further back
- **WHEN** that match becomes the current one
- **THEN** it is shown in the middle of the terminal

#### Scenario: The match lies under the bar

- **GIVEN** a history of 1,000 rows, and a view of the rows 921 to 960 whose first two rows the bar covers
- **WHEN** the match in the row 921 becomes the current one
- **THEN** it is shown in the middle of the terminal

#### Scenario: The match stands near the beginning of the history

- **GIVEN** a terminal of 40 rows that shows the screen, and a match in the tenth row of a history of 1,000 rows
- **WHEN** that match becomes the current one
- **THEN** the first row of the history is the first in view, and the find bar stands over the first rows of the terminal

#### Scenario: The match stands near the end of the screen

- **GIVEN** a terminal of 40 rows that shows the oldest rows of a history of 1,000 rows, and a match in the last row but two of the screen
- **WHEN** that match becomes the current one
- **THEN** the last row of the screen is the last in view

### Requirement: The bar goes to the last rows when it would cover the current match

When the current match would lie under the find bar also in the view that is nearest to the middle, the bar stands over the last rows of the terminal in place of the first. This is decided anew for each match that becomes the current one, so the bar goes back to the first rows when it would not cover the current match there.

#### Scenario: The match stands in the oldest row

- **WHEN** the match in the first row of the history becomes the current one
- **THEN** that row is the first in view, and the find bar stands over the last rows of the terminal

#### Scenario: The next match stands under the bar at the last rows

- **GIVEN** a view that begins with the first row of the history, a match in its first row and one in its last, and the find bar over the last rows because the first of them is the current one
- **WHEN** the person presses Shift with Enter
- **THEN** the match in the last row of the view is the current one, the find bar stands over the first rows of the terminal, and the same rows are in view

### Requirement: The matches in view are marked without a colour of their own

Each match in view is underlined, and the current one has the background of a selection as well. A selection of the searched terminal ends when the find bar opens, so no other text has that background.

#### Scenario: Three matches in view

- **WHEN** three matches are in view, of which the second is the current one
- **THEN** each is underlined, and the second alone stands on the colour that the options give a selection

#### Scenario: A word was selected before

- **GIVEN** the selected word `ls` in the terminal that has the keyboard, and an output that holds `error` once
- **WHEN** the person presses `cmd+f` and types `error`
- **THEN** `ls` is not selected any more, and `error` alone stands on the colour of a selection

### Requirement: Going through the matches copies nothing

The clipboard keeps what it held while the matches are looked for, marked and gone through, also where the end of a selection copies it.

#### Scenario: The clipboard

- **GIVEN** a configuration in which the end of a selection copies it, and a clipboard with `ls`
- **WHEN** the person finds `error` and goes through its matches
- **THEN** the clipboard holds `ls`

### Requirement: Escape closes the find bar and leaves the view

Escape closes the find bar. The keyboard goes back to the terminal that was searched, no match is marked any more, and the view stays at the rows that it shows.

#### Scenario: The person found what they looked for

- **GIVEN** a current match 500 rows back in the history
- **WHEN** the person presses Escape
- **THEN** the find bar is gone, no text is underlined for it or stands on the colour of a selection, and the same rows are in view

#### Scenario: The next key after Escape

- **WHEN** the person pressed Escape and types `y`
- **THEN** the program of the searched terminal gets `y`

### Requirement: The find bar closes when its terminal leaves the keyboard

The find bar closes when the person clicks into a terminal or moves the keyboard to the other terminal of the tab by a key, when the renaming of a tab begins, when the window shows another tab, the settings or another computer, and when the searched terminal goes away. What closed it does its own work as well. So no other text field of the app is open beside that of the find bar.

#### Scenario: The settings open over the find bar

- **WHEN** the find bar is open, and the person presses `cmd+,`
- **THEN** the find bar is closed, and the settings are open

#### Scenario: The person selects the text that was found

- **GIVEN** a current match in the history
- **WHEN** the person double-clicks the word of the match
- **THEN** the find bar is gone, the same rows are in view, and the word is selected

#### Scenario: Another tab is shown

- **WHEN** the person presses `cmd+2` while the find bar stands over the first tab
- **THEN** the second tab is shown without a find bar, and so is the first when the person comes back

#### Scenario: The settings or another computer are shown

- **WHEN** the person presses `cmd+,` while the find bar is open, or the window changes to the holder of 회사 맥
- **THEN** the find bar is gone, and the window shows the settings, or a tab of 회사 맥

#### Scenario: The searched drawer is closed

- **WHEN** the find bar stands over the drawer and the person presses `cmd+j`
- **THEN** the drawer and the find bar are gone, and the keyboard is in the agent terminal

#### Scenario: A key moves the keyboard to the drawer

- **GIVEN** a find bar over the agent terminal of a tab
- **WHEN** the person presses `cmd+j` while the drawer is closed, or `cmd+shift+j` while it is open, and types `y`
- **THEN** the find bar is gone, the drawer is open, and its shell gets `y`

#### Scenario: A tab is renamed

- **GIVEN** a find bar over the shown tab `결제` with `error` in its field
- **WHEN** the person presses `cmd+shift+r`, or double-clicks the row `결제`, and types `정산`
- **THEN** the find bar is gone, and the field for the name in the row holds `정산`

### Requirement: The field takes the keys that it uses and no other

The field takes each key that writes, deletes, moves its cursor, selects, takes back a change in it or does one again, `cmd+a`, `cmd+c`, `cmd+x`, `cmd+v`, `cmd+z` and `cmd+shift+z` among them, and on Windows those of the requirement `Control edits a text field on Windows` of the spec `windows`, and Enter, Shift with Enter, Escape and `cmd+f`. Of a pasted text of several lines it takes the first line alone. Another key that a binding of the configuration or an item of the menu has goes there, in the order of the requirement `A key goes to one place` of the spec `window`. Each other key does nothing. What a key does in the text of the field is in the requirements `Every text field of hanji takes the same keys`, `A text field takes back its changes` and `A text field does again what was taken back` of the spec `window`.

#### Scenario: A text is pasted into the field

- **GIVEN** a clipboard with `ls -la` and a line end
- **WHEN** the person presses `cmd+v` in the field
- **THEN** the field holds `ls -la`, and no program gets a byte

#### Scenario: Several lines are pasted into the field

- **GIVEN** a clipboard with `foo`, a line end and `bar`
- **WHEN** the person presses `cmd+v` in the empty field
- **THEN** the field holds `foo`

#### Scenario: The person changes the text of the field

- **GIVEN** a field with `error` and its cursor at the end
- **WHEN** the person presses the left arrow and Backspace, and then `cmd+a` and `cmd+x`
- **THEN** the field holds `errr` after the first two and nothing after the others, the clipboard holds `errr`, and no program gets a byte

#### Scenario: The text of the field is copied

- **GIVEN** a field with `error`, and a clipboard with `ls`
- **WHEN** the person presses `cmd+a` and `cmd+c`
- **THEN** the clipboard holds `error`, the field still holds it, and no program gets a byte

#### Scenario: The keys of the find bar itself

- **GIVEN** an output that holds `error` twice, a field with `error`, and a configuration that binds `cmd+f` to a command of its own
- **WHEN** the person presses Enter, Shift with Enter, `cmd+f` and Escape, one after the other
- **THEN** the count shows `2/2` and then `1/2`, the field is then empty, and the find bar is gone after the last
- **AND** the command of the configuration does not run, and no program gets a byte

#### Scenario: A key of a command

- **WHEN** the person presses `cmd+t`, which the configuration binds, or `cmd+=`, which an item of the menu has, while the find bar is open
- **THEN** a new tab opens, or the text of the terminals gets larger

#### Scenario: A key without Command that the configuration binds

- **GIVEN** a configuration that binds Control-G to a command that opens a tab
- **WHEN** the person presses Control-G while the find bar is open
- **THEN** a new tab opens, and no program gets a byte for the key

#### Scenario: A key that nothing takes

- **WHEN** the person types `a` while the find bar is open, and presses Control-K
- **THEN** the field holds `a` and nothing is selected in it, the clipboard stays as it was, no program gets a byte, and the find bar stays open

#### Scenario: The configuration binds the keys of the field

- **GIVEN** a configuration that binds `cmd+a`, `cmd+c`, `cmd+x`, `cmd+v`, `cmd+z` and `cmd+shift+z` to a command that opens a tab, and `12 34` in the field
- **WHEN** the person presses `cmd+a`, `cmd+c`, `cmd+x`, `cmd+z`, `cmd+shift+z`, `cmd+z` and, with `5` in the clipboard, `cmd+v`
- **THEN** the clipboard holds `12 34` after the second, the field is empty after the third and the fifth, holds `12 34` after the fourth and the sixth and `5` after the last, and no tab is opened

#### Scenario: A binding and an item of the menu have one key

- **GIVEN** a configuration that binds `cmd+=` to a command that opens a tab
- **WHEN** the person presses `cmd+=` while the find bar is open
- **THEN** a new tab opens, and the text of the terminals keeps its size

#### Scenario: Nothing is selected in the field

- **GIVEN** `error` selected in the terminal behind, a clipboard with `ls`, and a field with `1234` and nothing selected
- **WHEN** the person presses `cmd+c`, and then `cmd+x`
- **THEN** the field holds `1234`, and the clipboard holds `ls`

#### Scenario: Two changes are taken back

- **GIVEN** a field with `1234`
- **WHEN** the person presses `cmd+a`, pastes `56`, presses `cmd+a` and `cmd+x`, then `cmd+z` twice, and then `cmd+shift+z`
- **THEN** the field holds `56` after the first `cmd+z`, `1234` after the second, and `56` after the last

#### Scenario: A change is taken back

- **GIVEN** an output that holds `error` once, and a field with `error` and its cursor at the end
- **WHEN** the person presses Backspace with `opt`, and `cmd+z`, and then `cmd+shift+z`
- **THEN** the field holds `error` again and the count shows `1/1` after the second, the field is empty and no count is shown after the last, and no program gets a byte

#### Scenario: The keys of Windows in the find bar

- **GIVEN** a find bar on Windows with `error` in its field
- **WHEN** the person presses with Control A, C, X, Z and Y
- **THEN** the clipboard holds `error`, the field is empty after X, holds `error` after Z and is empty after Y, and no program gets a byte

### Requirement: The field holds at most 200 characters

The field takes no character beyond 200, and of a pasted text the characters that still fit.

#### Scenario: The field is full

- **GIVEN** a field that holds 200 characters, with nothing selected
- **WHEN** the person types `a`
- **THEN** the field holds the same 200 characters

#### Scenario: A long text is pasted

- **WHEN** the person pastes a line of 300 characters into the empty field
- **THEN** the field holds the first 200

### Requirement: Rows that do not come are told

When the rows of the history have not come 5 s after the app asked for them, the count shows nothing, and a notice shows `글을 모두 불러오지 못해서 찾지 못했어요. 다시 시도해 주세요`. The next change of the text and the next step look again.

#### Scenario: The holder does not answer

- **GIVEN** a holder that does not answer a request to read
- **WHEN** the person types `error`, and 5 s pass
- **THEN** the notice shows `글을 모두 불러오지 못해서 찾지 못했어요. 다시 시도해 주세요`, and the count shows nothing

#### Scenario: The holder answers again

- **GIVEN** that notice, and a holder that answers again
- **WHEN** the person presses Enter, or deletes the last letter
- **THEN** the count shows the number of the matches
