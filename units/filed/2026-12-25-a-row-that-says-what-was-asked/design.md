# Design

## Context

The holder names a tab in `Tab::name` (`crates/hanji-holder/src/tabs/tab.rs`): the name that a person gave, or the title of the agent, or the file name of the program. The rules of a name are in `tabs/names.rs`.

An agent terminal has the variable `HANJI_AGENT_SECRET`. `hanji-holder report` reads the input of a `SessionStart` hook of Claude Code from its standard input (`session_report.rs`), takes the `session_id` and sends it with that secret as the message `session`. The default commands `claude-command` and `claude-resume-command` pass that hook to Claude Code with `--settings` (`crates/hanji-app/src/configuration/shipped.rs`), so no settings file changes.

A row of the agent list is `row-of` of `configuration/components.scm`: a mark, the name and the words of the state, side by side and 30 points high.

## Decisions

### The large text of a row says what was asked, and the small one where the work is done

The row has two lines. The first is the name of the tab, which is what the person asked unless a person named the tab. The second is the place text.

Reason: a person looks into the list to find the agent of a piece of work. What they asked is how they know that work, and the worktree tells two tabs of one repository apart.

Rejected: the title of the agent as the large text, as today. The agent words it and changes it, and it need not hold what was asked.

Cost: a row is 46 points high in place of 30. A window 800 points high shows about 15 rows where it shows about 23 today.

### hanji asks no model for a text

The two texts come from a program on the side of the agent. hanji keeps what it is told.

Reason: a summary costs tokens at each change of a conversation, for a text that somebody has written already: the person in the prompt, or a team in its record of work.

Rejected: a model that sums up the conversation. It costs tokens each time.

Cost: a first request that says little, such as `이어서 해 줘`, makes a name that says little, until a program tells a better one or a person names the tab.

### The texts are told as a session is reported

`hanji-holder tell` is a subcommand beside `report`. It reads JSON from its standard input and takes the secret of the agent terminal from `HANJI_AGENT_SECRET`. The holder takes only the secret of the last start of the agent terminal.

Reason: the way is there, and it answers which tab is meant and whether the program may speak for it. A process that an earlier start left behind cannot change the texts of the agent that runs now.

`asked` and `place` are each optional. An absent one leaves its text as it is, and an empty one takes it away. Reason: the two become known at different times, and a hook that knows one of them does not have to know the other.

### An agent terminal knows the program to call

The variable `HANJI_HOLDER` holds the path of the program `hanji-holder`, in the agent terminal alone.

Reason: a hook outside hanji can tell without knowing where hanji is installed. The drawer has no secret, so a path there would lead to a call that is always refused.

### The default commands report each prompt

The settings that the default commands pass hold a second hook, for the event `UserPromptSubmit`, that calls the same `report`. From its input the holder keeps the first request of the session and the last part of the folder.

Reason: a person without a record of work gets both texts without setting anything up. The first request says what the session is for, and a further one is a step of it, such as `테스트도 돌려 줘`.

A prompt whose first word begins with `/` and holds no other `/` is a command and no request. Reason: it is a command to Claude Code, such as `/model`, and the path of a file, which a person drops into a prompt, has a second `/`.

Cost: a command that carries the request, such as `/fix 로그인`, is not taken, and the next prompt gives the name. Rejected: a command with words after it as a request. `/model opus` at the start of a session would name the tab for the whole session.

The texts that a prompt gave stay when the agent ends and when it is started again, as the told ones do, until the first request of another session.

The hooks that the settings files of the user give Claude Code run beside the one of hanji. Reason: the hook of a team that tells from its record of work is such a hook, and so is every hook that the user had before hanji.

### What was told goes before what a prompt gave, each text by itself

Reason: a program that tells a text knows more than the prompt does, and one that knows only the place leaves the asked text to the prompt.

Cost: a told text stays until a program tells another or takes it away, also when the person begins another session in the tab. The hook that tells it has to keep it true.

### The state is shown by a mark alone

The row shows no words of a state, and each state that it tells of has a mark of its own shape. The accessible names stay as they are.

Reason: the words took 64 points of each row, which the two texts now have. The shape tells the state without the colour, as `R-8` of the catalogue asks.

What a person loses: the kind of waiting. `허락 필요`, `답변 필요`, `로그인 필요` and `확인 필요` have one mark, and which one it is is no longer read at a glance. The other words are gone too, so a person learns six signs. It is accepted because the mark says the thing that the list is read for, that the agent needs the person. The kind is read in the tab, where the person goes to answer, and VoiceOver reads it from the row and speaks it when the wait begins.

Rejected: words beside the mark, as today. They take the width from what was asked.

## Details that this design settles

The decisions above leave these open. Each follows from a requirement that stands, or is the smaller of two ways.

### The name stands at one height in every row

The line of the place text is there in each row and empty without a place text, so the name of such a row stands in the first line and not in the middle of the row.

Reason: the requirement `A new value moves nothing around it` of the spec `window` says that a change of a text alone moves no other node. A tab gets its place text while the person looks at the list, and a name in the middle would jump up.

Rejected: a name in the middle of a row without a place text. It needs an exception in that requirement.

Cost: a row without a place text has an empty line under its name, while its mark stands in the middle of the row, as the row has it for all its children.

### The four kinds of waiting have one example

`목록의 줄/기다림` takes the place of the examples `허락 필요`, `답변 필요`, `로그인 필요` and `확인 필요`.

Reason: the requirement `A state is told by more than colour` of the spec `components` fails two examples of an entry that differ in nothing that is seen. The four differ in their labels alone. A scenario of the row checks the label of each kind.

Rejected: letting the check count a difference of the labels. It would then pass two states that nobody can tell apart by looking.

### A long told text is cut and not refused

Reason: the spec `tabs` refuses a long name from a person, who can write a shorter one, and cuts a long title. A program that tells is like the one that sets a title: nobody is there to read a refusal.

### The first line is the first one that shows something

A prompt that begins with an empty line would else have no first line, and the next prompt would give the name.

### Which prompt is the first of a session

The holder remembers with the tab the session of the last request that was reported, and saves it. A request with another session gives the asked text, and one with the same session does not. So a session that goes on after a restart of the computer keeps its text. A session that the person goes back to after another one gives the first request after the return.

Rejected: the first request of each session that the tab ever had. The holder would keep a list without an end for a case in which the new request says as well what the person wants now.

A command in a new session changes nothing: the text of the session before stays until the first request.

### Each report of a prompt gives the folder

Also one with a command. The report of a session at its start holds a folder too, and gives none: the row would lose its place text at `/clear` and get the same one again.

### The program cuts, and the holder checks

`report` and `tell` send of a text only what the rules of `tabs` can keep. The holder applies the rules to what it gets, and is the one that decides. Reason: a message has at most 1 MiB, and a prompt with a pasted file can be longer. The report would be lost with its session.

### The two commands print nothing and end with 0 or 1

Reason: the documentation of Claude Code says that it adds what a hook of `SessionStart` or `UserPromptSubmit` prints to the conversation, and that a hook of `UserPromptSubmit` that ends with 2 blocks the prompt. A holder that is not there must do neither.

### `tell` has a result of its own

A refused telling gets `tell-refused` and not `session-refused`. Reason: the result names what was refused, and a telling has no session.

### A viewer gets the name and the place text, and not the asked text

The list of the tabs holds the name and the place text of each tab. The asked text of a tab that a person named stays with the holder, and no message carries it.

Reason: no part of the app reads it, and a text that is sent and not shown is one more copy of what a person wrote.

Rejected: the asked text beside the name in the list, for a part that would show it later. Such a part adds it to the message when it is built, with a version of the protocol.

### The home folder gives no place text

A report whose folder is the home folder of the user gives an empty place text, as the folder `/` does.

Reason: a new tab is opened in the home folder by default, and the last part of that folder is the name of the account. It says nothing of the work, and it would stand in each such row.

Rejected: the name of the account as the place text. Rejected: `~` in its place, which fills the second line of each such row with a sign that tells no two rows apart.

### The row is read with its place text

The accessible name of a row is the name, the place text of a tab that has one, and the name of the state of a tab that has one, in that order.

Reason: the place text is what tells two rows with the same name apart, and a person who listens has no other way to it.

Rejected: the name and the state alone, as before this unit. The row would show a text that VoiceOver never reads.

### `hanji check` builds a tab with a place text and one without

Reason: a part of the user that reads the first letter of `:place` fails on `""`. The check has views for the values that the user may not have yet, and this is one.

### The versions of what is written and sent

- The records on the disk keep their form. The new fields may be missing, which reads as no text, so the records of the version before are read.
- The state of a handover gets a new form, and the new version reads the form before it too. Reason: without that the trial of the first update fails with `state-not-read`, and the old holder goes on until the next start of the computer, while the updated app speaks no version of the protocol that it speaks.
- The protocol gets the version 2, and the programs speak that version alone. Reason: the list of the tabs has another form. Rejected: speaking 1 too, which keeps two forms of the list in the code for the time between two updates. The window already has a sentence for `version-not-common`.

### The names in the texts of hanji

The spec says "asked text" and "place text" where the input and the Lisp say `asked`, `place` and `:place`, because "place" alone means a position in the specs. The example of a row without a place text is named `일하는 곳 없음`, because `자리` is the word of the catalogue for a slot.

## Details that the building settled

### `HANJI_HOLDER` names the program, and not the folder of the holder

The variable holds the path of the program alone. A program that runs it with `tell` reaches the holder of the default folder, which is the one that the app starts. A holder that was started with `--folder`, as a test starts one, is told with `tell --folder`, and a telling without it reaches the holder of the default folder, which refuses the secret and changes nothing.

Reason: the hook of a team passes one argument, and a second variable for a folder that only a test names is one more name of the join.

### A text whose first 80 characters show nothing is empty

The 80 characters are cut before the text is asked whether it shows something, and a later line is not tried then.

### `null` in the input of the two commands

`"asked": null` and `"place": null` are no strings, so `tell` ends with 1. `"prompt": null` is a report without a prompt.

### The commands give up after 8 seconds

`report` and `tell` wait 8 seconds for the holder, so that each ends within the 10 seconds of its requirement with the time of its own start.

### The form of what is kept

The records keep their form, with the texts as a part that may be missing. The state of a handover has a new form, and the form before is still read.

## The questions of the design levels

| Level | Question | Answer | Where it is checked |
| --- | --- | --- | --- |
| Architecture | Who owns the data and the rules? | The holder owns the two texts and their rules. A program outside gives values and owns none. The app and the Lisp read them | `tabs`: "A program tells the texts of its tab", "What a program told goes before what a prompt gave" |
| Architecture | Do the dependencies point in the intended direction? | hanji knows nothing of a hook outside it or of a record of work. The hook knows the variable, the subcommand and two names | `holder`: "A program calls the holder by its variable" |
| Architecture | What is compatible? | See "The versions of what is written and sent" | `holder`: "The tabs of a version without asked texts are read" |
| Architecture | How far does a failure reach? | A telling or a report that fails changes no text, and the prompt goes on | `holder`: "A report says nothing to the agent that made it"; `tabs`: "The report of a prompt is refused" |
| Architecture | Does a later step put right in silence what the product itself sent unfinished? | No. `report` and `tell` cut by the rule that the holder then applies, so the holder changes nothing of what they send. The holder applies it because any program of the user can connect | `holder`: "A text of any length can be told" |
| Screen | What does the person decide here? | Which tab to go to, by what they asked, where it is done and whether the agent needs them | `tabs`: "A row tells the status of its tab by a mark", "The row of a tab shows its place text under its name" |
| Screen | Does a change of state move only what was asked to move? | A status, a name and a place text that change move nothing | `tabs`: "A change of status moves nothing in the list", "A place text arrives"; `components`: "A name that does not fit moves nothing in its row" |
| Layout | How are the groups read? | The two lines are 2 points apart. Between the lines of two rows stand 2 points of gap and the padding of both rows, so each line reads as part of its row. The name leads by its size and its colour, and the place text stands on the same left edge | `components`: "A row of a tab that waits" |
| Layout | What does an addition take from the empty space? | The words of the state leave each row, and one line comes. The second line is quiet, and empty where there is nothing to say | `components`: "A row with a place text and one without" |
| Content | Which words does the screen show? | The words of the person, the name of a folder, and none of hanji. The accessible names stay Korean and keep their words | `tabs`: "The product speaks Korean" |
| Catalog | Which entries change? | `C-1` and `C-2` in their faces, `C-1`, `C-4` and `P-1` in their tokens. No slot, no meaning and no number changes | `catalog`: "What the faces of the row and of the mark say", "The token of the gap between the lines of a row" |

## Risks

- Claude Code waits for a hook of `UserPromptSubmit` before it works on the prompt, up to 30 seconds by its documentation. `report` tries for up to 10 seconds to reach a holder that does not answer. The holder is the parent of the agent, so this happens in a handover, which is short, and when the holder hangs.
- The documentation says that `UserPromptSubmit` fires also on turns that Claude Code starts on its own: a scheduled task, a helper in the background that reports back, and a message of another session. Such a prompt gives the asked text when it is the first of a session. The folder that it names is the one in which the agent works.
- The first line of a first request is saved on the disk, and goes as the name of its tab to each attached viewer, one on another device included. The title of an agent does so today.

## Not verified

Claude Code 2.1.357 was run twice without a terminal (`claude -p`, the second run with `--resume`), with a script in the place of the holder that wrote down its argument, its input and its environment. The `--settings` of the runs held the hooks in the form of the default commands, and the folder of the runs held a settings file with a hook of its own for `UserPromptSubmit`. The runs showed:

- One JSON of `--settings` holds a hook for both events, and each ran: `SessionStart` once a run, and `UserPromptSubmit` once a prompt.
- The hook of the settings file of the folder ran beside the one of `--settings`, for each prompt.
- The input of the hook for a prompt held `session_id`, `cwd` and `prompt`.
- The run with `--resume` reported the number of the first run.
- The command of a hook and a command of the Bash tool had `HANJI_HOLDER` and `HANJI_AGENT_SECRET` as the environment of Claude Code gave them.

No run was made in a tab of hanji, with a person at the keys, or with a hook in the settings file of the home folder of a user.

The holder of the tests, built from the commit before this unit, handed over once to the program of this unit, with a tab named after the title of its agent and a tab that a person named. Its trial read the state, it took over, both programs ran on, and the records that it wrote held both names and empty texts. No viewer read the tabs after that handover.

| What is not known | What shows it |
| --- | --- |
| Whether a command of Claude Code itself, such as `/clear`, fires `UserPromptSubmit` | "The person clears the conversation and asks again" of `tabs`. It holds in either case, because a command is not taken |
| Whether `cwd` is the root of the worktree after a session entered one, as the documentation says | "Claude Code went into a worktree" of `tabs` |
| Whether the six signs are told apart at 12 points | Looking at the documents of the examples of `상태의 표시` in both appearances |

## Domains read

`disciplines/design` (UI/UX, content, catalog, layout, software design) of the notes of the team that are kept outside this repository, and the page on hooks of the documentation of Claude Code (`code.claude.com/docs/en/hooks.md`), in part.

## Scenario review

One run searched the 51 requirements and 244 scenarios of the six deltas, by reading. It returned 209 clauses, 28 of them not shown or shown in part, and 5 behaviors.

Ended: 2026-12-25T03:43:44Z

Cut:

- `tabs`, "The row of a tab shows its place text under its name": split. It held what the row shows and what the row is read as. The scenarios `The row is read` and `A row without a place text is read` went under the new requirement "The row of a tab is read with its place text".
- `tabs`, scenario `A row without a place text is read`: written. The clause "its place text when it has one" had no scenario for a tab without one.
- `tabs`, "The folder of the last prompt gives the place text": scenarios `The agent works in the home folder` and `The agent leaves the home folder` written, for the clause on the home folder.
- `tabs`, "A row tells the status of its tab by a mark": sentence reworded. The accessible name of the row ends with that of the mark, since the place text may stand between the name and it.
- `components`, "The row of the list shows the mark, the name and the place text of one tab": the sentence on `:label` reworded for the place text, and the three scenarios of labels say whether the tab has a place text.
- `holder`, the message `tabs`: the asked text taken out of what it carries, and the scenario `The texts of a tab change` rejects it in the message.
- Not read against the shape again: the modified requirements of `lisp`, `components`, `design-tokens` and `catalog` that the three settled details did not change.

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| A text is empty in a new tab; an empty told asked text takes it away | | `tabs`: `A tab is opened`, `A told asked text is taken away` |
| The kept text of a prompt begins otherwise than the prompt | | `tabs`: `A command stands after an empty line` |
| The texts of a prompt are emptied when the agent is started again | The proposal: the request is there "until the first request of another session takes its place or the tab is closed". The requirement now names the end and the new start of the agent | `tabs`: `The agent of a tab with a request is started again` |
| A tab keeps its place text when the agent goes to the home folder | | `tabs`: `The agent goes back to the home folder` |
| A told asked text with a place text that a prompt gave | | `tabs`: `The asked text alone was told` |
| The first line of a told text of two lines, of a prompt and of a folder | | `tabs`: `A told text has two lines`, `A prompt and a folder begin with empty lines` |
| The hooks of the user do not run in a tab of hanji | The proposal: the hook of a team lives outside hanji and tells with `tell`. The requirement now says that each hook of the settings files runs | `tabs`: `The user has a hook of their own for prompts` |
| The row of a tab without a state is read | | `tabs`: `A row without a state is read` |
| Hidden characters before the length of a text of a prompt, and the line chosen before them | | `tabs`: `A text of a prompt is too long only with its hidden characters`, `A hidden character stands before a line break` |
| The name of the mark ends the name of the row | | `tabs`: `The name of the mark ends the name of the row` |
| A `done` before the last frame of the device, and a viewer on this computer that looked too | | `tabs`: `The done came before the last frame of the device`, `A viewer on this computer looked too` |
| An agent that ended while it worked or waited keeps its mark | | `tabs`: `The agent ended while it worked or waited` |
| The session of the last request is taken for the reported session | | `tabs`: `A session was reported without a prompt before the restart` |
| `tell` when the holder cannot be reached | | `holder`: `No holder runs when a hook tells` |
| A long folder | | `holder`: `A folder is longer than a message` |
| A command that waits without end for a holder that does not answer | The requirement: the agent "is not held back from its prompt". It now gives 10 seconds | `holder`: `The holder takes the connection and does not answer` |
| A `tell` with one text and with none | | `holder`: `A telling names one text or none` |
| The `closing` that says why the old version goes on | | `holder`: `A handover is refused` |
| The folder of a prompt and a command, in what is saved | | `holder`: `A command and the folder of a prompt hold a word` |
| A `:place` of 80 characters among the 64 tabs | | `lisp`: `A part that fails on a place text`, which names it now. The clause on a `:place` `""` among the 64 was taken out: the view with one tab has it, and a part that fails on it fails there first |
| The name of a window example, and a height above 10,000 | | `lisp`: `A name or a height that the example does not allow` |
| The place texts of the examples that no scenario named | | `components`: `The rows of the other examples have place texts`. The sentence now names the entries whose tabs have a place text, since the tab bar shows none |
| A fault in the light appearance alone | | `components`: `A state that is told by colour in the light appearance alone` |
| A further row with another count of children, width, padding, gap or radius | | `components`: `A further row with another count of children or another box` |
| The weight of the place text, and the label of a row with a place text and without a state | | `components`: `The place text of a shown row`, `The label of a row with a place text and without a state` |
| The face on accessibility of `C-1` said that the row is read without the place text | `tabs`: "The row of a tab is read with its place text" | `catalog`: the sentence and `What the faces of the row and of the mark say` say that it is read with it |
| An old request stays in a file that was set aside | The proposal said that it is there until another request or the closing of the tab | The proposal now names the file that was set aside. No scenario: the main spec `holder` keeps such a file with its bytes |

Asked:

- none

Dropped:

- "before it works on the prompt" of "The commands for Claude Code report each prompt": the clause was taken out. No scenario can name the moment, and what it protected is the requirement "A report says nothing to the agent that made it" of `holder`.
- A first prompt that is a command with words, such as `/fix 로그인`, never becomes the asked text: the sentence of the requirement allows it, and "The default commands report each prompt" of this design gives the reason. The path of a file as the first word is a request now, with `A prompt begins with the path of a file` and `A command carries words` of `tabs`.

Not searched: each scenario and each sentence that this review added, which the table names.
