# Design

## The conversation that holds nothing yet

Claude Code runs the hook `SessionStart` with a `source`: `startup` for a new conversation, `clear` for the one that `/clear` begins, `resume` for an older one that was opened again and `compact` for one that goes on after it was compacted. Before the first prompt of a conversation of the first two kinds there is nothing on the disk that `claude --resume` could read. This was seen with Claude Code 2.1.358: `No conversation found with session ID`, and the program ends with 1.

The message `Session` has a field `prompt` that may be missing. It was missing for every `SessionStart`. Now it is missing only when the conversation holds nothing yet, and a report without a prompt of a conversation that holds something, or of which that is not known, carries a prompt with an empty text, which the holder treats as no request. In the first case `Tab::begins_the_session` takes the session to continue from the tab and keeps the new one with the agent, where only a sent text looks for it. In the second the tab takes the session as before.

| Decision | Reason | Not chosen |
| --- | --- | --- |
| The report says that the conversation holds nothing yet, and the tab has no session to continue | The start command runs at the next start, which is what a new conversation is. The rule "An agent continues its session" stays as it is | Starting the start command by itself after a resume command that failed: a second start clears the screen, so the person would not learn that an old conversation is gone |
| The missing prompt carries it | No new version of the protocol and no new form of the saved tabs. An earlier holder takes both messages as reports of a session | A new field: it needs a version of its own, which every device that is linked would have to know |
| After `/clear` the tab has no session to continue, not the one before | The person cleared that conversation. Continuing it would bring back what they put away | Reporting nothing at `/clear` |
| A source that is not named here keeps the session | A hook of another agent has no `source`, and its conversation may hold something | A list of the sources that keep the session: a new source of Claude Code would lose conversations |

The session of the new conversation lives with the running agent and is neither saved nor handed to another holder. After an update of the holder a sent text finds such a tab from its next prompt on.

Two hooks of one conversation are two programs, and the first may be the slower one. A report that the conversation holds nothing yet changes nothing when a prompt of the same session came before it.

## The place text of a new tab

`Texts::of_a_new_tab_in` sets the text that the prompts of the tab give to the last part of the folder of the tab. A prompt with a folder replaces it, a told text stands over it and gives way to it when it is taken away, and the record of the tab holds it, as it does for a prompt. A tab that an earlier version opened has it from its next prompt with a folder.

| Decision | Reason | Not chosen |
| --- | --- | --- |
| The holder sets it when the tab is opened | Every viewer, the list, the notices of the attention and the web page read the same text | The app computes it for the row: the notices and the other viewers would show another text |
| The last part of the folder alone | The row shows the same text before and after the first prompt when the agent stays in its folder | The whole path: it does not fit in the row, and changes with the first prompt |

## The questions of the design levels

| Level | Question | Answer | Its check |
| --- | --- | --- | --- |
| Interaction | What does the person see after an interruption? | The agent, ready for a prompt, in place of an error and a box | `tabs`: "The computer restarts before the first prompt" |
| Content | Can two things of the same kind be told apart? | By the folder that each was opened in. Two tabs in one folder have the same row until their first prompts | `tabs`: "A tab is opened in a folder" |

## Scenario review

7 requirements were searched. The run returned 40 clauses, 10 clauses that no scenario showed or that the scenarios showed in part, and 6 behaviors.

Ended: 2026-12-31T01:55:40Z

Cut:

- no list of the cuts was kept before the search

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| The place text of a tab of a version without place texts | "A tab that a version without this text opened keeps an empty one until such a prompt" | "The tab is of a version without this text" |
| The home folder written as `~/` | | "A tab is opened in the home folder" |
| A prompt that names the home folder in a tab of another folder, also after a new start of the holder | | "A prompt names the home folder" |
| A report that a conversation holds nothing yet, with the secret of no agent | | "The start of a conversation is reported with the secret of no agent" |
| Such a report after the agent ended | | "The start of a conversation is reported after the agent ended" |
| A start with the start command in a tab that had a session | | "The computer restarts before the first prompt after a new start" |
| A sent text for the session of a new conversation is refused | "The tab then has that session for a sent text of the spec `holder`" | `holder`: "The person began another conversation" |
| The report of the first prompt comes before the one of the start, and the conversation is not continued | "When a prompt of that session was reported before it, such a report changes nothing" | "The start of a conversation is reported after its first prompt" |

Asked:

- none. A conversation without a prompt hook, an own hook that passes a source, and a tab from before the update are limits that the proposal names now

Dropped:

- "with each prompt", for a further one: `tabs`, "A further prompt of the session", shows it
- The text of a prompt that stands again when a told one is taken away: `tabs`, "A tab with told texts and texts of a prompt comes back", shows it
- `--home`: `holder`, "The agent works in the home folder that is named", shows it
- A holder of an earlier version refuses the report: the message has the form that it had, a session without a prompt

Not searched: the sentences and the scenarios of the table above.

## Risks

- Two tabs that were opened in one folder still look alike before their first prompts.
