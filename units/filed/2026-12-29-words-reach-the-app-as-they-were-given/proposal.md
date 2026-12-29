# The words given to hanji reach hanji-app as they were given

## Why

On macOS `hanji draw '창/탭 여럿'` answers that no example has the name `창/탭 여럿`, and `hanji-app draw '창/탭 여럿'` draws it. `hanji`, the window program, hands a command that it does not know to `hanji-app`. On the way the letters of each Hangul syllable are taken apart: the name of six code points arrives with thirteen. On a screen the two look the same, so the answer cannot be understood.

Foundation does this to each word that a program hands to another through `Process`. It concerns every command that `hanji` hands on, such as `draw`, `check` and `write-default`, and the words with which `hanji` starts `hanji-app` for the window, such as the folder after `--folder`. A folder that `hanji write-default` makes gets a name with the letters taken apart, by a reading.

## What Changes

- **`hanji-app` gets each word with the code points that the person gave to `hanji`**, whether its letters are composed or taken apart, for a command and for the window.
- **The specs say what `hanji` does with a command of `hanji-app`**: it passes on the input, the output and the status, and says so when `hanji-app` is not there. This is what it does today, and no requirement said it. One thing changes: when a signal ended `hanji-app`, `hanji` ends with 128 and the number of the signal, as a shell tells it, and no longer with the bare number.

## What it costs

- One start of `/bin/sh` before each start of `hanji-app`. On a Mac with macOS 27.2.1 a start through it took 9.9 milliseconds, and one without it 1.4.
- The words of one start may take together about a quarter of the room that they had: macOS gives the words and the variables of a start 1 MiB, and each byte of a word is written with four. A start with more words than that starts no `hanji-app`, and says so.

## What stays out

- **Text for a terminal.** None goes through a word of `hanji`. `hanji-holder send-text` reads its text from its standard input, and what a person types or pastes goes to `hanji-app` as a message.
- The window program of Windows. It hands the words on with the standard library of Rust, which does not change them, by a reading.
- A word that is not UTF-8. `hanji` reads its words as text, and the bytes that are none are lost before the words are handed on, as today.
- The commands that a person gives to `hanji-app` itself, as the README says. They never went through the window program.

## Capabilities

### Modified Capabilities

- `window`

## Impact

- `swift/hanji/Sources/AppProgram.swift`: how `hanji-app` is started.
- `swift/hanji/Sources/main.swift`: the line for a `hanji-app` that is not there.
- `swift/hanji/Tests/ProgramTests.swift` and `swift/hanji/Tests/PlayedApp.swift`: the words of the window.
- `bundle/`: one file of tests that builds the window program and gives it commands.
- No code of `hanji-app`, of `hanji-holder`, of `hanji-enclave` and of the window program of Windows changes.
