# A row that says what was asked

## Why

The agent list is where a person finds the agent that they want to go to. Its row does not say what that agent is there for.

- The name of a tab without a given name is the title that its agent set. The agent words it, and changes it when it likes. What the person asked is nowhere in the row.
- Nothing says where the work is done. A tab knows only the folder in which it was opened, and an agent that enters a worktree after its start changes nothing of that.
- The words of a state, such as `허락 필요`, take 64 of the 224 points of a row in each row, also in the rows that have none. The name gets 118 points.

hanji could ask a model for a summary of each conversation. That costs tokens at each change, and the answer is known already: the person wrote what they asked, and a team that keeps a record of its work has a title there.

## What Changes

- A tab has two more texts: the asked text, which says what the person asked, and the place text, which says where the work is done. hanji makes neither. A program on the side of the agent tells them, and the holder keeps them with the tab, saves them with it, and sends each viewer the name that they give and the place text.
- `hanji-holder tell` tells them. It reads `asked` and `place` from its standard input, each optional, and proves itself with the secret of its agent terminal, as the report of a session does. An agent terminal gets the variable `HANJI_HOLDER` with the path of the program to call, so a hook outside hanji can tell without knowing where hanji is installed.
- Without such a hook a tab has both texts too. The default commands for Claude Code report each prompt, with a second hook in the settings that they pass on the command line. The asked text is then the first request of the session, where a command such as `/model` is no request, and the place text the last part of the folder in which Claude Code works. The hooks that the user has in the settings of Claude Code run as before. A text that `tell` told goes before one of a prompt.
- The name of a tab is the name that a person gave, or else the asked text, or else the title of the agent, or else the file name of the program.
- The row has two lines: the name, and under it the place text in small, quiet letters. It shows no words of a state.
- Each state that the row tells of has a mark. A tab that is off gets `□` and one whose agent ended `■`, which had words and no mark. The words stay as the accessible names, so VoiceOver reads them as before.
- The table of a tab in the Lisp gets `:place`, and an example of the window may give it.
- The token `size-row` goes from 30 to 46, `spacing-lines` with the value 2 is new, and `size-state` is gone.

## What it costs

- Fewer rows are seen at once. In a window 800 points high the list shows about 15 rows, where it shows about 23 today.
- The kind of waiting is not read at a glance any more. A permission, a question, a sign-in and a wait without a kind have one mark, `◆`. The person sees that the agent needs them, and reads in the tab what for.
- The first line of the first request of a session, up to 80 characters, is saved on the disk with the tab. A person who begins a session with a secret has it in the records until the first request of another session takes its place or the tab is closed, and for longer in a file of records that hanji set aside because it could not read it.

## What stays out

- The hook of a team that tells the texts from its record of work. It lives outside hanji and uses `HANJI_HOLDER` and `tell`.
- Codex and every other agent. A tab with one of them is named after its title, as today, until a program tells its texts.
- A tooltip or another way to see the words of a state or a text that is cut.
- The colours and the sizes of the window as a whole.

## Capabilities

### New Capabilities

- None.

### Modified Capabilities

- `tabs`: the two texts, what a prompt gives and what a program tells, the name of a tab, the row with its place text, and the marks without words.
- `holder`: `hanji-holder tell`, the prompt in the report of a session, the variable `HANJI_HOLDER`, the message `tell`, the texts in the list of the tabs, in the records and in a handover, and the log without them.
- `lisp`: `:place` in the table of a tab, in the view of a window example and in the views of `hanji check`.
- `components`: the row with two lines, the marks of a tab that is off and of one whose agent ended, and their examples.
- `design-tokens`: `size-row`, `spacing-lines` and `size-state`.
- `catalog`: what the entries of the row and of the mark say.

## Impact

- `crates/hanji-holder`: the subcommand `tell`, the report with a prompt, the rules of the two texts, the records, the state of a handover and the environment of an agent terminal.
- `crates/hanji-protocol`: the messages `session`, `tell` and `tabs`, and the result `tell-refused`. The protocol gets a new version. An app of the version before on another device gets `version-not-common` from an updated holder until it is updated too.
- `crates/hanji-app`: the hook of the default commands, the view and the views of `hanji check`.
- `configuration/`: `tokens.scm`, `components.scm` and `examples.scm`. The file `catalog/catalog.json` changes with them.
- An agent that runs while hanji is updated goes on. It has neither the hook for its prompts nor `HANJI_HOLDER` until it is started again, so its tab keeps the name of its title until then.
- A configuration of the user that sets the part `:agent-list` draws its rows as before. The `:name` that it reads is the new name.
