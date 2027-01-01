# Design

## What an expression is for the Lisp

The Lisp of hanji evaluates files, and a function that a file defined. It has no evaluation of a text by itself, and the spec `lisp` keeps the names, the limits and the errors of a file exact. So an expression becomes a file: the files of the person that are in force are read again from the copy in memory, and after them one more file, `/expression`, with the text inside the function of a command. That command runs once, in the configuration that this reading made, and everything of it is dropped with its value.

- The names are those that `init.scm` knows at its end, without a second rule for them.
- What the reading says at its top, such as a `log-message`, and what it defines is dropped. Nothing of it reaches the configuration in force.
- The text stands on a line of its own in that file, so the column of an error is the number of the character in the field.
- The name of the command is one that stands nowhere in the files of the person.

The text is read alone first. That reading answers a parenthesis that is missing or too many, more than one form and a `define`, because the function around the text would hide or change each of them.

The operations of the running expression, such as `open-tab` and `set-value!`, go to the same runtime as those of a command. So a value that it sets is the value of the configuration in force.

## The queue

The queue of the commands holds a command or an expression. An expression takes three steps there: it is read, its files are loaded in slices of 10,000 steps, and its function runs as a command does. Commands that were asked for later wait until it ended. A change of the window to another computer stops it as it stops a command.

Each expression has a number. The runtime gives its answer with that number as an effect, and the app compares it with the number that the palette waits for. Where they differ, or the palette is gone, the app shows the notice that the answer carries for that case.

## The answer

The runtime gives the value as the text that the Lisp writes, at most 4 KiB, or a sentence with lines. `hanji-app` breaks the lines at 56 columns, with the cells that the engine gives a letter. 56 columns of Menlo at 12 points are 405 points, and the palette of the narrowest window, 480 points wide, has 408 for them. So the part needs no width, and a line is never cut in the font that the default configuration gives. With a font whose letters are wider than those of Menlo a line can be cut in a narrow window.

Whether an error is one of a form that holds only in a file is read from the text: at the place of the error stands a form whose first name is `define` or a name that the Lisp allows only while it loads.

The old answer stays for 200 ms after a further Return. Most expressions end before that, and the palette would otherwise become low and high again at each Return.

## The look

The part `:command-palette` gets `:expression` and `:answer` in its table, and draws the answer under the field. The app draws the field in the font that the text with `:find-field` has, so a part of a person decides it too.

The sentence of an error is the first text in `color-text-error` on `color-background-raised`, so the entry of that token names this background too, and the count of the ratios of the spec `design-tokens` grows from 48 to 50. The two new ratios are 6.68 and 6.94.

## What differs from the approved drawing

- The nearest name stands on a line of its own under the sentence. In one sentence with the wrong name it would be cut at the edge for a long name.
- Under the sentence of another error stands what the Lisp says: the message, what was expected and what was found. The drawing showed the sentence alone.

## Decisions

| Decision | Reason | Not chosen |
| --- | --- | --- |
| The expression runs in the field of the command palette | It was approved in the drawing. One key and one field for both, told apart by the parenthesis | A second key and a second field, as `M-:` of Emacs |
| The files are read again for each expression | The names of a file are made while it is read, and the language has no reading into a configuration that stands. Reading again costs at most the limits of a loading, in slices | A change of the language by which a text is read into the configuration in force, where a definition would stay |
| The files in force, and not those on disk | A file with an error is not in force, and the person tries expressions just then | Reading the disk, which fails with the file |
| The palette stays open | A person changes the text and runs it again, as the value or the error says | Closing it, as a command does |
| An error stands while the text is corrected, and a value does not | The nearest name is read while the word is being changed. A value under a changed text would look like the value of that text | Both gone at the first letter; both standing until the next Return |
| A Return on the same text does nothing until the answer came | A person who presses twice means one tab | Two tabs |
| A Return on a changed text asks for that too | The person sees the new text, and a Return without any effect would look like a fault | Silence until the first one ended |
| Errors in the sentences of the notices, with the English of the Lisp under them | The sentences are there for each kind of error and say what is wrong to everyone. The English names what was expected, which the sentence does not | The English alone; a sentence of its own for each error |
| A notice only when the palette cannot show the answer | The answer would stand in two places | A notice each time |
| 1,000 characters in the field | An expression is longer than a name. `init.scm` is the place for more | 200, as for a name; several lines in the field |
| A value is not copied | The field has the selection, and a second one in the palette needs keys of its own. `(log-message …)` and a terminal have it meanwhile | A key that copies the value |

## Scenario review

21 requirements were searched. The run returned 79 clauses, 19 of them not shown in whole or in part, 11 behaviors, and two places where the specs contradicted themselves.

Ended: 2027-01-01T11:02:30Z

The look as a user changed two requirements, `The value stands under the field as the Lisp writes it` and `An error stands in the place of the value`, and they were searched again. The run returned 38 clauses, 5 of them not shown in part, and 4 behaviors.

Ended: 2027-01-01T13:32:13Z

Cut:

- `expressions` / `An expression leaves the configuration as it is`: written as a requirement of its own, apart from `An expression runs as a command does`, because one says what it may do and the other what stays when it ended.
- `expressions` / `An answer whose palette is gone is told as that of a command`: written, because neither the closing of the palette nor the change of its text said where the answer goes.
- `expressions` / `It waits for a command`: reworded. The key of the palette waits for the command too, so the palette has to be open before that command waits.
- `expressions` / `An expression leaves the configuration as it is`: the sentence that an expression writes no file was taken out, because `save-option` writes one for an expression as it does for a command.
- `command-palette` / `A form in the field`: kept under its name and reworded. Its Return is shown by the spec `expressions`.
- No scenario of a main spec was taken out.

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| The cursor stays where it was after a Return | | `The count of the tabs` |
| The repeats of a Return after the expression ended | | `Return is held after the expression ended` |
| A Return on a changed text is lost while an expression runs | "Commands and expressions run one after the other" of the proposal | `Another expression while the first waits` |
| Two Returns while the expression waits for its turn open two tabs | "From a Return until the answer to it, another Return on the same text does nothing, also while the expression waits for its turn" | `Return twice while the expression waits for its turn` |
| The limits of depth, of memory and of waiting, and the number of steps | | `It does not end`, `The other limits` |
| A function of the default configuration is known | "a function that the default configuration defines for itself is no name of an expression" | `A function of the default configuration` |
| No command, key or part is added | | `The commands, the keys and the parts` |
| The font and the 4 KiB of a value, and the answer after the closing | | `A value of several lines`, `A value that is very long`, `The palette closes` |
| The old answer stands while the next one is awaited | "After a further Return on the same text the answer before it stands until the new one comes, and for 200 ms at most" | `It runs again and waits`, `It runs again and ends at once` |
| The colour of an error, the message and the font under it | | `A wrong value` |
| What was found of a wrong value fills more than a string of a tree holds | "in lines that are broken and cut as those of a value" | `A wrong value that is very long` |
| A `define` inside the expression has another answer than one alone | "a `define` in the text where the Lisp allows none" | `A define inside the expression` |
| An error of a kind after the palette is gone, and its place | "the place of an error in the text is `<n>번째 글자`" | `An error after the palette is gone` |
| VoiceOver gets the lines under a sentence | | `A value, an error and a long value` of `VoiceOver says the answer` |
| Spaces before the parenthesis in `command-palette` | | `A form in the field` |
| A text that is dragged onto the field is taken | "A text comes into that field by keys and by pasting alone" | `A form that is dragged onto the field` |
| What the three examples hold | | `The examples of an expression` |
| The answer scrolls, and the distance and the font of the lines | | `The palette with more lines than fit`, `The palette with a value and with an error` |
| A line of 64 columns is cut in a narrow window | "in lines of at most 56 columns" | `The narrowest window` |
| The nearest name is cut with a long sentence | The nearest name stands under the sentence, by the table of the errors | `A misspelled name` |
| How a string with a quote, a pair with a dot and a decimal without a fraction are written | The sentence was there | `A value that is written in a form of its own` |
| A refusal in a table | The sentence was there | `A refusal in a list` |
| The closing of the palette takes an error away | The sentence was there | `The palette closes` |
| The number of the character counts the spaces before the expression | The sentence was there | `Spaces before the expression` |
| The two limits of what holds only in a file: a function of a file that binds a key, and a `define` that the Lisp allows | The sentence was there | `A function of the person that binds a key` and `A define at the start of a body` |
| An emoji counts as one column | A letter takes as many columns as in a terminal, by the proposal, which says that a value can be read | `A word that is longer than a line` |
| An error that the expression caught is written as `a function` | It is written as the Lisp writes it, `an error of the kind <kind>`, by the proposal | `A value that is written in a form of its own` |
| An error in a function of a file does not say which call of the text led there | The line of the log names the calls of the text. In the palette the place in the file stands, where the error is mended, and the text that was run stands above it | `A wrong value in a function of the person` |
| The log gives the place of an error in the text as one of a file | The log has `/expression:1:<n>` as the place, which is no file of the person | `Spaces before the expression` |

Asked:

- none

Dropped:

- A refusal inside a list stands as `a refusal with the reason <reason>`: the sentence on it says so, and `A refusal in a list` shows it. The session first settled it as `a refusal`, because nothing written answered it, and changed the sentence during the build: the Lisp writes a refusal with its reason already, and the reason is what the person needs.
- "or the expression that the field holds" of `command-palette`, and that a Return evaluates the field, of `lisp`: `The count of the tabs` of `expressions` shows both.

Not searched: what the rows above added, and the words `명령 이름이나 (식)` of the empty field, which the approved drawing holds.

## Use as the user

### The look before the build

No run looked. The way of working that asks for it came while the unit was being built.

### The look after the build

The product is an app with a window, and a run that starts it takes the screen and the keyboard of the person who works at the computer. So the run did not use it. It was handed 23 pictures of the built app on a Mac of GitHub with the texts that a program typed there, the user, and what they came for. It was not recorded which tool the user has for the same today; they named Emacs. The run judged the pictures and not the product.

| What the run met | What was done |
| --- | --- |
| Nothing shows that an expression can be run | The empty field says `명령 이름이나 (식)`, and the item `명령 찾기` of the menu opens it. No picture showed the empty field |
| The list shows the titles of the commands, and not the names of the functions that an expression calls | Left. The list is that of the spec `command-palette`, and `hanji names` prints the names |
| `define` is refused | Left. The spec `lisp` lets `define` stand at the start of a body alone, and what a command defines is gone with it. The sentence says where it is written |
| The Lisp speaks of "the end of the file" for a text in a field | Mended: it says "the end of the text", for a file too |
| The first line of an error is Korean and the lines under it are English | Left. The spec `lisp` has the sentences in Korean and what the error says beyond them in the English of the log. It is told with the unit as a difference from the drawing |
| The place is a number, and the field marks nothing there | Left. No tool that the user named marks it, and the sentence names the wrong word for a name |
| A refusal ends with its reason as a word, such as `no-such-tab` | Left. It is the sentence that the spec `lisp` has for a refused command |
| Two forms are refused | Left. `M-:` of Emacs takes one too, and the proposal names it as a limit |
| A value breaks at two thirds of a wide palette, and a long string breaks inside | Left. The 56 columns are seen whole in the narrowest window, and lie in the 45 to 75 characters that books on type give for a line. A string without a space that is longer than a line has no other place to break |
| An Escape reaches the program in the terminal at each closing | Not so. The program that typed pressed Escape twice, which the run was not told. The first closes the palette and reaches no terminal, as `escape_and_the_key_that_opened_it_close_the_palette_and_run_nothing` shows, and the second is one for the terminal |
| The palette stands over the tab that `(open-tab)` or `(select-tab 1)` showed | Left. The approved drawing keeps the field open, so that the next expression can be typed |
| The answer goes at the first letter, and with it the nearest name while the word is being corrected | Mended: an error stands until the next Return. A value still goes, because it is not the value of the changed text |
| After the closing nothing shows the value any more | Left, and named in the limits of the proposal |
| `select-tab` takes a number that the list does not show | Left. The number is the `:id` of `(view)`, as the spec `lisp` has it for commands |
| A value of many lines covers the second tab in the smallest window | Left. The palette takes the height that its lines need, as for commands |

No run looked at the mends. Not shown to the run: a long value that is scrolled, a correction that is run again, a configuration that was changed for `define`. A user meets what the run did not use, which is the key, the typing and the time that an answer takes, in an installed hanji with ⇧⌘P.

Ended: 2027-01-01T13:25:53Z
