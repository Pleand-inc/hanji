# Colours of bold, cursor and selected text, and a maximised start

## Why

A person who comes to hanji from another terminal brings a file of settings. Five things that such a file can hold have no place in hanji:

- a colour for bold text,
- bold text in the bright one of its named colour,
- a colour for the character under the cursor,
- a colour for selected text,
- a window that starts maximised.

The first four decide whether a person can read their own colours. A dark selection under dark text cannot be read, and hanji lets a person set the selection without the text on it. Without the last, a person who works in a window as large as the screen makes it so by hand after each start.

## What Changes

- **Three colours of the terminals are new**: `terminal-bold`, `terminal-cursor-text` and `terminal-selection-text` in a line, and `:bold`, `:cursor-text` and `:selection-text` in `:light-colors` and `:dark-colors`. Each takes one colour or two in a line, as the other colours of the terminals do. Without them the terminals are drawn as before.
- **`off` in a line, and `#f` in Scheme, says that there is no such colour.** A person can take away the colour that a look sets, and `hanji lines` prints the three with `off`.
- **The option `bright-bold` is new**, off by default. While it is on, bold text in one of the named colours 0 to 7 is drawn in the named colour 8 places after it.
- **The option `start-maximised` is new**, off by default. While it is on, the window fills its screen from the first moment that it is seen: zoomed on macOS and not in the full screen mode, and maximised on Windows.
- **The settings get two rows**, `시작할 때 최대화` and `굵은 글자 밝게`, each with `켬` and `끔`. The colours stay in a file, as the others do.
- **The window is shown once `hanji-app` has read the configuration**, and no longer before that, because the configuration says how it opens.

Each of these holds on macOS on both processors and on Windows.

## What it costs

- The window of every person is seen later by the time that `hanji-app` takes to start and to read the configuration, also with the option off.
- A person can choose a colour for the character under the cursor or for selected text that cannot be read on the cursor or on the selection. The menu item `기본 설정 사용` is the way out, as for each configuration.
- A look can hold the three colours and not `bright-bold`, because a look sets colours and sizes and no option.
- A look that holds one of the three colours has a line left out in an earlier version of hanji, which tells it in its notice.

## What stays out

- A size or a place of the window that is kept from one run to the next.
- A start in the full screen mode of macOS.
- An answer to a program that asks for one of the three colours. A program that asks for the colour of the text gets that of the default text, as before.
- A row for a colour in the settings.
- The colours of what is drawn outside the terminals, such as the agent list. Those are the tokens.

## Capabilities

### Modified Capabilities

- `lines`: the two options, the three colours, `off`, and what `hanji lines` prints.
- `lisp`: the two options, the three entries of the tables of the colours, and `#f` for them.
- `window`: how bold text, the character under the cursor and selected text get their colours, and how the window opens on macOS.
- `windows`: how the window opens on Windows, and the rows of the settings there.
- `settings`: the two rows.
- `components`: the count of the rows in the examples and in the settings.

## Impact

- `crates/hanji-configuration`: the options and the colours, their lines, and one order to the window program that opens the window.
- `crates/hanji-app`: the drawing of a cell and of the letter in a block cursor, and the moment at which the window is ordered to open.
- `swift/hanji` and `crates/hanji-window`: the window is shown on that order, and no longer before the app is started.
- `configuration/`: the default values, the two rows of the settings, and the values of their examples.
- `catalog/catalog.json`, `crates/hanji-engine`, `crates/hanji-holder`, `crates/hanji-protocol`, `relay/` and `web/`: nothing changes.
- A configuration of a person that sets none of the five is drawn as before.
