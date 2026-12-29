# Design

## Context

Four programs make up hanji. `hanji` (Swift) has the window, draws and takes input. `hanji-app` (Rust) decides: it holds the configuration, lays out the nodes and talks to the holder. The two exchange orders and what was told over a pipe. `hanji-holder` runs the terminals, and `hanji-enclave` reaches the keys.

What the parts of this unit stand on:

- The default configuration (`configuration/`) draws the window from tokens and components. The part `:window` places the agent list and the terminals. The catalogue (`catalog/catalog.json`) holds an entry for each component.
- A viewer reads the history of a terminal by rows, up to 1,000 a request, with the message that the spec `holder` describes. The alternate screen has no rows with numbers.
- When a row begins to ask for the person, `announcing.rs` of `hanji-app` gives VoiceOver a sentence, and gives none for the tabs that are there at the start.
- The app keeps the tab that it showed last in the file `shown-tab`, which it writes beside the old one and renames.
- An option that is set in two files is an error of the kind `duplicate`, and the configuration does not come into force. A run of `hanji check` on 2026-12-24 showed this: a value in `settings.scm` alone, which `init.scm` loads, passes, and the same option in both files fails with both places.
- `installation.rs::load` and `link.rs::advance_the_try` bring the newer holder only when the version of the app is newer than that of the holder, compared by its three numbers. The protocol went from version 1 to 2 in the commit `97aaf84`, and the version of the programs stayed 0.1.0.

## Decisions

### A second button opens a menu of folders

Beside `새 탭` stands `열기`, and `cmd+o` does the same. Both open a menu of macOS with the folders used before and `폴더 고르기…`.

Reason: `새 탭` keeps its one press for the usual folder. The folder of today's work is mostly one of the last ones, so it is one press further, and any other is reached through the panel that each app of macOS uses.

Rejected: a menu on `새 탭` itself, which makes each new tab a press longer. A press that is held, which nothing on the screen tells of. A list of folders drawn in the window, which is a component more for what macOS draws already.

### The app keeps 10 folders, in a file of its own

The file `folders` lies beside `shown-tab` and is written in the same way. It holds each folder in which this app opened a tab of this computer, once, the last one first.

Reason: 10 rows are read at a glance, and the 11th is as quickly found in the panel. The file is the memory of the app and not a wish of the person, so it does not belong into the configuration.

Rejected: the folders of the open tabs alone, which forget a repository when its tab is closed. The holder as the keeper: the folders of another computer cannot be chosen in the panel of this one. The recent documents of macOS, which other apps show too.

A folder that is gone leaves the list at the first try. Reason: reading each folder before the menu opens could wait for a network volume.

### Finding is done in the app, with the rows that the holder gives already

`hanji-app` asks for the history in pieces of 1,000 rows, the newest first, looks through each and keeps the places of the matches alone.

Reason: no message changes, so the protocol stays at version 2 and a holder that runs needs no change. The memory of the app stays bounded by two pieces.

Rejected: a message by which the holder searches. It is less to send, but it is a version of the protocol, a second place that has to know what a match is, and work in the program on which every agent depends.

Cost: a history is sent once for each text that is typed. A change of the text drops the search before it. The rows of the shown terminal are read, so nothing is read for a tab that is not shown.

### A match is the text itself, whatever its case

Reason: a person looks for what they remember, and that is seldom the case of a letter. A name in decomposed Hangul, as macOS gives file names, looks the same as a composed one, so it is the same here.

Rejected: a regular expression, because `a.c` and `(x)` are typed for what they are. A switch for the case, or a rule that a capital turns it on: one more thing to know for a rare need.

The whole kept history is searched, because a person who scrolls can reach all of it. At most 10,000 matches are counted: a letter that stands everywhere would else keep a place for each cell, and no one goes through more.

### The newest match comes first

Enter goes to the older one and Shift with Enter to the newer one, and both go around at the ends.

Reason: the end of the output is where the person is, and what they look for was mostly just written.

Rejected: buttons for the two steps. The person has the hands at the field, and a button would need its place and its words in a line that covers the terminal.

### The find line lies over the terminal and tells no new room

Reason: a new room makes an agent draw its whole screen again, and gives the rows other numbers, so the matches would move while they are read. When the current match is in the first rows and cannot be scrolled from under the line, the line goes to the lower edge.

Rejected: a line above the terminal, which takes a row from the program. A small box in a corner, which covers the end of a row, where the text of a long line stands.

The current match has the colour of a selection of the terminal and each match a line under it. Reason: both exist in every colour scheme of a person, and the underline tells a match without a colour. It is no selection, so nothing is copied.

### New output leaves the count and the view until the next step

A mark stands only where the text of its match still stands, and text that was written since the count gets none.

Reason: an agent that writes on would move the count and the view under the eyes of the person. The next step takes it in. A mark on text that is no match any more would say something untrue, and a mark on new text would not agree with the count beside it.

### The states that ask in the list also call outside

`blocked` of each kind, `error`, and `done` that was not seen. It is the table of the spec `tabs`, and the same moment at which VoiceOver is told.

Reason: one rule for the mark, the voice and the notification, so that they never disagree. The three states are those in which the agent does nothing more without the person.

Rejected: `idle`, which each agent has after its start. Waiting alone: a person who went away wants to know as well that the work is done. A switch for each state: three more rows in the settings for what one row does.

### A tab calls also while hanji is in front with another tab

The rule is whether the person looks at that tab, and not whether the app is in front.

Reason: a person who works with one agent does not watch the list. Apple's page on notifications in its Human Interface Guidelines (`developer.apple.com/design/human-interface-guidelines/notifications`) asks an app in front to tell such news in a discoverable way that does not distract. The notification has no sound and moves nothing in the window, and the option turns it off.

Rejected: the mark in the list alone while the app is in front. It is there already, and it is what the person did not see.

### One notification for a tab, taken away with its call

The title is the name of the tab, the subtitle the place text, and the text the words of the state, such as `허락 필요`. No sound is played.

Reason: the same page asks for no second notification about one thing, for no name of the app and for nothing that a person would not want seen. The three texts are those of the row. A notification that is left after the tab was looked at would tell what is no longer so. A new request with the identifier of a delivered notification takes its place (`developer.apple.com/documentation/usernotifications/unnotificationrequest/init(identifier:content:trigger:)`), and delivered ones are removed by their identifiers (`developer.apple.com/documentation/usernotifications/unusernotificationcenter/removedeliverednotifications(withidentifiers:)`).

Rejected: the message of the agent as the text. It can hold a command or a path, and a notification is shown on a locked screen. Buttons in the notification that answer the agent: an answer that is given without the question on the screen.

### The mark in the Dock is the count of the tabs that call

It is drawn with the badge of the tile (`developer.apple.com/documentation/appkit/nsdocktile/badgelabel`). Reason: the number says whether one tab waits or five, and it goes to nothing when the person looked at them.

Rejected: an icon that jumps. It moves until the person acts, for something that can wait. A count of all tabs that ask in the list: a tab that is `blocked` and was looked at would keep the mark for hours.

### macOS is asked at the first call

The page `developer.apple.com/documentation/usernotifications/asking-permission-to-use-notifications` says that the first request for the permission asks the person, that later ones do not, that the request belongs into a context that helps the person understand it, and that an app checks what is allowed before each notification, because a person can change it at any time.

Decided: the permission for alerts and for marks is asked for when a tab calls for the first time. The notification of that call is given after a yes, if the tab still calls. After a refusal the row `알림` of the settings shows `시스템 설정의 알림에서 hanji를 켜 주세요`, and the window says nothing else. While the person has not answered, the row shows no sentence, and the app asks again at the first call after its next start.

Reason: at that moment there is a tab that shows what the permission is for.

Rejected: asking at the start, before the person knows why. A provisional permission, which that page describes: such notifications go into the Notification Center without a banner, a sound or a mark, so nobody would be called. A notice in the window after a refusal: the person has just decided it.

The object that takes the click on a notification is set before the app has finished launching, because the page `developer.apple.com/documentation/usernotifications/unusernotificationcenterdelegate` says that a click may be missed else. The app gives macOS the answer to show a notification while it is in front, since without that nothing is shown (`…/usernotificationcenter(_:willpresent:withcompletionhandler:)`).

### One option turns the calling off

`:notifications` is `#t` or `#f`, and turns off the notification and the mark together. Reason: they are one call, told in two places. Who wants one of the two alone turns the other off in the System Settings.

### The settings are a part of the window, in the place of the terminals

Reason: they are drawn from the tokens and components of hanji, so they look like the rest, are checked by the same checks and can be replaced by the configuration. The agent list stays beside them, so a tab that begins to wait is seen.

Rejected: a window of its own with the controls of macOS. It would be the first thing of hanji that the catalogue, the examples and the tokens do not reach. A layer over the terminals: the text below shows through its edges and says nothing.

The agents are told no new room. Reason: they would draw their screens again twice for a look into the settings.

### Ten options are offered, and each by a press

An option is offered when its value is one of a few, a size, a folder or a font. The two commands of a new tab and the colours are not.

Reason: a press cannot give a value that the option refuses, so the settings have no message about a wrong value. A command is a list of words with rules of its own, and 40 colours are a file, not a row.

Rejected: a field for a text or a number, with its checks and its messages. Fewer rows: each of the ten is a value that a person without a Lisp file cannot change today.

The opacity has the three steps 100, 90 and 80 percent. Reason: below that, text on a bright desktop is hard to read. The option goes down to 20 percent in a file.

### The settings write one file, and the app reads it by itself

A choice is written into `settings.scm`, which holds one `set-options!`. The app reads it after `init.scm`, as if `init.scm` loaded it on its last line.

Reason: the file of the person is never changed, whatever is in it. A person without any file can use the settings at once, and one with files need not add a line.

Rejected: writing into `init.scm`. A program that changes a text that a person wrote has to understand all of it. Adding a line with `load` to `init.scm`: it changes the file too, and a person who takes the line out loses their choices without a word. A store of macOS for the values, which `hanji check` and an agent do not see.

### An option that the person set in a file is not offered

The row shows the value and the name of the file.

Reason: setting it in `settings.scm` as well would be a `duplicate` and keep the whole configuration out. A rule that one file wins would show a value in the file that does not hold.

Rejected: letting `settings.scm` win over `init.scm`. An agent or a person that changes the file would see no change and no error.

Cost: a person who writes an option into `init.scm` after they chose it in the settings gets the error with both places, and takes one of the two out.

### The file opens in the app for plain text, and the agent in a new tab

Reason: macOS knows which editor the person uses for a text. For the agent, a tab in the folder is all that is needed: the start command is the one that the person uses for work, and a change that it saves is in force at once.

Rejected: an editor in the drawer, such as the one that a variable of the shell names. Most people who need the settings do not leave such an editor with ease. A model that hanji asks itself: hanji asks no model for a text.

The guide lies in `AGENTS.md`, and `CLAUDE.md` holds the line `@AGENTS.md`. Reason: an agent that opens there knows neither the language nor the check, and `hanji names` gives it every name of the version that runs. Each file is written only when it is missing, so a guide of the person stays.

### A row that is dragged stays where it is, and a line shows the place

The drag begins when the pointer leaves the row. Until then it is a click.

Reason: a row that moves with the pointer, or rows that make room, move things while the person looks for the place. The spec `window` says that a new value moves nothing. The edge of the row is a limit that is seen, and a hand that trembles inside it does not drag.

Rejected: a copy of the row at the pointer, which covers the names between which it is to go. A distance of some points as the start, which a click on a trackpad passes at times.

The line has the colour of the text, which is there in both appearances and reads on the panel. It is drawn by the app outside the tree, as the field of a name is, so no component gets a state for it.

### The menu of a row holds renaming and closing

Reason: Apple's page on context menus (`developer.apple.com/design/human-interface-guidelines/context-menus`) asks for few items, the most used first, each of which is reachable elsewhere too, and without the keys. The two are what is done with one tab, and both have a key for the shown tab.

Rejected: moving up and down, which the drag does. Copying the folder or opening the drawer, which have no way elsewhere yet.

Closing asks first when the agent works, as for the key.

### Menus and panels come through operations of the Lisp

`show-menu`, `choose-folder` and `choose-font` return at once, and what is chosen runs a command.

Reason: a row and a button of a person's own get the same menus. A call that waited for the choice would hold the one thread of the commands for as long as a menu is open.

Rejected: a menu that `hanji-app` knows by itself, which a configuration that draws its own list could not open.

### The icon is a file made at the build from one picture

A picture of 1,024 points in the repository is scaled to the ten sizes by `sips`, and `iconutil` makes the file. Both come with macOS. The property list names it with the key that `developer.apple.com/documentation/bundleresources/information-property-list/cfbundleiconfile` describes.

Reason: the build needs no tool of a developer's download. Apple's page on icons (`developer.apple.com/design/human-interface-guidelines/app-icons`) asks for a simple shape in the middle of a square without its own mask, and lets a flat picture be.

Rejected: the layered format that the same page recommends. Its tool comes with Xcode alone.

Decided: the picture shows a sheet of light paper with a dark prompt sign. Reason: the name of the app is the word for this paper, the sign says terminal, and of three sketches at 128, 64, 32 and 16 points it alone could still be told at 16. It costs that other terminals use the same sign, and that the picture does not say that hanji watches agents.

Rejected: the syllable `한` on the same paper, which is a dot at 16 points and does not say terminal. Three rows with their marks, which shows the list of agents: the marks cannot be told from 32 points down, and it reads as a list of things to do.

### Raising the protocol makes the check ask for a newer version of the programs

A list in `crates/hanji-protocol` names for each version of the protocol the version of the programs that brought it. A test compares it with the version of `Cargo.toml` and with what the programs speak.

Reason: the app compares the versions of the programs before it knows what the holder speaks in detail. As long as each protocol comes with a newer program, that comparison is right, and no code has to change.

Rejected: comparing the protocols in place of the programs. Two builds with one protocol would then never hand over. A rule in a document: it was the missing step at `97aaf84`, and nothing failed.

Cost: builds of 0.1.0 with version 2 of the protocol exist. The entry of version 2 names 0.2.0, from which on the sentence holds, and an app of 0.2.0 is newer than both.

### The memory is compared by its footprint, in one described state

The state is the one of the spec `window`: 11 tabs with the same recording, one shown, 60 seconds without a change. The command reads and compares, and a person sets up the state by the guide in `README.md`.

Reason: `footprint` counts the surfaces of a window, which `ps` leaves out. A command that started and filled two other programs would depend on how these are controlled, and would touch the terminals in which a person works.

Rejected: the resident size of `ps`. On 2026-12-25 it gave, on one Mac with 12 tabs of which 2 had a started shell, 63.2 MB for `hanji`, 8.7 MB for `hanji-app` and 6.1 MB for `hanji-holder` at `97aaf84`, 33.6 MB for the two processes of herdr 0.9.5 and 69.8 MB for Ghostty. These values are no footprint and were not read in the described state, so they promise nothing.

The product knows nothing of herdr. The names of its processes stand in the command alone.

The spec promises two comparisons. All of hanji stands against Ghostty and herdr, because it does the work of both. The two programs without a window stand against herdr, because they do its work. All of hanji against herdr alone would compare a window with a program that has none: the surfaces of a window of 1200 by 800 points at scale 2 take 30 MB by themselves. Which promise is meant is open; the proposal stands with these two.

## Details that this design settles

- `(show-menu)` gets the items as commands with their arguments, so `hanji check` finds a command that does not exist only when the function is called. The default commands are called by tests.
- The commands that come new into the default configuration: `open-folders`, `open-tab-in`, `choose-tab-folder`, `open-tab-menu`, `save-setting`, `choose-new-tab-folder`, `choose-font-family`, `use-font-family`, `make-font-smaller`, `make-font-larger`, `close-settings`, `open-settings-file` and `open-settings-agent`.
- `choose-font` gives one family. The setting writes it with `Apple SD Gothic Neo` after it, so that Hangul keeps its font.
- `make-font-larger` and `make-font-smaller` start from the size that the window draws, and the size that `cmd+=` gave the window for now ends with the choice. A person who made the text larger with the key and then presses `크게` sees it grow, and the row shows the size that is on the screen.
- The count of the find line takes two parts of five of the width. A width of its own would need a token, and the part keeps the field in its place whatever the count. With one part of three the longest count, `10000/10000+`, which measures 82.82 points, was cut in the narrowest terminal: of 240 points it got 74.67, and it gets 89.6 now.
- The words of a choice and of a button stand in a box of 44 points. The words that the settings offer were chosen to fit.
- A row of a setting has a line under it. On a wide window the choices stand far from the name, and the line leads the eye. A greatest width does not exist in the layout.
- The settings have no entry as a screen in the catalogue. They take a region of the one window, and a screen is made of patterns, whose examples are whole windows.
- The options and their words stand in `setting-values.scm`, because the files that build nodes hold no number. The made-up options and searches of the examples stand in `example-values.scm` for the same reason: `examples.scm` holds a number only as a side of an example or in the view of a window example.
- The menus, the panel and the notifications are drawn by macOS, so they have no component and no example.
- The `options.scm` that `hanji write-default` writes is a file of the person, so the settings name it in the row of each option that it sets and offer nothing there. A person who wants the choices back takes the option out of that file. The written files give the same trees as the default configuration for the same view and the same list of the options, and that list is what differs in the app.
- A command that opens a tab while the app waits for the measures of a new font size waits for them and is asked of the holder then. Before, it was refused with `size-refused` by the app, which the holder alone gives. When the holder is lost in that wait, the command gets no answer, as a request that was sent.
- A window that is hidden, closed or minimised gives its surface back before it leaves: the window program empties the layer and waits for two refreshes of the screen, at most 0.1 s. macOS carries out a change of a layer only while the window is ordered in, and hiding the app ordered it out within a millisecond, so the surface stayed in 15 of 28 hides. With the wait it came back in 31 of 31, and a hide took 9 to 18 ms. The fault stood before this unit, and its tests showed it.
- The file of the settings is written beside itself and moved into place. When that fails, the app takes away the half-written file that it made, and nothing else that stands at that name.

## Details that the review of the scenarios settled

Each follows a rule that the specs hold already. The rule stands first, and what it settles after it.

- One thing takes the keys at a time, and what opens later closes what was open.
  - A question of the app, a change of the window to another computer and a configuration that comes into force close an open menu and the folder panel, and none of their commands runs.
  - A question and a change to another computer end a drag as Escape does, and no program gets the Escape.
  - `cmd+w` closes the open settings and no tab.
  - `cmd+f` and `찾기` close the settings and open the find bar over the terminal that had the keyboard before. While the name of a tab is edited, `찾기` ends the renaming without a change.
  - The find bar closes when the keyboard goes to the other terminal of the tab by a key and when a renaming begins.
  - The items of the menu that act on a terminal do nothing while the settings are open.
  - Of two nodes with `:on-secondary-click`, one inside the other, the inner one alone answers.
- A match is the text as it is written.
  - Hangul is compared as composed syllables, so `가` is not found in `각`.
  - Matches do not overlap: `aa` is found twice in `aaaa`.
  - The steps go through the 10,000 newest matches that are counted.
  - A text of several lines that is pasted into the field gives its first line.
  - A selection of the terminal ends when the find bar opens.
- A person is called for what they do not see.
  - While the settings stand in the place of the terminals nobody looks at the shown tab, and the app tells the holder so with a `looking`.
  - Another kind of `blocked` calls again and takes the place of the notification before it.
  - The banner comes also while hanji is in front.
  - The calls are those of the computer that the window shows.
  - A click on a notification gives the keyboard to the agent terminal of its tab.
- The settings show and write what is in force.
  - The row `글자 크기` shows the size that the window draws and steps from it. An option that a file of the person sets shows the value of that file.
  - A `settings.scm` that holds something other than written values is not written over. The choice is refused with `not-read`, and one that cannot be written with `not-saved`.
  - Through a symbolic link the app writes the file that the link names, and the link stays.
  - A choice that is made while a file of the configuration fails is written, and comes into force when the files load.
  - The sentence of a refusal of macOS stands before the name of a file in the row `알림`.
  - `고르기` of the row `새 탭의 폴더` is refused while the window shows another computer.
  - The guide for an agent is written anew when it holds what hanji wrote for another path, and left when a person changed it.
  - The tab of the agent for the settings gets the start command and the resume command of the options.
- A value that the Lisp gives is one that the Lisp takes.
  - `choose-folder` gives the home folder as `~/`, which `:new-tab-folder` takes.
  - `choose-font` and `choose-folder` with the name of a command that does not exist are errors, as `:on-click` is.
  - `hanji check` builds `:find-bar` with each state of its count.
  - A button of a row of a setting is read with the name of the setting first.
- The memory is compared in the state that is described. The command fails when Ghostty or herdr has more processes than that state has.
- The gap between two nodes marks the place between them in a drag.
- The box and the count of the find bar are centred in the height of the bar, as the things in the row of the list, in the button and in the row of a setting are.

## How far the tests go

Tests call the rules in `hanji-app` with a holder of the tests: finding, the calls, the folders, the settings, the drag and the refusals. They read the orders that go to `hanji`, and tests of `hanji` read what it does with an order where that needs no permission of macOS. The checks of the catalogue, the components and the tokens build the examples.

A person looks at these at the first install of a build of this unit, and again when the part changes:

| Step | What has to be seen |
| --- | --- |
| Install a build, let an agent wait while another app is in front | macOS asks for the permission, and after a yes the notification shows the name, the place and the state, with the icon |
| Click the notification with the window closed | The window opens with that tab, and typing reaches it |
| Let two tabs call and look at one | The icon in the Dock shows 2 and then 1 |
| Refuse the permission on a fresh account and open the settings | The row `알림` shows the sentence |
| Open the folder panel, choose a folder | A tab opens there |
| Ask VoiceOver for the menu of a row | The menu opens, and its items are read |
| Drag a row past the edge of a long list | The list scrolls, and the line stands between two rows |
| Look at the icon at 16, 32 and 128 points | The sign is told from the paper |
| Reach the state of the comparison and run the command | It ends with 0 |

## The questions of the design levels

| Level | Question | Answer | Where it is checked |
| --- | --- | --- | --- |
| Code | Is each responsibility clear, and are those with different reasons to change apart? | Finding, calling and the settings are three modules of `hanji-app` that take values and give orders. `hanji` carries out and decides nothing | `finding`, `attention`, `settings` |
| Code | Are external values kept apart from internal assumptions? | A `settings.scm` that holds something else is not written over. The answer of macOS on the permission is asked for before each call. The rows of the holder may not come | `settings`: "The file holds something else"; `attention`: "Marks are not allowed"; `finding`: "The holder does not answer" |
| Code | Does it hold on the combined path? | A choice goes through the file and the reading of the configuration, and by no shorter way | `settings`: "The first choice of a person without a configuration" |
| Architecture | Who owns the data and the rules? | The person owns `init.scm`, the settings own `settings.scm`, the app owns the folders. The table of the spec `tabs` alone says which status asks | `settings`: "`init.scm` sets the size"; `attention`: "Each status that asks" |
| Architecture | Do the dependencies point in the intended direction? | The holder and the protocol know nothing of finding, of the calls or of the settings. The product knows nothing of herdr | `window`: "The product does not know herdr" |
| Architecture | What is compatible? | No message changes. A configuration of the user goes on, and one that lacks the new parts has the default ones | `holder`: "A holder from before the raised version runs"; `lisp`: "The user writes a find bar" |
| Architecture | How far does a failure reach? | A file that cannot be written leaves the value in force. A history that does not come leaves the view. A refused permission leaves the list as it was | `settings`: "The folder cannot be written to"; `finding`: "The holder does not answer"; `attention`: "A tab calls after the refusal" |
| Architecture | Does a later step put right in silence what the product itself sent unfinished? | No. The settings do not offer what would be a `duplicate`, so no reading has to choose between two files | `settings`: "`init.scm` sets the size" |
| Screen | What does the person decide, and do the states match the actions? | A choice that cannot be made is not shown, and its row says why | `settings`: "The default configuration is chosen"; `components`: "An option that a file sets" |
| Screen | Does a change of state move only what was asked to move? | The find line tells no new room, its field keeps its place, and a drag moves no row before the release | `finding`: "The agent terminal has the keyboard"; `components`: "A longer count"; `window`: "The line between two rows" |
| Screen | Is input handed over? | One place takes each key. After Escape the terminal that had the keyboard has it | `window`: "The settings are open"; `finding`: "The next key after Escape" |
| Layout | How are the groups read? | The two buttons stand 8 points apart at the foot of the list. A setting is a row with its name at the left, its choices at the right and a line under it | `components`: "The second button", "A row with choices" |
| Layout | What does it do with the width? | The choices keep their width, and the name gives way with an ellipsis. At 240 points the longest names are cut | `components`: "A low window" |
| Content | Which words does the screen show? | Names of acts on buttons, 해요체 in sentences, and in a message what happened and then what to do | The sentences in `tabs`, `finding`, `attention` and `settings` |
| Catalog | Which entries change? | `C-6` to `C-9`, `S-4` to `S-8` and `R-13` to `R-15` are new. `C-1`, `C-4`, `P-1`, `J-1`, `R-1` and `R-2` change. No number changes | `catalog`: "The entries as committed", "The shared rules as committed" |

## Risks

- A history of many long rows takes time to send. The count stays empty until the search is over, and a further letter begins it anew.
- `settings.scm` is read by an app of 0.1.0 only when `init.scm` loads it. A person who goes back to that version loses the choices until they go forward again.
- Two people who keep `~/.config/hanji` in one repository share the choices of the settings too.
- A row that is dragged gives no sign before the pointer leaves it. A person who does not know of it finds the keys and nothing else.

## Not verified

The tests of the repository ran. The window of a build of this unit was not opened: no person and no run looked at the real menus, the folder panel, the find bar, the settings, a notification or the icon in the Dock, and the examples of the find bar and of the settings were looked at as `hanji draw` draws them. Apple's behavior was read in its documentation and not tried. After the last changes, of three files of tests and of one line of `bundle`, the tests of those files ran and no run of every test.

| What is not known | What shows it |
| --- | --- |
| Whether the badge of the tile is shown without the permission for marks. The page on it says nothing of a permission | The step with two tabs, on an account that refused |
| Whether a build that is signed for one Mac alone gets the question for the permission | The first step for a person |
| Whether the pipe between the two programs is read while a menu or the folder panel is open | "An agent prints under an open menu" of `window` |
| How long the search of a full history takes | A measurement when finding is built |
| Whether `고르기`, `100%` and the bold `네모` fit into 36 points | "The words of the settings fit" and "The examples of the buttons, of the find bar and of the choice" of `components` |
| Whether an agent reads `AGENTS.md` or `CLAUDE.md` in that folder | Opening one with the button |
| Whether either comparison of memory holds in the described state. The values of 2026-12-25 are resident sizes of another state | The command of this unit |
| Whether the notification center can be reached in a test outside a bundle | The first test of the calls in `hanji` |

## Domains read

`disciplines/design` (the levels, UI/UX, software design, content, catalog and layout) of the notes of the team that are kept outside this repository. In `macos-app-windows`, `launchd-agents` and `design-tokens` of the same notes a search for notifications, the Dock, panels and icons found nothing that this unit rests on; they were not read as a whole. The pages of Apple are named at the decisions that rest on them. `developer.apple.com/documentation/appkit/nsopenpanel` was read for the folder panel.

## Scenario review

Three runs searched the 127 requirements of the ten deltas, by reading. They returned 554 clauses, 85 of them not shown or shown in part, 44 behaviors, and 4 clauses that a sentence of another spec contradicts. The scenarios that the deltas held then were not counted.

Ended: 2026-12-25T07:15:38Z

A fourth run searched the two requirements that changed while the unit was built, "`hanji write-default` writes the default configuration as files" of `lisp` and "The find bar holds the text that is looked for and its count" of `components`. It returned 23 clauses, 3 of them shown in part, and 1 behavior.

Ended: 2026-12-25T12:29:09Z

Cut:

- `finding`, requirement "The search stays in its terminal": split. Split from `The whole history that is kept is searched`: which terminals are searched is another behaviour than how far back is looked, and `The word stands in the other terminal` moved with it.
- `finding`, requirement "The steps go round at the ends": split. Split from `Enter goes to the older match and Shift with Enter to the newer one`, which also stated what a step does at either end; `After the oldest` and `Before the newest` moved with it.
- `finding`, requirement "New output changes nothing before the next step": split. Split from `A step takes in what was written meanwhile`, which stated what new output leaves as it is and what the next step does.
- `finding`, requirement "The bar goes to the last rows when it would cover the current match": split. Split from `The current match is in view and not under the bar`: the place of the bar is another behaviour than the move of the view, and `The match stands in the oldest row` moved with it.
- `finding`, requirement "Going through the matches copies nothing": split. Split from `The matches in view are marked without a colour of their own`: the clipboard has nothing to do with the marks, and `The clipboard` moved with it.
- `finding`, scenario "The person steps after the agent wrote the word again" of "A step takes in what was written meanwhile": split. Split from `The agent writes the word again`, whose last line showed the step and not the output that changes nothing.
- `finding`, scenario "The match lies under the bar" of "The current match is in view and not under the bar": written. The clause that the view moves for a match in view that lies under the bar had no scenario.
- `finding`, scenario "The match stands near the beginning of the history" of "The current match is in view and not under the bar": written. The clause on the ends of the history had a scenario only for the oldest row, which now shows the place of the bar.
- `finding`, scenario "The settings or another computer are shown" of "The find bar closes when its terminal leaves the keyboard": written. The clause names the settings and another computer beside another tab, and no scenario named the two.
- `finding`, scenario "The person changes the text of the field" of "The field takes the keys that it uses and no other": written. The clause on the keys that delete, move the cursor and select had a scenario for `cmd+v` alone.
- `finding`, scenario "The field is full" of "The field holds at most 200 characters": written. The clause that the field takes no character beyond 200 had a scenario for a pasted text alone.
- `finding`, scenario "The drawer has the keyboard" of "The find bar opens over the terminal that has the keyboard": reworded. It names the item `찾기` beside `cmd+f`, the whole width and the empty field, which stood in the sentence and in no scenario.
- `finding`, scenario "The word stands in the other terminal" of "The search stays in its terminal": reworded. It names another tab beside the drawer, since the clause treats both alike.
- `finding`, scenario "After the oldest" of "The steps go round at the ends": reworded. It gives the rows of the three matches, which stood in a scenario that is now under another requirement.
- `finding`, scenario "A key of a command" of "The field takes the keys that it uses and no other": reworded. It names a key of the menu beside a key of a binding, since the clause treats both alike.
- `finding`, scenario "The holder answers again" of "Rows that do not come are told": reworded. It names a change of the text beside the step, since the clause treats both alike.
- `attention`, requirement "A tab calls when it begins to ask and nobody looks at it": reworded. Named `A tab calls from when it begins to ask until it is looked at` before; it holds the beginning of a call alone after the end was split off.
- `attention`, requirement "A call ends when the tab is looked at, asks no more or is closed": split. Split from `A tab calls from when it begins to ask until it is looked at`, which stated the beginning and the end of a call; `The person comes to the tab` and `The agent goes on by itself` moved with it.
- `attention`, requirement "A notification gives the name, the place and the state of its tab": reworded. Named `A tab that calls has one notification` before; it holds what the notification says after the replacement was split off.
- `attention`, requirement "A tab has one notification at a time": split. Split from `A tab that calls has one notification`: what happens at another status is another behaviour than what a notification says, and `Another status that asks` moved with it.
- `attention`, requirement "The first calls wait for the answer of the person": split. Split from `macOS is asked for the permission at the first call`: what is done with the answer is another behaviour than when the question is put, and `The person allows it` moved with it.
- `attention`, scenario "The question is open" of "The first calls wait for the answer of the person": split. Split from `The first call`, whose THEN also said that no notification is given before the answer, which no sentence held.
- `attention`, scenario "The permission is taken away later" of "What macOS allows is asked before each call": written. The clause on a permission that was taken away in the System Settings had no scenario.
- `attention`, scenario "The option is off after a refusal" of "The settings say that macOS does not allow the notifications": written. The condition that the option is on had no scenario in which it is off.
- `attention`, scenario "Another status that asks" of "A tab has one notification at a time": reworded. The words `goes on and` let the call end in between, which is not the clause that a status turns to another one that asks.
- `attention`, scenario "The calling is off" of "The option `:notifications` turns the calling off": reworded. It shows also that macOS is not asked for the permission, which stood in the sentence and in no scenario.
- `settings`, requirement "A chosen font has Apple SD Gothic Neo after it": split. Split from `The settings offer the options that can be chosen`: the font of Hangul stood in the scenario `A font is chosen` and in no sentence, and the sentence follows the design.
- `settings`, requirement "A choice changes no file of the person": split. Split from ``A chosen value is kept in `settings.scm` ``: the ban on writing to the files of the person is another behaviour than keeping the value, and `A person with files of their own` moved with it.
- `settings`, requirement "`settings.scm` holds one form with the chosen options": reworded. Named `` `settings.scm` holds one form that the app writes whole `` before; it holds what stands in the file after the two other behaviours were split off.
- `settings`, requirement "A reader finds `settings.scm` whole": split. Split from `` `settings.scm` holds one form that the app writes whole ``, which stated the content, the way of writing and a file that holds something else.
- `settings`, requirement "A `settings.scm` that holds something else is not written over": split. Split from `` `settings.scm` holds one form that the app writes whole ``, and `The file holds something else` moved with it.
- `settings`, requirement "An option that a file sets after it was chosen is told with both places": split. Split from `A value that a file of the person sets is not chosen in the settings`: the notice with both places stood in the scenario `The person sets an option that was chosen before` and in no sentence.
- `settings`, requirement "No agent for the settings opens on another computer": split. Split from `An agent opens in the folder of the configuration`: the refusal and its notice stood in the scenario `The window shows another computer` and in no sentence.
- `settings`, requirement "The guide says how the configuration is changed": split. Split from `A guide for the agent lies in the folder`, which stated when the two files are written and what they say; `The guide is written` moved with it.
- `settings`, scenario "The file is read while a choice is written" of "A reader finds `settings.scm` whole": written. The clause on a reader had no scenario.
- `settings`, scenario "The folder has no guide" of "A guide for the agent lies in the folder": written. The requirement needed a scenario of its own for the missing files after `The guide is written` moved, and no scenario named the opening of the file.
- `settings`, scenario "The file holds something else" of "A `settings.scm` that holds something else is not written over": reworded. It shows also that the value from before is in force, since the sentence says that the choice changes nothing.
- `settings`, scenario "A person asks an agent" of "An agent opens in the folder of the configuration": reworded. It names the item of the menu beside the button, since the clause treats both alike.
- `settings`, scenario "The window shows another computer" of "No agent for the settings opens on another computer": reworded. It names the button beside the item of the menu, since the clause treats both alike.
- `settings`, scenario "The person changed the guide" of "A guide for the agent lies in the folder": reworded. It shows that the other file is still written, since each file is written only when it is missing.
- `settings`, scenario "The guide is written" of "The guide says how the configuration is changed": reworded. Its THEN names each thing that the sentence says the guide holds, of which it named a part.
- `settings`, scenario "The guide is no part of the configuration" of "A guide for the agent lies in the folder": taken out. That no other file of the folder is read is a sentence of the spec `lisp` in `` The configuration starts at `init.scm` ``, shown there by `A file that is not loaded`, and nothing of the guide changes it.
- `tabs`, requirement "The button `열기` opens a menu of folders": split. The requirement `A person opens a tab in another folder` stated what the menu holds and what the choice of a folder does; the first is a requirement of its own now, with the scenario `No folder was used before`, and its text says that the menu then holds the item for the panel alone, which that scenario showed and no sentence said.
- `tabs`, scenario "Two folders were used before" of "The button `열기` opens a menu of folders": written. The content and the order of the menu were a part of the scenario `A folder that was used before`, which shows the choice.
- `tabs`, scenario "A folder that was used before" of "A person opens a tab in another folder": reworded. It shows the choice of a folder alone, since the content of the menu went to the new requirement.
- `tabs`, scenario "The session of such a tab is continued" of "A person opens a tab in another folder": written. The sentence names the resume command beside the start command, and no scenario showed the resume command.
- `tabs`, scenario "What the panel shows" of "The folder panel opens a tab in the chosen folder": written. No scenario showed the text of the panel, its button and that one folder alone is chosen.
- `tabs`, scenario "A tab cannot be opened for another reason" of "The app keeps the last 10 folders in which it opened a tab": written. A folder leaves the list after `folder-missing` alone, and no scenario showed an opening that fails with another result.
- `tabs`, scenario "Another viewer opens a tab" of "The app keeps the last 10 folders in which it opened a tab": written. The sentence keeps the folders of this app alone, and no scenario showed a tab that another viewer opened.
- `tabs`, requirement "No menu of folders opens for another computer": split. The requirement `The folders of the menu are those of this computer` stated that no menu opens and that a tab of another computer is not kept; the second is held by the words `a tab of this computer` of the requirement on the kept folders, where its scenario `A tab is opened on another computer` stands now.
- `tabs`, scenario "The window shows another computer" of "No menu of folders opens for another computer": reworded. The sentence treats the button and `cmd+o` alike, and the scenario named the button alone.
- `tabs`, scenario "Closing asks first when the agent of the tab works" of "A secondary click on a row offers renaming and closing": reworded. It joins the menu with the question before closing, and its name `The agent of the tab works` did not say how the one changes with the other.
- `window`, requirement "A secondary click runs the command that a node has for it": reworded. A sentence for VoiceOver was added, whose scenario had none, and the sentence on a terminal says what holds in place of `what it did without this requirement`.
- `window`, scenario "The look of the node" of "A secondary click runs the command that a node has for it": written. No scenario showed that the node keeps its place and its colour.
- `window`, scenario "A press over a terminal" of "A secondary click runs the command that a node has for it": written. No scenario showed the sentence on a press over a terminal.
- `window`, requirement "An open menu takes the keys and holds up nothing else": split. The requirement `A menu of a command is a menu of macOS` stated where a menu opens, what goes on under it and when it closes; the second is a requirement of its own now, with the scenario `An agent prints under an open menu`.
- `window`, scenario "Keys under an open menu" of "An open menu takes the keys and holds up nothing else": written. The keys were a part of the scenario `A menu of a key`, and nothing showed that no program gets them.
- `window`, scenario "A menu of a key" of "A menu of a command is a menu of macOS": reworded. It shows the place of the menu alone, since the keys have a scenario of their own.
- `window`, scenario "An agent prints under an open menu" of "An open menu takes the keys and holds up nothing else": reworded. The sentence names the programs, the list and the terminals alike, and the scenario did not name the list.
- `window`, requirement "An open menu gives way to another holder and to a question": split. The closing of a menu was the third behaviour of `A menu of a command is a menu of macOS`, and is a requirement of its own now, with the scenario `A question comes`.
- `window`, scenario "The window changes to another holder" of "An open menu gives way to another holder and to a question": written. No scenario showed the change to another holder under an open menu.
- `window`, scenario "A question comes" of "An open menu gives way to another holder and to a question": reworded. It says that no command of the menu runs, as the sentence says with `without a choice`.
- `window`, requirement "A drag of a node that names a tab moves the tab": reworded. The sentence on a release that moves nothing names the closed tab and the missing notice, which the scenario `The dragged tab is closed during the drag` showed and no sentence said.
- `window`, scenario "The left button with Control is held" of "A drag of a node that names a tab moves the tab": written. The sentence begins a drag without Control alone, and no scenario showed a press with Control.
- `window`, requirement "A drag shows where the tab will stand": reworded. A sentence says which place the pointer marks over the upper half, over the lower half and below the last node, which the scenarios of both requirements on the drag showed and no sentence said.
- `window`, scenario "The line at an end" of "A drag shows where the tab will stand": reworded. The sentence treats the first and the last place alike, and the scenario, `The line at the end` before, named the last alone.
- `window`, scenario "A tab is dragged to a place out of view" of "A list scrolls while a tab is dragged to its edge": reworded. The sentence treats the first and the last shown row alike, and the scenario named the last alone.
- `window`, requirement "The build makes the icon from a picture in the repository": split. The requirement `Hanji.app has an icon` stated what the bundle holds and how the build makes it; the second is a requirement of its own now, with the scenario `The picture is missing` and a sentence for it, which had none.
- `window`, scenario "The computer has no Xcode" of "The build makes the icon from a picture in the repository": written. No scenario showed that the tools of macOS alone make the icon.
- `window`, scenario "One comparison does not hold" of "A command of the repository compares the memory": reworded. The sentence treats the two comparisons alike, and the scenario named the one with herdr alone.
- `window`, scenario "A program is missing, runs twice or cannot be read" of "A command of the repository compares the memory": reworded. The sentence treats three conditions alike, and the scenario, `A program is missing or runs twice` before, left out the value that cannot be read.
- `window`, requirement "The command that compares the memory leaves the programs alone": split. The ban on starting, stopping and asking a program was a further behaviour of `A command of the repository compares the memory`.
- `window`, scenario "The programs after the command" of "The command that compares the memory leaves the programs alone": written. No scenario showed that the command starts, stops and asks no program.
- `window`, requirement "The guide says how the state of the comparison is reached": split. What the guide of the repository says is no behaviour of the command under whose requirement it stood.
- `window`, scenario "A person follows the guide" of "The guide says how the state of the comparison is reached": written. No scenario showed the sentence on the guide.
- `window`, requirement "The product does not name herdr": split. The scenario `The product does not know herdr` stood under the requirement on the command, which holds no sentence for it; it has a requirement with a sentence of its own now, from the section of the design on the memory.
- `window`, scenario "The left button with Control" of "A click is a press and a release on one node": written. The modified sentence takes the left button without Control alone, and no scenario showed a click with Control on a node.
- `window`, scenario "Escape while the settings are open" of "A key goes to one place": written. The sentence treats Escape in a way of its own among the keys that the open settings take, and the scenario of the settings did not press it.
- `window`, scenario "The find bar is open" of "A key goes to one place": written. The sentence gives the find bar two places in the order, for the keys that its field takes and for those that are left, and no scenario of this requirement showed either.
- `lisp`, requirement "The app places the find bar and the settings": split. `The parts `:find-bar` and `:settings` get what they show as a second argument` stated what each part gets and when and where the app shows it; the sentence of `Five parts describe the window` on the same placing went here too, and that requirement points here.
- `lisp`, scenario "A window of the user and the settings" of "The app places the find bar and the settings": split. It came with its behaviour, unchanged, from `Five parts describe the window`, where the main spec does not hold it.
- `lisp`, scenario "The user writes a find bar" of "The app places the find bar and the settings": split. It shows where the app places the part, and came unchanged from the requirement on the second argument.
- `lisp`, scenario "Neither of the two is open" of "The app places the find bar and the settings": written. The clause that each part is built only while it is shown had no scenario.
- `lisp`, requirement "The part `:find-bar` gets a table of the search": split. The requirement on the second argument stated the table of the search and the list of the options, which do not affect each other.
- `lisp`, scenario "The table of a search whose count is not known yet" of "The part `:find-bar` gets a table of the search": written. The clause that `:count` is `#f` while the number is not known had no scenario.
- `lisp`, scenario "The table of a search with more matches than are counted" of "The part `:find-bar` gets a table of the search": written. The value `#t` of `:more` had no scenario.
- `lisp`, requirement "The part `:settings` gets a table for each option": split. The requirement on the second argument stated the table of the search and the list of the options, which do not affect each other.
- `lisp`, scenario "The list of the options" of "The part `:settings` gets a table for each option": reworded. It now shows the clause that the tables stand in the order of the table of `set-options!`.
- `lisp`, scenario "A find bar without the place" of "The find bar holds the place of its field once": reworded. It now names a text with `:find-field #f`, which does not count as the place.
- `lisp`, scenario "The place in another part and in an example" of "The find bar holds the place of its field once": reworded. The sentence lists another part and the function of an example alike, and the scenario, named `The place in an example`, named the example alone.
- `lisp`, requirement "A configuration is checked with the find bar and the settings as they open": split. `The two parts are checked with what they may get` stated the check before a configuration comes into force and the further arguments of `hanji check`.
- `lisp`, scenario "A part that fails keeps the configuration out" of "A configuration is checked with the find bar and the settings as they open": reworded. It named the settings alone, and the sentence treats the find bar with an empty field alike.
- `lisp`, scenario "Settings that fail with an option of the same configuration" of "A configuration is checked with the find bar and the settings as they open": written. The clause that the settings are those that the checked configuration gives, and not those in force, had no scenario.
- `lisp`, scenario "A find bar that would fail with another search" of "A configuration is checked with the find bar and the settings as they open": written. No scenario showed that this check uses the empty field alone, which is where it differs from `hanji check`.
- `lisp`, requirement "`hanji check` builds the find bar and the settings with what they may get": split. `The two parts are checked with what they may get` stated the check before a configuration comes into force and the further arguments of `hanji check`.
- `lisp`, scenario "A part that fails with one of the other arguments" of "`hanji check` builds the find bar and the settings with what they may get": written. Six of the arguments that the sentence lists had no scenario.
- `lisp`, scenario "A command that does not exist, or that takes other arguments" of "A secondary click names a command as a click does": reworded. It now names a function in place of a command too, the third check that `:on-click` has.
- `lisp`, scenario "Entries that are not so" of "`show-menu` offers commands in a menu of macOS": reworded. The sentence lists a command that does not take the arguments, and the scenario did not name it.
- `lisp`, requirement "`open-find` opens the find bar": split. `Finding and the settings are opened by an operation` stated the operation of the find bar and the two of the settings.
- `lisp`, requirement "`open-settings` and `close-settings` open and close the settings": split. `Finding and the settings are opened by an operation` stated the operation of the find bar and the two of the settings.
- `lisp`, scenario "Another key opens them" of "`open-find` opens the find bar": taken out. It joined the two requirements; its conditions stand in `Another key opens the find bar` and `Another key opens the settings over an open find bar`.
- `lisp`, scenario "Another key opens the find bar" of "`open-find` opens the find bar": written. It holds the first half of the scenario `Another key opens them`, which was taken out, and shows the `#t` of the call.
- `lisp`, scenario "Another key opens the settings over an open find bar" of "`open-settings` and `close-settings` open and close the settings": written. It holds the second half of the scenario `Another key opens them`, which was taken out, with the find bar that the settings close in its name.
- `lisp`, scenario "The settings are closed already" of "`open-settings` and `close-settings` open and close the settings": written. `close-settings` while the settings are closed had no scenario.
- `lisp`, requirement "`used-folders` gives the folders used before": split. `A folder and a font are chosen in windows of macOS` stated three operations.
- `lisp`, requirement "`choose-folder` lets the user choose a folder in the panel of macOS": split. `A folder and a font are chosen in windows of macOS` stated three operations.
- `lisp`, requirement "`choose-font` lets the user choose a font of one width in a menu": split. `A folder and a font are chosen in windows of macOS` stated three operations.
- `lisp`, scenario "A folder is chosen" of "`choose-folder` lets the user choose a folder in the panel of macOS": reworded. It now shows the clause that the call gives `#t` at once.
- `lisp`, scenario "A folder outside the home folder is chosen" of "`choose-folder` lets the user choose a folder in the panel of macOS": written. The sentence treats a folder in the home folder in a way of its own, and no scenario showed another folder.
- `lisp`, scenario "A font is chosen" of "`choose-font` lets the user choose a font of one width in a menu": reworded. It now shows the clause that the call gives `#t` at once.
- `lisp`, scenario "Nothing is chosen" of "`choose-folder` lets the user choose a folder in the panel of macOS": taken out. It joined the panel and the menu of the fonts; its conditions stand in `The panel is cancelled` and `The menu of the fonts is left`.
- `lisp`, scenario "The panel is cancelled" of "`choose-folder` lets the user choose a folder in the panel of macOS": written. It holds the panel of the scenario `Nothing is chosen`, which was taken out.
- `lisp`, scenario "The menu of the fonts is left" of "`choose-font` lets the user choose a font of one width in a menu": written. It holds the menu of the scenario `Nothing is chosen`, which was taken out.
- `lisp`, scenario "The window shows another computer" of "`used-folders` gives the folders used before": taken out. It joined two operations; its conditions stand in `The folders are asked for while the window shows another computer` and `A folder is asked for while the window shows another computer`.
- `lisp`, scenario "The folders are asked for while the window shows another computer" of "`used-folders` gives the folders used before": written. It holds `used-folders` of the scenario `The window shows another computer`, which was taken out.
- `lisp`, scenario "A folder is asked for while the window shows another computer" of "`choose-folder` lets the user choose a folder in the panel of macOS": written. It holds `choose-folder` of the scenario `The window shows another computer`, which was taken out.
- `lisp`, scenario "Each refusal" of "`save-option` keeps a value for the settings": reworded. The sentence lists a file that cannot be read, and the scenario named the one that cannot be written alone.
- `lisp`, requirement "`edit-configuration` opens `init.scm` in an app": split. `The folder of the configuration is opened by two operations` stated the operation of the file and that of the tab.
- `lisp`, requirement "`open-tab-in-configuration` opens a tab in the folder of the configuration": split. `The folder of the configuration is opened by two operations` stated the operation of the file and that of the tab.
- `lisp`, scenario "A key of the user opens each" of "`edit-configuration` opens `init.scm` in an app": taken out. It joined the two operations; its conditions stand in `A key of the user opens the file` and `A key of the user opens the tab`.
- `lisp`, scenario "A key of the user opens the file" of "`edit-configuration` opens `init.scm` in an app": written. It holds the first operation of the scenario `A key of the user opens each`, which was taken out.
- `lisp`, scenario "A key of the user opens the tab" of "`open-tab-in-configuration` opens a tab in the folder of the configuration": written. It holds the second operation of the scenario `A key of the user opens each`, which was taken out, and shows the `:id` that the call gives.
- `lisp`, scenario "The file is not there yet" of "`edit-configuration` opens `init.scm` in an app": written. The clause that the operation makes first what is missing had no scenario.
- `lisp`, scenario "The folder is not there yet" of "`open-tab-in-configuration` opens a tab in the folder of the configuration": written. The clause that the operation makes first what is missing had no scenario.
- `lisp`, scenario "The folder cannot be made" of "`edit-configuration` opens `init.scm` in an app": taken out. It joined the two operations; its conditions stand in `The folder for the file cannot be made` and `The folder for the tab cannot be made`.
- `lisp`, scenario "The folder for the file cannot be made" of "`edit-configuration` opens `init.scm` in an app": written. It holds the first operation of the scenario `The folder cannot be made`, which was taken out.
- `lisp`, scenario "The folder for the tab cannot be made" of "`open-tab-in-configuration` opens a tab in the folder of the configuration": written. It holds the second operation of the scenario `The folder cannot be made`, which was taken out.
- `lisp`, scenario "The tab is asked for while the window shows another computer" of "`open-tab-in-configuration` opens a tab in the folder of the configuration": written. The refusal with `other-computer` had no scenario.
- `lisp`, requirement "Two refusals of the app are told in the window": split. `A refusal is a value with a reason` stated what a refusal is and that the window shows a notice for two of them; the sentence and the scenario `A refusal of the app that is told` went here.
- `lisp`, scenario "The refusals for another computer are told" of "Two refusals of the app are told in the window": written. The notice for `other-computer` had no scenario.
- `lisp`, scenario "The folder of an opened tab is kept" of "The Lisp reaches nothing but the operations": written. The sentence keeps the folder of a tab of this computer alone, and no scenario showed a tab of this one beside a tab of another.
- `lisp`, scenario "The calling of a tab" of "Options set what is not drawn by a part": written. The value `#t` of `:notifications` in the default configuration and the value `#f` had no scenario.
- `lisp`, scenario "`settings.scm` after `init.scm`" of "The configuration starts at `init.scm`": written. The clause that `settings.scm` is read as if `init.scm` loaded it on its last line had no scenario in which both files stand and work.
- `lisp`, scenario "`hanji check` reads the same files" of "`hanji check` tells whether a configuration works": reworded. It shows a behaviour of the check and stood under `The configuration starts at `init.scm``; its lines are unchanged.
- `lisp`, scenario "The second button of the default agent list" of "The default window has the agent list at the left": written. The clause that the button `열기` opens the menu of the folders had no scenario.
- `lisp`, scenario "The names of the written files" of "`hanji write-default` writes the default configuration as files": written. The clause that none of the files is named `settings.scm` had no scenario.
- `components`, scenario "The name of the field" of "The find bar holds the text that is looked for and its count": written. The clauses that the field is read as `찾을 글` and that the bar holds no target had no scenario.
- `components`, scenario "A chosen value and another one" of "The choice shows one value that can be chosen": reworded. It now shows that the chosen one keeps its background under the pointer.
- `components`, scenario "The command of a choice" of "The choice shows one value that can be chosen": reworded. The clause that a click on the chosen one runs the command too had no scenario.
- `components`, scenario "A row without words" of "The row of a setting shows a name, what holds and what can be done": written. The clause that the second line is there and empty without words had no scenario.
- `components`, scenario "What a click on a row does" of "The row of a setting shows a name, what holds and what can be done": written. The clause that the row itself is no target had no scenario.
- `components`, requirement "The second line of a setting says what holds": split. `The settings hold a head and a row for each setting` stated what the settings are made of and what the second line of a row says; the four scenarios on that line went here unchanged.
- `components`, scenario "A value that a choice stands for" of "The second line of a setting says what holds": written. The last case of the sentence, in which the line shows nothing, was shown for the notifications that are off alone.
- `components`, scenario "The folder and the font in force" of "The second line of a setting says what holds": written. The clauses on how a folder and the fonts are written had no scenario.
- `components`, scenario "Refused notifications that the settings cannot turn off" of "The second line of a setting says what holds": written. The sentence shows the first case that holds, and no scenario had two that hold.
- `components`, scenario "The line of the file" of "The second line of a setting says what holds": written. The clause on the line of `설정 파일` had no scenario.
- `components`, requirement "Each button of the settings runs its command": split. `The settings hold a head and a row for each setting` stated the command of `닫기`, and those of the six other buttons were held by the scenario `The commands of the buttons` and by no sentence; which button runs which is read from the names of the commands.
- `components`, scenario "The commands of the buttons" of "Each button of the settings runs its command": reworded. It named the commands without the buttons, so two that are exchanged passed it.
- `components`, scenario "An example without a background of its own stands on the panel" of "Each component has an example of each of its states": reworded. The sentence lists the row of a setting and the choice alike, and the scenario did not name them.
- `catalog`, scenario "What the faces and the joining rule say" of "The catalogue holds the window, its scenarios and its components": reworded. It now names `C-7` beside `C-3`, which the sentence treats alike and no scenario named, and the dragged row beside the row whose name is being edited.
- `catalog`, scenario "What the frame says of what the app lays over it" of "The catalogue holds the window, its scenarios and its components": reworded. It joined the face of the row, which its name does not say and which now stands in `What the faces and the joining rule say`.
- `tabs`, scenario "No tab is shown" of "The folder panel opens a tab in the chosen folder": written. The sentence on where the panel begins had no alternative for a window without a tab, and the sentence got it.
- `window`, scenario "The nodes stand side by side" of "A drag shows where the tab will stand": written. The sentence named halves of rows under each other alone, and got the halves of nodes in a `row`.
- `window`, requirement "A key goes to one place": reworded. An open menu of a command stands in the first place, as "An open menu takes the keys and holds up nothing else" says.
- `lisp`, requirement "Two refusals of the app are told in the window": taken out. It showed a notice for a refusal that a command ignores, against "A refusal that a command ends with is shown" of the main spec. That requirement is modified to name the texts of the spec `settings`, with two scenarios written for them.
- `lisp`, requirement "`edit-configuration` opens `init.scm` in an app": reworded. It says what the call gives.
- `lisp`, scenario "The environment, the time and chance change no result" of "The Lisp reaches nothing but the operations": reworded. The two runs have the same files of the app, since `used-folders` reads one.
- `finding`, scenario "The program wrote over the current match" of the requirement on a step after a change: reworded. The current match is the middle one, so that a step to the next older match does not pass it.
- `finding`, scenario "The settings open over the find bar" of "The find bar closes when its terminal leaves the keyboard": written. The clause on the settings had no scenario.

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| `tabs`, "The folder panel opens a tab in the chosen folder": the chosen folder gets a tab as a folder of the menu does: the start command and the resume command |  | `A folder is chosen` |
| `tabs`, "A secondary click on a row offers renaming and closing": the window goes on showing its tab when `이름 바꾸기` is chosen |  | `Renaming is chosen` |
| `window`, "A secondary click runs the command that a node has for it": over a terminal the press belongs to the terminal: a program that did not ask for the mouse |  | `A press over a terminal whose program did not ask for the mouse` |
| `window`, "A menu of a command is a menu of macOS": a menu that a command opens is one of macOS |  | `A menu that does not fit into the window` |
| `window`, "A menu of a command is a menu of macOS": it opens at the pointer after a click: the click on `열기` |  | `A menu of a click` |
| `window`, "A menu of a command is a menu of macOS": and else at the upper left corner of the terminals: VoiceOver |  | `A menu of a key or of VoiceOver`, before `A menu of a key` |
| `window`, "A drag of a node that names a tab moves the tab": the nodes in the same container that name a tab are the places |  | `Nodes in two columns, and a node that names no tab` |
| `window`, "A drag of a node that names a tab moves the tab": a release elsewhere and one at the place of the tab show no notice |  | `The release is outside the list` and `The row comes back to its place` |
| `window`, "A drag shows where the tab will stand": a line of the colour of the text |  | `The colour of the line` |
| `window`, "A drag shows where the tab will stand": the room at the right of the last node |  | `The nodes stand side by side` |
| `window`, "A drag shows where the tab will stand": no line where a release moves nothing: the dragged node itself, and a drag whose tab was closed |  | `A place that changes nothing` and `The tab of the drag is closed under the line` |
| `window`, "A list scrolls while a tab is dragged to its edge": that has more nodes on that side: a first row that is in view |  | `The end of the list` |
| `window`, "The build makes the icon from a picture in the repository": makes the icon from one picture in the repository |  | `The picture is another one` |
| `window`, "The build makes the icon from a picture in the repository": with the tools of macOS alone: another installed tool |  | `The computer has no Xcode` |
| `window`, "A command of the repository compares the memory": three times, 10 s apart |  | `The three readings differ` |
| `window`, "The product does not name herdr": the names of its processes stand in the command that compares the memory alone |  | `The code of the repository is searched` |
| `window`, "A click is a press and a release on one node": a node that was built again with the same command counts as that node |  | `The same node is built again under a held button` |
| `window`, "The app holds only the rows near the view": a later click drops what waits, and a click on an address that waits is dropped |  | `The user clicks elsewhere before the rows come` |
| `window`, "The app holds only the rows near the view": pieces of at most 1,000 rows |  | `The user finds a text in a long history` |
| `window`, "The app holds only the rows near the view": the places of the matches are dropped when the find bar closes |  | `The user finds a text in a long history` |
| `window`, "The menu holds what the app does itself": unless the configuration binds them |  | `The configuration binds the keys of the items` |
| `holder`, "A new version of the protocol comes with a newer version of the programs": a list that names each version of the protocol from 2 on: a gap |  | `The list leaves out a version` |
| `holder`, "A new version of the protocol comes with a newer version of the programs": a check that runs with the tests of the repository |  | `The tests of the repository are run` |
| `holder`, "A new version of the protocol comes with a newer version of the programs": the highest version is not the last entry: a list ahead of the programs |  | `The list gets an entry and the protocol keeps its version` |
| `holder`, "A new version of the protocol comes with a newer version of the programs": and names the two versions, for the two failures of an entry |  | `The list gets an entry and the programs keep their version` |
| `design-tokens`, "A token changes the properties of its kind, and nothing else": in either appearance: the light one alone |  | `A token used for another kind in the light appearance alone` |
| `tabs`, "The folder panel opens a tab in the chosen folder": a folder panel that is open when the window changes to another computer | `window`: The folder panel that a command opened does the same. | `The window changes to another computer while the panel is open`, and `The folder panel is open` of `An open menu gives way to another holder and to a question` in `window` |
| `tabs`, "The default keys act on tabs": `cmd+w` while the settings are open | While the settings are open it closes them, and no tab, no drawer and no window. | `The settings are open` of `The key to close acts on what has the keyboard`, a requirement of the main spec that is now modified |
| `window`, "A secondary click runs the command that a node has for it": a node with such a command inside another one | Where such nodes lie inside each other, the command of the innermost one under the pointer runs, and no other. | `A node inside a node, each with such a command` |
| `window`, "An open menu takes the keys and holds up nothing else": a tab that begins to call while a menu is open | While a menu of a command is open it takes the keys, and the programs, the list, the terminals and the calls of the spec `attention` go on. | `A tab begins to call under an open menu` |
| `window`, "A drag of a node that names a tab moves the tab": Escape during a drag | Escape ends the drag, and so does a change of the window to another holder: the line goes away, and the release does nothing more. | `Escape is pressed during the drag`, and `Keys during a drag` of `A key goes to one place` |
| `window`, "A drag of a node that names a tab moves the tab": the window changes to another holder during a drag | Escape ends the drag, and so does a change of the window to another holder: the line goes away, and the release does nothing more. | `The window changes to another holder during the drag` |
| `window`, "A drag shows where the tab will stand": the pointer in the gap between two nodes or in the padding before the first | the pointer marks […] the place between two nodes in the gap between them, the first place in the padding above the first node | `The pointer is between two rows or above the first`, `The nodes stand side by side` and `A place that changes nothing` |
| `window`, "A command of the repository compares the memory": a second Ghostty or a second session of herdr | It ends with 2, names the program and prints no comparison when a program is missing, when more processes of a program run than the state of the comparison has, or when a value cannot be read. | `Another Ghostty or another session of herdr runs`, and `The processes of the state are counted` of `The guide says how the state of the comparison is reached` |
| `window`, "A key goes to one place": `cmd+v` and the items that act on a terminal while the settings are open | While the settings are open, an item that sends something to a terminal or reads from one, such as `붙여넣기` and `복사`, does nothing. | `Copying and pasting while the settings are open` of `The menu holds what the app does itself` |
| `window`, "The menu holds what the app does itself": `찾기` and `cmd+f` while the settings are open | `찾기` is the exception: it closes the settings and opens the find bar over the terminal that had the keyboard before them, and without such a terminal the settings stay and nothing opens. | `Finding while the settings are open` and `Finding while the settings are open without a tab` |
| `finding`, "A match is the text itself, whatever its case": a syllable in one code point and the same syllable in its letters match, with the decomposed text in the field |  | Decomposed Hangul in the field |
| `finding`, "The whole history that is kept is searched": from the newest row of the searched terminal |  | The newest row |
| `finding`, "At most 10,000 matches are counted": counted from the newest |  | A letter that stands everywhere (its THEN names the last `e` now), and The steps at the limit |
| `finding`, "A step takes in what was written meanwhile": after another numbering of the rows the step makes the newest match the current one |  | The rows get another numbering (the middle match is the current one now) |
| `finding`, "The current match is in view and not under the bar": as near to the middle as the ends of the history allow, at the newest end |  | The match stands near the end of the screen |
| `finding`, "Escape closes the find bar and leaves the view": no match is marked any more, with the background of the current match |  | The person found what they looked for (its THEN names the colour of a selection now) |
| `finding`, "The field takes the keys that it uses and no other": `cmd+c` among the keys that the field takes |  | The text of the field is copied |
| `finding`, "The field takes the keys that it uses and no other": Enter, Shift with Enter, Escape and `cmd+f` among the keys that the field takes |  | The keys of the find bar itself |
| `attention`, "A tab calls when it begins to ask and nobody looks at it": while nobody looks at the tab in this app, with a viewer on another device that looks at it |  | The tab is looked at on another device |
| `settings`, "The settings offer the options that can be chosen": `고르기` of the row `글꼴` opens a menu of the installed fonts of one width |  | The fonts that are offered |
| `settings`, "An agent opens in the folder of the configuration": with the start command of a new tab |  | The options set the commands |
| `settings`, "A guide for the agent lies in the folder": before it opens the file or the agent |  | The guide is there before anything opens |
| `finding`, "The find bar opens over the terminal that has the keyboard": `cmd+f` while the settings are open | While the settings are open, both close them and open the find bar over the terminal that had the keyboard before the settings were opened. Without such a terminal the settings stay and nothing opens. | The settings are open over a tab, and The settings are open without a tab |
| `finding`, "A match is the text itself, whatever its case": `가` is found in `각` | both texts are compared in their composed form, so a syllable does not match the beginning of another one. | A syllable that begins as another one |
| `finding`, "A match is the text itself, whatever its case": matches that overlap | Matches do not overlap: the search goes on behind the end of a match. | Places that overlap |
| `finding`, "At most 10,000 matches are counted": steps with more than 10,000 matches | The steps go through the counted matches alone and go round among them, so the older ones are not reached. | The steps at the limit |
| `finding`, "New output leaves the count and the view until the next step (was: New output changes nothing before the next step)": a mark stays on other text that the program wrote over a match in view | The marks follow the output: a mark stands only where the text of its match stands in the rows as they are drawn. | The program writes over a match in view |
| `finding`, "The bar goes to the last rows when it would cover the current match": the bar stays at the last rows and covers the next match | This is decided anew for each match that becomes the current one, so the bar goes back to the first rows when it would not cover the current match there. | The next match stands under the bar at the last rows |
| `finding`, "The matches in view are marked without a colour of their own": a selection from before stays on the colour of the current match | A selection of the searched terminal ends when the find bar opens, so no other text has that background. | A word was selected before |
| `finding`, "The find bar closes when its terminal leaves the keyboard": `cmd+j` or `cmd+shift+j` moves the keyboard while the bar stays | The find bar closes when the person clicks into a terminal or moves the keyboard to the other terminal of the tab by a key | A key moves the keyboard to the drawer |
| `finding`, "The find bar closes when its terminal leaves the keyboard": a renaming begins while the bar stays | The find bar closes when the renaming of a tab begins; So no other text field of the app is open beside that of the find bar. | A tab is renamed |
| `finding`, "The field takes the keys that it uses and no other": a pasted text of several lines is joined | Of a pasted text of several lines it takes the first line alone. | Several lines are pasted into the field |
| `attention`, "A tab calls when it begins to ask and nobody looks at it": the shown tab behind the settings counts as looked at | While the settings stand in the place of the terminals nobody looks at the shown tab, so it calls as a tab that is not shown does, and its `done` is not marked as seen. | The settings stand over the shown tab |
| `attention`, "A tab calls when it begins to ask and nobody looks at it": another kind of `blocked` does not call again | Each kind of `blocked` is a status of its own for this. | Another kind of waiting |
| `attention`, "A notification gives the name, the place and the state of its tab": macOS shows no banner while hanji is in front | The app asks macOS to show it as a banner also while hanji is in front. | hanji is in front |
| `attention`, "A tab has one notification at a time": the notification keeps the words of the kind before | Another kind of `blocked` is another status here too. | Another kind of waiting while the tab calls |
| `attention`, "The mark in the Dock is the count of the tabs that call": the mark keeps the count of the computer that was left | Only tabs of the computer that the window shows are counted. In the requirement on the end of a call: The calls belong to the computer that the window shows: when the window changes to another one, the calls of the tabs of the first end. | Another computer is shown, and The window shows another computer for a while of the requirement A call ends when the tab is looked at, asks no more or is closed |
| `attention`, "A click on a notification shows its tab": the drawer gets the keys after the click | shows the tab with the keyboard in its agent terminal, also when the drawer of the tab had it last. | The drawer had the keyboard last |
| `settings`, "The settings close for the terminals": `cmd+w` closes the tab or the drawer behind the settings | `cmd+w` closes no tab and no drawer while the settings are open. | The key to close is pressed |
| `settings`, "The settings offer the options that can be chosen": `크게` steps from the size of the option after `cmd+=` | The row `글자 크기` shows the size that the window draws, and a choice steps from that size. The size that `cmd+=` or `cmd+-` gave the window for now ends with the choice. | The size is changed after a key changed it |
| `settings`, "`settings.scm` holds one form with the chosen options": a call in the form is replaced by its value | When the file may not be read, or holds something other than one `set-options!` form with written values, such as a call in the place of a value, a choice changes nothing. | A value is a call, of the requirement A `settings.scm` that holds something else is not written over |
| `settings`, "A reader finds `settings.scm` whole": a choice puts a plain file in the place of a symbolic link | When `settings.scm` is a symbolic link, the file that it points to is written in this way, and the link stays. | The file is a symbolic link |
| `settings`, "The guide says how the configuration is changed": the guide keeps the old path after the app was moved | An `AGENTS.md` that holds exactly what hanji wrote for another path of the program is written anew with the path of the program that runs. A guide that a person changed is left as it is. | The app was moved after it wrote the guide, and The app was moved after the person added to the guide, of the requirement A guide for the agent lies in the folder |
| `settings`, "An agent opens in the folder of the configuration": the tab of the agent for the settings gets the resume command too (from the sorting alone) | open a tab in `~/.config/hanji/` with the start command and the resume command of the options, as a tab in a chosen folder gets them | The options set the commands |
| `settings`, "A value that cannot be kept is told": a choice that is not kept has one of two reasons (from the sorting alone) | When the file or its folder cannot be written, the value in force stays, the choice is refused with `not-saved`. In the requirement on something else: It is refused with `not-read`. | The folder cannot be written to, and The disk is full; for `not-read` A value is a call, and The file may not be read, of the requirement A `settings.scm` that holds something else is not written over |
| `finding`, "The field takes the keys that it uses and no other": contradiction: every other key does nothing, while a binding such as Control-G runs before the find bar | Another key that a binding of the configuration or an item of the menu has goes there, in the order of the requirement `A key goes to one place` of the spec `window`. Each other key does nothing. | A key without Command that the configuration binds |
| `attention`, "The settings say that macOS does not allow the notifications": contradiction: the name of the file, or the default configuration, in place of the sentence on the refusal | The sentence also stands there when a file of the person sets the option or the default configuration is chosen, in place of the words that the spec `settings` has for these. | The option is not chosen in the settings |
| `settings`, "The settings offer the options that can be chosen": contradiction: `고르기` of the row of the folder while another computer is shown | While the window shows another computer, `고르기` in the row `새 탭의 폴더` opens no panel, and the notice of the spec `tabs` for the folders of another computer is shown. | A folder is asked for while another computer is shown |
| `settings`, "A chosen value is kept in `settings.scm`": contradiction: a choice in force within 2 seconds while a file of the person fails to load | While a file of the person fails to load, the choice is kept in the same way, the configuration in force stays, as the spec `lisp` says, and the choice comes into force when the files load again. | A file of the person fails to load |
| `lisp`, "The app places the find bar and the settings": each is built only while it is shown, with the other one open |  | One of the two is open |
| `lisp`, "The part `:find-bar` gets a table of the search": the function takes the view |  | The view of a find bar |
| `lisp`, "The part `:settings` gets a table for each option": the function takes the view |  | The view of the settings |
| `lisp`, "The part `:settings` gets a table for each option": `:refused` is `#f` for `:notifications` while macOS allows them |  | macOS allows the notifications |
| `lisp`, "The part `:settings` gets a table for each option": the value of `:font-size` after `cmd+=` | `:value`: the value in force, which for `:font-size` is the size that the window draws; `(set-font-size! size)`: until the app ends, the option changes or a `:font-size` that `save-option` wrote comes into force | A key made the text larger; for the size that ends with a choice: The size that the option has already is chosen, of `Operations on the app act on this window only` |
| `lisp`, "The find bar holds the place of its field once": the look of the field in the rectangle of its text | in whose rectangle the app draws the field with the size and the colour of that text | The look of the field |
| `lisp`, "`hanji check` builds the find bar and the settings with what they may get": `:find-bar` with each view |  | A find bar or settings that fail with one view |
| `lisp`, "`hanji check` builds the find bar and the settings with what they may get": `:settings` with each view |  | A find bar or settings that fail with one view |
| `lisp`, "`hanji check` builds the find bar and the settings with what they may get": a find bar that fails only while the count is not known yet passes the check | and with one tab and the text `error` with a count that is not known yet, with no match, with the second of three matches, and with more matches than are counted | A part that fails with one of the other arguments |
| `lisp`, "`show-menu` offers commands in a menu of macOS": gives `#t` at once |  | The command does not wait for the user |
| `lisp`, "`show-menu` offers commands in a menu of macOS": 1 to 64 entries are taken |  | The least and the greatest count of entries |
| `lisp`, "`show-menu` offers commands in a menu of macOS": a configuration comes into force under an open menu or panel | When a configuration comes into force, an open menu of `show-menu` or of `choose-font` and an open panel of `choose-folder` close, and no command runs for them. | A file is saved under an open menu or panel, of the new requirement `A menu and a panel close when a configuration comes into force` |
| `lisp`, "`open-find` opens the find bar": `(open-find)` while the settings are open | While the settings are open, it closes them and opens the find bar over the terminal that had the keyboard before they were opened. Without a tab, also under open settings, it is refused with `no-tab-shown`. | The settings are open beside a tab; The settings are open without a tab |
| `lisp`, "`choose-folder` lets the user choose a folder in the panel of macOS": the window changes to another computer under an open panel | a panel that is open when the window changes to another computer closes, and the command does not run | The window changes to another computer under an open panel |
| `lisp`, "`choose-font` lets the user choose a font of one width in a menu": the arguments stand before the family |  | A font is chosen |
| `lisp`, "`choose-font` lets the user choose a font of one width in a menu": a command that does not exist, for `choose-font` and for `choose-folder` | The name of a command that does not exist is the error that `:on-click` gives. | A font is asked for with a command that does not exist; A folder is asked for with a command that does not exist, of `choose-folder` |
| `lisp`, "`save-option` keeps a value for the settings": a value is saved while a file of the user fails to load | While a file of the user fails to load, the value is written and the call gives `#t`. The configuration in force stays, as the requirement `A failing configuration at a reload leaves the one in force` says, and the value comes into force when the files load again. | A value is saved while a file fails to load |
| `lisp`, "`open-tab-in-configuration` opens a tab in the folder of the configuration": the tab is asked for without a resume command | opens a tab in the folder of the configuration, with the start command and the resume command of the options, and gives its `:id` | A key of the user opens the tab |
| `lisp`, "A refusal that a command ends with is shown": one reason of `save-option` for two texts | with `not-saved` when the file or its folder cannot be written, and with `not-read` when the file may not be read or holds something other than one `set-options!` form with written values, such as a call in the place of a value | The app cannot read the file of the settings; The file of the settings cannot be read, of `save-option` keeps a value for the settings |
| `lisp`, "The Lisp reaches nothing but the operations": what `choose-folder` and `choose-font` give of the computer |  | What is given of the folders and the fonts of the computer |
| `lisp`, "A refusal is a value with a reason": `refused?` tells a refusal from other values |  | A command tests a result that is no refusal |
| `lisp`, "A refusal is a value with a reason": the reasons of the holder and the nine of the app |  | Reasons of the holder and of the app |
| `lisp`, "Options set what is not drawn by a part": `~/` is the home folder on the computer of the holder |  | The home folder of another computer |
| `lisp`, "Options set what is not drawn by a part": the size goes up to 72 |  | The ends of the size and of the opacity |
| `lisp`, "Options set what is not drawn by a part": a table with some of the five colours |  | A table with some of the colours |
| `lisp`, "Options set what is not drawn by a part": the opacity goes up to 1 |  | The ends of the size and of the opacity |
| `lisp`, "Five parts describe the window": `define-part` sets `:find-bar` and `:settings` |  | The user writes the find bar and the settings |
| `lisp`, "Five parts describe the window": the second argument of the last two |  | The user writes the find bar and the settings |
| `lisp`, "Five parts describe the window": an `:agent-list` that is not placed is not shown and not built |  | A window without an agent list |
| `lisp`, "A node is made by a function of its kind": what `:find-field` does |  | The text in whose place the field stands |
| `lisp`, "A request that gets no answer any more is refused at once": the log says that the connection ended before the answer |  | The answer did not come by the closing of a handover; The holder is lost while a command waits |
| `lisp`, "`hanji write-default` writes the default configuration as files": into a folder that is there and empty |  | The names of the written files |
| `components`, "The find bar holds the text that is looked for and its count": the gap, the height and the padding of the box |  | The shares of the box and of the count |
| `components`, "The find bar holds the text that is looked for and its count": the box takes two parts and the count one |  | The shares of the box and of the count |
| `components`, "The choice shows one value that can be chosen": the padding and the corners |  | A chosen value and another one |
| `components`, "The choice shows one value that can be chosen": the size and the colour of the words |  | A chosen value and another one |
| `components`, "The row of a setting shows a name, what holds and what can be done": the children are centred in the height |  | A row with choices |
| `components`, "The row of a setting shows a name, what holds and what can be done": the gap between the lines and the choices |  | A row with choices |
| `components`, "The row of a setting shows a name, what holds and what can be done": the gap between the two lines |  | A row with choices |
| `components`, "The settings hold a head and a row for each setting": as high and as wide as their place, on the panel |  | The places and the look of the settings |
| `components`, "The settings hold a head and a row for each setting": the padding of the head |  | The places and the look of the settings |
| `components`, "The settings hold a head and a row for each setting": the size, the weight and the colour of `설정` |  | The places and the look of the settings |
| `components`, "The settings hold a head and a row for each setting": `닫기` at the right |  | The places and the look of the settings |
| `components`, "The settings hold a head and a row for each setting": the padding of the region and the gap between the rows |  | The places and the look of the settings |
| `components`, "The settings hold a head and a row for each setting": the button `열기` in the last two rows |  | The settings of a person without a configuration |
| `components`, "Each button of the settings runs its command": buttons are read without the setting that they belong to | The buttons are built with the name of the setting, so that each is read as the button of its row. / The `:label` of a button with the name of a setting is that name, a space and its words. | The names of the buttons, of `The row of a setting shows a name, what holds and what can be done`; A button of a setting, of `The button runs one command and is named by its words` |
| `components`, "The second line of a setting says what holds": refused notifications while a file or the default configuration sets the option | shows the first of these that holds: for refused notifications that are on, `시스템 설정의 알림에서 hanji를 켜 주세요`; for `:default-configuration` …; for a file of the person …. Under `:default-configuration` and for an option that a file of the person sets the row has no choice and no button, whatever its second line shows. | Refused notifications that the settings cannot turn off; Refused notifications that a file turns off |
| `catalog`, "An entry stands as proposed or as ready": a ready pattern names its function and an example |  | A ready pattern without its function or its example |
| `catalog`, "An entry stands as proposed or as ready": a proposed pattern has no function, example or token |  | A proposed pattern; A proposed pattern with code |
| `catalog`, "An entry stands as proposed or as ready": the other fields of a ready entry name ready entries |  | Each other field that names a proposed entry |
| `catalog`, "A field that says what an entry is made of names entries of its layer": a number of another layer in the `tokens` of a pattern |  | A number of another layer |
| `catalog`, "A field that says what an entry is made of names entries of its layer": the field and the number for a component that holds itself |  | A component that holds itself |
| `catalog`, "A pattern and a component name their examples": the example for states in another order |  | The states in another order |
| `window`, "An open menu gives way to another holder and to a question": a menu or the folder panel that is open when a saved configuration comes into force | A menu of a command closes without a choice when the window changes to another holder, when an open question comes, and when a saved configuration comes into force. | `A configuration comes into force`, `The folder panel is open` |
| `window`, "A drag of a node that names a tab moves the tab": a question of the app that opens during a drag, which takes every key while the drag takes Escape | Escape ends the drag, and so do a change of the window to another holder and a question that the app opens. | `A question opens during the drag` |
| `attention`, "The settings say that macOS does not allow the notifications": nothing says what the row `알림` shows while macOS has no answer of the person | While macOS has no answer of the person the row shows no sentence. In the requirement on the permission: When the question went by without an answer, the app asks again at the first call after its next start. | `The person did not answer`, and `The question went by without an answer` of "macOS is asked for the permission at the first call" |
| `attention`, "A tab calls when it begins to ask and nobody looks at it": a `done` of the shown tab behind the open settings, which the holder counts as seen through the `looking` of the window | The app sends the holder a `looking` that gives its window as not in front when the settings open, and one that gives it as it is when they close. | `The holder is told that nobody looks` |
| `finding`, "The find bar opens over the terminal that has the keyboard": `찾기` chosen in the menu while the field for the name of a tab is open | While the name of a tab is edited, the item ends the renaming without a change of the name and opens the find bar. | `The name of a tab is being edited` |
| `finding`, "New output leaves the count and the view until the next step": a new occurrence of the searched text in view, written after the count | Text that was written since the count gets no mark before the next step. | `The program writes the word into the view` |
| `lisp`, "`choose-folder` lets the user choose a folder in the panel of macOS": how the home folder itself is given | a folder in the home folder as one that starts with `~/` and the home folder itself as `~/` | `The home folder itself is chosen` |
| `settings`, "A value that a file of the person sets is not chosen in the settings": the size that the row `글자 크기` shows after `cmd+=` while a file of the person sets it | The row of an option that a file of the person sets shows the value that the file sets and the name of that file. In `lisp`: `:value` is the size that the window draws for a `:font-size` that can be chosen in the settings. | the scenario on an `init.scm` that sets the size while a key changed it for now |
| `lisp`, "`hanji write-default` writes the default configuration as files": the examples, which the default configuration declares too | | `The written files are used as a configuration` names the examples |
| `components`, "The find bar holds the text that is looked for and its count": nothing while the number is not known, for a text that is not empty | | `What the count shows` names such a text |
| `components`, the same requirement: three parts and two, whatever they hold, for a long text in the field | | `A long text in the field` |
| `components`, the same requirement: the count stands higher than the words in the box | The box and the count are centred in the height of the bar. | `The box and the count at one height` |

Asked:

- none. Each behavior that nothing written answered is a detail, and the section "Details that the review of the scenarios settled" holds what was settled for it, with the rule that it follows.

Dropped:

- `tabs`, "The button `열기` opens a menu of folders": and `cmd+o`, open a menu. Shown by `The menu of the folders is asked for` of `The default keys act on tabs`
- `tabs`, "The button `열기` opens a menu of folders": the button `열기` beside `새 탭`. Shown by `The second button` of `The agent list holds one row a tab above its buttons` in the delta `components`, with `A list with two tabs` there for the place of `새 탭`
- `tabs`, "A new tab runs the start command in the set folder": a person may choose another folder for one tab. Shown by `A folder that was used before` of `A person opens a tab in another folder`
- `window`, "A click is a press and a release on one node": and no drag of a tab began between them. Shown by `The row comes back to its place` of `A drag of a node that names a tab moves the tab`
- `window`, "A key goes to one place": an open menu of a command. Shown by `Keys under an open menu` of `An open menu takes the keys and holds up nothing else`
- `window`, "A key goes to one place": a key with Option while a composition is open. Shown by `An Option key that the input method takes` of `Option is Alt unless the description says otherwise` in the main spec `window`

Not searched: each sentence and each scenario of the table Added. The deltas hold 131 requirements and 619 scenarios after it.
