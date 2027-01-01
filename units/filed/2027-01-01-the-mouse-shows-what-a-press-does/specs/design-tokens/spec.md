## ADDED Requirements

### Requirement: The backgrounds of the pointer and of a press can be told from what is around them

In each appearance the contrast of `color-background-hover` against `color-background-panel` and against `color-background-raised`, and that of `color-background-shown` against each of these three, is 1.15 to 1 or more, without rounding, and `color-background-shown` has a higher contrast against `color-background-panel` than `color-background-hover` has. The check of the tokens fails on a lower ratio, and on a background of the pointer that is as strong as the shown one or stronger, and names the two tokens, the appearance and the ratio.

#### Scenario: The backgrounds as committed

- **WHEN** the five contrasts are computed for each appearance
- **THEN** each of the 10 ratios is 1.15 or more

#### Scenario: A background under the pointer that is hardly seen

- **WHEN** the check of the tokens runs with `color-background-hover` as `#e8e8ec` in the light appearance, whose ratio to `color-background-panel` is under 1.15
- **THEN** it fails and names `color-background-hover`, `color-background-panel`, the light appearance and the ratio

#### Scenario: Each pair that cannot be told apart

- **WHEN** the check runs with `color-background-hover` in the value of `color-background-panel` and of `color-background-raised`, and with `color-background-shown` in the value of `color-background-panel`, of `color-background-raised` and of `color-background-hover`, one at a time, in the dark appearance alone
- **THEN** it fails on each and names the two tokens, the dark appearance and the ratio 1

#### Scenario: A contrast just under the least one

- **WHEN** the check runs with `color-background-hover` as `#e4e4e6` in the light appearance, whose ratio to `color-background-panel` is 1.146
- **THEN** it fails and names the two tokens and the light appearance

#### Scenario: The pointer is stronger than the shown row

- **WHEN** the check runs with `color-background-hover` as `#cfcfd8` and `color-background-shown` as `#dedee4` in the light appearance
- **THEN** it fails and names `color-background-hover`, `color-background-shown` and the light appearance

## MODIFIED Requirements

### Requirement: Each value of the look of a node comes from a token

Each value of the look that a node of an example has changes when the value of one token changes. The values of the look are the size and the colour of a text and of a turning sign, and the width, the height, the padding, the gap, the radius, the background, the background under the pointer, the background while it is pressed and the borders of a node. A text and a turning sign have a colour. The check of the tokens fails on a value that no token changes and on a text or a turning sign without a colour, and names the example and the property.

#### Scenario: Each value of the look as committed

- **WHEN** the check reads the default configuration as committed
- **THEN** it passes: each value of the look of each node of each example changes with one token, and each text and each turning sign has a colour

#### Scenario: A value of a node that no token gives

- **WHEN** the check reads, one at a time, a default configuration in which `tabs.scm` defines `row-gap` as 6 and the row of the list takes it as its `:gap`, one in which the name of the row is a text without `:size`, and one in which it is a text without `:color`
- **THEN** it fails on each and names an example of the row and `:gap`, `:size` or `:color`

#### Scenario: Each other value that no token gives

- **WHEN** the check reads, one at a time, a default configuration in which a node of an example takes a number that stands in its component as its `:width`, `:height`, `:padding` or `:radius`, one in which it takes a colour that stands there as its `:background`, `:hover-background`, `:pressed-background` or `:border`, and one in which a turning sign has no `:color`
- **THEN** it fails on each and names an example and the property

### Requirement: The tokens have these values

| Token | Light | Dark |
| --- | --- | --- |
| `color-text-primary` | `#1d1d1f` | `#e6e6e8` |
| `color-text-quiet` | `#55555c` | `#adadb5` |
| `color-text-waiting` | `#8a4300` | `#f0a35c` |
| `color-text-error` | `#a8221b` | `#ff8a80` |
| `color-text-done` | `#1b642a` | `#7fd08a` |
| `color-background-panel` | `#f3f3f5` | `#232326` |
| `color-background-raised` | `#fbfbfc` | `#2a2a2e` |
| `color-background-shown` | `#cfcfd8` | `#3f3f46` |
| `color-background-hover` | `#dedee4` | `#34343a` |
| `color-border-edge` | `#cfcfd6` | `#3f3f46` |

| Token | Value |
| --- | --- |
| `text-name` | 13 |
| `text-small` | 12 |
| `size-list` | 240 |
| `size-row` | 46 |
| `size-mark` | 14 |
| `size-control` | 28 |
| `size-button` | 56 |
| `size-choice` | 44 |
| `size-drawer` | `'(percent 40)` |
| `spacing-list` | 8 |
| `spacing-rows` | 2 |
| `spacing-groups` | 16 |
| `spacing-row` | 6 |
| `spacing-in-row` | 8 |
| `spacing-lines` | 2 |
| `spacing-control` | 4 |
| `spacing-track` | 2 |
| `spacing-bar` | 4 |
| `radius-control` | 6 |
| `radius-choice` | 4 |
| `radius-group` | 10 |

`tokens.scm` holds these tokens and no other.

#### Scenario: The tokens as committed

- **WHEN** the three tables of `tokens.scm` are read
- **THEN** they hold the 10 colours and the 21 sizes of the two tables above, each with its value, and nothing else

### Requirement: A token changes the properties of its kind, and nothing else

The check of the probe builds each example of the default configuration, in the light and in the dark appearance, with the default configuration as it is and with one in which one token alone has another value, a colour in both tables of colours, and compares the two trees of nodes of each example, node by node and property by property. It does so for each token. A token changes the properties of its kind alone:

| Kind | Properties |
| --- | --- |
| `color-text-` | `:color` |
| `color-background-` | `:background`, `:hover-background`, `:pressed-background` |
| `color-border-` | `:border`, `:border-top`, `:border-bottom`, `:border-left`, `:border-right` |
| `text-` | `:size` |
| `size-` | `:width`, `:height` |
| `spacing-` | `:padding`, `:gap` |
| `radius-` | `:radius` |

The check fails on a token that changes no property of an example, and on one that changes another property than those of its kind, in either appearance, and names the token, the example and the property.

#### Scenario: Each token as committed

- **WHEN** the check of the probe runs on the default configuration
- **THEN** each of the 31 tokens changes a property of an example or more, each changes properties of its kind alone, and the check passes

#### Scenario: A token that nothing reads

- **WHEN** the check runs on a default configuration whose `tokens.scm` holds one more token, `spacing-unused`
- **THEN** it fails and names `spacing-unused`

#### Scenario: A token used for another kind

- **WHEN** the check runs on a default configuration in which, one at a time, a component gives `color-background-panel` as a `:color`, `color-text-primary` as a `:border`, `color-border-edge` as a `:background`, `text-small` as a `:padding`, `size-mark` as a `:size`, `spacing-row` as a `:width`, `radius-control` as a `:gap`, and `spacing-control` as a `:radius`
- **THEN** it fails on each and names the token, an example and the property

#### Scenario: A token used for another kind in the other properties

- **WHEN** the check runs on a default configuration in which, one at a time, a component gives `color-text-primary` as a `:pressed-background`, `color-border-edge` as a `:hover-background`, `spacing-row` as a `:height`, and `color-background-panel` as a `:border-top`, a `:border-bottom`, a `:border-left` and a `:border-right`
- **THEN** it fails on each and names the token, an example and the property

#### Scenario: A token used for another kind in the dark appearance alone

- **WHEN** the check runs on a default configuration in which the row of the list gives `color-text-quiet` as its `:background` when the appearance is dark, and not when it is light
- **THEN** it fails and names `color-text-quiet`

#### Scenario: A token used for another kind in the light appearance alone

- **WHEN** the check runs on a default configuration in which the row of the list gives `color-text-quiet` as its `:background` when the appearance is light, and not when it is dark
- **THEN** it fails and names `color-text-quiet`, an example and the property `:background`

#### Scenario: A colour is changed in both appearances

- **WHEN** the token `color-text-waiting` alone is changed, and then the token `spacing-row` alone, from 6 to 9
- **THEN** the first changes the `:color` of the mark of each row that waits, in the light and in the dark appearance, and no other property, and the second changes the `:padding` of each row of the list, of each row of a setting and of each group of the settings and no other property

#### Scenario: The gap between the lines of a row is changed

- **WHEN** the token `spacing-lines` alone is changed, from 2 to 5
- **THEN** it changes the `:gap` between the name and the place text of each row of the list and between the lines of each row of a setting, and no other property

### Requirement: A colour of text names the backgrounds that it may stand on

The entry of each token of `color-text-` in the catalogue names one token or more of `color-background-` that the colour may stand on. In each example, in each appearance, a text or a sign in that colour stands on such backgrounds only. It stands on the `:background` of the nearest node around it that has one, on the `:hover-background` and on the `:pressed-background` of each node around it that has one, and, where no node around it has a `:background`, on `color-background-panel`. An example that is drawn on another background, such as `color-background-raised`, has a node with that background around it. The check of the tokens fails on a colour of text that names none, on one that names a thing that is no token of `color-background-`, and on a text of an example that stands on another background, and names the token and that thing or that example.

#### Scenario: The colours of text as committed

- **WHEN** the entries of the five tokens of `color-text-` are read
- **THEN** each names `color-background-panel`, `color-background-shown` and `color-background-hover`, and `color-text-primary` and `color-text-quiet` alone name `color-background-raised` too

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

- **WHEN** the examples of the row of a setting and of the choice are read
- **THEN** a node with `color-background-raised` as its `:background` stands around each

#### Scenario: Each text of each example

- **WHEN** the check of the tokens reads each example of the default configuration in both appearances
- **THEN** each text and each sign stands on backgrounds that the entry of its colour names
