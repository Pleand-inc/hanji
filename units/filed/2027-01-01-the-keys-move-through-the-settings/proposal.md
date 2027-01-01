# The keys move through the settings and the first start

## Why

A person who opens the settings by a key has to take the mouse for each choice. In the settings only Escape does something, and in the first start only Return, which starts in the folder that is chosen at first. Another folder needs the mouse.

## What changes

- Tab goes to the next thing that can be pressed in the settings, and Shift with Tab to the one before it. After the last comes the first.
- The arrows down and up go to the row under and over it, and the arrows to the sides go along the row.
- A line of 2 points in the accent colour stands 2 points around the thing that the keys reached, and the settings scroll so that the line is seen whole.
- Space and Return press that thing, as a click does. A menu that such a press opens stands under that thing.
- In the first start the same keys go through the folders and the button. Return presses what the keys reached and takes the line away, so that the next Return starts in the chosen folder.
- The accent line becomes lighter in the dark appearance, `#6f9cf3` for `#5b8def`, also around the chosen folder of the first start. The old one reached 2.67 to 1 on the chosen choice of a row, and a mark of this kind needs 3.
- The language of the configuration gets the property `:focus-border`, the colour of that line. A person who wrote the part `:settings` or `:first-start` of their own can set it, and need not.

## What stays

- Escape closes the settings, and every key that the person bound does what it did. None of these keys can be bound, because a bound key needs Command, Control or Option or is a function key.
- Return alone, without one of these keys before it, starts the first start as before.
- A click works as before, and takes the line away.
- What VoiceOver reads and presses. Its cursor does not follow these keys.

## Limits

- The keys do not reach the list of the tabs, the find bar, the panel of the computers or a question. They go through the settings and the first start alone.
- No line stands before the first of these keys, so the settings look at their opening as they did.
- The line goes when the number of things that can be pressed changes, such as when a file that is saved meanwhile sets an option, and the next key begins anew.
- When a file that is saved meanwhile takes one of these things away and brings another, the number stays, and the line then stands around what is now at the same place in the order.
- A notice that stands over the lower end of the settings covers the line there, as it covers the rows.
- A held arrow or Tab goes on moving. Space and Return press once, however long they are held.
- The switch of macOS that decides whether Tab reaches every button of an app is not asked: in hanji it always does.

## Capabilities

- `moving-by-keys`, new: what the keys go through, in which order, what presses, and the line.
- `first-start`: what Return does after one of these keys.
- `window`: the place of these keys among those that take a key, and where a menu opens.
- `lisp`: the property `:focus-border`.
- `design-tokens`: the kind of token that the property takes, the contrast of the line, and its colour in the dark appearance.
- `components`: that colour in the row of a folder.
