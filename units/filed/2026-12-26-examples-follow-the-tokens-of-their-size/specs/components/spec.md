# components

## ADDED Requirements

### Requirement: An example takes its side from the token that gives it in the window

The height of each example of `목록의 줄` and of `설정의 줄` is the value of the token `size-row`, and the width of each example of `에이전트 목록` the value of `size-list`. A change of one of the two tokens changes these sides as it changes the window. Each other side stays as the table of "Each component has an example of each of its states" gives it, the width of an example of `목록의 줄` among them, also when the list is wider.

#### Scenario: A higher row and a wider list

- **WHEN** the default configuration is read with a `size-row` of 90, and in another case with a `size-list` of 300
- **THEN** in the first case the five rows of the window of `창/탭 여럿` and the 17 examples of the rows are 90 points high, and the examples of `목록의 줄` are 224 points wide and those of `설정의 줄` 464; in the second the rows of that window are as wide as a list of 300 points lets them be, 284, the three examples of the agent list are 300 points wide, two of them 480 points high and one 320, and the examples of `목록의 줄` stay 224 by 46

#### Scenario: The tokens as committed

- **WHEN** the default configuration is read as committed
- **THEN** each example has the size of the table: those of `목록의 줄` 224 by 46, those of `설정의 줄` 464 by 46, and those of the agent list 240 by 480 and 240 by 320
