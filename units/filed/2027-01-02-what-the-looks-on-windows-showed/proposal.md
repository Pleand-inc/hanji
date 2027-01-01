# What the looks on Windows showed

## Why

The app of `develop` was used four times on a computer with Windows 11, from its first start to a function that runs on an event. Two things are not as on that system:

- In a field for text, such as that of the command palette or of the find bar, `Ctrl+A`, `Ctrl+C`, `Ctrl+X` and `Ctrl+V` do nothing. Only `Ctrl+Shift` with these letters works, which is how `cmd` is pressed on Windows. The fields of Windows take `Ctrl` alone, and there is no program behind the field that needs it.
- Signs are drawn as coloured emoji: the gear in front of `설정`, and in a terminal `✳`, `⏺`, `✔` and others that an agent writes, which shrink to a small coloured picture in their one cell. On macOS hanji draws the same signs as text, in the colour that the program gave them.

Reading the code for the first showed a third on both systems: in the field for the name of a tab and in those of the panel `컴퓨터 선택`, the keys that select everything and that cut do nothing. And no field has a way back: with a key that selects everything, one more letter loses the whole text.

## What changes

- **Every text field takes the same keys.** They are the name of a tab, the find bar, the command palette, and the two fields of `컴퓨터 선택` for a code and for the name of an organization. In each, `cmd+a` selects everything, `cmd+c` and `cmd+x` copy and cut the selected part, and `cmd+v` pastes. Where nothing is selected, `cmd+c` and `cmd+x` do nothing: the clipboard stays as it is, also while something is selected in the terminal behind the field. New are `cmd+a` and `cmd+x` for the name of a tab, and `cmd+a`, `cmd+c` and `cmd+x` for the two of `컴퓨터 선택`.
- **`cmd+z` takes back the last change of a field**, and pressed again the one before it. `cmd+shift+z` does again what was taken back.
- **The cursor stands at the end of the selected part that moves.** It stood behind the part always, so that after `Shift` and the left arrow it stood at the end that does not move. It is one point wide in place of two, so that a thin letter behind it, such as an `l`, can be read.
- **What is selected is seen alike in each field.** In the two of `컴퓨터 선택` it stood on a pale grey, and now stands on the colour of the selection, as in the others.
- **On Windows a text field takes `Ctrl` as the fields of Windows do**: `Ctrl+A` selects everything, `Ctrl+C`, `Ctrl+X` and `Ctrl+V` copy, cut and paste, as `Ctrl+Insert` and `Shift+Insert` copy and paste, `Ctrl+Z` takes back the last change, and `Ctrl+Y` and `Ctrl+Shift+Z` do it again. `Ctrl` with the left or the right arrow goes to the start of a word and with Backspace or Delete deletes one, `Ctrl+Home` and `Ctrl+End` go to the sides, and `Shift` beside them selects. `Ctrl+Shift+A`, `C`, `X` and `V` go on working. None of these keys reaches the program behind the field.
- **On Windows a sign that Unicode shows as text is drawn as text**, as on macOS: in the output of a program, in the name of a tab and in the texts of hanji. The gear has the colour of the words beside it, in the light and in the dark look. A sign that is an emoji by itself, such as `⭐`, or that is asked for as one, keeps its colours.
- **The README names the keys of a field.**

## What stays

- In a terminal every key with `Ctrl` goes to the program, as `Ctrl+C` does.
- What the keys of macOS named above do not change: on macOS `Ctrl` does in a field what it did.
- Enter and Escape in a field, and where the keys go when it closes.

## Capabilities

- `window`: the keys of every text field, the colour of what is selected in it, the place of the cursor beside it, and the way back and on again.
- `windows`: `Control` in a text field, and the signs that are text.
- `finding` and `command-palette`: the field of each names `cmd+z`, `cmd+shift+z` and the keys of Windows too.
