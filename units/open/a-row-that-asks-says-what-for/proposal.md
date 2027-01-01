# Proposal

## Why

A person who runs several agents comes back to the window to find the agent that needs them, and what it needs. The agent list tells the first and not the second.

- A row whose agent asks for the person differs from the other rows by its mark alone, a sign 14 points wide in the color of its state.
- A permission, a question, a sign-in and a wait without a kind share the mark `◆`. Which of them it is, the person reads in the tab, after they went there. The unit `a-row-that-says-what-was-asked` took the words of a state out of the row and wrote that loss down: the kind of waiting is no longer read at a glance.
- The words were taken out because they stood beside the name and took 64 of the 224 points of every row. The second line of a row, which holds the place text, is free for them in the rows that ask.

## What Changes

- The row of a tab whose state asks for the person shows the words of that state at the start of its second line, in the color of the state: `허락 필요`, `답변 필요`, `로그인 필요`, `확인 필요`, `오류`, and `완료` while it was not seen. The place text follows them after ` · `, as in `허락 필요 · payment`. A row without a place text shows the words alone.
- The words follow the mark. A tab whose agent ended with a `done` or an `error` that was not seen keeps that mark today, and so shows `완료` or `오류` until the person looked at it.
- A row of every other state shows no words of the state, as today: a tab that works or rests, one that is off, and one whose agent ended with the mark `■`.
- The mark, the name and the accessible name of a row stay as they are. The second line stays one text of one place and size, so a change of state moves nothing.

## What it costs

- In a row that asks, the place text has less width: the words and the sign between take about 70 of its 190 points for `허락 필요`, and a place text that does not fit is cut at its end.
- A row that asks shows its state twice, by the mark and by the words.

## What stays out

- The order of the rows. A row that asks stays where its tab stands.
- The count of the agents that ask, at the top of the list or in the title of the window.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `tabs`: what the row of a tab that asks for the person shows in its second line.
- `components`: the second line of the row of the list.
- `catalog`: the face on content of the row.
- `design-tokens`: what the color of a state that waits colors.
- `lines`: which rows the quiet color of text colors in their second line.

## Impact

- `configuration/components.scm`, `catalog/catalog.json`, the examples of the row as the catalog draws them, and the tests of `hanji-app` and of `hanji-catalog` that read the row.
- No record of a tab, no message between the programs and no command changes.
