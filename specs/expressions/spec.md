# expressions

## Purpose

How a person runs an expression of the Lisp in the field of the command palette, and what stands there then. How the palette opens, closes and takes keys is in the spec `command-palette`, and what an expression may call is in the spec `lisp`.

- An expression is a text in the field of the command palette that starts with `(`, spaces before it not counted.
- The answer is what stands under the field after an expression ran: its value, or an error.

## Requirements

### Requirement: An expression takes the place of the list

While the field holds an expression, the palette shows no command and does not say `맞는 명령이 없어요`, and the field of the default part shows its text in the font of the terminals. When the text is no expression any more, the list stands there again, as the spec `command-palette` says for a changed text.

#### Scenario: A parenthesis is typed and deleted

- **WHEN** the person opens the palette and types `(`, and then deletes it
- **THEN** the palette shows the field alone after the first key, in the font of the terminals, and every command with the first one chosen after the second

#### Scenario: Spaces before the parenthesis, and a parenthesis after a letter

- **WHEN** the person types two spaces and `(view)`, and in another case `탭 (`
- **THEN** the palette shows no command in the first case, and says `맞는 명령이 없어요` in the second

#### Scenario: The arrows

- **WHEN** the person types `(view)` and presses the arrow down
- **THEN** the field keeps its text, no command is shown, and no program gets a byte

### Requirement: Return runs the expression

Return, also that of the keypad, runs the expression. The palette stays open, the text stays in the field with its cursor, and the answer stands under it when the expression ended. Each further Return runs the expression again. A Return that ends a composition runs the expression with the text that it ended. From a Return until the answer to it, another Return on the same text does nothing, also while the expression waits for its turn. A Return on a text that the person changed since asks for that text too, and it runs after the one before it. The repeats of a Return that the person holds do nothing.

#### Scenario: The count of the tabs

- **WHEN** the person types `(length (get (view) :tabs))` in a window with three tabs and presses Return, and in another case the Return of the keypad
- **THEN** `3` stands under the field, and the palette is open with the text and with its cursor at the end

#### Scenario: It runs again

- **WHEN** the person runs `(length (get (view) :tabs))`, another window opens a tab, and the person presses Return again
- **THEN** the answer is a number that is larger by one

#### Scenario: Return while a syllable is composed

- **WHEN** the person types `(name-tab 1 "결제")` with the Korean input method, and in another case `(string-length "탭`, and presses Return while `탭` is still composed
- **THEN** the first tab is named `결제` in the first case, and in the second the answer is the error of a form that is not closed, and the field holds `(string-length "탭`

#### Scenario: Return is held, and pressed while the expression waits

- **GIVEN** a holder that answers after 2 s
- **WHEN** the person types `(open-tab)`, holds Return for 1 s and then presses it once more
- **THEN** one tab is opened, and no program gets a byte

#### Scenario: Return is held after the expression ended

- **GIVEN** an `init.scm` with `(define-value 'count 0)`
- **WHEN** the person types `(set-value! 'count (+ 1 (value 'count)))` and holds Return for 2 s
- **THEN** the value is 1

#### Scenario: Return twice while the expression waits for its turn

- **GIVEN** a holder that answers after 2 s, and a command of the person that calls `(open-command-palette)` and then `(close-tab 1)`
- **WHEN** the person runs the command, types `(open-tab)` in the palette and presses Return twice before the holder answered
- **THEN** one tab is opened after the first tab was closed

#### Scenario: Another expression while the first waits

- **GIVEN** a holder that answers after 2 s
- **WHEN** the person runs `(open-tab)`, and changes the text to `(+ 1 2)` and presses Return before the holder answered
- **THEN** `3` stands under the field after the tab was opened, and the answer of `(open-tab)` never does

### Requirement: An expression runs as a command does

An expression runs after the commands that were asked for before it, and within the limits of a command. It may call what a command may call. It knows each name that `init.scm` knows at its end, the functions and the values of the files in force among them, and no other: a function that the default configuration defines for itself is no name of an expression. What it sets with `set-value!` holds as if a command had set it. What it shows is shown under the palette. What it opens closes the palette, as the spec `command-palette` says.

#### Scenario: It shows another tab

- **WHEN** the person runs `(select-tab 2)` while the first tab is shown
- **THEN** the second tab is shown under the palette, `#t` stands under the field, and after Escape the keyboard is in the second tab

#### Scenario: The functions and the values of the files

- **GIVEN** an `init.scm` with `(define (double number) (* 2 number))` and `(define-value 'wide #f)`, and a part that reads `(value 'wide)`
- **WHEN** the person runs `(double 21)`, and then `(set-value! 'wide #t)`
- **THEN** the answers are `42` and `#t`, and the part is built with `#t`

#### Scenario: The files were saved and do not work

- **GIVEN** an `init.scm` in force that defines `double`
- **WHEN** a saved `init.scm` without `double` fails to load, and the person runs `(double 21)`
- **THEN** the answer is `42`

#### Scenario: No file of the person

- **WHEN** the person runs `(+ 1 2)` without a configuration
- **THEN** the answer is `3`

#### Scenario: A function of the default configuration

- **WHEN** the person runs `(command-palette-of (view) (table))`
- **THEN** the answer is the error of an unknown name

#### Scenario: It waits for a command

- **GIVEN** a holder that answers after 2 s, and a command of the person that calls `(open-command-palette)` and then `(open-tab)`
- **WHEN** the person runs the command, and `(+ 1 2)` in the palette before the holder answered
- **THEN** `3` stands under the field after the tab was opened, and not before

#### Scenario: It opens something

- **WHEN** the person runs `(open-settings)`
- **THEN** the palette is gone, and the settings are open

#### Scenario: It does not end

- **GIVEN** an `init.scm` with `(define (turn) (turn))`
- **WHEN** the person runs `(turn)`
- **THEN** the answer is the error of the limit of steps, which gives 1,000,000, and the terminals took keys and showed output meanwhile

#### Scenario: The other limits

- **GIVEN** an `init.scm` with `(define (deep) (+ 1 (deep)))` and `(define (grow text) (grow (string-append text text)))`, and a holder that does not answer
- **WHEN** the person runs `(deep)`, `(grow "ab")` and `(open-tab)`, one after the other
- **THEN** the answers are the errors of the limit of depth, of memory and of waiting, each at the number that the spec `lisp` gives for a command

### Requirement: An expression leaves the configuration as it is

What an expression defines inside itself is gone when it ended. Running it adds no command, no key and no part, changes no value that the expression does not set, and writes no file that the expression does not ask for. Nothing of the files of the person happens a second time: no `log-message` at their top comes into the log again, and no `define-value` gives a value its first content back.

#### Scenario: A definition inside it

- **WHEN** the person runs `(let ((count 3)) (* count 2))`, and then `(* count 2)`
- **THEN** the first answer is `6`, and the second the error of an unknown name

#### Scenario: The commands, the keys and the parts

- **WHEN** the person runs `(+ 1 2)` and deletes the text
- **THEN** the list holds the commands that it held before, each with the key that it had, and the parts are those that stood there

#### Scenario: A value that was set

- **GIVEN** an `init.scm` with `(define-value 'wide #f)`
- **WHEN** the person runs `(set-value! 'wide #t)`, and then `(value 'wide)`
- **THEN** the second answer is `#t`

#### Scenario: An option that is saved

- **WHEN** the person runs `(+ 1 2)`, and then `(save-option :font-size 16)`
- **THEN** `settings.scm` is as it was after the first, and holds the size after the second

#### Scenario: A file that writes into the log

- **GIVEN** an `init.scm` with `(log-message "read")` at its top
- **WHEN** the person runs `(+ 1 2)`, and then `(log-message "ran")`
- **THEN** the log holds `read` once since the start of the app, and `ran` once

### Requirement: The value stands under the field as the Lisp writes it

The value is written as the form that the Lisp would read, a string between its quotes, a list in parentheses, a table as `(table :name value)`, a function of the language as its name, another function as `a function`, an error that the expression caught as `an error of the kind <kind>`, and a refusal inside a list or a table as `a refusal with the reason <reason>`. It stands in the font of the terminals, in lines of at most 56 columns, where a letter takes as many as in a terminal and one of Hangul two, broken at a space where there is one. Of a value whose text is longer than 4 KiB the first 4 KiB stand there with `…` after them. Lines that do not fit into the palette scroll by the wheel. A change of the text in the field takes the value away, and the closing of the palette takes each answer away. After a further Return the answer before it stands until the new one comes, and for 200 ms at most.

#### Scenario: Each kind of value

- **WHEN** the person runs `(+ 1 0.5)`, `(string-append "결" "제")`, `(list 1 'a "b")`, `(table :a #t)`, `(list)`, `(begin car)` and `(lambda (a) a)`, one after the other
- **THEN** the answers are `1.5`, `"결제"`, `(1 a "b")`, `(table :a #t)`, `()`, `car` and `a function`

#### Scenario: A value that is written in a form of its own

- **WHEN** the person runs `(begin "a\"b")`, `(cons 1 2)`, `(begin 2.0)` and `(guard (e (#t e)) (car 1))`, one after the other
- **THEN** the answers are `"a\"b"`, `(1 . 2)`, `2.0` and `an error of the kind type`

#### Scenario: A value of several lines

- **WHEN** the person runs `(iota 40)`
- **THEN** the answer stands in two lines in the font of the terminals, each at most 56 columns long, and no number is broken

#### Scenario: The narrowest window

- **WHEN** the person runs `(iota 40)` in a window that is 480 points wide
- **THEN** each number of the answer is seen, and no line ends with `…`

#### Scenario: A word that is longer than a line

- **WHEN** the person runs an expression whose value is a string of 100 letters without a space, and in other cases one of 100 syllables of Hangul and one of 60 emoji
- **THEN** the lines hold 56 columns each but the last, and in the other cases 28 syllables and 28 emoji each at most

#### Scenario: A value that is very long

- **WHEN** the person runs `(iota 5000)` and turns the wheel down over the answer
- **THEN** its first lines stand there, and after the wheel later ones, of which the last ends with `…`, and all of them hold 4 KiB without the ends of the lines

#### Scenario: The text changes

- **WHEN** the person runs `(+ 1 2)` and types a letter
- **THEN** the value is gone

#### Scenario: The palette closes

- **WHEN** the person runs `(+ 1 2)`, and in another case `(length 3)`, closes the palette and opens it again
- **THEN** the field is empty, and every command stands under it

#### Scenario: It runs again and waits

- **GIVEN** a holder that answers the first time at once and then after 2 s
- **WHEN** the person runs `(open-tab)` and, when the number of the new tab stands there, presses Return again
- **THEN** the number is gone after 200 ms, and the number of the next tab stands there when it was opened

#### Scenario: It runs again and ends at once

- **WHEN** the person runs `(+ 1 2)` and presses Return again
- **THEN** `3` stands there without a moment in which no answer does

#### Scenario: A refusal in a list

- **WHEN** the person runs `(list (close-tab 99))`, and in another case `(table :a (close-tab 99))`
- **THEN** the answer is `(a refusal with the reason no-such-tab)`, and in the other case `(table :a a refusal with the reason no-such-tab)`

### Requirement: An error stands in the place of the value

An expression that fails gives a sentence for a person in the place of the value, in the colour of an error. The sentence says what is wrong in the words that the spec `lisp` has for the kind of the error. Before them stands the place: the number of the character in the field, as `<n>번째 글자`, or the file, the line and the column when the error is in a file of the person. Under it stand, in the font of the terminals, the message, what was expected and what was found, as `hanji check` prints them after the kind, in lines that are broken and cut as those of a value. The errors of this table have the sentence that stands beside them in place of the words, and the lines of the table under it:

| Error | Sentence | Under it |
| --- | --- | --- |
| A name that is not known, for which the Lisp gives a nearest one | `모르는 이름이에요: <name>` | `비슷한 이름: <the nearest name>` alone |
| Another name that is not known | `모르는 이름이에요: <name>` | as for the other errors |
| A call in the text that is allowed only while the files are loaded, and a `define` in the text where the Lisp allows none | `파일에서만 쓸 수 있어요. init.scm에 적어 주세요` | nothing |
| More than one form | `식은 하나만 돌릴 수 있어요`, without a place | nothing |

An error stands while the person corrects the text, and is gone when the text is no expression any more. What the Lisp says of the end of the field is `the end of the text`, as it says it of a file. No notice comes for an error that stands in the palette, and the log holds it as it holds the failure of a command, with `/expression:1:<n>` as the place of an error in the text, and with the calls of the text that led to an error in a file.

#### Scenario: A misspelled name

- **WHEN** the person runs `(slect-tab 2)`
- **THEN** the answer is `2번째 글자: 모르는 이름이에요: slect-tab`, under it stands `비슷한 이름: select-tab` alone, no notice comes, and the log holds a line with `slect-tab`

#### Scenario: The text is corrected

- **WHEN** the person runs `(slect-tab 2)`, writes the missing letter and presses Return
- **THEN** the sentence and the nearest name stand there until the Return, and then the answer is `#t` and the second tab is shown

#### Scenario: The parenthesis of a wrong text is deleted

- **WHEN** the person runs `(slect-tab 2)`, deletes the text, and writes `(slect-tab 2)` again without a Return
- **THEN** the commands stand under the empty field, and no answer stands under the written text

#### Scenario: A name that is near no other, and one of another Lisp

- **WHEN** the person runs `(frobnicate)`, and in another case `(setq x 1)`
- **THEN** the answer starts with `2번째 글자: 모르는 이름이에요: frobnicate`, and in the other case with `2번째 글자: 모르는 이름이에요: setq`, under which the Lisp says what to use in its place

#### Scenario: A wrong value

- **WHEN** the person runs `(length 3)`
- **THEN** the answer starts with `1번째 글자: 값의 종류가 맞지 않아요` in the colour of an error, and under it stand in the font of the terminals the message that `hanji check` prints for the same call in a file, what was expected, and that the integer 3 was found

#### Scenario: A wrong value that is very long

- **WHEN** the person runs `(+ 1 (iota 5000))`
- **THEN** the sentence stands there, and under it lines of at most 56 columns, of which the last ends with `…`, and no part of the window fails

#### Scenario: A wrong value in a function of the person

- **GIVEN** an `init.scm` whose function `count-of` calls `(length 3)` on line 4, column 3
- **WHEN** the person runs `(count-of)`
- **THEN** the answer starts with `init.scm:4:3: 값의 종류가 맞지 않아요`, and the line of the log names `count-of` and `/expression:1:1`

#### Scenario: Spaces before the expression

- **WHEN** the person runs two spaces and `(length 3)`
- **THEN** the answer starts with `3번째 글자`, and the log holds a line with the place `/expression:1:3`

#### Scenario: A function of the person that binds a key

- **GIVEN** an `init.scm` whose function `binds` calls `bind-key` on line 1, column 17
- **WHEN** the person runs `(binds)`
- **THEN** the answer starts with `init.scm:1:17: 여기에서는 쓸 수 없어요`

#### Scenario: A define at the start of a body

- **WHEN** the person runs `(let () (define width 3) (* width 2))`
- **THEN** the answer is `6`

#### Scenario: A parenthesis is missing, and one is too many

- **WHEN** the person runs `(select-tab 2`, and in another case `(select-tab 2))`
- **THEN** the answer starts with `1번째 글자: 쓰는 법에 맞지 않아요`, under it stands that `)` is missing before the end of the text, and in the other case the answer starts with `15번째 글자: 쓰는 법에 맞지 않아요`, and the same tab is shown

#### Scenario: What holds only in a file

- **WHEN** the person runs `(bind-key "cmd+e" 'new-tab)`, `(define width 3)` and `(load "a.scm")`
- **THEN** each answer is `1번째 글자: 파일에서만 쓸 수 있어요. init.scm에 적어 주세요`, and `cmd+e` does what it did

#### Scenario: A define inside the expression

- **WHEN** the person runs `(begin (define width 3) (* width 2))`
- **THEN** the answer is `8번째 글자: 파일에서만 쓸 수 있어요. init.scm에 적어 주세요`

#### Scenario: What holds only in a part

- **WHEN** the person runs `(row (text "a"))`
- **THEN** the answer starts with the place and `여기에서는 쓸 수 없어요`

#### Scenario: Two forms

- **WHEN** the person runs `(select-tab 2) (select-tab 3)`
- **THEN** the answer is `식은 하나만 돌릴 수 있어요`, and the same tab is shown

#### Scenario: A refusal

- **WHEN** the person runs `(close-tab 99)`, in another case `(close-tab 1)` while the holder is not reached
- **THEN** the answer is the sentence that a command which ends with this refusal shows as its notice, and in the other case `명령이 거절됐어요: disconnected`, and no notice comes

### Requirement: An answer whose palette is gone is told as that of a command

When the palette closed, or its text changed, before the expression ended, its value is shown nowhere, and its error or its refusal comes as the notice that a command would have, in which the place of an error in the text is `<n>번째 글자`. The expression goes on to its end.

#### Scenario: Escape while it waits

- **GIVEN** a holder that answers after 2 s
- **WHEN** the person runs `(open-tab)` and presses Escape, and in another case runs `(open-tab :folder "/none")` and presses Escape, where the holder refuses for the folder
- **THEN** the new tab is shown in the first case without a notice, and in the other the notice of a folder that cannot be opened comes

#### Scenario: The text changes while it waits

- **WHEN** the person runs `(open-tab)` and types a letter before the holder answered
- **THEN** the tab is opened, and no answer stands under the field

#### Scenario: An error after the palette is gone

- **GIVEN** a holder that answers after 2 s
- **WHEN** the person runs `(begin (open-tab) (length 3))` and presses Escape, and in another case types a letter
- **THEN** the notice of a command that did not end comes each time, with `19번째 글자` as the place, and the words for a value of a wrong kind

#### Scenario: The window changes to another computer

- **WHEN** the window changes to another computer while `(open-tab)` waits for the holder
- **THEN** the notice is `창이 다른 컴퓨터로 바뀌어서 명령을 멈췄어요: (open-tab)`

### Requirement: VoiceOver says the answer

When an answer comes to stand under the field, VoiceOver gets it: the value, or the sentence and the lines under it, cut after 200 characters.

#### Scenario: A value, an error and a long value

- **WHEN** the person runs `(+ 1 2)`, then `(slect-tab 2)`, and then `(iota 5000)`
- **THEN** VoiceOver gets `3`, the sentence of the error with the nearest name after it, and the first 200 characters of the list with `…`
