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

### A component rests on a spec: an entry, requirements of its own, and checks that make it ready

The design system is three specs. `catalog` holds the entries: each thing that the window is made of has a number, is written in the form of its layer, and names what it is made of by number. `components` holds, for each component, what it is made of in tokens, what it shows in each state, what a click on it runs and the name that it is read with, and the checks that run over the examples of every component. `design-tokens` holds the tokens, their values and their checks.

Reason: a list of components says that a row exists. It does not say which values the row reads, what may go into it, what a click on it means or how large it has to be, and nothing fails when the row stops keeping any of that. An entry with its checks does: the tokens that an entry names are compared with the tokens that change its examples, a slot refuses a component that takes an input which the slot does not allow, and a state that differs from the default one in colour alone fails. The form is the one that `disciplines/design/catalog.md` of Home gives, in which the other design system of the team is written, so that a person and a tool read both alike.

Rejected: a table of the components with what each takes and shows, and a catalogue in Markdown that a test compares with the configuration by names. It was the first form of this proposal. A sentence of such a catalogue is checked by nothing.

Cost: three specs and a file of entries for five components. The checks of the probe build each example once for each token.

### The components are derived from the scenarios of the window

The catalogue holds the service, the window as its one screen, and the three things that a person does in the agent list today: showing another tab, opening a tab and renaming a tab. They give the pattern of the window and five components: the row of the list, the mark of a state, the button, the agent list and the tab bar. A list to choose from, a field for a value, a search field and a notification are not written here: each gets an entry that stands as proposed in the unit of the feature that first uses it, and its code after that.

Reason: an entry of a catalogue is derived from the layer above it, and no scenario of hanji uses those four yet. A component without a use has no states to draw and no slot to be checked in.

Rejected: writing all components that the planned features name. Their inputs are not known before their screens are.

The tab bar is a component though the default window does not place it: it is code of the default configuration that a window of the user draws, and what the default configuration draws is in the catalogue.

### The catalogue is a JSON file, and a crate reads and checks it

`catalog/catalog.json` holds the entries. The crate `hanji-catalog` reads it into types that `serde` fills and holds the check of entries, which returns every fault, and the checks of the tokens and of the components, which build the examples through `hanji-app`. `hanji-catalog` depends on `hanji-app`, and `hanji-app` knows nothing of the catalogue, so the app that a person runs holds no code of it.

Reason: the entries are read by three kinds of reader: a person, an agent that changes a component, and a site that shows the design. JSON is read by each without hanji, and `serde_json` is in the workspace already. The check is a function that returns faults, so that a test gives it a faulty catalogue for each fault.

Rejected: forms of the Lisp that declare an entry. The app would load sentences that it never uses, and the language of the user would grow by forms that no user needs. Entries as values in Rust: a site and an agent would need a build of hanji to read them. TOML: one more dependency for nothing that JSON lacks here.

Cost: a number that names no entry is found by the check and not by the compiler.

### A token is named by its kind and its use, and a colour has one name for both appearances

`tokens.scm` holds one table of colours for each appearance under the same names, and one table of sizes. A name starts with the words of its kind, `color-text-`, `color-background-`, `color-border-`, `text-`, `size-`, `spacing-` and `radius-`, and goes on with its use, such as `spacing-row`. The tables hold written values and nothing that is computed.

Reason: a name by use stays true when the value changes, which the choice of the look will do. The kind in the name lets the check of the probe say what a token may change. One name with a value for each appearance keeps a file from naming an appearance. These are how the published systems that Home read name theirs (`domains/design-tokens/primer-and-astryx.md` of Home: the functional colours of Primer, the radii of Astryx named by use, one token for a role across modes).

Rejected: names by value, such as a size `12`. A change of the value makes the name false, and two uses that happen to share a value would share a name. A token that is computed from others, such as the width of a row from the width of the list: the check of the probe writes a `tokens.scm` with one value changed, which a table of written values allows, and the width of an example is a number of the example and no token.

Cost: two uses with the same value have two tokens.

### The probe changes one token at a time

For each token the check writes the three tables with that token alone changed, loads the default configuration with them, builds each example in both appearances, and compares the trees of nodes with those of the unchanged configuration, property by property. One run gives three checks: that each token changes something, that it changes only the properties of its kind, and that a pattern and a component name the tokens that change their examples.

Reason: which tokens a component reads cannot be read off its text, because a value passes through names and functions on its way to a node. The properties that change under a changed token say it whatever the way, and a property says more than a drawing: a padding and a width both move a node, and only the property tells which of the two a token was used for.

Rejected: a look in which every token differs at once. It shows that an example reads some token, and not which one.

Cost: 25 loads of the default configuration and 28 examples in two appearances for each, without a window and without a holder. The tokens of an entry hold those of the background that its example stands on, where the component draws none of its own.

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

The command builds the example, lays it out with `Plan::layout`, takes with `Plan::drawn_node` the nodes with the shapes that the app would draw for each, and writes each node and each shape as an element at its rectangle, with the styles inside the document.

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
- The list of a configuration that does not load prints the error of `hanji check` and no name.
- The body of a document has the default background of the terminal colours, which is what the window shows behind a node without a background. An example of the mark and of the button stands on the panel.
- A document shows a list from its first row. The move of the list to the row of the shown tab belongs to the app.
- The check builds a window example in both appearances, the light one first.
- The button has no background of its own, as `새 탭` had none in the tab bar.
- The row whose name is being edited has no example, and the entry of the row says so.
- The examples `창/연결 끊김` and "with the keys" of `창/서랍 열림` are not declared: the default parts read neither the connection nor the focus. `창/어두운 모습` is not declared either: `hanji draw --appearance dark` draws each example dark.

### Details that the second review of the scenarios settled

- The colours of the terminals are options of the user and no tokens, though two of them have the value of a token today.
- A text stands on the background under the pointer too, so a colour of text names `color-background-hover`.
- Each two examples of one entry differ in more than colour, and not each from the default one alone. No example is the default one.
- A target that a region which scrolls cuts counts by its whole box.
- A label without a letter is no name, also on a target that holds a text: the app takes the label of a node that has one and leaves out a node whose name is empty.
- The check of joined components has one pair for each slot of the catalogue that holds a component, compares the commands of the clicks too, and fails on a slot without a pair. This is what holds the code to the slots of the entries.
- The button has one width. Words that do not fit are cut, and the entry of the button says that its user gives it words that fit. A wider button comes as a token and a state of its own when a feature needs one.
- No two entries of the patterns and the components share a Korean name.
- A ready entry is made of ready entries alone.
- No component holds itself.
- Each default part is set to the function of an entry, and each example of a component calls the function of its component. A function inside a component has no entry.
- A pattern names its tokens as a component does.
- The lists of the catalogue hold the entries of the specs and no other. A unit that adds an entry changes the requirement that lists them.
- A shared rule is a statement of the catalogue. `R-7` to `R-10` are held by the checks of the specs `design-tokens` and `components`, `R-3` and `R-12` by requirements of the specs `window` and `tabs`, and `R-11` by `The product speaks Korean` of the spec `tabs`. Nothing checks `R-1` and `R-2`.

### Details that the building settled

- `size-drawer` is written in `tokens.scm` as the quoted form `'(percent 40)`, and `window.scm` makes the percentage from it. `percent` is a function of the nodes, which a file may not call while it is loaded. Rejected: the number 40, which hides the unit in the name, and `percent` while loading, for which the language would have to hold a percentage that no node carries.
- `hanji draw` and its list fail on a configuration that does not load: a file that is not read, a name that is not known, an error of the loading. The command has no view of a running app, so it builds no part to try the configuration, as the app does before a configuration comes into force.
- The name of an example does not begin with `-`. `hanji draw` reads a word that begins with `-` as an option.
- `load` in the function of an example fails when the file is loaded, because the loading reads which files a file loads before any function runs.
- The check of joined components compares the properties of the nodes, and not their places and their laid-out sizes: the region around a component differs from one example to the other. It asks a pair of a ready entry alone, since a proposed entry has no example.
- The check of more than colour compares the places and the sizes of the nodes, their texts, the weight of a text and the sign that turns. A label alone is no difference that a person sees.
- A target is a node with a command for a click.
- The probe changes a number and a percentage by 1 and a colour to its inverse.
- A terminal region of a document has the size that the layout gives it. The app cuts it to whole cells of its font, which the document does not have.
- The line heights of a document are those of the system font and of Menlo at one point, measured once and written as constants. The layout of the app takes them from the window program.
- The check of the tokens and the check of the components live in `hanji-catalog`, which builds the examples through `hanji-app`.

### Details that the third review of the scenarios settled

- A value of the look that a component takes from a number outside `tokens.scm`, or leaves to the default of the app, is a fault. The probe knows which values each token changes, so a value that none changes has no token. Rejected: reading the files for a number that a component takes from another file, which a name between the two hides. A written `:padding 0`, `:gap 0` or `:radius 0` is the default and is not seen by this check; the check of the files finds it in a file that builds nodes.
- Where a slot holds its component more than once, each further one has the sizes of the first. The states of a row differ in colours, texts and signs, so the sizes are what every row shares.
- The `use` of a token holds no number of an entry. Which entries read a token is in their `tokens`, and a text without points has nothing that the check of pointers reads.
- An example of a node may not call a place, as a part that is not `:window` may not.
- A sentence may point to an entry whose number its text does not write.

### Details that the reading of the built work settled

- A word of `hanji draw` that begins with `-` and is no option is a wrong call, which ends with 2.
- A label may differ from the words that its target shows, and no check compares the two. Each label of the default configuration holds the words that its target shows: the name of the tab, and for a row the name with the words of its state. A check of it comes with the first component whose label is written apart from its words.
- A document holds no child of a `scroll` that lies wholly past its edge, and nothing in a document scrolls. The rows past the edge are shown by the app alone.

### What the document does not show

The field in which a name is edited, a notice, the question before closing, and the text of the terminals. The first three are drawn by the app outside the trees of the parts, and the terminals are no part of the configuration. In a window example the two terminal regions are filled with the background of the terminal colours, also where the place has a `:background` of its own: the region stands for the screen of a terminal, which has the colours of the options.

### The screens that show the design are not in this repository

Reason: a site that shows a design to people is a product of its own, and one that shows entries of this form and a document which loads nothing exists outside this repository. What this unit owes it is the catalogue, a document for each example, and a command that lists the examples.

## The levels of the design

### Catalog

| Layer | Entries of this unit |
| --- | --- |
| Service | `G-1` hanji |
| Screen | `V-1` the window |
| Scenario | `S-1` showing another tab, `S-2` opening a tab, `S-3` renaming a tab |
| Pattern | `P-1` the frame of the window: the agent list at the left, the terminals beside it |
| Component | `C-1` the row of the list, `C-2` the mark of a state, `C-3` the button, `C-4` the agent list, `C-5` the tab bar |
| Shared rules | `R-1` to `R-12`: the inputs, the three meanings of an input, four rules of accessibility with their criteria of WCAG 2.2, the language, and that a new value moves nothing. |
| Token | The 9 colours of each appearance and the 16 sizes |

Joining: `J-1`. A slot names the meanings that it allows and a component those that it takes, and the check of entries refuses a component in a slot that does not allow them. The terminals are what the frame draws without a component, and the entry of the frame says where an input on them goes. The check of joined components compares a component in its place with its example.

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

The document is read in a browser. It has no script, its texts are text, a label of a node is its accessible name, and the colours of text reach 4.5 to 1 on the backgrounds of the list, which a requirement of the spec `design-tokens` now holds. The four rules of accessibility of the catalogue name their criteria of WCAG 2.2: 1.4.3, 1.4.1, 2.5.8 and 4.1.2.

### Code and architecture

| Question | Decision |
| --- | --- |
| Who owns each value and each rule? | `tokens.scm` owns each value of the look. A component owns how a row, a mark, a button, the list or the bar is drawn. The part `:window` owns where they stand. The catalogue owns what each is for and what may go into it, and `hanji-catalog` the form of an entry |
| Do dependencies point in the intended direction? | The files of the parts read the components, the components read the tokens, and `tokens.scm` reads nothing. `examples.scm` reads the components and the parts. The writer of the document reads shapes and knows nothing of the Lisp |
| Are external values kept apart from internal assumptions? | The name and the view of an example are checked when the form is loaded. A string of an example is escaped where it is written into the document. The catalogue is read once, into the types of `hanji-catalog`, and a file that does not fit them is a fault and no panic |
| How far does a failure reach? | An example that fails to build fails `hanji check` and `hanji draw` for that example. The app does not build it |

## How it is checked

- Each scenario of the delta `lisp` gets a test in `crates/hanji-app/tests`, beside the tests of the tools and of the default configuration. Each scenario of the delta `catalog` on the check of entries gets a test in `hanji-catalog`, with a faulty catalogue for each fault. The scenarios of `design-tokens` and of `components` are tests of `hanji-catalog` too, which build the examples.
- A check that fails on a faulty default configuration is tested with the files of the default configuration and one of them replaced by the text of the scenario.
- That the window looks as it did is held by the values of `The tokens have these values` and by the places and the sizes that the scenarios of the components give in points.
- The scenario `The pointer over a row` is carried out by a person or with a browser: the document is opened and the pointer moved over the row. The test of the document checks the style that the scenario rests on.
- `hanji format --check` and `hanji check` run on `configuration/`, and `lint-scheme.ts` on its files.

## Risks

- The rows scroll inside a column of the part now, and not as the root of the part. The reading of the list by VoiceOver and the move of the list to the row of the shown tab are specified for the list, and their tests run against the new tree.
- A reader of a document takes it for the app. "What the document does not show" lists what is missing, and the catalogue says it of the name that is being edited.

## Scenario review

One run searched the 18 requirements and 81 scenarios that the deltas `lisp` and `design-system` held then. It returned 131 clauses, 49 of them not shown or shown in part, and 13 behaviors. It read and ran nothing.

Ended: 2026-12-24T23:21:24Z

The delta `design-system` was then replaced by the deltas `design-tokens`, `components` and `catalog`, for a reason outside the review: the components have to rest on specs. A second run searched the 36 requirements and 83 scenarios of those three. It returned 192 clauses, 61 of them not shown or shown in part, and 15 behaviors. It read and ran nothing. The delta `lisp` was not searched again.

Ended: 2026-12-24T23:57:33Z

The building then changed sentences of eight requirements, for reasons outside the review, which "Details that the building settled" gives. A third run searched those eight: "A token is written once, in `tokens.scm`" of `design-tokens`, "A component in a slot is the component of its example" of `components`, "A sentence points to entries by their numbers" of `catalog`, and "Each kind of evaluation may call its own functions only", "An example is a node with a name that no window shows", "`hanji draw` writes an example as one document", "`hanji draw --list` lists the examples" and "A document shows what the app would draw" of `lisp`. It returned 77 clauses, 25 of them not shown or shown in part, and 6 behaviors.

Ended: 2026-12-25T01:39:24Z

The reading of the built work against the specs then changed a sentence of two requirements, which "Details that the reading of the built work settled" and the Decisions give. A fourth run searched those two: "Each target has a name" of `components` and "A document shows what the app would draw" of `lisp`. It returned 19 clauses, 4 of them shown in part, and 2 behaviors.

Ended: 2026-12-25T01:51:34Z

Cut:

- Split: "An example is a node with a name that no window shows" stated the form and also that the app builds no example. The second is the requirement "The app builds no example".
- Written: "The running app and a form that is wrong", for the sentence that the app loads the forms with their checks.
- Written: "A border around a node with round corners" and "The size of the document" under "A document shows what the app would draw".
- Before the second search, split: the delta `design-system` stated, in seven requirements, where a value is written, what three components show, their examples, the contrast and a catalogue in Markdown. Each of these is one requirement or more of the delta whose spec owns it: the values and the contrast in `design-tokens`, what a component is made of and shows in `components`, the entries in `catalog`.
- Before the second search, taken out: "The window keeps its look when the values get names". What the window looks like is stated by the values of "The tokens have these values" and by the sizes in the requirements of the components.
- Before the second search, taken out: "The catalogue lists each token, each component and each example", on a file of Markdown. The delta `catalog` holds what took its place.
- Before the second search, reworded: "Each token changes an example" also says that a token changes nothing but what its kind says.
- Before the second search, written: `radius-control` as a gap and `spacing-row` as a radius in "A token used for another kind".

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

The rows that the first run gave for the delta `design-system` went with that delta. What they found is held by the three deltas, and the second run searched it there.

Added from the second run, in `design-tokens`:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| Every token in `tokens.scm`, in three tables of written values, and the check on a file of a part and on the file of the examples | "Each value of a table is written there … and none is computed", "No other file of the default configuration holds a string that is a colour", "no call of a function of arithmetic" | "The default configuration as committed", "A file that builds nodes writes or computes a value", "A colour in another file", "A value that is computed in `tokens.scm`", "The file of the examples", "A value of `:grow`", "A name in one table of colours alone" |
| The colours of the terminals written beside a token of the same value | "the colours of the terminals are options … and no tokens" | "A colour in another file" |
| The form of a name, and which beginning belongs to which table | "In the tables of colours a name starts with …", "In the table of sizes it starts with …" | "A name of another form", "A name that starts otherwise" |
| A padding named `size-`, and a token of `color-border-` used for another kind | the table of the kinds and their properties | "A token used for another kind" |
| A fault of the probe in one appearance, and a colour changed in both | "in either appearance", "a colour in both tables of colours" | "A token used for another kind in the dark appearance alone", "A colour is changed in both appearances" |
| A text on a background under the pointer that its colour does not name | "on the `:hover-background` of each node around it that has one" | "A text on a background under the pointer that its colour does not name" |

In `components`:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| What `보이는 탭`, `긴 이름` and each mark show, the 64 tabs, the tab bar of three, the tabs of the window examples, the kind of each example, the panel under the list and the bar | the column of the sizes, "declared with `define-window-example`, and the others with `define-example`" | "The forms and the sizes of the examples", "The shown row and the long name", "Each mark", "The examples of the agent list", "The example of the tab bar", "The examples of the window", "An example without a background of its own stands on the panel" |
| Two states that are not the default one differ in colour alone, and a state in one appearance | "Each two examples of one entry differ in something other than colours", "in one of the appearances" | "Two other states that differ in colour alone", "A state that is told by colour in one appearance alone" |
| A target that is too narrow, and one that a region cuts | "a target that a region which scrolls cuts counts by its whole box" | "A target that is too low, and one that is too narrow", "A row that the list cuts" |
| A target with the label `""` | "a `:label` that holds a letter" | "A target without a name" |
| A list that writes rows of its own without the double click; the kinds of a difference; the four other pairs; the dark appearance; a component in a slot that the entry does not name | "the same commands for a click and a double click", "it fails on a slot of the catalogue that holds a component and has no pair" | "A list that draws its rows by itself", "Each other pair", "A difference in the dark appearance alone", "A slot without a pair" |
| A mark for a tab that is off or ended | "nothing for every other state" | "The states without a sign" |
| The children of a row centred, the padding and the centre of the button | | "A row of a tab that waits", "The button `새 탭`" |
| A button with words wider than its width | "whatever its words", "Words that do not fit are cut with an ellipsis" | "Words that do not fit" |
| A region that only cuts, the order of the rows, the words and the command of the button of the list | | "The rows scroll under the pointer", "A list with two tabs", "A list with more rows than fit" |
| The order, the words, the padding, the corners, the text, the backgrounds under the pointer and the centring of the tab bar | | "A bar with three tabs", "The clicks of the bar" |
| The side of the agent list | | "The window at 1,200 by 800 points" |

In `catalog`:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| The encoding, a key that is no list, the keys of each kind of entry, an object with a key too few or too many | "and no other, each a list of entries" | "Each key of each kind of entry", "A key that the table does not give", "A file that is no catalogue" |
| The fault of a number names its entry | "names the entry by its name and the number" | "Numbers of another form" |
| Two entries with one Korean name | "No two entries of the patterns and the components share a Korean name" | "Two entries with one Korean name" |
| A proposed component with an example or a token; a ready entry made of a proposed one | "A ready entry is made of ready entries alone" | "A proposed component with code", "A ready entry made of a proposed one" |
| Each field of what an entry is made of, for another list and for no entry; the field in the fault; a component that holds itself | "No component holds itself" | "A number of another layer", "A number without an entry", "A meaning that is no meaning", "A component that holds itself" |
| A text that speaks of an entry that its points leave out; each kind of sentence | "Each number of an entry that stands in the text is among its points" | "A number in a text that its points lack", "Each kind of sentence without a text" |
| A summary of more than one sentence | "which is one sentence and no list" | "A summary of two sentences" |
| Two entries with their functions exchanged; a new function that builds a part and that no entry names | "The form that declares each example of a component holds a call of the function of that component", "Each part that the default configuration sets is set to the function of an entry" | "Two entries with their functions exchanged", "A default part of a function that no entry names" |
| The order of the states, and a pattern that names an example of a node | "in the order in which the default configuration declares them" | "The states in another order", "An example of the wrong kind" |
| The pattern names no token | "The `tokens` of a ready pattern or component" | "The tokens of the button and of the frame", "A token that is named and not read, and one that is read and not named" |
| A component whose `takes` leave out what its slot holds; the code against the slots | "each meaning that a component in one of its slots takes is among them", "That the code puts into a slot what the entry says is checked by the check of joined components" | "A component that leaves out what its slot takes", and "Each other pair" of the spec `components` |
| A thirteenth entry or shared rule in the committed catalogue; the drawer; the text of `J-1`; the standing of the rules | "hold these entries and no other", "holds these rules and no other" | "The entries as committed", "What the faces and the joining rule say", "The shared rules as committed" |

Added from the third run:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| The light table that lacks a name, a computed colour, a value in the table of another kind, `tab-bar.scm`, each function of arithmetic, and the file and the line of three faults | "it names a name that one table of colours lacks" | "A name in one table of colours alone", "A value that is computed in `tokens.scm`", "A value in the table of another kind", "A file that builds nodes writes or computes a value", "The file of the examples" |
| A number that another file defines and a component takes, and a text without a size or a colour, which takes those of the app | The requirement "Each value of the look of a node comes from a token", for "The default configuration writes each value of the look of its nodes once" of the proposal | "A value of a node that no token gives", "Each value of the look as committed" |
| A difference in the light appearance alone, in the command for a click, in the radius and in the weight | "each value that the function of a node takes, the radius and the weight of a text among them" | "A difference in one appearance alone", "A list that draws its rows by itself" |
| A list whose first row is the row of the list and whose further rows are not | "each further one has the sizes of the first" | "A further row that is not the row of the list" |
| A pointer without an entry outside a face, a number of another list, a text of digits, a sentence without a key, a list for one sentence and one sentence for a list, a pointer that the text does not write | "fails on a sentence without `text` or without `points`", "on a list where one sentence is asked, on one sentence where a list is asked", "A sentence may point to an entry that its text speaks of without its number" | "A pointer without an entry", "A number in a text that its points lack", "Each kind of sentence without a text", "A sentence without one of its two keys", "A list where one sentence is asked, and the other way round", "A pointer that the text does not write" |
| The `use` of a token that speaks of an entry | "it holds no word of the form of the number of an entry" | "A number in the use of a token" |
| A place in an example of a node | "a call of `(tab-bar)`, `(agent-list)`, `(agent-terminal)` or `(drawer)` in it is an error of the kind `not-allowed-here`", for "in the part `:window` only" of the main spec | "An example of a node calls a place" |
| A name that is no string, a control character that is no line end, and the ends of the ranges | | "A name or a size outside its range", "A name and a size at the ends of their ranges" |
| `--appearance light` over a dark view, a request to the app, and a file outside the two folders | | "The appearance is given", "Nothing outside is touched", "Neither a holder nor an app runs" |
| A file that is not read, a loading that ends with an error, and a configuration whose example fails to build | | "The list of a configuration that does not load", "The list of a configuration whose example fails to build" |
| A child larger than its node, the background of the light appearance, and a terminal region that is not rounded | | "A child that is larger than its node", "A node without a background in the light appearance", "A terminal region that no whole cells fill" |

Added from the fourth run:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| A label that holds characters and no letter, and a text without a letter in a target without a label | | "A label or a text without a letter" |
| A drawer with a `:background` of its own, and the size of the drawer | | "A terminal with a background of its own", "The terminals of a window" |
| A document whose `scroll` moves under the wheel of the reader | "it holds no child that lies wholly past the edge of the `scroll`, so nothing in it scrolls" | "A list that is longer than its region" |

Asked:

- none. Each behavior of which nothing written spoke is a detail of a command, of a document or of a check, and the three entries "Details that the review of the scenarios settled", "Details that the second review of the scenarios settled" and "Details that the third review of the scenarios settled" of the Decisions hold what was settled for each.

Dropped:

- "What the default configuration sets does not count" for a value of the configuration: the default configuration declares none, so no scenario can name one.
- "The first state of a row of the table is the default one": the clause is gone, because each two examples of an entry are compared and none is the default one.
- "The default window does not place the tab bar" in the requirement of the tab bar: the sentence is gone there. The requirement "The default window has the agent list at the left" of the delta `lisp` holds it, with its scenario "The window without a configuration of the user".
- "the checks of the specs `components` and `design-tokens` run on its examples" and "A catalogue without a fault returns none": both sentences are gone. Those specs say which examples their checks run on, and "The catalogue as committed" shows the second.
- "each with a text that names the requirement of a spec that holds it": the clause is gone. A shared rule is a statement of the catalogue, and the Decisions say what holds each.
- "the keys … in this order": the order of the keys of the file is no longer required.

- From the third run, "the text of a `log-message` goes to the standard error output" in "`hanji draw` writes an example as one document": "The check and the drawing call the function" of "The app builds no example" shows it.
- From the fourth run, a target whose label is other words than those that it shows: "Details that the reading of the built work settled" allows it and says when a check of it comes.
- From the third run, a `window.scm` that holds `:grow 1`, against "The files that build nodes hold no colour and no number" of the proposal: the requirement allows it, and the sentence of the proposal says so now.

Not searched: the two requirements that the first sorting changed in the main spec, "Three parts describe the window" and "A configuration works when it loads and draws", the requirement "Each value of the look of a node comes from a token", which the third sorting wrote, and each sentence and scenario of the tables above.

## Domains read

`domains/lisp` (the file on hanji and the examples), `domains/design-tokens` (the file on Primer and Astryx) and `disciplines/design` (catalog, UI/UX, software design) of Home. The unit introduces HTML as an output of the repository; `domains/css` of Home was not read for it, because the document uses fixed rectangles and no rule of layout.
