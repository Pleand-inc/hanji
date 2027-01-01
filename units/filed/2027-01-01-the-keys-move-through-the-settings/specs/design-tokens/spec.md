## RENAMED Requirements

- FROM: `### Requirement: The line around the chosen folder can be seen`
- TO: `### Requirement: The line in the accent colour can be seen`

## MODIFIED Requirements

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
- **THEN** they hold the 21 colours and the 42 sizes of the two tables above, each with its value, and nothing else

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
- **THEN** each of the 63 tokens changes a property of an example or more, each changes properties of its kind alone, and the check passes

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
- **THEN** the first changes the `:color` of the mark of each row that waits, in the light and in the dark appearance, and no other property, and the second changes the `:padding` of each row of the list and of each line of the list and no other property

#### Scenario: The gap between the lines of a row is changed

- **WHEN** the token `spacing-lines` alone is changed, from 2 to 5
- **THEN** it changes the `:gap` between the name and the place text of each row of the list, between the name and the path of each row of a folder and between the lines of each row of a setting and of each row that opens something, and no other property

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
