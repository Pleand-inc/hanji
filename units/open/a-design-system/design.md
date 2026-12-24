# Design

## Context

The window is three parts of the default configuration (`configuration/window.scm`, `tab-bar.scm`, `agent-list.scm`). A part returns a tree of nodes. `crates/hanji-app/src/configuration` lays the tree out (`layout.rs`) and turns the laid-out nodes into shapes (`Plan::shapes` in `shapes.rs`), which the window program draws. The size of a node does not depend on its text (spec `lisp`), so the layout needs no font.

`configuration/looks.scm` names nine colours for each appearance. Sizes are numbers in the three files of the parts. A row of the agent list is the function `row-of` of `agent-list.scm`, and the button `새 탭` is a function of `tab-bar.scm`.

`hanji check` already builds each part with views that the user may not have yet (`awkward_views.rs`), without a window and without a holder.

## Decisions

### The default window shows the tabs once, in the agent list

The part `:window` of the default configuration places no `(tab-bar)`, and the button `새 탭` moves to the foot of the agent list.

Reason: a button of the tab bar showed the name of a tab, which its row of the list shows with the status, and the buttons shared the width of the window, so that each got narrower with every tab. The button `새 탭` was the one thing that the bar alone held.

Rejected: both the bar and the list, as before. The name of each tab stood twice.

Cost: the requirement `The default window has the agent list at the left` and its tests change. The default part `:tab-bar` stays, for a window of the user that places it, so nothing of the language goes.

### The design system comes before the features that need it

This unit names the values, writes the components that the window has, and makes each of them visible. Searching, notifications, the choice of a folder and the settings come after it, each with the components that it adds.

Reason: those features share a row, a button and a field, only the colours had names, and a screen that shows the design of hanji to people needs a list of things to show. hanji is an app for macOS and has no page that a browser opens.

Rejected: the features first, with each part written where it is first used. The sizes would stay numbers in each file, and the list of what to show would be put together afterwards.

Cost: no new feature in this unit.

### A component is written when a scenario of the window needs it

The unit writes three components: the row of the list, the mark of a state and the button. A list to choose from, a field for a value, a search field and a notification are not written here.

Reason: an entry of a catalogue is derived from the layer above it (`disciplines/design/catalog.md` of Home), and no screen of hanji uses those four yet. A component without a use has no states to draw and no check that joins it to a part.

Rejected: writing all components that the planned features name. Their inputs are not known before their screens are.

### A token is named by what it is for, and a colour has one name for both appearances

`tokens.scm` holds one table of colours for each appearance under the same names (`:text`, `:quiet`, `:panel`, `:shown`, `:hover`, `:edge`, `:blocked`, `:error`, `:done`), and one table of sizes whose names say the use: the height of a row, the width of the list, the padding of the list, the gap between the rows, the size of the name, the size of the small text, the radius of a row, the width of the mark, the width of the words of a state, the height and the width of the button, the share of the drawer. A token that follows from others, such as the width of a row, is computed in `tokens.scm`.

Reason: a name by use stays true when the value changes, which the choice of the look will do. One name with a value for each appearance keeps a file from naming an appearance. Both are how the published systems that Home read name theirs (`domains/design-tokens/primer-and-astryx.md` of Home: the functional colours of Primer, the radii of Astryx named by use, one token for a role across modes).

Rejected: names by value, such as a size `12`. A change of the value makes the name false, and two uses that happen to share a value would share a name.

Cost: two uses with the same value have two tokens.

### The tokens and the components stay inside the default configuration

A file of the user does not read them.

Reason: the spec `lisp` says that a function of the default configuration is no name of the user, and a name that the user reads cannot change without breaking their files. The names are still to be settled by the choice of the look.

Cost: a user who writes a part of their own writes their own values.

### An example is declared in the configuration, beside what it shows

`define-example` and `define-window-example` are forms of the Lisp. The examples of the default configuration are in `configuration/examples.scm`.

Reason: the example calls the component that the part calls, and a window example builds the part itself, so the picture cannot differ from the code that draws the window. `hanji check` builds each example, so one that no longer builds fails the check. A user gets the same for a part of their own.

Rejected: pictures taken from the running app. They need a window, a holder and agents in each state, and no check keeps them current. Examples written in Rust: they would stand apart from the component, and a configuration of the user would have none.

Cost: two names more in the language, and the files of the default configuration grow by the examples, which the app loads and never builds.

### The view of a window example is written as a table, with a value for each name that it leaves out

Reason: the view is one table in the spec `lisp`, so an example reads as the part reads it. The defaults keep an example to the names that it is about.

Rejected: the views of `hanji check`. They are the awkward ones, such as 64 tabs with a name of 1 KiB, and a person who looks at the design wants the ordinary ones too.

### `hanji draw` writes the shapes of the app as one HTML document

The command builds the example, lays it out with `Plan::layout`, takes the shapes of `Plan::shapes`, and writes each shape as an element at its rectangle, with the styles inside the document.

Reason: the place and the size of everything in the document are those that the app computes. A page that shows the document needs no file beside it, and the texts in it can be read, searched and pointed at.

Rejected: writing the tree as nested boxes and leaving the layout to the browser. That is a second layout that has to be kept equal to the first. A picture file: it needs the window program to draw it, shows no text to a reader, and has one size.

Cost: the glyphs are those of the browser, so the width of a text can differ from the app by the font. The rectangles do not.

### The list is asked for with `--list`, and a name is never taken for a folder

`hanji draw <name> [folder]` draws and `hanji draw --list [folder]` lists. A call without a name is a wrong call.

Reason: with a list that is asked for by leaving the name out, one word after the command could be a name or a folder, and the names of the default configuration hold a `/`.

### Details that the review of the scenarios settled

- A part `:tab-bar` of the user without a part `:window` of the user is not shown, without a notice. The sentence on a part that the window does not place holds for it. Refused: a notice, which no other part that is not placed gets.
- The name of an example holds no line end and no other control character, so that each line of the list is one name.
- The `:window` of a written view takes each of its three names by itself. Its width is from 480 and its height from 320 points, the least window of the app, to 10,000.
- The list of a configuration that does not work prints the error of `hanji check` and no name.
- The body of a document has the default background of the terminal colours, which is what the window shows behind a node without a background. An example of the mark and of the button stands on the panel.
- A document shows a list from its first row. The move of the list to the row of the shown tab belongs to the app.
- The check builds a window example in both appearances, the light one first.
- A file of the default configuration reads a token as it is and computes nothing from it. What follows from tokens is a token.
- Only the file of the components and that of the default tab bar call `text` and `turning-sign`.
- The default tab bar returns the tree that it returned. The button has no background of its own, as `새 탭` had none.
- The row whose name is being edited has no example, and the catalogue says so.
- An entry of the catalogue names the examples whose names begin with its own, and the window examples belong to the entry `창`.
- The examples `창/연결 끊김` and "with the keys" of `창/서랍 열림` are not declared: the default parts read neither the connection nor the focus.

### What the document does not show

The field in which a name is edited, a notice, the question before closing, and the text of the terminals. The first three are drawn by the app outside the trees of the parts, and the terminals are no part of the configuration. In a window example the two terminal regions are filled with the background of the terminal colours.

### The catalogue is a document, and a test compares it with the configuration

`docs/catalog.md` holds what code does not say: what a token is for, when a component is used and when not, how its text is written, what its user must keep. A test reads the names of the tokens and of the examples from both sides.

Reason: the faces on use, content and what the user must keep are judgments. The names are facts, and a fact that stands in two places needs a check.

### The screens that show the documents are not in this repository

Reason: a site that shows such documents to people is a product of its own, and one that shows a document which loads nothing exists outside this repository. What this unit owes it is such a document for each example, and a command that lists the examples.

## The levels of the design

### Catalog

| Layer | Entries of this unit |
| --- | --- |
| Screen | The window |
| Pattern | The agent list: the rows of the tabs and the button at its foot. The frame of the window: the list at the left, the terminals beside it |
| Component | The row of the list, the mark of a state, the button |
| Shared rules | Already in the specs: a key goes to one place, a new value moves nothing around it, the product speaks Korean, a status is not told by colour alone |
| Token | The colours of each appearance, and the sizes |

Joining: the row of the list holds the mark in a slot of a fixed width, so a row without a sign keeps the place of its name. The agent list allows running in its rows and its button. The check of joined parts is the scenario that compares a row in the list with the example of the row.

### Screen

| Question | Answer |
| --- | --- |
| Do the current state and the available actions match? | The row of the shown tab is marked by its background and its weight. `새 탭` is always in view |
| Does a change of state move only what the user asked to move? | The mark has its width with and without a sign, and the words of a state have their width with and without words, as before |
| Does the information shown help the action? | The list holds what a person chooses a tab by: the name and whether the agent waits |

### Layout

The list is one column over the height of the window: the rows, which scroll, and the button, which does not. The terminals take the rest of the width.

### Content

The one text that this unit places is `새 탭`, which it had. The names of the examples are Korean, as the product is, and say the component and the state.

### Web

The document is read in a browser. It has no script, its texts are text, a label of a node is its accessible name, and the colours of text reach 4.5 to 1 on the backgrounds of the list, which a requirement of the spec `design-system` now holds.

### Code and architecture

| Question | Decision |
| --- | --- |
| Who owns each value and each rule? | `tokens.scm` owns each value of the look. A component owns how a row, a mark or a button is drawn. The parts own where they stand |
| Do dependencies point in the intended direction? | The files of the parts read the components, the components read the tokens, and `tokens.scm` reads nothing. `examples.scm` reads the components and the parts. The writer of the document reads shapes and knows nothing of the Lisp |
| Are external values kept apart from internal assumptions? | The name and the view of an example are checked when the form is loaded. A string of an example is escaped where it is written into the document |
| How far does a failure reach? | An example that fails to build fails `hanji check` and `hanji draw` for that example. The app does not build it |

## How it is checked

- Each scenario of the two deltas gets a test in `crates/hanji-app/tests`, beside the tests of the tools and of the default configuration.
- The scenario `A row before and after` compares the shapes of the default agent list with those that the files of the base commit of the unit give for the same views, which the test holds as a recorded value.
- The scenario `The pointer over a row` is carried out by a person or with a browser: the document is opened and the pointer moved over the row. The test of the document checks the style that the scenario rests on.
- `hanji format --check` and `hanji check` run on `configuration/`, and `lint-scheme.ts` on its files.

## Risks

- The rows scroll inside a column of the part now, and not as the root of the part. The reading of the list by VoiceOver and the move of the list to the row of the shown tab are specified for the list, and their tests run against the new tree.
- A reader of a document takes it for the app. The catalogue says what the document does not show.

## Scenario review

One run searched the 18 requirements and 81 scenarios that the two deltas held then. It returned 131 clauses, 49 of them not shown or shown in part, and 13 behaviors. It read and ran nothing.

Ended: 2026-12-24T23:21:24Z

Cut:

- Split: "An example is a node with a name that no window shows" stated the form and also that the app builds no example. The second is the requirement "The app builds no example".
- Written: "The running app and a form that is wrong", for the sentence that the app loads the forms with their checks.
- Written: "A border around a node with round corners" and "The size of the document" under "A document shows what the app would draw".
- Reworded: "The files are read for written values" names `:grow`.
- Written: "The mark in a row is the mark of the example".
- Written: "The size of an example of the row", "Each mark" and "The button" under "Each state of a component has an example".
- Written: "The window with several tabs", "The dark window" and "The window with 64 tabs".
- Taken out: the example `창/연결 끊김`, which would show what `창/탭 여럿` shows.
- Reworded: `창/탭 64개` shows its first tab.

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| A part `:tab-bar` of the user without a part `:window`, of which nothing was said, and two scenarios of the main spec that took the default window to show the bar | "a part that it does not place is not shown", with the sentence added to "Three parts describe the window" | "The user writes a tab bar and no window", and the reworded "The user writes the agent list alone", "The user writes a tab bar that reads the view" and "A part that would fail with another view" |
| The function of an example is called as a part is built, shown for two functions | | "The function of an example calls what a part may not", "… what a part may" |
| What the default configuration sets does not count, for an example and a name | | "The user declares an example that the default configuration declares" |
| The range of both sizes of an example, and a missing `:width` | | "A name or a size outside its range", "An example without one of its sizes" |
| An example returns one node, laid out in its rectangle | "Another value is an error of the kind `type`", "so that it fills the rectangle" | "An example returns something else", "The node fills the rectangle" |
| A name of an example with a line end | "none of them a line end or another control character" | "A name or a size outside its range" |
| The app calls the function of no example, and the two commands build them | | "The running app does not call the function", "The check and the drawing call the function" |
| A window example builds the parts of the user | "with the parts that it places, those of the user where the user sets them" | "The parts of the user are the ones that are built" |
| The names that a view gives and leaves out, shown for some | | "Each name that the view gives reaches the parts", "Each name that the view leaves out" |
| A value that a name does not allow, shown for three | | "A value that its name does not allow", "Two tabs of one number, and a shown tab that is not there" |
| A `:window` with one size, and a size outside any range | "any of `:width`, from 480 to 10,000 points, `:height`, from 320 to 10,000 points, and `:focused`", "each by itself" | "A window with one of its sizes", "A value that its name does not allow" |
| The folder of `hanji draw`, and a word that is a name and a folder | "A call without a name is a wrong call", `--list` | "No folder is given", "An example is drawn", "A wrong call" |
| The appearance without and with `--appearance` | | "No appearance is given", "The appearance is given" |
| What the command does not touch, shown for the app and the folder | | "Nothing outside is touched" |
| The place of an example of the user in the list | | "An example of the user in the place of a default one" |
| The list of a configuration that does not load | "When the configuration does not work, the command prints the error" | "The list of a configuration that does not load" |
| Each line of the list is a name | "Each line is a name that `hanji draw <name>` takes" | "Each line is drawn" |
| The borders of three sides | | "A border of one side" |
| The drawer and the light appearance of the terminal regions | | "The terminals of a window" |
| A node without a background on the page of the browser | "the `:background` of the terminal colours of the appearance" | "A node without a background in the dark appearance" |
| A list that the app would move to the shown row | "A `scroll` shows its children from the first" | "A list that is longer than its region" |
| UTF-8, a picture drawn in the document, a family with markup, the string of a label | "says so in itself", "no frame", "never becomes markup or a rule of a style" | "The document says its encoding", "A document is read for what it loads", "A family with markup", "A string with markup" |
| The appearances of the check, their order, the order of the errors, the length of a string | "in the light and then in the dark appearance, an example of the window too", "after those of the parts" | "An example that fails in both appearances", "A window example in the appearance that its view does not give", "A part and an example fail", "An example over a limit of a tree" |
| A value that another file defines or computes | "no other file writes such a value, defines one, or computes one", "is computed there" | "The files are read for written values", "A token that follows from others" |
| One name of a colour for both appearances, shown for the panel | | "A colour in each appearance" |
| The list itself and the terminal regions before and after | | "The list and its rows before and after" |
| The default tab bar after the unit | "The default part `:tab-bar` returns the tree that it returned before" | "The default tab bar before and after" |
| What a row, a mark and a button show, compared with their examples alone | | "A row of a tab that waits", "The four signs differ", "A button with other words" |
| Each component is written in one place | "the only ones of the default configuration that call `text` or `turning-sign`" | "The files are read for texts" |
| The buttons of the tabs in the bar | "are written in that part and are no component" | The sentence |
| The size of each example of the row | | "The size of an example of the row" |
| The row whose name is being edited | "has no example" | "The row that is being renamed" |
| The tabs of `창/서랍 열림`, of `창/좁은 창` and of `창/탭 64개` | | "The window with an open drawer", "The narrow window", "The window with 64 tabs" |
| What a token is for, the entries of the patterns, which entry names an example | "An entry names the examples whose names begin with its own" | "What a token is for", "The entries of the patterns", "The catalogue against the configuration" |

Asked:

- none. Each behavior of which nothing written spoke is a detail of a command or of a document, and the entry "Details that the review of the scenarios settled" of the Decisions holds what was settled for each.

Dropped:

- "What the default configuration sets does not count" for a value of the configuration: the default configuration declares none, so no scenario can name one.
- "A click shows the tab and a double click renames it": the sentence now points to the spec `tabs`, whose scenarios "A click on a row shows its tab" and "A person renames a tab in its row" show it.
- "a file reads it through the appearance of the view" and "and holds the button `새 탭`": both clauses are gone. The first said nothing that "The list and its rows before and after" does not hold in each appearance, and the second is a sentence of the spec `lisp`.
- "with the keys" of `창/서랍 열림`: taken out of the table, because the default parts do not read the focus.

Not searched: the two requirements that this sorting changed in the main spec, "Three parts describe the window" and "A configuration works when it loads and draws", and each sentence and scenario of the table above.

## Domains read

`domains/lisp` (the file on hanji and the examples), `domains/design-tokens` (the file on Primer and Astryx) and `disciplines/design` (catalog, UI/UX, software design) of Home. The unit introduces HTML as an output of the repository; `domains/css` of Home was not read for it, because the document uses fixed rectangles and no rule of layout.
