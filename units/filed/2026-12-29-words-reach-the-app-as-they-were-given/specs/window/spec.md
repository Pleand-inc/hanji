# window

## ADDED Requirements

### Requirement: `hanji-app` gets the words that `hanji` was given

When `hanji` starts `hanji-app`, for a command or for the window, it gives it every word of UTF-8 that it was given itself, each as one word, in their order and with the same code points. So a letter that was given composed arrives composed, one that was given taken apart arrives taken apart, and no sign in a word has a meaning on the way. A start that finds a hanji that runs starts no `hanji-app`, and hands no word on. Words that take more room together than a start can carry are not handed on in part: `hanji-app` is not started, and `hanji` ends as it does without a `hanji-app`.

#### Scenario: A command with a Korean name

- **WHEN** a person runs `hanji draw '창/탭 여럿'`, with the name in its six composed code points
- **THEN** `hanji-app` gets the words `draw` and `창/탭 여럿`, the name with the same six code points

#### Scenario: A word whose letters were given taken apart

- **WHEN** `hanji` is given the words `draw` and `한`, the second as the three code points U+1112, U+1161 and U+11AB
- **THEN** `hanji-app` gets the second word as the same three code points

#### Scenario: Words with signs that a shell reads

- **WHEN** `hanji` is given `check`, a word with a space, an empty word, `$(id)`, `'"`, `%s\101`, `*` and a word that ends with a line end
- **THEN** `hanji-app` gets these eight words, each with the same code points

#### Scenario: The window is opened with a Korean folder

- **WHEN** no hanji runs, and `hanji` is started with `--default-configuration`, `--folder` and `/Users/person/작업 $(id)`, the last with its two syllables composed, and then with them taken apart
- **THEN** the `hanji-app` of the window gets these three words each time, the last as one word with the same code points

#### Scenario: Words that a start cannot carry

- **WHEN** `hanji` is given `check` and a word of 300,000 letters
- **THEN** no `hanji-app` is started, and `hanji` writes one line to its standard error output and ends with 1

### Requirement: `hanji` passes a command on to `hanji-app`

A start of `hanji` whose first word is none of `--version`, `--draw` and `--default-configuration` is a command for `hanji-app` and opens no window. `hanji-app` reads the standard input of that command and writes to its outputs, and `hanji` ends with the status of `hanji-app`, or with 128 and the number of the signal when a signal ended `hanji-app`. When there is no `hanji-app` beside `hanji` that can be run, such a command writes one line to its standard error output and ends with 1. A `hanji` that is ended from outside during a command does not end `hanji-app`.

#### Scenario: A command is answered

- **WHEN** `hanji` runs with the word `format` and an input, and `hanji-app` writes that input to its output, a line to its error output, and ends with 3
- **THEN** the output of `hanji` is the input, its error output is that line, and it ends with 3 as soon as `hanji-app` has ended, which a program with a window does not

#### Scenario: hanji-app is ended by a signal

- **WHEN** `hanji` runs with the word `format`, and `hanji-app` ends itself with the signal 9
- **THEN** `hanji` ends with 137

#### Scenario: A hanji-app that cannot be run

- **WHEN** `hanji draw --list` runs, and the `hanji-app` beside `hanji` is a file that may not be run
- **THEN** `hanji` writes nothing to its output and one line to its error output that names `hanji-app`, and ends with 1

#### Scenario: A command without hanji-app

- **WHEN** `hanji draw --list` runs, and the folder of `hanji` holds no `hanji-app`
- **THEN** `hanji` writes nothing to its output and one line to its error output that names `hanji-app`, and ends with 1
