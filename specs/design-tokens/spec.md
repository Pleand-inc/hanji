# design-tokens

## Purpose

The values of the look of the nodes that the default configuration of hanji builds: where they are written, how they are named, which values they have, what a colour of text may stand on, and the checks of the tokens.

The words of this spec:

- A token is a value of the look of a node with a name: a colour, a size of text, a width, a height, a padding, a gap or a radius.
- The files that build nodes are `components.scm`, `agent-list.scm`, `tab-bar.scm`, `find-bar.scm`, `settings-part.scm`, `first-start.scm`, `command-palette.scm` and `window.scm` of the default configuration. The file of the examples is `examples.scm`. The file `setting-values.scm` holds the names and the values that the settings offer, and the file `example-values.scm` the made-up options and searches that the examples show. Neither builds a node.
- An example is what the spec `lisp` declares with `define-example` and `define-window-example`.
- The catalogue is the file that the spec `catalog` describes.
- The checks of the tokens are tests of the repository. They read the default configuration and the catalogue, and no configuration of a user.

## Requirements

### Requirement: A token is written once, in `tokens.scm`

The file `tokens.scm` of the default configuration holds every token, in three tables: the colours of the light appearance, the colours of the dark appearance, which have the same names, and the sizes. Each value of a table is written there as a colour, a number or a quoted `(percent n)`, and none is computed. A percentage is made only while a part is built, as the spec `lisp` says, so the file that builds the node makes it from the quoted form. No other file of the default configuration holds a string that is a colour, but `options.scm`: the colours of the terminals are options, as the spec `lisp` says, and no tokens. The files that build nodes hold no `(percent n)` with a written number, no number but a value of `:grow`, and no call of a function of arithmetic: a value of a node is a token, read by its name. The file of the examples holds a number only as the width or the height of an example and in the view of a window example. The check of the tokens fails on each such thing and names the file and the line, and it names a name that one table of colours lacks.

#### Scenario: The default configuration as committed

- **WHEN** the check of the tokens reads the files of the default configuration
- **THEN** it passes: `tokens.scm` holds three tables of written values, the two tables of colours hold the same names and colours alone, and the table of sizes holds numbers and one quoted `(percent n)`

#### Scenario: A file that builds nodes writes or computes a value

- **WHEN** the check reads, one at a time, a `components.scm` that holds `:padding 6`, one that holds `:color "#1d1d1f"`, a `tab-bar.scm` that holds `:gap 4`, a `window.scm` that holds `(percent 40)`, and an `agent-list.scm` that calls, one for each, a function of arithmetic of the spec `lisp` with two values of the table of sizes, as in `(+ (get sizes :spacing-row) (get sizes :spacing-in-row))`
- **THEN** it fails on each and names the file and the line

#### Scenario: A value of `:grow`

- **WHEN** the check reads a `window.scm` that holds `:grow 1`
- **THEN** it does not fail on it

#### Scenario: A colour in another file

- **WHEN** the check reads a `tabs.scm` that holds the string `"#ffffff"`, and the `options.scm` as committed, which holds the colours of the terminals
- **THEN** it fails on the first and names the file and the line, and does not fail on the second

#### Scenario: A value that is computed in `tokens.scm`

- **WHEN** the check reads, one at a time, a `tokens.scm` whose table of sizes holds `:size-row (+ 24 6)`, and one whose table of the dark appearance holds `:color-text-done (get light-colors :color-text-done)`
- **THEN** it fails on each and names the file and the line

#### Scenario: A value in the table of another kind

- **WHEN** the check reads, one at a time, a `tokens.scm` whose table of the light appearance holds `:color-text-done 12`, and one whose table of sizes holds `:size-row "#ffffff"`
- **THEN** it fails on each and names the file and the line

#### Scenario: The file of the examples

- **WHEN** the check reads the `examples.scm` as committed, and then one that calls a component with `:padding 4`, and one that holds a colour
- **THEN** it passes on the first, in which each number is the width or the height of an example or stands in the view of a window example, and fails on the other two and names the file and the line

#### Scenario: A name in one table of colours alone

- **WHEN** the check reads, one at a time, a `tokens.scm` whose table of the dark appearance lacks `color-text-done`, and one whose table of the light appearance lacks it
- **THEN** it fails on each and names `color-text-done`

### Requirement: Each value of the look of a node comes from a token

Each value of the look that a node of an example has changes when the value of one token changes. The values of the look are the size and the colour of a text and of a turning sign, and the width, the height, the padding, the gap, the radius, the background, the background under the pointer, the background while it is pressed, the borders and the `:focus-border` of a node. A text and a turning sign have a colour. The check of the tokens fails on a value that no token changes and on a text or a turning sign without a colour, and names the example and the property.

#### Scenario: Each value of the look as committed

- **WHEN** the check reads the default configuration as committed
- **THEN** it passes: each value of the look of each node of each example changes with one token, and each text and each turning sign has a colour

#### Scenario: A value of a node that no token gives

- **WHEN** the check reads, one at a time, a default configuration in which `tabs.scm` defines `row-gap` as 6 and the row of the list takes it as its `:gap`, one in which the name of the row is a text without `:size`, and one in which it is a text without `:color`
- **THEN** it fails on each and names an example of the row and `:gap`, `:size` or `:color`

#### Scenario: Each other value that no token gives

- **WHEN** the check reads, one at a time, a default configuration in which a node of an example takes a number that stands in its component as its `:width`, `:height`, `:padding` or `:radius`, one in which it takes a colour that stands there as its `:background`, `:hover-background`, `:pressed-background`, `:border` or `:focus-border`, and one in which a turning sign has no `:color`
- **THEN** it fails on each and names an example and the property

### Requirement: The name of a token starts with the words of its kind

The name of a token is lowercase letters and digits in words that single hyphens join, and starts with the words of its kind. In the tables of colours a name starts with `color-text-`, `color-background-` or `color-border-`. In the table of sizes it starts with `text-` for a size of text, `size-` for a width or a height, `spacing-` for a padding or a gap, and `radius-` for a radius. The check of the tokens fails on another name and names it. That a token is used for what its name says is in the requirement `A token changes the properties of its kind, and nothing else`.

#### Scenario: The names of the tokens

- **WHEN** the names of the three tables are read
- **THEN** each name of a table of colours starts with `color-text-`, `color-background-` or `color-border-`, and each name of the table of sizes with `text-`, `size-`, `spacing-` or `radius-`

#### Scenario: A name that starts otherwise

- **WHEN** the check reads, one at a time, tables of colours that hold the names `panel` and `size-panel`, and tables of sizes that hold `width-list` and `color-text-list`
- **THEN** it fails on each and names it

#### Scenario: A name of another form

- **WHEN** the check reads, one at a time, tables that hold the names `color-text--quiet`, `color-text-quiet-`, `color-text-Quiet` and `color-text-quiet_2`
- **THEN** it fails on each and names it

### Requirement: The tokens have these values

| Token | Light | Dark |
| --- | --- | --- |
| `color-text-primary` | `#1d1d1f` | `#e6e6e8` |
| `color-text-quiet` | `#55555c` | `#adadb5` |
| `color-text-waiting` | `#8a4300` | `#f0a35c` |
| `color-text-error` | `#a8221b` | `#ff8a80` |
| `color-text-done` | `#1b642a` | `#7fd08a` |
| `color-text-on-accent` | `#ffffff` | `#ffffff` |
| `color-background-panel` | `#f3f3f5` | `#232326` |
| `color-background-raised` | `#f6f6f8` | `#222226` |
| `color-background-shown` | `#cfcfd8` | `#3f3f46` |
| `color-background-hover` | `#dedee4` | `#34343a` |
| `color-background-accent` | `#2f6bdb` | `#3369cf` |
| `color-background-accent-hover` | `#2258c4` | `#2b59b0` |
| `color-background-accent-pressed` | `#1a47a1` | `#224a95` |
| `color-background-page` | `#ffffff` | `#18181a` |
| `color-background-track` | `#e6e6ea` | `#2e2e34` |
| `color-background-thumb` | `#ffffff` | `#4b4b54` |
| `color-background-off` | `#8a8a94` | `#7c7c86` |
| `color-background-off-hover` | `#74747e` | `#8c8c96` |
| `color-background-knob` | `#ffffff` | `#ffffff` |
| `color-border-edge` | `#cfcfd6` | `#3f3f46` |
| `color-border-accent` | `#2f6bdb` | `#6f9cf3` |

| Token | Value |
| --- | --- |
| `text-title` | 24 |
| `text-sign` | 16 |
| `text-body` | 14 |
| `text-name` | 13 |
| `text-small` | 12 |
| `size-list` | 240 |
| `size-start` | 440 |
| `size-page` | 600 |
| `size-row` | 46 |
| `size-folder` | 56 |
| `size-setting` | 52 |
| `size-sample` | 104 |
| `size-line` | 32 |
| `size-main-button` | 40 |
| `size-mark` | 14 |
| `size-control` | 28 |
| `size-button` | 56 |
| `size-choice` | 44 |
| `size-wide-choice` | 64 |
| `size-number` | 32 |
| `size-switch` | 40 |
| `size-knob` | 20 |
| `size-command-palette` | 560 |
| `size-command-field` | 48 |
| `size-command` | 36 |
| `size-drawer` | `'(percent 40)` |
| `spacing-page` | 24 |
| `spacing-folder` | 16 |
| `spacing-list` | 8 |
| `spacing-rows` | 2 |
| `spacing-groups` | 24 |
| `spacing-title` | 8 |
| `spacing-setting` | 12 |
| `spacing-sample` | 16 |
| `spacing-row` | 6 |
| `spacing-in-row` | 8 |
| `spacing-lines` | 2 |
| `spacing-control` | 4 |
| `spacing-track` | 2 |
| `spacing-bar` | 4 |
| `radius-control` | 6 |
| `radius-choice` | 4 |
| `radius-switch` | 12 |
| `radius-knob` | 10 |
| `radius-group` | 10 |

`tokens.scm` holds these tokens and no other.

#### Scenario: The tokens as committed

- **WHEN** the three tables of `tokens.scm` are read
- **THEN** they hold the 21 colours and the 45 sizes of the two tables above, each with its value, and nothing else

### Requirement: A token changes the properties of its kind, and nothing else

The check of the probe builds each example of the default configuration, in the light and in the dark appearance, with the default configuration as it is and with one in which one token alone has another value, a colour in both tables of colours, and compares the two trees of nodes of each example, node by node and property by property. It does so for each token. A token changes the properties of its kind alone:

| Kind | Properties |
| --- | --- |
| `color-text-` | `:color` |
| `color-background-` | `:background`, `:hover-background`, `:pressed-background` |
| `color-border-` | `:border`, `:border-top`, `:border-bottom`, `:border-left`, `:border-right`, `:focus-border` |
| `text-` | `:size` |
| `size-` | `:width`, `:height` |
| `spacing-` | `:padding`, `:gap` |
| `radius-` | `:radius` |

The check fails on a token that changes no property of an example, and on one that changes another property than those of its kind, in either appearance, and names the token, the example and the property.

#### Scenario: Each token as committed

- **WHEN** the check of the probe runs on the default configuration
- **THEN** each of the 66 tokens changes a property of an example or more, each changes properties of its kind alone, and the check passes

#### Scenario: A token that nothing reads

- **WHEN** the check runs on a default configuration whose `tokens.scm` holds one more token, `spacing-unused`
- **THEN** it fails and names `spacing-unused`

#### Scenario: A token used for another kind

- **WHEN** the check runs on a default configuration in which, one at a time, a component gives `color-background-panel` as a `:color`, `color-text-primary` as a `:border`, `color-border-edge` as a `:background`, `text-small` as a `:padding`, `size-mark` as a `:size`, `spacing-row` as a `:width`, `radius-control` as a `:gap`, and `spacing-control` as a `:radius`
- **THEN** it fails on each and names the token, an example and the property

#### Scenario: A token used for another kind in the other properties

- **WHEN** the check runs on a default configuration in which, one at a time, a component gives `color-text-primary` as a `:pressed-background`, `color-border-edge` as a `:hover-background`, `spacing-row` as a `:height`, and `color-background-panel` as a `:border-top`, a `:border-bottom`, a `:border-left`, a `:border-right` and a `:focus-border`
- **THEN** it fails on each and names the token, an example and the property

#### Scenario: A token used for another kind in the dark appearance alone

- **WHEN** the check runs on a default configuration in which the row of the list gives `color-text-quiet` as its `:background` when the appearance is dark, and not when it is light
- **THEN** it fails and names `color-text-quiet`

#### Scenario: A token used for another kind in the light appearance alone

- **WHEN** the check runs on a default configuration in which the row of the list gives `color-text-quiet` as its `:background` when the appearance is light, and not when it is dark
- **THEN** it fails and names `color-text-quiet`, an example and the property `:background`

#### Scenario: A colour is changed in both appearances

- **WHEN** the token `color-text-waiting` alone is changed, and then the token `spacing-row` alone, from 6 to 9
- **THEN** the first changes the `:color` of the mark and of the text under the name of each row that waits, in the light and in the dark appearance, and no other property, and the second changes the `:padding` of each row of the list and of each line of the list and no other property

#### Scenario: The gap between the lines of a row is changed

- **WHEN** the token `spacing-lines` alone is changed, from 2 to 5
- **THEN** it changes the `:gap` between the name and the place text of each row of the list, between the name and the path of each row of a folder and between the lines of each row of a setting and of each row that opens something, and no other property

### Requirement: A colour of text names the backgrounds that it may stand on

The entry of each token of `color-text-` in the catalogue names one token or more of `color-background-` that the colour may stand on. In each example, in each appearance, a text or a sign in that colour stands on such backgrounds only. It stands on the `:background` of the nearest node around it that has one, on the `:hover-background` and on the `:pressed-background` of each node around it that has one, and, where no node around it has a `:background`, on `color-background-panel`. An example that is drawn on another background, such as `color-background-raised`, has a node with that background around it. The check of the tokens fails on a colour of text that names none, on one that names a thing that is no token of `color-background-`, and on a text of an example that stands on another background, and names the token and that thing or that example.

#### Scenario: The colours of text as committed

- **WHEN** the entries of the six tokens of `color-text-` are read
- **THEN** `color-text-on-accent` names the three tokens of `color-background-accent`, each other names `color-background-panel`, `color-background-shown` and `color-background-hover`, `color-text-primary` and `color-text-quiet` alone name `color-background-raised` and `color-background-page` too, and `color-text-primary` alone `color-background-track` and `color-background-thumb`

#### Scenario: A colour of text that names nothing, or something else

- **WHEN** the check of the tokens reads an entry of `color-text-quiet` that names no background, and one that names `color-border-edge`
- **THEN** it fails on each and names the token, and for the second `color-border-edge`

#### Scenario: A text on a background that its colour does not name

- **WHEN** the entry of `color-text-done` names `color-background-panel` alone, and an example shows the words `완료` in that colour in a row with `color-background-shown`
- **THEN** the check fails and names the token and the example

#### Scenario: A text on a background under the pointer that its colour does not name

- **WHEN** the entry of `color-text-done` names `color-background-panel` and `color-background-shown`, and an example shows the words `완료` in a row with `color-background-panel` and with `color-background-hover` under the pointer
- **THEN** the check fails and names the token and the example

#### Scenario: A text on a background of a press that its colour does not name

- **WHEN** the entry of `color-text-done` names `color-background-panel` and `color-background-hover`, and an example shows the words `완료` in a row with `color-background-panel`, with `color-background-hover` under the pointer and with `color-background-shown` while it is pressed
- **THEN** the check fails and names the token and the example

#### Scenario: A text without a background around it

- **WHEN** the entry of `color-text-done` names `color-background-shown` alone, and an example shows the words `완료` in that colour in a row without a `:background`, with no other node around it
- **THEN** the check fails and names the token and the example

#### Scenario: An example on another background

- **WHEN** the examples of the row of a setting, of the row that opens something, of the switch, of the steps of a size and of the choice are read
- **THEN** a node with `color-background-raised` as its `:background` stands around each

#### Scenario: Each text of each example

- **WHEN** the check of the tokens reads each example of the default configuration in both appearances
- **THEN** each text and each sign stands on backgrounds that the entry of its colour names

### Requirement: A colour of text can be read on each background that it names

For each token of `color-text-`, each background that its entry names and each appearance, the contrast of the colour against the background, as WCAG 2 defines it, is 4.5 to 1 or more, without rounding. The check of the tokens fails on a lower ratio and names the two tokens, the appearance and the ratio.

#### Scenario: Each pair as committed

- **WHEN** the contrast of each of the six colours of text against each background that it names is computed for each appearance
- **THEN** each of the 50 ratios is 4.5 or more

#### Scenario: A ratio that is too low

- **WHEN** the check of the tokens runs with `color-text-quiet` as `#8a8a90` in the light appearance, whose ratio on `color-background-shown` is under 4.5
- **THEN** it fails and names `color-text-quiet`, `color-background-shown`, the light appearance and the ratio

#### Scenario: A ratio is not rounded

- **WHEN** a pair has the ratio 4.496
- **THEN** the check fails on it

### Requirement: The backgrounds of the pointer and of a press can be told from what is around them

In each appearance the contrast of `color-background-hover` against `color-background-panel`, `color-background-raised` and `color-background-page`, and that of `color-background-shown` against each of these four, is 1.15 to 1 or more, without rounding, and `color-background-shown` has a higher contrast against `color-background-panel` than `color-background-hover` has. The same least contrast holds between each two of `color-background-accent`, `color-background-accent-hover` and `color-background-accent-pressed`, of `color-background-shown` and of `color-background-thumb` against `color-background-track`, and between `color-background-off` and `color-background-off-hover`. The check of the tokens fails on a lower ratio, and on a background of the pointer that is as strong as the shown one or stronger, and names the two tokens, the appearance and the ratio.

#### Scenario: The backgrounds as committed

- **WHEN** the thirteen contrasts are computed for each appearance
- **THEN** each of the 26 ratios is 1.15 or more

#### Scenario: A background under the pointer that is hardly seen

- **WHEN** the check of the tokens runs with `color-background-hover` as `#e8e8ec` in the light appearance, whose ratio to `color-background-panel` is under 1.15
- **THEN** it fails and names `color-background-hover`, `color-background-panel`, the light appearance and the ratio

#### Scenario: Each pair that cannot be told apart

- **WHEN** the check runs with `color-background-hover` in the value of `color-background-panel`, of `color-background-raised` and of `color-background-page`, with `color-background-shown` in the value of each of these three, of `color-background-hover` and of `color-background-track`, with `color-background-thumb` in the value of `color-background-track`, and with `color-background-off-hover` in the value of `color-background-off`, one at a time, in the dark appearance alone
- **THEN** it fails on each and names the two tokens, the dark appearance and the ratio 1

#### Scenario: The accent does not change under the pointer or for a press

- **WHEN** the check runs with `color-background-accent-hover` in the value of `color-background-accent`, and with `color-background-accent-pressed` in the value of each of the other two, one at a time, in the light appearance alone
- **THEN** it fails on each and names the two tokens, the light appearance and the ratio 1

#### Scenario: A contrast just under the least one

- **WHEN** the check runs with `color-background-hover` as `#e4e4e6` in the light appearance, whose ratio to `color-background-panel` is 1.146
- **THEN** it fails and names the two tokens and the light appearance

#### Scenario: The pointer is stronger than the shown row

- **WHEN** the check runs with `color-background-hover` as `#cfcfd8` and `color-background-shown` as `#dedee4` in the light appearance
- **THEN** it fails and names `color-background-hover`, `color-background-shown` and the light appearance

### Requirement: The line in the accent colour can be seen

`color-border-accent` is the line around the chosen folder and the line of the spec `moving-by-keys`. In each appearance its contrast against `color-background-raised`, against `color-background-page`, against `color-background-track` and against `color-background-thumb` is 3 to 1 or more, without rounding. The check of the tokens fails on a lower ratio and names the two tokens, the appearance and the ratio.

#### Scenario: The line as committed

- **WHEN** the four contrasts are computed for each appearance
- **THEN** each of the 8 ratios is 3 or more

#### Scenario: The colour of the button around the folder

- **WHEN** the check runs with `color-border-accent` as `#2b59b0`, which the button has under the pointer, in the dark appearance, whose ratio to `color-background-raised` is under 3
- **THEN** it fails and names `color-border-accent`, `color-background-raised`, the dark appearance and the ratio

#### Scenario: A line that misses the ratio by less than rounding shows

- **WHEN** the check runs with `color-border-accent` as `#5c95ef` in the light appearance, whose ratio to `color-background-page` is 2.9998
- **THEN** it fails and names `color-border-accent`, `color-background-page`, the light appearance and the ratio

#### Scenario: A line that is hardly seen around a choice

- **WHEN** the check runs with `color-border-accent` as `#4f86e8` in the light appearance, whose ratio to `color-background-track` is 2.8558
- **THEN** it fails and names `color-border-accent`, `color-background-track`, the light appearance and the ratio

#### Scenario: A line that is hardly seen on the chosen choice beside it

- **WHEN** the check runs with `color-border-accent` as `#5b8def` in the dark appearance, whose ratio to `color-background-thumb` is 2.6714
- **THEN** it fails and names `color-border-accent`, `color-background-thumb`, the dark appearance and the ratio

### Requirement: A switch can be seen, and so can its knob

In each appearance the contrast of `color-background-accent` and of `color-background-off` against `color-background-raised`, on which a switch stands, and that of `color-background-knob` against `color-background-accent`, `color-background-accent-hover`, `color-background-off` and `color-background-off-hover`, is 3 to 1 or more, without rounding. The check of the tokens fails on a lower ratio and names the two tokens, the appearance and the ratio.

#### Scenario: The switch as committed

- **WHEN** the six contrasts are computed for each appearance
- **THEN** each of the 12 ratios is 3 or more

#### Scenario: A switch that is off and hardly seen

- **WHEN** the check runs with `color-background-off` as `#c9c9d1` in the light appearance, and then as `#45454d` in the dark one
- **THEN** it fails on each and names `color-background-off`, `color-background-raised`, the appearance and the ratio

#### Scenario: A ratio that is 3 after rounding alone

- **WHEN** the check runs with `color-background-off` as `#8f8f8f` in the light appearance, which has 2.996 against the raised surface
- **THEN** it fails and names `color-background-off`, `color-background-raised` and the light appearance

#### Scenario: A knob in the colour of what is around it

- **WHEN** the check runs with `color-background-knob` in the value of each of `color-background-accent`, `color-background-accent-hover`, `color-background-off` and `color-background-off-hover`, one at a time, in the light appearance alone, and then in the dark one alone
- **THEN** it fails on each and names `color-background-knob`, the other token, the appearance and the ratio 1

#### Scenario: A switch that is on and hardly seen

- **WHEN** the check runs with `color-background-accent` as `#2b59b0` in the dark appearance, and then as `#9fc0ff` in the light one
- **THEN** it fails on each and names `color-background-accent`, `color-background-raised`, the appearance and the ratio
