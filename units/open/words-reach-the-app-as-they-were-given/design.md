# Design: the words given to hanji reach hanji-app as they were given

## Context

`hanji` starts `hanji-app` in one place, `AppProgram.run` (`swift/hanji/Sources/AppProgram.swift`), with `Process` of Foundation. Two functions call it. `answer(to:)` starts a command, waits for its end and returns its status. `start` starts the app for the window, with a pipe at its input and one at its output.

## The fault

1. **The reason.** `hanji draw '창/탭 여럿'` is to draw the example that `hanji draw --list` names. It answers that there is none.
2. **The scenario that shows it.** A command with a Korean name.
3. **The cause at its full width.** `Process` writes each word in the decomposed form before it starts the program. `hanji-app` compares a name code point by code point (`crates/hanji-app/src/configuration/draw.rs`). No requirement said that a word arrives as it was given, and no test gave the window program a word that is not ASCII.
4. **The kind.** A meeting: each side does what it says, and the two together are wrong.
5. **The proposition.** A word that a person gives to hanji reaches the program that reads it with the code points that the person gave.
6. **The places.** Each place where a program of hanji on macOS starts another with words, by a reading:

| The place | What it hands on | Found |
| --- | --- | --- |
| `answer(to:)` of the window program | Every word of a command | Changed on the way |
| `start` of the window program | `--default-configuration` and what follows it | Changed on the way, by the same call |
| `swift/hanji-enclave` | Nothing: it starts no program. It takes the one word `--version` and reads a request as bytes from its standard input | Not touched |
| `bundle/command.ts` | The words of the tools of the build, with `spawnSync` of Node | Not touched. In the trial below Node handed on the same name unchanged |
| `hanji-app` and `hanji-holder` | The words of the programs that they start, with the standard library of Rust or as bytes | Not touched |
| `swift/hanji/Tests/ProgramTests.swift` | The words of the tests, with `Process` | Changed on the way, so a test that starts `hanji` this way cannot show the fault |

## What was tried

A trial on macOS 27.2.1 started a small program of Node through the class of Foundation behind `Process`, called from a script of `osascript`. The program wrote down the bytes of its words, its variables and the number of its process. No program of hanji was started.

| The start | What arrived |
| --- | --- |
| 14 words straight through `Process` | The two that held composed letters outside ASCII were changed: `창/탭 여럿` and `😀é`. The other 12 were not |
| The same 14 through `/bin/sh`, as decided below | All 14 unchanged, among them an empty word, a decomposed one, one of line ends, one of the bytes 01, 7F and 02, and ones with signs of the shell |
| The number of the process and the status through `/bin/sh` | The number that `Process` named, and the status of the program |
| A variable that is set in `Process.environment` | Changed, as a word is |
| A variable that the program inherits | Unchanged |
| A program that is not there, through `/bin/sh` | Two lines on the error output and the status 126 |

The script ran with the same result, for four of the words, in each of the shells that macOS ships for `/bin/sh`: `bash`, `dash` and `zsh`.

## Decisions

### `Process` starts `/bin/sh`, which turns itself into `hanji-app`

`AppProgram.run` gives `Process` words of ASCII alone, which it does not change. The words are `-c`, a script that never changes, the name `hanji` for the messages of the shell, and then the path of `hanji-app` and each word that is handed on, with every byte written as a backslash and three octal digits. The script is

```sh
for word do
  word=$(printf "${word}x")
  set -- "$@" "${word%x}"
  shift
done
exec "$@"
```

It writes each word back into its bytes and replaces the shell by `hanji-app`. The `x` keeps the line ends at the end of a word, which `$(…)` takes away.

Reason: the words arrive as they were given, the change stands in the window program alone, and `Process` stays, with all that the code uses of it. Every form that this needs is one that the lint of Swift passes, by a reading of its checks.

Rejected:

- `posix_spawn` with file actions for the pipes. Its words, its file actions and the number of the process that it gives back are pointers. The build and the lint compile with strict memory safety, which refuses such a call without the keyword `unsafe`, and the text check refuses that keyword before every call but two of other frameworks (`code-checks/scripts/swift-text.ts`). It would need a weaker check for all repositories that share it, by a reading.
- `execv` in place of the window program for a command. It takes pointers too, and it leaves `start` as it is, because the window has to go on beside the app.
- Another call of Foundation. `NSUserUnixTask` gives neither the number of the program nor its status, and reports the end in a closure that runs later. A variable of `Process.environment` is changed as a word is.
- A program of our own between the two, in Rust or C. It would be a fifth program of the bundle, or a second language in the window program, for one call.
- Words that `hanji` encodes and `hanji-app` decodes. Two programs would have to keep to one form, and `hanji-app` would need a second way to be called beside the one that a person uses.
- A script into which the words are written between quotes. A fault in the quoting would run a part of a word as a command. Here a word is never a part of the script, and holds nothing but backslashes and digits until it stands between the quotes of `"$@"`.

### The words are not composed again by the program that gets them

Reason: the word is to arrive as it was given, whatever its form. A name that a person wrote decomposed into a configuration, and gives in that form, would be composed on the way and no longer be found.

### `hanji` looks for `hanji-app` before it starts it

`AppProgram.run` asks whether the file beside `hanji` can be run, and ends with a failure of its own when it cannot. The window then shows the reason that the requirement "A window without a holder says why" gives, and a command ends with one line and 1.

Reason: `Process` itself told of a missing program. It now starts `/bin/sh`, which is always there, and the shell would tell of it with a status that looks like an answer of `hanji-app`.

### Two requirements are added and none is changed

The requirement "Hanji.app holds its four programs" says that `hanji` starts `hanji-app`, and nothing about words. The words are one behavior, and how a command is answered is another. The second is what `hanji` does today. It is written now because this change replaces how the command is started, and nothing would fail if its input, its status or its missing program were lost.

### A signal that ended `hanji-app` is told as a shell tells it

`hanji` ends with 128 and the number of the signal. `Process` gives the reason of the end beside the number, and the bare number of a signal would read as a status that `hanji-app` chose: 9 is also what a command may end with.

`hanji` passes no signal on. A `hanji` that is ended from outside leaves `hanji-app` to end its command, as it did before this change: the interrupt of a terminal reaches both, because they share a group, and a command reads its input to the end.

## What of `Process` is kept

| What | How it is kept |
| --- | --- |
| The pipes of `start` and the inherited input and outputs of `answer(to:)` | The shell reads nothing from its input, and `exec` hands all three on |
| The end and the status | `exec` keeps the number of the process, so `waitUntilExit`, `terminationStatus` and the notification of the end speak of `hanji-app` |
| `hanji-app` as a child of `hanji` | The same number, and so the same parent |
| The variables | Inherited, but for those below |

The variables differ in three points. `PWD` and `SHLVL` are added when they were not there, as after a start from the Finder. `OLDPWD` did not arrive in the trial. macOS takes the variables that start with `DYLD_` away from a program that a program of the system starts, which the trial showed for `/bin/sh`. By a reading, `hanji-app` reads none of these: it asks for the home folder alone. They reach no terminal, because launchd starts the holder and the holder makes the variables of its programs.

## The levels that the unit touches

- **Code.** `AppProgram` owns how the app is started, and its two callers do not change. Its input is a program and words, its result a running process or a failure. The failure of a program that is not there becomes a case of its own beside `notStarted`, and `main.swift` writes a line for it.
- **Architecture.** `hanji-app` and what it is called with do not change, so a `hanji` of this build and another `hanji-app` understand each other as before. When a start fails, nothing was changed, and the window offers to try again as before.

## Which test shows what

The workflow for macOS runs the tests of the bundle on both of its Macs, and runs no test of `swift/hanji`. A new file of tests in `bundle/` builds the window program for the processor of its Mac with the command that the bundle is built with, puts it into a folder of its own beside a small script named `hanji-app`, and starts it from Node. The script writes down the bytes of each word and answers. No window opens, because each start is a command. These tests bring no change of the spec `macos`: they are tests of the bundle, and run none of `swift/hanji/Tests`.

| The scenario | The test | Where it runs |
| --- | --- | --- |
| A command with a Korean name | The new file in `bundle/` | On GitHub |
| A word whose letters were given taken apart | The same | On GitHub |
| Words with signs that a shell reads | The same | On GitHub |
| A command is answered | The same | On GitHub |
| A command without hanji-app | The same, without the script | On GitHub |
| The window is opened with a Korean folder | `swift/hanji/Tests/ProgramTests.swift`: calls `start` with the three words, and the played app writes them down | By hand, with the other Swift tests |

- The tests compare bytes. Swift takes a composed and a decomposed text for equal, so a test in Swift that compares texts passes with the fault in place.
- The test of the window calls `start` in place of opening `hanji`, because the tests in Swift start `hanji` through `Process`, which would change the words before `hanji` gets them. That the words of a start reach `start` unchanged is read in `Command.swift` and `Desk.swift`: no code between them writes a word anew.
- `start` and `answer(to:)` hand the words on by one function, so a fault of that function also fails on GitHub.
- That the example is then drawn is shown by the tests of `hanji-app`, which give it the name directly.

## Not verified

- No code of this change was compiled or linted, and no program of hanji was started. That `posix_spawn` and `execv` are refused, and that the way chosen passes, is a reading.
- How long the new tests need to build the window program on the Macs of GitHub was not measured. The step of the bundle is stopped after 20 minutes.
- The trial ran on one Mac with macOS 27.2.1. The Macs of GitHub show the scenarios on the versions that they have. macOS 14, the oldest one that the bundle runs on, is shown by none of them.
- `hanji draw '창/탭 여럿'` with the real `hanji-app` is to be run once by hand from a built bundle, and the example is to be drawn.

## Risks

- A `hanji-app` that can be run by its permissions and still cannot be started, such as a damaged one, is found by the shell and no longer by `Process`. A command then ends with the status and the line of the shell. The window closes, because its app ended, where it showed the reason before. The bundle lacks no program in that case, so the requirement on a missing one does not speak of it.
- Words that take more than about 250 KB together cannot be handed on, by the arithmetic of 1 MiB and four bytes for one. The start then fails as one of a `hanji-app` that was not started.

## Scenario review

One run searched the 2 added requirements with 6 scenarios, by reading alone. It returned 12 clauses, 5 of them not shown (1 with no scenario, 4 in part), and 4 behaviors.

Ended: 2026-12-29T10:47:36Z

Cut:

- Nothing was cut.

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| "each as one word", "one that was given taken apart arrives taken apart" and "no sign in a word has a meaning on the way", for the window | The clauses themselves | "The window is opened with a Korean folder", whose folder now holds a space and a sign of a shell and is given in both forms |
| Words that take more room than the way through the shell leaves start no `hanji-app`, and nothing said what the person is told | The requirement, which now says that `hanji` ends as without a `hanji-app` | "Words that a start cannot carry" |
| "opens no window" | The clause itself | "A command is answered", which now ends as soon as `hanji-app` has ended |
| "no `hanji-app` beside `hanji` that can be run", for a file that is there | The clause itself | "A hanji-app that cannot be run" |
| `hanji` ends with the bare number of a signal that ended `hanji-app` | The requirement, which now says 128 and the number, by the decision "A signal that ended `hanji-app` is told as a shell tells it" | "hanji-app is ended by a signal" |

Asked:

- none

Dropped:

- A second start, while a hanji runs, hands its folder to nobody: the requirement now says that such a start starts no `hanji-app` and hands no word on, which is what `handOver` of `swift/hanji/Sources/Command.swift` does today, by a reading.
- "When there is no `hanji-app` … that can be run", for a start for the window: the sentence now speaks of a command, and the window without a `hanji-app` is in the requirement "A window without a holder says why" of the main spec.
- A `hanji` that is ended from outside leaves `hanji-app` running: the requirement now has the sentence that allows it, by the same decision.

Not searched: the sentences and the scenarios "Words that a start cannot carry", "hanji-app is ended by a signal" and "A hanji-app that cannot be run" that this review added, and the two scenarios that it reworded.
