## MODIFIED Requirements

### Requirement: The window program of Windows draws the picture that hanji-app sends

`hanji.exe` draws the fills, the outlines, the cells, the lines, the labels, the text fields, the turning signs, the cursor and the clips of a picture at the places that the picture gives, and reads past the items of the other kinds. A text field is drawn with its text, the selected part on the colour of a selection, and its cursor behind the text before it. Of a text that is longer than its field, the part with the cursor is drawn, as the spec `window` says of a name. A turning sign is drawn in the form of its step. A cell is drawn with the colours of its text and of its ground, and bold, italic, underlined or struck through, as the picture says.

#### Scenario: A shell in the window

- **WHEN** `hanji.exe` is started on Windows with a configuration whose command for a new tab is `cmd.exe`
- **THEN** the window shows the list of the tabs with the name of one tab on its ground, cut at the edge of the list, the line beside the list, and the prompt of `cmd.exe` in cells with the cursor behind it

#### Scenario: An item of another kind

- **WHEN** a picture holds an item of a kind that this window program does not draw, between two fills
- **THEN** both fills are drawn

#### Scenario: Colours and faces

- **WHEN** the program of the tab writes one word in red on a blue ground, one bold, one italic, one underlined and one struck through
- **THEN** the window shows the first in those two colours, and each of the others in its face, apart from a plain word beside it

#### Scenario: The field of a name

- **WHEN** the person presses the key that renames the shown tab, whose name is `one`, and types `two`
- **THEN** the row of the tab shows `two` where the name stood, with a cursor behind the text

#### Scenario: A selected part of a field

- **WHEN** a picture holds a text field whose text before the cursor is `ab` and whose selected part is `cd`
- **THEN** `cd` is drawn on the colour of the selection, right of `ab`

#### Scenario: A cursor inside the text

- **WHEN** a picture holds a text field whose text before the cursor is `ab` and whose text after it is `cd`
- **THEN** the cursor is drawn between `b` and `c`

#### Scenario: A text that is longer than its field

- **WHEN** a picture holds a text field with room for 10 letters, with 30 letters before the cursor and none after it
- **THEN** the last letters and the cursor are drawn inside the field, and nothing is drawn outside it

#### Scenario: A turning sign

- **WHEN** a picture holds a turning sign at its first step, and the next picture holds it at its second step
- **THEN** the sign is drawn at its place both times, and the two drawings differ

### Requirement: The window program of Windows sends what the person types

`hanji.exe` sends each pressed key to `hanji-app.exe` with the number that the key at that place of the keyboard has in the messages of hanji, whatever the layout, and with Shift, Control and Alt as the bits of shift, control and option, but while Control and Shift are held together, which the requirement on the keys of `cmd` gives. A key that is held is sent again as Windows repeats it. It sends a letter that Windows gives for the key, and a finished syllable of an input method, as text, in the order in which they were typed: a syllable that a key finishes is sent before that key. A new size of the window is sent as the new room.

#### Scenario: Typing a command

- **WHEN** the tab runs `cmd.exe` and the person types `echo typed-in-the-window` and Enter
- **THEN** the window shows a line `typed-in-the-window` under the command

#### Scenario: Keys without a letter

- **WHEN** Escape, Tab, Enter, Backspace, Delete, Home, End, Page Up, Page Down, the four arrows and F1 to F12 are pressed, each in turn
- **THEN** each message that `hanji-app.exe` gets holds the number that the key has in the messages of hanji

#### Scenario: Keys that edit a line

- **WHEN** the person types `abc`, presses the left arrow twice, types `X`, and presses Backspace
- **THEN** the row of the prompt ends with `abc`

#### Scenario: Another layout

- **WHEN** the layout is French and the person presses the key right of Tab
- **THEN** the message of the key holds the number of that place, which is that of `Q` on the layout of the United States, and the text `a`

#### Scenario: Control with a letter

- **WHEN** `ping -t localhost` runs in the tab and the person presses Control with C
- **THEN** the `ping` ends and the prompt is shown again

#### Scenario: The three bits

- **WHEN** Shift with Tab, Control with C and Alt with B are pressed
- **THEN** the three messages that `hanji-app.exe` gets hold the number of each key, the first with the bit of shift, the second with the bit of control, the third with the bit of option, and no other bit

#### Scenario: A held key

- **WHEN** the person holds `a` for 2 seconds at the prompt
- **THEN** the row of the prompt holds more than one `a`

#### Scenario: A finished syllable

- **WHEN** the Korean input method is on and the person types the keys of `한글` and a space
- **THEN** the row of the prompt holds `한글`

#### Scenario: Enter finishes a syllable

- **WHEN** the Korean input method is on, the person types `echo ` and the keys of `한`, and presses Enter while the syllable is composed
- **THEN** the command that runs is `echo 한`

#### Scenario: A window of another size

- **WHEN** the person makes the window wider and lower, and then narrower and higher, and after each the program prints the width and the height of its console window
- **THEN** the first print names more columns and fewer rows than at the start, and the second fewer columns and more rows than the first

### Requirement: Each pull request is built, checked and tested on Windows

A workflow of the repository runs on a Windows computer of GitHub for each pull request and each push to `develop` that changes a file under `crates/` or `configuration/`, `Cargo.toml`, `Cargo.lock` or the file of the workflow. It builds the three programs, runs the check of the Rust code for Windows, runs the tests of the crates without system calls and the tests that are written for Windows, starts `hanji.exe` once with `cmd.exe` in its tab, types a command, and keeps a picture of the window with the run. The run fails when one of these fails.

#### Scenario: A run of the workflow

- **WHEN** a pull request changes a file of `crates/`
- **THEN** the workflow runs on Windows, its run shows the check and the tests of both kinds with their results, and it holds a picture of the window that shows the typed command and its output

#### Scenario: What starts the workflow

- **WHEN** the file of the workflow is read
- **THEN** it names pull requests and pushes to `develop`, and the paths `crates/`, `configuration/`, `Cargo.toml`, `Cargo.lock` and its own

#### Scenario: A run that fails

- **WHEN** a pull request holds code that does not compile for Windows, code with `unsafe`, a test of `hanji-engine` that fails on Windows, a test written for Windows that fails, or a `hanji.exe` that shows no window, each in turn
- **THEN** each run of the workflow fails

## ADDED Requirements

### Requirement: Control and Shift together are cmd on Windows

While Control and Shift are both held, `hanji.exe` tells a key with the bit of `cmd`, without the bits of control and of shift, and with no text. Alt that is held beside them is told as the bit of shift, and not as option. A key of a configuration, of a menu entry and of `hanji-app` that names `cmd` is therefore pressed on Windows with Control and Shift, and one that names `cmd` with `shift` with Control, Shift and Alt. A key that names `cmd` with `opt` or with `ctrl` has no keys on Windows. A key for which the layout gives a letter with Control and Alt, as the key AltGr of some layouts does, is told with that letter as text, and not as a key of `cmd`.

#### Scenario: A new tab

- **WHEN** the window shows its one tab and the person presses T with Control and Shift
- **THEN** a second tab opens, and the window shows it

#### Scenario: A key of cmd with shift

- **GIVEN** the tabs A and B, and a window that shows A
- **WHEN** the person presses `]` with Control, Shift and Alt
- **THEN** the window shows B

#### Scenario: The bits of the two forms

- **WHEN** T is pressed with Control and Shift, and R with Control, Shift and Alt
- **THEN** the message of the first key holds the bit of `cmd` and no other of the four bits, the message of the second holds the bits of `cmd` and of shift and no other, and neither holds a text

#### Scenario: A key with a sign

- **WHEN** the person presses the key of the comma with Control and Shift
- **THEN** the settings stand in the place of the terminals, as the key `cmd+,` gives them

#### Scenario: A key that nothing takes

- **WHEN** the tab runs a program that prints each byte that it reads, and the person presses Z with Control and Shift
- **THEN** the program prints nothing

#### Scenario: Alt without the two

- **WHEN** B is pressed with Alt alone, and then with Alt and Shift
- **THEN** the first message holds the bit of option alone, and the second the bits of option and of shift

#### Scenario: A key of hanji-app itself

- **WHEN** the find bar is open, the clipboard of Windows holds `needle`, and the person presses V with Control and Shift
- **THEN** the field of the find bar holds `needle`, as the key `cmd+v` gives it there

#### Scenario: A key of cmd with opt

- **WHEN** a configuration binds `cmd+opt+w` to the closing of a tab, and the person presses W with Control, Shift and Alt
- **THEN** no tab closes

#### Scenario: A letter of AltGr

- **WHEN** the layout is Polish, and the person presses A with AltGr and Shift
- **THEN** `hanji-app.exe` gets the text `Ą`, and no key with the bit of `cmd`

### Requirement: The keys of the modifiers are told on Windows

`hanji.exe` tells each press and each release of Shift, of Control and of Alt as the key of a modifier, with the bits that hold after it, counted as the requirement on the keys of `cmd` counts them. When the window stops being active while one of them is held, `hanji.exe` tells that none is held.

#### Scenario: Control, then Shift

- **WHEN** the person presses Control, then Shift beside it, and releases both
- **THEN** `hanji-app.exe` is told of four keys of modifiers: the first with the bit of control alone, the second with the bit of `cmd` alone, and the last with none of the four bits

#### Scenario: Alt

- **WHEN** the person presses and releases Alt
- **THEN** `hanji-app.exe` is told of two keys of modifiers, the first with the bit of option alone and the second with none

#### Scenario: Alt beside the two

- **WHEN** the person holds Control and Shift, and presses and releases Alt
- **THEN** `hanji-app.exe` is told of the press with the bits of `cmd` and of shift, and of the release with the bit of `cmd` alone

#### Scenario: A release in another window

- **WHEN** the person holds Control and Shift, a window of another program becomes active, and the two keys are released there
- **THEN** `hanji-app.exe` was told, when the window stopped being active, of a key of a modifier with none of the four bits

#### Scenario: A link under the pointer

- **WHEN** the pointer is on an address in the text of the tab, and the person holds Control and Shift
- **THEN** the address is underlined while both are held, as the spec `window` says of the key Command

### Requirement: The window program of Windows tells what the mouse does

`hanji.exe` tells each press and each release of the left, the right and the middle button, each move of the pointer while a button is held, and each move without a button while the window is active. Each is told with the place of the pointer in points from the top left of the picture, with the held keys as a key tells them, and with its time. The press that makes the window active is told as a press that activates. From a press to its release, the moves and the release are told also when the pointer is outside the window. When the pointer leaves the window while no button is held, `hanji.exe` tells that it left.

#### Scenario: A press on a row

- **GIVEN** the tabs A and B, and a window that shows B
- **WHEN** the person presses and releases the left button on the row of A
- **THEN** the window shows A

#### Scenario: A drag over text

- **WHEN** the tab shows the line `select these words`, and the person presses the left button on its first letter, moves to its last letter and releases
- **THEN** the cells of the line are drawn on the colour of a selection

#### Scenario: A press with a held key

- **WHEN** the line `select these words` is selected up to `these`, and the person presses on `words` with Shift held
- **THEN** the message of the press holds the bit of shift, and the selection reaches `words`

#### Scenario: The times of two presses

- **WHEN** the person presses twice on the row of a tab within the time of a double click, and in another start presses there, waits longer than that time and presses again
- **THEN** the row shows the field of the name in the first start, and not in the second

#### Scenario: The three buttons

- **WHEN** the tab runs a program that asked for the reports of the mouse and prints them, and the person presses and releases the left, the middle and the right button in its screen
- **THEN** the program prints a press and a release of each of the three buttons, with the cell of the pointer

#### Scenario: A release outside the window

- **WHEN** the person presses the left button in the terminal, moves the pointer out of the window and releases it there
- **THEN** `hanji-app.exe` is told of moves with places outside the picture, and of the release

#### Scenario: The press that activates

- **GIVEN** the tabs A and B, a window that shows B, and a window of another program that is active
- **WHEN** the person presses on the row of A
- **THEN** the window of hanji is active and shows B

#### Scenario: A move over a row

- **WHEN** the pointer moves onto the row of a tab that is not shown while the window is active, and in another start while a window of another program is active
- **THEN** the row has its colour for the pointer in the first start, and not in the second

#### Scenario: The pointer leaves

- **WHEN** the pointer is on the row of a tab that is not shown, which has its colour for the pointer, and moves out of the window
- **THEN** the row has the colour that it has without the pointer

### Requirement: A press on Windows holds the count of the presses

A press that `hanji.exe` tells holds the count of the presses of that button that came one after another at one place, each within the time that Windows has for a double click: 1, 2 and 3, and 1 again after 3. Two presses are at one place when they are no farther apart than the distance that Windows has for a double click.

#### Scenario: Two and three presses

- **WHEN** the tab shows the line `select these words`, and the person presses twice on the word `these` within the time of a double click, and in another start three times
- **THEN** the cells of `these` are drawn as selected after the two presses, and the cells of the whole line after the three

#### Scenario: A fourth press

- **WHEN** the person presses four times at one place, each within the time of a double click
- **THEN** the four messages hold the counts 1, 2, 3 and 1

#### Scenario: Presses that are apart

- **WHEN** the person presses on one word, and after more than the time of a double click presses there again, and in another start presses on one word and at once on a word of another row
- **THEN** each of the four messages holds the count 1

#### Scenario: A press a little beside

- **WHEN** the person presses on a word, and at once again one pixel beside the first press
- **THEN** the second message holds the count 2, and the word is drawn as selected

#### Scenario: Another button

- **WHEN** the person presses the left button, and at once the right button at that place
- **THEN** both messages hold the count 1

### Requirement: A turn of the wheel is told in lines on Windows

`hanji.exe` tells a turn of the wheel in lines, the lines that Windows scrolls for one notch for each notch of the turn and that part of them for a part of a notch, with the place of the pointer and the held keys. Where Windows is set to scroll a screen for a notch, a notch is the rows of text that fit the height of the picture.

#### Scenario: One notch

- **WHEN** the program of the tab printed 200 numbered lines, Windows scrolls 3 lines for a notch, and the person turns the wheel one notch away from them
- **THEN** the first row of the terminal shows the line that stood 3 rows above it

#### Scenario: Another count of lines

- **WHEN** Windows scrolls 5 lines for a notch, and the person turns the wheel one notch away from them and then one notch toward them
- **THEN** the message of the first turn holds 5 lines one way, and that of the second 5 lines the other way

#### Scenario: Three notches in one turn

- **WHEN** Windows scrolls 3 lines for a notch, and one message of Windows holds a turn of three notches
- **THEN** the message of the turn holds 9 lines

#### Scenario: Parts of a notch

- **WHEN** the program of the tab printed 200 numbered lines, Windows scrolls 3 lines for a notch, and a touchpad gives two turns of half a notch away from the person
- **THEN** each message holds one and a half lines, and after the second the first row shows the line that stood 3 rows above it

#### Scenario: A screen for a notch

- **WHEN** Windows is set to scroll a screen for a notch, the picture is 40 rows of text high, and the person turns the wheel one notch
- **THEN** the message of the turn holds 40 lines

#### Scenario: The wheel over the list

- **WHEN** the list holds more tabs than it has room for, the pointer is on the list, and the person turns the wheel one notch toward them
- **THEN** the list shows later rows, and the terminal shows what it showed

#### Scenario: The wheel with a held key

- **WHEN** the person turns the wheel with Shift held
- **THEN** the message of the turn holds the bit of shift

### Requirement: The clipboard of Windows is written on an order

On an order to write the clipboard, `hanji.exe` makes the text the one content of the clipboard of Windows, and tells whether it did. While another program holds the clipboard open, it tries again for up to 200 ms before it tells that it did not.

#### Scenario: The end of a selection

- **WHEN** the tab shows the word `copied-by-a-drag`, and the person drags over it and releases
- **THEN** the clipboard of Windows holds `copied-by-a-drag` and nothing else, and `hanji-app.exe` is told that the text was written

#### Scenario: A clipboard that another program holds open

- **WHEN** another program holds the clipboard of Windows open for 2 s, and the person ends a selection
- **THEN** `hanji-app.exe` is told that the text was not written, and the window goes on

#### Scenario: A clipboard that is held for a moment

- **WHEN** another program holds the clipboard of Windows open for 50 ms, and the person ends a selection in that time
- **THEN** the clipboard holds the selected text, and `hanji-app.exe` is told that it was written

### Requirement: The clipboard of Windows is read on an order

On an order to read the clipboard, `hanji.exe` answers with the paths of the files that the clipboard holds, else with its text, with the answer that it holds more than was asked for when the text is longer in UTF-8 than the order allows, and with the answer that it holds neither otherwise. While another program holds the clipboard open, it tries again as it does for a write, and then answers that it holds neither. `hanji-app.exe` takes the answer of the window program, and gives none of its own.

#### Scenario: A paste

- **WHEN** the clipboard of Windows holds `echo pasted`, the tab runs `cmd.exe`, and the person presses V with Control and Shift
- **THEN** the row of the prompt holds `echo pasted`

#### Scenario: Several lines

- **WHEN** the clipboard holds the two lines `echo one` and `echo two`, each with the end of its line, the tab runs `cmd.exe`, and the person presses V with Control and Shift, and then Enter with Control and Shift
- **THEN** the window shows the question before the second key, and the lines `one` and `two` after it

#### Scenario: Files before text

- **WHEN** the clipboard holds the file `C:\work\b.txt`, as the Explorer copies it, and a text beside it, and the person pastes
- **THEN** `hanji-app.exe` is told of the file, and not of the text

#### Scenario: More than a paste holds

- **WHEN** the clipboard holds a text of 1,000,001 bytes and the person pastes
- **THEN** `hanji-app.exe` is told that the clipboard holds more than was asked for, and nothing reaches the program of the tab

#### Scenario: Neither text nor files

- **WHEN** the clipboard holds a picture alone, and the person pastes and then types `a`
- **THEN** `hanji-app.exe` is told that the clipboard holds neither, and the program of the tab gets `a` and nothing before it

#### Scenario: A text that is long in UTF-8 alone

- **WHEN** the clipboard holds 400,000 syllables of Hangul, which are 1,200,000 bytes in UTF-8, and the person pastes
- **THEN** `hanji-app.exe` is told that the clipboard holds more than was asked for

#### Scenario: A read while another program holds the clipboard

- **WHEN** the clipboard holds `echo pasted`, another program holds it open for 50 ms, and the person pastes in that time, and in another start that program holds it open for 2 s
- **THEN** the row of the prompt holds `echo pasted` in the first start, and in the second `hanji-app.exe` is told that the clipboard holds neither

### Requirement: A file is pasted on Windows as Windows writes its path

On Windows a file is pasted as its path, and files one after another with a space between them. A path that holds letters, digits and the signs `\`, `/`, `:`, `.`, `-` and `_` alone is pasted as it is, and every other path between double quotes.

#### Scenario: Two files

- **WHEN** the clipboard holds the files `C:\work\a file.txt` and `C:\work\b.txt`, as the Explorer copies them, the tab runs `cmd.exe`, and the person pastes
- **THEN** the row of the prompt holds `"C:\work\a file.txt" C:\work\b.txt`

#### Scenario: A sign that a shell reads

- **WHEN** the clipboard holds the files `C:\work\a&b.txt` and `C:\work\한글.txt`, and the person pastes
- **THEN** the row of the prompt holds `"C:\work\a&b.txt" C:\work\한글.txt`

### Requirement: The sizes on Windows are in points of the scale of the display

`hanji.exe` tells the scale of the display that its window is on, which is the dots of an inch of that display by 96, and the size of its picture in points, which are its pixels by that scale. It measures the fonts for that scale, so that a cell is a whole count of pixels, and draws each place of a picture, which is in points, at that scale. When the scale of its display changes, because the window came to another display or because the person set another scale, it keeps its size in points, and tells the new scale and then the measures of the fonts again.

#### Scenario: A display at 100%

- **WHEN** `hanji.exe` is started on a display at 100%, and its picture is 1000 by 600 pixels
- **THEN** it tells the scale 1 and a size of 1000 by 600, and the cell that it tells in pixels is the cell that it tells in points

#### Scenario: A display at 150%

- **WHEN** `hanji.exe` is started on a display at 150%, and its picture is 1500 by 900 pixels
- **THEN** it tells the scale 1.5 and a size of 1000 by 600, and the cell that it tells in pixels is one and a half times the cell that it tells in points

#### Scenario: Text at 150%

- **WHEN** the description names a size of 14 points, and the window is on a display at 150%
- **THEN** the text is drawn at 21 pixels, and a fill whose place is 100 points from the left is drawn 150 pixels from the left

#### Scenario: A press on a display at 150%

- **GIVEN** a display at 150%, the tabs A and B, and a window that shows B
- **WHEN** the person presses on the row of A
- **THEN** the window shows A

#### Scenario: Another display

- **WHEN** the window, which shows a tab of 80 columns, is moved from a display at 100% to one at 150%
- **THEN** `hanji-app.exe` is told the scale 1.5 and then the measures of the fonts, the picture has one and a half times its pixels each way, and the tab has 80 columns

#### Scenario: A scale that the person sets

- **WHEN** the person sets the display that the window is on from 100% to 150% while hanji runs
- **THEN** `hanji-app.exe` is told the scale 1.5 and then the measures of the fonts, as for a move to another display

#### Scenario: A cell at 125%

- **WHEN** the window is on a display at 125%, and the description names a size of 14 points
- **THEN** the cell that `hanji.exe` tells in pixels is a whole count each way, and the cell that it tells in points is that count by 1.25

### Requirement: The window of Windows opens at 1200 by 800 points and does not stay under 480 by 320

The window opens with a picture of 1200 by 800 points, and on a display with less room than that, with its frame, no larger than the room that Windows leaves beside its taskbar. A window that the person made smaller than 480 points wide or 320 points high takes that width or that height when the change ends.

#### Scenario: The first size

- **WHEN** `hanji.exe` is started on a display of 2560 by 1440 pixels at 100%, and in another start on one of 3840 by 2160 pixels at 150%
- **THEN** its picture is 1200 by 800 pixels in the first start and 1800 by 1200 pixels in the second

#### Scenario: A display with less room

- **WHEN** `hanji.exe` is started on a display of 1920 by 1080 pixels at 150%
- **THEN** the whole window, with its frame, lies on the display beside the taskbar

#### Scenario: A window that is made too small

- **WHEN** the person drags the edge of the window until its picture is 300 by 200 points, and lets go
- **THEN** the picture is 480 by 320 points

#### Scenario: A window that is too narrow alone

- **WHEN** the person drags the edge of the window until its picture is 300 by 600 points, and lets go
- **THEN** the picture is 480 by 600 points

### Requirement: The default configuration on Windows describes no family of a font

On Windows the default configuration describes no family of a font: the text is in the font that the requirement on the font gives without a described family, and no notice about a family that is not installed is shown. The family that the default configuration puts after a chosen family for Hangul is Malgun Gothic on Windows. On macOS the default configuration describes the families that it did, and puts Apple SD Gothic Neo after a chosen one.

#### Scenario: The first start

- **WHEN** `hanji.exe` is started on Windows with no configuration of the user
- **THEN** the text is in Cascadia Mono, and the window shows no notice

#### Scenario: The families of Windows

- **WHEN** the default configuration is loaded on Windows
- **THEN** it describes no family of a font

#### Scenario: A chosen family on Windows

- **WHEN** a key of the configuration runs the command that uses the family Consolas, and the person presses it on Windows
- **THEN** the families that are kept are Consolas and Malgun Gothic, and the window shows no notice

#### Scenario: The families of macOS

- **WHEN** the default configuration is loaded on macOS
- **THEN** it describes the families Menlo and Apple SD Gothic Neo, and its command that uses a family keeps Apple SD Gothic Neo after it

### Requirement: A folder of a configuration on Windows is a path of Windows

On Windows a folder of a configuration, of a line and of a command that opens a tab is an absolute path as Windows takes it, which is a path on a drive, written with `\` or with `/`, such as `C:\work`, or a path of a share, such as `\\wsl.localhost\Ubuntu\home`, or it is `~`, alone or before `\` or `/` and a path, for the folder of the user. Another text is refused as a folder, with the words that name those two forms. In a line and in a text of the configuration a `\` is written as those files write it, which is twice. On macOS a folder is taken as it was.

#### Scenario: A folder of Windows

- **WHEN** the configuration of the user sets the folder of a new tab to `C:\work`, which is there, and the command of a new tab to `cmd.exe`, and the person opens a tab
- **THEN** the prompt of the tab is `C:\work>`

#### Scenario: The folder of the user

- **WHEN** the configuration sets the folder of a new tab to `~`, in another start to `~\work`, which is there, and in a third to `~/work`
- **THEN** the prompt of a new tab names the folder of the user in the first start, and its folder `work` in the second and in the third

#### Scenario: A drive with the other slash, and a share

- **WHEN** the configuration sets the folder of a new tab to `C:/work`, and in another start to `\\localhost\C$\work`, which both name a folder that is there
- **THEN** each is taken as the folder of a new tab

#### Scenario: A folder in a line

- **WHEN** the file of lines of the person holds `set new-tab-folder "C:\\my work"`, and in another start `set new-tab-folder "C:/my work"`, the folder is there, and the person opens a tab
- **THEN** the prompt of the tab is `C:\my work>` each time

#### Scenario: A folder of a command that opens a tab

- **WHEN** a key of the configuration runs the command that opens a tab in the folder `C:\work`, and the person presses it
- **THEN** the prompt of the new tab is `C:\work>`

#### Scenario: A folder that is no path of Windows

- **WHEN** the configuration sets the folder of a new tab to `work`, and in another start to `/work`
- **THEN** each time the value is refused, and the complaint names an absolute path and a path that starts with `~`

#### Scenario: A folder of macOS

- **WHEN** a configuration is loaded on macOS that sets the folder of a new tab to `/work`, in another start to `~/work`, and in a third to `C:\work`
- **THEN** the first two are taken, and the third is refused

### Requirement: The programs to download need nothing installed

The three programs of the artifact `hanji-for-windows` load no library but those that Windows 11 has without anything installed.

#### Scenario: The libraries of the three

- **WHEN** the libraries that each of the three programs of the artifact loads are listed
- **THEN** none of them is a library of the runtime of Visual C++, which a Windows 11 without anything installed lacks, and each of them is in the list of the libraries of Windows that the test holds

### Requirement: The programs of develop are kept as a file to download

A run of the workflow that a push to `develop` starts builds the three programs with the profile `release` and keeps them as the artifact `hanji-for-windows` of the run, which holds `hanji.exe`, `hanji-app.exe` and `hanji-holder.exe` at its top and nothing else. The artifact is kept only when every step before it passed. A run for a pull request keeps no such artifact.

#### Scenario: A push to develop

- **WHEN** a change of the code is pushed to `develop`
- **THEN** the run keeps the artifact `hanji-for-windows` with the three programs at its top and no other file, they are the files that the build with the profile `release` gave, and each of them prints the commit of the push with `--version`

#### Scenario: A change of the default configuration

- **WHEN** a push to `develop` changes a file of `configuration/` alone
- **THEN** a run starts, and the programs of its artifact hold the changed configuration

#### Scenario: A run whose tests fail

- **WHEN** a test fails in the run of a push to `develop`
- **THEN** the run keeps no artifact `hanji-for-windows`

#### Scenario: A pull request

- **WHEN** the workflow runs for a pull request
- **THEN** the run keeps no artifact `hanji-for-windows`

