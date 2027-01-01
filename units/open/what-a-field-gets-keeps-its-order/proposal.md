# What a field gets keeps its order

## Why

A paste reaches a text field a moment after its key: the app asks the window for the clipboard, and the text stands in the field when the window answers. What the person types in that moment acts before the paste.

- A person who pastes a name and presses Enter at once keeps the name without the pasted text. Two tests at the keyboard of Windows met this.
- In the command palette Enter then runs the command that is chosen before the pasted text is there.
- A letter typed right after a paste stands before the pasted text.
- A paste whose field was closed in that moment goes into the next field of the same kind: the name of one tab then gets the text that was meant for another.

A terminal does none of this: what is typed after a paste waits until the paste is there.

## What changes

- **What a person types after a paste into a field comes after the pasted text.** Keys, letters, a letter that is being composed and a further paste wait until the window has answered, and then act in the order in which they were given. So paste and Enter keep the name with the pasted text, find what was pasted, or run the command that the pasted text finds. A key that the field does not take, such as the one for a new tab, waits too. It holds for every text field: the name of a tab, the find bar, the command palette, and the two fields of `컴퓨터 선택`.
- **Where the clipboard holds no text for the field, an Enter that waited does nothing.** The field stays open with what stands in it, so that no command runs and no name is kept that the person did not see.
- **A notice says that the clipboard gave no text.** hanji said nothing when the clipboard held an image alone, when Windows did not let it read the clipboard, or when the first line for a field was empty. It says now that nothing was pasted and what to do, in a field and in a terminal.
- **A question of hanji is not answered by a key that waited.** The key is dropped.
- **A paste goes into the field for which it was asked, or nowhere.** When that field was closed before the window answered, the text is dropped with what waited for it, and what is typed after the closing goes at once to where the keyboard is. The same holds when the window went to another computer.
- **A paste into a field does not end when the holder is lost.** It did, although a field needs no holder.

## What stays

- A click of the mouse does not wait. It acts on what the window shows at that moment, and a click elsewhere leaves the old name of a tab, as it does without a paste.
- How long the window takes to answer: on macOS it reads the clipboard when it gets the order, and on Windows it tries for up to 200 ms while another program holds the clipboard open.
- What a terminal gets after a paste.
- The notice about a text that is larger than a paste may be.

## Capabilities

- `window`: the order of what a text field gets, the field that a paste goes into, and the notice about a paste without a text.
