## MODIFIED Requirements

### Requirement: A character takes the cells that the engine gives it

The app draws each character in the cells that the engine counted for it, and measures no width of its own. A glyph that is wider than its cells is scaled down until it fits. A glyph that is narrower than the two cells of a wide character is scaled until it is as wide as they are or until its em square is as high as the row, whichever comes first, and is centred in its cells. The em square of a glyph is as high as the size of the text, and 0.88 of it stands above the baseline. Where the em square of such a glyph would stand above the row or below it, the glyph is moved down or up until it does not. A character of several code points, as the spec `engine` joins them, is drawn with all of them.

#### Scenario: A Hangul syllable among Latin letters

- **WHEN** a row holds `a한b`, and the engine counts one, two and one cells
- **THEN** `a` is drawn in column 1, `한` over columns 2 and 3, and `b` in column 4

#### Scenario: A glyph that is wider than its cells

- **WHEN** the engine counts one cell for a character whose glyph in the fallback font is two cells wide
- **THEN** the glyph is scaled down until it fits in the one cell
- **AND** the next character is drawn in the next column

#### Scenario: A glyph that is narrower than its cells

- **WHEN** a Hangul glyph is narrower than two cells of the first font
- **THEN** the glyph is centred in its two cells

#### Scenario: The row ends the growth of a glyph

- **GIVEN** a text of 14 points in Menlo and Apple SD Gothic Neo on a screen of scale 2, where a row is 16.5 points high, two cells are 17 points wide, and a Hangul glyph is 12.1 points wide
- **WHEN** three rows under each other hold `뷁`
- **THEN** each is drawn 1.18 times as large as the font gives it, and no part of it stands in the row of another

#### Scenario: The cells end the growth of a glyph

- **GIVEN** a row of 32 pixels with two cells of 16 pixels, and a text of 16 pixels
- **WHEN** a wide character has a glyph that is 12.8 pixels wide
- **THEN** it is drawn 1.25 times as large, over the whole width of its cells

#### Scenario: A glyph that is as wide as its cells

- **GIVEN** a font whose Hangul glyphs are as wide as two of its cells
- **WHEN** a row holds `한`
- **THEN** the glyph is drawn in the size and at the height that the font gives it

#### Scenario: A row that is lower than the text

- **GIVEN** a row of 32 pixels and a text of 64 pixels
- **WHEN** a wide character has a glyph that is narrower than its cells
- **THEN** it is drawn half as large, and its em square stands in the row

#### Scenario: A row with little room below the baseline

- **GIVEN** a row of 32 pixels whose baseline is 1 pixel above its lower end, with two cells of 16 pixels, and a text of 25.6 pixels
- **WHEN** a wide character has a glyph that is 8 pixels wide
- **THEN** it is drawn 1.25 times as large and 3 pixels higher than its baseline, and its em square stands in the row

#### Scenario: A letter of one cell in a low row

- **GIVEN** a row that is lower than the text
- **WHEN** a letter of one cell has a glyph that is as wide as its cell or narrower
- **THEN** it is drawn in the size and at the height that the font gives it

#### Scenario: A character of several code points

- **WHEN** a row holds `e` with U+0301, and a farmer of the code points U+1F9D1, U+200D and U+1F33E
- **THEN** the `e` is drawn with its accent in one cell, and the farmer as one picture in two cells
