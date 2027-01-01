# Design

## When the window asks

The option `:new-tab-folder` is the one record of the choice. The window asks while no file of the folder of the configuration sets it, and `시작` writes it into `settings.scm` through the way of `save-option`. So no second record can say something else, a folder that was chosen in the settings before counts, and taking the line out of `settings.scm` brings the question back at the next start.

`Layers` of `crates/hanji-configuration` answers whether a file sets an option, `settings.scm` and the file of lines among them. Today `file_of_the_person_that_sets` leaves `settings.scm` out, because the settings ask another thing.

The session keeps one thing of its own, whether this run still asks. It does from the start, and stops for good when a folder is chosen, when the files fail to load at the start and the default configuration stands in their place, when the folder of `시작` could not be kept, and when the person opened a tab in another way, so that the window shows it. The first tab that the app opens by itself while `기본 설정 사용` is on is none of these: the app keeps apart which of the two it asked the holder for, so the question comes back when that item is taken away. Without this one thing, a line that is taken out of `settings.scm` while a person works would cover the terminals. One function tells whether the window still has to ask: in the main window, for this computer, without `기본 설정 사용`. `start_what_is_due` of `crates/hanji-app/src/session/showing.rs`, which opens the first tab and starts the agents, does nothing while it has to. A second function tells whether the first start stands: the window has to ask, neither the settings nor the panel is open, and no text of a lost holder is there.

The first start stands from the first frame, before the holder answered, so a list without a tab is not seen for a moment before it.

## How it is drawn

`:first-start` is a sixth part, beside `:settings`. Its function takes the view and a list of the folders that are offered. It stands over the whole picture, in the way in which `put_over_the_window` of `session/laying_out.rs` places the settings over the terminals. A person can write it anew as each other part.

Which folder is the chosen one is held by two values of the default configuration, `chosen-start-folder` and `added-start-folder`, as `define-value` makes them: the folder that was pressed or chosen in the panel, and the folder of the panel that was not among the offered ones. Both are `#f` at the start, and the first of the list is then the chosen one. The app knows neither.

`시작` runs the command `start-in-chosen-folder` of the default configuration, which calls `(start-in folder)`. Enter runs the same command by its name, as the items of the menu `탭` run theirs. `start-in` keeps the folder. When that is refused it closes the first start for this run of the app and opens the first tab there. When it is kept, nothing more is needed: the saved value comes into force, the first start is no longer due, and the first tab opens in the folder of the configuration.

## What differs from the approved drawing

| In the drawing | In hanji | Reason |
| --- | --- | --- |
| `✓` has the colour of the accent | It has that of the name beside it | The accent that is light enough for a line has 4.43 against the surface in the dark appearance, and a sign is read as a text, which needs 4.5 |
| The name of the chosen folder has the weight of the others | It is bold | The marked row of a tab tells itself in the same way |
| The line around the chosen folder is 1.5 points wide | It is 1 point wide | A line of a node is one point |
| The menu `▾` is drawn by the page, with its own corners and shadow | It is the menu of the system | Each menu of hanji is |
| A line of the title is 1.3 times as high as its letters | It has the height that the font gives | A text of a node has no height of its own |
| The rows of the tabs, their colours under the pointer and the colour of the marked row | They stay as they are | The unit keeps them, as the table of the decisions says |

## The list

From the top: the line `새 탭` with its key and, at its right, the button `▾`; the rows of the tabs, which scroll; the line `설정` with its key. The line is a component of its own, `목록의 단추`: a sign of the width of a mark, the words, and the key at the right edge.

The key comes from `(key-of 'new-tab)`. It is the key that the menu bar shows for the command, so a person who binds another one sees it in both places. `shown_key_of` of `crates/hanji-app/src/menus.rs` and the text of a key of `crates/hanji-window/src/menus_of_the_app.rs` move into `crates/hanji-configuration`, which the menu bar, the menus of Windows and `key-of` then share. No binding names the settings: `cmd+,` is a key of the menu. `key-of` gives that key for `open-settings` as long as the configuration does not take it.

The view gets `:settings`, which is `#t` while the settings stand open. The list marks `설정` then, and no tab, and the tab bar marks no tab.

## What the nodes get

| Added | For | Not chosen |
| --- | --- | --- |
| `(at-most n)` as a width: the width of the room, and at most `n` points | The column of the first start in the middle of a wide window and whole in a narrow one | A property `:max-width`: a node would have two widths, and the order of the two would have to be told |
| `:text-align :end` | The key at the right edge of its line | A width for the key: it differs between macOS and Windows and with the key that a person binds |
| `(list :title "…")` as an entry of `show-menu` | The menu says what its items do | An item without a command: it would look as if it could be chosen |

The title is `NSMenuItem.sectionHeader(title:)` on macOS, which 14 has, the oldest version that hanji runs on. On Windows it is a grey item that cannot be chosen.

## The colours

The contrast of each pair was computed as WCAG 2 defines it.

| Token | Light | Dark | Contrast |
| --- | --- | --- | --- |
| `color-background-accent` | `#2f6bdb` | `#3369cf` | white on it 4.95 and 5.17 |
| `color-background-accent-hover` | `#2258c4` | `#2b59b0` | against the accent 1.30 and 1.29, white on it 6.44 and 6.65 |
| `color-background-accent-pressed` | `#1a47a1` | `#224a95` | against the one before 1.33 and 1.27, white on it 8.54 and 8.46 |
| `color-text-on-accent` | `#ffffff` | `#ffffff` | |
| `color-border-accent` | `#2f6bdb` | `#5b8def` | against `color-background-raised` 4.78 and 4.43 |

The drawing has `#3a72de` for the accent in the dark appearance, on which white has 4.52. The darker one leaves room for a text that is drawn thin. The line around the chosen folder is lighter than the button in the dark appearance, where the accent of the button has 2.77 against the surface.

The button takes its own colours for the pointer and for a press, because the grey ones would take the accent away under the pointer.

The sizes that come: `text-title` 24, `text-body` 14, `size-start` 440, `size-line` 32, `size-folder` 56, `size-main-button` 40, `spacing-page` 24 and `spacing-folder` 16.

## Decisions

| Decision | Reason | Not chosen |
| --- | --- | --- |
| Also a person who has tabs is asked, once | New tabs open in the home folder for them too, which is what this unit ends | Asking only without a tab: who used hanji before would never be asked |
| The list offers used folders and the home folder | Each of them is known without looking at the disk | Looking for folders with a `.git`: macOS asks the person about each protected folder that is looked into |
| The first of the list is chosen from the start | `시작` and Enter always do something, and a button that is off needs a reason beside it | No chosen one: one press more for each person |
| No first start while the files of the person fail to load | The file that fails can hold the folder, and a choice then sets it twice | Asking all the same |
| No key moves the choice | The list holds four folders at most, and the other way is a press | The arrows: the part would need a focus, which no part of hanji has |
| The colours for the pointer and for the marked row stay | Those of the drawing are close to the ones that were hardly seen | The values of the drawing, `#ebebee` beside `#f4f4f6` |
| `시작` of a folder that is gone is told over the window without a tab | The spec `tabs` tells it there for each first tab | Looking at the folder before: it can go between the look and the start |

## Tests

The tests that start the app without a configuration expect a tab at once. Their folder of the configuration gets the folder that they use today, `~/`, in the file that they write already or in a `settings.scm`. The tests of this unit start without it. On Windows one test starts the app without it, answers with Enter and starts the app once more.

## The questions of the design levels

| Level | Question | Answer | Its check |
| --- | --- | --- | --- |
| Screen | Do the current state and the available actions match? | The first start shows what `시작` will take, and no list under it that could be pressed | `first-start`: "hanji is started for the first time", "Another folder is pressed" |
| Screen | Does a change of state move only what the user asked to move? | The choice changes a line and a sign, and no row moves. A folder of the panel comes over the others | `components`: "The chosen folder and another one" |
| Screen | Do screen transitions hand over input correctly? | After `시작` the terminal has the keyboard, and under the first start no key reaches a program | `first-start`: "The first folder is taken with Enter"; `window`: "Keys under the first start" |
| Layout | Does each region keep its size? | The list stays 240 wide and its rows 46 high. The column is 440 wide at most and scrolls in a low window | `components`: "The first start in a small window" |
| Content | Has one thing one name on each screen? | The folder in which a tab opens is `폴더` on the first start, in the menu and in the settings. `시작` is the act of the button and of the title | none |
| Catalogue | Does each component name its states and tokens? | Four entries and a part come, each with its states | `catalog` |

## Scenario review

58 requirements with 312 scenarios were searched. The run returned 207 clauses, 57 of them not shown or shown in part, and 10 behaviors.

The rows of the folders were changed after that, to stand as in the drawing. 3 requirements of `components` were searched again: the row of a folder, the row of other folders and the first start. The run returned 42 clauses, 13 of them shown in part, and 3 behaviors.

Ended: 2027-01-01T01:51:00Z

Ended: 2027-01-01T02:26:30Z

Cut:

- `first-start`, "The window asks for the folder while none is chosen": split. That nothing is started is a behaviour of its own, "Nothing is started while the window asks", with a scenario for agents that are off and one for an agent that runs.
- `first-start`, "The window asks at a start of the app alone": written. Without it a folder that is taken out of the files would cover the terminals while a person works.
- `first-start`, "The settings and the panel of the computers go before the first start": the scenario for the panel written, because only the settings had one.
- `first-start`, "The first start offers the folders used before and the home folder": reworded. The place of a home folder that was used before was open. How a folder is named stands in `tabs` and `components` and was taken out here.
- `first-start`, "Another folder is chosen in the folder panel": the scenario "Another folder is pressed after the panel" written for what happens to a folder that the panel added.
- `first-start`, "A folder that cannot be kept is used and told": "or may not be read" taken out, because such a file fails to load and the window then does not ask.
- `components`, "The row of other folders opens the folder panel": written. The way to a folder that is not offered was a line of the list, whose words started at another place than the names of the folders.
- `components`, "The row of a folder shows its name, its path and whether it is the chosen one": reworded. Its names start 16 points from the edge, and not 8.

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| `first-start`: no first tab opens, also while the panel of the computers stands in the place of the first start | "hanji opens no first tab …", now also "while the settings or the panel of the computers stand in its place" | "A holder without a tab" |
| `first-start`: a file that sets the folder while the window asks | "It goes when a folder is chosen, in whichever way." | "A file sets the folder while the window asks" |
| `first-start`: the first start covers a tab that the person opened from the settings or from the menu `hanji` | "The same holds once the person opened a tab in another way, so that the window shows that tab." | "A tab is opened in another way" |
| `first-start`: it comes back when `기본 설정 사용` is taken away | | "The default configuration is taken away" |
| `first-start`: a folder in which hanji opened a tab on this computer | | "Four folders were used before" |
| `first-start`: the text of the folder panel | | "A folder that was not offered" |
| `first-start`: Enter without another key | | "The first folder is taken with Enter" |
| `components`: what `설정이 열림`, the rows of a folder and `낮은 창` share with other examples | | "The examples that share what they hold" |
| `components`: the main button stands on the panel | | "An example without a background of its own stands on the panel" |
| `components`: the signs `+` and `⚙︎` of the two lines | | "A list with two tabs" |
| `components`: the tab bar marks a tab while the settings are open | "also for that tab while the settings stand in the place of the terminals" | "The settings are open" under the tab bar |
| `components`: the sides from `size-line`, `size-folder`, `size-main-button` and `size-start` | | "Other sizes of the lines and of the first start" |
| `components`: the sign, the weight and the places in the line of the list | | "The line of a new tab" |
| `components`: the corners, the sign and the backgrounds of the small button | | "The button for another folder" |
| `components`: the corners, the places, the texts and the line of the row of a folder, and the name of the home folder | | "The chosen folder and another one", "The places and the texts of the row", "The home folder", "A path that does not fit" |
| `components`: the texts, the distances and the last line of the first start | | "The texts and the distances of the first start" |
| `components`: the look of a folder that is not chosen, and the four sides of the line | | "A folder that is not chosen in the light appearance", "The chosen folder and another one" |
| `components`: the dark look of the row of other folders and of the first start, its words and more than two folders | | "The row under the folders in the dark appearance", "Four folders in the dark appearance", "The texts and the distances of the first start" |
| `components`: the title stands in the middle of the column | "Each line of the title and the sentence start at the left edge of the column." | "The texts and the distances of the first start" |
| `components`: the last folder is the chosen one | "The first of them is the chosen one until the person chooses another", in `first-start` | "Four folders in the dark appearance" |
| `tabs`: the folder `/` has a row without a name | "the whole path when it has no part" | "The folder that holds all others" |
| `design-tokens`: no rounding, a low ratio to the panel, and one in the light appearance | | "A line that misses the ratio by less than rounding shows" |
| `lisp`: the check before a configuration builds `:first-start` with the home folder alone | | "A first start that would fail with more folders" |
| `lisp`: the function takes the view | | "The list of the folders" |
| `lisp`: the first start stays away after a refusal | | "The folder cannot be kept" |
| `lisp`: a command given without a value | | "A key that gives its command a value" |
| `window`: the title as that of a section on macOS and grey on Windows | | "A menu with a title" |
| `window`: a notice, the title bar and the tab bar under the first start | | "A notice and the title bar over the first start", "A click where a row was" |
| `window`: `cmd+v` and `cmd+f` reach a terminal under the first start | "While the settings are open or the first start stands, an item that sends something to a terminal or reads from one … does nothing." | "Copying, pasting and finding under the first start" |
| `window`: the two items of the menu `탭` that were on with a closed window | "and none when the first start stood in it" | "The first start stands" |

Asked:

- none. What a person meets seldom was settled here, and the report of the unit names it: a new tab after a folder that could not be kept opens in the folder of the configuration ("The folder of the configuration cannot be written"); `시작` with a folder that is gone and tabs in the holder says nothing before the next new tab ("The folder was deleted and the holder has tabs"); a notice covers `시작` in a low window until it is clicked away ("A notice over the first start in a low window"); and a tab that the person opens in another way ends the question for this run.

Dropped:

- `first-start`, Enter with another key, is shown in `window` too: "Return under the first start".
- `tabs`, the words that `▾` is read by: "The second button" of `components`.
- `components`, no row is the shown one while the settings are open: "The settings are open" under the agent list, and that of `tabs`.
- `components`, the colour of the main button under the pointer: "The button `시작`".
- `components`, the background of the small button while it is pressed: "The targets as committed".
- `components`, the padding of the small button and of the main button, and that a screen holds one main button at most: taken out of the requirements. The words of both are centred, so the padding changes nothing that is seen, and no check reads a screen.
- `lisp`, `define-part` takes `:first-start`, its second argument, and that the app places it: "The user writes a first start" and "The list of the folders".
- `lisp`, a title cannot be chosen: "A menu with a title" of `window`.
- `design-tokens`, "A token is written once, in `tokens.scm`": taken out of the delta, because nothing of it changes.

Not searched: the scenarios and the sentences that the table and the list above name, and what came with the build: the delta of `lines`, nine requirements of `catalog`, `hanji write-default` of `lisp` and the box of a notice of `window`. They held what this unit makes untrue: the counts of the tokens, of the entries, of their examples and of the parts, the numbers of entries that are there now, which entries name a token, and the buttons that stood under the list. Their rules are as they were, but for the new part among those that an entry names.
