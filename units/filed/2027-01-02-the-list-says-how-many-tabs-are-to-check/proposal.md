# Proposal

## Why

A person who runs agents in many tabs comes back to the window to see which of them waits. The row of a tab says so by its mark and its words, and the list cuts the rows that do not fit. A row that asks and is scrolled out of sight gives no sign in the list, so the person scrolls through every row to know that none asks.

`cmd+shift+u` shows the next tab that asks, and the list moves to its row. The window names that key in the menu and in the command palette alone, and the list, where the person looks for what waits, does not.

## What Changes

- While a tab other than the shown one asks for the person, with the mark `◆`, `✕` or `✓`, the agent list shows a line over `설정`: the sign `→`, the words `확인할 탭` with the count of those tabs, such as `확인할 탭 2개`, and at its right the key of the command. A press on the line does what `cmd+shift+u` does.
- While no other tab asks, the line is not there. Its place over `설정` stays empty and takes no press, so the rows and the two lines stand at the same places with the line and without it.
- The sizes that the default parts read are read once when the configuration loads, so that the agent list of 64 tabs stays within the half of the limit of steps with the count.

Accepted:

- The rows have one line of the list less of height, 34 points, also while no tab asks. In a list with more rows than fit and no tab to check, the empty place stands between the row that is cut and `설정`, and where the cut falls near the edge of a row, the list reads as ended there.
- The count does not say where the tabs are, above or below the rows in sight, or what each of them waits for. The press goes to the next one, and the list moves to its row.
- The line is there also while every row that asks is in sight.
- A tab that asks and is the shown one is not counted, as the key does not go to it, and the line does not say so: the words that would, `확인할 다른 탭 2개`, do not fit beside the key in a list of 240 points, where the count was cut. While the settings stand in the place of the terminals, that is the tab behind them. So the count does not fall to nothing while the person goes from one tab that waits to the next without answering, and the line is gone while the shown tab alone waits.
- The count is not the count of the Dock, which counts the tabs that called.
- The words are those of the command, `확인할 다음 탭`, beside the words `확인 필요` of one kind of row.
- Nothing tells of the line before a tab asks. The README tells it.

Not changed:

- The rows, their marks and their words, and the order of the tabs.
- What `cmd+shift+u` does, and that the list moves to the row of the shown tab.
- The badge of the Dock and the notifications.
- The lines `새 탭` and `설정` and the button `▾`.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `tabs`: the line of the agent list that counts the other tabs to check.
- `components`: where that line stands in the agent list, and what the examples of the list and of the window show with it: the line `확인할 탭 1개` in the examples with a tab that is done and not seen, three whole rows in the narrow window, and the fourth row as the one that the list of the check of targets cuts.
- `lisp`: the default agent list holds that line over `설정`.

## Impact

- `configuration/agent-list.scm`, `configuration/components.scm`, `configuration/tabs.scm`, the examples of the catalogue and its entry of the agent list, and the tests of the default parts.
- `README.md`, where it tells the list of the agents.
- No format of a file, no message between programs and no setting changes. A configuration of a user that sets its own agent list is as it was.
