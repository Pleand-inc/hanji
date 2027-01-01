## MODIFIED Requirements

### Requirement: The row of a folder shows its name, its path and whether it is the chosen one

The row of a folder takes the folder, whether it is the chosen one, and the look. It is `size-folder` high, with corners of `radius-group` and `spacing-folder` before, between and after its children, which are centred in its height. It holds the name of the folder, as the spec `tabs` names it in the menu, at `text-body` in `color-text-primary`, `spacing-lines` under it the path at `text-small` in `color-text-quiet`, and at the right, in the width of a mark, `✓` for the chosen one and nothing for another. The chosen one stands on `color-background-raised`, under the pointer too, with a line of `color-border-accent` on each side, and its name is bold. Another has `color-background-page`, `color-background-hover` under the pointer, no line and a name of regular weight. A click runs `choose-start-folder` with the folder. It is read as its name and its path, and the chosen one with `고름` after them.

#### Scenario: The chosen folder and another one

- **WHEN** the row is built 440 points wide for `~/work/shop`, once as the chosen one and once not, in the dark appearance
- **THEN** both are 440 by 56 and show `shop` and `~/work/shop` at the same places, the first with `✓`, a bold name, `#222226` and a line of `#6f9cf3` on each of its four sides, and the second with no sign, `#18181a`, and `#34343a` under the pointer
- **AND** the first has `#222226` under the pointer too, and the second no line and a name of regular weight
- **AND** the first is read as `shop, ~/work/shop, 고름` and the second as `shop, ~/work/shop`, and the click of each names `choose-start-folder` with `~/work/shop`

#### Scenario: The places and the texts of the row

- **WHEN** the row is built 440 points wide for `~/work/shop` as the chosen one, in the dark appearance
- **THEN** it has corners of 10, its name starts 16 points from the left edge at 14 points in `#e6e6e8`, the path starts 2 points under the name at 12 points in `#adadb5`, and `✓` stands in the 14 points that end 16 points from the right edge
- **AND** the two lines together, and `✓`, have as much room over them as under them

#### Scenario: A folder that is not chosen in the light appearance

- **WHEN** the row is built 440 points wide for `~/work/shop` and not as the chosen one, in the light appearance
- **THEN** it has corners of 10 and `#ffffff`, and `#dedee4` under the pointer, and shows `shop` at 14 points in `#1d1d1f` and under it `~/work/shop` at 12 points in `#55555c`

#### Scenario: The home folder

- **WHEN** the row is built for `~/`
- **THEN** it shows `홈 폴더` and `~/`

#### Scenario: A path that does not fit

- **WHEN** the row is built with a path of 80 characters
- **THEN** the path ends with an ellipsis, its line ends 16 points before the place of `✓`, and `✓` stands where it stands with a short one
