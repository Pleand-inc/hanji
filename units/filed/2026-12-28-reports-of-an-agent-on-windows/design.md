# Design: the reports of an agent on Windows

## Context

The spec `holder` says what `hanji-holder report`, `tell` and `send-text` do, which variables an agent terminal gets, and what the holder does with a report, a telling and a sent text. The holder of Windows already takes the messages of the three over a connection with the purpose of a report (`src/serving/requests.rs` is built on both systems). What Windows lacks is the side that sends them: the three words of the program, the secret of an agent terminal, and the settings that make Claude Code call `report`.

The command side is written for a socket of Unix (`src/serving/reporting.rs`, `src/serving/sending_a_text.rs`). On Windows a program reaches the holder as the app does: it reads the name of the pipe from the file `holder.pipe` of the folder and connects (`hanji_system::Endpoint::connect`).

A tab on Windows runs `claude` in one of two places. Where a folder of the `PATH` holds it, Claude Code runs on Windows. Where none does and the user has a default distribution of WSL, the holder starts it inside the distribution (requirement "A program that Windows lacks runs in the default distribution of WSL").

Four trials ran on a PC with Windows 11 and WSL 3.0.5.0, in its default distribution, which is WSL 2:

| What was tried | What came out |
| --- | --- |
| A variable that `WSLENV` names with `/p`, whose value is the path of a Windows program | Inside, it is the path of Linux for that program (`/mnt/c/Windows/System32/cmd.exe`), and a shell of Linux starts the program by it. The program gets the standard input that the shell pipes to it |
| A variable that `WSLENV` names without a flag, read by the Windows program that was started from inside, with two `wsl.exe` at once that have different values | Each Windows program has the value of the `wsl.exe` that it descends from |
| A settings text of Claude Code with double quotes, backslashes, a dollar sign, single quotes and a space, given as one argument through `wsl.exe --exec` | It arrives inside as it was given |
| The line of the hook, with the path of a Windows program in the variable and a folder with a space in single quotes, read by the `bash.exe` of Git for Windows | The program starts, gets the folder as one argument as it was written, and gets the standard input |

The Windows program that was started from inside also had the `LOCALAPPDATA` of the Windows side, which `WSLENV` did not name.

The documents of Claude Code say of a hook: its command is given to a shell, `sh -c` on Linux, Git Bash on Windows, and PowerShell on Windows when Git Bash is not installed; a hook runs with the environment of Claude Code; and Claude Code goes on after a hook that ended with a status other than 0 and 2. They were read through a lookup that summarizes pages, and not word for word.

## Decisions

### One line to the holder, made by each system in its own way

`report`, `tell` and `send-text` speak to the holder over a line that ends at a moment: a read or a write after that moment fails. On Unix the line is the socket with its timeouts, as before. On Windows it is the endpoint of the pipe, and the line waits for the endpoint until the moment. What is sent, what is read, which failure is tried again and what each command prints is one code for both systems.

Rejected: a second command side for Windows. Two copies of the tries and of the failures would have to be kept alike by hand, and the spec promises the same for both.

### The secret and the path of the holder are given by the holder itself on Windows

On Unix the helper that becomes the program sets the two variables. Windows has no helper: the holder starts the program at once. So the holder draws the secret at the start of an agent terminal and puts both variables into the environment of the program. `HANJI_HOLDER` is the path of the running `hanji-holder.exe`.

### A program in WSL gets both variables through WSLENV

The `WSLENV` of an agent terminal names `HANJI_AGENT_SECRET` and `HANJI_HOLDER/p` after the three names that every tab has. With `/p` the path of the holder is, inside a distribution, the path by which a program of Linux starts it. `hanji-holder.exe` that is started from inside is a program of Windows: it has the secret, finds the folder of hanji as on Windows, and reaches the pipe. A drawer gets neither name.

Rejected: a program of Linux beside the holder that speaks to the pipe. A process of Linux reaches a named pipe of Windows only through a program of Windows, so it would start one anyway.

The two names belong to hanji: an entry of one of them in the `WSLENV` of the holder is taken out, as the values of the two variables are, and an agent terminal names both itself. An entry of the person with another flag, such as `HANJI_HOLDER/w`, would leave a program in the distribution without the path of the holder.

### The hook is one line that a POSIX shell reads

The command of the hook is `"$HANJI_HOLDER" report --folder '<the folder of hanji>'`, with the folder quoted for a POSIX shell. The shell of the hook puts the path in: the path of Windows in Git Bash, the path of Linux inside a distribution. One line serves both places where a tab runs `claude`, and the app does not need to know in which of the two the holder will start it. The folder is always named, so that the command reaches the holder of the app that wrote the settings.

Against it: Claude Code on Windows without Git for Windows gives the line to PowerShell, which does not read it. Such a tab reports nothing.

Rejected: the form of a hook that starts an executable with its arguments and without a shell. It needs the path of the program in the settings, and that path is another one inside a distribution, where the app cannot write it.

Rejected: the name `hanji-holder.exe` alone, found on the `PATH`. It reads the same in every shell, PowerShell among them, and needs the folder of the programs on the `PATH` of each agent terminal and, inside a distribution, the `PATH` of Windows to be added to that of Linux, which a distribution can turn off and a startup file of a shell can undo.

The folder in the hook is an absolute path. The hook runs in the folder of the agent, where a folder that was named from the folder of the app is another one. The app makes the folder of its installation whole once, on Windows alone, before it builds the commands and before it starts the holder. On macOS this change leaves the folder as it was named, in the hook too: a whole path there could pass the length that the path of a socket may have.

### A command speaks to the pipe of its holder alone

A command connects as the app does, through the endpoint of the system crate, which compares the process that serves the pipe with the one that `holder.pipe` names before a byte is sent. A process that listens under the name of an ended holder gets neither the secret nor a prompt.

### The words of a prompt are told as on macOS

Nothing of what the holder does with a report, a telling or a sent text changes. The requirements of the spec `holder` on the three commands hold on Windows as they are written, and the spec `windows` names them.

## Risks

- What a person sees of a hook that PowerShell does not read is not documented, and no PC with Claude Code on Windows without Git for Windows was at hand.
- The tests run Claude Code nowhere. An agent of a test is a program that calls the holder as the hook does. That Claude Code gives a hook the environment that it was started with is read from its documents.
- A computer of GitHub runs no WSL 2. The tests of a program in a distribution run in WSL 1 there.
- The tests show the command of the hooks for a folder that was made whole, and the lines that `hanji-app.exe lines` prints for the folder of the user. No test starts the app with a folder that is named from its own folder and reads the command that a tab then gets.
- A connection to a pipe whose instances are all taken waits up to 5 seconds for room, whatever is left of the time of the command. A command whose input ended late can so end a little after its 10 seconds.

## Scenario review

One run searched the 5 requirements of the delta with their 22 scenarios. It returned 26 clauses, 12 of them not shown or shown in part, and 5 behaviors.

Ended: 2026-12-28T11:16:02Z

Cut:

- Split: what was first one requirement on the three commands stated two behaviors. What a command reads, sends and writes stayed in "hanji-holder.exe has the commands of an agent", and how it finds the holder went into "A command of an agent reaches the holder of its folder over the pipe", with the scenarios of a named folder, of the folder of the user and of no holder.
- Kept under their names: the scenario "The default commands" of the renamed requirement on the start command, and the scenarios "A holder without the variable", "Names of the person", "A name that is there" and "Inside the distribution" of "A program of WSL gets the variables that hanji gives". Their THEN holds the two names of an agent terminal where the tab of the scenario is one.
- Written: "A folder with a quote in its name" under the start command, for the clause on the single quotes. "A name of an agent terminal that is there", "A drawer" and "The holder is called from inside the distribution" under the variables of WSL, one for each condition that the new sentences treat in a way of their own.
- Reworded: the THEN of "A pipe that does not answer" names `holder-not-reached`, which the spec `holder` gives a holder that does not answer the first message, and not `answer-missing`.

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| "has `HANJI_AGENT_SECRET`, the secret of the spec `holder`": a value that the holder refuses passed | | "The secret names the tab of its terminal" |
| "reads what that spec says": no input that is refused was named | | "An input that a command does not take" |
| "sends what that spec says": a report without a prompt, one without a folder, `asked` and a long text were not named | | "A report of the start of a session", "A telling" with both texts, "A prompt that is longer than a message", and the report without a folder of "A folder that is named" |
| "writes what that spec says": the empty outputs and the reasons `text-not-read`, `answer-missing` and `version-not-common` were not named | | The THEN of "A report of a prompt", "A telling", "A text for a session that was reported" and "A text for a session that no tab has", and "An input that does not end", "A holder that answers the first message alone" and "A holder that closes the connection" |
| "within the times that it gives it": the 5 seconds of an input and the 8 seconds of an answer were not named | | "An input that does not end" and "A holder that answers the first message alone" |
| "each of the three commands reaches the holder over the pipe … in the folder that `--folder` names": `report` and `send-text` were not named | | "A folder that is named" |
| "in the folder of hanji of the user without `--folder`": `report` and `send-text` were not named | | "The folder of the user" |
| "the command ends as the spec `holder` says of a holder that cannot be reached": `report` was not named | | "No holder runs" |
| A process that listens under the name of an ended holder gets the secret and the texts | The scenario "A pipe of the old name" of the spec `windows` says of the app that "the other process gets no byte" | The last sentence of "A command of an agent reaches the holder of its folder over the pipe" and its scenario "A pipe of the old name" |
| "one hook of the type `command`": the type was not named | | The THEN of "The default commands" |
| A folder that was named from the folder of the app stands in the hook as it was named | "The hook is `"$HANJI_HOLDER" report --folder` with the folder of hanji" of the proposal | "as an absolute path" in the requirement on the start command, and "A folder that is named from the folder of the app" |
| The hook of `SessionStart` has a matcher that takes the first start alone | "at the start of a session and at each prompt" of the proposal, and "at its start and after each change of it" of the spec `tabs` | "without a matcher" in the requirement on the start command, and the THEN of "The default commands" |
| The value of `TERM_PROGRAM_VERSION` inside a distribution was not named | | "Inside the distribution" |
| "after what the `WSLENV` of the holder holds": a drawer was not named | | "Names of the person" |
| "stays as it is written there, with its flags": `TERM_PROGRAM` and a drawer were not named | | "Each of the three with a flag" |
| An entry `HANJI_HOLDER/w` of the person leaves an agent in a distribution without the path of the holder, which one sentence of the requirement asked for and another forbade | "The `WSLENV` of an agent terminal names both, `HANJI_HOLDER` as a path" of the proposal | The last sentence of "A program of WSL gets the variables that hanji gives", and "A name of an agent terminal that is there" |

Asked:

- none

Dropped:

- An agent that works in the home folder of its user in a distribution gets the name of the account as its place text. The proposal leaves it to a later change under "What stays out", in a line that was written after the search: the holder knows the home folder of Windows alone, and a home folder that a distribution names has more than one spelling.

Not searched: each scenario and each sentence that the table names, and the line of the proposal on the home folder.
