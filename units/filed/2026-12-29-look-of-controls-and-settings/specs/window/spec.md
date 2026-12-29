# window

## ADDED Requirements

### Requirement: A centred text stands in the middle of its place

The app draws a text with `:text-align :center` with as much room before its words as after them. A centred text that is longer than its place begins at the left edge of the place and closes with an ellipsis, as a text that is not centred does.

#### Scenario: Words that fit

- **WHEN** the centred text `닫기` of 12 points is drawn in a place 48 points wide
- **THEN** the middle of the drawn words is at most 1 point from the middle of the place

#### Scenario: Words that do not fit

- **WHEN** the text `다시 시작하기` of 12 points is drawn in a place 48 points wide, once centred and once not
- **THEN** both are drawn alike: they begin at the left edge of the place, close with `…`, and leave no letter outside the place

### Requirement: The centring of a text does not reach the field in its place

A field in which the person types, for the name of a tab or for the text of the find bar, draws its words over a centred text as it does over one that is not centred: words that fit begin at the left edge of the place, and of a name that is longer the part with the cursor is shown.

#### Scenario: The fields of a name and of the find bar over centred texts

- **GIVEN** a part `:agent-list` of the person that shows the name of the tab `결제` in a centred text, and a part `:find-bar` whose text with `:find-field #t` is centred
- **WHEN** the person edits that name, in a second case types into its field a name that is longer than the place, and in a third opens the find bar and types `error`
- **THEN** `결제`, and in the third case `error`, begins at the left edge of the place of its text while the field is open, and in the second case the field shows the end of the name with the cursor
- **AND** the name stands in the middle again after Escape
