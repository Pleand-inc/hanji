# Design: paths for a reader in WSL are written as WSL reads them

## Context

Claude Code runs the hook of the default commands at the start of a session and at each prompt. The hook starts `hanji-holder report`, which reads the `cwd` of the agent and sends it to the holder with a prompt. The holder makes the place text from it: nothing when the folder is the home folder of the user, and else its last part (`place_named_by` in `crates/hanji-holder/src/tabs/texts.rs`). `report` and the holder both ask the system for that home folder with `Person::of_the_user_database`.

Inside a distribution of WSL the hook is run by a shell of Linux, and `report` is still the program of Windows. It gets a `cwd` of Linux, such as `/home/person`, and nothing tells it that this is a home folder.

The guide is written by `hanji-app.exe` (`guide_naming` in `crates/hanji-app/src/configuration/guide.rs`). It names the program by the path of Windows in double quotes.

## What was measured

A trial ran on a computer of GitHub with Windows Server 2025 and WSL 3.0.5, in a distribution of version 1, and on a PC with Windows 11, in a distribution of version 2. The two gave the same answers to these questions.

| Asked | Answer |
| --- | --- |
| `wslpath -u` of `C:\work\a b.txt`, `C:\work\it's.txt`, `C:\work\한글.txt`, `c:\Work`, `D:\work` | `/mnt/c/` or `/mnt/d/`, and the rest with its letters unchanged and `/` for `\` |
| `wslpath -u` of a share whose name is not that of a distribution | Status 1 and no path |
| A shell inside starts `cmd.exe` by `/mnt/c/Windows/System32/cmd.exe` | It starts |
| `HOME` of a program of Windows that a shell inside starts, with `HOME/w` in `WSLENV` | The home folder inside, unchanged, such as `/home/person` |
| The same without that entry | The `HOME` of the environment that started `wsl.exe`, such as `C:\Users\person` |
| `$HOME` in Git Bash, and `HOME` of a program of Windows that it starts | `/c/Users/person`, and `C:\Users\person` |

The distribution on the computer of GitHub had no `/etc/wsl.conf`, and the one on the PC had no `[automount]` in it.

## How Git Bash hands a folder to a program of Windows

A step with `shell: bash` on a computer of GitHub with Windows Server 2025, where that shell is Git Bash, ran `node -p 'JSON.stringify(process.argv.slice(1))' -- --home <word>` for four words, and the same with `--folder` for a fifth.

| The word in the shell | The argument that arrived |
| --- | --- |
| `"$HOME"`, which the shell shows as `/c/Users/person` | `C:/Users/person` |
| `'/c/Users/two words'` | `C:/Users/two words`, as one word |
| `''` | An empty word |
| `'/home/person'` | `C:/Program Files/Git/home/person` |
| `'C:\Users\two words'` | The same letters, unchanged |

So the home folder arrives at `report` with the letter of its drive and `/` between its parts. For Claude Code on Windows that works in `C:\Users\person`, the argument is the same path as the `cwd`, because the comparison of paths on Windows takes `/` and `\` alike, and the home folder of the user is sent. A home folder with a space arrives as one word, so the command of the hook stands as it is written.

Git Bash rewrites each argument that begins with `/` as a path of its own tree. The hook gives no other such argument: the `cwd` comes in the input and not as an argument.

A person who gave Git Bash a home folder that is not the one of Windows, such as `D:\home`, and whose agent works there, gets no place text for it. No scenario promises that.

## Decisions

### The hook names the home folder of its shell as an argument

The command of the hook ends with `--home "$HOME"`. The shell that runs the hook puts the path in, so that one line serves Git Bash and a distribution, as it does for the path of the holder.

Reason: the shell of the hook knows the home folder on the side where the agent runs, and the holder does not.

Rejected: an entry `HOME/w` in the `WSLENV` of an agent terminal. A program of Windows that is started from inside WSL, such as git, would then get the home folder of Linux as its `HOME`. The trial shows that it gets that path unchanged.

### `report` names the home folder of the user in place of the one that it was given

`report` compares the `cwd` with the folder after `--home`, as two paths and before a long folder is shortened. When they are the same, it sends the home folder of the user, as the system gave it.

Reason: the holder keeps its one rule for a home folder, and no message of the protocol changes.

Two paths are the same when their parts are the same, so a `/` at the end makes no difference. A home folder that the agent names by another path than `$HOME`, as through a link, gives its last part, as before.

### On Windows `report` knows its own home folder as a distribution names it

A `cwd` that is the home folder of the user of Windows, written as `/mnt/`, the letter of the drive in lower case and the rest with `/`, is reported as the home folder of the user. The rule is the one that the guide uses for the path of the program, in one function.

Reason: a new tab opens in the home folder of Windows unless the configuration sets another folder, so an agent in WSL starts in `/mnt/c/Users/person`, and its row would show the name of the account. The holder knows this folder without being told.

What it accepts: in a distribution that mounts the drives elsewhere than under `/mnt/`, that folder has another name and gives its last part.

### The home folder that is named is compared as a path

`report` compares the word after `--home` with the `cwd` part by part, so `/home/person/` and `/home/person` are one folder, and on Windows `C:/Users/person` and `C:\Users\person` are. It follows no link.

Reason: the shell and the agent write the same folder in more than one way, and a comparison of the letters would show the name of the account for a `/` at the end. Following a link would read the disk of the computer of the holder for a path of a distribution, where that path names nothing.

### `report` alone takes `--home`

`--home` is taken out of the words of `report`, as `--session` is out of those of `send-text`, before the words that every command takes are read. `tell`, `send-text` and the start of the holder refuse it as a word that they do not know.

Reason: the other commands read no folder of an agent, and an option that does nothing would hide a mistake.

### The code of `report` is the same on macOS, and the hook there stays

`report` is built from the same files on each system, and takes `--home` on macOS too. The hook of macOS is written in another file (`crates/hanji-app/src/holder/installation.rs`), which does not change and names no `--home`. Without the option `report` does what it did.

Reason: an option that one system refuses would need a second way through the code, and nothing on macOS gives it.

### The guide holds the path in WSL, made from the path of Windows

On Windows the guide ends with one more line. Its words:

> - WSL 안에서는 위의 명령에 있는 프로그램 경로 대신 `'/mnt/c/Users/person/hanji/hanji-app.exe'`를 써 주세요.

The path is `/mnt/`, the letter of the drive in lower case and the rest with `/` for each `\`, which is what `wslpath` answered in the trial. It stands in single quotes, with `'\''` for a quote in the path, because the shell of a distribution reads it and a path may hold a space or a `$`.

Reason: the app knows its own path and does not know whether the agent that will read the guide runs in WSL, so the guide says both.

Rejected: a variable that the agent reads. The holder sets the variables of a tab, and it does not know the path of the app.

The line and the function that makes the path are built for Windows alone. The text that both systems share does not change, so the guide of macOS keeps each byte.

### A program that is on no drive gets no line

The rule needs the letter of a drive. For a path of a share, `wslpath` gave a path in the trial only when the share was that of the distribution that was asked, and the app does not know in which distribution the agent will run. The guide then names the path of Windows alone, as before.

Reason: a path that starts nothing misleads the agent, and a missing line does not.

### The guide without the line is one of the earlier versions

An `AGENTS.md` that hanji wrote and nobody changed is written anew (requirement "A guide for the agent lies in the folder" of the spec `settings`). On Windows hanji therefore knows three texts as its own: the one with the line, the one without it, and the one from before `hanjirc`.

The text with the line counts as its own only when both paths in it belong to one program: the path of Windows is read from the text, the guide for that path is made, and the two are compared whole. A guide in which a person changed one of the paths stays as it is.

Reason: a comparison that looks for each path by itself would take a guide with a changed path for one of hanji and write over it.

## The questions of the design levels

| Level | Question | Answer | Where it is checked |
| --- | --- | --- | --- |
| Code | What is validated, and what happens on a value that fails? | `--home` without a word after it is refused, as `--folder` is. An empty word is the folder of no agent and changes nothing | `holder`: "No word follows the option", "The shell has no home folder" |
| Code | Does success also hold on the combined path? | The command of the hook, a shell of a distribution, `report` and the holder run together | `windows`: "The agent works in the home folder of the distribution" |
| Architecture | Who owns each rule? | The holder owns what a home folder shows. The shell of the hook owns which folder is its home. WSL owns where a drive is mounted, and the guide writes the usual place down | `holder`: "The agent works in the home folder of the computer" |
| Architecture | What is compatible? | A command without `--home` works as before. An older holder refuses the new command, as the section Limits says | `holder`: the scenarios of "`hanji-holder report` reports a prompt with its session" |
| Content | Which words does the line have? | 해요체, and the words that the guide has already | A reading of the line |

## Which test shows what

- The scenarios of the spec `holder` run the commands with a holder of the test, as the tests of `report` do now.
- The two scenarios on the home folder of a distribution run in the step of the workflow `windows` that starts programs in the imported distributions, which are of version 1.
- The scenarios on the guide give the function a path and read the text, and the scenario on the guide from before the line opens a folder that holds one. The rule of the path rests on what `wslpath` answered in the trial. No test starts `hanji-app.exe` from inside a distribution by the path of the guide.
- A test on macOS compares the guide with its text as it was. The test of the command of the hook that is there (`crates/hanji-app/tests/joining/installing.rs`) shows that the hook of macOS stays.

## Limits

- A distribution with another `[automount] root` than `/mnt/` was not measured. The guide names `/mnt/` there too, and the path names no file. This is accepted: the other lines of the guide still hold the path of Windows.
- An older holder refuses `--home` as an unknown word, by a reading of `crates/hanji-holder/src/main.rs`. The app of Windows attaches to an older holder when they share a version of the protocol, by a reading of `crates/hanji-app/src/holder/link.rs`. The tabs that are opened with the new hook then report nothing.
- Whether Claude Code in a distribution gives its hook the home folder as a `cwd` that is written as `$HOME` was not measured. The tests play the agent with a shell.

## Scenario review

One run searched 6 requirements with 19 scenarios, by reading alone. It returned 31 clauses, 4 of them not shown (2 in part), and 3 behaviors.

Ended: 2026-12-29T10:21:06Z

Cut:

- Requirement "The home folder of Windows gives no place text from inside a distribution" (`windows`): written, with the scenario "The agent works in the home folder of Windows from inside the distribution", because a new tab opens in the home folder of Windows, so an agent in WSL starts in `/mnt/c/Users/person` and the row would show the name of the account. It is a requirement of its own and no clause of "The home folder of a distribution gives no place text", because it is another behavior: the holder knows this folder without being told, and the other one is named by the hook.
- Requirement "`hanji-holder report` takes the home folder of its caller as that of the user" (`holder`): the sentence "Every other `cwd` is reported as it is" was reworded to name the one folder that the spec `windows` adds, because the two requirements would else say two things of `/mnt/c/Users/person`.
- Nothing else was cut.

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| "With `--home` as its last word the command reports nothing", as to the session | The clause itself | "No word follows the option" of `holder`, which now gives the tab a session and finds it as before |
| The home folder and the `cwd` name one folder in two writings, and the report sends the `cwd` as it is | "reports an agent that works in that folder as one that works in the home folder of the user" of the proposal, and the new sentence on the comparison part by part | "The home folder is named with a separator at its end" of `holder` |
| A report without `--home` from the home folder of Windows as a distribution names it gives an empty place text, while the proposal said that such a report shows the name of the account as before | The requirement, which now says "with `--home` and without it"; the sentence of the proposal was reworded to say the same | "A report without the home folder of its shell" of `windows` |
| "one line in Korean", as to the language | The clause itself | "A program on a drive" of `windows`, which now gives the line with its words |
| "holds, besides what the spec `settings` says of it", as to what the scenarios did not name | The clause itself | "A program on a drive" of `windows`, which now names what the scenario "The guide is written" of `settings` names |

Asked:

- none

Dropped:

- "or the home folder of the user where the option `--home` puts it in the place of that folder" of "`hanji-holder report` reports a prompt with its session": the scenario "The agent works in the home folder that is named" of the requirement on `--home` shows it.
- A distribution that mounts the drives under `/` gives `person` for `/c/Users/person`: the requirement now has the sentence that allows it, as the decision "On Windows `report` knows its own home folder as a distribution names it" accepts.
- A `cwd` that reaches the home folder through a link: the requirement now has the sentence that allows it, as the decision "The home folder that is named is compared as a path" says.

Not searched: the two sentences and the scenario "The home folder is named with a separator at its end" that were added to `holder`, the two sentences and the scenario "A report without the home folder of its shell" that were added to `windows`, and the reworded scenarios "No word follows the option" and "A program on a drive".
