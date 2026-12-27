# Design

## Context

`hanji-app` holds the configuration. It loads the default configuration first and by itself, then `init.scm` of the person with the files that it loads, then `settings.scm`, and builds the parts of the window. `hanji check`, `hanji draw` and `hanji names` are the same program without a window.

What this unit stands on:

- The default configuration keeps the look of the window in `tokens.scm`: two tables of colours, one for each appearance, and a table of sizes. The files that build nodes read a token by its name from these tables. The names of the default configuration are not names of the files of the person, so a definition of the person changes no token.
- A configuration of the person comes into force whole or not at all. Each form of Scheme may read what an earlier form made, so a form cannot be judged alone.
- A thing that two files of the person set is an error of the kind `duplicate`. The settings rest on this rule: they offer no option that a file sets.
- A saved file is read again within 2 seconds, and the app keeps a copy of the last configuration that worked.
- A failure is told in a notice, of which the window shows one at a time, and in a line of the log.
- The checks of the tokens read the files of the default configuration as text and build its examples. They read no configuration of a person.

A trial outside the repository turned the lines of the example of the proposal into the Scheme of today, with the five copied files for the tokens, and `hanji check` and `hanji draw` took the result: the colour in both appearances, the height of the rows, the size of the letters and the key. The readers of this unit were not built for that trial.

## Decisions

### A second kind of file, in lines, beside the Scheme files

`~/.config/hanji/hanjirc` holds lines of words. A line is no form of the Lisp, and the Lisp does not change.

Reason: a line has no parenthesis to lose and sets one thing, which is all that a colour, a size, a font and a key need. Parts, commands and conditions need a language, and that stays Scheme.

Rejected: a form of the Lisp that sets a token in one line. It makes the 356 lines one too, and a lost parenthesis still keeps every change out. A notation of Scheme without outer parentheses (SRFI 49, SRFI 110, SRFI 119): the same language with marks of its own to learn, and with a rule for a line of one word on which the three disagree. Lines in the place of Scheme: a part of the window is a function.

Cost: two kinds of text shape one program.

### The lines are read with the Scheme files, after them

A person may have both. The lines are applied after `settings.scm`.

Reason: a person with one function in `init.scm` changes a colour in one line too, and a `bind` names a command that `init.scm` defines.

Rejected: reading one of the two, as an editor does that takes `init.vim` or `init.lua` and not both. A person with one command of their own would then write each colour of the window through five copied files.

### A line that cannot be applied is left out, and the Scheme files stay whole

Each line is judged alone. The lines that are right belong to the configuration, and the Scheme files work or fail as before, with the lines.

Reason: no line reads what another line made, so leaving one out changes the meaning of no other. A form of Scheme has no such promise. Of the terminals that were read, three leave a wrong line out and keep the rest (Ghostty, kitty, tmux), and the others take the defaults or keep the state before the change.

Rejected: keeping the whole file out for one wrong line, which takes away each right change with the wrong one. Applying the lines while the Scheme files fail: the window would then show a mixture that no reading of the files gives, of the old keys and parts with the new values.

Cost: while `init.scm` fails, a saved line waits with it.

### A thing is set once, and the line is what gives way

A line that sets what an earlier line of its file sets, or what a Scheme file sets, is left out with both places. A table of the colours of the terminals in a Scheme file counts as each of those colours.

Reason: the rule of the Lisp that each thing is set once lets a person read the value in force from one place, and the settings rest on it. Between a form and a line, the line is the one that can be left out without the rest.

Rejected: the later one wins, as in the file of a shell. A file would then hold a value that is not in force, and nothing would say so. The line wins over the Scheme files: the same, for a person who reads `init.scm`.

Cost: a person who chose a value in the settings and then writes a line for it is told, and takes one of the two away.

### A look holds colours and sizes alone, and the file of lines stands over it

`look <name>` applies the `set` lines of `looks/<name>` for tokens and for colours of the terminals. Each other line of a look is left out. A line of the file of lines for the same token is the one in force, wherever it stands, and is no duplicate.

Reason: a look is made to be taken from another person. The option of the start command names a program that each new tab runs, and a key runs a command, so a file from elsewhere sets neither. The page of one terminal on its themes warns of this, because a theme there may set nearly any option. A person who takes a look and wants one colour otherwise writes that line and keeps the rest.

Rejected: a look as any file of lines. A file of lines that includes another: the same reach, under another word. The font, the size of the letters and the opacity in a look: they are options of the person and of the computer, and a font may be missing there.

### A token gets its value without a change of a file of the default configuration

Before the default configuration loads for a configuration of the person, the program writes the text of `tokens.scm` that it holds anew in memory, with the values of the lines in the three tables of the tokens. The file `tokens.scm` of the repository and the files that build nodes stay as they are, and a configuration without a line for a token loads the text as it is committed.

Reason: the checks of the tokens read those files as text and build them as committed, and they hold for the default configuration whatever a person sets. The files of the person need no copy that goes stale with the next version.

Rejected: new tables put in place after the default configuration loaded, which was the first plan: the Lisp gives no way to replace a table of a loaded configuration, and this unit does not change the Lisp. A function of the Lisp through which each file reads a token, which changes each file that builds nodes and each check that reads them. Writing a changed `tokens.scm` into the folder of the person, which is the copy that this unit takes away.

### The names of the lines are the names that exist

An option has its name without the colon, a token the name of `tokens.scm`, a key and a command the names of the Lisp. The colours of the terminals, which are entries of two tables, get names of their own: `terminal-foreground`, `terminal-background`, `terminal-cursor`, `terminal-selection` and `terminal-color-0` to `terminal-color-15`. A colour has one value for both appearances or two, light and then dark.

Reason: one thing has one name in the Lisp, in the lines, in `hanji names` and in the settings. The two tables are one row of names in a line, because most people set a colour for both appearances at once.

Rejected: a line for each appearance (`set dark terminal-background …`), which doubles the lines of a look. A table written inside a line.

### A size keeps the form of its token

A token whose value in `tokens.scm` is a number takes a number, and one whose value is a percentage takes a number with `%`.

Reason: the file that builds the node reads the value in that form. A percentage in the place of a number would fail the building of the part, and with it the whole configuration, for a line that looked right.

### A note has a line of its own

A line that starts with `#` is a note. After a value a `#` belongs to its word.

Reason: a colour starts with `#`. A rule that tells a note from a colour inside a line would have to guess.

### A word in quotes is a text, and nothing else

Double quotes hold a word with spaces. A word in quotes is never a number, a colour, a key, a name or a word such as `off`.

Reason: one rule tells a program that is named `off` from the word, and a string `3` from the number.

Rejected: single quotes as well, and a backslash before a space. One way to write a space is enough for the names of fonts and folders.

### `hanji lines` prints the default configuration as lines

The command prints a line for each thing that a line may set, with the default value, from the default configuration that the program holds.

Reason: an example for each line is what a person needs to write one, and a printed list cannot fall behind the program. In a survey of a system that is configured in Scheme, a shortage of examples was the difficulty that most people named.

Rejected: a list in `README.md`, which is written by hand and falls behind.

### The check ends with 1 for a line that would be left out

`hanji check` prints the fault of each such line as it prints an error, and ends with 1.

Reason: a person or an agent runs the check to learn what is wrong before saving, and a line that the app would pass over is that.

Cost: the check ends with 1 for a configuration that the app takes in part.

### One notice for the lines that were left out

The notice gives the count and the place of the first fault with its kind and its nearest name. Each fault stands in the log.

Reason: the window shows one notice at a time. The count says that there is more, and the first place is where a person starts.

### Reading a line knows no setting

One module of `hanji-configuration` turns a text into lines of words with their places and knows no name. A second gives a line its meaning against the names of the options, of the tokens and of the colours, and gives a setting or a fault. The join with what the Scheme files set, and the tables of the tokens, are in the loading of the configuration. `hanji-app` reads the files, watches them and tells the faults.

Reason: the form of a line and the list of what can be set change for different reasons. The first is tested with texts alone.

## Details that this design settles

- A number is digits with at most one `.` among them and at most one `-` before them. `1e3` and `.5` are no numbers. A `%` stands right after its number.
- `on` and `off` are the two words of a switch. `true`, `yes` and `1` are not taken.
- A word is told from a text by its place in the line, and not by how it looks: each word after the name of `new-tab-command` is a text, also `5`.
- The fault of a `bind` or of an `unbind` has the kind and the words that the error of `bind-key` or of `unbind-key` has for the same key and command.
- A token that a look sets and that the file of lines sets too is no fault in either file.
- `hanji format` changes no file of lines and no look. `hanji write-default` writes none.
- While the item `기본 설정 사용` has its check mark, no line is in force, as the spec `lisp` says of each file of the person.
- The lines act on this window, as the options of a Scheme file do, also while it shows another computer.
- The program keeps the text of the guide that the version before this unit wrote, to tell a guide that nobody changed from one that a person wrote.

## Details that the review of the scenarios settled

- A byte order mark at the start of a file does not belong to its first line. A file with one is valid UTF-8, and a fault that says that `set` is no first word would name nothing that a person sees.
- Inside quotes a `\` before another character than `"` or `\` is a fault of the kind `read`. Dropping it or keeping it in silence would change the argument of a command without a word.
- A token that a part of the person does not read changes nothing there, and that is not told. Which tokens a part reads is known for the parts of the default configuration alone, and a person who wrote a part chose its values.
- A word that is no colour is a fault of the kind `value` for a colour of the terminals as for a token.
- A line that was left out sets nothing. A later line for the same thing is applied, and the line of a look under it stays in force.
- In a look, a line that the file of lines would leave out has the fault that it has there, with its nearest name. `not-allowed-here` is for a line that is right and that a look may not hold.
- When a part of the person fails with the value of a line that is right by itself, the configuration does not work, as when a part fails with an option of a Scheme file. The value is right, and the part is what fails, so no line is picked to be left out.
- When the file of lines or a look takes the configuration past the limit of 64 files or of 4 MiB together, that file is the one that is not applied, and the Scheme files hold.
- A list of faults that is cut at 100, in the log or in the output of the check, ends with the count of the others.
- While the Scheme files do not work, `hanji check` prints the faults of the lines that do not rest on those files, so that one run tells both.
- A guide that an earlier version wrote and that nobody changed is written anew, so that an agent in the folder learns of the file of lines.

## Details that the build settled

- The examples of the default configuration read `size-row` and `size-list` for their frames while they load, so the frame of an example follows a line for one of the two. A frame takes no side under 1 point, and a line may set a size to 0: a side of the frame of such an example is 1 point then, so that a line that is right does not keep the configuration out.
- A `bind` line whose command does not exist has the kind that the error of `bind-key` has, which is `value`.
- A wrong count of arguments of a `bind` line stands at the first word of the line, as the error of `bind-key` stands at its form.
- The lines of a file are judged in one go when the configuration is read, and not in slices between two frames.

## How far the tests go

Tests give texts to the reader of lines and read the lines and the faults. Tests of the configuration load a folder with a file of lines, a look and Scheme files and read the options, the keys, the built nodes and the faults. Tests of the commands run `check` and `lines` and read their output and their end codes. The checks of the tokens run as before.

A person looks at these at the first install of a build of this unit:

| Step | What has to be seen |
| --- | --- |
| Save a file of lines with a colour of the window and a size while the app runs | The window changes within 2 seconds |
| Save it with a misspelt name on one line | The other lines stay in force, and the notice gives the count, the place and the nearest name |
| Put a look into `looks/` and name it | The colours of the window and of the terminals are those of the look in both appearances |
| Open the settings while a line sets the size | The row shows `hanjirc에서 정한 값이에요` |

## The questions of the design levels

| Level | Question | Answer | Where it is checked |
| --- | --- | --- | --- |
| Code | Is each responsibility clear, and are those with different reasons to change apart? | The form of a line and the meaning of a line are two modules, and the join with the Scheme files is in the loading | The tests of each module |
| Code | Are external values kept apart from internal assumptions? | A file of lines and a look are texts from outside: each word is checked against the names and the ranges before it becomes a setting, and a look is held to tokens and colours | `lines`: "A value that the option does not take", "A look that holds other lines" |
| Code | Does it hold on the combined path? | A line goes through the reading of the configuration and comes into force with it, by no shorter way | `lines`: "A line is saved while the app runs", "The Scheme files do not work" |
| Architecture | Who owns the data and the rules? | The person owns `hanjirc` and `looks/`, and hanji writes neither. The ranges of an option are those of the spec `lisp`, and the tokens those of `tokens.scm` | `lines`: "The ends of the ranges", "A size in the other form" |
| Architecture | Do the dependencies point in the intended direction? | The Lisp knows nothing of the lines. The lines name options, tokens, keys and commands that exist | `lines`: "A command of the Scheme files" |
| Architecture | What is compatible? | A configuration without a file of lines behaves as before, and no file of the default configuration changes | `lisp`: "A user without a configuration"; the checks of the tokens |
| Architecture | How far does a failure reach? | A wrong line reaches that line. A file that cannot be read reaches its lines. A failure of the Scheme files reaches the whole configuration, as before | `lines`: "A wrong line among right ones", "A file of lines that cannot be taken" |
| Architecture | Does a later step put right in silence what the product itself sent unfinished? | No. A line that gives way to a Scheme file is told with both places, and none wins in silence | `lines`: "A line and `init.scm` set one option" |
| Screen | What does the person decide, and do the states match the actions? | The settings offer no option that a line sets, and say which file sets it | `lines`: "A line sets the size" |
| Content | Which words does the screen show? | One sentence in 해요체 that says what was done, with the count as a digit, and then the place | `lines`: "One line was left out" |
| Catalog | Which entries change? | None. The notice and the row of a setting are the components that exist, with another text | The checks of the catalogue |

## Risks

- A person meets a line in a text for hanji and a form in another, and cannot tell which file takes which.
- A look that sets colours that cannot be read is applied. The menu item `기본 설정 사용` is the way out, as for each configuration.
- A line that holds the printed words of the shipped start command keeps them when a later version ships others.

## Not verified

The unit is built. The runs that built it ran the tests of the files that they wrote or changed, each picked out by its file, and those tests passed. The built program was run on a made-up folder with a file of lines and a look: `hanji check` printed the fault of each of five lines in the order in which they are read and ended with 1, `hanji lines` printed 76 lines and ended with 0, and `hanji draw` drew the row of the shown tab 54 points high where it is 46 without the file.

Each check of the repository then ran once on the tree of this unit, which stands on the unit `a-text-from-outside-reaches-a-session`, and ended with 0 after its mends: the tests of the workspace (3,100 passed, and 936 of `hanji-holder`), the tests of the reference engine and of the five fuzz packages, the tests of `relay`, `bundle` and `web`, the 143 Swift tests, and the lints, the formats and the type checks. The lint of Rust had refused eight places, one in the code and seven in tests, and `web` did not build with lock files that held the version before; both were mended before that run.

| What is not known | What shows it |
| --- | --- |
| How the window shows the notice of the lines that were left out, and whether a saved line changes the window within 2 seconds. No window was started | The steps of the table under `How far the tests go`, at the first install of a build of this unit |
| How long the release build takes to judge a file of lines of 1 MiB. The debug build took 3.3 seconds for 65,536 misspelt lines, in a measuring test that was taken out again | A measuring run of the release build |
| Whether people write lines with fewer faults than forms. No source that was read measured it | Nothing of this unit |

## Domains read

`disciplines/design` (the levels, software design and content) of the notes of the team that are kept outside this repository, and of the same notes `customizing-a-terminal` (shells, terminals and multiplexers, line syntax over a language, what people change and what breaks) and the file on the Lisp of hanji. The page of Ghostty on themes, the sources of Ghostty and of kitty for a wrong line, the three SRFIs and the survey of Guix of 2024 are cited there, and were not read again for this design.

## Scenario review

One run searched the 22 requirements and the 118 scenarios of the delta specs as they stood before it. It returned 114 clauses, 39 of them not shown or shown in part, and 13 behaviors that every scenario of their requirement passed.

Ended: 2026-12-26T17:34:41Z

Cut:

- Split: `The file of lines and its look are files of the configuration` held two behaviors. That a file that cannot be taken is applied in no line became the requirement `A file that cannot be taken is applied in no line`, with the scenarios `A file of lines that cannot be taken` and `A look that cannot be taken`.
- Reworded: the scenario `A name that is near to none` named `terminal-color-16`, which has two possible nearest names. The name was taken out, so that the scenario has one result.
- Written: `bind "cmd+k" new-tab` was added to the scenario `Quotes around what is no text`, because the sentence names a key among the places where a word in quotes is a fault.

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| `bind`, `unbind` and `look` as first words; a `#` right before a letter and after a tab | | `lines`: "Each of the four words", "A line without a word and a line of a note" |
| A file with a byte order mark leaves its first line out | "a byte order mark at the start of the file do not belong to a line" | `lines`: "A file that starts with a byte order mark" |
| A tab inside quotes; a folder and an argument of a key in quotes; the name of a setting and of a command in quotes | | `lines`: "A tab inside quotes", "A folder and an argument of a key in quotes", "Quotes around what is no text" |
| A `\` before another character is dropped in silence | "a `\` before another character is a fault of the kind `read`" | `lines`: "A backslash before another character" |
| The limit of 1,024 arguments, an opacity above 1, the ends of the ranges of the options; a text with quotes; the two tables of the colours | "No line names the options `:light-colors` and `:dark-colors`" | `lines`: "The ends of the ranges of the options", "A value that the option does not take", "A text in quotes beside one without", "A table of the colours of the terminals is named" |
| A token of `spacing-`, `radius-` and `color-text-` that changes what is drawn; a node outside the agent list; the ends and the values below 0 | | `lines`: "A gap, a radius and a colour of text", "A token that several parts read", "A value that the token does not take", "The ends of the ranges" |
| A token changes nothing in a part of the person, and nothing says so | "A node that a part of the person builds has what that part gives it, and a token that no such node reads changes nothing there and is no fault" | `lines`: "A part of the person does not read the token" |
| A word that is no colour has another kind for a colour of the terminals than for a token | "A word that is no colour is a fault of the kind `value` that gives the two forms of a colour" | `lines`: "A word that is no colour" |
| The place of the fault of an unknown name; a name near a colour of the terminals; a name that differs by two letters and by three | | `lines`: "A name with a letter missing", "Two letters and three" |
| A count of arguments that is too small | | `lines`: "An argument too few" |
| A name of a look with a digit and a hyphen; a colour of the terminals under a line of the file; a look that may not be read, and the place of its fault | | `lines`: "A name with a digit and a hyphen", "A line of the file stands over the look", "A look that is not there" |
| A line of the file that was left out still stands over the look | "unless a line of the file of lines that is applied sets that token or colour" | `lines`: "A line of the file that was left out does not stand over the look" |
| A folder in a look; a misspelt line of a look is told as `not-allowed-here` without its nearest name | "A line that the file of lines would leave out has in a look the fault that it has there" | `lines`: "A look that holds other lines", "A line of a look with a fault of its own", "A fault inside a look" |
| Two lines for one colour of the terminals; a file that `init.scm` loads; a line of a look beside a Scheme file; an `unbind` on a key that a Scheme file binds; `:light-colors` | | `lines`: "Two lines set one setting", "A line and a file that `init.scm` loads set one option", "A line of a look beside a table of a Scheme file", "One key twice", "A colour of the terminals beside a table of a Scheme file" |
| A line that was left out counts as an earlier line that sets | "A line that was left out sets nothing" | `lines`: "The earlier line was left out" |
| The lines are read at each reading of the configuration | | `lines`: "A Scheme file is saved beside lines that did not change" |
| Whether a line that is right alone and makes a part of the person fail is left out | "That holds too when a part of the person fails with the value of a line that is right by itself" | `lines`: "A part of the person fails with the value of a line" |
| A look that appears and one that goes away | | `lines`: "A look that was missing appears", "A look goes away" |
| A small file of lines as the 65th file fails the whole configuration | "that takes the configuration past its limit of files or of size together ... is applied in no line" | `lines`: "The file of lines is one file too many" |
| The order of the faults when a line before the `look` line fails; a look that is applied in no line; a notice that leaves by itself | | `lines`: "A line before the look was left out", "A file that is applied in no line", "Time passes" |
| What a line of the log holds; the look among the files that were read | | `lines`: "An agent saved a file of lines with two faults" |
| A list that is cut at 100 does not say so, in the log and in the check | "one further line gives the count of those that are not written"; "and then the count of the others" | `lines`: "More lines were left out than the log takes"; `lisp`: "More faults of lines than the check prints" |
| `hanji lines` beside a broken `init.scm` and a `settings.scm`; that it opens no window; the options and the keys of its output | | `lines`: "A person has files of their own", "The lines of the default configuration", "The output is a file of lines" |
| The look that the file of lines names, in the reading of the configuration | | `lisp`: "The file of lines beside `init.scm`" |
| The check writes a fault of a line to the log; the line of the source | | `lisp`: "A faulty line is checked while the log is read", "A line that would be left out" |
| The check prints the error of `init.scm` alone and does not say that the lines were not read | "When the Scheme files do not work, it still prints the faults of the lines" | `lisp`: "The Scheme files and a line both fail" |
| What each of the three commands does, in the guide | | `settings`: "The guide is written" |
| A guide of an earlier version that nobody changed stays, without the file of lines | "An `AGENTS.md` that holds exactly what hanji wrote, for another path of the program or in an earlier version, is written anew" | `settings`: "An earlier version wrote the guide" |

Three sentences said what another requirement says, and the words were taken out: that a colour of a token and a key are written without quotes, which the requirement on quotes says, that the colours of the terminals stand in two options, which the requirement on what is set once says of a Scheme file, and that a look that may not be read is a fault, which the requirement on `look` says.

Asked:

- none. Nothing written answered the behaviors of the rows above that have a sentence. Each is a detail of the lines, and the design settles it under `Details that the review of the scenarios settled`.

Dropped:

- none

A second run searched the requirement `bind` makes a key run a command of the spec `lines` alone, after the scenario `A command that does not exist` came to name the fault of `bind-key` in the place of the kind `unknown-name`, which was another kind than the one that its requirement gives. It returned 8 clauses, 3 of them shown in part, and 1 behavior.

Ended: 2026-12-26T21:55:04Z

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| A key that the default configuration binds; two arguments and their order; a number that is a decimal or below 0 | | `lines`: "A default key gets another command", "Two arguments in their order" |
| A key with `ctrl` or `shift`, another order of the modifiers, a sign, a named key, a key of `f1` to `f20` alone | | `lines`: "Keys as the Lisp writes them" |
| A command of the person that takes the place of a default one fails for the default key, while a line binds that key | "`bind` and `unbind` do what `bind-key` and `unbind-key` do" of the proposal; the requirement says now that such a key is no default key any more, also where the Scheme files are judged | `lines`: "A line takes the place of the default key of a replaced command" |

Not searched: the sentences and the scenarios that the rows above name, and the requirement `A guide for the agent lies in the folder` of the spec `settings`, which the review added to the delta.
