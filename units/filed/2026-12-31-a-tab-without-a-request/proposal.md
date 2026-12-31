# A tab without a request

## Why

A tab in which the person has asked nothing yet meets two problems.

- After a restart of the computer it does not come back. Claude Code reports a session as soon as it starts, and keeps no conversation of it before the first prompt. The holder keeps that session and continues it at the next start, so the tab shows `No conversation found with session ID: …` and the box of an agent that ended. The same happens after `/clear`, and after an agent that ended was started again with Enter.
- It cannot be told from its neighbours. The list shows ten such tabs as ten rows with the name `Claude Code` and an empty second line, although each was opened in a folder of its own.

## What changes

- `hanji-holder report` says that a conversation holds nothing yet when the hook of Claude Code gives the source `startup` or `clear`. The start command of the tab then runs at the next start.
- The place text of a new tab is the last part of the folder that it was opened in, until a prompt names another folder. The home folder and `/` give an empty text, as they do for a prompt.

## What stays

- A conversation in which the person gave a prompt is continued, also one that they opened with `/resume` and one that was compacted.
- A text for the session of a new conversation reaches its agent, as `hanji-holder send-text` promises.
- An agent whose report names no source, such as one with a hook of its own, is continued as before.
- The asked text stays over `/clear` until the next prompt.
- A conversation that existed and was deleted since is still named by the error of the agent, and Enter starts a new one.
- The protocol and the form of the saved tabs. A holder of an earlier version takes the new report as it took the old one.

## Limits

- A conversation in which the person entered only what calls no hook for a prompt counts as one that holds nothing. Which inputs those are was not looked at.
- An agent whose own hook passes the source `startup` or `clear` and reports no prompt begins anew at each start.
- A tab in which nothing was asked before the update keeps the session that the earlier version learned, and shows the error once more.

## Capabilities

- `tabs`: the new requirement "The folder of a tab gives its place text until a prompt names one", and changes of "The holder learns the session of an agent from the agent", "The commands for Claude Code report its session", "The tabs come back after the holder ended" and "A program tells the texts of its tab".
- `holder`: "`hanji-holder report` reports a prompt with its session" says what the source of a hook changes.
- `windows`: one scenario names the place text that a second tab has now.
