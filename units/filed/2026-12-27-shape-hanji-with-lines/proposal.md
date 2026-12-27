# Shape hanji with lines

## Why

A person shapes hanji with Scheme files. For the three things that people change most in a terminal, that costs more than it has to:

- The colours and the sizes of the window are tokens of the default configuration, and a file of the person cannot reach them. To change the colour of the shown tab, a person copies five files of the default configuration, 356 lines, and changes one value. A run of `hanji check` and `hanji draw` at the commit `f8ab5ee` showed it: a definition of the colours in one line passes the check and changes nothing, and so does a copy of `tokens.scm` alone, and neither says a word.
- One fault keeps every change out. A `)` that is lost in the last form leaves the size, the keys and the colours of the forms above it unapplied.
- A person who has never written a Lisp writes `(set-options! :font-size 15)` to make the letters larger. In a survey of users of terminals of 2023, 86 % had changed colours or a theme and 70 % the font ([State of the CLI 2023](https://www.warp.dev/state-of-the-cli-2023), by a maker of a terminal, answered mostly by its own users). Each of these is one value.

A shell is shaped by a file of lines, in which one line sets one thing and a wrong line costs that line.

## What Changes

- **A file of lines.** `~/.config/hanji/hanjirc` holds one thing a line. The app reads it with the Scheme files, and a saved file is in force within 2 seconds, as a saved Scheme file is.

  ```
  # my terminal
  set font-size 15
  set font-families Hack "Apple SD Gothic Neo"
  set color-background-shown #d2e3ff #24344f
  set size-row 54
  set terminal-background #fffdf7 #1f1c17
  bind cmd+k new-tab
  unbind cmd+o
  look paper
  ```

- **`set`** gives a value to an option, to a token of the window or to a colour of the terminals. The names are those that exist: an option without its colon, and a token as `tokens.scm` writes it. A colour of the window or of the terminals takes one value for both appearances, or two, for the light one and the dark one.
- **`bind`** and **`unbind`** do what `bind-key` and `unbind-key` do, for a command of the default configuration or of the Scheme files.
- **`look`** names a file of `~/.config/hanji/looks/`, which holds `set` lines for tokens and for colours of the terminals and nothing else. A person passes such a file on to another, who puts it into that folder and writes one line. A line of the file of lines stands over the same line of the look.
- **A line that cannot be applied is left out, and the others are applied.** A notice gives the count of such lines and the place of the first with the nearest name, and the log and `hanji check` give each.
- **`hanji lines`** prints each line that can be written, with the value of the default configuration.
- **`hanji check`** reads the file of lines and the look, prints each line that would be left out, and then ends with 1.
- The settings show an option that a line sets with `hanjirc에서 정한 값이에요`, and the guide for an agent in the folder names `hanjirc` as the place of a value, a colour, a size and a key.

## What it costs

- hanji is shaped by two kinds of text. A value, a colour, a size and a key can be written in either, and a person who reads a configuration of another has to know both.
- A thing is set once. A line that sets what a Scheme file or the settings set already is left out and told, and the person takes one of the two away.
- The Scheme files stay whole or not at all. While `init.scm` fails, a saved line does not come into force either, and neither does one whose value makes a part of the person fail.
- A token changes the nodes of the default configuration. A part that a person wrote keeps the values that it gives its nodes, and a token that it does not read changes nothing there, without a word.
- A note stands on a line of its own, because a colour starts with `#`.
- A look cannot set a font, a key or a command. A person who passes those on passes on a file of lines.
- The start command that hanji ships for Claude Code has no name in a line. `hanji lines` prints its words, and a line that holds them stays with those words when a later version ships others.
- The readers of the lines and their tests are kept beside those of the Lisp from now on.

## What stays out

- A change of the Lisp: no form, no name and no rule of it changes, and no one-line form for a token is added to it.
- A condition, a function or a block in the file of lines. Those are written in Scheme.
- The button `열기` of the settings and the item `설정 파일 열기` of the menu go on opening `init.scm`. hanji makes no file of lines for a person.
- Looks that hanji ships, a list of looks to choose from, and a look for each appearance by its name.
- A command that is typed in a terminal and changes the running app. No program in a terminal evaluates anything in the app, as the spec `lisp` says.
- A row for a token or for a colour in the settings.

## Capabilities

### New Capabilities

- `lines`: how a line is written, what `set`, `bind`, `unbind` and `look` do, what a look may hold, what happens to a line that cannot be applied, how it is told, and `hanji lines`.

### Modified Capabilities

- `lisp`: the files that the configuration is read from, and what `hanji check` reads, prints and ends with.
- `settings`: what the guide for an agent says, and that a guide of an earlier version that nobody changed is written anew.

## Impact

- `crates/hanji-configuration`: the reading of a text into lines, the settings and keys of the lines, their join with what the Scheme files set, and the tokens of the default configuration with the values of the lines.
- `crates/hanji-app`: the watching and the copy of the two new kinds of file, the notice, the lines of the log, the command `lines`, the output of `check`, and the text of the guide.
- `configuration/`: no file changes. The checks of the tokens read the default configuration as before.
- `swift/hanji`, `crates/hanji-holder`, `crates/hanji-protocol`, `relay/` and `web/`: nothing changes. The protocol and the version of the programs stay.
- `README.md`: how hanji is shaped with lines.
- A configuration of a person without a file of lines behaves as before.
