# Design: colours of bold, cursor and selected text, and a maximised start

## Context

`hanji-app` decides each colour of a terminal. `Painter::colors_of` (`crates/hanji-app/src/drawing/cells.rs`) gives a cell the colours of its text and of its ground from its look, and `letter_in_a_block` (`drawing/terminal.rs`) the colour of the letter in a filled block cursor. The two window programs get a picture whose items have their colours already. So the four settings of colour are built once, and hold on macOS on both processors and on Windows without a change of a window program.

What is drawn today:

| What | Its colour today |
| --- | --- |
| Bold text | That of the same text without bold |
| The letter in a filled block cursor | The colour of its text or that of its ground, whichever is farther from the colour of the cursor |
| Selected text | Its own colour, on the colour of the selection |

The window is another matter. Both window programs show it before they know anything of the configuration, which `hanji-app` reads. On macOS `Desk.open` (`swift/hanji/Sources/Desk.swift`) shows the window with a content of 1200 by 800 points and then starts `hanji-app`. On Windows `serve_the_window` (`crates/hanji-window/src/windows.rs`) starts `hanji-app`, and shows the window without waiting for it.

## The names

| Setting | In a line | In Scheme | In the settings |
| --- | --- | --- | --- |
| Bold text without a colour | `terminal-bold` | `:bold` | |
| The character under the cursor | `terminal-cursor-text` | `:cursor-text` | |
| Selected text | `terminal-selection-text` | `:selection-text` | |
| Bold text in the bright named colour | `bright-bold` | `:bright-bold` | `굵은 글자 밝게` |
| A maximised start | `start-maximised` | `:start-maximised` | `시작할 때 최대화` |

Dropped:

| Name | Why not |
| --- | --- |
| `terminal-bold-text` | `terminal-bold` can be read in no other way, and the shorter name is enough |
| `terminal-cursor-foreground`, `terminal-selected-text` | The new names start with `terminal-cursor` and `terminal-selection`, the names of the ground that each colour stands on, and end with one word for both |
| `terminal-bold-bright` | Each name with `terminal-` takes one colour or two, and this setting takes `on` or `off` |
| `bold-is-bright` | The other options with `on` and `off`, such as `cursor-blink`, name a thing and are no sentence |
| `maximised`, `window-maximised` | They would say that the window is maximised now. `start-` is the word of `start-agents`, which also says what happens at a start |

## Where each setting goes

| Place | The three colours | The two options | Reason |
| --- | --- | --- | --- |
| `hanjirc` | Yes | Yes | A line sets each option and each colour of the terminals |
| A look | Yes | No | A look holds colours of the terminals and tokens, and a `set` of an option is `not-allowed-here` there |
| `set-options!` in Scheme | Yes, in the two tables of the colours | Yes | The lines name what the Lisp has |
| `hanji lines` | Yes, with `off` | Yes, with `off` | It prints each thing that a line may set |
| `hanji check` | Yes | Yes | It reads the lines and the forms by the same way as the app |
| The settings | No | Yes | They hold a row for each option whose value is one of a few, and say that the colours are written in a file |
| `settings.scm` | No | Yes | It holds what was chosen in the settings |
| `catalog/catalog.json` | No | No | Its entry of the settings names no row, and the two rows are made of the components that exist. The values of the examples, in `configuration/example-values.scm`, get the two options |
| The tokens | No | No | A token gives a value to what is drawn outside the terminals |
| The colours that `hanji-app` tells the holder | No | No | The holder answers a program that asks for the colour of the text or of the background, and neither changes |

## Decisions

### No colour is `off` in a line and `#f` in Scheme

`TerminalColors` (`crates/hanji-configuration/src/options.rs`) can say that a table leaves an entry out, which means the colour of the default configuration. `Colors` (`terminal/colors.rs`), with which the terminals are drawn, holds a colour in each place and cannot say that there is none. The three new places of `Colors` hold a colour or none. In a table an entry can be left out, be `#f`, or be a colour.

Reason: a person needs a word for none, to take away in `hanjirc` a colour that a look sets. `new-tab-resume-command` has that word already: `off` in a line, and `#f` in Scheme. `hanji lines` can then print the three names, and that output is where a person finds them.

Rejected: no word for none, and no line in `hanji lines`, as for the families of a font on Windows. The three names would be missing in the list of what a line may set. Rejected: a default colour that equals the colour of today. The character under the cursor and selected text have no one colour today: it depends on the cell.

### `off` can stand in either of two places

`set terminal-selection-text off #fefefe` gives the dark appearance a colour and the light one none.

Reason: the two values of a line are the two appearances, and in Scheme one table can hold the entry without the other.

### The colour for bold text takes the place of the default text

`Painter::colors_of` takes it where a cell is bold and its text has the default colour, before the ground and the text of a reversed cell are exchanged and before a faint text is made paler.

Reason: the ground of reversed text is the colour of its text, and faint text is paler than the text that is not. Both hold of today's drawing, and hold on when the colour is found first.

### `bright-bold` changes the number of the named colour

It changes the colour of a bold cell whose text has one of the numbers 0 to 7 of the palette, at the same place in `colors_of`. The colours of the ground and of the underline are not looked at.

A program can name the colour 1 with `CSI 31 m` and with `CSI 38;5;1 m`. The rows that the app gets hold the same number for both, and the spec `window` calls both a named colour, so the option holds for both.

### What takes its colour from bold text follows the bright colour

The underline without a colour of its own, the lines through and above the text, the paler look of faint text and the ground of reversed text take the bright colour, as they take the colour for bold text.

Reason: what takes its colour from the text goes on following the text, so that a line and its letter have one colour.

### The colour of the character belongs to the filled block alone

The other three forms of the cursor leave the letter free, and `cursor_items` draws no letter for them today.

Reason: a bar stands beside the letter. A letter that changed its colour with a bar would have the colour that was chosen for the ground of the block, without that ground.

Where a filled block stands on a selected letter, the letter has the colour of the cursor. That is the order of today: the block covers the selection, and the letter in it is drawn without the selection.

### Selected text has one colour, and faint text there stays paler

The colour takes the place of the colour that the program gave, for each selected cell. Faint text is then made paler against the colour of the selection, as today.

Reason: the setting is there so that a selection can be read whatever a program wrote, and the spec `window` promises that faint text can be told from text that is not. An underline with a colour of its own keeps it.

### A line has the colour of its letter in a selection, and a filled block covers it

The lines through and above a character, and an underline without a colour of its own, have the colour that the character has in a selection.

Reason: what takes its colour from the text goes on following the text, so that a line and its letter have one colour.

Under a filled block no line is drawn. By a reading of `ShownTerminal::items`, of `letter_in_a_block` and of the painters of both window programs, a filled block is drawn over the lines of its character today, and the character alone is drawn again on it. That stays.

Reason: without the five settings the terminals are drawn as before. Rejected: drawing the lines again on the block in the colour of the character, which would change the cursor of a person who sets nothing.

### The colour for bold text and the bright colours hold side by side

With both set, bold text without a colour of the program has the colour for bold text, and bold text in a named colour 0 to 7 the bright one. Neither changes what the other does.

Reason: the two speak of different text, so a person who sets both gets both. Rejected: the colour for bold text for each bold character. A program that writes a bold red word would lose the red, and `bright-bold` would do nothing as soon as the colour is set.

### What stands on the colour of a selection in a terminal has the colour for selected text

The current match of a search stands on the colour of a selection, as the spec `finding` says, and its characters have the colour for selected text too. `is_selected` in `cells.rs` is one case for both today.

Reason: the colour was chosen to be read on the colour of a selection. A match that kept the colour of the program on that ground could be the one text there that is hard to read.

### A text field of hanji keeps its own colours

The selected part of a text field, such as the name of a tab or the text of the find bar, keeps the colour of its text.

Reason: the setting is a colour of the terminals, and the text of a field has a token of its own. Another answer would add a colour to the field in the picture (`pipe/picture.rs`) and to both window programs for a text that no program writes.

What it accepts: the selected part of a field stands on the colour of the selection of the terminals, as before this unit, and a person who sets that colour sets it for the fields too.

### A person's colours are used as they are

hanji does not look whether the character can be read on the cursor, or selected text on the selection. The requirement that a character can be read in a cursor holds while no colour is set for it.

Reason: the same is so of the text and the background today. A colour that hanji changed in silence would be one that the person did not choose.

### The app orders the window to open, and the window is shown on that order

When the first configuration of a run comes into force, `hanji-app` sends one new order (`crates/hanji-configuration/src/pipe/order.rs`), which says whether the window fills its screen. `Effect::CameIntoForce` in `crates/hanji-app/src/session/acting.rs` is that moment, and `has_a_configuration` says whether it is the first. It needs no window that is shown. The window programs show the window on this order. The order is sent once in a run, so a configuration that comes later changes nothing of the window.

Reason: the window is to fill the screen from the first moment that it is seen, and `hanji-app` alone reads the configuration, whose options can be computed in Scheme.

Rejected: showing the window at once and making it larger on an order. The person would see a window of 1200 by 800 points that jumps at each start. Rejected: a window program that reads `hanjirc` by itself. It would miss `init.scm`, `settings.scm` and the copy of the last configuration that worked, and two programs would own one rule.

What it accepts: each window is seen later, by the start of `hanji-app` and its reading of the configuration. `hanji-app lines` of version 0.3.0, which starts the program and reads the default configuration, took 0.01 s or less in each of six runs on a Mac. The time with a configuration of a person was not measured. The reading of the configuration ends at the limits of the spec `lisp`.

When no `hanji-app` stands in its place, the window program shows the window at once with the reason, at the size of a start without the option. An order to show the window that comes before the opening is met by the opening.

### On macOS the window is zoomed

`Desk` holds the frame of the window to its screen, zooms the window when macOS does not take it for zoomed after that, and then shows it. A trial on a Mac with Apple silicon and macOS 26.7.3, on a screen of 1024 by 768 points, showed what this rests on: a zoom before the first showing gives a window of 600 by 400 points the room of the screen before it is seen, and a second zoom gives back its size and its place. A window of 1200 by 800 points that is zoomed as it was made keeps a size to go back to that reaches past the screen. Held to the screen first, it fills the room, and macOS takes it for zoomed, so a zoom would make it smaller.

Reason: this is what the button and the menu of macOS do, so the person ends it in the way that they know. Rejected: setting the frame alone. macOS would hold no size to go back to.

`hanji-app` was told the size of 1200 by 800 points before the order, so the first tab can start with the room of that size and be told the larger one right after. The requirements on the room of a terminal hold for that change.

### On Windows the opening order has a channel of its own

The window program hears the orders when Windows asks it to paint, and twice a second. A window that is not shown is not asked to paint, so the order could wait half a second. The thread that reads the orders (`crates/hanji-window/src/windows/app_program.rs`) hands the opening order over on a channel of its own, and `serve_the_window` waits on it before it shows the window and begins to take messages. The channel ends when `hanji-app` ends, so the wait ends too.

The window is maximised by the show command of Windows for that. For a start that was asked to be minimised, `SetWindowPlacement` with `WPF_RESTORETOMAXIMIZED` keeps the window minimised and has it maximised when it is restored. The version of `winsafe` that the program uses has both as safe functions, and `GetStartupInfo`, which says what the start asked for.

Reason: the crate holds no `unsafe`, and posting a message to the window is unsafe in `winsafe`. Rejected: a faster timer until the window is shown, which asks again and again for what a channel tells once.

### A window that leaves the zoom has the size of a start without the option

On macOS the window has that size when the person ends the zoom that it started with, and on Windows when they restore the window that started maximised. Where the screen has no room for 1200 by 800 points, a start fills the room of the screen with the option on and off alike, and the window is that of a start with the option off in what a zoom does to it too: in the trial a zoom by the person gave 1004 by 654 points after each.

Reason: one rule gives the size of an unzoomed window, whatever the option says.

### The two rows of the settings stand beside their neighbours

`시작할 때 최대화` stands after `에이전트 시작`, and `굵은 글자 밝게` after `글자 크기`. The options have the same places in the table of `set-options!`, because `settings.scm` holds its options in the order of the settings. A choice in the first row is seen at the next start, which its name says.

With 14 rows the settings take 726 of the 800 points of their example, by the places that the spec `components` gives, so each row is whole.

## Scenario review

One run searched the 19 requirements of the six deltas, which held 118 scenarios. It returned 123 clauses, 15 of them not shown in whole or in part, and 9 behaviors.

Ended: 2026-12-29T10:10:59Z

Cut:

- `window`, "Selected text has the colour for it": reworded. The sentence now says that the characters of the current match of a search have the colour too, and that the selected part of a text field of the app keeps its colour. The delta held no sentence on either, and both stand on the colour of a selection.
- `window`, "Selected text has the colour for it", scenario "The current match of a search": written, for the new clause on the match.
- `window`, "Selected text has the colour for it", scenario "A selection in a text field of the app": written, for the new clause on the field.
- The other requirements of the six deltas were read by their sentences (the added ones) and by the names of their scenarios (the modified ones), and nothing of them was cut.

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| `window`: without a colour, the character under the cursor has the colour of its text where that differs more from the cursor than the background does | | "The text differs more from the cursor than the background does" |
| `window`: the current match of a search keeps its colour without a colour for selected text | | "The description gives no colour for selected text" names it |
| `window`: the option is turned off while the window is zoomed | | "The option changes while the app runs" names it |
| `windows`: the option is turned off while the window is maximised | | "The option changes while hanji runs" names it |
| `settings`: the commands of a new tab and the colours are written in a file, and have no row | | "The rows without a configuration of the user" says that the settings hold no other row |
| `lisp`: `#f` for the three colours in `:dark-colors` | | "`#f` for each of the three" names both tables |
| `lisp`: a table that leaves one of the three colours out has none | | "One of the three alone" |
| `lisp`: `:start-maximised` and `:bright-bold` take `#t` and `#f` and are `#f` in the default configuration, and the table of the colours takes `:bold`, `:cursor-text` and `:selection-text` | | "The maximised start and the bright bold text are on", "The maximised start and the bright bold text are off", and "The look of the terminals", which names the three entries |
| `lisp`: last digits other than `ff` in `:light-colors`, and last digits `ff` | | "A colour of a terminal that is not opaque" names both |
| `lines`: `"off"` in quotes is the program of the resume command | | "`off` in quotes as the resume command" |
| `lines`: `off` for `terminal-cursor-text`, and the fault of a word that is no colour for `terminal-selection-text` | | "`off` takes away the colour that a look sets" and "A word that is neither a colour nor `off`" name each of the three colours |
| `window`: hidden text under the cursor can be read | The main spec `window` draws hidden text without a glyph. The requirement now says "Hidden text stays hidden under the cursor" | "The cursor stands on hidden text" |
| `window`: hidden text in a selection can be read | The same sentence of the main spec. The requirement now says "and hidden text stays hidden" | "Hidden text in a selection" |
| `window`: with the option off, the window is shown before `hanji-app` has read the configuration | The proposal: "The window is shown once `hanji-app` has read the configuration, and no longer before that". The requirement now says it for the option on and off | "The configuration takes a while to read" |
| `windows`: the same on Windows | The same sentence of the proposal. The requirement on the first size of the window now says it for the option on and off | "The configuration takes a while to read" |

Asked: none

Decided by the lead session:

- `window`: the lines and the ground of reversed bold text stay in the named colour 0 to 7. Decided in "What takes its colour from bold text follows the bright colour".
- `window`: the line of an underlined or struck out letter under a filled block. Decided in "A line has the colour of its letter in a selection, and a filled block covers it": the block covers the line, as before the unit.
- `window`: the line of an underlined or struck out selected word keeps its earlier colour. Decided in the same section.
- `window`: the size of the window when the zoom ends on a screen without room for 1200 by 800 points. Decided in "A window that leaves the zoom has the size of a start without the option".
- `windows`: the restored window is larger than the display. Decided in the same section.

Dropped: none

Not searched: the scenarios, the names in scenarios and the sentences that the list `Added:` names, and the sentences and the scenarios that hold the five decisions of the lead session.

A second run searched the requirement "The window fills its screen at the start when the option asks for it" of `window` alone, after the trial on macOS changed two of its sentences and one scenario. It returned 14 clauses, 4 of them not shown (1 in part), and 2 behaviors.

Ended: 2026-12-29T10:57:43Z

Added by the second run:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| "macOS takes it for zoomed, and a zoom by the person makes it smaller" | The clause itself | "The zoom ends on a screen without room for that size", which now asks for a smaller window after each zoom |
| "Whether the option is on or off, the window is not shown before `hanji-app` has read the configuration", with the option on | The clause itself | "The configuration takes a while to read", which now names both |
| "A window whose bundle lacks `hanji-app` waits for nothing" and what it shows | The clauses themselves | "The bundle lacks hanji-app" |
| A `hanji-app` that is there and cannot be started leaves `hanji` without a window and without a message | The requirement, which now takes it as a bundle that lacks `hanji-app`; one that started and ended ends `hanji`, as the main spec says of the two programs | "hanji-app ends before it has read the configuration" |
| A window that was closed with the option off opens again with 1200 by 800 points | The requirement, which now says that a window that is opened again in the same run has the size that it had | "The window is closed and opened again", which now names both |

Not searched by a third run: the sentences and the two scenarios that the second sorting added.

## The questions of the design levels

| Level | Question | Answer | Where it is checked |
| --- | --- | --- | --- |
| Code | Is each responsibility clear? | `Painter::colors_of` alone finds the colours of a cell, and `letter_in_a_block` that of the letter in the cursor. The window programs learn no rule on colours | `window`: "What takes its colour from the text", "The cursor stands in a selection" |
| Code | Are external values kept apart from internal assumptions? | A word that is neither a colour nor `off` is left out with its place, and `off` for a colour that is always there is refused | `lines`: "A word that is neither a colour nor `off`", "`off` for a colour that the terminals always have" |
| Code | Does success also hold on the combined path? | A line goes through the reading of the configuration to the drawn cell, and the option through the order to the shown window | `lines`: "Bold text, the character under the cursor and selected text"; `window` and `windows`: "The option is on" |
| Architecture | Who owns the data and the rules? | `hanji-app` owns the option and says once how the window opens. The window program owns how a window is zoomed or maximised | `window`: "The option changes while the app runs"; `windows`: "The option changes while hanji runs" |
| Architecture | What is compatible? | A configuration without the five is drawn as before. The programs of one build speak the new order; they are shipped together. A line with a new name is left out by an earlier version, and the rest of the file is applied. A Scheme file with a new name is refused whole by an earlier version | `window`: "The description gives no colour for bold text", "The description gives no colour for the character", "The description gives no colour for selected text", "The option is off" |
| Architecture | How far does a failure reach? | A configuration that does not work gives way to the copy or to the default one, whose option then says how the window opens. A missing `hanji-app` is told in a window that is shown at once | `windows`: "A missing app", which stands already. The scenario of the spec `window` on a window without `hanji-app` shows it for macOS |
| Screen | Do the current state and the available actions match? | A row whose option a file sets offers nothing and names the file, as each other row | `settings`: "The rows without a configuration of the user", "Each value of each row is chosen" |
| Content | Are the words those of the user? | `최대화` is the word of Windows for such a window, and a person on macOS reads it as well. `켬` and `끔` are the words of the other switches | `settings`: "The rows without a configuration of the user" |
| Catalog | Which entries change? | None. The spec `components` counts two rows more in the examples of the settings | `components`: "The examples of the settings" |

## Risks

- A person who sets `terminal-selection-text` loses the colours of a program in what they select. The setting does that by its meaning.
- When `hanji-app` hangs before its first configuration is in force, no window is seen, where an empty one was seen before.
- The tests of both window programs that wait for a shown window have to send the opening order.

## Not verified

| What is not known | What shows it |
| --- | --- |
| The zoom at the start in the window program of macOS itself, on a screen with room for 1200 by 800 points. The trial ran a program of its own on a screen of 1024 by 768 points, and no workflow runs the tests of `swift/hanji` | The tests of `swift/hanji/Tests/OpeningTests.swift`, run by a person on a Mac, and a look at the built app |
| Whether Windows takes the command to maximise at the first showing of a window when the start names a way to show it, and whether a window that was started minimised is maximised when it is opened from the taskbar, on a PC with a person and not on a computer of GitHub alone | The seven tests of `crates/hanji-window/tests/program_on_windows/starting_maximised.rs` passed on a computer of GitHub with Windows Server 2025. A look on a PC with Windows 11 shows the rest |
| How much later the window is seen with a configuration of a person, and on Windows | A measurement of the start before and after, with the built programs |
| How the two rows and the four settings of colour look | A look at the built app on macOS and on Windows |

## Domains read

`disciplines/design` of the notes of the team that are kept outside this repository: the levels, software design, UI/UX, content and catalog. No domain was read for this design. What is said of AppKit and of Windows is known from their documentation without a look at it for this design, and the trials of the table above check it.
