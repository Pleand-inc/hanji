# Hangul fills its cells

## Why

Hangul is hard to read in the terminal: the syllables of one word stand as far apart as words do. A Hangul glyph of the fallback font is narrower than the two cells that a wide character takes. With Menlo and Apple SD Gothic Neo at 14 points a glyph is 12.1 points wide in cells of 17 points, which leaves 29% of each place empty.

## What changes

- A glyph that is narrower than the two cells of a wide character is drawn larger, until it is as wide as its cells or as high as its row. With the fonts above it is drawn 1.18 times as large.
- It is moved down or up as far as it needs to stay in its row.
- The same holds on macOS and on Windows, for each wide character: Hangul, Chinese characters, kana and wide signs.

## What stays

- The cells, the rows and what the engine counts. No column and no line of a program moves.
- A glyph that is wider than its cells is scaled down, and a character of one cell is drawn as before.
- A font whose wide glyphs are as wide as two of its cells, such as a font that was made for Hangul in a terminal, is drawn as before.
- The names, the lists and the buttons around the terminal, which are drawn without cells.

## Limits

- With the fonts above 16% of each place stays empty. A larger glyph would touch the row above or below.
- The strokes of a larger glyph are thicker by the same part.

## Capabilities

- `window`: "A character takes the cells that the engine gives it" says how large a narrower glyph is drawn.
