# Design

## Context

A window of hanji is two programs. `hanji-app` decides what is drawn and what a key does, and the window program draws and tells what the person does. On Windows the window program is `crates/hanji-window`. It draws the pictures and tells the state of the window, keys, text, the answers to pictures and the measures of the fonts, and nothing else.

What the code shows today:

- `hanji-app` matches a pressed key to a bound command and to a menu entry itself, by the four held keys and the code or the Latin sign of the key (`crates/hanji-app/src/session/typing.rs`, `crates/hanji-configuration/src/keys.rs`). No menu has to be on screen for a key of a menu entry.
- The 19 default keys on tabs are lines of `configuration/keys.scm`, each with `cmd`. The keys of the menu entries, the keys of the find bar and the key that confirms a question are with `cmd` too, and the last two are fixed in `hanji-app`.
- On Windows no key carries the bit of `cmd`: `crates/hanji-window/src/typing.rs` knows Shift, Control and Alt.
- `hanji-app` takes a double click on a node from the times of two clicks, and a selection of a word or of a line from the count of clicks that the window program tells (`crates/hanji-configuration/src/clicks.rs`, `crates/hanji-app/src/selecting.rs`).
- The end of a selection writes the clipboard by default (`configuration/options.scm`).
- On Windows `hanji-app` answers a read of the clipboard itself, right after it sent the order (`crates/hanji-app/src/pipe/passed_over.rs`, `crates/hanji-app/src/main.rs`).
- The window program tells the scale 1 and the pixels of the window as its size (`crates/hanji-window/src/windows/desk.rs`). The crate `windows-window` makes the process aware of the scale of each display, so Windows does not stretch the picture.
- `hanji-app` lays nothing out while the cell in points times the scale is not the cell in pixels (`crates/hanji-app/src/drawing/grid.rs`), and takes the measures of the fonts under the number of the last order of fonts alone (`crates/hanji-app/src/fonts.rs`).
- The default configuration is one set of files for every system. It names the families Menlo and Apple SD Gothic Neo (`configuration/options.scm`), and `hanji-app` shows the notice of a missing family when the families that the window program uses are not those (`crates/hanji-app/src/fonts.rs`).
- A folder of a configuration is taken when it begins with `/` or `~/` (`crates/hanji-configuration/src/options.rs`). The holder asks whether a path is absolute as its system says (`crates/hanji-holder/src/programs/named.rs`).
- The painter of Windows leaves out the outline, the text field, the turning sign and the place of the input (`crates/hanji-window/src/windows/painter.rs`).
- `winsafe` gives the clipboard, the capture of the mouse, the leaving of the pointer, the time of a double click, the dots of an inch of a window and the place of a window without `unsafe`. It gives nothing of the input method.

## Decisions

### Control and Shift together are `cmd`, and the window program says so

While Control and Shift are both held, `hanji-window` tells a key with the bit of `cmd` and without the bits of control and of shift. Alt beside them is told as the bit of shift.

Reason: every key of hanji that names `cmd` then works on Windows with no second list: the 19 lines of the default configuration, the keys of the menu entries, the keys of the find bar and the key that confirms a question. A configuration of a person that names `cmd` means the same act on the three systems, so one file serves all of them. Control with Shift is what Windows Terminal, WezTerm and kitty take for the acts of the terminal itself: a new tab, closing, a copy, a paste and the find bar have these keys there.

Rejected: a default configuration of its own for Windows, with the keys of Windows Terminal one by one. The keys that are fixed in `hanji-app` would need a second form, and a file of a person would mean two things on two systems. Alt as `cmd`: Alt is the Meta of the programs in a tab, and the spec sends it as option. The key of Windows: Windows takes it with most letters.

Rejected: the mapping in `hanji-app`. The window program of each system already turns what its system gives into the bits of hanji, and the app stays the same on the three systems.

Cost: a key with Control and Shift reaches no program, and three control characters are typed with Shift on a keyboard of the United States. The proposal names them. A key of macOS with `cmd` and option has no form on Windows; no default key is one.

### The window program counts the presses

`hanji-window` gives each press the count of presses of that button that came one after another, each within the time of a double click of Windows and within the distance that Windows has for one. After 3 the count is 1 again.

Reason: `hanji-app` selects a word and a line by that count, as macOS gives it. The time and the distance are settings of the person in Windows.

Rejected: the message of Windows for a double click. It tells a second press alone, and a third press comes as a plain one.

### The mouse is held from a press to its release

`hanji-window` captures the mouse at a press and lets it go at the release of the last held button.

Reason: a drag that leaves the window scrolls the terminal, and a release goes where its press went, as the spec `window` says. Without the capture Windows tells neither the moves nor the release outside the window.

### The wheel is told in lines

A notch of the wheel is told as the lines that Windows scrolls for a notch, read from the setting of the person, and a part of a notch as that part of them.

Reason: `hanji-app` takes lines and turns them into rows by the height of a cell. A wheel of Windows gives notches and no points.

Cost: a wheel that turns sideways is not told. `hanji-app` reads no such turn.

### The clipboard is answered by the window program, and the app waits

`hanji-window` writes and reads the clipboard of Windows with `winsafe`, and `hanji-app` no longer answers a read itself on Windows. The window program reads the files first, then the text, as the window program of macOS does.

Reason: the app answered itself because the window program passed the order over. An answer of its own would come before the real one and close the question.

### A file is pasted between double quotes when its path holds a space

Reason: the single quotes of a POSIX shell, which macOS writes, are no quotes for `cmd.exe` and mean another thing in PowerShell. Double quotes are read by both, and a path of Windows holds no double quote.

Cost: a shell of WSL reads the path of Windows as a text and not as a file of its own. A path for such a shell belongs to the unit of the tabs of WSL.

### The scale is the dots of an inch of the window by 96

`hanji-window` tells that scale, tells its size in points, makes the fonts at the size of the order times the scale, and gives the cell in points as its whole pixels by the scale. When Windows tells that the dots of an inch changed, it sets the size of the window to its points times the new scale, and then tells the state and the measures again under the number of the last order of fonts.

Reason: the places of a picture are in points, and `hanji-app` asks that the cell in points times the scale is the cell in pixels. The order of the two messages is that of macOS.

Rejected: the size that Windows proposes in that message. It is read through a pointer, which needs `unsafe`. The size in points times the scale is the same size but for the rounding of the frame.

### The smallest size is put back after the change

When the person lets go of an edge and the picture is smaller than 480 by 320 points, `hanji-window` sets it to that size.

Reason: Windows asks for the smallest size in a message whose answer is written through a pointer, which needs `unsafe`. The crates in use offer no other way.

Cost: the window is seen smaller than its smallest size during the drag. The proposal says so.

### The values of the default configuration that differ by system stand in one file for each system

The default configuration gets one file that holds the described families of the fonts, and `hanji-app` ships the form of that file for the system that it is built for. On Windows the file describes no family. A folder is checked as the system of the build writes it: on Windows an absolute path of Windows or `~`, alone or before `\` or `/`.

Reason: with no described family the window program takes Cascadia Mono, then Consolas, as the spec says, and `hanji-app` has no family to miss. Naming Cascadia Mono in the default would show the notice on a Windows without it. The holder already takes an absolute path as its system says.

Rejected: a value that the configuration asks at run time for the name of its system. One value differs today, and a file for each system needs no new form of the language.

The font of Hangul that the default configuration puts after a chosen family stands in that file too: Apple SD Gothic Neo on macOS, and Malgun Gothic on Windows, which every Windows 11 has.

### The build to download is optimised, static in its runtime, and made on `develop` alone

The workflow builds the three programs with `--release` and with the runtime of C linked in, on a push to `develop`, and keeps them as one artifact.

Reason: a person looks at hanji as it will run, and a Windows without the runtime of Visual C++ starts it. A run for a pull request stays as long as it is.

Rejected: a release of GitHub with the file. A release is a promise to people outside, and installing and signing are a later unit.

### What stays out, and why here

- The menus and the panel of folders need a menu of Windows that is open while the window program goes on reading `hanji-app`. That is a design of its own.
- Hangul at the cursor needs the calls of the input method, which `winsafe` lacks. A trial comes before its design.
- Opening a link and minimising are two orders more, and the look of a person does not rest on them.

## Details that the review of the scenarios settled

Each is a detail of Windows that no sentence answered before the review. The spec `window` answers the first two for macOS, and the others follow what Windows gives.

- Of a text that is longer than its field, the part with the cursor is drawn, as the spec `window` says of a name.
- When the window stops being active while a modifier is held, the app is told that none is held. Windows tells a window nothing of a key that is released elsewhere, and the bit of `cmd` would stay.
- A key for which the layout gives a letter with Control and Alt is typed text. Windows tells the key AltGr as Control with Alt, and the letters of such a layout come before the keys of `cmd`.
- A key that names `cmd` with `opt` or with `ctrl` has no keys on Windows.
- Two presses are at one place within the distance that Windows has for a double click.
- A part of a notch is told as that part of the lines, and `hanji-app` adds the parts up. Where Windows scrolls a screen for a notch, a notch is the rows of text that fit the picture.
- A clipboard that another program holds is tried again for up to 200 ms, for a write and for a read. Programs open the clipboard for a moment when its content changes.
- A path is pasted bare when it holds letters, digits and `\`, `/`, `:`, `.`, `-`, `_` alone, and between double quotes otherwise, so that `&`, `^` and brackets do not reach a shell as signs.
- A change of the scale by a setting of the person is told as a move to another display is. Windows sends the same message for both.
- On a display with less room than 1200 by 800 points, the window opens no larger than the room beside the taskbar.
- An absolute path of Windows is one on a drive, with `\` or `/`, or one of a share. `Path::is_absolute` of Rust says so on Windows, and the holder asks the same.
- In a line and in a text of the configuration a `\` is written twice, as the spec `lines` says of a text, or the path is written with `/`.
- A change of `configuration/` starts the workflow: `hanji-app` builds those files into the program, so the tests and the build to download depend on them.
- The artifact is kept only when every step before it passed.
- The libraries that the programs load are compared with a list of the libraries of Windows that the test holds.

## Details that the build settled

- `hanji lines` prints no line for an option that the default configuration sets to an empty list. On Windows the families of a font are such an option, so 11 lines of options are printed there and 12 on macOS. Rejected: a line `set font-families` without a value, which a file of lines leaves out as a fault, so the output would no longer be a file of lines that passes `hanji check`.
- Two presses are at one place when the second lies within the area that Windows has for a double click around the first, which is half of its width each way.
- The lines that Windows scrolls for a notch are read from the registry of the person, at the start and when Windows tells that a setting changed. The call that asks Windows for them is `unsafe` in `winsafe`.
- The time of a press is the time at which the window program handles it. `winsafe` has no call for the time of the message.
- Control with the left button stays a secondary click on Windows, as the message of the mouse counts it for every system. A press of that kind on a row shows no tab. What a secondary click is on Windows belongs to the unit of the menus.
- The scale of a change is read from the message that tells it, and the window program reads the size of its window back itself, so that the scale and the size are told in one state.
- At another scale the window keeps its middle, with its corner inside the room of the display. Rejected: keeping the corner, which can send a window that shrinks back to the display that it left.
- A window that is put back to its smallest size is moved inside its display. A maximised window is not resized.
- The count of columns of a tab holds across a change of the scale only where the cell rounds alike at both scales. It holds for the font and the size of the default configuration.
- A read and a write of the clipboard are tried again on a timer of the window, every 10 ms, so the window goes on meanwhile without a thread of its own. The orders are done in the order in which they came, each with its own 200 ms. A program that holds the content of the clipboard and hangs can still hold the window during a read; only a thread would avoid that, and the window program has none.
- The bytes that a paste may hold count the paths of files too, as on macOS.
- The field of a name has no outline around it. The scenario "The field of a name" said that it has one, which neither its requirement nor the spec `window` says and no program draws, on macOS or on Windows; the scenario now says what the requirement says.
- A pasted text of several lines runs each line that has the end of its line, and leaves a last line without one at the prompt, as a paste does in any terminal. The scenario "Several lines" says that each of its two lines has its end.
- The runtime of C is linked in statically by a variable of the workflow that names the target of Windows alone, because the lint of the repository refuses flags of the compiler in a file of cargo configuration. A build on a computer of a person is not static.
- The libraries that the three programs load are read from the import table of each file and compared with a list that the test holds, on the programs of each run and again on the programs to download.
- A path between double quotes is still read by `cmd.exe` where it holds `%NAME%`, and by PowerShell where it holds `$` or a backtick. Quotes that fit the shell of the tab are left to a later unit.

## The questions of the design levels

This unit touches the levels code, architecture and screen. The picture is the one that `hanji-app` sends on macOS, so the levels layout, content and catalog decide nothing new, and the level web is not touched.

| Level | Question | Answer | Where it is checked |
| --- | --- | --- | --- |
| Code | Is the responsibility clear? | `hanji-window` turns what Windows gives into the messages of hanji: the held keys, the count of presses, lines of the wheel, points. `hanji-app` decides what they do | `windows`: "The bits of the two forms", "A fourth press" |
| Code | Are external values kept apart? | A message of Windows is read once, in `happening.rs`. The bytes of the clipboard are turned into text or paths once | `windows`: "Files", "Neither text nor files" |
| Code | Does success also hold on the combined path? | The tests of the three programs press keys and buttons in the real window | `windows`: "A new tab", "A press on a row", "A paste" |
| Architecture | Who owns the data and the rules? | The app owns the keys and their acts on the three systems. The window program owns what the system calls Control, a click and a scale | `windows`: "A key of cmd with shift" |
| Architecture | Do the dependencies point in the intended direction? | `hanji-window` depends on the form of the messages alone. The file of the default configuration for a system is chosen at the build | `windows`: "The default configuration of macOS" |
| Architecture | What is compatible? | The messages are those of macOS. The default configuration of macOS gives what it gave | `windows`: "The default configuration of macOS", and the tests of macOS |
| Architecture | How far does a failure reach? | A clipboard that cannot be written is told and changes nothing else | `windows`: "A clipboard that another program holds open" |
| Architecture | Does a later step put right in silence what the product itself sent unfinished? | No. The app no longer answers for the window program where the window program answers | `windows`: "A paste" |
| Screen | Do the current state and the available actions match? | A key of `cmd` that nothing takes reaches no program, as on macOS. A secondary click does nothing until the menus are there, and the proposal says so | `windows`: "A key that nothing takes" |
| Screen | Do screen transitions hand over input correctly? | The press that makes the window active acts on nothing, and a release goes where its press went | `windows`: "The press that activates", "A release outside the window" |

## Risks

- The computer of GitHub has one display at 100%, and its scale cannot be changed within a run. The scenarios at 150% are shown by tests that give the window program a scale, and by the look of a person.
- The tests that play the mouse move the pointer of the desktop of the run. A window of another program in front takes the presses, as the risks of the first unit on Windows say of keys.
- A key with Control and Shift that an input method of Windows takes for itself, such as a key that changes the layout, may not reach the window. Windows has such keys in its settings of languages.
- The clipboard of Windows can be held by another program for a moment. A write that fails is told to the app and logged, and the selection is not copied.

## Not verified

| What is not known | What shows it |
| --- | --- |
| How the text, the pointer and the wheel feel on a Windows computer in use, and on a display at 150% | The look of a person at the build to download |
| Whether the keys with Control and Shift reach the window with the Korean input method of Windows on | The test of the Korean input method in the workflow, and that look |
| Whether Windows asks before it starts the downloaded programs, and in which words | That look |
| The time of a frame and the memory on Windows | A later unit |

## Domains read

`domains/windows-app-windows` of Home: the keys and the Korean input, drawing text, and the ways to a window. `domains/pty` was read for the first unit on Windows and is not touched here.

## Scenario review

One run searched the 16 requirements and 62 scenarios of the delta `windows`. It returned 74 clauses, 19 of them not shown (7 with no scenario, 12 in part), and 17 behaviors. The delta holds 17 requirements and 95 scenarios now.

A second run searched the requirement "`hanji lines` prints the lines of the default configuration" of the delta `lines`, which the build brought into the unit, with its 6 scenarios. It returned 12 clauses, 5 of them shown in part, for macOS and not for Windows, and no behavior.

Ended: 2026-12-27T19:57:08Z

Ended: 2026-12-27T22:50:31Z

Cut:

- Kept under their names: the four scenarios of "`hanji lines` prints the lines of the default configuration", which the delta modifies.
- Reworded: the scenario "The lines of the default configuration" names macOS, because the count of 12 lines of options holds there and not on Windows.
- Written: the scenarios "The lines on Windows" and "The output on Windows is a file of lines", for the option that has no line where the default configuration sets it to an empty list.

- Split: the requirement "Control and Shift together are cmd on Windows" stated two behaviors, the bits of a key and the telling of the keys of the modifiers. The second is now the requirement "The keys of the modifiers are told on Windows", with the scenarios "Control, then Shift", "Alt" and "A link under the pointer".
- Split: the requirement "The window program of Windows tells what the mouse does" stated three behaviors. The count of presses is now the requirement "A press on Windows holds the count of the presses", and the wheel is the requirement "A turn of the wheel is told in lines on Windows".
- Split: the requirement on the clipboard stated three behaviors. It is now "The clipboard of Windows is written on an order", "The clipboard of Windows is read on an order" and "A file is pasted on Windows as Windows writes its path".
- Split: the requirement "The sizes on Windows are in points of the scale of the display" also stated the first and the smallest size, which are now the requirement "The window of Windows opens at 1200 by 800 points and does not stay under 480 by 320".
- Split: the requirement on the default configuration stated two behaviors, the families and the folders. They are now "The default configuration on Windows describes no family of a font" and "A folder of a configuration on Windows is a path of Windows".
- Split: the requirement "The programs of develop are kept as a file to download" also stated which libraries the programs load, which is now the requirement "The programs to download need nothing installed".
- Written: the scenario "Another count of lines", for the lines of a notch that Windows sets and for a turn the other way.
- Written: the scenario "Files before text", for the order in which the clipboard is read.
- Written: the scenario "Text at 150%", for the fonts and the places that are drawn at the scale.
- Written: the scenario "A window that is too narrow alone", for the width and the height that are each put back by itself.
- Written: the scenarios "The families of macOS" and "A folder of macOS", for the clauses that macOS stays as it was.
- Reworded: the scenarios "A display at 100%" and "A display at 150%" name a size of their own, so that they show the size in points apart from the first size.
- Kept under their names: the three scenarios of "The window program of Windows draws the picture that hanji-app sends" and the ten of "The window program of Windows sends what the person types", which the delta modifies.

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| The cursor behind the text before it, shown in part | | "A cursor inside the text" |
| A name that is longer than its field is drawn from its start, with the cursor unseen | "Of a text that is longer than its field, the part with the cursor is drawn", after the spec `window` | "A text that is longer than its field" |
| A key of `hanji-app` that names `cmd`, shown in part | | "A key of hanji-app itself" |
| A key with `cmd` and `opt` has no keys on Windows, and nothing says so | "A key that names `cmd` with `opt` or with `ctrl` has no keys on Windows", and a cost of the proposal | "A key of cmd with opt" |
| A letter of AltGr with Shift is told as `cmd` with shift | "A key for which the layout gives a letter with Control and Alt … is told with that letter as text" | "A letter of AltGr" |
| The bits of a modifier counted as for `cmd`, shown in part | | "Alt beside the two" |
| A release in another window leaves `cmd` held | "When the window stops being active while one of them is held, `hanji.exe` tells that none is held" | "A release in another window" |
| The held keys and the time of a press, with no scenario | | "A press with a held key", "The times of two presses" |
| The presses of that button, with no scenario | | "Another button" |
| A second press one pixel beside counts 1 | "Two presses are at one place when they are no farther apart than the distance that Windows has for a double click" | "A press a little beside" |
| Each notch of a turn, the place of the pointer and the held keys of the wheel | | "Three notches in one turn", "The wheel over the list", "The wheel with a held key" |
| A turn of less than a notch is told as 0 lines | "and that part of them for a part of a notch" | "Parts of a notch" |
| A notch under the setting that scrolls a screen jumps to the end | "Where Windows is set to scroll a screen for a notch, a notch is the rows of text that fit the height of the picture" | "A screen for a notch" |
| Whether a written text is told, shown in part | | "The end of a selection", reworded |
| A clipboard held for a moment loses the copy, or gives a paste of nothing | "it tries again for up to 200 ms", for a write and for a read | "A clipboard that is held for a moment", "A read while another program holds the clipboard" |
| Longer in UTF-8, and the answer of neither, shown in part | | "A text that is long in UTF-8 alone", "Neither text nor files", reworded |
| A path with `&` is pasted without quotes | "A path that holds letters, digits and the signs … alone is pasted as it is, and every other path between double quotes" | "A sign that a shell reads" |
| A cell that is a whole count of pixels, with no scenario | | "A cell at 125%" |
| A scale that the person sets in place is not told | "because the window came to another display or because the person set another scale" | "A scale that the person sets" |
| The first window is larger than a small display | "on a display with less room than that, … no larger than the room that Windows leaves beside its taskbar" | "A display with less room", and "The first size" names displays with room |
| No family is described, shown in part | | "The families of Windows" |
| A chosen family is kept with a font of macOS after it | "The family that the default configuration puts after a chosen family for Hangul is Malgun Gothic on Windows" | "A chosen family on Windows" |
| A folder of a line and of a command, and `~` before `/`, shown in part | | "A folder in a line", "A folder of a command that opens a tab", "The folder of the user", reworded |
| A line with `C:\my work` is left out at the `\` | "In a line and in a text of the configuration a `\` is written as those files write it, which is twice", and the proposal names it | "A folder in a line" |
| A path of a share, and a drive with `/`, are refused | "a path on a drive, written with `\` or with `/` … or a path of a share" | "A drive with the other slash, and a share" |
| Another library that Windows lacks passes | | "The libraries of the three", reworded |
| Optimised, and side by side, with no scenario | | "A push to develop", reworded |
| A push that changes `configuration/` alone starts no run | The requirement "Each pull request is built, checked and tested on Windows" names `configuration/` | "A change of the default configuration", "What starts the workflow" |
| A run whose tests failed keeps the artifact | "The artifact is kept only when every step before it passed" | "A run whose tests fail" |
| On Windows: the lines of the tokens, of the colours and of the keys, no file of the person read, no window opened and nothing asked of a holder or an app, each shown for macOS alone | | "The lines on Windows", reworded |

Asked:

- none. The behaviors that no sentence answered are details of Windows. Each is settled in the section "Details that the review of the scenarios settled", and none was put to a person as a decision.

Dropped:

- none

Not searched: the 33 scenarios and the sentences that this review added, the requirement "Each pull request is built, checked and tested on Windows", which the review brought into the delta, and the words that the second sorting added to "The lines on Windows".
