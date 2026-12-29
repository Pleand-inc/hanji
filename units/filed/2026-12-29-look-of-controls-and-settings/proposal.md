# The look of the controls and of the settings

## Why

A person cannot see at a look what can be pressed in the window of hanji, and what belongs together in its settings:

- A button is words without an edge. It looks like a text until the pointer stands on it.
- The values of one setting are loose pieces beside each other. Nothing shows that they are one choice.
- A setting that tells no value under its name keeps an empty second line, so its name stands above the middle of its control.
- The fourteen rows of the settings are one list, in which the folder of a new tab, the look of the terminals and the copying of a selection follow each other without a break.
- The words of a button begin at its left edge. A part cannot centre them, because the layout does not know how wide words are.

## What Changes

- **A button has an edge**: a line in the colour of edges on each side, 56 by 28 points in the place of 44 by 24, and its words in its middle. These are the buttons of the settings with `닫기`, those under the agent list, and the one of the tab bar.
- **The choices of one setting stand in one frame.** The chosen one is a filled piece with bold words, and the others have no fill. Each is 44 points wide, as before.
- **A row of a setting without a value has its name alone**, at the middle of the height of its control.
- **The settings stand in four groups**: the new tab and the start, the look of the terminals, the keys and the mouse, and the files. A group is a raised surface with round corners and a line between its rows, and shows no title. The order of the rows changes with it.
- **A text takes the property `:text-align`**, with `:start` and `:center`. The window programs of macOS and of Windows and the document of `hanji draw` draw it alike, and a person can use it in a part of their own.
- **Six tokens are new**: `color-background-raised`, `size-choice`, `spacing-groups`, `spacing-track`, `radius-choice` and `radius-group`. `size-control` is 28 and `size-button` 56.
- **`color-background-raised` follows a panel that a person sets** while no line of theirs sets it, so that the text colours of an existing look can be read on the groups.

## What it costs

- The tab bar and the find bar are 4 points higher, because their height comes from `size-control`. The region of the rows of the agent list is 4 points lower.
- The name of a setting has less of the width of its row. In a window as narrow as hanji lets it be, a setting with three choices leaves its name 56 points, where it left 64.
- The settings with every row take the whole height of 800 points. In a lower window more of them is reached by scrolling.
- A line `set spacing-rows` moves the rows of the agent list alone, and no longer those of the settings.
- A line `set size-button` changes the width of the buttons alone, and no longer that of the choices, which `size-choice` gives.
- A line `set radius-control 0` leaves the corners of a choice and of a group round, until lines set `radius-choice` and `radius-group` too.
- A configuration that uses `:text-align` is refused by an earlier version of hanji, as each new property is.

## What stays out

- A title on a group. The names of the settings say what they are, and a title would add words to each look at the settings.
- A button that is as wide as its words. The layout knows no width of words.
- `:end` for `:text-align`. Nothing in the window needs it.
- The buttons that `hanji-app` draws outside the parts, such as those of a notice, of a window without a holder and of the panel of the other devices. They are not the button of the configuration and have their own form.
- The tabs of the tab bar, whose names go on beginning at the left.

## Capabilities

### Modified Capabilities

- `components`: the button, the choice and its frame, the row of a setting, the groups, and the sizes that follow from the two changed tokens.
- `design-tokens`: the six new tokens, the two changed values, and the background that two colours of text may stand on in addition.
- `catalog`: the tokens of the entries, and the count of the tokens.
- `settings`: the groups and the order of the rows, and the order of the lines of `settings.scm`, which stays.
- `lisp`: the property `:text-align`, and the document that shows it.
- `window`: a centred text on macOS, and a field in the place of one.
- `windows`: a centred text on Windows and a field in the place of one, and the groups and the order of the rows there.
- `lines`: the raised surface that follows the panel, and the count of the tokens.

## Impact

- `configuration/`: the tokens, the components, the settings and the examples.
- `crates/hanji-configuration`: the property from the Lisp to the picture, the document, and the raised surface that follows the panel.
- `crates/hanji-window` and `swift/hanji`: a label of a picture carries how its words stand, and is drawn so.
- `crates/hanji-app`: its own labels say that they begin at the left. What they show does not change.
- `crates/hanji-catalog` and `catalog/catalog.json`: the property in the comparison of nodes, the paths of the joined components, and the entries.
- `web/drawing`: no change in its own code. The module draws with `crates/hanji-configuration`, so its next build shows the new look.
- `crates/hanji-engine`, `crates/hanji-holder`, `crates/hanji-protocol` and `relay/`: nothing changes.
