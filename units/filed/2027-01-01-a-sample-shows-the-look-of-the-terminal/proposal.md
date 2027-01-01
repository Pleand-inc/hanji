# A sample shows the look of the terminal

## Why

The group `모양` of the settings changes the font, the size of the text, the opacity, the cursor and the bold letters of the terminals. The terminals are covered while the settings are open, so a person chooses a value, closes the settings, looks, and opens them again for the next try.

A sample of the terminal over these settings shows what each choice does where it is made.

## What changes

- Between the title `모양` and its rows stands a box 104 points high that shows a few lines of a terminal: a command, its result with a bold green word, Korean letters, Latin letters and digits, and a prompt with a cursor.
- The app draws the sample with what is in force, as it draws a terminal: the fonts, the size, the colours, the opacity, the shape of the cursor, its blinking and the bright bold letters. A choice is seen in it at once.
- The blue of the main button stands behind the sample, so that a lighter background is told from a full one.
- The language of the configuration gets the place `(terminal-sample property ...)`. A person who wrote the part `:settings` of their own can put it there, and need not.
- A cursor that blinks starts to blink anew when a configuration comes into force and when the settings open, so that the sample shows the choice `커서 깜빡임` also after a while without a key.

## What stays

- The rows of the settings, their order and their words.
- What a terminal shows.

## Limits

- The sample shows the values that are in force, and not those of a font or a size that is only looked at in a list.
- Its text is fixed. It shows no program of the person and no output of theirs.
- At a large size the sample shows fewer lines, and at 72 points only the prompt with the cursor. It does not grow.
- A person whose terminals have the blue of the main button as their background sees no difference between a lighter one and a full one.
- The sample does not show the margin of the terminals, `window-padding-x`, for which the settings have no row.
- `hanji draw` shows the sample as an empty box in the background of the terminal, as it shows the terminals of a window.
- No key moves through the rows. It comes in a unit of its own.

## Capabilities

- `settings`: what the sample shows, and when.
- `lisp`: the place `terminal-sample`, where it may stand, and what it takes.
- `components`: the sample in the group `모양`, its look and its example.
- `design-tokens`, `lines`: two sizes are new, and the counts that they change.
- `catalog`: the entry of the sample, and the counts that it changes.
- `window`: what starts the blinking of a cursor anew.
