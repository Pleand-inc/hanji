# Design: the look of the controls and of the settings

## Context

The default configuration (`configuration/*.scm`) builds the button, the choice, the row of a setting and the settings as trees of nodes. What it can say of a text ends at the box of the text:

| Step | File | What it knows of a text |
| --- | --- | --- |
| The property is read | `crates/hanji-configuration/src/offers/building.rs`, `src/sheet.rs`, `src/tree.rs` | Its size, weight, font and colour |
| The box is given | `src/layout.rs` | No width of the words: a text has none of its own |
| The shape is made | `src/shapes.rs` | `Shape::Text`, with the box, the look, the colour and the words |
| The shape becomes an item of the picture | `src/drawn_shape.rs`, `src/pipe/picture.rs` | `Item::Label` with the same |
| The item is drawn on macOS | `swift/hanji/Sources/Picture.swift`, `Painter.swift` | The width of the words, for the first time. `draw(_ label:)` begins at the left edge of the box |
| The item is drawn on Windows | `crates/hanji-window/src/orders/pictures.rs`, `src/windows/painter.rs`, `src/windows/faces.rs` | The same, with a `TextFormat` |
| The document is written | `src/document.rs` | The browser knows the width |

So words can be centred only by the three places that draw them. A column around the text with `:align :center` centres the box of the text and not the words in it.

`size-control` and `size-button` are read by the button and the choice (`configuration/components.scm`). `size-control` is read by the tabs of the tab bar (`tab-bar.scm`) and by the box of the find bar (`find-bar.scm`) as well.

The function of the button is used by the agent list (`새 탭`, `열기`), by the tab bar (`새 탭`) and by the settings (`닫기` and the buttons of the rows). The find bar holds no button. The notices, the window without a holder and the panel of the other devices are drawn by `crates/hanji-app/src/block.rs`, `without_a_holder.rs` and `others/panel.rs`, outside the tree of a part, and are not this button.

## The names

| Thing | Name | Family |
| --- | --- | --- |
| Where words stand in their box | `:text-align`, with `:start` and `:center` | The values are two of those of `:align` |
| The surface of a group | `color-background-raised` | `color-background-panel`, `-shown`, `-hover`: a word for where or when the background is seen |
| The gap between two groups | `spacing-groups` | `spacing-rows` and `spacing-lines`: the plural is what stands apart |
| The padding of the frame of the choices | `spacing-track` | `spacing-control`, `spacing-bar`: the singular is what holds the padding. The track is what the chosen piece moves along |
| The width of a choice | `size-choice` | `size-button`, the width of a button |
| The corners of a choice | `radius-choice` | `radius-control` |
| The corners of a group | `radius-group` | `radius-control` |
| The function of the frame | `frame-of-choices` | `row-of-setting`, `mark-of` |
| The function of a group | `group-of-settings` | `head-of-settings` |
| The list of the groups | `settings-in-groups` | `settings-in-order` |

Dropped:

| Name | Why not |
| --- | --- |
| `:align` on a text | On a row and on a column it says where the children stand across the direction. One name would say two things |
| `:justify`, `:words` | The first names the spreading of words over a line. The second says no place |
| `:middle` for `:center` | `:align` has `:center` for the same place |
| `color-background-group` | The name would tie the surface to the settings, and another part that is raised would need a second token of the same colour |
| `spacing-group` | `spacing-row` is the padding of a row and `spacing-rows` the gap between rows, so this name would promise the padding of a group |
| `size-button-small` | A choice is a component of its own and no smaller form of the button |
| `in-the-middle`, `height-in-a-track` | The property takes the place of the first, and the layout that of the second |

## Decisions

### The place of the words is a property of the text

`:text-align` belongs to `text` alone. `:start` is what a text without it does, and `:center` puts as much room before the words as after them.

Reason: only what draws the words knows their width, so the part has to say the wish and leave the computing to the three that draw.

Rejected: a width for a text in the layout. The layout would need the fonts of the system, and the requirement "The size of a node does not depend on its text" of the spec `lisp` would fall. Rejected: centring each text of a node with `:align :center`. A row with a name in its middle height would have its name moved, in the parts of a person as well.

### Words that do not fit begin at the left

A centred text that is longer than its place begins at the left edge and closes with an ellipsis.

Reason: the beginning of the words tells them apart, and no room is left to share out.

### The centring of a text does not reach the field in its place

`Item::Field` gets nothing of the property. On macOS and on Windows a field draws its words over a centred text as over one that is not centred: words that fit begin at the left edge, and of a longer name the part with the cursor is shown.

Reason: the words of a field change with each key. Centred ones would move under the cursor of the person who types.

### The label of a picture carries one value more

`Shape::Text` and `Item::Label` get how the words stand, beside `TextLook` and not in it, because `Item::Field` holds the same `TextLook`. The item of the kind 5 is one value longer in the pipe. `hanji-app` writes it, and `Picture.swift` and `orders/pictures.rs` read it. The labels that `hanji-app` makes itself (`block.rs`, `without_a_holder.rs`, `others/panel.rs`, `drawing/scene.rs`) say `:start`.

By a reading of the code no version travels in this pipe, and `hanji-app` and the window program are shipped together in one build. So nothing is asked of a version. A window program of another build would misread each picture with a label, as with each change of an item before. The protocol of the holder and that of the relay hold no picture and stay.

How each draws it:

| Where | How |
| --- | --- |
| `Painter.swift` | The kept line knows its width. `draw(_ label:)` starts it half of the room that is left after the left edge, on a whole pixel |
| `windows/painter.rs`, `faces.rs` | `TextFormat::with_alignment(TextAlignment::Center)` of the crate `windows-text` where the words fit, and the format of today where they do not |
| `document.rs` | `text-align:center` on the box. The box has `overflow:hidden` and `white-space:pre` already |

### The button keeps a fixed width

The button is `size-button` wide whatever its words, now 56 points, and draws its edge with `:border color-border-edge`. The text fills the inside of the padding, 48 points, and has `:text-align :center`. A border is drawn inside the box and takes no room, so nothing in the button moves.

Reason: a width that grows with the words needs a layout that knows them. The words that the default configuration gives a button have two or three letters and fit.

### A choice has a width of its own

A choice is `size-choice` wide whatever its words, 44 points, which is the width that it had before. The text fills the inside of the padding, 36 points, and has `:text-align :center`.

Reason: in the narrowest window the settings are 240 points wide. A frame with three choices is 136 points wide there and leaves the name of the setting 56 points, where it had 64 before. With the 56 points of a button the frame would be 172 points wide and leave 20, which is about one letter.

What it accepts: a line `set size-button` no longer changes the width of a choice.

Rejected: one width for the button and the choice, for the room of the name.

### The tab bar and the find bar grow with the controls

The tabs of the tab bar and the box of the find bar go on reading `size-control`, so each of the two bars is 4 points higher.

Reason: in the tab bar the button stands beside the tabs, and both keep one height.

### The choices stand in a frame that belongs to the row of a setting

The frame is a row with the height `size-control`, the padding `spacing-track`, the corners `radius-control`, the border `color-border-edge` and `:align :stretch`. A choice has no `:height`. It takes the inside of the frame, which is 24 points.

Reason: the requirement "A token is written once, in `tokens.scm`" of the spec `design-tokens` allows no arithmetic with tokens where nodes are built, and stretching gives the height without any.

What it accepts: a choice is 24 points high, exactly the least size of a target. A person who raises `spacing-track` or lowers `size-control` makes it smaller, as with each size today, down to no height at `set spacing-track 14` or `set size-control 4`. Both values are in the range of their token, so the lines are applied without a fault, and the look that they give is the choice of the person.

Rejected: an entry of its own in the catalogue for the frame. Nothing but the row of a setting uses it.

The examples of `고르는 칸` put the choice into the frame, because it has no height without one. The frame around one choice is 48 by 28 points and is seen whole in their 60 by 40.

### A choice that is not chosen has no background

It has no `:background`, and `color-background-hover` under the pointer. `:background` takes a colour alone, so the property has to be absent and cannot be given `#f`. The choice is written in two forms, or with `apply` and a list that holds the property or not.

Reason: a fill of the colour of the surface behind it would be right on one surface alone, and seen on another as soon as a person sets one of the two colours.

### The name stands alone where there is no value

The column of the lines holds the second text only when there are words for it. The row centres its children in its height, so the name has its middle at that of the control.

### The line between two rows is the lower border of what holds the row

The group puts each row into a column of its own, and each of these columns but the last has `:border-bottom color-border-edge`. The row of a setting loses its own line.

Reason: a border takes no room and has a token for its colour. A row that is 1 point high with a background would be a number that no token gives, and a border colour used as a background, and the checks of the tokens refuse both. The row of a setting cannot know that it is the last of its group.

### A group is a raised surface on the panel

The group is a column with `color-background-raised`, `radius-group` and the padding `spacing-row`, and the settings have `spacing-groups` between them. The padding is that of a row, so that a control ends 12 points from the edge of the surface.

The contrast of the two colours of text that stand on it, computed as WCAG 2 defines it:

| Text | Light, on `#fbfbfc` | Dark, on `#2a2a2e` |
| --- | --- | --- |
| `color-text-primary` | 16.27 | 11.47 |
| `color-text-quiet` | 7.14 | 6.41 |

`color-text-waiting`, `-error` and `-done` do not name the surface, because no text of theirs stands on it.

The four groups are 196, 288, 104 and 104 points high. With three gaps of 16, the padding of 8 above and below and the head of 44, the settings are 800 points high, so all fourteen rows are whole in their example of 960 by 800.

### The order of the groups is the order of the screen alone

`settings-in-groups` holds the rows as they are shown. The table of the options of `set-options!`, the list of the options that a part `:settings` is given (`crates/hanji-configuration/src/settings.rs`) and the lines of `settings.scm` (`src/chosen_options.rs`) keep their one order, which is that of the table in the spec `lisp`.

Reason: a part of a person may take the options by their place in the list, and a `settings.scm` would change its lines at the next choice without a change of a value.

On Windows the third group has one row and no line.

### The raised surface follows a panel that a person sets

While a line sets `color-background-panel` and none sets `color-background-raised`, the raised surface has the colours of the panel. The rule is applied where the lines become tokens (`Tokens` in `crates/hanji-configuration/src/tokens.rs`), to the lines of the file and of the look together.

Reason: a look that was written before has a dark panel and light text, and knows nothing of the new token. Its text would stand on `#fbfbfc` in the light appearance and could not be read.

What it accepts: such a person sees the groups by their lines and their distance, and not by a surface of another colour, until a line sets `color-background-raised`. A panel that lets through what is behind it is laid on itself once more, and is denser under the groups. A file that holds the whole output of `hanji lines` sets the raised surface too, so the surface keeps that colour when the person changes the panel, as each other colour of the file keeps its own. With the text `#cdd6f4` for a dark panel, the text of the groups has a contrast of 1.40 to 1 on the printed `#fbfbfc` of the light appearance, until the person changes or removes that line.

Rejected: leaving the two apart and saying so in the notes of the release. The configuration would load and lose its meaning. Rejected: computing a lighter colour from the panel. It would be a colour that nobody chose, and `hanji lines` could not print it.

### The checks of the catalogue follow the groups

`crates/hanji-catalog/src/components/joined.rs` finds a component by a path of first and last children. The paths to the choice and to the row of a setting get the frame, the group and the holder of the row as further steps. The comparison of further rows goes through each group, and leaves out the second line as it leaves out the controls. `src/property.rs` gets the new property and `:find-field`, which it does not hold yet, so that a component in a slot and its example are compared in each value that the function of a node takes.

## What a configuration of the version before gives

By a reading of the code, each such configuration loads, because no name, no property and no token is taken away.

| What the person has | What it gives after the change |
| --- | --- |
| Nothing, or options alone | The new look |
| A line for `size-control` | That height for the button, the tabs, the box of the find bar and the frame. The choice in the frame is 4 points lower, and never less than 0 high |
| A line for `size-button` | That width for the button. A choice keeps 44 |
| A line for `color-background-panel` | That colour for the panel and for the groups |
| A line for `color-border-edge` | That colour for the edges that had it, and for the edge of the button and of the frame |
| A line for `radius-control` | That radius for what had it but the choice, and for the frame. A choice and a group keep 4 and 10 |
| A line for `spacing-rows` | That gap between the rows of the agent list. The settings do not read it |
| A line for `spacing-row` | That padding for the rows, and for the groups |
| The whole output of `hanji lines` of the version before, saved as the file of lines | The sizes and the colours of that version, in the new form of the button, of the choices and of the groups |
| No line for `size-choice`, `spacing-groups`, `spacing-track`, `radius-choice` or `radius-group` | The values of `tokens.scm` |
| A part of their own, such as `:settings` or `:agent-list` | That part as before. It cannot call a function of the default configuration, so none that changed reaches it. Its options come in the same order |
| The files that `hanji write-default` wrote in that version | The look of that version, because those files hold their own tokens and functions |
| A `settings.scm` | The same values. Its lines keep their order at the next choice |

No configuration was found that fails to load, so no other form had to be looked for. The one that would load and lose its meaning is the look with a panel of its own, and the raised surface that follows it is the form for that.

## The questions of the design levels

| Level | Question | Answer | Where it is checked |
| --- | --- | --- | --- |
| Code | Is each responsibility clear? | The part says that words are centred. The layout gives the box. What draws computes the place | `lisp`: "Where the words of a text stand in its width" |
| Code | Are external values kept apart from internal assumptions? | Another value of `:text-align`, and the property on another node, are refused with their place | `lisp`: "A value that each of the other properties refuses", "A property of another kind of node" |
| Code | Does success also hold on the combined path? | A centred text goes from the part to the pixels of each window program and of the document | `window`: "Words that fit"; `windows`: "Words that fit on Windows"; `lisp`: "A centred text in a document", "A centred text that does not fit in a document" |
| Architecture | Who owns the data and the rules? | `configuration/` owns the look, `tokens.rs` the rule for the raised surface. The window programs learn one value and no rule on buttons | `lines`: "A panel without a raised surface" |
| Architecture | What is compatible? | The table above | `lines`: "A panel of a look"; `catalog`: "The tokens of the groups and of the choices"; `settings`: "Two options whose rows stand in another order" |
| Screen | Do the current state and the available actions match? | The chosen value is told by its fill and by bold words. A value in force that is not offered leaves each choice without a fill | `components`: "A chosen value and another one", and "A value that no choice stands for" of the main spec |
| Screen | Does a change of state move only what was asked to move? | The choices are of one width whether chosen or not, and a border takes no room | `components`: "The frames of two and of three choices", "A chosen value and another one" |
| Layout | Is a border drawn only where the grouping needs it? | The four groups are told by a surface and by distance. The line parts rows of one group, and the frame joins the values of one setting | `components`: "The lines of a group", "A row with buttons, and one with nothing to choose" |
| Content | Which words does the screen show? | The same as before. No title is added | `settings`: "The groups without a configuration of the user" |
| Catalog | Which entries change? | `C-3`, `C-4`, `C-5`, `C-7`, `C-8`, `C-9` and `P-1` in their structure or their tokens, `C-6` in none, and the list of the tokens | `catalog`: "The tokens as committed", "The tokens of the groups and of the choices" |

## Risks

- In the dark appearance `color-background-hover` (`#2e2e33`) is close to `color-background-raised` (`#2a2a2e`), so a button or a choice in a group shows the pointer less than one on the panel does. The edge shows what can be pressed without it.
- Each comparison of drawings of the settings, of the agent list and of the two bars changes at once, so a mistake in one of them can hide among the expected changes.

## Not verified

| What is not known | What shows it |
| --- | --- |
| The drawing of a centred text and of a field in its place by the window program of macOS: the scenarios "Words that fit", "Words that do not fit" and "The fields of a name and of the find bar over centred texts" of the spec `window`. Only the tests of `swift/hanji/Tests` draw with that program, and they run in no workflow and were not run | These tests, run by a person on a Mac, and a look at the built app |
| Whether a centred `TextFormat` of `windows-text` with trimming begins words that do not fit at the left edge. The design keeps the format of today for them, which needs the width of the words first | A test of `crates/hanji-window/tests/window/on_windows/painting.rs` on Windows |
| Whether `apply` hands a list with properties to `row`. A reading of `crates/hanji-lisp/src/evaluation/asking.rs` says so, and no test was found that shows it | The first build of the choice. Two forms do the same without it |
| How the groups, the frame and the edges look on Windows and on a display of scale 1 | A look at the built app |
| The widths, the heights and the places in the scenarios of `components`. They were computed by hand from the tokens and from a reading of `layout.rs` | The tests of `crates/hanji-catalog/tests/catalog/components` |

## Domains read

`disciplines/design` of the notes of the team that are kept outside this repository: the levels, software design, UI/UX, layout, content and catalog. The dialect of the configuration was read in the domain `lisp` of the same notes and in the code.

## Scenario review

One run searched the 30 requirements and the 185 scenarios of the eight delta specs. It returned 288 clauses, 13 of them not shown or shown in part, 3 behaviors that every scenario of their requirement passed, and two pairs of sentences that it read as going against each other. Each verdict of the run rests on a reading; nothing was run.

Ended: 2026-12-29T13:04:52Z

Cut:

- `components`, "The rows of a group stand on one raised surface": split. The line between two rows became the requirement "A line parts two rows of a group", with the scenarios "The lines of a group" and "A group with one row", because the surface and the line are two behaviors.
- `components`, "The rows of a group stand on one raised surface": reworded. The sentence that a group shows no word of its own was taken out, because "No group shows a title" of the spec `settings` holds it and "The groups without a configuration of the user" shows it.
- `components`, "A line parts two rows of a group", scenario "The lines of a group": reworded. It named the rows of the first group alone, so lines that are wrong in another group passed.
- `components`, "The choices of one setting stand in one frame", scenarios "A frame with two choices" and "A frame with three choices": made one, "The frames of two and of three choices", because one clause treats both counts alike.
- `components`, "The choices of one setting stand in one frame", scenario "The frames of two and of three choices": reworded. It says now that a frame names no command and that a choice ends 2 points from the lower edge, because no scenario showed that the frame is no target or that a choice is as high as its inside.
- `components`, "The choices of one setting stand in one frame", scenario "A value in force that is not offered": taken out. "A value that no choice stands for" of the main spec shows that none is chosen, and "A chosen value and another one" shows what a choice that is not chosen draws.
- `components`, "The choices of one setting stand in one frame", scenario "A row with buttons, and one with nothing to choose": reworded. The gap between two buttons went to the requirement on the row of a setting, and that the second row has no button stands in "An option that a file sets" of the main spec.
- `components`, "The row of a setting shows a name, what holds and what can be done", scenario "A row with two buttons": written, for the gap between two buttons, which stood under the frame.
- `components`, "A component in a slot is the component of its example": reworded. It says now that the further rows of the settings are those of each group, because the scenario "A row of a further group of the settings" showed that and no sentence held it.
- `components`, "Each component has an example of each of its states", scenario "The examples of the buttons, of the find bar and of the choice": reworded. It names the frame around each choice, which no scenario showed.
- `lisp`, "A document shows what the app would draw", scenario "A centred text in a document": split. Words that do not fit became "A centred text that does not fit in a document", because they are placed in another way than words that fit.
- `lines`, "The raised surface takes the colour that a line gives the panel", scenario "A raised surface in the look and a panel in the file": reworded and named "One of the two in the look and the other in the file". It names the other way round and both appearances too, because the requirement treats the file and the look alike.
- `lines`, "`set` gives a token its value", scenario "The size of the controls": taken out. It joined the setting of a token with the height of a choice in its frame. "A size" shows the first, and "A choice that its frame makes too low" of `components` shows that the height follows the frame.
- `window`, "A field in the place of a centred text begins at the left edge", scenarios "The name of a centred text is edited" and "The find bar has a centred text for its field": made one, "The fields of a name and of the find bar over centred texts", because one clause lists both fields and treats them alike.
- `windows`, "The settings on Windows have no row for the Option key", scenario "The rows on Windows": reworded. That a row alone in its group has no line went out, because "A group with one row" of `components` shows it.
- `catalog`, "A pattern and a component name the tokens that change their examples", scenario "The tokens of the groups and of the frame of the choices": reworded and named "The tokens of the groups and of the choices". It names `T-size-choice`, and says that `C-7` does not name `T-size-button`.
- `components`, "The choice shows one value that can be chosen": reworded, with its scenario "A chosen value and another one". A choice is `size-choice` wide, 44 points.
- `components`, "Each target is 24 by 24 points or more", scenario "The targets as committed": reworded. A choice is 44 by 24.
- `components`, "Each component has an example of each of its states": reworded. The examples of `고르는 칸` are 60 by 40, as in the main spec, because the frame around a choice of 44 points is whole in them.
- `design-tokens`, "The tokens have these values" with "The tokens as committed", and "Each token as committed" of the requirement on the probe: reworded, for the token `size-choice`: 21 sizes and 31 tokens.
- `catalog`, "The tokens as committed" of the token layer, and `lines`, "The lines of the default configuration" and "The lines on Windows": reworded, for the same token: 31 tokens.
- `settings`: read against the shape, and nothing was cut.

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| `catalog`, "The token layer is the tokens of `tokens.scm`": The check of entries fails on a `use` that holds something and no letter. |  | A token without a use, and a misplaced `standsOn` |
| `components`, "A component in a slot is the component of its example": The nodes have the same `:text-align`, `:align`, `:border` and its four sides, `:hover-background`, `:font`, `:grow`, `:name-of`, `:find-field` and width of a first one. |  | The other properties of a row that the list draws by itself |
| `components`, "The choice shows one value that can be chosen": The choice is `size-choice` wide also with words that are wider than its inside. |  | Words that are wider than a choice |
| `components`, "The choice shows one value that can be chosen": The words of a choice are centred in its height. |  | A chosen value and another one |
| `design-tokens`, "A colour of text names the backgrounds that it may stand on": A text stands on `color-background-panel` where no node around it has a `:background`. |  | A text without a background around it |
| `lines`, "The raised surface takes the colour that a line gives the panel": A line for `color-background-raised` that was left out does not keep the raised surface from following the panel. |  | A line for the raised surface that was left out |
| `lisp`, "A node is made by a function of its kind": A `column` and a `scroll` take `:padding`. |  | The room around the children of a column and of a scroll |
| `lisp`, "A document shows what the app would draw": The words of a text that is not centred and fits begin at the left edge of its place in the document. |  | A text that is not centred in a document |
| `windows`, "The settings on Windows have no row for the Option key": The rows of the settings on Windows stand in the groups of the spec `settings`. |  | The rows on Windows |
| `lines`, "The raised surface takes the colour that a line gives the panel": A person saves the whole output of `hanji lines` as their file of lines and changes the panel and the text, and the groups keep the printed colour of the raised surface. | A line that was saved from the output of `hanji lines` is a line of the person as each other one: where it sets `color-background-raised`, the raised surface keeps its colour when the person changes the line for the panel. | The whole output of `hanji lines` with another panel |
| `components`, "The choices of one setting stand in one frame": `set spacing-track 14` or `set size-control 4` leaves the choices of the settings no height. | each as high as the inside of the frame, which is the height that the padding leaves and never less than 0. A line of the person that sets `spacing-track` or `size-control` to a value in its range is applied without a fault, also when it leaves no height. | A frame that leaves its choices no height |
| `windows`, "A centred text stands in the middle of its place on Windows": `hanji.exe` draws the words of a field over a centred text in the middle of the place, while macOS begins them at the left edge. | `hanji.exe` draws a text with `:text-align :center`, and a field in the place of such a text, as the spec `window` says of them, at each scale of the display. | The field of a name over a centred text on Windows |
| `design-tokens`, "A colour of text names the backgrounds that it may stand on": Two sentences that went against each other: The requirement said that each example of a node without a background stands on the panel, and the spec `components` puts the examples of the row of a setting and of the choice on the raised surface. | where no node around it has a `:background`, on `color-background-panel`. An example that is drawn on another background, such as `color-background-raised`, has a node with that background around it. | A text without a background around it, and An example of a part of a group stands on the raised surface of the delta `components` |
| `window`, "The centring of a text does not reach the field in its place": Two sentences that went against each other: The requirement began the words of each field at the left edge, and the main spec shows the end of a name that is longer than its field. | A field in which the person types, for the name of a tab or for the text of the find bar, draws its words over a centred text as it does over one that is not centred: words that fit begin at the left edge of the place, and of a name that is longer the part with the cursor is shown. | The fields of a name and of the find bar over centred texts |

Asked:

- none. The three behaviors are answered by the decisions of this design: "The raised surface follows a panel that a person sets", "The choices stand in a frame that belongs to the row of a setting" and "The centring of a text does not reach the field in its place".

Dropped:

- `components`, "A line parts two rows of a group": The line between two rows of a group takes no height. Shown by: The places of the rows of a group
- `components`, "Each component has an example of each of its states": `단추/고르기` is the button of the row `새 탭의 폴더`, with its label and its command. Shown by: The joined components as committed, by the pair `단추/고르기` of the requirement `A component in a slot is the component of its example`
- `lines`, "`set` gives a token its value": `color-background-raised` is the exception to the sentence that a token that no line sets keeps its value. Shown by: A panel without a raised surface, of the requirement `The raised surface takes the colour that a line gives the panel`
- `window`, "The centring of a text does not reach the field in its place": A field over a text that is not centred begins its words at the left edge of its place. Shown by: The field opens, and A name that is longer than the field, both of the main spec `window`

Not searched: the 12 scenarios and sentences that the rows under Added name, and the two reworded sentences.
