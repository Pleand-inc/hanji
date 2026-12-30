## MODIFIED Requirements

### Requirement: The rows of a group stand on one raised surface

A group of the settings is a column as wide as its place on `color-background-raised`, with corners of `radius-group` and a padding of `spacing-row`. A line of `color-border-edge` stands around it with the same corners, and takes no room. Its rows stand under each other without a gap.

#### Scenario: A group in each appearance

- **WHEN** the settings are built in a place of 960 by 800 points with every option free, in the light appearance and in the dark one
- **THEN** each of the four groups has corners of 10, the background `#fbfbfc` in the light appearance and `#2a2a2e` in the dark one, and around it a line with corners of 10, of `#cfcfd6` in the light appearance and of `#3f3f46` in the dark one

#### Scenario: The places of the rows of a group

- **WHEN** the settings are built in a place of 960 by 800 points with every option free
- **THEN** the first group is 196 points high, its first row is 932 by 46 and starts 6 points from the left and from the upper edge of the group, and each further row starts where the row before it ends

#### Scenario: A panel in a colour of the person

- **WHEN** the file of lines holds `set color-background-panel #1e1e2e` and `set color-border-edge #45475a`, and the person opens the settings
- **THEN** the groups have the background `#1e1e2e`, as what is around them, and each has a line of `#45475a` around it
