# An expression runs in the field of the command palette

## Why

A person who writes `init.scm` learns what a function gives only by saving a file with a command, a key and a log line, and by pressing that key. Emacs runs an expression at once with `M-:` and shows its value in the same place. The field of the command palette takes a text already, so it is the place where hanji does the same.

## What changes

- A text in the field of the command palette that starts with `(` is an expression. The list of commands gives way while it stands there.
- Return runs the expression. The palette stays open, the text stays in the field, and the value stands under it, written as the Lisp writes it. Return runs it again.
- An expression may call what a command may call, and the functions, the values and the names of the files of the person that are in force. `(length (get (view) :tabs))` gives the count of the tabs, and `(select-tab 2)` shows the second tab.
- An error stands in the same place in a sentence for a person: what is wrong, where in the text or in which file, the word that is wrong, and under it the nearest name when there is one.
- What holds only in a file, such as `define` and `bind-key`, is answered with the sentence that it is to be written into `init.scm`.
- The part `:command-palette` gets the value or the error in its table, so a person who writes the part anew can show them in another way.

## What stays

- A text that does not start with `(` finds commands as before.
- No other program evaluates a form in the app. The text comes from the field alone, by the keys or by pasting, and it runs only by Return.
- Running an expression changes nothing of the configuration by itself, and what it defines is gone when it ended. A function that it calls does what it does for a command: `(save-option :font-size 16)` writes `settings.scm`.
- Commands and expressions run one after the other, each within the limits of a command.

## Limits

- One expression runs at a time. A text with two forms is an error. Another expression that the person asks for meanwhile waits for its turn.
- Of an expression that is pasted in several lines the field takes the first line, as it does of every pasted text.
- There is no list of the expressions that ran before. The text in the field is gone when the palette closes.
- Nothing completes a name while it is typed. The nearest name stands in the error.
- A value is shown up to 4 KiB and can be read, and not selected or copied.
- The palette is not there in the quick terminal, so no expression runs for it.
- The functions of the default configuration are no names of an expression, as they are none of `init.scm`.

## Capabilities

- `command-palette`: when a text is an expression, what Return does then, and what stands under the field.
- `lisp`: an expression as a fourth thing that runs, what it may call, the names that it knows, its errors, and the sentence on other programs.
- `components`, `catalog`: the look of a value and of an error under the field.
