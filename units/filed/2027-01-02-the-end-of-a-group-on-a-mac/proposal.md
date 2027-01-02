# The holder waits for the end of a whole group on a Mac

## Why

When a holder fails, the next one ends the agents that still run and the programs that they started, and takes a viewer only after they have ended. On macOS it can take the viewer while such a program is still ending. macOS answers a question on a group whose processes are ending with "not permitted", and the holder reads each refusal as "there is none".

A test of this promise failed once in a run of every test: the agent or the program beside it was still there when the viewer was attached.

## What Changes

- **The holder takes a group as ended only when the system says that there is none.** Another refusal is no end, and the holder asks again, as it does today while a program runs.
- The limit stays: after 2 seconds the holder takes viewers whatever is left. The spec says now that the limit holds for the group too, and once for all programs that are left. An agent that has ended can be started again, whatever is left of its group.

## What it costs

A start of the holder after a failure takes as long as the system needs to clear away the ended processes. In a trial of 200 groups of two processes on a Mac that was the case within half a millisecond. Where a process is never cleared away, because a program outside the group that started it does not ask for its end, the start takes 2 seconds. It takes 2 seconds too where a process of the group belongs to another user, such as one under `sudo`: macOS refuses the signal to it, and it runs on, as it did before.

## What stays out

- How a tab is closed, and how the programs are ended when the holder is asked to end. The holder asks there whether a group has to get one more signal, and a group that is ending needs none.
- Windows, where the programs of a holder end with it, and the next one has none to wait for.

## Capabilities

### Modified Capabilities

- `holder`

## Impact

- `crates/hanji-system`: a question to a group whether it has ended, beside the one whether it is there.
- `crates/hanji-holder/src/serving/processes.rs`: the one place that waits for the end of a group asks it.
