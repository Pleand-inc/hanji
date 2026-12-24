# A design system

## Why

The window of hanji is drawn by the default configuration. Three things of it stand in the way of the work that comes next, which is the look of the window, searching, notifications, a choice of the folder of a new tab, and a screen for settings.

- Only the colours have names. A size of text, a height, a padding, a gap and a radius are numbers in three files: the size 12 in five places, the radius 6 in three, the padding 4 in three.
- A row of the agent list and a button are each written inside the part that uses them. A new feature that needs a row or a button writes its own.
- Nobody sees a row in each of its states without running the app, opening tabs and bringing agents into those states. A person who reviews the look, and an agent that changes it, have nothing to look at.

The window also shows each tab twice: as a button of the tab bar and as a row of the agent list. The bar shows the name alone, the list the name with the status, and the buttons of the bar get narrower with each tab.

## What Changes

- The default window places no tab bar. The tabs are shown once, in the agent list, and the button `새 탭` stands at the foot of that list. The part `:tab-bar` and its default stay for a window of the user that places `(tab-bar)`.
- The default configuration names each value of its look once, in the file `tokens.scm`: the colours of each appearance, the sizes of text, the heights and widths, the paddings and gaps, and the radius. Every other file reads them by name. The window looks as it did, but for the tab bar.
- A row of the agent list, the mark of a status and a button are components: functions of the default configuration that take values and return a node, written once.
- `(define-example ...)` declares a named example of a node, and `(define-window-example ...)` one of the whole window with a view that the configuration writes. The default configuration holds an example for each state of each component and for the window in its ordinary and its narrow states.
- `hanji draw <name>` writes an example as one HTML document that loads nothing, from the layout and the shapes that the app draws with. `hanji draw --list` lists the examples. `hanji check` builds each example too.
- `docs/catalog.md` lists the tokens, the components and the patterns of the window, each component in its eight faces, and names the examples of each.

## What stays out

- The look itself. The values keep what they are. Which colours, type and spacing the window gets is asked with the documents that this unit draws.
- A list to choose from, a field for a value, a search field and a notification. Each comes with the feature that first uses it, with its entry of the catalogue and its examples.
- What the app draws outside the trees of the parts: the field in which a name is edited, a notice, the question before closing and the text of the terminals. No document shows them, and the catalogue says so of the row whose name is being edited.
- The buttons of the tabs in the default tab bar. They stay as they are written, and are no component.
- A site that shows the documents, lets people talk about them and has an agent change the configuration. It is no part of this repository. This unit makes what such a site needs from hanji: the documents and the command that writes them.
- The names of the tokens and of the components as names of the files of the user. They stay inside the default configuration until the look is chosen.
- A screen for settings, a menu item that opens the file of the configuration, and a tab that opens an agent in the folder of the configuration. All three are to be built, each in a unit of its own.

## Capabilities

### New Capabilities

- `design-system`: the tokens, the components and the examples of the default configuration, and the catalogue that lists them.

### Modified Capabilities

- `lisp`: the default window without a tab bar, the two forms that declare an example, `hanji draw`, and the check of the examples.

## Impact

- `configuration/`: `tokens.scm` takes the place of `looks.scm`, a file for the components and one for the examples are added, and `window.scm`, `agent-list.scm` and `tab-bar.scm` read names.
- `crates/hanji-app/src/configuration/`: the two forms, the tool `draw` with the writer of the document, and the check of the examples.
- `docs/catalog.md` is new.
- A person who runs hanji without a configuration of their own sees no tab bar after this unit. A configuration of the user that places `(tab-bar)` in a part `:window` of its own keeps it. One that sets the part `:tab-bar` and no part `:window` loses it without a notice, as any part that the window does not place, until it places `(tab-bar)` in a window of its own.
