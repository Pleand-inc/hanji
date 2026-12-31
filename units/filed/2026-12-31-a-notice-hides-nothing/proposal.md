# A notice hides nothing that is needed

## Why

A notice is a black strip over the lowest row of the window, in the font of the terminal.

- It lies over the buttons `새 탭` and `열기` and over the box that says that the agent ended. The person cannot read or press what they need while it is shown.
- The strip is as wide as the window, and its text is as small as the output of the terminal. It looks like a line of the program.
- A failed configuration ends with words such as `(hanjirc:1:5 unknown-name font-size)`, which say nothing to a person who writes one line of settings.
- On a computer without Claude Code, the first window shows `열린 탭이 없어요`. The reason stands in the strip for 6 seconds and is gone then. The text sends the person to the settings for a command that the settings do not hold.

## What changes

- A notice stands in a box of its own at the top of the terminals, in the font of the app, as wide as its words need. When it would cover the cursor there, it stands at the lower edge.
- The address of a link under the pointer stands in a short label in the lowest row, as in a browser, beside a notice and not in its place.
- A failure names its place and says in words what is wrong there: `hanjirc:1:5 모르는 이름이에요. 비슷한 이름: font-size`.
- A window without a tab says why no tab was opened, until one is.
- The text for a program that was not found names the file of the settings, where its command stands.

## What stays

- When a notice comes, how long it stays, that the latest one is shown, and that a click takes it away.
- The log and the command that checks a configuration: they give the kind of an error as before, for agents and scripts.
- The keys and the mouse of everything below a notice.

## Limits

- The box covers some rows at the top of the terminal while it is shown.
- The width of the words is reckoned and not measured, so the blank beside them differs by a few points from one font to another.

## Capabilities

- `window`: where a notice and the address of a link stand.
- `lisp`, `lines`: the words of a failed configuration.
- `tabs`: a window without a tab, and the text for a program that was not found.
