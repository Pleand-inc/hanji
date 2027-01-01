## Purpose

The values of the look of the nodes that the default configuration of hanji builds: where they are written, how they are named, which values they have, what a colour of text may stand on, and the checks of the tokens.

The words of this spec:

- A token is a value of the look of a node with a name: a colour, a size of text, a width, a height, a padding, a gap or a radius.
- The files that build nodes are `components.scm`, `agent-list.scm`, `tab-bar.scm`, `find-bar.scm`, `settings-part.scm`, `first-start.scm`, `command-palette.scm` and `window.scm` of the default configuration. The file of the examples is `examples.scm`. The file `setting-values.scm` holds the names and the values that the settings offer, and the file `example-values.scm` the made-up options and searches that the examples show. Neither builds a node.
- An example is what the spec `lisp` declares with `define-example` and `define-window-example`.
- The catalogue is the file that the spec `catalog` describes.
- The checks of the tokens are tests of the repository. They read the default configuration and the catalogue, and no configuration of a user.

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
- **THEN** the first changes the `:color` of the mark of each row that waits, in the light and in the dark appearance, and no other property, and the second changes the `:padding` of each row of the list and of each line of the list and no other property

#### Scenario: The gap between the lines of a row is changed

- **WHEN** the token `spacing-lines` alone is changed, from 2 to 5
- **THEN** it changes the `:gap` between the name and the place text of each row of the list, between the name and the path of each row of a folder and between the lines of each row of a setting and of each row that opens something, and no other property
