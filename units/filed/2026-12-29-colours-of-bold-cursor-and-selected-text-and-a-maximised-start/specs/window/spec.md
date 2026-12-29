# window

## ADDED Requirements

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

## MODIFIED Requirements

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

### Requirement: The cursor covers both cells of a wide character

A cursor on a wide character is as wide as its two cells, and the character can be read in it while the description gives no colour for the character under the cursor. A bar, which has no width of a cell, stands at the left edge of the first of them.

#### Scenario: The cursor on a syllable

- **WHEN** a block cursor stands on `한`
- **THEN** it covers two cells, and `한` can be read in it

#### Scenario: The other shapes on a syllable

- **WHEN** an underline, an outline and a bar stand on `한` in turn
- **THEN** the underline and the outline are as wide as its two cells, and the bar stands at the left edge of the first
- **AND** `한` can be read with each of them

