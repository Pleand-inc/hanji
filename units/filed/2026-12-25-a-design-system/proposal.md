# A design system

## Why

The window of hanji is drawn by the default configuration. Four things of it stand in the way of the work that comes next, which is the look of the window, searching, notifications, a choice of the folder of a new tab, and a screen for settings.

- Only the colours have names. A size of text, a height, a padding, a gap and a radius are numbers in three files: the size 12 in five places, the radius 6 in three, the padding 4 in three.
- A row of the agent list and a button are each written inside the part that uses them. A new feature that needs a row or a button writes its own.
- No spec says what a row or a button is: which values it reads, what a click on it means, how it is named for a reader of the screen, how large it has to be, what may go into it. The specs say what the window shows of a tab, and nothing checks the things that it is built from.
- Nobody sees a row in each of its states without running the app, opening tabs and bringing agents into those states. A person who reviews the look, and an agent that changes it, have nothing to look at.

The window also shows each tab twice: as a button of the tab bar and as a row of the agent list. The bar shows the name alone, the list the name with the status, and the buttons of the bar get narrower with each tab.

## What Changes

- The default window places no tab bar. The tabs are shown once, in the agent list, and the button `새 탭` stands at the foot of that list. The part `:tab-bar` and its default stay for a window of the user that places `(tab-bar)`.
- Tokens. The default configuration writes each value of the look of its nodes once, in the file `tokens.scm`, under a name that starts with the words of its kind, such as `color-text-quiet` and `spacing-row`. The files that build nodes hold no colour and no number but a value of `:grow`. The colours of the terminals stay options. The spec `design-tokens` gives the 25 tokens with their values, which are the values that the window has today, and says which backgrounds a colour of text stands on.
- Components. A row of the agent list, the mark of a state, a button, the agent list and the tab bar are components. The spec `components` has requirements for each: what it is made of in tokens, what it shows in each state, what a click on it runs, and the name that it is read with. The window is the pattern that places them.
- The catalogue. The file `catalog/catalog.json` holds an entry with a number for each of them, in the layers of a catalogue: the service, the window, three scenarios of the window, the pattern, the five components, twelve shared rules and the tokens, and the rule that joins a component and a slot. A pattern and a component are written in eight faces, and name their function, their examples, the tokens that they read, and what may go into their slots, and a component the meanings of the inputs that it takes. An entry is written before its code and stands as proposed until the code is there.
- Examples. `(define-example ...)` declares a named example of a node, and `(define-window-example ...)` one of the whole window with a view that the configuration writes. The default configuration holds an example for each state of each component and of the window, 28 in all, each named by its entry.
- `hanji draw <name>` writes an example as one HTML document that loads nothing, from the layout and the shapes that the app draws with. `hanji draw --list` lists the examples. `hanji check` builds each example too.
- Checks, as tests of the repository, which make a component ready:
  - the check of entries, which returns each fault of the catalogue: a number, a name, a face without a sentence, a pointer to no entry, a function or an example that the configuration lacks, a component in a slot that does not allow what it takes, a ready entry that is made of a proposed one;
  - the check of the probe, which changes one token at a time and compares the nodes of each example: each token changes something, changes only the properties of its kind, and each pattern and component names the tokens that change its examples;
  - the contrast of each colour of text on each background that it names, and that each text of each example stands on such backgrounds, the one under the pointer among them;
  - that two states of one entry differ in more than colour, that each target is 24 by 24 points or more and has a name, and that what stands in a slot is the component of its example, for each slot of the catalogue.

## What stays out

- The look itself. The values keep what they are. Which colours, type and spacing the window gets is asked with the documents that this unit draws, and is then a change of the values of the spec `design-tokens`.
- A list to choose from, a field for a value, a search field and a notification. Each gets its entry, standing as proposed, in the unit of the feature that first uses it, and its code after that.
- What the app draws outside the trees of the parts: the field in which a name is edited, a notice, the question before closing and the text of the terminals. No document shows them, and the catalogue says so of the row whose name is being edited.
- The contrast of a border and the mark of the focus of the keyboard. The window has no node that takes the focus of the keyboard, and its one border separates regions.
- A site that shows the entries and the documents, lets people talk about them and has an agent change the configuration. It is no part of this repository. This unit makes what such a site reads: the catalogue, the documents and the command that writes them.
- The names of the tokens and of the components as names of the files of the user. They stay inside the default configuration until the look is chosen.
- A screen for settings, a menu item that opens the file of the configuration, and a tab that opens an agent in the folder of the configuration. All three are to be built, each in a unit of its own.

## Capabilities

### New Capabilities

- `design-tokens`: the tokens of the default configuration, their names, their values, what a colour of text stands on, and the checks of the tokens.
- `components`: the five components and the pattern of the window, their examples, and the checks that make a component ready.
- `catalog`: the file of the entries, its layers, the form and the standing of an entry, the entries that it holds, and the check of entries.

### Modified Capabilities

- `lisp`: the default window without a tab bar, the two forms that declare an example, `hanji draw`, and the check of the examples.

## Impact

- `configuration/`: `tokens.scm` takes the place of `looks.scm`, `components.scm` and `examples.scm` are added, and `window.scm`, `agent-list.scm` and `tab-bar.scm` read names.
- `catalog/catalog.json` is new, and a crate that reads it and holds the check of entries.
- `crates/hanji-app/src/configuration/`: the two forms, the tool `draw` with the writer of the document, and the check of the examples. Its tests get the checks of the tokens and of the components.
- A person who runs hanji without a configuration of their own sees no tab bar after this unit. A configuration of the user that places `(tab-bar)` in a part `:window` of its own keeps it. One that sets the part `:tab-bar` and no part `:window` loses it without a notice, as any part that the window does not place, until it places `(tab-bar)` in a window of its own.
