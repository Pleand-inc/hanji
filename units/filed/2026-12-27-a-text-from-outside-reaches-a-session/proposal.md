# A text from outside reaches a session

## Why

A person comments on a page that an agent made or works on. The session that the page belongs to runs in a tab of hanji, and it learns nothing of the comment until somebody sits down at that terminal and types it in.

- The holder can already give a text to an agent, but only as the input of an attached viewer. A program that attaches for one text takes one of the 16 places of a viewer, and has to know the number of the terminal, the form of a paste and the form of Enter.
- A program outside knows the session that a page belongs to. It does not know in which tab that session runs.

## What Changes

- `hanji-holder send-text --session <id>` takes a text on its standard input and gives it to the program of the agent terminal that has that session. The text arrives as one paste, and Enter follows it, so the session takes it with nobody at the terminal.
- Control characters are taken out as from a paste of a person. A text of several lines is refused for a program that has not asked for marked pastes.
- The size of the terminal stays as it is.
- The command ends with 0 when the holder took the text. Otherwise it ends with 1 and a name that says why: no agent terminal has the session or its present agent has not reported it, its program does not run, the agent has no status or waits for the person, the text is empty or too long, it has several lines for a program without marked pastes, or too much input waits for the program. It never sends a text a second time when the first may have arrived.
- The holder writes a line into its log for each text that it took, with the session and the count of bytes, and without the text.
- The protocol gets the message `send text` and the version 3, and the programs the version 0.3.0. The holder and the app go on speaking the version 2 too.

## What it costs

- A session cannot tell the text from one that a person typed, and the terminal does not show where it came from. The program that sends it says so in the text when that matters.
- The log holds the number of a session, which it did not before.
- A program that keeps the number of a session has to learn the new one after `/clear` or after another conversation was opened. A text for the old one is refused. An agent that was started again gets no text until it has reported its session.
- A text for an agent that waits for the person is refused and not kept. The program that sends it tries again after the person answered.
- An agent that reports no status gets no text.
- A text that arrives behind what a person has begun in the input line is sent with it as one prompt.

## What stays out

- Which program carries which text, and how a page knows its session. hanji builds the entrance only, and another program uses it.
- A session on another computer. The command reaches the holder of its own computer alone.
- An entrance through which hanji tells the status of a tab to a program outside.
- Any screen: no mark, no notice and no setting for a text that arrived.

## Capabilities

### New Capabilities

- None.

### Modified Capabilities

- `holder`: `hanji-holder send-text`, the message `send text`, what the program gets, the refusals and their names, the log, and the version 3 of the protocol beside the version 2.

## Impact

- `crates/hanji-protocol`: the message `send text`, its refusals, the versions, and the rules of a paste, which the holder now applies too.
- `crates/hanji-holder`: the subcommand `send-text`, the way from a session to its agent terminal, the mark that the present agent reported the session, which the state of a handover now holds, the look at the status of the tab, and the entry in the log.
- `crates/hanji-app`: it takes the rules of a paste from `hanji-protocol`. What a person sees does not change.
- `Cargo.toml` and the list of the versions of the protocol: 0.3.0 for the version 3.
- An app of the version 0.2.0 on another device attaches to an updated holder as before.
- An agent that runs while hanji is updated can get a text at once when its tab has a resume command, since the holder has its session and its status already. In a tab without one the agent has to report its session once more.
