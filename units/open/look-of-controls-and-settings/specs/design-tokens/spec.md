# design-tokens

## MODIFIED Requirements

### Requirement: The tokens have these values

| Token | Light | Dark |
| --- | --- | --- |
| `color-text-primary` | `#1d1d1f` | `#e6e6e8` |
| `color-text-quiet` | `#55555c` | `#adadb5` |
| `color-text-waiting` | `#8a4300` | `#f0a35c` |
| `color-text-error` | `#b3261e` | `#ff8a80` |
| `color-text-done` | `#1b642a` | `#7fd08a` |
| `color-background-panel` | `#f3f3f5` | `#232326` |
| `color-background-raised` | `#fbfbfc` | `#2a2a2e` |
| `color-background-shown` | `#dcdce2` | `#3f3f46` |
| `color-background-hover` | `#e8e8ec` | `#2e2e33` |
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
| `color-background-` | `:background`, `:hover-background` |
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

The entry of each token of `color-text-` in the catalogue names one token or more of `color-background-` that the colour may stand on. In each example, in each appearance, a text or a sign in that colour stands on such backgrounds only. It stands on the `:background` of the nearest node around it that has one, on the `:hover-background` of each node around it that has one, and, where no node around it has a `:background`, on `color-background-panel`. An example that is drawn on another background, such as `color-background-raised`, has a node with that background around it. The check of the tokens fails on a colour of text that names none, on one that names a thing that is no token of `color-background-`, and on a text of an example that stands on another background, and names the token and that thing or that example.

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

#### Scenario: A text without a background around it

- **WHEN** the entry of `color-text-done` names `color-background-shown` alone, and an example shows the words `완료` in that colour in a row without a `:background`, with no other node around it
- **THEN** the check fails and names the token and the example

#### Scenario: Each text of each example

- **WHEN** the check of the tokens reads each example of the default configuration in both appearances
- **THEN** each text and each sign stands on backgrounds that the entry of its colour names

### Requirement: A colour of text can be read on each background that it names

For each token of `color-text-`, each background that its entry names and each appearance, the contrast of the colour against the background, as WCAG 2 defines it, is 4.5 to 1 or more, without rounding. The check of the tokens fails on a lower ratio and names the two tokens, the appearance and the ratio.

#### Scenario: Each pair as committed

- **WHEN** the contrast of each of the five colours of text against each background that it names is computed for each appearance
- **THEN** each of the 34 ratios is 4.5 or more

#### Scenario: A ratio that is too low

- **WHEN** the check of the tokens runs with `color-text-quiet` as `#8a8a90` in the light appearance, whose ratio on `color-background-shown` is under 4.5
- **THEN** it fails and names `color-text-quiet`, `color-background-shown`, the light appearance and the ratio

#### Scenario: A ratio is not rounded

- **WHEN** a pair has the ratio 4.496
- **THEN** the check fails on it

