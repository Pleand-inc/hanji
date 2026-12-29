# Design: a program of WSL in a tab on Windows

## Context

`command_of` of `crates/hanji-system/src/windows/command.rs` turns the start of a tab into the command of the pseudo console. It looks for the program in the folders of the `PATH` with the endings of the `PATHEXT`, and gives the failure `NotFound` for one that is not there. The holder turns that failure into the reason `command-missing` with the name of the program, and the tab under opening is dropped.

The whole start runs on the thread of the holder that serves every viewer and every tab. Starting a program there does not wait for the program to answer.

A trial on a Windows computer of GitHub (`windows-latest`, WSL 3.0.5.0, a distribution of Alpine 3.25.1 imported as WSL 1; run 52239059908 of the pull request of this unit) started `wsl.exe` with the arguments that a program gives, quoted as `CommandLineToArgvW` reads them. It showed:

| What was started | What came back |
| --- | --- |
| `wsl.exe --exec /bin/sh -c 'printf "[%s]" "$0" "$@"'` with the words `one`, `two words`, `a "quote"`, `$HOME`, `back\slash`, `it's` and an empty one | `[one][two words][a "quote"][$HOME][back\slash][it's][]` |
| A program of `--exec` that prints its variables | `SHELL` is the shell of the user, `TERM` is `xterm-256color`, and a variable of Windows that `WSLENV` names is there |
| `--exec` with a program that `.profile` alone puts on the `PATH` | The status 127 |
| The same program through `exec "${SHELL:-/bin/sh}" -l -i -c 'exec "$0" "$@"' "$0" "$@"` | The program ran, with the same seven words |
| A program that is nowhere, the same way | The status 127, and the words of the shell |
| A program that ends with 7, the same way | The status 7 |
| `wsl.exe` in a folder of a drive, and in a folder of the share `\\wsl.localhost` | The program is in `/mnt/<drive>/…`, and in the folder of the distribution |
| The registry of the user before and after the import | No key `Lxss` before. After it, `DefaultDistribution` under `HKCU\Software\Microsoft\Windows\CurrentVersion\Lxss` names a key that holds `DistributionName` |

The first start took 5.8 seconds, and each later one under 0.2 seconds.

## Decisions

### The holder looks in WSL after Windows, and only for a name

A program of Windows wins, so that a tab on a PC without WSL, and a tab of a program that Windows has, start as before. A command that names its program with a folder says where the program is, and is not looked for elsewhere.

Rejected: a default command of Windows that starts with `wsl.exe`. It fails on a PC without a distribution, and a person who installed the agent on Windows would get the shell of WSL. Rejected: asking the person to write the command. A first start without a configuration then shows no tab.

### Whether the user has a distribution is read from the registry

`wsl.exe` is in `System32` of a PC without a distribution too. Started there it prints how to install one, and a tab with that text would answer a person who asked for `claude`. The holder reads `DefaultDistribution` and the `DistributionName` of the key that it names, and looks for `wsl.exe` only when both are there. The read is of two values and waits for no program, so it stays on the thread of the holder.

`winsafe` reads a string of the registry with a safe call under its feature `advapi`, which `hanji-window` already uses. `hanji-system` takes that feature.

Rejected: asking `wsl.exe --list`. On 2026-12-28 a `wsl.exe` on a PC under load ended after 30 to 61 seconds, and a wait on the thread of the holder holds every tab.

### The program is started by /bin/sh, which becomes the login shell of the user

The command is `wsl.exe --exec /bin/sh -c <script> <program> <arguments>`, with the script `exec "${SHELL:-/bin/sh}" -l -i -c 'exec "$0" "$@"' "$0" "$@"`.

- `--exec` hands the words to `/bin/sh` as arguments. No shell reads them as a line, so a space, a quote and a `$` arrive as they were given.
- `/bin/sh` is there in every distribution, and the holder does not know the shell of the user. WSL sets `SHELL` for a program of `--exec`.
- `-l` reads the startup files of a login, and `-i` those of an interactive shell, where an installer of an agent adds its folder to the `PATH`.
- Each step is an `exec`, so the status of the program is the status of `wsl.exe`.

Rejected: `wsl.exe --exec <program>`, which reads no startup file. Rejected: `wsl.exe -- <line>`, which hands one line to a shell that the holder would have to quote for without knowing it.

Accepted: a login shell that does not read `exec "$0" "$@"` as a shell of POSIX does, such as fish, says so in the tab, and the tab ends.

### No folder is named for wsl.exe

The pseudo console starts the program in the folder of the tab, and `wsl.exe` enters the folder of its own process, also one of the share `\\wsl.localhost`. A `--cd` would say the same thing twice.

### WSLENV is set for every tab of Windows

`with_what_hanji_gives` of the holder adds the three names on Windows, to the value that is there. A tab whose command is `wsl.exe` itself gets them too, which a change of the command of WSL alone would leave out. `TERM` is left out: WSL sets the same value.

### The tests of a real distribution are ignored tests that the workflow runs

The holder cannot be told that there is a distribution without changing the registry of the user, and a test that changes it would change the PC of a person who runs the tests. So:

- What decides, from the start of a tab and the distribution that was read, is a function of values. Its tests give it each of the four things as missing in turn, and two folders with a `wsl.exe`.
- The tests that start a program in a distribution are marked as ignored. The workflow `windows` runs them in a step of its own, after it imported two distributions that it made for the run and made the second the default one: Alpine 3.25.1, by its hash, as WSL 1, because a computer of GitHub runs no WSL 2. The step writes into the default one its name, a `.profile` that adds a folder and names a file for an interactive shell, that file, which adds another folder, and the two programs of the scenarios on the startup files. The shell of Alpine reads the file that `ENV` names only when it is interactive.
- The test of the scenario "No such program" gives the holder a `PATH` without `wsl.exe`, so that it does not depend on the PC.

The other steps of the workflow run before the import, so the tests that need no distribution run on a computer without one.

### What stays out, and why here

The reports of an agent in WSL need a way from inside the distribution to the named pipe of the holder, which the holder of Windows does not take from Windows either. A named distribution and a folder inside it by default are settings, and the unit of the settings on Windows owns them.

## The questions of the design levels

This unit touches the levels code and architecture. It changes no picture.

| Level | Question | Answer | Where it is checked |
| --- | --- | --- | --- |
| Code | Is the responsibility clear? | The system crate decides which program of Windows is started for a command. The holder decides what a program of a tab gets as its environment | `windows`: "A program that the distribution alone holds", "A holder without the variable" |
| Code | Are external values kept apart? | The two values of the registry are read once, into the name of a distribution or none. What decides takes that value | `windows`: "No distribution" |
| Code | Does success also hold on the combined path? | The ignored tests start the real holder, the real `wsl.exe` and a real distribution | `windows`: "The arguments of the command", "A program that a startup file names" |
| Architecture | Who owns the data and the rules? | WSL owns which distribution is the default and what its user is. hanji names neither | `windows`: "A program that the distribution alone holds" |
| Architecture | What is compatible? | A command whose program Windows has starts that program. A PC without a distribution gets the reason it got | `windows`: "A program that both sides hold", "No distribution" |
| Architecture | How far does a failure reach? | A `wsl.exe` that fails or waits ends its own tab alone, with its status | `windows`: "A program that neither side holds" |
| Architecture | Does a later step put right in silence what the product itself sent unfinished? | No. The holder does not ask the distribution for the program first, and a program that is missing there is told by the shell | `windows`: "A program that neither side holds" |

## Risks

- A default distribution that a program made for itself, such as that of Docker Desktop, holds no agent. A PC with that one alone gets a tab that says so and ends, in place of the notice.
- A startup file of an interactive shell that prints, or that starts another program, does so in the tab before the program.
- `folder.is_dir()` of the start runs on the thread of the holder, as before this unit. For a folder of the share `\\wsl.localhost` it waits for WSL.

## Not verified

| What is not known | What shows it |
| --- | --- |
| That bash and zsh find, with `-l -i`, a program that their startup files put on the `PATH`. The trial ran the shell of Alpine alone | A look on a Windows PC whose agent is in WSL alone |
| How `wsl.exe` behaves inside the pseudo console of the holder with WSL 2 | That look |
| What a tab shows while `wsl.exe` waits for a service that does not answer | That look, on a PC under load |

## Domains read

`domains/wsl` of Home: starting a program, environment and clipboard, files and paths, and the programs that join the two sides.

## Scenario review

One run searched the 4 requirements and 18 scenarios of the delta `windows`. It returned 25 clauses, 9 of them not shown (1 by no scenario, 8 in part), and 5 behaviors. The delta holds 4 requirements and 25 scenarios now.

Ended: 2026-12-28T06:34:00Z

Cut:

- Split: the scenario "Names of the person" of "A program of WSL gets the variables that hanji gives" held two alternatives, names that the holder has and a name of the three that is there already. The second is now the scenario "A name that is there".
- Taken out: the scenario "Inside the distribution" of the same requirement. It showed what WSL does with `WSLENV`, which the requirement did not state, and it joined that requirement with the one on a program that Windows lacks.
- Kept under their names: the scenarios "A program that the PATH alone gives", "A file of the command interpreter" and "No such program" of "A command is found on Windows as the user finds it", and "A run of the workflow", "What starts the workflow" and "A run that fails" of "Each pull request is built, checked and tested on Windows", which the delta modifies.
- Written: "No distribution" under the first of those two, and "The distribution of a run" under the second, for the sentences that the delta adds to them.

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| "the `wsl.exe` of its `PATH`": a `wsl.exe` of a fixed folder passed | | "The wsl.exe of the PATH", and the sentence now says the first one |
| "runs inside that distribution", the default one: no scenario named two distributions | | "Two distributions" |
| "as the login shell of the user … finds it after its startup files": `.profile` alone was named, and a login shell that is not interactive passed | The spec `holder`, "A command finds the programs that the user finds": "the interactive login shell" | "A program that a file of an interactive shell names". The sentence now says the interactive login shell |
| "each once": a `WSLENV` that holds `TERM_PROGRAM_VERSION` was not named, and a search for the bare text passed | | "A name that is there", with `COLORTERM/u:TERM_PROGRAM_VERSION` |
| "with the endings of its `PATHEXT`": a fixed list passed | | "The endings that the holder has" |
| "with the ending `.cmd` or `.bat`": `.bat` was not named | | "A file with the ending bat" |
| "starts `hanji.exe` once with `cmd.exe` in its tab": `cmd.exe` was not named | | "The program of the picture" |
| "The run fails when one of these fails": a picture that is not kept, a typed command without output and an import that fails were not named | | "A run that fails" names them |
| The tests of the workflow start `wsl.exe` themselves, and no holder runs in them | The proposal: "starts programs in the default one through the holder" | "The distributions of a run", and the sentence now says the tests of the holder |
| No test of the workflow reads the three variables inside a distribution | The proposal: "`COLORTERM`, `TERM_PROGRAM` and `TERM_PROGRAM_VERSION` reach the inside" | "Inside the distribution", under a requirement that now states what a program inside has, and "The distributions of a run" |

Asked:

- none

Dropped:

- "when four things hold", without a default distribution and without `wsl.exe`: the scenarios "No distribution" and "No such program" of "A command is found on Windows as the user finds it" show them, where the outcome is stated.
- A command such as `/usr/local/bin/claude`, which the distribution holds, starts nothing: the sentence "the command names the program without a folder" allows it, and the scenario "A program that is named with a folder" shows it. The proposal did not name that limit and names it now, under what it costs.
- A `WSLENV` of the holder with `COLORTERM/w` keeps the variable from the inside: the sentence "A name that the `WSLENV` of the holder holds stays as it is written there, with its flags" allows it, which the review added with the same words in the proposal. "A name that is there" shows it for `COLORTERM/u`.

Not searched: the scenarios and the sentences that this review added.
