## MODIFIED Requirements

### Requirement: The configuration starts at `init.scm`

The app reads `~/.config/hanji/init.scm` and the files that it loads, then `settings.scm` of that folder, which the spec `settings` describes, as if `init.scm` loaded it on its last line, then the file of lines `hanjirc` of that folder with the look that it names, as the spec `lines` says, and no other file of the folder. Without the folder, or without each of the three files, the default configuration is in force, and no failure is shown.

#### Scenario: A user without a configuration

- **WHEN** the folder does not exist and the app starts
- **THEN** the default configuration is in force, no notice is shown, and the folder is not made

#### Scenario: `init.scm` is deleted while the app runs

- **WHEN** the user deletes `init.scm`, and the folder holds neither a `settings.scm` nor a `hanjirc`
- **THEN** the default configuration comes into force, and no notice is shown

#### Scenario: A file that is not loaded

- **WHEN** the folder holds `old.scm`, which no file loads, with an error in it
- **THEN** the configuration works

#### Scenario: A look that no line names

- **WHEN** `looks/night` holds a line with a fault, and the file of lines names no look
- **THEN** the configuration works, and no line is left out

#### Scenario: The file of lines beside `init.scm`

- **WHEN** `init.scm` binds a key, `hanjirc` holds `set font-size 16` and `look paper`, and `looks/paper` holds `set size-row 54`
- **THEN** the key is in force, the terminals are drawn at 16 points, and the rows of the agent list are 54 points high

#### Scenario: `init.scm` cannot be read

- **WHEN** `init.scm` exists and the user has no permission to read it
- **THEN** it is a failing configuration, and the notice names the file

#### Scenario: `settings.scm` alone

- **WHEN** the folder holds `settings.scm` with `(set-options! :font-size 16)` and no `init.scm`
- **THEN** the terminals are drawn at 16 points, and every other option is that of the default configuration

#### Scenario: `settings.scm` after `init.scm`

- **WHEN** `init.scm` ends with `(define text-size 16)`, and `settings.scm` holds `(set-options! :font-size text-size)`
- **THEN** the terminals are drawn at 16 points, and what `init.scm` sets is in force too

#### Scenario: `init.scm` loads `settings.scm` itself

- **WHEN** `init.scm` holds `(load "settings.scm")`, and `settings.scm` sets the size
- **THEN** the file is evaluated once, and the configuration works

#### Scenario: `settings.scm` holds an error

- **WHEN** `init.scm` works, and `settings.scm` holds `(set-options! :font-sise 16)`
- **THEN** it is a failing configuration, and the notice names `settings.scm` and the line

### Requirement: `hanji check` tells whether a configuration works

`hanji check [folder]` reads the configuration of `~/.config/hanji/`, or of the folder that is given, with the same rules and limits as the app. It opens no window, asks nothing of a holder or of a running app, runs no command, and writes nothing to the log of the app: the text of a `log-message` goes to the standard error output. It reads the file of lines and its look as the spec `lines` says, and prints the fault of each line that would be left out as it prints an error, up to 100 of them, and then the count of the others. When the Scheme files do not work, it still prints the faults of the lines, and among them no command that does not exist and no `duplicate` with a Scheme file, because those files may hold what the line names. Without an `init.scm`, a `settings.scm` and a file of lines it says that the default configuration is used and ends with 0. In a function that neither loading nor building calls it finds what loading finds without calling it, such as an unknown name, and not a fault that only a call shows, such as a wrong count of arguments. It ends with 0 when the configuration works and no line is left out, with 1 when it does not work or a line is left out, and with 2 when it was called wrongly.

#### Scenario: A configuration that works

- **WHEN** `hanji check` runs on it while neither the app nor the holder runs
- **THEN** it prints the files that it read and ends with 0

#### Scenario: A configuration with an error

- **WHEN** `hanji check` runs on it
- **THEN** it prints a line that starts with `<file>:<line>:<column>: <kind>:`, then the line of the source, what was expected and what was found, and ends with 1

#### Scenario: A folder that does not exist

- **WHEN** `hanji check missing` is called
- **THEN** it says that the folder does not exist and ends with 2

#### Scenario: A folder that is given

- **WHEN** `hanji check ~/other` is called, the configuration in `~/other` works, and that in `~/.config/hanji/` does not
- **THEN** it prints the files of `~/other` that it read and ends with 0

#### Scenario: The rules and the limits of the app

- **WHEN** `hanji check` and the app each read a configuration that passes a limit of loading, one with a part that passes a limit of building, and one that calls `(open-tab)` at the top of a file
- **THEN** the check gives for each the error that the app gives, with the same kind and the same place

#### Scenario: The app and the holder run

- **WHEN** `hanji check` runs on a configuration with commands while the app and the holder run
- **THEN** no window opens, neither the app nor the holder gets a request, and no function of a command is called

#### Scenario: A fault in a function that nothing calls

- **WHEN** a function that nothing calls holds `(first-unknown)`, a name that no file defines, and in another configuration the function of a command holds `(car '())`
- **THEN** the check prints the error at `first-unknown` and ends with 1, and for the other configuration it ends with 0

#### Scenario: A file writes to the log while it is checked

- **WHEN** `hanji check` runs on a file with `(log-message "loaded")` at its top
- **THEN** `loaded` stands in the standard error output, and `configuration.log` is as before

#### Scenario: There is no configuration to check

- **WHEN** `hanji check` is called without a folder, and `~/.config/hanji/` does not exist or holds none of `init.scm`, `settings.scm` and `hanjirc`, or `hanji check ~/other` is called, and `~/other` exists and holds none of them
- **THEN** it says that the default configuration is used and ends with 0

#### Scenario: The folder holds what was chosen in the settings alone

- **WHEN** `hanji check` is called, and `~/.config/hanji/` holds a `settings.scm` that works and no `init.scm`
- **THEN** it prints `settings.scm` as the file that it read and ends with 0

#### Scenario: `hanji check` reads the same files

- **WHEN** `hanji check` runs on a folder whose `init.scm` and `settings.scm` both set `:font-size`
- **THEN** it ends with 1 and prints an error of the kind `duplicate` that gives the place in each

#### Scenario: A line that would be left out

- **WHEN** `hanji check` runs on a folder whose `init.scm` works and whose file of lines has a fault on line 2 and on line 5
- **THEN** it prints a line that starts with `hanjirc:2:` and one that starts with `hanjirc:5:`, each with the column and the kind, then the line of the source, what was expected and what was found, and ends with 1

#### Scenario: A fault in a look

- **WHEN** `hanji check` runs on a folder whose file of lines names the look `paper`, and line 3 of `looks/paper` has a fault
- **THEN** it prints a line that starts with `looks/paper:3:` and ends with 1

#### Scenario: The folder holds a file of lines alone

- **WHEN** `hanji check` is called, and `~/.config/hanji/` holds a `hanjirc` without a fault and no Scheme file
- **THEN** it prints `hanjirc` as the file that it read and ends with 0

#### Scenario: More faults of lines than the check prints

- **WHEN** `hanji check` runs on a folder whose file of lines has a fault on each of 150 lines
- **THEN** it prints the faults of the first 100 and the count 50 of the others, and ends with 1

#### Scenario: The Scheme files and a line both fail

- **WHEN** `hanji check` runs on a folder whose `init.scm` has a `)` missing, and whose file of lines holds `set font-sise 15` on line 2 and `bind cmd+r review` on line 3
- **THEN** it prints the error of `init.scm` and the fault of line 2, prints no fault for line 3, and ends with 1

#### Scenario: A faulty line is checked while the log is read

- **WHEN** `hanji check` runs on a folder whose file of lines has a fault
- **THEN** the fault stands in the standard output, and `configuration.log` is as before

#### Scenario: The check is called with a wrong word

- **WHEN** `hanji check --fast` or `hanji check ~/a ~/b` is called
- **THEN** it names `--fast` or `~/b` as what it does not know, checks nothing and ends with 2

### Requirement: The check gives its result to a program

`hanji check --json` prints one JSON object with `version`, `works`, `files` and `errors`, and each error holds `kind`, `file`, `line`, `column`, `endLine`, `endColumn`, `message`, `expected`, `found` and `calls`. The end codes are the same. The fault of a line that would be left out is one of the `errors`, and `works` is `false` when there is one. Without an `init.scm`, a `settings.scm` and a file of lines `works` is `true` and `files` is empty, and the sentence that the default configuration is used goes to the standard error output.

#### Scenario: An editor marks an error

- **WHEN** `hanji check --json` runs on a file with one unknown name
- **THEN** `works` is `false`, `errors` holds one object whose start and end surround that name, and the command ends with 1

#### Scenario: A program checks a configuration that works

- **WHEN** `hanji check --json` runs on a configuration that works
- **THEN** `works` is `true`, `files` names the files that were read, `errors` is empty, and the command ends with 0

#### Scenario: What the object holds of an error

- **WHEN** `hanji check --json` runs on a configuration whose part adds a string to a number inside a function `row-of`
- **THEN** the object holds a `version`, and its one error holds the `kind` `type`, the `file`, a `message`, that a number was `expected`, which string was `found`, and among its `calls` `row-of` with its place

#### Scenario: A program checks without a configuration

- **WHEN** `hanji check --json` is called without a folder, and `~/.config/hanji/` holds none of `init.scm`, `settings.scm` and `hanjirc`
- **THEN** the standard output holds the JSON object alone, with `works` as `true` and `files` and `errors` empty, the standard error output says that the default configuration is used, and the command ends with 0

#### Scenario: A program checks a file of lines with a fault

- **WHEN** `hanji check --json` runs on a folder whose file of lines holds `set font-sise 15` on line 2 and nothing else that fails
- **THEN** `works` is `false`, `errors` holds one object with the `kind` `unknown-name`, the `file` `hanjirc`, the `line` 2 and a start and an end that surround `font-sise`, and the command ends with 1

#### Scenario: A program calls the check wrongly

- **WHEN** `hanji check --json missing` is called, and the folder does not exist
- **THEN** the standard output is empty, the standard error output says that the folder does not exist, and the command ends with 2

