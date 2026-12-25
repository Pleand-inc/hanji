# design-tokens

## Purpose

The values of the look of the nodes that the default configuration of hanji builds: where they are written, how they are named, which values they have, what a colour of text may stand on, and the checks of the tokens.

The words of this spec:

- A token is a value of the look of a node with a name: a colour, a size of text, a width, a height, a padding, a gap or a radius.
- The files that build nodes are `components.scm`, `agent-list.scm`, `tab-bar.scm`, `find-bar.scm`, `settings-part.scm` and `window.scm` of the default configuration. The file of the examples is `examples.scm`. The file `setting-values.scm` holds the names and the values that the settings offer, and the file `example-values.scm` the made-up options and searches that the examples show. Neither builds a node.
- An example is what the spec `lisp` declares with `define-example` and `define-window-example`.
- The catalogue is the file that the spec `catalog` describes.
- The checks of the tokens are tests of the repository. They read the default configuration and the catalogue, and no configuration of a user.

## MODIFIED Requirements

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
- **THEN** each of the 25 tokens changes a property of an example or more, each changes properties of its kind alone, and the check passes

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
- **THEN** the first changes the `:color` of the mark of each row that waits, in the light and in the dark appearance, and no other property, and the second changes the `:padding` of each row of the list and of each row of a setting and no other property

#### Scenario: The gap between the lines of a row is changed

- **WHEN** the token `spacing-lines` alone is changed, from 2 to 5
- **THEN** it changes the `:gap` between the name and the place text of each row of the list and between the two lines of each row of a setting, and no other property
