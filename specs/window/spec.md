# window

## Purpose

The app `hanji` shows the terminals of a holder in one window on macOS and gives them what the user types, so that a person works with agents in Korean and in English with less memory than the two programs that hanji replaces.

What the window holds is in the spec `tabs`, how it is described in the spec `lisp`, what a screen contains in the spec `engine`, and how the app talks to the holder in the spec `holder`. This spec says what the app does with a description and with rows: it lays them out, draws them and takes input.

These words have one meaning in this spec.

| Word | Meaning |
| --- | --- |
| description | What the configuration in force gives the app: the trees of nodes that the spec `lisp` defines, the options for the font and the colours, and the keys |
| region | A rectangle of the window: the agent list, the tab bar, the agent terminal or the drawer |
| program | What runs in a terminal and reads its input |
| focused terminal | The one terminal of the window that typed text goes to |
| composition | The text that an input method holds and has not confirmed, such as a Hangul syllable that can still take a letter |
| shown row | A row of a terminal that is on the window now |
| notice | One line of text that the app itself shows to the user |
| hidden window | A window of which no part can be seen: closed, minimised, on another space, or covered whole |

## Requirements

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

### Requirement: A missing glyph is looked for in the next font

The description names the font families in order. The app draws a character with the first family that has it, and with the font that macOS gives for it when none has.

#### Scenario: Hangul comes from the second family

- **WHEN** the families are Hack and Apple SD Gothic Neo, and a row holds `ls 한글`
- **THEN** `ls` is drawn in Hack and `한글` in Apple SD Gothic Neo

#### Scenario: No named family has the character

- **WHEN** a row holds an emoji that no named family has
- **THEN** it is drawn in its colours with the font that macOS gives

### Requirement: Text without a described font is in Menlo at 14 points

Without an installed family in the description the order of the families is Menlo, then Apple SD Gothic Neo. Without a size in the description the size is 14 points.

#### Scenario: No family is described

- **WHEN** the description names no family and no size, and a row holds `ls 한글`
- **THEN** `ls` is drawn in Menlo and `한글` in Apple SD Gothic Neo, at 14 points

#### Scenario: No described family is installed

- **WHEN** the description names the family Hack alone, Hack is not installed, and a row holds `ls 한글`
- **THEN** `ls` is drawn in Menlo and `한글` in Apple SD Gothic Neo

#### Scenario: A family is described without a size

- **WHEN** the description names the family Hack, which is installed, and no size
- **THEN** the text is drawn in Hack at 14 points

### Requirement: A family that is not installed is told in a notice

The app passes over a family of the description that is not installed, and a notice names it and what takes its place: the next installed family after it in the description, or the font of the system when none follows, and never a family that stands before it. When no family of the description is installed, Menlo takes its place. Several such families stand in one notice, with what takes the place of the first of them. The notice tells of something that happened, and appears once for each configuration that comes into force.

#### Scenario: A named family is not installed

- **WHEN** the description names the families Hack and Menlo, and Hack is not installed
- **THEN** the text is drawn in Menlo
- **AND** a notice says `Hack 글꼴을 찾지 못해서 Menlo 글꼴로 보여 주고 있어요`

#### Scenario: Two named families are not installed

- **WHEN** the description names the families Monaco, Hack, Menlo and Fira Code, and Hack and Fira Code are not installed
- **THEN** one notice says `Hack, Fira Code 글꼴을 찾지 못해서 Menlo 글꼴로 보여 주고 있어요`

#### Scenario: No installed family follows

- **WHEN** the description names the families Monaco and then Hack, and Hack alone is not installed
- **THEN** a notice says `Hack 글꼴을 찾지 못해서 시스템 글꼴로 보여 주고 있어요`

#### Scenario: Time passes after the notice of a font

- **WHEN** the notice about Hack appeared, and 6 s pass
- **THEN** the notice is gone, and the text is still drawn in Menlo

#### Scenario: The description is built again without the font

- **WHEN** the notice about Hack is gone, and the description is built again because a status changed
- **THEN** no notice about Hack appears

#### Scenario: Another configuration names the same font

- **WHEN** the notice about Hack is gone, and the user saves another configuration that names the families Hack and Menlo and comes into force
- **THEN** the notice about Hack appears once more

### Requirement: Hangul in letters looks like Hangul in syllables

The app draws a syllable that arrived as separate conjoining letters with the glyph of the composed syllable.

#### Scenario: A file name in decomposed form

- **WHEN** one row holds `한` as one code point and the next holds it as U+1112, U+1161 and U+11AB
- **THEN** both rows are drawn alike

### Requirement: Each cell is drawn by itself

The app joins no neighbouring characters into one glyph.

#### Scenario: A pair that a font would join

- **WHEN** a row holds `->` and `fi` in a font that has ligatures for both
- **THEN** four glyphs are drawn, each in its own cell

### Requirement: Lines and blocks of neighbouring cells touch

The app draws the box and block characters U+2500 to U+259F as shapes that reach the edges of their cells. Each keeps the form of its character.

#### Scenario: A frame around a text

- **WHEN** a program draws a box with `┌`, `─`, `│` and `└` and fills it with `█` at any font size from 6 to 72 points
- **THEN** no pixel of the background stands between two neighbouring parts of the box or between two neighbouring blocks

#### Scenario: The other lines and blocks

- **WHEN** a program sets two characters of U+2500 to U+259F beside or below each other whose forms both reach the edge between them, among them the other corners, the junctions, the heavy, double and dashed lines, the diagonals and the partial blocks
- **THEN** the two forms touch at that edge without a pixel of the background between them

#### Scenario: The shades

- **WHEN** a program writes `░`, `▒`, `▓` and `█` side by side
- **THEN** each covers more of its cell than the one before it, and no two look the same

### Requirement: The styles of a cell can be told apart

The app draws bold, faint, italic, reversed, hidden, struck out and overlined text, and the straight, double, curly, dotted and dashed underline in the colour that the program set. Two cells that differ in one of them alone look different. Where the font has no bold face, bold text has thicker strokes. Bold text keeps the colour that the program set, but for what the requirement `Bold text in a named colour is bright when the option asks for it` says.

#### Scenario: Each style by itself

- **WHEN** a program writes `a` plain, bold, faint, italic, reversed, hidden, struck out, overlined and with each of the five underlines
- **THEN** no two of these cells look the same

#### Scenario: The look of each style

- **WHEN** a program writes `a` in each of these styles
- **THEN** bold is drawn in the bold face of the font, faint paler than plain, italic slanted, reversed with the colours of the text and the background exchanged, hidden without a glyph, struck out with a line through it and overlined with a line above it
- **AND** the five underlines are one line, two lines, a wave, a row of dots and a row of dashes

#### Scenario: Two styles in one cell

- **WHEN** a program writes `a` in bold beside `a` in bold and italic, and `a` struck out beside `a` struck out and underlined
- **THEN** the two cells of each pair look different, and the second of each shows both styles

#### Scenario: Two underlines

- **WHEN** one word has a curly red underline and the next word a straight one without a colour
- **THEN** the first is drawn curly and red, and the second straight and in the colour of its text

#### Scenario: Each underline in a colour

- **WHEN** a program that writes in the default colour gives each of the five underlines the colour red
- **THEN** each underline is red, and the text above it has the default colour

#### Scenario: The font has no bold face

- **WHEN** a bold character stands in a font that has no bold face
- **THEN** it is drawn with thicker strokes in the same cells

#### Scenario: Bold text in a named colour

- **WHEN** the option `:bright-bold` is off, the named colours 1 and 9 differ, and a program writes bold text with `CSI 31 m`
- **THEN** the text is drawn in the named colour 1

### Requirement: Text does not blink

The app draws text with the blink style as text without it.

#### Scenario: Blinking text

- **WHEN** a program writes text with the blink style
- **THEN** the text is drawn without blinking, with the same pixels as the same text without the style

### Requirement: A direct colour is drawn as its sRGB value

A 24-bit colour that a program sets is drawn as that sRGB value.

#### Scenario: A direct colour

- **WHEN** a program sets the background of a cell to red 18, green 52, blue 86
- **THEN** the pixels of the background of that cell are red 18, green 52, blue 86 in sRGB

#### Scenario: A direct colour of a text and of an underline

- **WHEN** a program sets the colour of a text and that of its underline to red 18, green 52, blue 86
- **THEN** the pixels that a stroke of the text or the underline covers whole are red 18, green 52, blue 86 in sRGB

### Requirement: The named colours are those of the description

The 16 named colours, the default text and background, the cursor and the selection have the colours of the description.

#### Scenario: A named colour

- **WHEN** the description gives the named colour 1 the value `#951107`, and a program writes with `CSI 31 m`
- **THEN** the text is drawn in `#951107`

#### Scenario: The sixteen named colours

- **WHEN** the description gives the named colours 0 to 15 sixteen different values, and a program writes one letter in each of them
- **THEN** each letter is drawn in the value that the description gives its colour

#### Scenario: Text without a colour, the cursor and the selection

- **WHEN** the description gives colours for the default text, the default background, the cursor and the selection, and a program that sets no colour writes a text of which a part is selected
- **THEN** the text, its background, the cursor and the selection are each drawn in the colour that the description gives them

### Requirement: Only the default background lets the desktop through

The opacity of the description applies to cells with the default background alone. The background of a reversed cell is not the default one.

#### Scenario: A window that lets the desktop through

- **WHEN** the description gives an opacity of 0.78
- **THEN** a cell with the default background is drawn at 0.78
- **AND** a cell with a background of the program, and every glyph, is drawn opaque

#### Scenario: What else is drawn in a window that lets the desktop through

- **WHEN** the description gives an opacity of 0.78 and an opaque colour for the selection, the cursor, the agent list and the tab bar, and text on the default background is selected while a notice is shown
- **THEN** the selection, the cursor, the notice, the agent list and the tab bar are drawn opaque

#### Scenario: Reversed text without a colour

- **WHEN** the description gives an opacity of 0.78, and a program writes reversed text without setting a colour
- **THEN** the background of that text is drawn opaque in the default colour of the text

### Requirement: The colours follow the appearance of macOS

When the description gives colours for the light and for the dark appearance, the app draws with those of the appearance that macOS has, and changes them without a restart.

#### Scenario: macOS turns dark

- **WHEN** the description gives colours for the light and for the dark appearance, and macOS changes from light to dark
- **THEN** the terminals are drawn in the dark colours without a restart

#### Scenario: macOS turns light, with colours for the list and the tab bar

- **WHEN** the description gives the terminals, the agent list and the tab bar colours for each appearance, and macOS changes from dark to light
- **THEN** the terminals, the agent list and the tab bar are drawn in their light colours without a restart

### Requirement: The colours 16 to 255 are a cube and a row of greys

Of the 256 colours that a program names by a number, those above the 16 named ones are the same in every configuration. The colour 16 + 36 r + 6 g + b, with r, g and b from 0 to 5, has in its red, green and blue channel the level that r, g and b give: 0, 95, 135, 175, 215 and 255. The colours 232 to 255 are 24 greys, whose three channels are 8 for the first and 10 more for each next one.

#### Scenario: A colour of the cube

- **WHEN** a program writes with `CSI 38;5;110 m`
- **THEN** the text is drawn in red 135, green 175 and blue 215

#### Scenario: The lowest, the second and the highest level

- **WHEN** a program writes with `CSI 38;5;27 m`
- **THEN** the text is drawn in red 0, green 95 and blue 255

#### Scenario: A grey

- **WHEN** a program writes with `CSI 38;5;232 m`, and then with `CSI 38;5;255 m`
- **THEN** the first text is drawn with 8 in each channel, and the second with 238

### Requirement: The cursor has the shape that the program set

The cursor has the shape that the program set, or else the shape of the description.

#### Scenario: The program set a shape

- **WHEN** the description gives the cursor the shape of a block, and a program sends `CSI 6 SP q`
- **THEN** the cursor of its terminal is drawn as a bar

#### Scenario: The program set no shape

- **WHEN** the description gives the cursor the shape of an underline, and the program set none
- **THEN** the cursor is drawn as an underline

### Requirement: The cursor covers both cells of a wide character

A cursor on a wide character is as wide as its two cells, and the character can be read in it while the description gives no colour for the character under the cursor. A bar, which has no width of a cell, stands at the left edge of the first of them.

#### Scenario: The cursor on a syllable

- **WHEN** a block cursor stands on `한`
- **THEN** it covers two cells, and `한` can be read in it

#### Scenario: The other shapes on a syllable

- **WHEN** an underline, an outline and a bar stand on `한` in turn
- **THEN** the underline and the outline are as wide as its two cells, and the bar stands at the left edge of the first
- **AND** `한` can be read with each of them

### Requirement: The cursor is an outline where no key goes

The cursor is an outline in a terminal that is not focused and in a window that is not active, and in every terminal while an open question or text field of the app takes the keys.

#### Scenario: The focus moves to the drawer

- **WHEN** the user moves the focus from the agent terminal to the drawer
- **THEN** the cursor of the agent terminal becomes an outline and that of the drawer is filled

#### Scenario: The window is not active

- **WHEN** the user makes another app active while the window can be seen
- **THEN** the cursor of the focused terminal becomes an outline

#### Scenario: A question or a text field takes the keys

- **WHEN** a question of the app or the field for the name of a tab opens, and closes again
- **THEN** the cursor of the focused terminal is an outline while it is open, and filled after it

### Requirement: A hidden cursor is not drawn

The app draws no cursor in a terminal while its program hides it.

#### Scenario: The program hides the cursor

- **WHEN** a program sends `CSI ? 25 l`
- **THEN** no cursor is drawn in its terminal

### Requirement: Text is sharp on each screen

The app draws glyphs for the scale of the screen that the window is on.

#### Scenario: The window moves to a screen of scale 1

- **WHEN** the window moves from a screen of scale 2 to one of scale 1
- **THEN** the first frame on the new screen holds glyphs that were made for scale 1

#### Scenario: The window moves to a screen of scale 2

- **WHEN** the window moves from a screen of scale 1 to one of scale 2
- **THEN** the first frame on the new screen holds glyphs that were made for scale 2, and none that was kept from before

### Requirement: The user changes the size of the text

The user makes the text larger and smaller in steps of 1 point, and gives it the size of the description again. The size applies to every terminal of the window.

#### Scenario: The size changes

- **WHEN** the user makes the text one point larger
- **THEN** the shown terminals are drawn at the new size, and the columns and rows that now fit are told to the holder

#### Scenario: Back to the described size

- **WHEN** the description gives 14 points, and the user makes the text three points larger and then asks for the size of the description
- **THEN** the shown terminals are drawn at 14 points

#### Scenario: A smaller text

- **WHEN** the size is 14 points, and the user makes the text one point smaller
- **THEN** the shown terminals are drawn at 13 points

#### Scenario: A terminal that is shown after the change

- **WHEN** the user makes the text one point larger and then shows another tab
- **THEN** the terminals of that tab are drawn at the new size

### Requirement: The font size stays between 6 and 72 points

A step of the user does not make the text smaller than 6 points or larger than 72.

#### Scenario: A step beyond the largest size

- **WHEN** the size is 72 points and the user asks for a larger one
- **THEN** the size stays 72 points

#### Scenario: A step below the smallest size

- **WHEN** the size is 6 points and the user asks for a smaller one
- **THEN** the size stays 6 points

### Requirement: The glyphs kept take at most 20 MB

The app keeps the glyphs it made for later frames, and gives up kept glyphs before they take more than 20 MB. The 20 MB are the bytes that are free again when the app gives up all of them. The bitmaps of glyphs that macOS keeps for itself are not among them, and count in the memory of the app. A screen that needs more glyphs than that is still drawn whole.

#### Scenario: Every Hangul syllable passes over the screen

- **WHEN** a program writes the 11,172 composed syllables in each of bold, italic and plain
- **THEN** the kept glyphs never take more than 20 MB
- **AND** each frame shows every character of its rows

#### Scenario: The same text is drawn again

- **WHEN** a frame was drawn whose glyphs take less than 20 MB together, and the next frame holds the same characters in other rows
- **THEN** the app makes no glyph for the next frame

#### Scenario: The app gives up the glyphs it kept

- **WHEN** the 11,172 composed syllables were drawn in each of bold, italic and plain, and the app gives up all glyphs that it kept
- **THEN** at most 20 MB of its footprint are free again
- **AND** the bitmaps that macOS keeps of these glyphs are still in the footprint of the app

#### Scenario: One screen needs more than is kept

- **WHEN** one screen shows so many different emoji at 72 points and scale 2 that their glyphs take more than 20 MB together
- **THEN** the frame shows each of them whole, and the kept glyphs never take more than 20 MB

### Requirement: The window changes to another holder in one frame

A window shows one holder at a time, and how another one is chosen is in the spec `remote`. When the app has the tabs and the shown screens of the chosen holder, the agent list, the tab bar and the terminals change to it in one frame. Until then the window goes on showing the holder before, its focused terminal gets the keys, and a command acts on that holder.

#### Scenario: Another computer is chosen

- **WHEN** the window shows the tabs of this computer, and the user chooses 회사 맥
- **THEN** no frame shows a tab or a row of both computers

#### Scenario: The tabs and the screens of the other computer are there

- **WHEN** the user chose 회사 맥, and the app has got its tabs and the screens of the terminals to be shown
- **THEN** the next frame shows the agent list, the tab bar and the terminals of 회사 맥, with their rows

#### Scenario: The channel is open and the screens are missing

- **WHEN** the channel to 회사 맥 is open and its tabs arrived, and the user types `a` before the screens arrive
- **THEN** the agent list, the tab bar and the terminals are still those of this computer, and the program of its focused terminal gets `a`

#### Scenario: A command before the change

- **WHEN** the user chooses 회사 맥 and presses Command-T before the window changed
- **THEN** the holder of this computer is asked for a new tab, and that of 회사 맥 is not

#### Scenario: The user types before the change

- **WHEN** the user chooses 회사 맥 and types `a` before its channel is open
- **THEN** the program of the terminal that is still shown gets `a`, and no program of 회사 맥 gets it

### Requirement: The children of a node lie one after another

The children of a row lie beside each other and those of a column below each other, in their order, and no two of them share a point.

#### Scenario: A row

- **WHEN** a row holds a child of 200 points and then one of 100 points
- **THEN** the second begins at the right edge of the first, at the same height

#### Scenario: A column

- **WHEN** a column holds a child of 200 points and then one of 100 points
- **THEN** the second begins at the lower edge of the first, at the same left edge

### Requirement: Nodes share the room of the node around them

A child has the size that the description gives it. Without one, a child with a share begins at 0, a text has the size that the spec `lisp` gives it, and another node has the size of its children. A child with a percentage, in a node that has the size of its children in that direction, counts as a child without a size. What is left over goes to the children with a share, in proportion to their shares. Where no child has one, it stays empty after the last child.

#### Scenario: Two shares

- **WHEN** a row of 1000 points holds a child of 200 points, one with the share 1 and one with the share 3
- **THEN** the three are 200, 200 and 600 points wide

#### Scenario: A percentage

- **WHEN** a column of 800 points holds a child with a height of 40 percent and one with the share 1
- **THEN** the two are 320 and 480 points high

#### Scenario: A percentage in a node without a size

- **WHEN** a column of 800 points holds a row without a height and without a share, whose one child has a height of 50 percent and holds a node that is 20 points high
- **THEN** the child and the row are 20 points high

#### Scenario: A size and a share

- **WHEN** a row of 1000 points holds a child of 200 points with the share 1 and a child with the share 1 and without a width
- **THEN** the first is 600 points wide and the second 400

#### Scenario: Nodes without a size

- **WHEN** a row of 300 points holds a column without a width, whose one child is 100 points wide, and a text without a width
- **THEN** the column is 100 points wide, and the text has the other 200, as the spec `lisp` says

#### Scenario: A child with a share holds something

- **WHEN** a row of 1000 points holds two children with the share 1 and without a width, and the first of them holds a node of 200 points
- **THEN** both are 500 points wide

#### Scenario: No child has a share

- **WHEN** a row of 1000 points holds two children of 200 points without a share
- **THEN** both are 200 points wide, and the last 600 points of the row are empty

### Requirement: What does not fit in a node is cut at its edge

The app draws nothing of a node outside the node around it, and the part that is cut off takes no click.

#### Scenario: More than there is room for

- **WHEN** a row of 300 points holds two children of 200 points
- **THEN** the first is drawn whole and the second for 100 points, and nothing is drawn outside the row

#### Scenario: A click where a child was cut off

- **WHEN** a child of that row with a command would reach over another node, and the user clicks on the other node where the child was cut off
- **THEN** the command of the child does not run

### Requirement: The drawer has whole rows

The description puts the drawer under the agent terminal: both are children of one column, and the drawer comes after the agent terminal. A description that puts it elsewhere is an error of the configuration, as the spec `lisp` says. An open drawer has whole rows of the tab, as many as the spec `tabs` says. A height that the description gives the drawer stands in the place of the default share alone, and the least height of that spec holds for it too. The agent terminal has the other rows, above the drawer. A closed drawer has no height.

#### Scenario: The drawer opens

- **WHEN** the default configuration is in force, and the user opens the drawer
- **THEN** the drawer has the lowest rows of the tab, as many as the spec `tabs` says, and the agent terminal the others above it

#### Scenario: The description gives another height

- **WHEN** the description gives the drawer 50 percent of a tab of 41 rows, and the user opens it
- **THEN** the drawer has the lower 20 rows, and the agent terminal the 21 above it

#### Scenario: The description gives almost no height

- **WHEN** the description gives the drawer 1 percent of a tab of 40 rows, and the user opens it
- **THEN** the drawer has 5 rows, and the agent terminal the 35 above it

#### Scenario: The drawer closes

- **WHEN** the user closes the drawer
- **THEN** the agent terminal has all rows of the tab

#### Scenario: The drawer is beside the agent terminal

- **WHEN** the part `:window` of the configuration that the user saves gives `(row (agent-terminal :grow 1) (drawer :width 400))`
- **THEN** the configuration does not come into force, and `hanji check` reports the error
- **AND** no frame shows the drawer beside the agent terminal

### Requirement: A list that is too long scrolls

A `scroll` node shows the part of its children that fits, and the wheel moves it while the pointer is over it. It stops at its first and at its last child.

#### Scenario: The pointer is over the list

- **WHEN** 40 tabs do not fit in the agent list, and the user turns the wheel down over it
- **THEN** the list shows rows that lie further down

#### Scenario: The wheel is turned up

- **WHEN** the agent list is scrolled down by 5 rows, and the user turns the wheel up over it
- **THEN** the list shows rows that lie further up

#### Scenario: The wheel is turned past an end

- **WHEN** the user turns the wheel over the agent list on and on, first down and then up
- **THEN** the list stops with its last row at the lower edge, and then with its first row at the upper edge

#### Scenario: The pointer is elsewhere

- **WHEN** 40 tabs do not fit in the agent list, and the user turns the wheel over the agent terminal
- **THEN** the same rows of the list are in view

### Requirement: A scrolled list keeps its position

A `scroll` node keeps its position, counted from its first child, when the description is built again. When fewer children are left, it moves back as far as is needed to leave no empty room below the last one.

#### Scenario: A status changes while the list is scrolled

- **WHEN** the agent list is scrolled down by 5 rows and the status of an agent changes
- **THEN** the same rows are in view

#### Scenario: Tabs close while the list is scrolled

- **WHEN** the agent list is scrolled down by 5 rows, and so many tabs close that all rows fit
- **THEN** all rows are in view, with the first at the upper edge

### Requirement: The list moves to the row of the shown tab

When the shown tab changes, the agent list moves as little as is needed to show the row of that tab.

#### Scenario: A tab outside the view is shown

- **WHEN** 40 tabs do not fit in the agent list, and the user shows the last one with a key
- **THEN** the row of that tab is in view

#### Scenario: A tab just below the view is shown

- **WHEN** the rows 1 to 20 of 40 are in view, and the user shows the tab of row 21 with a key
- **THEN** the rows 2 to 21 are in view

#### Scenario: A tab inside the view is shown

- **WHEN** the agent list is scrolled, and the user shows with a key a tab whose row is in view
- **THEN** the list does not move

### Requirement: The agent terminal keeps 20 columns

When the description leaves the agent terminal fewer than 20 columns, the app narrows the other nodes beside it, each by the same part of its width. When the window is too narrow for 20 columns, the agent terminal and an open drawer take its whole width.

#### Scenario: A list as wide as the window

- **WHEN** the description gives the agent list the whole width of the window
- **THEN** the list is narrowed until the agent terminal has 20 columns

#### Scenario: Two nodes beside the agent terminal

- **WHEN** the description gives the agent list 600 points at the left and another column 200 points at the right in a window of 800 points, and 20 columns take 200 points
- **THEN** the list is 450 points wide, the other column 150, and the agent terminal has 20 columns

#### Scenario: Large text in a small window

- **WHEN** the window is 480 by 320 points, the text 72 points, and the drawer is open
- **THEN** the agent terminal and the drawer take the whole width of the window with the columns that fit

### Requirement: The agent terminal keeps 5 rows

When the description leaves the agent terminal fewer than 5 rows, the app lowers the drawer. In a tab of fewer than 10 rows the agent terminal has at least half of them. The nodes above and below the terminals are lowered, each by the same part of its height, until the tab has 5 rows. When the window is too low for 5 rows, the terminals take its whole height.

#### Scenario: A drawer as high as the window

- **WHEN** the description gives the drawer the whole height of the window
- **THEN** the drawer is lowered until the agent terminal has 5 rows

#### Scenario: A tab of 8 rows

- **WHEN** the description gives the drawer the whole height of a tab of 8 rows
- **THEN** the drawer is lowered until the agent terminal has at least 4 rows

#### Scenario: A tab bar as high as the window

- **WHEN** the description gives the tab bar the whole height of the window, and the drawer is closed
- **THEN** the tab bar is lowered until the agent terminal has 5 rows

#### Scenario: Large text in a low window

- **WHEN** the window is 480 by 320 points, the text 72 points, and the drawer is closed
- **THEN** the agent terminal takes the whole height of the window with the rows that fit

### Requirement: The window is never smaller than 480 by 320 points

The user cannot make the window narrower than 480 points or lower than 320 points.

#### Scenario: The user makes the window small

- **WHEN** the user drags the corner of the window below 480 points of width and below 320 points of height
- **THEN** the window stays 480 points wide and 320 points high

### Requirement: A new value moves nothing around it

A change of a text or of a status alone moves no other node of the agent list or of the tab bar.

#### Scenario: A status or a name changes

- **WHEN** the status of an agent goes from `working` to `blocked`, or the name of a tab becomes longer
- **THEN** the rectangles of all other nodes of the window are the same as before

### Requirement: A text that is too long closes with an ellipsis

A text that is longer than its place is cut at its end after a whole character, and closes with `…`.

#### Scenario: A long name

- **WHEN** the name `로그인 화면을 고치는 일` does not fit in its place
- **THEN** its beginning is shown, and `…` after the last syllable that fits

### Requirement: A region appears in one step

The app shows the result of an action in one frame and slides or fades nothing.

#### Scenario: The drawer opens at once

- **WHEN** the user opens the drawer
- **THEN** no frame shows the drawer at another height than its own, or fainter than it stays

#### Scenario: Other actions

- **WHEN** the user closes the drawer, or shows a tab whose row is outside the view of the agent list
- **THEN** one frame shows the window before the action and the next one its whole result, with the list at the row of the tab

### Requirement: A click is a press and a release on one node

A node that runs a command on a click runs it when the left button was pressed without Control and released over that node, and no drag of a tab began between them. The middle button runs nothing, and what the right button and the left one with Control run is in the requirement `A secondary click runs the command that a node has for it`. When its part was built again between the press and the release, the node under the release counts as that node only when it runs the same command with the same arguments.

#### Scenario: A part is built again under a held button

- **GIVEN** three tabs, and a button pressed over the node that closes the second
- **WHEN** the first tab closes, the tab bar is built again so that the node that closes the third is under the pointer, and the user releases
- **THEN** no tab is closed

#### Scenario: The same node is built again under a held button

- **GIVEN** a button pressed over the tab `결제`, which is not shown
- **WHEN** the status of another tab changes, so that the part is built again with `결제` in its place, and the user releases
- **THEN** `결제` is shown

#### Scenario: The release is over the same node

- **WHEN** the user presses on a tab that is not shown, and releases over it
- **THEN** that tab is shown

#### Scenario: The pointer leaves before the release

- **WHEN** the user presses on a tab, moves off it and releases
- **THEN** no tab is switched

#### Scenario: Another button

- **WHEN** the user presses and releases the right or the middle button over a tab that is not shown
- **THEN** no tab is switched

#### Scenario: The left button with Control

- **WHEN** the user presses and releases the left button with Control held over a tab that is not shown
- **THEN** no tab is switched

### Requirement: A node under the pointer shows its colour for that

While the pointer is over a node with a colour for that, and the window is active, its background has that colour, and nothing moves. A node over which something lies that a press would reach in its place, which are a question, the panel of the computers and a notice, is not under the pointer.

#### Scenario: The pointer passes a row

- **WHEN** the pointer moves over a row of the agent list that has a colour for this, and off it again
- **THEN** the background of the row has that colour while the pointer is over it
- **AND** the rectangles of all nodes stay the same

#### Scenario: Something lies over the row

- **WHEN** the pointer moves over a row of the agent list while a question is open, and in another case while the panel of the computers is open, and in a third case over a notice that covers a button of the settings
- **THEN** the row and the button keep the background that they have without the pointer

#### Scenario: The window is not active any more

- **WHEN** the pointer stands on a row that has its colour for this, and another app becomes active
- **THEN** the row has the background that it has without the pointer

### Requirement: A double click is two clicks on one node

Two clicks on one node within the time that the user set in macOS for a double click are a double click. The first click runs the command that the node has for a click, and the second the one that it has for a double click. A node counts as the same after the description was built again when the node under the pointer has the same command for a double click. A node that has none takes each click by itself. The click after a double click begins anew.

#### Scenario: A row is clicked twice

- **WHEN** a row has a command that shows its tab for a click and one that edits its name for a double click, and the user clicks it twice
- **THEN** the tab is shown once, and then its name is edited

#### Scenario: The first click changes the list

- **WHEN** the first click shows the tab of the row, and the agent list is drawn with another background for that row before the second click
- **THEN** the second click edits the name

#### Scenario: Two clicks that do not belong together

- **WHEN** the second click comes later than the time of macOS, or on another row
- **THEN** each click shows the tab of its row, and no name is edited

#### Scenario: A node without a command for a double click

- **WHEN** a node has a command for a click alone, and the user clicks it twice
- **THEN** that command runs twice

#### Scenario: Three clicks

- **WHEN** a node has both commands, and the user clicks it three times, each time within the time of macOS after the click before
- **THEN** the command for a click runs at the first and at the third click, and the one for a double click at the second alone

### Requirement: A name is edited in the place of its text

The field for the name of a tab takes the rectangle of the text that shows this name, and moves no other node. When several texts show it, the first one in the agent list has the field, or else the first one in the window. A `scroll` node around the text scrolls until the field is in view. Of a name that is longer than the field, the part with the cursor is shown. Which texts show a name is in the spec `lisp`, and what the keys do in the field is in the spec `tabs`.

#### Scenario: The field opens

- **WHEN** the user edits the name of a tab that the tab bar and the agent list both show
- **THEN** the field stands in the agent list, in the rectangle that the name had there
- **AND** the rectangles of all other nodes are the same as before

#### Scenario: The agent list shows no name

- **WHEN** the tab bar alone shows the name of the tab, and the user edits it
- **THEN** the field stands in the tab bar, in the rectangle that the name had there

#### Scenario: The row is outside the view

- **WHEN** the agent list is scrolled away from the shown tab, and the user edits the name of that tab with a key
- **THEN** the list scrolls until the field is in view

#### Scenario: Two texts of one region show the name

- **WHEN** two texts of the agent list show the name, or none there and two of the tab bar, and the user edits it
- **THEN** the field stands in the first of the two, and the second shows the name from before

#### Scenario: A name that is longer than the field

- **WHEN** the user types a name into the field that is longer than its rectangle
- **THEN** the field shows the end of the name with the cursor and the last letter

### Requirement: The field for a name stays while a text shows the name

The field for the name of a tab keeps what was typed when the description is built again, and closes without a new name when no text shows the name any more.

#### Scenario: A status changes while a name is edited

- **WHEN** the user typed `결제` into the field, and the status of an agent changes
- **THEN** the field still holds `결제` and takes the next key

#### Scenario: The agent list goes away while a name is edited

- **WHEN** the description is built again without a text that shows the name
- **THEN** the field is closed, the name of the tab is the one from before, and the next key goes to the focused terminal

### Requirement: A notice moves nothing and takes no key

A notice is drawn over what the window shows. The regions and the focus stay as they are.

#### Scenario: A notice while the user types

- **WHEN** a notice appears while the user types into the agent terminal
- **THEN** each key goes to the agent terminal
- **AND** no new room is told for a terminal

#### Scenario: The place of a notice

- **WHEN** a notice appears
- **THEN** what lies outside its box is drawn as before

### Requirement: A notice leaves by itself

A notice of something that happened leaves after 6 seconds, and a notice of a state stays as long as the state lasts.

#### Scenario: A notice of something that happened

- **WHEN** a notice says that a copy was refused, and 6 s pass
- **THEN** the notice is gone, and what lay below it can be read again

#### Scenario: The 6 seconds are not over

- **WHEN** a notice says that a copy was refused, and 5 s pass without a click and without another notice
- **THEN** the notice is still shown

#### Scenario: A notice of a state

- **WHEN** a notice says that the connection to the holder is lost, and the connection comes back after 30 s
- **THEN** the notice is shown for these 30 s and is gone after them

### Requirement: The latest notice covers an earlier one

One notice is shown at a time, the latest. An earlier one is shown again when the later one left and its state still lasts.

#### Scenario: Both notices have something to tell

- **WHEN** a notice says that the tabs cannot be saved, and a copy is refused
- **THEN** the notice about the copy is shown at once, and no part of the one about the tabs beside it

#### Scenario: Two notices

- **WHEN** a notice says that the tabs cannot be saved, a copy is refused, and 6 s pass
- **THEN** the notice about the tabs is shown again

#### Scenario: The earlier state ended meanwhile

- **WHEN** a notice says that the tabs cannot be saved, a copy is refused, the tabs are saved 2 s later, and 6 s pass
- **THEN** no notice is shown

### Requirement: A click takes a notice away

A click on a notice removes it, also while the state that it tells of lasts. It comes back only when that state ended and began again. The click does nothing else.

#### Scenario: The state still lasts

- **WHEN** the tabs cannot be saved, and the user clicks the notice that says so
- **THEN** the notice is gone, what lay below it can be read, and the program below it gets no click

#### Scenario: A node or another terminal lies below the notice

- **WHEN** the agent terminal is focused, and the user clicks a notice where it covers the drawer, or a node with a command
- **THEN** the notice is gone, the agent terminal is still focused, and no command runs

#### Scenario: The state goes on after the click

- **WHEN** the user clicked away the notice that the tabs cannot be saved, the holder fails to save them once more, a copy is refused, and 6 s pass
- **THEN** the notice about the tabs does not come back

#### Scenario: The state begins again after the click

- **WHEN** the user clicked away the notice that the tabs cannot be saved, the tabs are saved, and later they cannot be saved again
- **THEN** the notice about the tabs is shown

### Requirement: A notice stands in a box at the top of the terminals

A notice stands in a box of its own in the middle of the place of the terminals, 8 points below its upper edge, or 8 points below the find bar when that stands there. The box is as wide as its widest line needs, with 8 points or more of its colour on each side of that line. The width that words need is reckoned from the kinds of their letters, and gives no letter of ASCII and no syllable of Hangul less than it is drawn with. Each line stands in the middle of the width of the box. Words that need more than 480 points, or more than the place gives, go on in a further line, and are cut with `…` only where one word alone is too wide. The box has the colour of the text of the terminals, and its words have the colour of their background, in the font of the app. When the description of the window places no terminal, the whole window is that place.

#### Scenario: A short sentence beside the list

- **WHEN** the notice `복사하지 못했어요` appears in a window that is 1,200 points wide and shows the list beside a tab
- **THEN** the box stands in the middle between the list and the right edge of the window, 8 points below its upper edge
- **AND** it shows these words whole, with as much room before them as after them, between 8 and 30 points
- **AND** it has the colour of the text of the terminals, and shows the words in the colour of their background and in the font of the app

#### Scenario: The buttons under the list

- **GIVEN** a window with the default configuration and a tab whose agent has ended
- **WHEN** a notice appears
- **THEN** the line `새 탭` and the button `▾` over the tabs, the line `설정` under them and the box that tells of the end are drawn whole

#### Scenario: A long sentence

- **WHEN** a notice says `명령을 찾지 못했어요: claude. 설치하거나 설정 파일에서 새 탭의 명령을 바꿔 주세요` in a window that is 480 points wide
- **THEN** its words are read whole, in more than one line

#### Scenario: A long sentence in a wide window

- **WHEN** a notice whose words need 700 points in one line appears in a window that is 1,200 points wide
- **THEN** its words stand in two lines, neither of them wider than 480 points
- **AND** the middle of each line is the middle of the box, and the longer one has between 8 and 30 points on each side

#### Scenario: A long sentence in one line

- **WHEN** the notice `폴더를 열 수 없어요: ~/work/gone. 설정에서 시작 폴더를 바꿔 주세요` appears in a window that is 1,200 points wide
- **THEN** it is read whole in one line, with as much room before it as after it, between 8 and 30 points

#### Scenario: A word of the widest letters

- **WHEN** a notice holds the name of a folder of 20 letters `W`
- **THEN** the name is read whole

#### Scenario: A word that is wider than the box

- **WHEN** a notice holds the path of a folder that needs 600 points, and words after it
- **THEN** the path stands in a line of its own that closes with `…`, and the words after it are read whole in the next line

#### Scenario: The find bar is open

- **WHEN** the find bar stands over the first rows of the terminal, and a notice appears
- **THEN** the box stands 8 points below the find bar, and the text of the find bar can be read

#### Scenario: A window without a terminal

- **WHEN** the description of the window places no terminal, and a notice appears
- **THEN** the box stands in the middle of the width of the window, 8 points below its upper edge

### Requirement: A notice leaves open settings and an open panel usable

While the settings or the panel for other computers is open, a notice stands 8 points above the lower edge of the place of the terminals, whichever side it had before. While the first start stands, it stands 8 points above the lower edge of the window, and covers what lies there until it goes or is clicked away. After they are closed, it stands on its own side again.

#### Scenario: A choice that cannot be saved

- **WHEN** the settings are open in a narrow window, and a choice cannot be saved
- **THEN** the notice stands at the lower edge, and the title of the settings and the button `닫기` can be read and pressed

#### Scenario: The panel for other computers opens under a notice

- **GIVEN** a notice at the top that says that the tabs cannot be saved
- **WHEN** the person opens the panel for other computers, and closes it later
- **THEN** the notice stands at the lower edge while the panel is open, and at the top after that

#### Scenario: A notice over the first start

- **WHEN** the first start stands in a window of 960 by 800 points, and a notice comes
- **THEN** the notice stands 8 points above the lower edge of the window, and the title, the folders and `시작` can be read and pressed

#### Scenario: A notice over the first start in a low window

- **WHEN** a notice stands over the first start in a window of 480 by 320 points, whose wheel was turned to the end, and the person clicks the notice and then `시작`
- **THEN** the notice is gone after the first click, and the second does what `시작` does

### Requirement: A notice does not cover the cursor when it comes

When a notice comes and its box would cover a part of the row in which the cursor of the focused terminal stands, it stands 8 points above the lower edge of the place of the terminals instead, or 8 points above the find bar when that stands there. It stays on its side until it leaves, also when the cursor moves. A notice that a later one covered comes again when the later one leaves. While a text stands in a terminal in the place of a program that has ended or did not start, a notice stands at the top.

#### Scenario: A shell that has just started

- **WHEN** the quick terminal shows the prompt of its shell in the first row, and a notice appears
- **THEN** the box stands 8 points above the lower edge, and the prompt and what the user types can be read

#### Scenario: The find bar stands over the last rows

- **WHEN** the cursor is in the first row, the find bar stands over the last rows, and a notice appears
- **THEN** the box stands 8 points above the find bar

#### Scenario: The cursor of the terminal without the keyboard

- **WHEN** the drawer has the keyboard, the cursor of the agent is in the first row, and a notice appears
- **THEN** the box stands at the top

#### Scenario: A shell that ended at its start

- **WHEN** the shell of the quick terminal ended at its start with its cursor in the first row, and a notice appears
- **THEN** the box stands at the top, and the text that says how to start the shell again can be read

#### Scenario: The cursor moves while the notice is shown

- **WHEN** a notice stands at the lower edge, and the output of a command moves the cursor down
- **THEN** the notice stays at the lower edge until it leaves
- **AND** the next notice stands at the top, and stays there when the cursor moves to the first row

#### Scenario: A notice is shown again

- **GIVEN** a notice at the top that says that the tabs cannot be saved, and a later one that covers it
- **WHEN** the cursor moves to the first row, and the later notice leaves
- **THEN** the notice about the tabs stands at the lower edge

#### Scenario: A hidden cursor

- **WHEN** the program of the focused terminal hides the cursor in the first row, and a notice appears
- **THEN** the box stands at the top

### Requirement: A key goes to one place

A pressed key goes to the first of these that takes it, and to no other:

1. a drag of a tab that goes on, which takes Escape alone;
2. an open menu of a command, an open question or an open text field of the app, of which the field of the find bar takes the keys that the spec `finding` names, and that of the command palette those that the spec `command-palette` names;
3. a binding of the configuration that holds in every app;
4. the first start, which leaves a key with Command to the menu, takes every other key, and does something for Return and for the keys of the spec `moving-by-keys` alone;
5. a binding of the configuration;
6. the menu, when Command is held;
7. the open settings, which take every key that is left and do something for Escape and for the keys of the spec `moving-by-keys` alone, and the open find bar, which does nothing with it;
8. the program, when Control is held;
9. the input method, except for a key with Option that stands for Alt while no composition is open;
10. the program.

On macOS the key that the person gave to the service of hanji comes before all of these, as the spec `quick-terminal` says.

A key with Command that nothing takes does nothing, and no program gets a key with Command.

#### Scenario: A question is open

- **WHEN** the app asks whether to paste several lines, and the user presses Escape
- **THEN** the question closes as if `취소` was pressed, and the program gets nothing

#### Scenario: A text field is open

- **WHEN** the field for the name of a tab is open, and the user presses `a`
- **THEN** the field takes the `a`, and no program gets it

#### Scenario: The configuration binds a key that the field uses

- **WHEN** the configuration binds Option with the left arrow, and the user presses it in the field for the name of a tab
- **THEN** the cursor of the field goes back by a word, and the command does not run

#### Scenario: The configuration binds a key of the menu

- **WHEN** the configuration binds Command-C to an action of its own, and the user presses it
- **THEN** that action runs, and nothing is copied

#### Scenario: The configuration binds keys of the program and of the input method

- **WHEN** the configuration binds Control-G and Option-Return, and the user presses the first, and the second while the composition is `한`
- **THEN** the command of each runs, the program gets `한` and neither key, and no choice of Hanja opens

#### Scenario: The menu takes a key

- **WHEN** Command-C is not bound by the configuration, and the user presses it with a selection
- **THEN** the selection is copied, and the program gets nothing

#### Scenario: A Command key that nothing is bound to

- **WHEN** the user presses Command-U, which neither the configuration nor the menu knows, while the program uses the kitty keyboard protocol
- **THEN** the program gets no byte

#### Scenario: Control goes past the input method

- **WHEN** the input source is Korean and the user presses Control-C
- **THEN** the program gets Control-C, and the input method gets no key

#### Scenario: Option goes past the input method

- **WHEN** Option stands for Alt, the input source is Korean, no composition is open, and the user presses Option-B
- **THEN** the program gets the key, and the input method gets none

#### Scenario: The input method takes a key

- **WHEN** the input source is Korean and the user presses the key `ㅎ`
- **THEN** a composition begins, and the program gets nothing

#### Scenario: The input method leaves a key

- **WHEN** no composition is open and the user presses the up arrow
- **THEN** the program gets the up arrow once

#### Scenario: The settings are open

- **WHEN** the settings are open, and the user presses `a`, Control-C, Return and the key `ㅎ`, and then `cmd+t`
- **THEN** no program gets a byte and no composition begins for the first four, and `cmd+t` opens a tab

#### Scenario: Escape while the settings are open

- **WHEN** the settings are open, and the user presses Escape
- **THEN** the settings close, and no program gets a byte

#### Scenario: Keys under the first start

- **GIVEN** a holder with one tab, and a window that shows the first start
- **WHEN** the user presses `a`, Control-C, Escape, the key `ㅎ`, `cmd+t` and `cmd+o`, and then `cmd+,`
- **THEN** nothing happens for the first six: no program gets a byte, no composition begins, no tab and no menu opens, and the first start stands. `cmd+,` opens the settings

#### Scenario: Return under the first start

- **WHEN** the first start stands, and the user presses Return with Shift held, and then Return alone
- **THEN** the first does nothing, and the second does what `시작` does

#### Scenario: The key of the quick terminal under the first start

- **WHEN** the first start stands, and the user presses the key that the configuration binds to the quick terminal in every app
- **THEN** the quick terminal is shown

#### Scenario: Keys during a drag

- **WHEN** the user drags a row while the settings are open and presses Escape, and in another drag beside a terminal with the keyboard presses `a` and then Escape
- **THEN** each Escape ends the drag, the settings stay open after the first, and the program of the terminal gets the `a` and no byte for Escape

#### Scenario: The find bar is open

- **WHEN** the find bar is open, and the user presses `a` and then Control-C
- **THEN** the field of the find bar holds `a`, nothing happens for Control-C, and no program gets a byte

### Requirement: An open question takes every key

While a question of the app is open, it takes every key. A key that the question does not name does nothing: it reaches no program, and runs no command and no item of the menu.

#### Scenario: A letter

- **WHEN** the app asks whether to paste several lines, and the user presses `y`
- **THEN** the question stays open, and no program gets the `y`

#### Scenario: A key of a command and a key of the menu

- **WHEN** the app asks whether to paste several lines, and the user presses Command-T and then Command-Q
- **THEN** the question stays open, no tab opens, and the app goes on

### Requirement: A question ends with the holder that it was asked for

When the window changes to another holder, an open question closes without an answer, and nothing that it asked about is carried out.

#### Scenario: The window changes while a question is open

- **WHEN** the user chose 회사 맥 and pastes three lines into a shell of this computer, and the window changes to 회사 맥 while the app asks about them
- **THEN** the question is closed, and no program of either computer gets the lines

### Requirement: Keys keep their order

What the user gives a terminal reaches its program in the order in which it was given, across keys, confirmed text, pastes and events of the mouse.

#### Scenario: Fast typing after a switch of the input source

- **WHEN** the user switches to Korean and types `ㅎ`, `ㅏ`, `ㄴ`, Enter within 40 ms
- **THEN** the program gets `한` and then Enter

#### Scenario: A paste between two letters

- **WHEN** the user types `a`, pastes `b` and types `c`, each at once after the other
- **THEN** the program gets `a`, the paste of `b` and `c` in this order

#### Scenario: A click after a letter

- **WHEN** the program asked for the mouse, and the user types `a` and at once clicks into the same terminal
- **THEN** the program gets `a` and then the click

### Requirement: A running command holds up no typing

While a command of the configuration runs or waits for the holder, a key that goes to a program is sent without waiting for the command, to the terminal that is focused when the key is pressed. A paste from the menu and a text without a key do the same. A key that runs a command waits for its turn, as the spec `lisp` says, and goes to no program.

#### Scenario: Letters during a long command

- **WHEN** a command runs until its limit of steps, and the user types `ls` meanwhile
- **THEN** the program of the focused terminal gets `ls` before the command has ended

#### Scenario: A letter before the new tab is there

- **WHEN** the user presses Command-T, the holder answers 2 s later, and the user types `a` in between
- **THEN** the program of the terminal that was focused gets `a` before the holder answers, and that of the new tab gets nothing

#### Scenario: A paste before the new tab is there

- **WHEN** the user presses Command-T, the holder answers 2 s later, and the user pastes `ls` with Command-V in between
- **THEN** the program of the terminal that was focused gets `ls` before the holder answers, and that of the new tab gets nothing

#### Scenario: The key of a second command

- **WHEN** a command waits for the holder, and the user presses a key that is bound to another command
- **THEN** that command runs after the first has ended, and no program gets the key

### Requirement: hanji takes keys only while it is active

While another app is active, no key does anything in hanji, except a key of the quick terminal and each key that the person presses while the quick terminal has the keyboard, of which the spec `quick-terminal` tells. No key of the whole system shows the window of this spec. While the window is closed or minimised, no program in it gets a key.

#### Scenario: A bound key in another app

- **WHEN** another app is active, the quick terminal does not have the keyboard, and the user presses a key that the configuration of hanji binds without `global:`
- **THEN** the other app gets the key, no command of hanji runs, and the window of hanji does not come to the front

#### Scenario: A key with `global:` in another app

- **GIVEN** a window of hanji behind the window of another app that is active
- **WHEN** the user presses a key that the configuration binds with `global:`
- **THEN** the window of hanji stays behind that window, and the program of its tab gets no byte

#### Scenario: Other keys in another app

- **WHEN** another app is active, the quick terminal does not have the keyboard, and the user presses `a` and then Option-Space, which the configuration does not bind
- **THEN** no program in hanji gets a byte, and the window of hanji does not come to the front

#### Scenario: hanji is active without a window in view

- **WHEN** hanji is the active app, its window is closed or minimised, and the user types `ls` and Enter
- **THEN** no program gets a byte, also after the window is shown again

### Requirement: A shortcut is matched by the Latin letter of its key

A binding, a menu key, a key with Control and a key with Option that stands for Alt are matched by a Latin letter, a digit or a sign, also while the input source is Korean. With Command it is the one that the key gives with Command in the input source in use. With Control or Option it is the one that the key gives there without a modifier when that is ASCII, and otherwise the one that it gives with Command. Caps Lock does not change which shortcut a key matches.

Under a Latin input source this is the letter of that layout. The Korean input sources of Apple give the letters of the U.S. layout with Command, so under them it is the U.S. letter of the key, whatever Latin layout the user has beside them. A key of the 3-Set Korean that gives an ASCII sign without a modifier is matched by that sign with Control and with Option.

#### Scenario: A Command key in Korean

- **WHEN** the input source is Korean and the user presses the key `ㅅ` with Command, where `t` is bound to a new tab
- **THEN** a new tab opens

#### Scenario: A key of the menu in Korean

- **WHEN** the input source is Korean, a text is selected, and the user presses the key `ㅊ` with Command, which the configuration does not bind
- **THEN** the text is copied

#### Scenario: Control in Korean

- **WHEN** the input source is Korean and the user presses the key `ㅊ` with Control, and the program set no keyboard mode
- **THEN** the program gets the byte 0x03

#### Scenario: Option in Korean

- **WHEN** the input source is Korean, Option stands for Alt, the program set no keyboard mode, and the user presses with Option the key `ㅠ`, which nothing binds
- **THEN** the program gets the byte 0x1B and `b`

#### Scenario: A bound digit in Korean

- **WHEN** the input source is Korean, Command with `2` is bound to the second tab, and the user presses the key `2` with Command
- **THEN** the second tab is shown

#### Scenario: Caps Lock is on

- **WHEN** Caps Lock is on, Command with `t` is bound to a new tab, a text is selected, and the user presses Command-C and then Command-T
- **THEN** the text is copied, and a new tab opens

#### Scenario: Control and Option in another Latin layout

- **WHEN** the input source is Dvorak, Option stands for Alt, the program set no keyboard mode, and the user presses with Control the key that gives `c` in Dvorak and `i` in U.S., and then with Option the key that gives `b` in Dvorak and `n` in U.S.
- **THEN** the program gets the byte 0x03, and then the byte 0x1B and `b`

#### Scenario: Another Latin layout

- **GIVEN** a user with the input sources Dvorak and 2-Set Korean, and Command with `t` bound to a new tab
- **WHEN** the user presses with Command the key that gives `t` in Dvorak and `k` in U.S. while the input source is Dvorak, the same key while it is Korean, and then the key that gives `t` in U.S. while it is Korean
- **THEN** a new tab opens at the first and at the third press, and none at the second

#### Scenario: A sign of the 3-Set Korean

- **GIVEN** a configuration that binds Option with `*` and Control with `*` to one command, and Option with the backtick and Control with the backtick to another
- **WHEN** the input source is the 3-Set Korean, whose key of the backtick gives `*`, and the user presses that key with Option and then with Control
- **THEN** the command of `*` runs each time, and the one of the backtick does not

#### Scenario: A sign in Korean

- **WHEN** the input source is Korean, the configuration binds Command with the backtick, and the user presses that key, which gives `₩` in Korean
- **THEN** the command runs

### Requirement: A release goes where its press went

The release and the repeats of a key belong to the place that took the press. A binding and an item of the menu run once for a press, and not again for its repeats. When hanji stops getting keys while a key is down, as when another app becomes active, the app sends the release to the program that got the press.

#### Scenario: The focus moves while a key is down

- **WHEN** the user holds a key in the agent terminal, whose program asked for repeats and releases, clicks into the drawer, holds the key on and lets it go
- **THEN** the program of the agent terminal gets each repeat that macOS gives and the release, and the drawer gets nothing

#### Scenario: The press was a binding

- **WHEN** a binding took the press of a key, and the program asked for releases
- **THEN** the program gets no release of that key

#### Scenario: The press went to another place of the app

- **WHEN** the program asked for repeats and releases, and an open question, a text field, the menu, a binding or the input method took the press of a key that the user holds on and lets go, as Escape at a question
- **THEN** the program gets no repeat and no release of that key

#### Scenario: A bound key is held

- **WHEN** the user holds Command-T, which is bound to a new tab, for one second
- **THEN** one tab opens

#### Scenario: Another app becomes active while a key is down

- **WHEN** the user holds a key in a program that asked for releases, and another app becomes active before the user lets go
- **THEN** the program gets the release of that key once, and no repeat after it

### Requirement: A held key repeats

A key that is held down is sent again at the rate that the user set in macOS, and opens no list of accents.

#### Scenario: A letter is held

- **WHEN** the user holds `j` for one second in a program that moves its cursor with it
- **THEN** the program gets `j` as many times as the rate of macOS gives

#### Scenario: A letter that has accents is held

- **WHEN** the user holds `e` for one second
- **THEN** the program gets `e` as many times as the rate of macOS gives, and no list of accents opens

### Requirement: Option is Alt unless the description says otherwise

A key with Option is sent as that key with Alt. When the description says that Option types characters, the key goes to the input method and the character is sent, and a key that gives none, such as an arrow, is still sent with Alt. While a composition is open, a key with Option goes to the input method first.

#### Scenario: Option as Alt

- **WHEN** the user presses Option-B in a program without a keyboard mode
- **THEN** the program gets the bytes 0x1B 0x62

#### Scenario: Option as Alt in Korean

- **WHEN** Option stands for Alt, the input source is Korean, no composition is open, and the user presses Option with the key `ㅠ`, which gives `b` in the Latin layout
- **THEN** the program gets the bytes 0x1B 0x62

#### Scenario: Option types characters

- **WHEN** the description says that Option types characters, and the user presses Option-G in the layout U.S.
- **THEN** the program gets `©`

#### Scenario: Option types characters and the key has none

- **WHEN** the description says that Option types characters, and the user presses Option with the left arrow in a program without a keyboard mode
- **THEN** the program gets `CSI 1;3D`

#### Scenario: Option-Return without a composition

- **WHEN** no composition is open and the user presses Option-Return
- **THEN** the program gets the bytes 0x1B 0x0D

#### Scenario: An Option key that the input method leaves

- **WHEN** the composition is `한`, Option stands for Alt, and the user presses Option-B
- **THEN** the program gets `한` and then the bytes 0x1B 0x62

#### Scenario: An Option key that the input method takes

- **WHEN** the composition is `한`, Option stands for Alt, and the user presses Option-Return, which the input method takes for its choices
- **THEN** the composition stays open, and the program gets nothing

### Requirement: Without a keyboard mode a key has its old form

While the program has set no keyboard mode, the app sends the forms that programs have read since the VT100: the text of the key, a control byte with Control, and an escape sequence for a key without a text. The sequences of the cursor keys follow mode 1, and those of the keypad the mode of the keypad that the spec `engine` keeps. The sequence of a key without a text names the modifiers that are held.

#### Scenario: A letter

- **WHEN** the user presses `a` with a Latin input source
- **THEN** the program gets the byte 0x61

#### Scenario: A letter with Control

- **WHEN** the user presses Control-C with a Latin input source
- **THEN** the program gets the byte 0x03

#### Scenario: The cursor keys in both modes

- **WHEN** the user presses the up arrow, first with mode 1 reset and then with mode 1 set
- **THEN** the program gets `CSI A` and then `SS3 A`

#### Scenario: A cursor key with a modifier

- **WHEN** the user presses the left arrow with Shift and then with Control
- **THEN** the program gets `CSI 1;2D` and then `CSI 1;5D`

#### Scenario: The keypad in both modes

- **WHEN** the user presses 5 on the keypad, and again after the program sent `ESC =`
- **THEN** the program gets the byte 0x35 and then `SS3 u`

#### Scenario: Shift with Tab and with Enter

- **WHEN** the user presses Shift-Tab and then Shift-Enter
- **THEN** the program gets `CSI Z` and then the byte 0x0D

#### Scenario: Backspace

- **WHEN** no composition is open and the user presses Backspace
- **THEN** the program gets the byte 0x7F

### Requirement: The kitty keyboard flags of the screen decide the form of a key

The app sends a key in the form that the flags of the screen in use ask for: 1 tells keys apart, 2 adds repeats and releases, 4 adds alternate keys, 8 sends every key as a sequence, and 16 adds the text. Without flag 8, no release of Enter, Tab and Backspace is sent, so that a shell can be used after a program that left its flags behind.

#### Scenario: Flag 1 with Shift-Enter

- **WHEN** the flags are 1 and the user presses Shift-Enter and then Enter
- **THEN** the program gets `CSI 13;2u` and then the byte 0x0D

#### Scenario: Flag 1 with Control in Korean

- **WHEN** the flags are 1, the input source is Korean, and the user presses the key `ㅊ` with Control
- **THEN** the program gets `CSI 99;5u`

#### Scenario: Flag 2 with a repeat and a release

- **WHEN** the flags are 3 and the user holds Escape until it repeats once, and lets it go
- **THEN** the program gets `CSI 27u`, `CSI 27;1:2u` and then `CSI 27;1:3u`

#### Scenario: Flag 4 with a shifted letter

- **WHEN** the flags are 5 and the user presses Control-Shift-A
- **THEN** the program gets `CSI 97:65;6u`

#### Scenario: Flag 2 with Enter

- **WHEN** the flags are 3, and the user presses Enter and lets it go
- **THEN** the program gets the byte 0x0D and nothing for the release

#### Scenario: Flag 4 with another Latin layout

- **WHEN** the flags are 5, the Latin layout of the user is Dvorak, and the user presses Control with the key that gives `c` in Dvorak and `i` in U.S.
- **THEN** the program gets `CSI 99::105;5u`

#### Scenario: Flag 8 with the keys that have a control byte

- **WHEN** the flags are 8, and the user presses Enter, Tab and Backspace
- **THEN** the program gets `CSI 13u`, `CSI 9u` and `CSI 127u`

#### Scenario: Flag 8 with a modifier alone

- **WHEN** the flags are 8, and the user presses the left Shift alone
- **THEN** the program gets `CSI 57441;2u`

#### Scenario: Flags 8 and 16 with a letter

- **WHEN** the flags are 24 and the user presses `a` with a Latin input source
- **THEN** the program gets `CSI 97;;97u`

#### Scenario: The program leaves the alternate screen

- **WHEN** a program set flag 1 on the alternate screen alone and returns to the main screen
- **THEN** the next Shift-Enter is sent as the byte 0x0D

### Requirement: modifyOtherKeys gives a key with its modifier

While the level of `modifyOtherKeys`, which the spec `engine` keeps, is 2 and the kitty flags are 0, the app sends a key that has no form of its own with its modifier as `CSI 27 ; modifier ; code ~`. The control byte that a key gives with Control is no such form of its own, and neither is the byte 0x1B before what a key gives when it is pressed with Alt. Caps Lock counts as a modifier in the forms of the kitty keyboard protocol alone.

#### Scenario: Shift-Enter at level 2

- **WHEN** a program sent `CSI > 4 ; 2 m`, and the user presses Shift-Enter
- **THEN** the program gets `CSI 27;2;13~`

#### Scenario: Control with a letter at level 2

- **WHEN** a program sent `CSI > 4 ; 2 m`, and the user presses Tab, Control-I and Control-C
- **THEN** the program gets the byte 0x09, `CSI 27;5;105~` and `CSI 27;5;99~`

#### Scenario: Alt with a letter at level 2

- **WHEN** a program sent `CSI > 4 ; 2 m`, Option stands for Alt, and the user presses Option-B
- **THEN** the program gets `CSI 27;3;98~`

#### Scenario: Control with a sign and with Space at level 2

- **WHEN** a program sent `CSI > 4 ; 2 m`, and the user presses Control-[ and Control-Space
- **THEN** the program gets `CSI 27;5;91~` and `CSI 27;5;32~`

#### Scenario: Alt with another key at level 2

- **WHEN** a program sent `CSI > 4 ; 2 m`, Option stands for Alt, and the user presses Option-Return, Option-Backspace, Option-1 and Option-/
- **THEN** the program gets `CSI 27;3;13~`, `CSI 27;3;127~`, `CSI 27;3;49~` and `CSI 27;3;47~`

#### Scenario: The level goes back to 0

- **WHEN** a program sent `CSI > 4 ; 2 m` and then `CSI > 4 ; 0 m`, the kitty flags are 0, and the user presses Shift-Enter and Control-I
- **THEN** the program gets the bytes 0x0D and 0x09

#### Scenario: Caps Lock at level 2

- **WHEN** a program sent `CSI > 4 ; 2 m`, Caps Lock is on, and the user presses Enter, Shift-Enter and the up arrow
- **THEN** the program gets the byte 0x0D, `CSI 27;2;13~` and `CSI A`

#### Scenario: Caps Lock with a kitty flag

- **WHEN** the kitty flags are 1, Caps Lock is on, and the user presses Shift-Enter
- **THEN** the program gets `CSI 13;66u`

#### Scenario: A key that has a form of its own with its modifier

- **WHEN** a program sent `CSI > 4 ; 2 m`, and the user presses Shift with the up arrow
- **THEN** the program gets `CSI 1;2A`

#### Scenario: A kitty flag is set as well

- **WHEN** level 2 and the kitty flag 1 are both set, and the user presses Shift-Enter
- **THEN** the program gets `CSI 13;2u`

### Requirement: Confirmed text reaches the program as text

The app sends the text that an input method confirms as UTF-8 in every keyboard mode, except that with the kitty flags 8 and 16 together it sends the text in a sequence without a key. A character that the input method gives back at once for its own key, with no composition open, is that key and not such a text.

#### Scenario: A program that asked for every key

- **WHEN** the kitty flags are 8 and the input method confirms `한`
- **THEN** the program gets the three bytes of `한` in UTF-8

#### Scenario: A program with another keyboard mode

- **WHEN** the kitty flags are 1 or 3, or `modifyOtherKeys` is at level 2, and the input method confirms `한`
- **THEN** the program gets the three bytes of `한` in UTF-8

#### Scenario: A digit in Korean

- **WHEN** the kitty flags are 8, the input source is Korean, no composition is open, and the user presses `1`
- **THEN** the program gets `CSI 49u`

#### Scenario: A program that asked for the text

- **WHEN** the kitty flags are 24 and the input method confirms `한`
- **THEN** the program gets `CSI 0;;54620u`

### Requirement: A composition is shown at the cursor and sent nowhere

The app draws a composition underlined over the cells from the cursor on, or over the last cells of the row when it does not fit before the edge. Of a composition that is longer than the row it shows the end. The cursor of the terminal is not drawn while a composition is open. The program gets none of it before it is confirmed, and the cells below it keep their content.

#### Scenario: A syllable grows

- **WHEN** the user types `ㅎ`, `ㅏ`, `ㄴ`
- **THEN** `ㅎ`, `하` and `한` are shown underlined in turn at the cursor, and the program gets nothing

#### Scenario: A composition over a text is taken back

- **WHEN** the cursor stands on the `b` of `abc`, and the user types `ㅎ` and takes it back with Backspace
- **THEN** `abc` is drawn as before

#### Scenario: The program hides its cursor

- **WHEN** the program hid the cursor and the user begins a composition
- **THEN** the composition is shown at the position that the program gave the cursor

#### Scenario: The cursor is in the last column

- **WHEN** the cursor is in the last column and a composition of two cells begins
- **THEN** the composition is drawn in the last two columns

#### Scenario: A composition that is longer than the row

- **WHEN** a terminal has 5 columns, the cursor is in the first, and the composition is `가나다`
- **THEN** `나다` is drawn underlined over the first four columns, and no part of `가`

#### Scenario: The cursor while a composition is open

- **WHEN** the program shows its cursor, and the user begins a composition and confirms it
- **THEN** no cursor is drawn in the terminal while the composition is open, and it is drawn again after that

#### Scenario: Output arrives during a composition

- **WHEN** the program writes output that moves the cursor while a composition is open
- **THEN** the composition stays open and is drawn at the new position of the cursor

### Requirement: The first key after a switch begins a composition

The first letter that is typed after the input source, the active app or the focused terminal changed is part of the first syllable.

#### Scenario: After a switch from English

- **WHEN** the user switches the input source from English to Korean and types `ㅎ`, `ㅏ`, `ㄴ`, Space
- **THEN** the program gets `한` and a space

#### Scenario: After a switch from another app

- **WHEN** the input source is Korean, the user comes from another app and types `ㅎ`, `ㅏ`, `ㄴ`, Space
- **THEN** the program gets `한` and a space

#### Scenario: After the focus moved to another terminal

- **WHEN** the input source is Korean, the user opens the drawer or shows another tab with a key, and types `ㅎ`, `ㅏ`, `ㄴ`, Space once it has the focus
- **THEN** the program of the terminal that has the focus gets `한` and a space

#### Scenario: The first key after the app started

- **WHEN** the app starts while the input source is Korean, and the user types `ㅎ`, `ㅏ`, `ㄴ`, Space
- **THEN** the program gets `한` and a space

#### Scenario: A letter that is meant alone

- **WHEN** the user types `ㅋ`, `ㅋ`, `ㅋ`, Space in Korean
- **THEN** the program gets `ㅋㅋㅋ` and a space

### Requirement: The key that ends a syllable acts once

A key that ends a composition confirms it and then does its own work, each once.

#### Scenario: Enter

- **WHEN** the composition is `한` and the user presses Enter once
- **THEN** the program gets `한` and then one Enter

#### Scenario: Tab and Escape

- **WHEN** the composition is `한` and the user presses Tab, or Escape
- **THEN** the program gets `한` and then that key once

#### Scenario: Space

- **WHEN** the composition is `한` and the user presses Space
- **THEN** the program gets `한` and then one space

#### Scenario: An arrow with an input method that leaves the key to the app

- **WHEN** the composition is `한` in an input method that confirms the text and does not handle the key, and the user presses the left arrow
- **THEN** the program gets `한` and then one left arrow

### Requirement: Backspace takes a composition back letter by letter

Backspace removes the last letter of a composition down to nothing. The program gets a Backspace only when no composition was open at the press.

#### Scenario: A syllable of three letters

- **WHEN** the composition is `안` and the user presses Backspace three times
- **THEN** `아`, `ㅇ` and nothing are shown in turn, and the program gets nothing

#### Scenario: One more Backspace

- **WHEN** the last letter of a composition was taken back and the user presses Backspace again
- **THEN** the program gets the byte 0x7F once

### Requirement: A composition is confirmed once, in the terminal where it began

When the user turns to something else during a composition, the app confirms the composition to the terminal in which it began before it does what the user asked. The program gets the text once, and the next letter begins a new composition. The app does the same when the focus moves without an act of the user at that moment. A composition whose terminal is gone is dropped.

#### Scenario: A shortcut

- **WHEN** the composition is `한` and the user presses Command-T
- **THEN** the program gets `한`, and then a new tab opens

#### Scenario: Control-C

- **WHEN** the composition is `한` and the user presses Control-C
- **THEN** the program gets `한` and then Control-C

#### Scenario: A click in the text

- **WHEN** the composition is `다`, and the user clicks in the same terminal and types `ㅎ`, `ㅏ`
- **THEN** the program gets `다`, and a new composition `하` is shown

#### Scenario: Another terminal

- **WHEN** the composition is `한` in the agent terminal and the user clicks into the drawer
- **THEN** the program of the agent terminal gets `한`, and the drawer gets nothing

#### Scenario: Another tab

- **WHEN** the composition is `한` and the user switches the tab
- **THEN** the program of the first tab gets `한`, and that of the second gets nothing

#### Scenario: Another app

- **WHEN** the composition is `한` and the user makes another app active
- **THEN** the program gets `한` once
- **AND** nothing is sent when the user comes back

#### Scenario: A paste

- **WHEN** the composition is `한` and the user pastes `글`
- **THEN** the program gets `한` and then the paste

#### Scenario: The input method confirms as well

- **WHEN** the input method confirms the text by itself while the app ends the composition
- **THEN** the program gets the text once

#### Scenario: A new tab is shown during a composition

- **WHEN** the user presses Command-T, types `ㅎ`, `ㅏ` before the holder answers, and the new tab is then shown
- **THEN** the program of the terminal that was focused gets `하` once, and that of the new tab gets nothing

#### Scenario: The terminal of the composition is gone

- **WHEN** the composition is `하`, and another device closes the shown tab
- **THEN** no composition is shown in the tab that is shown next, and no program gets `하`

### Requirement: A text field takes Korean as a terminal does

A text field of the app, such as the one for the name of a tab, shows a composition at its cursor, and the key that ends a composition confirms it and does its own work, each once. No terminal gets a part of a composition of the field.

#### Scenario: A syllable grows in the field

- **WHEN** the user types `ㅎ`, `ㅏ`, `ㄴ` into the field for the name of a tab
- **THEN** `ㅎ`, `하` and `한` are shown in turn at the cursor of the field

#### Scenario: A name in Korean

- **WHEN** the user types `결제` into the field for the name of a tab, with `제` still in composition, and presses Enter once
- **THEN** the name of the tab is `결제`, and the field is closed
- **AND** no terminal gets a byte

#### Scenario: The user clicks elsewhere

- **WHEN** a composition is open in the field and the user clicks into a terminal
- **THEN** the field closes, and the terminal gets nothing of the composition

### Requirement: Hanja is chosen at the cursor

The window of the input method for Hanja opens beside the composition, and the choice takes the place of the composition. When the user leaves that window without a choice, the composition stays open, and the program does not get the key that closed the window.

#### Scenario: A choice

- **WHEN** the composition is `한`, the user presses Option-Return and chooses `韓`
- **THEN** the window of the choices opens beside the cell of the cursor
- **AND** the program gets `韓` and no `한`

#### Scenario: No choice is made

- **WHEN** the choices are open for the composition `한`, and the user presses Escape
- **THEN** the choices close, the composition is still `한`, and the program gets nothing

#### Scenario: A screen of another scale

- **WHEN** the window of the app moves to a screen of scale 1, and the user asks for Hanja there
- **THEN** the choices open beside the cell of the cursor on that screen

### Requirement: Text that comes without a key is typed text

Text that macOS inserts without a key, such as from the list of emoji or from dictation, goes to the focused terminal as confirmed text, or to the text field of the app that is open.

#### Scenario: An emoji from the list

- **WHEN** the user chooses an emoji from the list of macOS
- **THEN** the program gets that emoji once

#### Scenario: A text from dictation

- **WHEN** the user dictates `안녕하세요`
- **THEN** the program gets `안녕하세요` once

#### Scenario: An emoji while a name is edited

- **WHEN** the field for the name of a tab is open, and the user chooses an emoji from the list of macOS
- **THEN** the field holds the emoji, and no program gets it

### Requirement: Inserted text carries no control characters

The app leaves the control characters out of a text that macOS or an input method inserts.

#### Scenario: A control character in inserted text

- **WHEN** an input method inserts a text that holds U+0010
- **THEN** the program gets the text without U+0010

#### Scenario: The other control characters

- **WHEN** macOS inserts a text without a key that holds U+001B, U+000A, U+007F and U+009B between letters
- **THEN** the program gets the letters alone

### Requirement: A drag selects text

Dragging selects the characters between the press and the pointer. Half of a wide character is never selected. The drag begins when the pointer leaves the cell of the press.

#### Scenario: A drag that ends on a syllable

- **WHEN** the user drags from `a` to the first cell of `한` in `a한b`
- **THEN** `a한` is selected

#### Scenario: The hand shakes during a click

- **WHEN** the user presses in a cell, the pointer moves by one point inside it, and the user lets go
- **THEN** nothing is selected, and the clipboard stays as it was

### Requirement: A double click selects a word

A double click in a terminal selects the word under the pointer. A word is a run of letters, digits and the marks `_ - . / ~ : @`, over all rows that its line wraps over. Where no word is under the pointer, nothing is selected.

#### Scenario: A path

- **WHEN** the user clicks twice on `src` in `see ~/work/src/main.rs, then`
- **THEN** `~/work/src/main.rs` is selected

#### Scenario: Digits, marks and Hangul

- **WHEN** the user clicks twice on `작업` in `scp ada@mac-2:~/작업_1 .`
- **THEN** `ada@mac-2:~/작업_1` is selected

#### Scenario: A word that wraps

- **WHEN** a path wraps at the right edge, and the user clicks twice on its part in the first row
- **THEN** the whole path is selected

#### Scenario: No word is under the pointer

- **WHEN** the user clicks twice on a blank or on a bracket
- **THEN** nothing is selected, and the clipboard stays as it was

### Requirement: A triple click selects a line

A triple click selects the line under the pointer with all rows that it wraps over.

#### Scenario: A line that wraps

- **WHEN** the user clicks three times on a line that wraps over three rows
- **THEN** the three rows are selected

### Requirement: A click with Shift moves the end of the selection

The selection goes from where it began to the cell that is clicked with Shift. When nothing is selected, a click with Shift selects nothing.

#### Scenario: A click with Shift

- **WHEN** a word in row 3 is selected and the user clicks with Shift in row 6
- **THEN** the selection goes from the start of the word to the clicked cell in row 6

#### Scenario: Shift without a selection

- **WHEN** nothing is selected and the user clicks with Shift in row 6
- **THEN** nothing is selected, and the clipboard stays as it was

### Requirement: A drag above the first row scrolls back

While the user holds a drag above the first shown row, the view scrolls back in the history, and the selection grows with it. While the drag is held below the last shown row, the view scrolls toward the screen in the same way.

#### Scenario: Beyond the edge

- **WHEN** the user drags above the first shown row and holds the button
- **THEN** the view scrolls back, and the selection grows with it

#### Scenario: Beyond the lower edge

- **WHEN** the view is 50 rows up in the history, and the user drags below the last shown row and holds the button
- **THEN** the view scrolls toward the screen until it shows it, and the selection grows with it

### Requirement: A selection stays on its text

A selection keeps its text while other rows scroll. It ends when a row that it covers changes, leaves the history or gets another width, and when the rows get another numbering, as the spec `engine` says. It also ends when its terminal goes to its other screen, when the window shows another tab, and when its terminal is the drawer and the drawer closes. While the button of a drag is held, a change of a row does not end the selection: it goes from the place where the drag began to the pointer, over the text that is there.

#### Scenario: Output scrolls the screen

- **WHEN** a row is selected and the program writes ten more lines
- **THEN** the same text is selected ten rows higher

#### Scenario: The program writes over the selection

- **WHEN** the program writes into a selected row after the user let go of the button
- **THEN** nothing is selected any more

#### Scenario: The program writes during a drag

- **GIVEN** a row that holds `one two`, and a user who dragged from its `o` to its last `o` and holds the button
- **WHEN** the program writes `six ten` over that row, and the user lets go without moving the pointer
- **THEN** `six ten` is selected before and after the button is let go

#### Scenario: The selected row cannot be found again

- **WHEN** the selected row leaves the full history, the terminal gets other columns, or the program clears the history with `CSI 3 J`
- **THEN** nothing is selected any more

#### Scenario: The other screen or another tab is shown

- **WHEN** a word is selected, and the program goes to the alternate screen or back from it, or the user shows another tab and comes back
- **THEN** nothing is selected any more

#### Scenario: The drawer with the selection closes

- **WHEN** a text is selected in the drawer, the user closes the drawer and presses Command-C
- **THEN** nothing is selected any more, and the clipboard stays as it was

### Requirement: The window has one selection

A click in a terminal that selects nothing ends the selection, and so does another selection, in whichever terminal of the window it is made. Typing does not end it.

#### Scenario: A click elsewhere

- **WHEN** a word is selected, and the user clicks once elsewhere in the terminal
- **THEN** nothing is selected any more

#### Scenario: A selection in the other terminal

- **WHEN** text is selected in the agent terminal, and the user selects other text in the drawer
- **THEN** the text in the drawer alone is selected, and Command-C copies it

#### Scenario: The user types while text is selected

- **WHEN** a word is selected, and the user types a letter that changes another row
- **THEN** the word is still selected

### Requirement: Copied text reads as it was written

A copy holds the selected characters as the program wrote them. Rows that wrap are joined, other rows end in a line feed, and blanks after the last character of a row are left out. A tab only moved the cursor, as the spec `engine` says, so a copy has blanks in its place.

#### Scenario: A wrapped line and the next line

- **WHEN** the selection covers a line that wraps over two rows and the whole line after it
- **THEN** the copy holds one line feed, between the two lines

#### Scenario: Decomposed Hangul

- **WHEN** the selection covers a file name that the program wrote in decomposed form
- **THEN** the copy holds the same code points

#### Scenario: Blanks at the end of a row

- **WHEN** a program wrote `ab`, three spaces and a line end, and the selection covers the whole row and the row after it
- **THEN** the copy holds `ab` and a line feed without the spaces between them

#### Scenario: A tab between two letters

- **WHEN** a program wrote `a`, a tab and `b` at the start of a row, and the selection covers the row
- **THEN** the copy holds `a`, seven spaces and `b`

### Requirement: A copy of nothing leaves the clipboard

The app does not write the clipboard when the user copies and nothing is selected.

#### Scenario: Nothing is selected

- **WHEN** nothing is selected and the user presses Command-C
- **THEN** the clipboard stays as it was

### Requirement: The end of a selection copies it

The app copies a selection to the clipboard of macOS when the user lets go of the button that made or changed it, unless the description turns this off.

#### Scenario: A drag ends

- **WHEN** the user drags over a word and lets go
- **THEN** the clipboard holds the word

#### Scenario: A selection without a drag

- **WHEN** the user selects with a double click, a triple click or a click with Shift, and lets go
- **THEN** the clipboard holds the selected text

#### Scenario: A click that selects nothing

- **WHEN** a word is selected, the user copies `other` in another app, comes back and clicks once into the terminal
- **THEN** the clipboard still holds `other`

#### Scenario: The description turns it off

- **WHEN** the description turns copying on release off, and the user drags over a word and lets go
- **THEN** the clipboard stays as it was, and the word stays selected

### Requirement: A copy holds at most 8 MB

The app copies up to 8,000,000 bytes of UTF-8 text and refuses a larger selection whole.

#### Scenario: The largest selection

- **WHEN** the selected text has 8,000,000 bytes and the user copies it
- **THEN** the clipboard holds the whole text

#### Scenario: A larger selection

- **WHEN** the selected text has 8,000,001 bytes and the user copies it
- **THEN** the clipboard stays as it was
- **AND** a notice says `8MB보다 큰 글은 복사할 수 없어요. 더 짧게 선택해 주세요`

### Requirement: A copy is whole or is not made

When the app cannot get a selected row from the holder, it copies nothing, and a notice says so.

#### Scenario: The connection breaks during a long copy

- **WHEN** the selection covers rows of the history that the app does not hold, and the connection to the holder breaks before they came
- **THEN** the clipboard stays as it was
- **AND** a notice says `글을 모두 불러오지 못해서 복사하지 못했어요. 다시 복사해 주세요`

### Requirement: A program that asks for the mouse gets it

While the program asks for the mouse, the app sends it the events that its mode names: presses, releases, drags or every motion. The form is the one that the program chose, and an event at a cell that this form cannot name is not sent. The event names Control and Option when they are held. While the view is in the history, the program gets no event, and the mouse does what it does for a program that did not ask for it.

#### Scenario: A press and a release in the SGR form

- **WHEN** modes 1000 and 1006 are set and the user clicks in column 300 of row 5
- **THEN** the program gets `CSI < 0;300;5 M` and `CSI < 0;300;5 m`

#### Scenario: A press and a release in the old form

- **WHEN** mode 1000 is set without a form, and the user clicks in column 2 of row 5
- **THEN** the program gets `CSI M` with the bytes 0x20 0x22 0x25, and `CSI M` with the bytes 0x23 0x22 0x25

#### Scenario: The old form past its limit

- **WHEN** mode 1000 is set without a form, and the user clicks in column 300
- **THEN** the program gets nothing

#### Scenario: A drag that the program did not ask for

- **WHEN** mode 1000 is set and the user drags
- **THEN** the program gets the press and the release and no motion

#### Scenario: A drag that the program asked for

- **WHEN** modes 1002 and 1006 are set, and the user drags from column 2 to column 3 of row 5
- **THEN** the program gets `CSI < 0;2;5 M`, `CSI < 32;3;5 M` and `CSI < 0;3;5 m`

#### Scenario: Every motion

- **WHEN** modes 1003 and 1006 are set, and the pointer moves to column 3 of row 5 without a button
- **THEN** the program gets `CSI < 35;3;5 M`

#### Scenario: A modifier is held during a click

- **WHEN** modes 1000 and 1006 are set, and the user clicks in column 2 of row 5 with Control held, and then with Option held
- **THEN** the program gets `CSI < 16;2;5 M` and `CSI < 16;2;5 m`, and then `CSI < 8;2;5 M` and `CSI < 8;2;5 m`

#### Scenario: A click on a row of the history

- **WHEN** the program asked for the mouse on the main screen, the view is in the history, and the user clicks and then turns the wheel down
- **THEN** the program gets nothing, and the view moves toward the screen

### Requirement: A drag with Shift selects also when the program has the mouse

While the program asks for the mouse, the user selects with Shift held, and the program gets nothing of that.

#### Scenario: Shift is held

- **WHEN** mode 1002 is set and the user drags with Shift held
- **THEN** text is selected, and the program gets nothing

### Requirement: The release of a button goes where its press went

The program that got the press of a button gets its release, at the nearest cell of its terminal when the pointer is outside of it, and so the motion before it that its mode names. What is under the pointer then does nothing.

#### Scenario: The release is outside the terminal

- **WHEN** mode 1002 is set, and the user presses in the agent terminal and lets go over the agent list
- **THEN** the program gets the release at the nearest cell of its terminal, and the agent list does nothing

#### Scenario: The pointer moves on outside the terminal

- **WHEN** mode 1002 is set, and the user presses in the agent terminal and moves down along the agent list by three rows with the button held
- **THEN** the program gets a motion at the nearest cell of its terminal for each of the three rows

### Requirement: The press that moves the focus is not reported

A press that makes the window active or moves the focus to another terminal does only that for the program. A click that makes the window active also runs no command and opens no link.

#### Scenario: A click from another app

- **WHEN** another app is active, mode 1000 is set, and the user clicks into the agent terminal
- **THEN** the window becomes active, and the program gets no mouse event

#### Scenario: A click from another app on a node

- **WHEN** another app is active, and the user clicks on a node of hanji that closes a tab
- **THEN** the window becomes active, and the tab stays

#### Scenario: A click into the other terminal

- **WHEN** the drawer is focused, mode 1000 is set in the agent terminal, and the user clicks into the agent terminal twice
- **THEN** the first click moves the focus, and the program gets the second click alone

### Requirement: The wheel scrolls what can scroll

The wheel belongs to the terminal under the pointer. It goes to the program when it asked for the mouse and Shift is not held. Otherwise it scrolls the history on the main screen, and on the alternate screen it sends one cursor key for each row while mode 1007 is set and does nothing while it is not. The small moves of a trackpad add up, and each height of a row that they reach is one row.

#### Scenario: The main screen

- **WHEN** the program did not ask for the mouse and the user turns the wheel three rows up on the main screen
- **THEN** the view shows the history three rows higher, and the program gets nothing

#### Scenario: A program that asked for the mouse

- **WHEN** modes 1000 and 1006 are set and the user turns the wheel one row up in column 2 of row 3
- **THEN** the program gets `CSI < 64;2;3 M`

#### Scenario: The alternate screen with mode 1007

- **WHEN** the program uses the alternate screen, mode 1007 is set, and the user turns the wheel two rows down
- **THEN** the program gets the down arrow twice

#### Scenario: The alternate screen without mode 1007

- **WHEN** the program uses the alternate screen with neither the mouse nor mode 1007, and the user turns the wheel
- **THEN** nothing is sent and nothing moves

#### Scenario: Shift over a program that has the mouse

- **WHEN** the program asked for the mouse on the main screen, and the user turns the wheel three rows up with Shift held
- **THEN** the view shows the history three rows higher, and the program gets nothing

#### Scenario: The pointer is over the terminal without the focus

- **WHEN** the drawer is focused, and the user turns the wheel up over the agent terminal
- **THEN** the agent terminal scrolls, and the drawer and the focus stay

#### Scenario: A trackpad moves by less than a row

- **WHEN** a row is 20 points high, and the user moves two fingers on a trackpad by 30 points in 15 events of 2 points each
- **THEN** the terminal scrolls by one row

### Requirement: The history stands still while the user reads it

While the view is in the history, new output does not move it, also while another tab is shown. When the rows in view leave the history, the view shows the oldest rows that are left.

#### Scenario: Output arrives

- **WHEN** the view is 50 rows up in the history and the program writes 10 lines
- **THEN** the same rows stay in view

#### Scenario: The user goes to another tab and comes back

- **WHEN** the view of a tab is 50 rows up in the history, the user shows another tab, the program of the first writes 10 lines, and the user comes back
- **THEN** the view shows the same rows as before

#### Scenario: The oldest rows are dropped

- **WHEN** the rows in view leave the history because it is full
- **THEN** the view shows the oldest rows that are left

### Requirement: Typing and another numbering bring the view back to the screen

A key, a paste or an inserted text that goes to the program, and a key that begins a composition, bring a view that is in the history back to the screen. So does another numbering of the rows, since no row can then be found by its earlier number, and a program that begins to use the alternate screen, which has no history.

#### Scenario: The user types

- **WHEN** the view is in the history and the user types a letter
- **THEN** the view shows the screen, and the program gets the letter

#### Scenario: The user types in Korean

- **WHEN** the view is in the history and the user types `ㅎ`
- **THEN** the view shows the screen with the composition at the cursor

#### Scenario: The user pastes or inserts an emoji

- **WHEN** the view is in the history, and the user pastes a text with the menu or chooses an emoji from the list of macOS
- **THEN** the view shows the screen, and the program gets the text

#### Scenario: A program begins to use the alternate screen

- **WHEN** the view is in the history of the main screen, and the program sends `CSI ? 1049 h`
- **THEN** the view shows the alternate screen

#### Scenario: The rows get another numbering

- **WHEN** the view is in the history and the terminal gets other columns
- **THEN** the view shows the screen

### Requirement: The app holds only the rows near the view

The app keeps, for each shown terminal, the shown rows and at most as many again above and below them. While the user selects a word or a line, or points at an address with `cmd` held, the app also keeps the rows over which that word, line or address wraps, and asks the holder for those that it does not have. When they have not come 5 s after the app asked, nothing is selected, copied or opened, and the app shows `글을 모두 불러오지 못해서 선택하지 못했어요. 다시 시도해 주세요` for a selection and `주소를 모두 불러오지 못해서 열지 못했어요. 다시 시도해 주세요` for an address. A later click, selection or copy drops the selection or the click that waits for rows, and rows that come then change nothing. While the user finds a text, the app also reads the history in pieces of at most 1,000 rows, keeps at most two pieces at a time, and of the pieces that it has read the places of the matches alone, which it drops when the find bar closes. The app keeps no row of a terminal that is not shown.

#### Scenario: A long way back

- **WHEN** the user scrolls through 10,000 rows of a history
- **THEN** the app holds at no time more than three times the shown rows of that terminal

#### Scenario: A word begins above the kept rows

- **GIVEN** a word, a line and an address, each of which wraps over more rows than the app keeps above the view
- **WHEN** the user double-clicks the end of the word, triple-clicks the end of the line, or clicks the end of the address with `cmd` held
- **THEN** the whole word or the whole line is selected, and the whole address is opened

#### Scenario: The pointer rests on an address that begins above the kept rows

- **WHEN** an address wraps over more rows than the app keeps above the view, and the user points at its end with `cmd` held and does not click
- **THEN** the label shows the address from its beginning

#### Scenario: The rows above do not come

- **GIVEN** a word, a line and an address that begin above the kept rows, and a holder that does not answer a request to read
- **WHEN** the user double-clicks the word, triple-clicks the line, or clicks the address with `cmd` held, and 5 s pass
- **THEN** nothing is selected, copied or opened, and the app shows `글을 모두 불러오지 못해서 선택하지 못했어요. 다시 시도해 주세요` for the word and for the line, and `주소를 모두 불러오지 못해서 열지 못했어요. 다시 시도해 주세요` for the address

#### Scenario: The user selects something else before the rows come

- **GIVEN** a word that begins above the kept rows, and a holder that answers a request to read after 3 s
- **WHEN** the user double-clicks the end of that word, selects `ls` in another row 1 s later and copies it, and the rows come
- **THEN** `ls` is still selected, and the clipboard holds `ls`

#### Scenario: The user clicks elsewhere before the rows come

- **GIVEN** a word and an address that begin above the kept rows, and a holder that answers a request to read after 3 s
- **WHEN** the user double-clicks the end of the word, or clicks the end of the address with `cmd` held, clicks in another row 1 s later, and the rows come
- **THEN** nothing is selected, the clipboard stays as it was, and no address is opened

#### Scenario: Another tab is shown

- **WHEN** the user switches from one tab to another
- **THEN** the app holds no row of the first one any more

#### Scenario: The drawer is not shown any more

- **WHEN** the user closes the drawer of the shown tab
- **THEN** the app holds no row of the drawer any more

#### Scenario: The user finds a text in a long history

- **WHEN** the user finds a text in a history of 10,000 rows, goes through its matches and closes the find bar
- **THEN** no request of the app asks for more than 1,000 rows, the app holds at no time more than 2,000 rows beside those near the view, and after the close it holds those near the view alone and the place of no match

### Requirement: The app does not wait for rows

The place of a row that the holder has not sent yet is empty until the row comes, and the app goes on taking keys.

#### Scenario: Rows that did not come yet

- **WHEN** the view moves to rows that the holder has not sent yet
- **THEN** their place is empty until they come, and the app goes on taking keys

### Requirement: A link under the pointer shows its address

While Command is held over a link, the app underlines the link and shows its address in a label. The label is one row high and as long as the address, and stands at the lower edge of the place of the terminals, from the left edge. While the pointer is less than a row above it or in it, it stands at the upper edge. Where the find bar stands at one of these edges, the label stands beside the find bar. The label takes no click, and a notice is shown beside it.

#### Scenario: The text and the address differ

- **WHEN** a program writes the text `https://example.com` with a link to `https://example.org/a`, and the user holds Command over it
- **THEN** the text is underlined, and the label shows `https://example.org/a`

#### Scenario: Command is let go or the pointer leaves

- **WHEN** a link is underlined, and the user lets Command go or moves the pointer off the link
- **THEN** the link is not underlined any more, and the label is gone

#### Scenario: An address that is longer than the notice

- **WHEN** the user holds Command over a link whose address is longer than a row of the terminals
- **THEN** the label is as long as the row, shows the beginning of the address and closes with `…`

#### Scenario: A short address

- **WHEN** the user holds Command over a link to `https://example.org/a` in the first row of a terminal with 80 columns
- **THEN** the label stands in the lower left corner of the terminal, ends 8 points after the last letter of the address, and the rest of that row can be read

#### Scenario: The pointer goes to the label

- **WHEN** the label stands at the lower edge, and the user clicks a link in the lowest row with Command
- **THEN** that link opens

#### Scenario: The find bar and a link in the lowest row

- **WHEN** the find bar stands over the first rows, and the user holds Command over a link in the lowest row
- **THEN** the label stands below the find bar, and the text of the find bar can be read

#### Scenario: A link in the lowest row

- **WHEN** the user holds Command over a link in the lowest row of the terminal
- **THEN** the label stands at the upper edge, and the link can be read

#### Scenario: A notice is shown at the same time

- **WHEN** a notice says that the tabs cannot be saved, and the user holds Command over a link
- **THEN** the notice and the address can both be read

### Requirement: A link is opened with Command

A click with Command on a link opens it, and the program gets nothing of that click, also when it asked for the mouse. The button has to be pressed and released over the same link. A click without Command opens nothing.

#### Scenario: A click with Command

- **WHEN** a program writes the text `문서` with a link to `https://example.org/a`, and the user clicks on it with Command
- **THEN** `https://example.org/a` is opened

#### Scenario: A plain click

- **WHEN** the user clicks on a link without Command
- **THEN** nothing is opened

#### Scenario: A program that asked for the mouse

- **WHEN** the program asked for the mouse and the user clicks on a link with Command
- **THEN** the link is opened, and the program gets nothing

#### Scenario: The pointer leaves the link before the release

- **WHEN** the user presses on a link with Command, moves off it and lets go
- **THEN** nothing is opened, and the program gets nothing

### Requirement: An address in the text is a link

An address in plain text that begins with `http://` or `https://` is a link, over all rows that its line wraps over. It ends before a blank, before a character outside ASCII and at a line end that the program wrote. A closing bracket without its opening one and a mark that ends a sentence are not part of it. An address of more than 2083 bytes is no link.

#### Scenario: An address over two rows

- **WHEN** an address wraps at the right edge and goes on in the next row
- **THEN** a click with Command on either row opens the whole address

#### Scenario: An address without encryption

- **WHEN** a row holds `see http://example.com/a now`
- **THEN** the link is `http://example.com/a`

#### Scenario: A Korean particle after an address

- **WHEN** a row holds `https://example.com/a를 보세요`
- **THEN** the link is `https://example.com/a`

#### Scenario: The program breaks an address itself

- **WHEN** a program writes `https://example.com/a`, a line end and `/b` in the next row, and the user holds Command over the first row
- **THEN** the link is `https://example.com/a`, and the label shows this address

#### Scenario: An address in brackets

- **WHEN** a row holds `(https://example.com/a).`
- **THEN** the link is `https://example.com/a`

#### Scenario: An address that holds both brackets

- **WHEN** a row holds `https://example.com/a_(b)`
- **THEN** the link is `https://example.com/a_(b)`

#### Scenario: An address that is too long

- **WHEN** a program writes an address of 2084 bytes, and the user clicks on it with Command
- **THEN** nothing is opened

### Requirement: Only known kinds of addresses are opened

The app opens `http`, `https` and `mailto` with the app that the user set in macOS. It shows a `file` address of this computer in the Finder and does not open the file. A `file` address without a host, or with the host `localhost`, is one of the computer whose holder the window shows. A path in it that does not begin with `/` is looked for in the folder in which the app was started. The app opens no other address and no file that is gone, and a notice then says why.

#### Scenario: An address of the web or of mail

- **WHEN** the user opens the link `https://example.com`, `http://example.com` or `mailto:ada@example.com`
- **THEN** the app that the user set in macOS for that kind opens it

#### Scenario: A file of this computer

- **WHEN** the user opens the link `file:///Users/ada/run.command`
- **THEN** the Finder shows the file, and the file does not run

#### Scenario: A file of another computer

- **WHEN** the user opens a `file` link whose host is not this computer
- **THEN** nothing is opened
- **AND** a notice says `다른 컴퓨터의 파일이라 열 수 없어요`

#### Scenario: A file without a host while the window shows another computer

- **WHEN** the window shows 회사 맥, a program there writes a link to `file:///Users/ada/run.command`, and the user opens it
- **THEN** the Finder of this computer shows nothing
- **AND** a notice says `다른 컴퓨터의 파일이라 열 수 없어요`

#### Scenario: The host localhost while the window shows another computer

- **WHEN** the window shows 회사 맥, a program there writes a link to `file://localhost/Users/ada/run.command`, and the user opens it
- **THEN** the Finder of this computer shows nothing
- **AND** a notice says `다른 컴퓨터의 파일이라 열 수 없어요`

#### Scenario: A path that does not begin with a slash

- **WHEN** the app was started in the folder `/Users/ada/work`, which holds `notes.md`, and the user opens the link `file:notes.md`
- **THEN** the Finder shows `/Users/ada/work/notes.md`

#### Scenario: A file that is gone

- **WHEN** the user opens a `file` link of this computer, and there is no file at its path
- **THEN** nothing is opened
- **AND** a notice says `파일을 찾지 못했어요. 옮겼거나 지웠는지 확인해 주세요`

#### Scenario: Another kind of address

- **WHEN** the user opens a link that begins with `ssh://`
- **THEN** nothing is opened
- **AND** a notice says `http, https, mailto, file 주소만 열 수 있어요`

### Requirement: A paste is marked for a program that asks for it

While mode 2004 is set, the app sends a paste between `CSI 200 ~` and `CSI 201 ~`, with each line end as one line feed. While it is not set, the app sends each line end as the byte 0x0D.

#### Scenario: A program that asked for marks

- **WHEN** mode 2004 is set and the user pastes two lines
- **THEN** the program gets `CSI 200 ~`, the two lines with a line feed between them, and `CSI 201 ~`

#### Scenario: A line end of two characters

- **WHEN** mode 2004 is not set and the pasted text holds one line end of CR and LF
- **THEN** the program gets one byte 0x0D for it

#### Scenario: A line end of one character

- **WHEN** mode 2004 is not set and the pasted text holds one line end of LF alone and one of CR alone
- **THEN** the program gets one byte 0x0D for each

#### Scenario: A line end of two characters between the marks

- **WHEN** mode 2004 is set and the pasted text holds two lines with a line end of CR and LF between them
- **THEN** the program gets one line feed between the two lines, and no CR

### Requirement: A paste carries no control characters

The app leaves out of a paste each control character other than a tab and a line end: U+0000 to U+001F, U+007F, and U+0080 to U+009F.

#### Scenario: A text that ends the marks itself

- **WHEN** mode 2004 is set and the pasted text holds `CSI 201 ~` and then `rm -rf ~`
- **THEN** the program gets one `CSI 201 ~`, at the end of the paste

#### Scenario: A tab in the text

- **WHEN** the pasted text is `a`, a tab, U+0000 and `b`
- **THEN** the program gets `a`, the tab and `b`

#### Scenario: A line end and the control characters above ASCII

- **WHEN** mode 2004 is set, and the pasted text is `a`, U+007F, U+009B, a line feed, U+0080 and `b`
- **THEN** the program gets `a`, the line feed and `b` between the marks

### Requirement: Several lines are pasted into a shell after a question

While mode 2004 is not set, the app asks before it pastes a text with a line end in it, because each line may run at once. Two keys answer it: Escape as the button that pastes nothing does, and Command with Return as the one that pastes does. The answer is for the terminal that the paste was for, and the question closes without a paste when that terminal is gone.

#### Scenario: The user goes on

- **WHEN** mode 2004 is not set and the user pastes three lines
- **THEN** the app asks `3줄을 붙여넣을까요? 줄마다 바로 실행될 수 있어요` with the buttons `붙여넣기` and `취소`
- **AND** the program gets the text after `붙여넣기` is pressed

#### Scenario: The user stops

- **WHEN** the user presses `취소`
- **THEN** the program gets nothing

#### Scenario: The user stops with a key

- **WHEN** the question is open, and the user presses Escape
- **THEN** the question closes, and the program gets nothing

#### Scenario: The user goes on with a key

- **WHEN** the question is open, and the user presses Command with Return
- **THEN** the question closes, and the program gets the text

#### Scenario: Return alone

- **WHEN** the question is open, and the user presses Return
- **THEN** the question stays open, and the program gets nothing

#### Scenario: One line that ends in a line end

- **WHEN** mode 2004 is not set and the user pastes `ls` with a line end after it
- **THEN** the app asks `1줄을 붙여넣을까요? 줄마다 바로 실행될 수 있어요`, and the program gets nothing before the answer

#### Scenario: Another terminal has the focus at the answer

- **WHEN** the question is open for a paste into the drawer, a new tab that a waiting command opened gets the focus, and the user presses `붙여넣기`
- **THEN** the shell of that drawer gets the text, and the new tab gets nothing

#### Scenario: The terminal is gone before the answer

- **WHEN** the question is open for a paste into a terminal, and another viewer closes its tab
- **THEN** the question is closed, and no program gets the text

#### Scenario: The program asked for marks

- **WHEN** mode 2004 is set and the user pastes three lines
- **THEN** the text is pasted without a question

### Requirement: A paste arrives in one piece

The app sends a paste with its marks in one message, so that nothing of another viewer comes between.

#### Scenario: Another viewer types during a paste

- **WHEN** mode 2004 is set, and the user pastes a text of 1,000,000 bytes while another viewer types into the same terminal
- **THEN** the program gets nothing of the other viewer between `CSI 200 ~` and `CSI 201 ~`

### Requirement: A paste holds at most 1 MB

The app pastes up to 1,000,000 bytes of UTF-8 text and refuses a larger one whole.

#### Scenario: The largest text

- **WHEN** the clipboard holds a text of 1,000,000 bytes and the user pastes it
- **THEN** the program gets the whole text

#### Scenario: A larger text

- **WHEN** the clipboard holds a text of 1,000,001 bytes and the user pastes
- **THEN** the program gets nothing
- **AND** a notice says `1MB보다 큰 글은 붙여넣을 수 없어요. 파일로 저장해서 경로를 붙여넣어 주세요`

### Requirement: Files are pasted as their paths

When the clipboard holds files, the app pastes their paths, separated by spaces, each quoted so that a shell reads it as one word. When it holds neither text nor files, nothing is pasted.

#### Scenario: A file with a space in its name

- **WHEN** the user copies the file `/Users/ada/my notes.md` in the Finder and pastes
- **THEN** the program gets `'/Users/ada/my notes.md'`

#### Scenario: Two files

- **WHEN** the user copies the files `/Users/ada/my notes.md` and `/Users/ada/to do.md` in the Finder and pastes
- **THEN** the program gets `'/Users/ada/my notes.md' '/Users/ada/to do.md'`

#### Scenario: A file with a quote in its name

- **WHEN** the user copies the file `/Users/ada/it's.md` in the Finder and pastes
- **THEN** the program gets `'/Users/ada/it'\''s.md'`

#### Scenario: An image without a file

- **WHEN** the clipboard holds an image alone and the user presses Command-V
- **THEN** the program gets nothing

### Requirement: A program may write the clipboard while the user works in it

The app writes the text that a program sends with OSC 52 to the clipboard when the window is active and the terminal of the program is the focused one. A text that comes at another time is dropped. How long such a text can be, and that no program reads the clipboard, is in the spec `engine`.

#### Scenario: The focused terminal

- **WHEN** the program of the focused terminal sends `안녕` with OSC 52
- **THEN** the clipboard holds `안녕`

#### Scenario: A terminal in the background

- **WHEN** a program of a tab that is not shown sends a text with OSC 52
- **THEN** the clipboard stays as it was

#### Scenario: The user works in another app

- **WHEN** another app is active, and the program of the focused terminal sends a text with OSC 52
- **THEN** the clipboard stays as it was

#### Scenario: A shown terminal without the focus

- **WHEN** the drawer is focused, and the program of the agent terminal above it sends a text with OSC 52
- **THEN** the clipboard stays as it was

#### Scenario: The user goes to the terminal later

- **WHEN** a program of a tab that is not shown sent a text with OSC 52, and the user then shows that tab
- **THEN** the clipboard stays as it was

### Requirement: A program that asks learns of the focus

While mode 1004 is set, the app sends `CSI I` when the terminal gets the focus of the active window and `CSI O` when it loses it.

#### Scenario: Another app becomes active

- **WHEN** mode 1004 is set in the focused terminal and the user makes another app active
- **THEN** the program gets `CSI O` once

#### Scenario: The tab changes

- **WHEN** mode 1004 is set in the agent terminals of two tabs, and the user switches from the first to the second
- **THEN** the first program gets `CSI O` and the second `CSI I`

#### Scenario: hanji becomes active again

- **WHEN** mode 1004 is set in the focused terminal, another app is active, and the user comes back to hanji
- **THEN** the program gets `CSI I` once

#### Scenario: The focus moves to the drawer

- **WHEN** mode 1004 is set in the agent terminal and in the drawer below it, and the focus moves from the first to the second
- **THEN** the program of the agent terminal gets `CSI O`, and that of the drawer `CSI I`

#### Scenario: A program that did not ask

- **WHEN** mode 1004 is not set in the focused terminal, and the user makes another app active and comes back
- **THEN** the program gets no byte

### Requirement: A program that asks for a colour gets the one on the screen

The app tells the holder the colours of the description when it attaches and when they change, so that the answers to queries for colours are what the user sees.

#### Scenario: The background is asked for

- **WHEN** the description gives the background `#102030`, and a program asks for it with OSC 11
- **THEN** the answer holds the red, green and blue of `#102030`

#### Scenario: The colours changed

- **WHEN** the description gives another background for the dark appearance, macOS changes from light to dark, and a program then asks for the background with OSC 11
- **THEN** the answer holds the background of the dark appearance

#### Scenario: The colour of the text is asked for

- **WHEN** the description gives the text the colour `#e0e0d0`, and a program asks for it with OSC 10
- **THEN** the answer holds the red, green and blue of `#e0e0d0`

#### Scenario: A new configuration comes into force

- **WHEN** a configuration with another background comes into force, and a program that ran before then asks for the background with OSC 11
- **THEN** the answer holds the new background

### Requirement: The app tells the room of the terminals it shows

The app tells the holder how many columns and rows of which size in pixels fit in the region of each shown terminal, and tells it again when one of these numbers changes. It tells no such change for a terminal that is not shown. Which viewer decides the size of a terminal is in the spec `holder`.

#### Scenario: The window changes with a tab in the background

- **WHEN** the window gets wider while the first of two tabs is shown
- **THEN** a new room is told for the agent terminal of the first tab, and none for that of the second

#### Scenario: The tab in the background is shown

- **WHEN** the user then switches to the second tab
- **THEN** the present room is told for its agent terminal

#### Scenario: The window gets taller

- **WHEN** the window gets taller by three rows, and its width stays
- **THEN** a room with three rows more is told for the agent terminal of the shown tab

#### Scenario: The window changes by less than a cell

- **WHEN** the window gets wider and no further column fits
- **THEN** no room is told

#### Scenario: The cells alone change their size

- **WHEN** the window moves from a screen of scale 2 to one of scale 1, and the same columns and rows fit
- **THEN** a new room with the new size in pixels is told for each shown terminal

### Requirement: A terminal that is not shown starts with the room it would have

A request that starts or opens a terminal that is not shown, which is `open`, `open-drawer` or `start` of the spec `holder`, carries the room that the terminal would have if it were shown now.

#### Scenario: A new tab

- **WHEN** the drawer of the shown tab is open, and the user opens a tab
- **THEN** `open` carries the room of an agent terminal without a drawer below it

#### Scenario: All agents start with the app

- **WHEN** the app starts with three tabs that are `off`, shows the third, and the option `:start-agents` is `:at-once`
- **THEN** `start` carries for the other two the room that the agent terminal of the third has

#### Scenario: The drawer of a tab in the background

- **WHEN** a command opens the drawer of a tab that is not shown
- **THEN** `open-drawer` carries the room that the drawer would have if that tab were shown with its drawer open

### Requirement: A room is told once it has settled

While the user drags an edge or macOS moves the edges, the app tells a new room when the columns and rows stayed the same for 100 ms or the movement ended. A change that is made in one step is told at once.

#### Scenario: A drag over 30 columns

- **WHEN** the user drags the edge over 30 columns without a pause and lets go
- **THEN** one new room is told for each shown terminal

#### Scenario: A pause in a drag

- **WHEN** the user drags the edge over 10 columns, holds it still for 100 ms, drags it over 10 more without a pause and lets go
- **THEN** two new rooms are told for each shown terminal, one at the pause and one at the end

#### Scenario: The drawer opens

- **WHEN** the user opens the drawer
- **THEN** one new room is told for the agent terminal and one for the drawer, without the wait of 100 ms

#### Scenario: The window fills the screen

- **WHEN** the user has macOS zoom the window or show it on the full screen, and macOS moves the edges there in many steps
- **THEN** one new room is told for each shown terminal

### Requirement: A screen of another size is drawn as far as it fits

The app draws a terminal in the size that the terminal has. A smaller screen is drawn from the upper left of the region on the background colour. Of a larger one the app draws the part that holds the cursor, moved from the upper left no further than the cursor needs. A view of the history that does not hold the cursor shows the columns from the first. While a composition is open, that part is moved to the right as far as the end of the composition needs, which can be further than the cursor needs.

#### Scenario: Before the rows of the new size arrive

- **WHEN** the window got wider and the rows of the new size did not come yet
- **THEN** the rows of the old size are drawn from the upper left of the region, and the rest of the region shows the background colour

#### Scenario: Another viewer has a larger window

- **WHEN** another viewer decides the size of a shown terminal, it has 200 columns, 100 fit in the region, and the cursor is in column 150
- **THEN** the columns 51 to 150 are drawn

#### Scenario: The history of a terminal that is wider than the region

- **WHEN** a shown terminal has 200 columns, 100 fit in the region, the cursor is in column 150, and the user scrolls back until the row of the cursor is not in the view
- **THEN** the columns 1 to 100 are drawn

#### Scenario: Another viewer has a taller window

- **WHEN** another viewer decides the size of a shown terminal, it has 60 rows, 30 fit in the region, and the cursor is in row 50
- **THEN** the rows 21 to 50 are drawn

#### Scenario: A composition in a screen that is larger than the region

- **WHEN** a shown terminal has 200 columns, 100 fit in the region, the cursor is in column 150, and the composition is `한글`
- **THEN** the columns 54 to 153 are drawn, with `한글` in the last four of them

### Requirement: A room has at most 1,000 columns and 500 rows

The app tells no room of more than 1,000 columns or 500 rows. The rest of a larger region shows the background colour.

#### Scenario: Small text on a large screen

- **WHEN** 1,100 columns and 550 rows of the font would fit in the region
- **THEN** a room of 1,000 columns and 500 rows is told
- **AND** the rest of the region shows the background colour

### Requirement: Nothing is drawn while nothing changes

The app makes a frame only when what the window shows has changed. While nothing changes it uses at most 60 ms of processor time in 60 s.

#### Scenario: A window at rest

- **WHEN** the window is visible with 11 tabs, the cursor does not blink, and no terminal and no status changes for 60 s
- **THEN** the app makes no frame, and its processor time grows by at most 60 ms

#### Scenario: Output in a tab that is not shown

- **WHEN** the program of a tab in the background writes text and its status stays the same
- **THEN** the app makes no frame

### Requirement: A frame shows the latest state

The app makes at most one frame for each refresh of the screen, and each frame shows the last state that the holder sent.

#### Scenario: Output faster than the screen

- **WHEN** a program writes 100 MB of text without a pause
- **THEN** no refresh gets two frames
- **AND** each frame, the last one included, is on the screen within two refreshes after the holder sent the state that it shows

### Requirement: What is sent together is drawn together

Rows, cursor and modes that the holder sends as one change appear in one frame.

#### Scenario: Many rows at once

- **WHEN** the holder sends 60 changed rows as one change
- **THEN** no frame shows a part of them

#### Scenario: Rows with a cursor and a mode

- **WHEN** the cursor is hidden, and the holder sends as one change a new last row, the cursor in that row, and that the cursor is shown
- **THEN** no frame shows the new row without the cursor in it, and none shows the cursor in another row

### Requirement: A change is drawn within 8 ms

On a Mac with an Apple M4, the app hands a frame to the screen at most 8 ms after the change arrived from the holder, for 99 of 100 changes, with a grid of 200 columns and 60 rows in which every cell changes.

#### Scenario: A full redraw

- **WHEN** a recorded program redraws all 12,000 cells 1,000 times, 20 ms apart
- **THEN** at least 990 of the frames are handed over within 8 ms

### Requirement: Drawing holds up no key

A key is sent to the holder within 16 ms after macOS gave it to the app, also while the screen takes no frame and while the holder sends output.

#### Scenario: A screen that takes no frame

- **WHEN** the screen gives no room for a new frame for 1 s, and the user presses Control-C
- **THEN** the holder gets Control-C within 16 ms

#### Scenario: A stream of output while the user types

- **WHEN** the holder sends output without a pause, and the user presses Control-C
- **THEN** the holder gets Control-C within 16 ms

### Requirement: Moving parts share four steps a second

What moves without a change of the holder, a blinking cursor and a turning sign, changes at most 4 times a second and all of it in the same frames.

#### Scenario: Five agents work

- **WHEN** the agent list shows a turning sign for each of five agents with the status `working`, and the cursor blinks
- **THEN** the app makes at most 4 frames in a second for the signs and the cursor together
- **AND** each frame in which the cursor appears or goes also shows the next step of each sign

### Requirement: The cursor blinks only when it is asked to

The cursor blinks only when the program or the description asks for it, and stands still after 10 s without a key, without output, without a configuration that came into force and without an opening of the settings. What the program asks for goes before what the description says.

#### Scenario: Nobody asks for a blinking cursor

- **WHEN** neither the program nor the description asks for a blinking cursor
- **THEN** the cursor stays drawn, and no frame is made for it

#### Scenario: A cursor that blinks

- **WHEN** a program asked for a blinking cursor, and 10 s pass without a key and without output
- **THEN** the cursor blinks during them and then stays drawn, and no further frame is made for it

#### Scenario: The description asks for a blinking cursor

- **WHEN** the description asks for a blinking cursor, the program asks for nothing, and the user presses a key
- **THEN** the cursor blinks

#### Scenario: A configuration comes into force while the cursor stands still

- **WHEN** the description asks for a blinking cursor, 10 s passed without a key and without output, and a file of the person is saved so that the configuration comes into force anew
- **THEN** the cursor blinks again, for 10 s

#### Scenario: The settings open while the cursor stands still

- **WHEN** the description asks for a blinking cursor, 10 s passed without a key and without output, and the person chooses `설정…` in the menu
- **THEN** the cursor of the sample in the settings blinks, for 10 s

#### Scenario: Output without a key

- **WHEN** the description asks for a blinking cursor, and a program prints a line every 6 s while no key is pressed
- **THEN** the cursor still blinks after 18 s

#### Scenario: The program asks for a steady cursor

- **WHEN** the description asks for a blinking cursor, and the program sends `CSI 2 SP q`
- **THEN** the cursor stays drawn, and no frame is made for it

### Requirement: A hidden window draws nothing

While the window is hidden, the app draws none of its content, runs no timer for drawing and asks the holder for no rows. It goes on taking statuses. The first frame after it is shown again holds the state of that moment.

#### Scenario: Agents work behind a hidden window

- **WHEN** the window is hidden for 60 s while the agent of the shown tab writes output
- **THEN** the app makes no frame of the size of the window, no timer for drawing wakes it, and the holder sends it no rows

#### Scenario: An agent asks behind a hidden window

- **WHEN** the window is hidden, and the agent of a tab becomes `blocked`
- **THEN** VoiceOver gets the sentence for it while the window is still hidden

#### Scenario: The window comes back

- **WHEN** the window is shown again
- **THEN** its first frame shows the rows and the statuses of that moment

### Requirement: Drawing goes on after the screen went away

After a screen slept, woke, was unplugged or changed its refresh rate, the app draws again within 1 s.

#### Scenario: An external screen comes back or goes

- **WHEN** the window is on an external screen that sleeps and wakes, is unplugged or changes its refresh rate, and the program then writes a line
- **THEN** the line is shown within 1 s

### Requirement: The app takes at most 40 MB beside its surfaces

The memory in this spec is the physical footprint that `footprint` prints. The footprint of the app is that of its two programs, `hanji` and `hanji-app`, together. While the window is visible, the app takes at most 40 MB and the size of two surfaces of the window, where one surface is 4 bytes for each pixel. For a window of 1200 by 800 points at scale 2 that is 70 MB.

The state in which it is measured is this: 11 tabs, each of whose agent terminals was given the same recording of a session of Claude Code, one tab shown, no drawer opened, the configuration that hanji ships, and 60 s without a change. The limit holds as well after the drawer of each tab was opened in that state, while the drawer of the shown tab stays open.

#### Scenario: The window of the measurements

- **WHEN** the state is reached with a window of 1200 by 800 points at scale 2
- **THEN** the footprint of the app is at most 70 MB

#### Scenario: A window that fills a screen

- **WHEN** the state is reached with a window of 1512 by 982 points at scale 2
- **THEN** the footprint of the app is at most 86 MB

#### Scenario: A large window

- **WHEN** the state is reached with a window of 2560 by 1440 points at scale 2
- **THEN** the footprint of the app is at most 153 MB

#### Scenario: A window at scale 1

- **WHEN** the state is reached with a window of 1200 by 800 points at scale 1
- **THEN** the footprint of the app is at most 48 MB

#### Scenario: The drawers were opened

- **WHEN** the state is reached with a window of 1200 by 800 points at scale 2, the drawer of each tab is then opened, and the drawer of the shown tab stays open for 60 s without a change
- **THEN** the footprint of the app is at most 70 MB

### Requirement: The app and the holder take at most 120 MB together

In the state that the memory of the app is measured in, with a window of 1200 by 800 points at scale 2, the footprints of the app and of the holder add up to at most 120 MB. No other program of the bundle runs in that state.

#### Scenario: The sum at the window of the measurements

- **WHEN** the footprints of `hanji`, `hanji-app` and `hanji-holder` are read one after the other in that state
- **THEN** their sum is at most 120 MB

#### Scenario: The programs that run in that state

- **WHEN** the programs of the bundle that run in that state are listed
- **THEN** they are one `hanji`, one `hanji-app` and one `hanji-holder`

### Requirement: hanji takes less memory than Ghostty and herdr

In the state that the memory of the app is measured in, with a window of any size, the footprints of the app and of the holder add up to less than those of Ghostty and herdr with the same window and the same 11 recordings.

#### Scenario: Beside what it replaces

- **WHEN** Ghostty and herdr show the same 11 recordings in a window of the same size on the same screen
- **THEN** the sum of hanji is smaller than the sum of the processes of Ghostty and herdr

### Requirement: A hidden window gives its memory back

When the window has been hidden for 10 s, the app takes at most 40 MB. It takes the memory again when the window is shown.

#### Scenario: The window is minimised

- **WHEN** the user minimises the window and 10 s pass
- **THEN** the footprint of the app is at most 40 MB

#### Scenario: The window is hidden in another way

- **WHEN** the user closes the window, goes to another space or covers the window whole, and 10 s pass
- **THEN** the footprint of the app is at most 40 MB

#### Scenario: The window comes back after its memory was given back

- **WHEN** the window was minimised for 60 s and is shown again
- **THEN** its first frame shows the whole content, and 60 s later the footprint of the app is within the limit for a visible window

#### Scenario: A short look away

- **WHEN** the window is covered for 5 s and shown again
- **THEN** its content is there in the first frame

### Requirement: Use does not make the app grow

The app keeps to its limit of memory however long it runs and however much passes through it.

#### Scenario: A long day

- **WHEN** 1 GB of recorded output is written to the shown terminal, the tab is switched 1,000 times, the drawer is opened and closed 1,000 times, and 60 s pass without a change
- **THEN** the footprint of the app is within the limit for its window

### Requirement: VoiceOver reads the shown rows

Each shown terminal is a text area for the accessibility interface of macOS. Its value and its visible range are the shown rows, and it answers for the lines, for the text of a range, for the range at a point and for the frame of a range on the screen.

#### Scenario: The drawer is open

- **WHEN** a tool reads the elements of the window while the drawer of the shown tab is open
- **THEN** it finds two text areas, one with the rows of the agent terminal and one with those of the drawer

#### Scenario: A long history

- **WHEN** the terminal holds 10,000 rows of history and shows 40 rows
- **THEN** the value and the visible range hold the text of the 40 rows

#### Scenario: A tool asks for a line, a text and a point

- **WHEN** the third shown row holds `a한b`, and a tool asks for the line of `한`, for the text of the range of `한`, and for the range at a point in its cells
- **THEN** the answers are the third line, `한` and the range of `한`

#### Scenario: The frame of a syllable

- **WHEN** a tool asks for the frame of the range that holds `한`
- **THEN** the answer is the rectangle of its two cells in the coordinates of the screen

#### Scenario: The user scrolls

- **WHEN** the user scrolls back by 40 rows
- **THEN** the value holds the text of the rows that are now shown

### Requirement: The focused terminal is the focused element

macOS learns from the app that the focused terminal holds the focus, where its cursor is and what is selected.

#### Scenario: The focus moves to the drawer

- **WHEN** the user moves the focus to the drawer
- **THEN** the focused element of the app is the text area of the drawer, and not the window

#### Scenario: The cursor moves

- **WHEN** the cursor of the focused terminal moves to another row
- **THEN** the selected range that the text area gives is the position of the cursor

#### Scenario: A word is selected

- **WHEN** the user selects a word in the focused terminal
- **THEN** the selected range and the selected text that the text area gives are those of the word

### Requirement: Changes are told at most once a second

The app gathers the changes of the focused terminal and tells the accessibility interface of them at most once a second. The notice says that the layout changed and names the text area of that terminal. It does not say whether the text, the focus or the selection changed. A tool that reads the text area then gets the state at that time. The rows of the agent list, the buttons and the other elements that the interface holds change at the same pace, at most once a second.

A change that waits is told when the second since the last telling is over, also while further changes follow and also when the focused terminal does not change. A hidden window is told nothing, and the interface holds the present elements when the window is shown again.

#### Scenario: A stream of output

- **WHEN** the program of the focused terminal writes 50 lines a second for 10 s
- **THEN** at most 11 such notices are given for its text area

#### Scenario: A stream of output is told while it goes on

- **WHEN** the program of the focused terminal writes 50 lines a second for 10 s
- **THEN** at least 9 such notices are given for its text area in those 10 s

#### Scenario: Two tabs open within a second

- **WHEN** nothing changed for 2 s, another viewer opens a tab, and 300 ms later a second one
- **THEN** the interface holds the row of the first tab at once, and the row of the second 1 s after that and not before

#### Scenario: A tab closes while the focused terminal rests

- **WHEN** another viewer closes a tab that is not shown, and the focused terminal does not change for a minute
- **THEN** the interface holds the rows without that tab within 1 s

#### Scenario: A tab closes behind a hidden window

- **WHEN** another viewer closes a tab while the window is minimised, and the window is shown again a minute later
- **THEN** the interface is told nothing while the window is minimised, and holds the rows without that tab when the window is shown

#### Scenario: Two changes in one second

- **WHEN** the program of the focused terminal writes `a`, 200 ms later `b` after it, and then nothing more
- **THEN** such a notice is given within 1 s after `b`, and the value that a tool then reads holds `ab`

#### Scenario: The text, the selection and the focus change

- **WHEN** the program of the agent terminal writes a line, the user selects a word in that terminal 2 s later, and moves the focus to the drawer 2 s after that
- **THEN** such a notice is given for each of the three changes, the first two with the text area of the agent terminal and the third with that of the drawer
- **AND** none of them says that the text, the selection or the focus changed

### Requirement: A press acts on the element that was told last

A press through the accessibility interface acts on the element that the app last told the interface, also while a change waits to be told, and does what that element did when it was told. A node runs the command that it had then, and a command that names a tab that is gone is refused, as after a click. A button that marks something marks it, also when it is pressed again.

A press does nothing when its thing is gone, such as a computer that left the list of computers or a question that is no longer the open one. A press of a node, of the button `새 탭` of a window without a tab or of a button of a question that was told while the window showed another computer does nothing. A press of an element beside an open question or beside the open list of computers does nothing either.

A press of a node runs the command that the node has for a click, however soon it follows another press. No press runs the command for a double click.

#### Scenario: A press before the layout changes

- **WHEN** a button `새 탭` stands below the agent list, and the user presses it through VoiceOver while two tabs are open and nothing changes
- **THEN** one tab opens

#### Scenario: Five presses within a second

- **WHEN** a button `새 탭` stands below the agent list, and the user presses it through VoiceOver five times, 200 ms apart, each time after the tab of the press before was opened and shown
- **THEN** each press opens one tab, and none shows a tab that was open before

#### Scenario: A button after a tab was closed

- **WHEN** a button `새 탭` stands below the agent list, another viewer closes the last of three tabs, and the user presses the button through VoiceOver before that change was told
- **THEN** a tab opens

#### Scenario: A row after a tab was opened above it

- **WHEN** another viewer puts a new tab before the tab `정산`, and the user presses the row of `정산` through VoiceOver before that change was told
- **THEN** `정산` is shown

#### Scenario: A row after a tab was closed above it

- **WHEN** another viewer closes the tab before the tab `정산`, and the user presses the row of `정산` through VoiceOver before that change was told
- **THEN** `정산` is shown

#### Scenario: The row of a closed tab

- **WHEN** another viewer closes the second of four tabs while the first is shown, and the user presses the row of the closed tab through VoiceOver before that change was told
- **THEN** the first tab stays shown, and a notice names the refusal `no-such-tab`

#### Scenario: A press after the change was told

- **WHEN** a button `새 탭` stands below the agent list, two tabs are opened, and the user presses the button through VoiceOver after that change was told
- **THEN** one more tab opens

#### Scenario: A computer above the pressed one left the list

- **WHEN** the list of computers is open, a computer above 회사 맥 leaves it, and the user presses 회사 맥 through VoiceOver before that change was told
- **THEN** the window changes to 회사 맥

#### Scenario: The pressed computer left the list

- **WHEN** the list of computers is open, 회사 맥 leaves it, and the user presses 회사 맥 through VoiceOver before that change was told
- **THEN** the list stays open, and the window shows the computer that it showed

#### Scenario: Another question before closing is open

- **WHEN** the question before the tab `정산` closes goes because another viewer closes that tab, the question before the tab `배포` closes opens, and the user presses the `닫기` of the first through VoiceOver before that change was told
- **THEN** `배포` stays open, and its question stays open

#### Scenario: The next question was told

- **WHEN** the question before the tab `배포` closes took the place of the one before the tab `정산` closes, and the user presses `닫기` through VoiceOver after that change was told
- **THEN** `배포` closes

#### Scenario: Another question before a paste is open

- **WHEN** the question before a paste goes because its tab was closed, the question before a paste into another terminal opens, and the user presses the `붙여넣기` of the first through VoiceOver before that change was told
- **THEN** no program gets a text, and the second question stays open

#### Scenario: A button that leads to a question is pressed twice

- **WHEN** the user presses `이 컴퓨터 열게 하기` on the page of the device 지수의 맥 through VoiceOver, and presses that button again before the page that names what the device could do was told
- **THEN** that page stays open, and the system asks nothing

#### Scenario: An entry of a removal is kept twice

- **WHEN** the user presses `남기기` beside an entry of a removal through VoiceOver, and presses it again before the change was told
- **THEN** the entry stays marked with `남겨요`

#### Scenario: A new device is made an administrator twice

- **WHEN** the user presses `관리자로 지정` on the page that asks whether to add a device through VoiceOver, and presses it again before the change was told
- **THEN** the page still offers `관리자 해제`

#### Scenario: A row beside an open question

- **WHEN** the question before the shown tab closes is open, and the user presses the row of another tab through VoiceOver
- **THEN** the shown tab stays shown, and the question stays open

#### Scenario: A row of the agent list beside the open list of computers

- **WHEN** the list of computers is open, and the user presses the row of another tab through VoiceOver
- **THEN** the shown tab stays shown, and the list stays open

#### Scenario: A computer below an open question

- **WHEN** a question before closing opens over the open list of computers, and the user presses a computer of the list through VoiceOver
- **THEN** the list and the question stay open

#### Scenario: The window changed to another computer

- **WHEN** this computer and 회사 맥 each have a tab 3, the window changes from this computer to 회사 맥 while its first tab is shown there, and the user presses the row of the tab 3 of this computer through VoiceOver before that change was told
- **THEN** the first tab of 회사 맥 stays shown

#### Scenario: The button of a window without a tab after the window changed

- **WHEN** this computer has no tab, the window changes to 회사 맥, and the user presses the button `새 탭` of this computer through VoiceOver before that change was told
- **THEN** no tab opens at 회사 맥

#### Scenario: The answer to a question after the window changed

- **WHEN** the question before the tab 3 of this computer closes was told, the window changes to 회사 맥, the question before its tab 3 closes opens there, and the user presses `닫기` through VoiceOver before that change was told
- **THEN** the tab 3 of 회사 맥 stays open, and its question stays open

#### Scenario: A row that takes a double click is pressed twice

- **WHEN** a row has a command that shows its tab for a click and one that edits its name for a double click, and the user presses it through VoiceOver twice, 100 ms apart
- **THEN** its tab is shown, and no name is edited

### Requirement: The agent list is a list for VoiceOver

The agent list is given as a list, and a node in it that runs a command as an entry that can be pressed. The entry that holds the name of the shown tab is the selected one. Outside the list such a node is a button.

#### Scenario: An agent that waits

- **WHEN** VoiceOver reads the row of a tab with the name `정산` whose agent is `blocked` with the kind `permission`, in the configuration that hanji ships
- **THEN** it gets an entry of a list with `정산` and `허락 필요`

#### Scenario: The entry of the shown tab

- **WHEN** the second of three tabs is shown, and VoiceOver reads the list
- **THEN** the second entry alone is given as selected

#### Scenario: A node outside the list

- **WHEN** a node of the tab bar runs a command
- **THEN** it is given as a button

#### Scenario: A press

- **WHEN** the user presses a row through VoiceOver
- **THEN** its tab is shown, as after a click

### Requirement: A node is read with its label or its texts

VoiceOver reads a node with the label that the description gives it, or else with the texts that the node holds, in their order. A node that runs a command and has neither is read with the name of that command.

#### Scenario: A node with a label

- **WHEN** a node of the user runs a command, has the label `새 탭 열기` and holds the text `+`
- **THEN** its name is `새 탭 열기`

#### Scenario: A node without a label

- **WHEN** a node of the user runs a command, has no label and holds the texts `새` and `탭`
- **THEN** its name holds `새` and then `탭`

#### Scenario: A node without a label and without a text

- **WHEN** a node of the user runs the command `new-tab` on a click, has no label and holds a turning sign alone
- **THEN** its name is `new-tab`

### Requirement: A status that needs the user is spoken

When the row of a tab begins to ask for the person, as the spec `tabs` says, the app gives VoiceOver one sentence with the name of the tab and the accessible name of its status, also when the tab is not shown.

#### Scenario: An agent in the background asks

- **WHEN** the agent of the tab `정산` in the background becomes `blocked` with the kind `permission`
- **THEN** one announcement is given for it, a sentence with `정산` and `허락 필요`

#### Scenario: The same status again

- **WHEN** an agent reports `done` twice for one turn
- **THEN** one announcement is given

### Requirement: Hanji.app holds its five programs

The bundle `Hanji.app` holds the programs `hanji`, `hanji-app`, `hanji-holder`, `hanji-enclave` and `hanji-service` of the same build, and `hanji-app` holds the configuration that hanji ships. macOS starts `hanji`, which has the window, and `hanji` starts `hanji-app`. The app of this spec is these two programs together. When one of the two ends, the other ends within 1 s. The quick terminal has a second `hanji-app`, whose start and end are in the spec `quick-terminal`. It is of the same build as the `hanji` that runs: where a new build was put in place meanwhile, no `hanji-app` of it serves the quick terminal, which shows the text that the spec `quick-terminal` has for this. `hanji-enclave` reaches the Secure Enclave for the keys of the spec `remote`, and runs only while it answers a request. `hanji-service` offers macOS the service of the spec `quick-terminal`. It is the program of a bundle of its own, `Contents/Helpers/hanji-service.app`, and the other four stand in `Contents/MacOS`. When `hanji-enclave` cannot be started or ends without an answer while a person sets up remote access, the app says `이 컴퓨터의 연결 설정을 만들지 못했어요. 다시 시도해 주세요`, and the person can start the setting up again.

#### Scenario: The programs are of one build

- **WHEN** each of the five programs of one bundle runs with `--version`
- **THEN** the five print the same version and the same commit

#### Scenario: The places of the programs

- **WHEN** the programs in `Hanji.app` are listed
- **THEN** `Contents/MacOS` holds `hanji`, `hanji-app`, `hanji-holder` and `hanji-enclave`, and `Contents/Helpers/hanji-service.app/Contents/MacOS` holds `hanji-service`

#### Scenario: The programs of an opened bundle

- **WHEN** the bundle is opened
- **THEN** `hanji` runs and has the window, and `hanji-app` runs as a child of `hanji`

#### Scenario: A new build is in place at the first press

- **GIVEN** `hanji` that runs with its window, whose quick terminal was not shown yet, and a new build that was put in the place of its bundle since
- **WHEN** the person presses a key of the quick terminal
- **THEN** the quick terminal shows `hanji가 업데이트됐어요. hanji를 종료하고 다시 열어 주세요`, the one `hanji-app` that runs then is that of the window, and the window shows its tabs as before

#### Scenario: The program that decides ends

- **WHEN** `hanji-app` is ended from outside while the window shows tabs whose agents work
- **THEN** the window closes and `hanji` ends within 1 s, and the agents work on in the holder

#### Scenario: The program of the window ends

- **WHEN** `hanji` is ended from outside while the window shows tabs whose agents work
- **THEN** `hanji-app` ends within 1 s, and the agents work on in the holder

#### Scenario: The keys are made through the program of the enclave

- **WHEN** a person sets up remote access on a computer with a Secure Enclave
- **THEN** `hanji-enclave` of the bundle was started, and it has ended when the app shows the result

#### Scenario: A signature is made through the program of the enclave

- **GIVEN** a computer on which remote access is set up and `hanji-enclave` does not run
- **WHEN** the computer answers a challenge of the relay with its device key, or its person approves another device
- **THEN** `hanji-enclave` of the bundle was started for that signature, and it has ended when the signature is sent

#### Scenario: The program of the enclave gives no answer

- **WHEN** a person sets up remote access on a computer with a Secure Enclave, and `hanji-enclave` cannot be started or crashes
- **THEN** the app says `이 컴퓨터의 연결 설정을 만들지 못했어요. 다시 시도해 주세요`
- **AND** when the person starts the setting up again and `hanji-enclave` answers, the keys are made

#### Scenario: The bundle is all that a computer has of hanji

- **WHEN** the bundle is opened on a Mac that has no other file of hanji
- **THEN** the window opens with the configuration that hanji ships in force

#### Scenario: The program that decides without the rest of the bundle

- **WHEN** `hanji-app` runs from a folder that holds no other file of the bundle, and the user has no configuration
- **THEN** the configuration that hanji ships is in force

### Requirement: The bundle gives a reason for each permission

The bundle holds the reason in Korean for each permission that a program in a terminal may ask for: the microphone, the camera, Apple events, contacts, calendars, photos, location, the local network, Bluetooth and speech recognition.

#### Scenario: The reasons are read

- **WHEN** the property list of the bundle is read
- **THEN** it holds a reason in Korean for each of the ten permissions

### Requirement: The app runs on macOS 14 and later

The bundle runs on macOS 14 and later, and needs no tools of a developer.

#### Scenario: The oldest macOS

- **WHEN** the bundle is opened from the Finder on a Mac with macOS 14
- **THEN** the window opens

#### Scenario: A computer without the tools of a developer

- **WHEN** the bundle is opened from the Finder on a Mac without Xcode and without the Command Line Tools
- **THEN** the window opens

### Requirement: A window without a holder says why

How the app finds the holder, or has it started from the bundle, is in the spec `holder`. When this fails, or the bundle lacks `hanji-app`, the window shows the reason in the place of the terminals, each sentence of it on a line of its own, with the button `다시 시도`, which tries again. The app tries once when it starts, then at a press of that button and at no other time. While a try runs, the first one included, the window shows the button, which cannot be pressed. Above it stands the text of the result before that try, or `터미널과 연결하고 있어요` during the first one. A try that fails shows the text of its result.

| Result | Text |
| --- | --- |
| `holder-not-started` | `터미널을 시작하지 못했어요. 다시 시도해 주세요` |
| `holder-switched-off` | `hanji가 꺼져 있어요. 시스템 설정의 로그인 항목에서 hanji를 켜 주세요` |
| `version-not-common` | `앱과 터미널의 버전이 맞지 않아요. hanji를 새 버전으로 설치해 주세요` |
| `too-many-viewers` | `한 번에 16곳에서 볼 수 있어요. 다른 창을 닫고 다시 시도해 주세요` |
| The bundle lacks `hanji-app` or `hanji-holder` | `앱에 필요한 파일이 없어요. hanji를 다시 설치해 주세요` |

#### Scenario: The holder cannot be used

- **WHEN** the app gets `holder-not-started`, `holder-switched-off`, `version-not-common` or `too-many-viewers`
- **THEN** the window shows the text of the table for that result and the button `다시 시도` where the terminals would be, and not in a notice
- **AND** the second sentence of the text stands on the line below the first

#### Scenario: The user tries again

- **WHEN** what the shown text names was put right (the holder can be started again, hanji was switched on in the login items, another viewer left, or the missing program is back in the bundle) and the user presses `다시 시도`
- **THEN** the tabs are shown

#### Scenario: The program of the holder is missing

- **WHEN** no holder runs and the bundle lacks `hanji-holder`
- **THEN** the window shows `앱에 필요한 파일이 없어요. hanji를 다시 설치해 주세요` and the button `다시 시도` where the terminals would be

#### Scenario: The program of the app is missing

- **WHEN** the bundle lacks `hanji-app` and the user opens it
- **THEN** the window shows `앱에 필요한 파일이 없어요. hanji를 다시 설치해 주세요` and the button `다시 시도` where the terminals would be
- **AND** the second sentence of the text stands on the line below the first

#### Scenario: Nothing is tried without a press

- **WHEN** the window shows the text of `holder-switched-off`, and the user switches hanji on in the login items and comes back to the window
- **THEN** the window shows the same text until `다시 시도` is pressed

#### Scenario: A try runs

- **WHEN** the user pressed `다시 시도` and the try has not ended
- **THEN** the button cannot be pressed

#### Scenario: The first try runs

- **WHEN** the app was started, its window is shown, and its first try has not ended
- **THEN** the window shows `터미널과 연결하고 있어요` and the button `다시 시도` where the terminals would be, and the button cannot be pressed

#### Scenario: A try fails with another result

- **WHEN** the window shows the text of `holder-not-started`, the user presses `다시 시도`, and the try ends with `holder-switched-off`
- **THEN** the window shows the text of `holder-switched-off` and the button `다시 시도`

### Requirement: A trouble of the holder is told in a notice

The app tells these results of the holder, which end no program, in a notice. The texts for `not-saved` and `set-aside`, and for a start that failed, are in the spec `tabs`.

| Result | Text |
| --- | --- |
| `input-full` | `프로그램이 입력을 받지 않아서 보내지 못했어요. 잠시 뒤에 다시 시도해 주세요` |
| `not-saved`, `set-aside` | That of the spec `tabs` |
| A handover that the app asked for and after which the old version goes on, whatever the reason other than `busy`, after which the app asks again as the spec `holder` says | `새 버전으로 바꾸지 못했어요. 지금 버전으로 계속 쓸 수 있어요` |

The app drops the input that was refused with `input-full`.

#### Scenario: A program does not read

- **WHEN** the user pastes a text and the holder refuses it with `input-full`
- **THEN** a notice shows the text for `input-full`, and no part of the paste is sent later

#### Scenario: The disk is full

- **WHEN** the holder tells `not-saved` and 30 s later `saved`
- **THEN** the notice for `not-saved` is shown until then and is gone after it

#### Scenario: The saved tabs cannot be read

- **WHEN** the holder tells `set-aside` with the name of a file
- **THEN** a notice shows the text of the spec `tabs` for `set-aside` with that name

#### Scenario: A new version does not take over

- **WHEN** the app was updated and asked for a handover, and it gets a refusal such as `trial-failed`, or is closed with `handed-over` and finds the old version again
- **THEN** the tabs are shown, and a notice shows the text for a handover after which the old version goes on

### Requirement: Nothing is sent after a gap

When the holder refused an input with `input-full`, the app also drops each later input for that terminal while the notice for it is shown, so that no program gets the end of a line without its beginning. Such an input does not make the notice stay longer. What the user gives the terminal after the notice left is sent again, in a message that names the refusals which the app got for that terminal, as the spec `holder` asks, so that the holder refuses what was on its way before the app learnt of the refusal.

#### Scenario: Enter after a refused text

- **WHEN** the holder refuses a pasted text with `input-full`, the program begins to read again, and the user presses Enter 2 s later
- **THEN** the program gets no Enter, and the notice for `input-full` is still shown

#### Scenario: The notice is gone

- **WHEN** the notice for `input-full` left after its 6 s or by a click, and the user types `ls`
- **THEN** the program gets `ls`, and nothing of what was dropped

#### Scenario: Another terminal meanwhile

- **WHEN** the notice for `input-full` is shown for a paste into the agent terminal, and the user types `ls` in the drawer
- **THEN** the shell of the drawer gets `ls`

### Requirement: A refusal that asks nothing of the user is not told

The app shows nothing for `not-running`, with which the holder refuses input to a terminal whose program just ended, and drops that input. It shows nothing for `size-refused` either, since the terminal keeps the size in which it is drawn.

#### Scenario: The user types as the program ends

- **WHEN** the user types `a`, and the holder refuses it with `not-running` because the program just ended
- **THEN** no notice appears, and `a` is not sent later, also when the program is started again

#### Scenario: A terminal cannot take a size

- **WHEN** the window gets wider, and the holder refuses the new size with `size-refused`
- **THEN** no notice appears, and the terminal is drawn in the size that it has

### Requirement: A lost holder is shown

While the window shows the holder of its own computer and the app has no connection to it, the app shows the last rows faint and without a cursor, shows a notice, and tries to attach again at least every 2 s. When a try gives `holder-switched-off`, `version-not-common` or `too-many-viewers`, which no further try changes by itself, the window shows the reason with its button, as a window without a holder does. While the window shows another device, the loss of the holder of its own computer changes nothing in the window, and what is shown when the channel to that device is lost is in the spec `remote`.

#### Scenario: The connection breaks

- **WHEN** the connection to the holder breaks
- **THEN** the shown rows become faint, no cursor is drawn, and a notice says `터미널과 연결이 끊겼어요. 다시 연결하고 있어요`

#### Scenario: The connection comes back

- **WHEN** the connection is lost, and the holder can be reached again
- **THEN** the app tries to attach within 2 s, and once it is attached the present rows are shown and the notice leaves

#### Scenario: A further try cannot help

- **WHEN** the connection is lost, and the next try gives `holder-switched-off`, `version-not-common` or `too-many-viewers`
- **THEN** the window shows the text for that result and the button `다시 시도` in the place of the faint rows, and the notice of the lost connection leaves

#### Scenario: The window shows another device

- **WHEN** the window shows 회사 맥, and the holder of this computer ends
- **THEN** the rows of 회사 맥 are drawn as before, no notice appears, and a typed key reaches the program on 회사 맥

### Requirement: A key without a holder is not kept

A key that is typed while the window shows the holder of its own computer and the app has lost it goes nowhere and is not sent later. The same holds for a paste, a confirmed text and an event of the mouse.

#### Scenario: Keys without a connection

- **WHEN** the user types `rm` and Enter without a connection, and the app attaches again
- **THEN** the program gets none of these keys

#### Scenario: Other input without a connection

- **WHEN** the user pastes a text, confirms `한` and clicks into a terminal whose program asked for the mouse, all without a connection, and the app attaches again
- **THEN** the program gets nothing of them

### Requirement: A handover is no loss

When a new version of the holder takes over, the app attaches again at once, shows no notice, and sends what was typed meanwhile, as the spec `holder` says. Until it is attached, the window shows the last rows and the cursor as they were.

#### Scenario: The user types during a handover

- **WHEN** the user types `한글` while a new version of the holder takes over
- **THEN** the program gets `한글` once, and no notice was shown

#### Scenario: The app connects at once

- **WHEN** the holder closes the connection of the app because a new version takes over
- **THEN** the app connects again without a wait between, and not after the 2 s of a lost holder

#### Scenario: The user looks on during a handover

- **WHEN** a new version of the holder takes over while the user looks at a terminal
- **THEN** each frame until the app is attached again shows the last rows in their colours with the cursor

### Requirement: Closing the window leaves the app running

Closing the window leaves the app running without a window. It asks no question, since the programs go on in the holder.

#### Scenario: The window is closed

- **WHEN** the user closes the window while an agent works, and then clicks the app in the Dock
- **THEN** no question was asked, and the window opens again with the same tabs
- **AND** the process of the app and that of the agent are the ones from before, and the agent worked on meanwhile

### Requirement: Quitting ends the app without a question

Quitting ends the app. It asks no question, since the programs go on in the holder.

#### Scenario: The app is quit

- **WHEN** the user presses Command-Q while an agent works
- **THEN** the app ends without a question, and the agent works on

### Requirement: One app runs at a time

A user has one running app. Starting it again brings its window to the front, and the argument `--default-configuration` of that start takes effect in the running app.

#### Scenario: A second start

- **WHEN** the app runs and is opened again from the Finder
- **THEN** no second process stays, and the window of the first one is active

#### Scenario: A second start with the default configuration

- **WHEN** the app runs with a configuration of the user, and `hanji --default-configuration` is started
- **THEN** no second process stays, the default configuration is in force in the first one, and the item `기본 설정 사용` has a check mark

### Requirement: The menu holds what the app does itself

The menu of the app consists of the menus `hanji`, `탭`, `편집`, `보기` and `윈도우`. `탭` holds commands of the configuration, as its own requirement says. The others hold an item for quitting, opening the settings, opening the file of the configuration, asking an agent for the settings, copying, pasting, finding, each change of the size of the text, minimising the window and closing it. The items of the settings are in `hanji`: `설정…`, `설정 파일 열기` and `Claude에게 설정 맡기기`. The item for finding is `찾기` in `편집`. The item `명령 찾기` in `보기` runs the command `open-command-palette` of the configuration in force and shows the key that `key-of` of the spec `lisp` gives for it. The items for the size of the text are in `보기` too: `글자 크게`, `글자 작게` and `글자 크기 되돌리기`, which gives the text the described size. The keys are `cmd+,` for the settings, `cmd+f` for finding, and `cmd+=`, `cmd+-` and `cmd+0` for the size, unless the configuration binds them. While the settings are open or the first start stands, an item that sends something to a terminal or reads from one, such as `붙여넣기` and `복사`, does nothing. Over open settings `찾기` is the exception: it closes the settings and opens the find bar over the terminal that had the keyboard before them, and without such a terminal the settings stay and nothing opens.

#### Scenario: The items are read

- **WHEN** the user opens the menus of the app
- **THEN** the menus are `hanji`, `탭`, `편집`, `보기` and `윈도우`, and they hold an item for quitting, copying, pasting, making the text larger, making it smaller, giving it the described size, minimising the window and closing it

#### Scenario: The items for the settings and for finding

- **WHEN** the configuration binds neither `cmd+,` nor `cmd+f`, and the user opens the menus `hanji` and `편집`
- **THEN** the first holds `설정…` with Command-comma, and `설정 파일 열기` and `Claude에게 설정 맡기기` without a key, and the second `찾기` with Command-F

#### Scenario: The item for finding a command

- **WHEN** the user opens `보기` without a configuration, in another case with one that binds `cmd+k` to `open-command-palette` after the default key, and in both chooses `명령 찾기`, and in a third with one that defines `open-command-palette` anew with a function that opens a tab
- **THEN** the item shows Command-Shift-P in the first case and Command-K in the second, and the command palette opens, and in the third case a tab is opened

#### Scenario: The items for the size of the text

- **WHEN** the configuration binds none of `cmd+=`, `cmd+-` and `cmd+0`, the description gives 14 points, and the user opens `보기`
- **THEN** it holds `글자 크게` with Command-=, `글자 작게` with Command-- and `글자 크기 되돌리기` with Command-0
- **AND** choosing `글자 크게` twice, `글자 작게` once and `글자 크기 되돌리기` once gives the text 15, 16, 15 and 14 points

#### Scenario: The configuration binds the keys of the items

- **WHEN** the configuration binds `cmd+,`, `cmd+f`, `cmd+=`, `cmd+-` and `cmd+0` to commands of its own, and the user opens the menus and then presses each of the five
- **THEN** `설정…`, `찾기` and the three items for the size of the text show no key, and each press runs the command of the configuration and no item

#### Scenario: Copying and pasting while the settings are open

- **GIVEN** a terminal with a selection, over which the settings were opened, and a clipboard that holds `ls`
- **WHEN** the user presses `cmd+c` and `cmd+v`, and then chooses `복사` and `붙여넣기` in the menu
- **THEN** the clipboard still holds `ls`, no program gets a byte, and the settings stay open

#### Scenario: Finding while the settings are open

- **GIVEN** open settings beside a tab whose open drawer had the keyboard before them
- **WHEN** the user chooses `찾기`, or presses `cmd+f`
- **THEN** the settings are closed, and the find bar is open over the drawer

#### Scenario: Finding while the settings are open without a tab

- **GIVEN** open settings in a window without a tab
- **WHEN** the user chooses `찾기`, or presses `cmd+f`
- **THEN** the settings stay open, and no find bar opens

#### Scenario: Copying, pasting and finding under the first start

- **GIVEN** a holder with one tab, a window that shows the first start, and a clipboard that holds `ls`
- **WHEN** the user presses `cmd+v`, `cmd+c` and `cmd+f`, chooses the three items in the menu, and then presses Return
- **THEN** no program gets a byte, the clipboard still holds `ls`, no find bar opens, and Return does what `시작` does

### Requirement: A menu item names the key that runs it

An item of the menu shows a key only when that key does what the item does. A key that the configuration binds runs a command and no item, so no item of `hanji`, `편집`, `보기` and `윈도우` shows it, whatever the command does. An item of `탭` shows the key that the configuration binds to its command, given without a value. Of several such keys it shows the first one that a menu can write, and looks for it in the `init.scm` of the person, then in the file of lines, then in the default configuration. A menu can write a letter, a digit, a sign and the space bar, with the keys that are held. It cannot write another key, such as F5 or the up arrow, nor on Windows a key that has no keys there, such as `cmd+opt+n`. An item without a key that a menu can write shows none.

#### Scenario: The key runs the item

- **WHEN** the configuration does not bind Command-C
- **THEN** the item `복사` shows Command-C

#### Scenario: The configuration takes a key

- **WHEN** the configuration binds Command-C to an action of its own
- **THEN** the item `복사` shows no key, and a click on it still copies

#### Scenario: The configuration binds another key to copying

- **WHEN** the configuration binds Command-Shift-C to a command that copies, and does not bind Command-C
- **THEN** the item `복사` shows Command-C alone

#### Scenario: The person binds another key to a command for tabs

- **WHEN** the `init.scm` of the person binds Command-N to `new-tab`, and the default configuration binds Command-T to it
- **THEN** the item `새 탭` shows Command-N

#### Scenario: Several keys of one command

- **WHEN** the `init.scm` of the person binds Command-I and then Command-E to `new-tab`, and the file of lines binds Command-N to it
- **THEN** the item `새 탭` shows Command-I, and without that `init.scm` it shows Command-N

#### Scenario: The key of an item for tabs is pressed

- **WHEN** the item `새 탭` shows Command-T, and the user presses it
- **THEN** one tab opens

#### Scenario: The configuration takes keys of each menu

- **WHEN** the configuration binds `cmd+,`, `cmd+=` and `cmd+m` to commands of its own
- **THEN** `설정…`, `글자 크게` and `윈도우 최소화` show no key

#### Scenario: The key of a command for tabs is taken

- **WHEN** the `init.scm` of the person binds Command-T to `select-tab-at` with the value 1, and Command-E to `close-tab` with the value 3
- **THEN** the item `새 탭` shows no key and still opens a tab, and the item `닫기` shows Command-W

#### Scenario: The keys that a menu can write

- **WHEN** the `init.scm` of the person binds `cmd+9`, and in other cases `ctrl+space` or `cmd+;`, to `new-tab`
- **THEN** the item `새 탭` shows that key

#### Scenario: A key that a menu cannot write

- **WHEN** the `init.scm` of the person binds F5, and in another case `cmd+up`, to `select-tab-after`
- **THEN** the item `다음 탭` shows Command-Shift-], and F5 shows the tab after
- **AND** when the `init.scm` also takes Command-Shift-] away, the item shows no key

#### Scenario: A key without keys on Windows

- **WHEN** hanji runs on Windows, and the `init.scm` of the person binds `cmd+opt+n` or `cmd+ctrl+n` to `new-tab`
- **THEN** the item `새 탭` shows `Ctrl+Shift+T`

### Requirement: A menu item puts the default configuration in force

The menu of the app holds the item `기본 설정 사용`, whatever the configuration in force is. It has a check mark while the app was told to use the default configuration. Choosing it puts the default configuration in force, and choosing it with its check mark puts that of the user in force again, as the spec `lisp` says.

#### Scenario: The item is chosen

- **WHEN** a configuration of the user is in force, and the user chooses `기본 설정 사용`
- **THEN** the default configuration is in force, and the item has a check mark

#### Scenario: The item is chosen again

- **WHEN** the item has its check mark, and the user chooses it
- **THEN** the configuration of the user is in force, and the item has no check mark

#### Scenario: The app was started with the default configuration

- **WHEN** the app was started with `--default-configuration`
- **THEN** the item has a check mark

### Requirement: A menu item opens the list of computers

The menu of the app holds an item that opens the list of computers, whichever holder the window shows and also while it shows none. The item has no key. Its text and what the list holds are in the spec `remote`.

#### Scenario: The window shows another device

- **WHEN** the window shows 회사 맥, and the user chooses the item
- **THEN** the list is open, and the window still shows 회사 맥

#### Scenario: The window shows its own computer

- **WHEN** the window shows the holder of its own computer, and the user opens the menu and chooses the item
- **THEN** the item shows no key, the list is open, and the window still shows the same tabs

#### Scenario: The window shows no holder

- **WHEN** the window shows why it has no holder, and the user chooses the item
- **THEN** the list is open

### Requirement: A new build leaves the running app whole

Putting a new build in place of an installed one changes no file that the running programs use. The new build is used from the next start.

#### Scenario: An update while the app runs

- **WHEN** a new build is installed while the app and the holder run
- **THEN** both go on, and the next start of the app is the new build

#### Scenario: The running app reads a file of its build after an update

- **WHEN** a new build with another default configuration is installed while the app runs, and the user then chooses `기본 설정 사용`
- **THEN** the default configuration of the build that runs is in force

### Requirement: Permissions outlive a build

The five programs of the bundle are signed with a certificate of our own, which no authority issued, so that macOS does not ask again for a permission that the user gave. The certificate is the same for each build on one computer. The releases have one of their own, which is the same for each release. So a person who built hanji on their Mac and moves to a release is asked for each permission once more, and after that not again from release to release.

#### Scenario: The signatures of two builds

- **WHEN** the signatures of the five programs are read in two builds of one computer
- **THEN** the ten name the same certificate, whose issuer is its subject

#### Scenario: The second build

- **WHEN** the user allowed access to the Documents folder and to the microphone with one build, and the next build is installed and started
- **THEN** macOS asks for neither again

#### Scenario: The signatures of two releases

- **WHEN** the signatures of the five programs are read in the packages of two releases
- **THEN** the ten name the same certificate, whose issuer is its subject

#### Scenario: From a build of the person to the releases

- **GIVEN** a Mac on which the user allowed access to the Documents folder and to the microphone with a build that they made there
- **WHEN** the package of a release is installed and hanji uses both, and the package of the next release is installed and hanji uses both again
- **THEN** macOS asks for each of the two once after the first package, and for neither after the second

### Requirement: A secondary click runs the command that a node has for it

A press of the right button, or of the left button with Control held, over a node with a command for a secondary click runs that command at the press. Where such nodes lie inside each other, the command of the innermost one under the pointer runs, and no other. VoiceOver runs it when it is asked for the menu of the node. The node keeps its place and its colour. Over a terminal such a press belongs to the terminal, as the requirements `A program that asks for the mouse gets it` and `The right button over a terminal opens a menu for its text` and those on the selection say.

#### Scenario: The two ways of a secondary click

- **WHEN** the user presses the right button over a row that has such a command, and then the left button with Control held
- **THEN** the command runs at each press, before the button is released, and the command for a click does not run

#### Scenario: A node without such a command

- **WHEN** the user presses the right button over the button `새 탭`
- **THEN** nothing happens

#### Scenario: A node inside a node

- **WHEN** a row with such a command holds a text without one, and the user presses the right button over the text
- **THEN** the command of the row runs

#### Scenario: A node inside a node, each with such a command

- **WHEN** a row with such a command holds a text with another one, and the user presses the right button over the text
- **THEN** the command of the text runs, and that of the row does not

#### Scenario: VoiceOver

- **WHEN** the user asks VoiceOver for the menu of a row that has such a command
- **THEN** the command runs as after a secondary click

#### Scenario: The look of the node

- **WHEN** the user makes a secondary click on a row that is not shown, and the pointer stays over it
- **THEN** the row has the background of a row under the pointer before, during and after the press, and the rectangles of all rows stay the same

#### Scenario: A press over a terminal

- **WHEN** modes 1000 and 1006 are set, and the user presses and releases the right button in column 2 of row 5, and then the left button with Control held
- **THEN** the program gets `CSI < 2;2;5 M` and `CSI < 2;2;5 m`, and then `CSI < 16;2;5 M` and `CSI < 16;2;5 m`, and no command for a secondary click runs

#### Scenario: A press over a terminal whose program did not ask for the mouse

- **GIVEN** a terminal in a node with a command for a secondary click, whose program did not ask for the mouse
- **WHEN** the user presses and releases the right button over a word of the terminal, and then drags over that word with the left button and Control held
- **THEN** the first selects nothing and opens the menu for the text, the second selects the word, the program gets no byte, and the command does not run

### Requirement: The right button over a terminal opens a menu for its text

A press of the right button over a terminal opens a menu at the pointer when the program of that terminal did not ask for the mouse, when the view of the terminal is in the history, or when Shift is held. No other button opens it, also not the left one with Control held. The menu holds `붙여넣기` and `찾기`, and `복사` before them while text of that terminal is selected. The press gives that terminal the keyboard and changes no selection. A chosen item does what the item of the same name in the menu `편집` does, and nothing when that terminal lost the keyboard while the menu was open. The menu takes the keys, holds up nothing else and gives way, as a menu of a command does.

#### Scenario: Nothing is selected

- **GIVEN** a tab with an open drawer, whose agent has the keyboard, and no selected text
- **WHEN** the user presses the right button over the drawer
- **THEN** a menu with `붙여넣기` and `찾기` stands at the pointer before the button is released, and the drawer has the keyboard

#### Scenario: A word is selected

- **WHEN** a word of the terminal is selected, the clipboard holds another text, and the user presses the right button beside the word and chooses `복사`
- **THEN** the menu holds `복사`, `붙여넣기` and `찾기` in this order, the clipboard holds the word, and the word is still selected

#### Scenario: Text of the other terminal is selected

- **WHEN** a word of the agent terminal is selected, and the user presses the right button over the drawer
- **THEN** the menu holds `붙여넣기` and `찾기`, and the word is still selected

#### Scenario: A paste and a search from the menu

- **GIVEN** a tab with an open drawer, whose agent has the keyboard
- **WHEN** the user presses the right button over the drawer and chooses `붙여넣기` while the clipboard holds `ls`, and then does the same with `찾기`
- **THEN** the program of the drawer gets `ls` and the agent gets nothing, and then the find bar stands over the drawer

#### Scenario: The program asked for the mouse

- **WHEN** the program asked for the mouse, and the user presses and releases the right button over it, and then does the same with Shift held
- **THEN** the program gets the first press and its release, and no menu opens for it
- **AND** the menu opens at the second press, of which the program gets nothing

#### Scenario: The program asked for the mouse, and another terminal has the keyboard

- **WHEN** the program of the drawer asked for the mouse, the agent has the keyboard, and the user presses and releases the right button over the drawer
- **THEN** the drawer has the keyboard, no menu opens, and its program gets nothing

#### Scenario: The view is in the history

- **WHEN** the program asked for the mouse, the user scrolled into the history, and presses the right button over the terminal
- **THEN** the menu opens, and the program gets nothing

#### Scenario: The left button with Control held

- **WHEN** the program did not ask for the mouse, and the user presses and releases the left button with Control held over the terminal
- **THEN** no menu opens

#### Scenario: Keys under the menu

- **WHEN** the menu is open, and the user presses `a`, the down arrow and Return
- **THEN** the arrow and Return choose an item of the menu, and no program gets a byte

#### Scenario: The agent prints under the menu

- **WHEN** the agent prints a line while the menu is open
- **THEN** the line is drawn, and the menu is still open

#### Scenario: The menu is left

- **WHEN** the user leaves the menu with Escape, and then holds Command with the pointer over a link of the terminal
- **THEN** no item ran, the program got no byte, and the address of the link is shown

#### Scenario: The drawer closes under the menu

- **WHEN** the menu of the drawer is open, the drawer is closed from another window, and the user chooses `붙여넣기`
- **THEN** no program gets the text of the clipboard

#### Scenario: A question comes

- **WHEN** the menu is open, and the app asks a question
- **THEN** the menu is closed, no item of it ran, and the question is shown

#### Scenario: Another holder and a saved configuration

- **WHEN** the menu is open, and the window changes to another holder, in another case a saved configuration comes into force
- **THEN** each time the menu is closed, and no item of it ran

#### Scenario: A question is open

- **WHEN** the app asks a question, and the user presses the right button over the terminal
- **THEN** no menu opens, and the question stays

### Requirement: A menu of a command is a menu of macOS

A menu that a command opens is one of macOS. It opens at the pointer when the command came from a click. Else it opens with its upper left corner at the lower left one of the place that the keys of the spec `moving-by-keys` reached, and at the upper left corner of the terminals when they reached none.

#### Scenario: A menu that does not fit into the window

- **WHEN** a command opens a menu with more items than fit between the pointer and the lower edge of the window
- **THEN** macOS draws the menu past the edge of the window, VoiceOver reads its items as those of a menu, and the window draws no node for it

#### Scenario: A menu of a click

- **WHEN** a secondary click on a row, or a click on the button `▾`, runs a command that opens a menu
- **THEN** the menu stands at the pointer

#### Scenario: A menu of a key or of VoiceOver

- **WHEN** a key, or VoiceOver on a row that is not under the pointer, runs a command that opens a menu, and the keys of the spec `moving-by-keys` reached no place
- **THEN** the menu stands at the upper left corner of the terminals

#### Scenario: A menu while the keys are at a place

- **WHEN** the row `글꼴` of the open settings is reached, and Return on it, or in another case a bound key, runs a command that opens a menu
- **THEN** the upper left corner of the menu stands at the lower left one of that row

### Requirement: An open menu takes the keys and holds up nothing else

While a menu of a command is open it takes the keys, and the programs, the list, the terminals and the calls of the spec `attention` go on.

#### Scenario: Keys under an open menu

- **WHEN** a menu is open, and the user presses `a`, the down arrow and Return
- **THEN** the arrow and Return choose an item of the menu, and no program gets a byte

#### Scenario: An agent prints under an open menu

- **WHEN** a menu is open for 10 s while the shown agent prints a line each second, and the agent of another tab begins to wait
- **THEN** each line is drawn, and the row of the other tab gets its mark, while the menu is open

#### Scenario: A tab begins to call under an open menu

- **GIVEN** a person who allows the notifications and the marks, and no tab that calls
- **WHEN** a menu is open for 10 s, and a tab that nobody looks at begins to call in that time
- **THEN** its notification is given and the mark in the Dock shows `1` while the menu is open

### Requirement: An open menu gives way to another holder and to a question

A menu of a command closes without a choice when the window changes to another holder, when an open question comes, and when a saved configuration comes into force. The folder panel that a command opened does the same.

#### Scenario: The window changes to another holder

- **WHEN** a menu is open, and the window changes to the holder of 회사 맥
- **THEN** the menu is closed, and no command of it runs

#### Scenario: A question comes

- **WHEN** a menu is open, and the app asks a question
- **THEN** the menu is closed, no command of it runs, and the question is shown

#### Scenario: A configuration comes into force

- **WHEN** a menu is open, and the user saves a file of the configuration that loads
- **THEN** the menu is closed, and no command of it runs

#### Scenario: The folder panel is open

- **WHEN** the folder panel is open with a folder selected in it, and the window changes to the holder of 회사 맥, the app asks a question, or a saved configuration comes into force
- **THEN** the panel is closed, and the command that it was opened for does not run

### Requirement: A drag of a node that names a tab moves the tab

A drag begins when the pointer leaves a node that names a tab while the left button, pressed over it without Control, is held. The nodes in the same `scroll`, `column` or `row` that name a tab are the places. When the button is released over the node around them, the app moves the tab to the place that is marked, as the command for moving a tab does. A release elsewhere, one at the place where the tab is, and one after the tab was closed, moves nothing and shows no notice. Escape ends the drag, and so do a change of the window to another holder and a question that the app opens: the line goes away, and the release does nothing more. After a drag began, no command for a click runs at the release.

#### Scenario: A row is dragged to another place

- **GIVEN** the rows A, B, C and D
- **WHEN** the user presses on D, moves the pointer over the upper half of B and releases
- **THEN** the order is A, D, B, C, and no tab is switched

#### Scenario: Nodes in two columns, and a node that names no tab

- **GIVEN** the tabs A, B, C and D, and a configuration whose part draws A and B in one `column`, and in another one a text that names no tab and under it C and D
- **WHEN** the user drags D over the upper half of A and releases, and then drags D over the upper half of C and releases
- **THEN** the first drag shows no line and moves no tab, and after the second the order is A, B, D, C

#### Scenario: The pointer stays in the row

- **WHEN** the user presses on a row, moves the pointer inside it and releases
- **THEN** the tab of the row is shown, and no tab is moved

#### Scenario: The left button with Control is held

- **WHEN** the user presses the left button with Control held on the row D, moves the pointer over the upper half of B and releases
- **THEN** no tab is moved, and no line is shown

#### Scenario: The release is outside the list

- **WHEN** the user drags the row D over the agent terminal and releases
- **THEN** the order stays, no tab is switched, no notice is shown, and the program of the terminal gets no press and no release

#### Scenario: The row comes back to its place

- **WHEN** the user drags the row B over C and back over the upper half of B, and releases
- **THEN** the order stays, no tab is switched, and no notice is shown

#### Scenario: A question opens during the drag

- **WHEN** the user drags the row D over the upper half of B, the app asks a question, and the user presses Escape and releases
- **THEN** the line went away when the question came, Escape answers the question as the question says, and no tab is moved

#### Scenario: Escape is pressed during the drag

- **WHEN** the user drags the row D over the upper half of B, presses Escape and releases there
- **THEN** the line goes away at the key, the order stays, no tab is switched, and no notice is shown

#### Scenario: The window changes to another holder during the drag

- **WHEN** the user drags the row D over the upper half of B, the window changes to the holder of 회사 맥, and the user releases over a row of its list
- **THEN** the line goes away at the change, no tab is moved on either computer, no tab is switched, and no notice is shown

#### Scenario: Another viewer changes the list during the drag

- **GIVEN** the rows A, B, C and D, and a drag of D that marks the place before B
- **WHEN** another viewer closes A, and the user releases over the upper half of B
- **THEN** the order is D, B, C

#### Scenario: The dragged tab is closed during the drag

- **WHEN** another viewer closes the tab of the dragged row, and the user releases over another row
- **THEN** no tab is moved, and no notice is shown

### Requirement: A drag shows where the tab will stand

During a drag the dragged node has its colour for the pointer, and a line of the colour of the text stands between the two places where the tab would come, before the first or after the last one at an end. Where the nodes stand one under the other, the pointer marks the place before a node over the upper half of that node, the place after it over the lower half, the place between two nodes in the gap between them, the first place in the padding above the first node, and the last place below the last node. Where they stand side by side, the left half, the right half, the padding at the left of the first node and the room at the right of the last node take the place of these, and the line stands upright. The other nodes keep their places until the tab was moved. No line stands where a release moves nothing.

#### Scenario: The line between two rows

- **WHEN** the user drags the row D over the upper half of B
- **THEN** a line stands between A and B, D has the background of a row under the pointer, and the rectangles of all rows are as before

#### Scenario: The line at an end

- **WHEN** the user drags the first row over the lower half of the last row, or below it inside the list, and in another drag the last row over the upper half of the first
- **THEN** the line stands under the last row in the first drag, and above the first row in the second

#### Scenario: The pointer is between two rows or above the first

- **GIVEN** the rows A, B, C and D
- **WHEN** the user drags D into the gap between A and B and releases, and in another drag from the same order into the padding above A and releases
- **THEN** the line stands between A and B in the first drag, after which the order is A, D, B, C, and above A in the second, after which it is D, A, B, C

#### Scenario: The colour of the line

- **GIVEN** a description that gives the default text `#1f2328` in the light appearance and `#e6e6e6` in the dark one
- **WHEN** the user drags a row to another place in each appearance
- **THEN** the line is `#1f2328` in the light and `#e6e6e6` in the dark one

#### Scenario: A place that changes nothing

- **WHEN** the user drags the row B over the lower half of A, over the upper half of C, back over B itself, into the gap above or under B, or over the agent terminal
- **THEN** no line is shown

#### Scenario: The tab of the drag is closed under the line

- **WHEN** a drag of the row D shows a line between A and B, and another viewer closes D
- **THEN** the line goes away, and none is shown until the release

#### Scenario: The nodes stand side by side

- **GIVEN** a configuration whose part draws the tabs A, B, C and D as nodes in a `row`, each of which moves its tab
- **WHEN** the user drags the node D over the left half of B, then the node A over the right half of C, then D into the padding at the left of A, and then A into the room at the right of D, each in a drag of its own that ends with Escape
- **THEN** an upright line stands between A and B in the first drag, between C and D in the second, at the left of A in the third and at the right of D in the fourth

### Requirement: A list scrolls while a tab is dragged to its edge

While a drag is over the first or the last shown row of a `scroll` that has more nodes on that side, the list moves by one row four times a second.

#### Scenario: A tab is dragged to a place out of view

- **GIVEN** 40 tabs of which the rows 1 to 20 are in view
- **WHEN** the user drags the row 1 to the row at the lower edge and holds it there for 2 s
- **THEN** the list has moved down by 8 rows, and the line stands at the pointer
- **AND** when the user then holds the row 1 over the row at the upper edge for 1 s, the list moves up by 4 rows

#### Scenario: The end of the list

- **WHEN** the last row is in view and the user holds a dragged row over it, or the first row is in view and the user holds a dragged row over that one
- **THEN** the list does not move

### Requirement: Hanji.app has an icon

The bundle holds an icon, which its property list names, with a picture for each of the sizes 16, 32, 128, 256 and 512 points at scale 1 and 2. The icon shows a sheet of light paper with a dark prompt sign on it.

#### Scenario: The icon of a build

- **WHEN** the bundle is built
- **THEN** its property list names a file of its folder for resources, which holds the ten pictures

#### Scenario: The icon is seen

- **WHEN** a person looks at the app in the Dock, in the Finder and in a notification
- **THEN** each shows the sheet with the prompt sign, and not the general icon of an app

### Requirement: The build makes the icon from a picture in the repository

The build of the bundle makes the icon from one picture in the repository, with the tools of macOS alone. Without that picture the build ends with an error that names the file, and leaves the bundle from before in place.

#### Scenario: The computer has no Xcode

- **WHEN** the bundle is built on a Mac on which neither Xcode nor a program for pictures beside those of macOS is installed
- **THEN** the build ends without an error, and the icon holds the ten pictures

#### Scenario: The picture is another one

- **WHEN** the bundle was built, the picture of the repository is replaced by another one, and the bundle is built again
- **THEN** each of the ten pictures of the icon shows the new one

#### Scenario: The picture is missing

- **WHEN** the bundle is built without the picture of the repository
- **THEN** the build ends with an error that names the file, and leaves the bundle from before in place

### Requirement: The two programs without a window take less memory than herdr

In the state that the memory of the app is measured in, the footprints of `hanji-app` and of `hanji-holder` add up to less than those of the processes of herdr that hold the same 11 recordings. These two programs do the work of herdr, and `hanji` that of the terminal around it.

#### Scenario: Beside herdr alone

- **WHEN** herdr holds the same 11 recordings in a window of the same size
- **THEN** the sum of `hanji-app` and `hanji-holder` is smaller than the sum of the processes of herdr

### Requirement: A command of the repository compares the memory

A command of the repository reads the footprints of the running programs of hanji, of Ghostty and of herdr, finds them by their names, and prints each with the sum of each side of the two comparisons of this spec. It reads each program three times, 10 s apart, and takes the largest value. It ends with 0 when both comparisons hold and with 1 when one does not. It ends with 2, names the program and prints no comparison when a program is missing, when more processes of a program run than the state of the comparison has, or when a value cannot be read.

#### Scenario: Both comparisons hold

- **GIVEN** the footprints of 60, 9 and 6 MB for `hanji`, `hanji-app` and `hanji-holder`, of 120 MB for Ghostty, and of 50 and 25 MB for herdr
- **WHEN** the command runs
- **THEN** it prints each value, 75 MB beside 195 MB and 15 MB beside 75 MB, and ends with 0

#### Scenario: One comparison does not hold

- **GIVEN** the same footprints, but 80 MB for `hanji-holder`, or 200 MB for `hanji`
- **WHEN** the command runs
- **THEN** it says for the first that hanji without its window takes more than herdr, and for the second that hanji takes more than Ghostty and herdr together, and ends with 1 each time

#### Scenario: The three readings differ

- **WHEN** a program has a footprint of 50 MB when the command starts, of 58 MB 10 s later and of 52 MB 20 s later
- **THEN** the command counts 58 MB for it, and has read it at these three times and at no other

#### Scenario: A program is missing, runs twice or cannot be read

- **WHEN** no Ghostty runs, two programs with the name `hanji-holder` run, or the footprint of `hanji-app` cannot be read
- **THEN** the command names the program, prints no comparison and ends with 2

#### Scenario: Another Ghostty or another session of herdr runs

- **WHEN** the state of the comparison is reached, and a second Ghostty, or a second session of herdr, runs beside it
- **THEN** the command names Ghostty, or herdr, prints no comparison and ends with 2

### Requirement: The command that compares the memory leaves the programs alone

The command that compares the memory starts and stops no program, and sends none a request.

#### Scenario: The programs after the command

- **GIVEN** running programs of hanji, of Ghostty and of herdr
- **WHEN** the command ran to its end
- **THEN** the same processes of the three run, no other one of them was started, and none of them got a request from the command

### Requirement: The guide says how the state of the comparison is reached

The guide of the repository says how the state in which the memory is compared is reached, and how many processes of each program that state has.

#### Scenario: A person follows the guide

- **WHEN** a person follows the steps of `README.md` with hanji, Ghostty and herdr
- **THEN** each side holds the same 11 recordings in a window of the same size, with one tab shown and 60 s without a change, and the command prints both comparisons

#### Scenario: The processes of the state are counted

- **WHEN** a person has reached the state by the guide, and counts the running processes of `hanji`, `hanji-app`, `hanji-holder`, Ghostty and herdr
- **THEN** the guide gives for each of the five the number that they counted

### Requirement: The product does not name herdr

No program of the bundle holds the name of herdr. The names of its processes stand in the command that compares the memory alone.

#### Scenario: The product does not know herdr

- **WHEN** the files of the five programs of hanji are searched for the name `herdr`
- **THEN** none of them holds it

#### Scenario: The code of the repository is searched

- **WHEN** the files of code of the repository, apart from the tests, are searched for the names of the processes of herdr
- **THEN** the files of the command that compares the memory hold them, and no other file does

### Requirement: One bundle runs on a Mac of either processor

Each of the five programs of the bundle holds the code for a Mac with an Apple processor, `arm64`, and the code for a Mac with an Intel processor, `x86_64`. On a Mac of either processor the bundle opens its window, starts its holder and runs the program of a tab.

#### Scenario: The programs of a build

- **WHEN** the processors that each of the five programs of a build is made for are read
- **THEN** each program names `arm64` and `x86_64`, and no other processor

#### Scenario: A Mac with an Intel processor

- **WHEN** the bundle is opened from the Finder on a Mac with an Intel processor, and a tab is opened whose command is a shell
- **THEN** the window opens, the holder runs, and the tab shows the prompt of the shell

### Requirement: The build takes its Rust tools from rustup

The build of the bundle asks rustup, in the folder `bundle/`, for its `cargo`, and compiles the Rust programs with that `cargo` and with the compiler that stands beside it, once for the target `aarch64-apple-darwin` and once for the target `x86_64-apple-darwin`. It starts no other `cargo`, also for what it reads of the workspace. Libraries of a target that rustup lacked before it was asked do not end the build. When no rustup is found, or rustup ends with an error, the build ends with an error that names rustup, and leaves the bundle from before in place.

#### Scenario: The tools of a build

- **WHEN** the bundle is built on a Mac whose first `cargo` on the path is not that of rustup
- **THEN** the build asks rustup for its `cargo` in the folder `bundle/`, and starts that `cargo` for `hanji-app` and for `hanji-holder`, each for each of the two targets, with the compiler of the same folder named in `RUSTC`

#### Scenario: A path without `cargo`

- **WHEN** the bundle is built on a Mac that has rustup and no `cargo` on the path
- **THEN** the build ends without an error

#### Scenario: A library is missing

- **WHEN** the bundle is built on a Mac whose rustup has the version of Rust that the file names, without the libraries of `x86_64-apple-darwin`
- **THEN** the build ends without an error, and each of the five programs names `arm64` and `x86_64`

#### Scenario: rustup gives no `cargo`

- **WHEN** the bundle is built into a folder that holds a bundle, once where no rustup is found and once where rustup ends with an error when it is asked for its `cargo`
- **THEN** each build ends with an error that names rustup, and the bundle from before is in place

### Requirement: The file of the Rust tools of the bundle names both targets

`bundle/rust-toolchain.toml` names the targets `aarch64-apple-darwin` and `x86_64-apple-darwin`, and the version of Rust that `web/rust-toolchain.toml` names.

#### Scenario: The file of the tools

- **WHEN** `bundle/rust-toolchain.toml` and `web/rust-toolchain.toml` are read
- **THEN** both name the same version of Rust, and `bundle/rust-toolchain.toml` names the targets `aarch64-apple-darwin` and `x86_64-apple-darwin`

### Requirement: A bundle that lacks a processor is not put in place

Before the build puts the finished bundle in place, it reads the processors of each of the five programs. When a program does not name exactly `arm64` and `x86_64`, because it lacks one of them or names another one, the build ends with an error that names the program and the processors that it found, and leaves the bundle from before in place.

#### Scenario: A program with other processors

- **WHEN** one of the five programs of the finished bundle, each of the five in turn, names `arm64` alone, `x86_64` alone, or `arm64`, `x86_64` and `arm64e`, in a build into a folder that holds a bundle
- **THEN** each such build ends with an error that names that program and the processors that it found, and the bundle from before is in place

### Requirement: `hanji-app` gets the words that `hanji` was given

When `hanji` starts `hanji-app`, for a command or for the window, it gives it every word of UTF-8 that it was given itself, each as one word, in their order and with the same code points. So a letter that was given composed arrives composed, one that was given taken apart arrives taken apart, and no sign in a word has a meaning on the way. A start that finds a hanji that runs starts no `hanji-app`, and hands no word on. Words that take more room together than a start can carry are not handed on in part: `hanji-app` is not started, and `hanji` ends as it does without a `hanji-app`.

#### Scenario: A command with a Korean name

- **WHEN** a person runs `hanji draw '창/탭 여럿'`, with the name in its six composed code points
- **THEN** `hanji-app` gets the words `draw` and `창/탭 여럿`, the name with the same six code points

#### Scenario: A word whose letters were given taken apart

- **WHEN** `hanji` is given the words `draw` and `한`, the second as the three code points U+1112, U+1161 and U+11AB
- **THEN** `hanji-app` gets the second word as the same three code points

#### Scenario: Words with signs that a shell reads

- **WHEN** `hanji` is given `check`, a word with a space, an empty word, `$(id)`, `'"`, `%s\101`, `*` and a word that ends with a line end
- **THEN** `hanji-app` gets these eight words, each with the same code points

#### Scenario: The window is opened with a Korean folder

- **WHEN** no hanji runs, and `hanji` is started with `--default-configuration`, `--folder` and `/Users/person/작업 $(id)`, the last with its two syllables composed, and then with them taken apart
- **THEN** the `hanji-app` of the window gets these three words each time, the last as one word with the same code points

#### Scenario: Words that a start cannot carry

- **WHEN** `hanji` is given `check` and a word of 300,000 letters
- **THEN** no `hanji-app` is started, and `hanji` writes one line to its standard error output and ends with 1

### Requirement: `hanji` passes a command on to `hanji-app`

A start of `hanji` whose first word is none of `--version`, `--draw` and `--default-configuration` is a command for `hanji-app` and opens no window. `hanji-app` reads the standard input of that command and writes to its outputs, and `hanji` ends with the status of `hanji-app`, or with 128 and the number of the signal when a signal ended `hanji-app`. When there is no `hanji-app` beside `hanji` that can be run, such a command writes one line to its standard error output and ends with 1. A `hanji` that is ended from outside during a command does not end `hanji-app`.

#### Scenario: A command is answered

- **WHEN** `hanji` runs with the word `format` and an input, and `hanji-app` writes that input to its output, a line to its error output, and ends with 3
- **THEN** the output of `hanji` is the input, its error output is that line, and it ends with 3 as soon as `hanji-app` has ended, which a program with a window does not

#### Scenario: hanji-app is ended by a signal

- **WHEN** `hanji` runs with the word `format`, and `hanji-app` ends itself with the signal 9
- **THEN** `hanji` ends with 137

#### Scenario: A hanji-app that cannot be run

- **WHEN** `hanji draw --list` runs, and the `hanji-app` beside `hanji` is a file that may not be run
- **THEN** `hanji` writes nothing to its output and one line to its error output that names `hanji-app`, and ends with 1

#### Scenario: A command without hanji-app

- **WHEN** `hanji draw --list` runs, and the folder of `hanji` holds no `hanji-app`
- **THEN** `hanji` writes nothing to its output and one line to its error output that names `hanji-app`, and ends with 1

### Requirement: Bold text without a colour of the program has the colour for bold text

When the description gives a colour for bold text, bold text to which the program gave no colour is drawn in it, and without one in the colour of the default text. What takes its colour from the text follows: the underline without a colour of its own, the lines through and above the text, the paler look of faint text, and the ground of reversed text.

#### Scenario: Bold text beside plain text

- **WHEN** the description gives the default text `#dddddd` and bold text `#ffaa00`, and a program that sets no colour writes a plain and a bold word
- **THEN** the plain word is drawn in `#dddddd` and the bold one in `#ffaa00`

#### Scenario: The description gives no colour for bold text

- **WHEN** the description gives the default text `#dddddd` and no colour for bold text, and a program that sets no colour writes a bold word
- **THEN** the word is drawn in `#dddddd`

#### Scenario: The program set a colour

- **WHEN** the description gives bold text `#ffaa00`, the option `:bright-bold` is off, and a program writes bold text in red 18, green 52, blue 86, in the colour 110 and in the named colour 1
- **THEN** each is drawn in the colour that the program set

#### Scenario: What takes its colour from the text

- **WHEN** the description gives bold text `#ffaa00`, and a program that sets no colour writes bold words that are underlined, struck out, overlined, faint and reversed
- **THEN** the three lines and the ground of the reversed word are `#ffaa00`, and the faint word is drawn in a paler `#ffaa00`

### Requirement: Bold text in a named colour is bright when the option asks for it

When the option `:bright-bold` of the spec `lisp` is on, bold text to which the program gave one of the named colours 0 to 7 is drawn in the named colour 8 places after it, however the program named the colour. A colour that the program gave a background or an underline stays. What takes its colour from the text follows the bright colour, as it follows the colour for bold text: the underline without a colour of its own, the lines through and above the text, the paler look of faint text, and the ground of reversed text.

#### Scenario: Each of the eight colours

- **WHEN** the option is on, the description gives the 16 named colours sixteen different values, and a program writes a bold letter in each of the named colours 0 to 7
- **THEN** the letters are drawn in the named colours 8 to 15, in this order

#### Scenario: A named colour by its number

- **WHEN** the option is on, and a program writes bold text with `CSI 38;5;1 m`
- **THEN** the text is drawn in the named colour 9

#### Scenario: Bold text in another colour

- **WHEN** the option is on, and a program writes bold text in the named colour 9, in the colour 110 and in red 18, green 52, blue 86
- **THEN** each is drawn in the colour that the program set

#### Scenario: Text that is not bold

- **WHEN** the option is on, and a program writes plain text with `CSI 31 m`
- **THEN** the text is drawn in the named colour 1

#### Scenario: A background and an underline in a named colour

- **WHEN** the option is on, and a program writes bold text in the named colour 3 on a background in the named colour 1, with an underline in the named colour 2
- **THEN** the text has the named colour 11, the background the named colour 1 and the underline the named colour 2

#### Scenario: What takes its colour from the bright text

- **WHEN** the option is on, and a program writes bold words in the named colour 1 that are underlined without a colour of the underline, struck out, overlined, faint and reversed
- **THEN** the three lines and the ground of the reversed word have the named colour 9, and the faint word is drawn in a paler named colour 9

### Requirement: The character under a filled block cursor has the colour for it

When the description gives a colour for the character under the cursor, the character on which a filled block stands is drawn in it, whatever colour the program gave the character, and also inside a selection. Without one it is drawn in the colour of its text or in that of its background, whichever differs more from the colour of the cursor. A filled block covers the lines through, above and under its character, with a colour for the character as without one. Hidden text stays hidden under the cursor. Under the other forms of the cursor a character is drawn as without the cursor.

#### Scenario: The description gives a colour

- **WHEN** the description gives the cursor `#ff8800` and the character under it `#101010`, and a filled block stands on a letter without a colour, and then on a red one
- **THEN** each of the two letters is drawn in `#101010` on `#ff8800` while the cursor stands on it, and in its own colour while it does not

#### Scenario: The description gives no colour for the character

- **WHEN** the description gives the default text and the cursor `#dddddd`, the background `#101010` and no colour for the character under the cursor, and a filled block stands on a letter without a colour
- **THEN** the letter is drawn in `#101010`

#### Scenario: The text differs more from the cursor than the background does

- **WHEN** the description gives the default text `#101010`, the background `#fafafa`, the cursor `#dddddd` and no colour for the character under the cursor, and a filled block stands on a letter without a colour
- **THEN** the letter is drawn in `#101010`

#### Scenario: The cursor stands on a letter with a line

- **WHEN** the description gives the character under the cursor `#101010`, and a filled block stands in turn on a red letter that is underlined without a colour of the underline, on one that is struck out, on one that is overlined and on one with a green underline
- **THEN** no line is seen in the cell of the cursor, and each line is seen again when the cursor has left the cell

#### Scenario: The cursor stands on hidden text

- **WHEN** the description gives a colour for the character under the cursor, and a filled block stands on a letter that a program wrote as hidden text
- **THEN** the block is drawn without a glyph in it

#### Scenario: The other forms

- **WHEN** the description gives a colour for the character under the cursor, and a bar, an underline and an outline stand on a letter in turn
- **THEN** the letter has the same colour as without the cursor each time

#### Scenario: The cursor stands in a selection

- **WHEN** the description gives the character under the cursor `#101010` and selected text `#fefefe`, and a filled block stands on a letter of a selected word
- **THEN** that letter is `#101010`, and the other letters of the word are `#fefefe`

### Requirement: Selected text has the colour for it

When the description gives a colour for selected text, the characters of a selection in a terminal are drawn in it, whatever colour the program gave them, and so are those of the current match of a search, which the spec `finding` puts on the colour of a selection. Without one they keep their colours. The lines through and above these characters, and the underline that the program gave them without a colour, have the colour that the characters have there, and an underline with a colour of its own keeps it. Faint text in a selection stays paler than the other text there, and hidden text stays hidden. The selected part of a text field of the app, such as the name of a tab, keeps the colour of its text.

#### Scenario: Selected text in several colours

- **WHEN** the description gives selected text `#fefefe` and the selection `#334455`, and a selection covers a word without a colour, a red one and a bold one
- **THEN** the three words are drawn in `#fefefe` on `#334455`, and have their own colours again when the selection ends

#### Scenario: The description gives no colour for selected text

- **WHEN** the description gives no colour for selected text, and a selection covers a word without a colour and a red one, and in another case the current match of a search is a red word
- **THEN** each of the three words stands on the colour of the selection in the colour that it had before

#### Scenario: Faint text in a selection

- **WHEN** the description gives selected text `#fefefe`, and a selection covers a plain and a faint word
- **THEN** the faint word is drawn paler than the plain one

#### Scenario: Selected text with a line

- **WHEN** the description gives selected text `#fefefe`, and a selection covers red words of which one is underlined without a colour of the underline, one struck out, one overlined and one has a green underline
- **THEN** the first three lines are `#fefefe` as the words are, and the underline of the last word is green

#### Scenario: Hidden text in a selection

- **WHEN** the description gives a colour for selected text, and a selection covers a word that a program wrote as hidden text
- **THEN** its cells have the colour of the selection, and no glyph is drawn in them

#### Scenario: The current match of a search

- **WHEN** the description gives selected text `#fefefe`, and a search has two matches in view that a program wrote in red
- **THEN** the current match is drawn in `#fefefe` on the colour of a selection, and the other match stays red

#### Scenario: A selection in a text field of the app

- **WHEN** the description gives selected text `#fefefe`, and the person selects a part of the name of a tab that they are changing
- **THEN** the selected part has the colour that the text of the field had before

### Requirement: The window fills its screen at the start when the option asks for it

When the option `:start-maximised` of the spec `lisp` is on, the window fills the room that macOS leaves beside the menu bar and the Dock on the screen on which it opens, from the first moment that it is seen. The window is zoomed, as macOS calls it, and not in the full screen mode. With the option off the window opens with a content of 1200 by 800 points. When the person ends the zoom that the window started with, the window has the size that a start with the option off gives on that screen. On a screen without room for a content of 1200 by 800 points a start fills the room of the screen with the option on and off alike, and the window then behaves as one of a start with the option off: macOS takes it for zoomed, and a zoom by the person makes it smaller. Whether the option is on or off, the window is not shown before `hanji-app` has read the configuration. A window whose bundle lacks `hanji-app`, or holds one that cannot be started, waits for nothing, and shows what the requirement `A window without a holder says why` says. A `hanji-app` that started and ends before it has read the configuration ends `hanji` too, and no window is seen. The option is read when the app starts, and changes nothing of a window that is open. A window that was closed and is opened again in the same run has the size that it had when it was closed, whatever the option says.

#### Scenario: The option is on

- **WHEN** the app starts with the option on
- **THEN** the first that is seen of the window fills the room between the menu bar and the Dock, and the menu bar is still shown

#### Scenario: The option is off

- **WHEN** the app starts without a configuration of the user, on a screen with room for the window
- **THEN** the content of the window is 1200 by 800 points

#### Scenario: The person takes the zoom back

- **WHEN** the app started with the option on, on a screen with room for the size without it, and the person ends the zoom of the window with macOS
- **THEN** the content of the window is 1200 by 800 points

#### Scenario: The zoom ends on a screen without room for that size

- **WHEN** the app started with the option on, and then with the option off, on a screen without room for a content of 1200 by 800 points, and the person zooms the window with macOS each time
- **THEN** the window fills the room of the screen after each start, and after each zoom it is smaller than that, with the same size both times

#### Scenario: The configuration takes a while to read

- **WHEN** the app starts with the option off, and then with the option on, and `hanji-app` has read the configuration 1 s after each start
- **THEN** no window is seen in that second, and the first that is seen of the window has its content of 1200 by 800 points with the option off and fills its screen with the option on

#### Scenario: The bundle lacks hanji-app

- **WHEN** the app starts from a bundle without `hanji-app`
- **THEN** the window is seen at once, with the reason in the place of the terminals

#### Scenario: hanji-app ends before it has read the configuration

- **WHEN** the app starts, and `hanji-app` ends before it has read the configuration
- **THEN** no window is seen, and `hanji` ends

#### Scenario: The option changes while the app runs

- **WHEN** a configuration that turns the option on comes into force while the window is open with a content of 1200 by 800 points, and in another run one that turns it off while the window is zoomed from the start
- **THEN** the window keeps its size and its place each time, and at the next start of the app it fills its screen in the first case and opens as with the option off in the second

#### Scenario: The window is closed and opened again

- **WHEN** the app started with the option on, and in another run with the option off, the person made the window smaller and closed it, and then clicks the app in the Dock
- **THEN** the window has the size that it had when it was closed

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

### Requirement: The bundle holds the licenses of the libraries that its programs link

The bundle holds the file `Contents/Resources/THIRD-PARTY-NOTICES.txt`. It names each library that `hanji-app` or `hanji-holder` links for one of the two processors, once for each version, and the standard library of Rust, each with the texts of its license. A library that only the tests, the build or a macro uses is not in it. `hanji` and `hanji-enclave` link no library but those of macOS, which the file does not name. When neither the package of a library nor the repository holds the text of its license, the build ends with an error that names the library and its version, and leaves the bundle from before in place.

#### Scenario: What the file names

- **WHEN** the bundle was built, and the libraries that `hanji-app` and `hanji-holder` link for `aarch64-apple-darwin` and for `x86_64-apple-darwin` are listed with `cargo tree`
- **THEN** the file names each library of the lists once with its version, the standard library of Rust, and nothing else, and under each name stands each text of a license that the package of that library holds

#### Scenario: The programs that link no library

- **WHEN** the libraries that `hanji` and `hanji-enclave` of the built bundle link are listed with `otool -L` for each of the two processors
- **THEN** each of them is a library of macOS, under `/usr/lib` or `/System/Library`

#### Scenario: A library whose package holds no text

- **WHEN** the package of a linked library holds no text of its license, and the repository keeps one for that version
- **THEN** the file holds the kept text under the name of the library

#### Scenario: Nobody has the text

- **WHEN** the package of a linked library holds no text of its license, and the repository keeps none for it or one for another version alone, each in turn, in a build into a folder that holds a bundle
- **THEN** the build ends with an error that names the library and its version, and the bundle from before is in place

#### Scenario: The file is covered by the signature

- **WHEN** a byte of the file in a finished bundle is changed
- **THEN** `codesign --verify --strict` refuses the bundle

### Requirement: What the app draws by itself has the measures of the default configuration

The app draws four things without the parts of the configuration: the panel of the computers, a question, a text in the place of a terminal, and a window without a holder. Their measures are those that the default configuration gives to its parts:

| Measure | Value | Token of the default configuration |
| --- | --- | --- |
| The size of a text | 13 points | `text-name` |
| The size of the words of a button and of a supporting text | 12 points | `text-small` |
| The height of a button | 28 points | `size-control` |
| The least width of a button | 56 points | `size-button` |
| The least height of a row | 46 points | `size-row` |
| The gap between two buttons | 8 points | `spacing-in-row` |
| The radius of the corners of a button and of a field | 6 points | `radius-control` |
| The radius of the corners of a surface | 10 points | `radius-group` |

The title of the panel has 16 points and a title under it 13, both in bold, the digits of a code have 28 points in bold, and an edge is 1 point wide. The default configuration has no token for these.

A token that the person sets changes the parts of the configuration and none of these measures.

#### Scenario: The measures as committed

- **WHEN** each measure of the table is compared with its token in the default configuration
- **THEN** the two are equal

#### Scenario: The measures as drawn in the panel

- **WHEN** the panel of the computers is open on a device in a personal group with another computer
- **THEN** `컴퓨터 선택` has 16 points and `내 기기` 13, both in bold, the name of the other computer 13 and the words of `관리` 12
- **AND** each button is 28 points high and 56 or more wide, each row is 46 or more high, and two buttons beside each other stand 8 apart
- **AND** the corners of a button have a radius of 6 points and those of a surface of 10, and each edge is 1 point wide

#### Scenario: The digits of a code

- **WHEN** the panel shows a code for a new device
- **THEN** its digits have 28 points, in bold

#### Scenario: The other three as drawn

- **WHEN** the app asks whether to paste several lines, a text stands in the place of the terminal of a program that ended, and a window has no holder
- **THEN** each text has 13 points and the words of each button 12, each button is 28 points high, and the corners of a button have a radius of 6
- **AND** the question and the text in the place of the terminal stand on a surface whose corners have a radius of 10 points and whose edge is 1 wide

#### Scenario: Sizes that the person sets

- **GIVEN** a line `set` for each token of the table, with another value than that of the default configuration
- **WHEN** the panel of the computers is open, and after that a question
- **THEN** both have the measures of the table, and the button `새 탭` of the agent list has the height that the person set

### Requirement: A button that the app draws shows whether it is the first choice

A button of these four is wider than its words, with a blank at each side, and shows them in its middle. At rest the first choice is filled with the colour of the text, and its words have the colour of the background. Another button has at rest an edge and no fill, and its words have the colour of the text. What the pointer and a press change is in the requirement `What the app draws by itself shows the pointer and a press`. While a try to reach the holder runs, `다시 시도` is filled with the colour halfway between the text and the background, under the pointer too.

#### Scenario: A first choice and another button

- **WHEN** the app asks whether to paste several lines, and in another case the list of computers is open on a device in no group
- **THEN** `붙여넣기` and `내 기기 만들기` are filled with the colour of the text, with their words in the colour of the background
- **AND** `취소` and `조직 만들기` have an edge and no fill, with their words in the colour of the text
- **AND** the words of each stand in the middle of its button

#### Scenario: The only button

- **WHEN** a window shows that no tab is open, with `새 탭`, and in another case that it has no holder, with `다시 시도`
- **THEN** the button is filled with the colour of the text, with its words in the colour of the background and in its middle

#### Scenario: Words that are wider than the least width

- **WHEN** the panel shows `연결 설정 새로 하기`
- **THEN** the button is wider than its words by 24 points or more

#### Scenario: A try runs, and ends without a holder

- **WHEN** a window without a holder tries to reach it, and the try fails
- **THEN** `다시 시도` was filled with the colour halfway between the text and the background during the try, and is filled with the colour of the text after it
- **AND** its words had the colour of the background both times

#### Scenario: The pointer is over the button of a try that runs

- **WHEN** the pointer stands on `다시 시도` while a try to reach the holder runs
- **THEN** the button is filled with the colour halfway between the text and the background

### Requirement: The quiet colours of what the app draws are mixed from the text and the background

The colours of these four come from the text and the background of the terminals, so a look of the person reaches them. An edge and the line between two rows have 20% of the text in the background, a surface under rows 3%, and what is chosen 10%. A supporting text has 75%, or the full colour of the text where the mix would have a contrast below 4.5 to 1 with a surface, with what is chosen, or with the ground of a row under the pointer or of a pressed one.

A supporting text is a note or a sentence of a row, the digits under the name of a device, and the line that names the relay. Digits that a person compares with those on another device and the code that a person types have the full colour of the text.

#### Scenario: Black on white

- **GIVEN** a look with the text `#000000` and the background `#ffffff`
- **WHEN** the panel of the computers is open
- **THEN** the edge of `닫기` and that of a surface are `#cccccc`, and so is the line between two rows
- **AND** the surface under its rows is `#f7f7f7`, the row that is chosen `#e6e6e6`, and the digits of this computer and the line that names the relay are `#404040`

#### Scenario: Black on white in the other three

- **GIVEN** a look with the text `#000000` and the background `#ffffff`
- **WHEN** the app asks a question, shows a text in the place of a terminal, and has a window without a holder
- **THEN** their texts are `#000000`, a first choice is filled with `#000000`, and the edges of `취소` and of a surface are `#cccccc`

#### Scenario: The field of a name

- **GIVEN** a look with the text `#000000` and the background `#ffffff`
- **WHEN** the panel asks for the name of an organization
- **THEN** the edge of the field is `#cccccc`

#### Scenario: The looks as shipped

- **WHEN** the panel of the computers is open in the light and in the dark appearance of the default configuration
- **THEN** the digits of this computer have a contrast of 4.5 to 1 or more with what they stand on, and are not in the full colour of the text

#### Scenario: A look whose mix cannot be read

- **GIVEN** the background `#ffffff` and the text `#767676`, whose mix cannot be read on a surface, or the text `#404040`, whose mix can be read there and not on what is chosen
- **WHEN** the panel of the computers is open
- **THEN** the digits of this computer have the colour of the text

#### Scenario: A look whose mix cannot be read on a pressed row

- **GIVEN** the background `#ffffff` and the text `#333333`, whose mix can be read on a surface and on what is chosen, and not on the ground of a row under the pointer, or the text `#2a2a2a`, whose mix can be read there too, and not on the ground of a pressed row
- **WHEN** the panel of the computers is open
- **THEN** the digits of this computer have the colour of the text, before and while a row is pressed

#### Scenario: A sentence of a row, and a typed code

- **GIVEN** a look with the text `#000000` and the background `#ffffff`
- **WHEN** the panel shows a row with a sentence under its name, and in another case the field with a code that a person types
- **THEN** the sentence is `#404040`, and the code `#000000`

#### Scenario: Digits that a person compares

- **WHEN** a person types a code on this computer, and another device shows the digits of this computer to compare
- **THEN** the digits of this computer have 13 points here, in the full colour of the text

### Requirement: A button of a question names the key that presses it

A question of the app shows behind the title of each button the key that does what the button does: `⌘↩` behind `닫기` and `붙여넣기`, and `esc` behind `취소` and `계속 입력`. On Windows they are `Ctrl+Shift+Enter` and `Esc`. In a window that is too narrow for the buttons with their keys, the buttons show their titles alone. The accessible name of a button is its title without the key.

#### Scenario: The question before closing

- **WHEN** the app asks whether to close a tab, and the user presses the key behind `닫기`, and in another case the one behind `취소`
- **THEN** the buttons show `닫기 ⌘↩` and `취소 esc` on macOS, and `닫기 Ctrl+Shift+Enter` and `취소 Esc` on Windows
- **AND** the first key closes the tab and the second leaves it, and the accessible names of the buttons are `닫기` and `취소`

#### Scenario: The question on several lines

- **WHEN** the app asks whether to paste three lines
- **THEN** the buttons show `붙여넣기 ⌘↩` and `취소 esc` on macOS, and `붙여넣기 Ctrl+Shift+Enter` and `취소 Esc` on Windows

#### Scenario: Input that was dropped

- **WHEN** the app says that input was dropped while the connection was cut, and the user presses Escape
- **THEN** the button showed `계속 입력 esc` on macOS and `계속 입력 Esc` on Windows, and the question is closed

#### Scenario: A narrow quick terminal

- **WHEN** a quick terminal that is 236 points wide asks whether to paste three lines
- **THEN** the buttons show `붙여넣기` and `취소`, both whole in the window

### Requirement: The menu `탭` runs the commands for tabs

The menu `탭` holds the items of the table, in its order. An item runs its command as a key does that is bound to it: the command of the configuration in force, also when the person defined it anew.

| Item | Command |
| --- | --- |
| `새 탭` | `new-tab` |
| `다른 폴더에서 새 탭…` | `open-folders` |
| a line | |
| `이전 탭` | `select-tab-before` |
| `다음 탭` | `select-tab-after` |
| `확인할 다음 탭` | `select-tab-to-check` |
| a line | |
| `서랍 열기`, and `서랍 닫기` while the drawer of the shown tab is open | `toggle-drawer` |
| `이름 바꾸기` | `rename-tab` |
| a line | |
| `닫기` | `close-tab` |

An item is off, which means that it is grey and does nothing, while a key that is bound to its command would not run it, because a question, a panel or a field for a name is open or the first start stands. The items from `이전 탭` to `이름 바꾸기` are off too while the window shows no tab. While no part of the window can be seen, as when it is closed, only `새 탭` and `다른 폴더에서 새 탭…` are on, and none when the first start stood in it.

#### Scenario: The items are read

- **GIVEN** a window with the default configuration that shows a tab with a closed drawer
- **WHEN** the user opens the menu `탭`
- **THEN** it holds, with a line where the table has one, `새 탭` with Command-T, `다른 폴더에서 새 탭…` with Command-O, `이전 탭` with Command-Shift-[, `다음 탭` with Command-Shift-], `확인할 다음 탭` with Command-Shift-U, `서랍 열기` with Command-J, `이름 바꾸기` with Command-Shift-R and `닫기` with Command-W, and none is off

#### Scenario: Each item is chosen

- **WHEN** the user chooses an item of the menu `탭`, and in another case presses the key that it shows
- **THEN** both do the same

#### Scenario: The drawer is open

- **GIVEN** a shown tab whose drawer is open
- **WHEN** the user opens the menu, and chooses `서랍 닫기`
- **THEN** the drawer is closed, and the menu holds `서랍 열기` in the place of that item

#### Scenario: The person defined a command anew

- **WHEN** the `init.scm` of the person defines `new-tab` with a function that opens the tab in `~/shop`, and the user chooses `새 탭`
- **THEN** a tab opens in `~/shop`

#### Scenario: Another configuration comes into force

- **GIVEN** an `init.scm` of the person that defines `new-tab` anew for `~/shop` and binds Command-N to it
- **WHEN** the user chooses `기본 설정 사용`, and then `새 탭`
- **THEN** `새 탭` showed Command-T, and the tab opens in the home folder

#### Scenario: The window is closed

- **GIVEN** a window that showed a tab and was closed on macOS, while hanji is the active app
- **WHEN** the user opens the menu, or presses Command-W
- **THEN** `새 탭` and `다른 폴더에서 새 탭…` are on, the other items are off, and no tab closes

#### Scenario: The window shows no tab

- **WHEN** the window shows no tab, and the user opens the menu
- **THEN** `이전 탭`, `다음 탭`, `확인할 다음 탭`, `서랍 열기` and `이름 바꾸기` are off, and `새 탭`, `다른 폴더에서 새 탭…` and `닫기` are not

#### Scenario: The quick terminal has the keyboard

- **WHEN** the quick terminal has the keyboard, and the user chooses `새 탭`, and in another case `닫기`
- **THEN** the first shows the notice that the key of a new tab shows there and opens no tab, and the second hides the quick terminal
- **AND** the items from `이전 탭` to `이름 바꾸기` are off

#### Scenario: The keys are taken

- **WHEN** the app asks whether to close a tab, and in other cases the list of computers is open or the name of a tab is edited
- **THEN** each item of the menu `탭` is off, and the choice of one that was made before the app turned it off does nothing

#### Scenario: The first start stands

- **WHEN** the first start stands, and the user opens the menu `탭`, and in another case closes the window first
- **THEN** each item is off

#### Scenario: The settings are open

- **GIVEN** open settings in a window with a tab
- **WHEN** the user chooses `닫기` in the menu `탭`
- **THEN** the settings are closed, and the tab stays

### Requirement: A menu item brings back the window that it puts something into

While no part of the window can be seen, as when it is closed or minimised, an item that puts something into it shows the window again and then does its act. These items are `새 탭`, `다른 폴더에서 새 탭…`, `설정…`, `Claude에게 설정 맡기기`, `컴퓨터 선택`, `붙여넣기`, `찾기` and `명령 찾기`. `설정…` then opens the settings, also when they were open in the window before. Every other item leaves the window as it is.

#### Scenario: A new tab without a window

- **GIVEN** a window that was closed on macOS, while hanji is the active app
- **WHEN** the user chooses `새 탭`, and in another case `다른 폴더에서 새 탭…`
- **THEN** the window is shown again, with a new tab in the first case, and with the menu of the folders in the second

#### Scenario: The other items that put something into the window

- **GIVEN** a closed window that showed a tab
- **WHEN** the user chooses `설정…`, and in other cases `Claude에게 설정 맡기기`, `컴퓨터 선택`, `붙여넣기`, `찾기` or `명령 찾기`
- **THEN** the window is shown again each time

#### Scenario: The settings were open

- **GIVEN** a window that was closed while the settings were open in it
- **WHEN** the user chooses `설정…`
- **THEN** the window is shown again with the settings open

#### Scenario: An item that needs no window

- **GIVEN** a closed window that showed a tab
- **WHEN** the user chooses `글자 크게`, `복사` or `기본 설정 사용`
- **THEN** the window stays closed

### Requirement: The text of a terminal stands apart from its sides

The cells of a terminal begin the points of the option `:window-padding-x` right of the left edge of its place, and end at least as many points left of its right edge. The columns that fit are those between the two. This holds for the terminal of an agent, for that of a drawer and for the quick terminal. Where fewer than 20 columns would fit so, that terminal has no margin, also where the app chose the place for 20 columns. Nothing is drawn in the margin, so that it has the background of the terminal, and a press or the pointer in it counts for the nearest cell. The rows begin at the upper edge of the place.

#### Scenario: A tab beside the list

- **GIVEN** the default configuration, and a cell that is 8 points wide
- **WHEN** a tab with an open drawer stands beside the list of 240 points in a window that is 1,000 points wide
- **THEN** the first letters of the agent and of the drawer stand 248 points from the left edge of the window, in the first row at the upper edge of their places
- **AND** the holder is told 93 columns for each of the two
- **AND** a row of the agent with a coloured background in all its columns has that colour from 248 to 992 points, and the background of the terminal beside it

#### Scenario: The quick terminal

- **WHEN** the quick terminal is shown with the default configuration, 600 points wide, and a cell is 10 points wide
- **THEN** its first letter stands 8 points right of its left edge, at its upper edge
- **AND** the holder is told 58 columns for it

#### Scenario: Another margin

- **WHEN** the file of lines gets `set window-padding-x 20` while a tab is shown, and later `set window-padding-x 0`
- **THEN** the text moves to 20 points from the left edge of its place and then to the edge, without a restart, and the holder is told the columns that fit each time

#### Scenario: A text is marked from the margin

- **WHEN** the person presses in the left margin beside the third row and drags to its fifth letter
- **THEN** the first five letters of the third row are selected

#### Scenario: The pointer in the right margin

- **GIVEN** a row whose last column holds the end of a link
- **WHEN** the pointer stands in the right margin beside that row while Command is held
- **THEN** the link is underlined, as when the pointer stands on its last letter

#### Scenario: A narrow terminal

- **GIVEN** the default configuration, and a cell that is 8 points wide
- **WHEN** the place of a terminal is 170 points wide, and later 176
- **THEN** its text begins at the left edge of the place with 21 columns at first, and 8 points right of it with 20 columns later

### Requirement: The shape of the mouse tells what a press does

While the window is active, the shape of the mouse tells what a press of the left button at the pointer does. It is the hand where the press runs something: over a node with a command for a click, over a button or a row that the app draws and that takes a press, over a notice, and over a link while Command is held. It is the text shape, an upright bar, over a field and over a terminal in which the press begins a selection. It is the arrow over everything else, and everywhere in a window that is not active. A text that the app shows over a terminal has the arrow too: a press on it gives that terminal the keys and does nothing else, so what is selected stays, and nothing that the text covers is selected or opened. Where things lie over each other, the shape is that of the one that the press reaches. It follows what is under the pointer also when the pointer stands still.

#### Scenario: What the configuration draws

- **WHEN** the pointer moves in turn over a row of the agent list, a tab of a tab bar, the button `새 탭`, and in the open settings the button `닫기` and a choice, once the chosen one and once another
- **THEN** the shape is the hand over each

#### Scenario: What the app draws by itself

- **WHEN** the pointer moves over `취소` of a question, over a row of another computer and over `관리` in the panel of the computers, over `새 탭` in a window that shows that no tab is open, and over `다시 시도` in a window without a holder
- **THEN** the shape is the hand over each

#### Scenario: A node that a person gave a command

- **WHEN** a part of the person holds a text with a command for a click and without a colour for the pointer, and the pointer moves over it
- **THEN** the shape is the hand

#### Scenario: A notice

- **WHEN** a notice stands over a terminal and the pointer moves over it, and in another case the notice stands over a row of the settings
- **THEN** the shape is the hand both times

#### Scenario: A link

- **WHEN** the pointer stands on a link in a terminal, and the user holds Command and lets it go
- **THEN** the shape is the hand while Command is held, and the text shape before and after

#### Scenario: A field

- **WHEN** the pointer moves over the field of the find bar, over that of the name of a tab, and over that of the name of an organization in the panel of the computers
- **THEN** the shape is the text shape over each

#### Scenario: A terminal

- **WHEN** the pointer moves over the text and over an empty cell of an agent terminal, of a drawer and of the quick terminal, in each of which a shell waits for a command
- **THEN** the shape is the text shape over each

#### Scenario: A program that asked for the mouse

- **GIVEN** a terminal whose program asked for the mouse
- **WHEN** the pointer moves over it, the user holds Shift and lets it go, and then turns the view into the history
- **THEN** the shape is the arrow, the text shape while Shift is held, the arrow again, and the text shape in the history

#### Scenario: What takes no press

- **WHEN** the pointer moves over the ground of the agent list below its rows, over the name of a row of the settings, over the count of the find bar, over a sentence of the panel of the computers, and over `다시 시도` while a try to reach the holder runs
- **THEN** the shape is the arrow over each

#### Scenario: A question and the panel over the window

- **WHEN** a question is open, and in another case the panel of the computers, and the pointer moves beside its box over a row of the agent list and over a terminal
- **THEN** the shape is the arrow over both each time

#### Scenario: A text of the app in the place of a terminal

- **WHEN** the program of a tab ended, so that a text stands over its last rows, and the user presses on the text and moves over the rows above it with the button held, and in another case presses on the text with Command held where it covers a link
- **THEN** the shape is the arrow, nothing is selected, and no link is opened

#### Scenario: A press on a text that stands over a terminal

- **GIVEN** a tab whose program ended, so that a text stands over its last rows
- **WHEN** the user presses and releases on the text while the open drawer has the keys, and in another case while letters above the text are selected
- **THEN** the terminal of the agent has the keys, and the letters stay selected

#### Scenario: Something else comes under a pointer that stands still

- **WHEN** the user presses and releases `닫기` of the settings, a terminal takes their place, and the pointer does not move
- **THEN** the shape becomes that of the terminal

#### Scenario: A window that is not active

- **GIVEN** the pointer on a row of the agent list
- **WHEN** another app becomes active, and in another case the quick terminal takes the keyboard, and then the user clicks the row, which makes the window active again
- **THEN** the shape is the arrow while the window is not active, and the hand after the click

### Requirement: The shape of the mouse stays from a press to its release

While a button of the mouse that was pressed in the window is held, the shape stays the one that the press found, wherever the pointer is. After the release it is that of the place of the pointer.

#### Scenario: A selection that leaves its terminal

- **WHEN** the user presses in a terminal, moves with the button held over a row of the agent list, and releases there
- **THEN** the shape is the text shape until the release, and the hand after it

#### Scenario: A tab that is dragged

- **WHEN** the user drags a row of the agent list over a terminal and releases there
- **THEN** the shape is the hand until the release, and the text shape after it

### Requirement: A node that is pressed shows its colour for that

While the left button, pressed over a node that runs a command on a click, is held without Control and a release at the pointer would run that command, the background of the node is its colour for a press. A node without such a colour keeps the one that it has for the pointer. Nothing moves.

#### Scenario: A row is pressed and released

- **WHEN** the user presses the left button over a row that is not shown and has both colours, holds it, and releases it
- **THEN** the row has its colour for a press until the release, and the rectangles of all nodes stay the same

#### Scenario: The pointer leaves the button and comes back

- **WHEN** the user presses the button `새 탭`, moves off it with the button of the mouse held, and moves back
- **THEN** `새 탭` has its colour for a press, then the background that it has without the pointer, and then its colour for a press again

#### Scenario: A node without a colour for a press

- **WHEN** a node has a command for a click and a colour for the pointer alone, and the user presses it
- **THEN** it keeps its colour for the pointer

#### Scenario: A press that is not a click

- **WHEN** the user presses the right button over a row, and in another case the left button with Control held
- **THEN** the row keeps its colour for the pointer

#### Scenario: A press that began elsewhere

- **WHEN** the user presses the left button in a terminal and moves with the button held over a row that has both colours
- **THEN** the row has its colour for the pointer, and not the one for a press

#### Scenario: A drag of the pressed row begins

- **WHEN** the user presses a row that names a tab and moves off it with the button held
- **THEN** the row has its colour for the pointer, as the requirement `A drag shows where the tab will stand` says

### Requirement: What the app draws by itself shows the pointer and a press

A button and a row that the app draws and that take a press, and a notice, have another ground while the pointer is over them, and a button and a row have a further one while the left button, pressed over them, is held and the pointer is over them. The words, the edges and the places stay.

| What | At rest | Under the pointer | Pressed |
| --- | --- | --- | --- |
| A row, and a button that is not the first choice | no fill, or that of a chosen row | 15% of the text in the background | 20% of the text in the background |
| The first choice | the colour of the text | 15% of the background in the text | 25% of the background in the text |
| A notice | the colour of the text | 15% of the background in the text | none, because it goes at the press |

Where a button lies on a row, a press reaches the button, and the row keeps its ground. A thing over which something lies that a press would reach in its place, which are a question, the panel of the computers and a notice, keeps the ground that it has at rest, and so does each thing while the window is not active.

A ground on which the words would have a contrast below 4.5 to 1 in the full colour of the text, or of the background for a first choice and a notice, is not taken. Under the pointer the thing then keeps the ground that it has at rest, and pressed the one that it has under the pointer.

#### Scenario: A button that is not the first choice

- **GIVEN** a look with the text `#000000` and the background `#ffffff`
- **WHEN** the pointer moves over `취소` of a question, and the user presses it and holds the button
- **THEN** `취소` is filled with `#d9d9d9` and then with `#cccccc`, its words stay `#000000`, its edge and its rectangle stay, and the other button and the question keep their look

#### Scenario: The first choice

- **GIVEN** a look with the text `#000000` and the background `#ffffff`
- **WHEN** the pointer moves over `붙여넣기` of a question, and the user presses it and holds the button
- **THEN** `붙여넣기` is filled with `#262626` and then with `#404040`, and its words stay `#ffffff`

#### Scenario: A row of the panel, and a button on it

- **GIVEN** a look with the text `#000000` and the background `#ffffff`, and the panel of the computers with a row of another computer that is chosen and one that is not
- **WHEN** the pointer moves over each of the two rows beside their buttons, the user presses there and holds the button, and in another case the pointer moves over `관리` of a row and the user presses it and holds the button
- **THEN** each row has `#d9d9d9` under the pointer and `#cccccc` while it is pressed, and in the other case `관리` has `#d9d9d9` and then `#cccccc`, and its row the ground that it has at rest

#### Scenario: A row that takes no press

- **WHEN** the pointer moves over a row of the panel that nothing happens at
- **THEN** the row keeps its ground

#### Scenario: A notice

- **GIVEN** a look with the text `#000000` and the background `#ffffff`
- **WHEN** the pointer moves over a notice, off it again and back, and the user presses it and holds the button
- **THEN** the notice has `#262626` while the pointer is over it and `#000000` otherwise, and it is gone at the press

#### Scenario: A press that leaves its button

- **WHEN** the user presses `취소` of a question and moves off it with the button held
- **THEN** `취소` has the look that it has at rest

#### Scenario: A press that is not one of the button

- **WHEN** the user presses the right button over `취소` of a question, and in another case presses the left button beside the buttons and moves onto `취소` with it held
- **THEN** `취소` has the ground for the pointer both times, and not the one for a press

#### Scenario: Something lies over a button

- **WHEN** the pointer moves over `새 탭` of a window that shows that no tab is open while the panel of the computers is open, and in another case over a notice that covers a button of a text in the place of a terminal
- **THEN** each of the two buttons has the look that it has at rest

#### Scenario: Another app is active

- **WHEN** the pointer stands on `취소` of a question, on a row of the panel and on a notice, each in turn, and another app becomes active
- **THEN** each has the ground that it has at rest

#### Scenario: The looks as shipped

- **WHEN** each ground of the table is computed for the light and for the dark appearance of the default configuration
- **THEN** the words on it have a contrast of 4.5 to 1 or more, a supporting text on it too, and none is left out

#### Scenario: A look whose words could not be read on the ground

- **GIVEN** the background `#ffffff` and the text `#767676`
- **WHEN** the pointer moves over `취소` and over `붙여넣기` of a question, over a row of the panel and over a notice
- **THEN** each keeps the look that it has at rest

#### Scenario: A look whose words could not be read on the ground of a press alone

- **GIVEN** the background `#ffffff` and the text `#666666`
- **WHEN** the pointer moves over `취소` of a question, and the user presses it and holds the button
- **THEN** `취소` is filled with `#e8e8e8` both times

### Requirement: The window program of macOS shows the shape that the app gives

The window program of macOS shows over the picture of the main window and over that of the quick terminal the shape that the `hanji-app` of that window gave last. It keeps that shape while the pointer moves on over the picture, and changes it at once also when the pointer stands still. When an app ends, its window goes back to the arrow, with which the next app of that window begins. The arrow is the one of macOS, the hand its pointing hand, and the text shape its I-beam. Over the title and the edges of the window, over a menu of macOS that lies over the picture, and outside the window, the shape is what macOS gives there.

#### Scenario: Each shape

- **WHEN** the app of a test gives the hand, the text shape and the arrow, one after the other, while the pointer stands still over the picture of an active window
- **THEN** the shape of the pointer is the pointing hand of macOS, its I-beam and its arrow, each half a second after it was given

#### Scenario: The pointer moves on

- **GIVEN** the main window, and in another case the quick terminal, whose place for typed text has the keyboard
- **WHEN** the app gave the hand, and then the arrow, and the pointer moves on over the picture after each, while the app gives no further shape
- **THEN** the shape stays the hand, and then the arrow

#### Scenario: The pointer leaves the picture

- **WHEN** the app gave the hand, and the pointer moves out of the window over the desktop, and in another case over a menu of macOS that lies over the picture
- **THEN** the shape is the arrow of macOS over both

#### Scenario: Before the first shape

- **WHEN** a window is open and the app gave no shape yet
- **THEN** the shape over the picture is the arrow

#### Scenario: The quick terminal gets another app

- **GIVEN** the app of the quick terminal, which gave the hand and then ended
- **WHEN** the user opens the quick terminal again, and its new app gave no shape yet, and in another case the file of the app is missing by then
- **THEN** the shape is the arrow, over the picture and over the text on the missing file

#### Scenario: The title and the edges

- **WHEN** the app gave the hand, and the pointer moves to the title and to an edge of the window that sizes it
- **THEN** the shape is the one that macOS has for each of the two

#### Scenario: Two windows

- **WHEN** the app of the main window gave the hand, and then that of the quick terminal the text shape
- **THEN** the shape is the hand over the picture of the main window, and the text shape over that of the quick terminal

#### Scenario: The place where a text is typed

- **WHEN** the app gives the arrow and then the hand, while the pointer stands over the place in the picture at which the window program takes typed text
- **THEN** the shape is the arrow and then the hand

### Requirement: A text can end at the right edge of its place

The app draws a text with `:text-align :end` so that its words end at the right edge of its place. One that is longer than its place begins at the left edge and closes with an ellipsis, as every other text does.

#### Scenario: Words that fit at the right

- **WHEN** the text `⌘T` of 12 points with `:text-align :end` is drawn in a place 48 points wide
- **THEN** the drawn words end at most 1 point from the right edge of the place, and the room before them is empty

#### Scenario: Words that do not fit at the right

- **WHEN** the text `Ctrl+Shift+T` of 12 points is drawn in a place 48 points wide, once with `:text-align :end` and once without
- **THEN** both are drawn alike: they begin at the left edge, close with `…`, and leave no letter outside the place

### Requirement: A title in a menu of a command cannot be chosen

The title of an entry of `show-menu` stands in the menu as the title of a section on macOS, and on Windows as a grey item. No click and no key chooses it.

#### Scenario: A menu with a title

- **WHEN** a command opens a menu with the title `다른 폴더에서 새 탭` over one item, and the user clicks the title, and in another case presses the down arrow until the item is marked and then Return
- **THEN** the first runs no command, and the second runs the command of the item
- **AND** the title stands as the title of a section on macOS, and grey on Windows, where the down arrow marks it before the item and Return on it runs no command

### Requirement: Nothing under the first start is reached

While the first start stands, the mouse and VoiceOver reach its nodes, a notice and what the system draws, and nothing of the list, of the tab bar and of the terminals.

#### Scenario: A click where a row was

- **GIVEN** a holder with the tabs `로그인` and `결제`, a part `:window` of the person that places `(tab-bar)` too, and a window that shows the first start
- **WHEN** the user clicks where the row `결제` and where its tab of the bar stand without the first start, and turns the wheel where the terminal stands
- **THEN** nothing happens, and no program gets a byte

#### Scenario: A notice and the title bar over the first start

- **WHEN** a notice stands over the first start, and the user clicks the notice and then the button of the title bar that closes the window
- **THEN** the notice is gone, and the window is closed

#### Scenario: VoiceOver under the first start

- **WHEN** VoiceOver reads the window while the first start stands over two tabs
- **THEN** it reads the lines of the title, the sentence, each folder, `다른 폴더 고르기…` and `시작`, and no row of a tab and no terminal

### Requirement: Every text field of hanji takes the same keys

A key of the table does the same in each text field: that of the name of a tab, of the find bar and of the command palette, and those of the panel in which a computer is chosen, for the name of an organization and for a code. It does so also where the configuration binds the key, and no program gets a byte of it.

| Key | Act in the field |
| --- | --- |
| `cmd+a` | selects the whole text |
| `cmd+c` | copies the selected part, and does nothing where no part is selected |
| `cmd+x` | copies the selected part and deletes it, and does nothing where no part is selected |
| `cmd+v` | puts the first line of the text of the clipboard in the place of the selected part, which stays where the clipboard holds nothing to paste |
| `cmd+z` | takes back the last change, by the requirement `A text field takes back its changes` |
| `cmd+shift+z` | does again what was taken back, by the requirement `A text field does again what was taken back` |
| the left and the right arrow | move the cursor by a character, with `opt` by a word, with `cmd` to that side of the text |
| `home`, `end` | move the cursor to that side of the text |
| `shift` with an arrow, `home` or `end` | moves the cursor as without `shift`, and selects what it passes |
| Backspace, Delete | delete the selected part. Where no part is selected they delete the character before or behind the cursor, with `opt` up to where the word ends, with `cmd` up to that side of the text |

A move without `shift` leaves nothing selected: an arrow alone then stands at that side of what was selected, and each other move goes from the cursor. A move with `shift` while a part is selected moves the end at which the cursor stands, and the other end stays; after `cmd+a` the cursor stands at the end of the text. A word is one of the words that the rules of Unicode part a text into and that holds a letter or a digit, so the words of `src/main.rs` are `src` and `main.rs`.

#### Scenario: The name of a tab is selected whole

- **GIVEN** a tab named `로그인`, whose name is being edited with the cursor at its end and nothing selected
- **WHEN** the person presses `cmd+a` and types `결제`
- **THEN** the field holds `결제`

#### Scenario: The name of a tab is cut and pasted

- **GIVEN** a tab named `로그인`, whose name is being edited with the whole name selected
- **WHEN** the person presses `cmd+x`, types `a` and presses `cmd+v`
- **THEN** the field is empty after the first key and holds `a로그인` after the last, and the clipboard holds `로그인`

#### Scenario: Each field is selected, copied and pasted over

- **GIVEN** each of the five fields in turn, with `1234` in it and `ls` selected in the terminal behind it
- **WHEN** the person presses `cmd+a` and `cmd+c`, with `56` and a second line in the clipboard `cmd+a`, `cmd+v`, `cmd+a`, `cmd+x` and twice `cmd+z`, and then `cmd+shift+z`
- **THEN** the clipboard holds `1234` after the second key and `56` after the sixth, the field holds `56` after the fourth, nothing after the sixth, `56` after the seventh, `1234` after the eighth and `56` after the last, and no program got a byte

#### Scenario: Each field is moved through and deleted in

- **GIVEN** each of the five fields in turn, with `12 34` in it and the cursor at its end
- **WHEN** the person presses the left arrow with `opt`, the right arrow, `shift` with `end`, Backspace, `home`, Delete, the right arrow with `cmd`, and Backspace with `opt`
- **THEN** the field holds `12 3` after Backspace, `2 3` after Delete and `2 ` after the last, and no program got a byte

#### Scenario: Each field takes the other moves and deletions

- **GIVEN** each of the five fields in turn, with `12 34 56` in it and the cursor at its end, and a configuration that binds each of the keys with `cmd` or `opt` to `new-tab`
- **WHEN** the person presses the left arrow with `cmd`, the right arrow with `opt`, Delete with `opt`, `shift` with `opt` and the right arrow, the left arrow, `end`, `shift` with the left arrow, `shift` with `home`, the right arrow, the left arrow with `opt`, Backspace with `cmd`, and Delete with `cmd`
- **THEN** the cursor stands at the start and then behind `12`, the field holds `12 56`, ` 56` is selected, the cursor stands behind `12` and then at the end, `6` is selected and then the whole text, the cursor stands at the end and then before `56`, the field holds `56`, and it is empty
- **AND** no tab opens, and no program got a byte

#### Scenario: A picture is in the clipboard

- **GIVEN** each of the five fields in turn, with `1234` in it and the whole text selected, and a clipboard with a picture alone
- **WHEN** the person presses `cmd+v`
- **THEN** the field holds `1234`, and the whole text is selected

#### Scenario: Nothing is selected

- **GIVEN** a clipboard with `ls`, `error` selected in the terminal behind, and each of the five fields in turn with `1234` in it and nothing selected
- **WHEN** the person presses `cmd+c`, and then `cmd+x`
- **THEN** the field and the clipboard hold what they held

#### Scenario: The configuration binds the key

- **WHEN** `init.scm` binds `cmd+a`, `cmd+c`, `cmd+x`, `cmd+v`, `cmd+z`, `cmd+shift+z`, `opt+left` and `opt+backspace` to `new-tab`, and the person presses each of them in each of the five fields in turn
- **THEN** each does in the field what the table says, and no tab opens

#### Scenario: The cursor and the deleting by words and to the sides

- **GIVEN** a field that holds `fix the login` with the cursor at its end
- **WHEN** the person presses the left arrow with `opt`, `shift` with the left arrow and `opt`, Backspace, and Backspace with `cmd`
- **THEN** the cursor stands before `login`, `the ` is selected, the field holds `fix login`, and it holds `login`

#### Scenario: On by words, and to the sides with cmd

- **GIVEN** a field that holds `fix the login` with the cursor at its start
- **WHEN** the person presses the right arrow with `opt`, Delete with `opt`, the right arrow with `cmd`, the left arrow with `cmd`, and Delete with `cmd`
- **THEN** the cursor stands behind `fix`, the field holds `fix login`, the cursor stands at its end and then at its start, and the field is empty

#### Scenario: One character at a time

- **GIVEN** a field that holds `한글ab` with the cursor at its end
- **WHEN** the person presses the left arrow, Backspace, the left arrow, the right arrow, `shift` with the left arrow, and Delete, and Delete once more
- **THEN** the field holds `한글b` after the second key, `글` is selected after the fifth, and the field holds `한b` after the sixth and `한` after the last

#### Scenario: A selection grows and shrinks

- **GIVEN** a field that holds `login` with the cursor behind `lo`
- **WHEN** the person presses `shift` with the right arrow twice, `shift` with the left arrow, and `shift` with `home`
- **THEN** `g`, `gi`, `g` and `lo` are selected, one after the other

#### Scenario: A selection of everything is made smaller

- **WHEN** the person presses `cmd+a` in a field that holds `login`, and `shift` with the left arrow
- **THEN** `logi` is selected

#### Scenario: A selected part is deleted whole

- **GIVEN** a field that holds `fix the login`, with `th` selected
- **WHEN** the person presses Backspace with `opt`, in other cases Backspace with `cmd`, Delete with `opt` and Delete with `cmd`
- **THEN** the field holds `fix e login` in each case

#### Scenario: Shift selects to a side

- **GIVEN** a field that holds `fix login` with the cursor behind `fix`
- **WHEN** the person presses `shift` and `cmd` with the right arrow, in other cases `shift` and `cmd` with the left arrow, `shift` with `home`, and `shift` with `opt` and the right arrow
- **THEN** ` login` is selected, and in the other cases `fix`, `fix` and ` login`

#### Scenario: Home and End

- **GIVEN** a field that holds `login` with the cursor at its end
- **WHEN** the person presses `home`, types `a`, presses `shift` with `end`, types `b`, presses `home` and `end`, and types `c`
- **THEN** the field holds `abc`

#### Scenario: A move ends the selection

- **GIVEN** the name `fix login` that is being edited, with the whole name selected
- **WHEN** the person presses the left arrow and types `a`, in other cases the right arrow, `home`, `end`, and the left arrow with `opt`
- **THEN** the field holds `afix login`, and in the other cases `fix logina`, `afix login`, `fix logina` and `fix alogin`

#### Scenario: The signs between words

- **GIVEN** a field that holds `src/main.rs` with the cursor at its end
- **WHEN** the person presses Backspace with `opt`, and once more
- **THEN** the field holds `src/` after the first and nothing after the second

### Requirement: The cursor of a text field is drawn at the end of the selected part that moves

While a part of the text is selected, the cursor is drawn at the end of that part which the next move with `shift` moves: before the part when the person selected it towards the start of the text, and behind it when they selected it towards the end, and after `cmd+a`. Of a text that is longer than its field the part with this end is shown.

#### Scenario: A word is selected back

- **GIVEN** a field that holds `fix the login` with the cursor at its end
- **WHEN** the person presses `shift` with `opt` and the left arrow
- **THEN** `login` is selected, and the cursor is drawn before its `l`

#### Scenario: The other end is passed

- **GIVEN** a field that holds `login` with the cursor behind `lo`
- **WHEN** the person presses `shift` with the right arrow twice, and then `shift` with `home`
- **THEN** the cursor is drawn behind `gi` after the second key, and before `lo` after the last

#### Scenario: Everything is selected

- **WHEN** the person presses `cmd+a` in a field that holds `login`, and then `shift` with the left arrow
- **THEN** the cursor is drawn behind the `n` after the first, and behind the `i` after the second

#### Scenario: A text that is longer than its field

- **GIVEN** a field that holds a text of three times its width, with the cursor at its end
- **WHEN** the person presses `shift` with `home`, and then `cmd+a`
- **THEN** the field shows the start of the text with the cursor before the first letter after the first, and the end of the text with the cursor behind the last letter after the second

#### Scenario: The cursor of each field

- **WHEN** the person types `12` and presses `shift` with the left arrow in the field for the name of a tab, and in other cases in the find bar, in the command palette, and in the fields of the panel for the name of an organization and for a code
- **THEN** the cursor is drawn each time between `1` and `2`

### Requirement: The cursor of a text field is one point wide

The cursor of a text field begins on the pixel in which the letter before it ends, and is one point wide. Where a point is no whole number of pixels, the cursor is as wide as the whole pixels in it.

#### Scenario: A thin letter behind the cursor

- **GIVEN** a field that holds `fix the login` with the cursor at its end
- **WHEN** the person presses `shift` with `opt` and the left arrow
- **THEN** the whole stroke of the `l` is seen behind the cursor

#### Scenario: The start of the text

- **GIVEN** a field that holds `login` with the cursor at its end
- **WHEN** the person presses `home`
- **THEN** the cursor stands at the left edge of the field, and the whole stroke of the `l` is seen behind it

#### Scenario: Between two thin letters

- **GIVEN** a field that holds `il` with the cursor at its end
- **WHEN** the person presses the left arrow
- **THEN** the whole stroke of the `i` is seen before the cursor, and the whole stroke of the `l` behind it

#### Scenario: The scale of the screen

- **WHEN** a field is drawn on a screen of Windows at 100, 150, 200 and 250 percent
- **THEN** its cursor is 1, 1, 2 and 2 pixels wide

### Requirement: The selected part of a text field has the colour of the selection

The selected part of each text field of hanji stands on the colour that the look gives the selection in a terminal. That holds for the two fields of the panel in which a computer is chosen too, whose other colours are mixed from the text and the background.

#### Scenario: A part of the text

- **WHEN** a field holds `12`, and the person presses the left arrow with `shift` at its end
- **THEN** `2` stands on the colour of the selection, and `1` does not

#### Scenario: Each field is shown alike

- **WHEN** the person types `12` and presses `cmd+a` in the field for the name of a tab, and in other cases in the find bar, in the command palette, and in the fields of the panel for the name of an organization and for a code
- **THEN** `12` stands each time on the colour that the look gives the selection

### Requirement: A text field takes back its changes

`cmd+z` in a text field gives back the text, the cursor and the selected part that the field had before its last change, and pressed again those before the change before it, up to the last 50 changes. A paste and a cut are a change each. Letters that are typed one after another are one change, and so are characters and words that are deleted one after another. A move of the cursor and a selection are no change. What is typed or deleted after one of them, or after `cmd+z`, is a change of its own. With no change left `cmd+z` does nothing. A field that opens has none, whatever was written in it before it closed, and neither has the find bar after `cmd+f` in it, which opens it anew.

#### Scenario: A name was written over

- **GIVEN** a tab named `로그인`, whose name is being edited with the whole name selected
- **WHEN** the person types `ab` and presses `cmd+z`
- **THEN** the field holds `로그인` with the whole name selected

#### Scenario: A cut and a paste

- **GIVEN** a field that holds `login` with the whole text selected
- **WHEN** the person presses `cmd+x`, `cmd+v`, `cmd+v`, and three times `cmd+z`
- **THEN** the field holds `login`, then nothing, and then `login` with the whole text selected

#### Scenario: Letters and deletions

- **GIVEN** a field that holds `fix the login` with the cursor at its end
- **WHEN** the person presses Backspace three times, types `og`, and presses `cmd+z` twice
- **THEN** the field holds `fix the lo` after the first `cmd+z` and `fix the login` after the second

#### Scenario: A move between two letters

- **GIVEN** an empty field
- **WHEN** the person types `ab`, presses the left arrow, types `c`, presses `cmd+z`, types `d`, and presses `cmd+z` twice
- **THEN** the field holds `ab` after the first `cmd+z`, `adb` after the letter, and then `ab` and nothing

#### Scenario: A selection between two changes

- **GIVEN** an empty field
- **WHEN** the person types `ab`, presses `cmd+a`, types `c`, presses `home` and Delete, and presses `cmd+z` three times
- **THEN** the field holds `c` after the first `cmd+z`, `ab` with the whole text selected after the second, and nothing after the third

#### Scenario: A deletion after a move

- **GIVEN** a field that holds `login` with the cursor at its end
- **WHEN** the person presses Backspace, `home`, Delete and `cmd+z`
- **THEN** the field holds `logi`

#### Scenario: A deletion after a selection

- **GIVEN** a field that holds `login` with the cursor at its end
- **WHEN** the person presses Backspace, `shift` with `home`, Delete and `cmd+z`
- **THEN** the field holds `logi` with the whole text selected

#### Scenario: A letter after a change that was taken back

- **GIVEN** an empty field
- **WHEN** the person types `ab`, presses Backspace and `cmd+z`, types `c`, and presses `cmd+z`
- **THEN** the field holds `ab`

#### Scenario: Two words are deleted

- **GIVEN** a field that holds `fix the login` with the cursor at its end
- **WHEN** the person presses Backspace with `opt` twice, and `cmd+z`
- **THEN** the field holds `fix the login`

#### Scenario: The find bar is opened anew

- **WHEN** the find bar holds `error`, and the person presses `cmd+f` and `cmd+z`
- **THEN** the field is empty

#### Scenario: Nothing is left to take back

- **WHEN** the person opens the find bar, types `a`, presses `cmd+z` twice and `cmd+x`, and types `b`
- **THEN** the field is empty after each of the three keys, and holds `b` at the end

#### Scenario: The field was closed

- **WHEN** the person renames a tab `로그인` to `결제` with Enter, edits the name again and presses `cmd+z`
- **THEN** the field holds `결제`

#### Scenario: More than 50 changes

- **GIVEN** an empty field of the command palette, and `a` in the clipboard
- **WHEN** the person presses `cmd+v` 51 times, and `cmd+z` 51 times
- **THEN** the field holds `a`

### Requirement: A text field does again what was taken back

`cmd+shift+z` in a text field gives back the text, the cursor and the selected part that the field had when `cmd+z` last took a change back, and pressed again those of the `cmd+z` before it, until nothing is left that was taken back. `cmd+z` takes back again what it did. Once the text changes in another way, nothing is left to do again; a move of the cursor and a selection leave it. What is typed or deleted after `cmd+shift+z` is a change of its own. With nothing to do again the key does nothing. A field that opens has nothing to do again, and neither has the find bar after `cmd+f` in it.

#### Scenario: Two changes are done again

- **GIVEN** a field that holds `login` with the cursor at its end
- **WHEN** the person presses Backspace and `cmd+a`, types `ab`, and presses `cmd+z` twice, `cmd+shift+z` three times and `cmd+z`
- **THEN** the field holds `login` after the second `cmd+z`, then `logi` with the whole text selected, then `ab` after the second and the third `cmd+shift+z`, and then `logi` with the whole text selected

#### Scenario: The text changes in another way

- **GIVEN** a field that holds `login` with the cursor at its end
- **WHEN** the person presses Backspace and `cmd+z`, types `s`, and presses `cmd+shift+z`
- **THEN** the field holds `logins`

#### Scenario: The cursor moves in between

- **GIVEN** a field that holds `login` with the cursor at its end
- **WHEN** the person presses Backspace, `cmd+z`, `home` and `shift` with the right arrow, and `cmd+shift+z`
- **THEN** the field holds `logi` with the cursor at its end and nothing selected

#### Scenario: A letter after a change that was done again

- **GIVEN** an empty field
- **WHEN** the person types `a`, presses `cmd+z` and `cmd+shift+z`, types `b`, and presses `cmd+z`
- **THEN** the field holds `a`

#### Scenario: A deletion after a change that was done again

- **GIVEN** a field that holds `login` with the cursor at its end
- **WHEN** the person presses Backspace, `cmd+z`, `cmd+shift+z`, Backspace, and `cmd+z`
- **THEN** the field holds `logi`

#### Scenario: The field was closed after a change was taken back

- **WHEN** the person edits the name of a tab `로그인`, types `결제` over it, presses `cmd+z` and Enter, edits the name again and presses `cmd+shift+z`
- **THEN** the field holds `로그인`

#### Scenario: The find bar is opened anew after a change was taken back

- **WHEN** the person types `error` into the find bar, and presses `cmd+z`, `cmd+f` and `cmd+shift+z`
- **THEN** the field is empty

### Requirement: What is typed into a text field after a paste comes after it

From the moment in which a person pastes into a text field until the window has told what the clipboard holds, what they type waits: each key, also one that the field does not take, each text, each letter that is being composed, and `복사`, `붙여넣기` and `이모지 및 기호` of the menu. Then each acts in the order in which it was given, as if it had been given after the pasted text stood in the field, also when the person has gone to another app meanwhile. What comes after a key that closes the field goes where the keys go then, and so into a field that this key opened.

An Enter that waited behind a paste does nothing when the paste put no text into the field. Nothing that waited reaches a question of the app, and a key or a text whose turn comes while one stands does nothing. What the person types at a question does not wait: it goes to the question. A click of the mouse does not wait either.

#### Scenario: Letters and keys after a paste

- **GIVEN** each of the five fields in turn, with `1` in it and the cursor at its end
- **WHEN** the person presses `cmd+v`, types `2`, chooses `3` in the list of characters of the system, and presses the left arrow twice and Backspace, and then the window tells that the clipboard holds `ab`
- **THEN** the field holds `1a23` with the cursor behind `a`, and no program got a byte

#### Scenario: Enter right after a paste

- **GIVEN** the name of a tab is being edited and holds `fix ` with the cursor at its end
- **WHEN** the person presses `cmd+v` and Enter, and then the window tells that the clipboard holds `the login`
- **THEN** the field is closed, and the tab is named `fix the login`

#### Scenario: A key that the field does not take

- **GIVEN** the command palette is open over a terminal
- **WHEN** the person presses `cmd+v`, Enter and `cmd+t`, and then the window tells that the clipboard holds the name of a command
- **THEN** no tab was asked for before the window told it, and then that command runs and a new tab is asked for, in this order

#### Scenario: A command is pasted and run, and the person types on

- **GIVEN** the command palette is open over a terminal
- **WHEN** the person presses `cmd+v` and Enter, types `ls` and presses `cmd+v` and Enter, and the window tells for the first paste that the clipboard holds the name of a command, and for the second that it holds ` -la`
- **THEN** that command runs once, and the program of the terminal gets `ls -la` and Enter

#### Scenario: A pasted command opens another field

- **GIVEN** the command palette is open over a terminal
- **WHEN** the person presses `cmd+v` and Enter, types `ab` and presses Enter, and then the window tells that the clipboard holds `탭 이름 바꾸기`
- **THEN** the tab is named `ab`, and the program of the terminal gets no byte

#### Scenario: Two pastes

- **GIVEN** each of the five fields in turn, empty
- **WHEN** the person presses `cmd+v`, types `-`, chooses `붙여넣기` in the menu `편집` and types `+`, and the window tells for the first paste that the clipboard holds `a` and for the second that it holds `b`
- **THEN** the field holds `a-b+`

#### Scenario: A cut between two pastes

- **GIVEN** the find bar is open with `1` and the cursor at its end
- **WHEN** the person presses `cmd+v`, `cmd+a`, `cmd+x` and `cmd+v`, and then the window tells for the first paste that the clipboard holds `a`
- **THEN** the field is empty, the clipboard holds `1a`, and only then does the app ask for the clipboard of the second paste

#### Scenario: The menu after a paste

- **GIVEN** the find bar is open with `1` and the cursor at its end
- **WHEN** the person presses `cmd+v` and `cmd+a` and chooses `복사` and `이모지 및 기호` in the menu `편집`, and then the window tells that the clipboard holds `a`
- **THEN** the clipboard holds `1a`, and the list of characters of the system opens only after the window told it

#### Scenario: The clipboard holds no text for the field

- **GIVEN** the name of a tab is being edited and holds `a` with the cursor at its end, and in another case the command palette is open and empty
- **WHEN** the person presses `cmd+v` and Enter and types `b`, and the window tells that the clipboard holds neither text nor files, in another case that it holds a line end alone, and in a third that it holds more than a paste may hold
- **THEN** the field stays open and holds `ab`, and `b` in the palette, the tab keeps its name, and no command runs

#### Scenario: A syllable is composed after a paste

- **GIVEN** the find bar is open and empty, and the input source is Korean
- **WHEN** the person presses `cmd+v`, `ㅎ` and `ㅏ`, the window tells that the clipboard holds `a`, and the person presses `ㄴ` and an arrow
- **THEN** the field shows `a하` when the window told it, and holds `a한` at the end

#### Scenario: A syllable is composed after a key that closes the field

- **GIVEN** the command palette is open over a terminal, and the input source is Korean
- **WHEN** the person presses `cmd+v`, Enter, `ㅎ` and `ㅏ`, the window tells that the clipboard holds the name of a command, and the person presses `ㄴ` and an arrow
- **THEN** that command runs, and the program of the terminal gets `한`

#### Scenario: A question stands when the clipboard is told

- **GIVEN** the find bar is open with `a` and the cursor at its end, and the person pressed the key of a command that closes a tab whose agent works
- **WHEN** the person presses `cmd+v` and `cmd` with Enter and chooses `c` in the list of characters of the system, then the question whether to close the tab opens, and then the window tells that the clipboard holds `b`
- **THEN** the question stands without an answer, the tab stays, and the field of the find bar holds `ab`

#### Scenario: A key at a question

- **GIVEN** the find bar is open with `a` and the cursor at its end, and the person pressed `cmd+v`
- **WHEN** a question of the app opens, the person presses `n` and Escape, and then the window tells that the clipboard holds `b`
- **THEN** the question was closed by Escape before the window told it, and the find bar is open and holds `ab`

#### Scenario: The person goes to another app before the clipboard is told

- **GIVEN** the name of a tab is being edited and holds `a` with the cursor at its end
- **WHEN** the person presses `cmd+v` and Enter and goes to another app, and then the window tells that the clipboard holds `b`
- **THEN** the tab is named `ab`

#### Scenario: A click before the clipboard is told

- **GIVEN** the command palette is open and empty over a terminal
- **WHEN** the person presses `cmd+v` and Enter and clicks a row of the palette, and then the window tells that the clipboard holds the name of another command
- **THEN** the command of the clicked row runs at the click, and the other does not run

### Requirement: A notice says that the clipboard gave no text

When the window tells for a paste that the clipboard holds neither text nor files, a notice says `클립보드에서 붙여넣을 글을 찾지 못했어요. 글을 복사하고 다시 붙여넣어 주세요`. It does so for a paste into a terminal and for one into a text field, and also where the window could not read the clipboard, as on Windows while another program holds it open. For a paste into a text field it says the same when the first line of the text in the clipboard is empty.

#### Scenario: An image in a terminal

- **WHEN** the clipboard holds an image alone, and the person presses `cmd+v` in a terminal
- **THEN** the notice stands over the window, and the program of the terminal gets nothing

#### Scenario: A command that could not be read

- **GIVEN** the command palette is open and empty, and the clipboard of Windows holds the name of a command
- **WHEN** another program holds the clipboard open for longer than the window tries to read it, and the person presses `Ctrl+V` and Enter in that time
- **THEN** the notice stands over the window, no command runs, and the palette stays open and empty

#### Scenario: A line end alone in a field

- **WHEN** the clipboard holds a line end alone, and the person presses `cmd+v` in the command palette
- **THEN** the notice stands over the window, and the field of the palette stays empty

### Requirement: A paste goes into the text field for which it was asked

A text that the window tells for a paste into a text field goes into that field alone. When the field was closed since, also when it was opened again, the text goes nowhere, and neither does what waited for it. What the person types after the closing goes at once where the keys go then. When the window went to another computer since, the text and what waited go nowhere, also where the field stays open. While the holder is lost, the paste stays.

#### Scenario: Another name is edited by then

- **GIVEN** two tabs, and the name of the first is being edited
- **WHEN** the person presses `cmd+v`, types `b`, clicks into the terminal and edits the name of the second tab, and in another case that of the first again, and then the window tells that the clipboard holds `a`
- **THEN** the field holds the name of that tab, and no program got a byte of `a` or `b`

#### Scenario: The other field of the panel

- **GIVEN** the panel `컴퓨터 선택` shows the field for the name of an organization
- **WHEN** the person presses `cmd+v`, types `b`, goes back by a click and opens the field for a code, and then the window tells that the clipboard holds `a`
- **THEN** the field for a code is empty

#### Scenario: The person types on after a click

- **GIVEN** the command palette is open over a terminal
- **WHEN** the person presses `cmd+v`, types `a`, clicks beside the palette and types `c`, and then the window tells that the clipboard holds `b`
- **THEN** the program of the terminal got `c` before the window told it, and gets nothing of `a` and `b`

#### Scenario: The window goes to another computer

- **GIVEN** the command palette is open, and the window is about to go to another computer
- **WHEN** the person presses `cmd+v` and Enter, the window goes there, and then the window tells that the clipboard holds the name of a command
- **THEN** no command runs, and the field of the palette is empty

#### Scenario: The holder is lost before the clipboard is told

- **GIVEN** the command palette is open
- **WHEN** the person presses `cmd+v` and types `b`, the holder is lost, and then the window tells that the clipboard holds `a`
- **THEN** the field of the palette holds `ab`

### Requirement: The window program of macOS tells where the pointer stands when its window becomes active

When the main window or the quick terminal of macOS becomes active while the pointer stands on its picture, the window program tells the `hanji-app` of that window the place of the pointer within half a second, also when the pointer does not move. The `hanji-app` takes it as a move: it gives the shape and the colour for the pointer, and tells a program in the terminal that asked for all moves. The `hanji-app` that starts as the quick terminal opens is told the place too. While the pointer stands beside the picture, or another window that would take a press lies between the two, a window that becomes active tells no place.

#### Scenario: The quick terminal opens over another app

- **GIVEN** another app that is active, and a pointer that stands still where the quick terminal is going to stand
- **WHEN** the user opens the quick terminal with its key for the first time, and in another case once more after it was hidden
- **THEN** the shape of the mouse is the text shape both times, half a second after the quick terminal became active and its terminal was drawn

#### Scenario: The main window comes forward

- **GIVEN** the pointer on the row of a tab that is not shown, in a main window behind another app, and in another case where that row stands once hanji was started again
- **WHEN** the user brings hanji forward with Command-Tab, and in the other case starts hanji, and does not move the pointer
- **THEN** half a second after the window became active and its picture was drawn, the shape of the mouse is the hand, and the row has its colour for the pointer

#### Scenario: A window becomes active again and again

- **WHEN** the main window, and in another case the quick terminal, becomes active under a pointer that stands still, another window takes the keyboard, and the window becomes active once more
- **THEN** the `hanji-app` of the window is told the place of the pointer once each time, within half a second

#### Scenario: The pointer stands beside the window

- **WHEN** the main window, and in another case the quick terminal, becomes active while the pointer stands on the desktop beside it
- **THEN** its `hanji-app` is told no place of the pointer, and the shape stays the arrow

#### Scenario: Another window covers the row

- **GIVEN** a window that floats over the row of a tab that is not shown, and in another case over the place of the quick terminal, and the pointer on that window
- **WHEN** the user brings hanji forward with Command-Tab, and in the other case opens the quick terminal
- **THEN** the `hanji-app` of the window is told no place of the pointer, and the row has the background that it has without the pointer

#### Scenario: A window that lets presses through lies over the row

- **GIVEN** a window over the row of a tab that is not shown, which lets the presses through to what lies under it, and the pointer on the row
- **WHEN** the user brings hanji forward with Command-Tab
- **THEN** the `hanji-app` is told the place of the pointer, and the row has its colour for the pointer

#### Scenario: A program asked for all moves

- **GIVEN** modes 1003 and 1006 are set in the agent terminal, and the pointer on another cell of it than the one that the program was told last, and in another case on that one, in a main window behind another app
- **WHEN** the user brings hanji forward with Command-Tab
- **THEN** the program gets one report of a move, with the place of that cell, and in the other case none

### Requirement: The window program of macOS tells when the pointer stands on its picture no more

The window program of macOS tells the `hanji-app` of a window that the pointer left when the pointer moves off the picture of the active window, and when the window is not active any more. A place that was told while the window was not active, as by a press of the right button, ends when the window becomes active: the window program tells that the pointer left before it tells anything else of the pointer. So no row and no button has its colour for a pointer that stands elsewhere. One case stays: a pointer that leaves with its first move after the press that made the window active is not told to have left until the window is not active any more.

#### Scenario: The pointer moves off the picture

- **GIVEN** the pointer on the row of a tab that is not shown, in an active main window, after a move on that row
- **WHEN** the pointer moves to the desktop, and in another case the pointer was on the button for a new tab
- **THEN** the `hanji-app` is told that the pointer left, and the row and the button have the background that they have without the pointer

#### Scenario: The pointer leaves a window that is not active

- **GIVEN** the pointer on the row of a tab that is not shown, in an active main window, and in another case on the quick terminal
- **WHEN** another app becomes active, the pointer moves from there to the desktop, and the window becomes active again
- **THEN** the `hanji-app` of the window was told that the pointer left as the other app became active, and the row has the background that it has without the pointer

#### Scenario: The press that brought the window forward was the last of the pointer

- **GIVEN** the main window behind another app, and a press on the row of a tab that is not shown, which brought it forward
- **WHEN** the pointer does not move, the user goes to the other app with Command-Tab, moves the pointer to the desktop, and comes back with Command-Tab
- **THEN** the `hanji-app` was told that the pointer left as the other app became active, and the row has the background that it has without the pointer

#### Scenario: The right button in a window that is not active

- **GIVEN** the main window behind another app, and a press of the right button on the row of a tab that is not shown, which leaves the other app in front
- **WHEN** the pointer moves to the desktop, and the user brings hanji forward with Command-Tab
- **THEN** the `hanji-app` is told that the pointer left and no place after it, and the row has the background that it has without the pointer

#### Scenario: The wheel over a window that is not active

- **GIVEN** the main window behind another app, and a turn of the wheel over the row of a tab that is not shown, which leaves the other app in front
- **WHEN** the pointer moves to the desktop, and the user brings hanji forward with Command-Tab
- **THEN** the `hanji-app` is told that the pointer left and no place after it, and the row has the background that it has without the pointer

#### Scenario: The pointer stays where the right button was pressed

- **GIVEN** the main window behind another app, and a press of the right button on the row of a tab that is not shown, which leaves the other app in front
- **WHEN** the user brings hanji forward with Command-Tab and does not move the pointer
- **THEN** the `hanji-app` is told that the pointer left and then its place, and the row has its colour for the pointer

#### Scenario: The first move after the press that brought the window forward leads out of it

- **GIVEN** the main window behind another app, and a press on the row of a tab that is not shown, which brought it forward
- **WHEN** the next move of the pointer is on the desktop, and then another app becomes active
- **THEN** the `hanji-app` is told nothing at the move, and that the pointer left as the other app becomes active
