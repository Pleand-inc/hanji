## ADDED Requirements

### Requirement: A menu that the app orders is a menu of Windows

On the order to open a menu, the window program of Windows opens a menu of Windows whose upper left corner is at the point of the order, with the items and the lines between them in the order of the order. An `&` in the text of an item is shown as it is, and a tab character in it as a space. A menu that would leave the screen at that point stands on it as a whole.

#### Scenario: A menu in the window

- **WHEN** the app of a test orders a menu at the point 60, 80 with the items `이름 바꾸기` and `R&D`, a tab character and `폴더` in one text, a line, and the item `탭 닫기`
- **THEN** a menu of Windows stands with its corner at that point of the window, and holds `이름 바꾸기`, `R&D 폴더`, a line and `탭 닫기` in this order

#### Scenario: A menu at the edge of the screen

- **WHEN** the window stands in the lower right corner of the screen, and the app of a test orders a menu at a point near that corner of the window
- **THEN** the right and the lower edge of the menu are on the screen

### Requirement: A menu that opens under a held button stays open when the button is let go

A menu that the window program of Windows opens while the person holds a button of the mouse down stays open when the person lets that button go.

#### Scenario: The button is let go

- **WHEN** the person holds the secondary button down, in another case the primary one, the app orders a menu at the place of the pointer, and the person lets the button go and then clicks the first item
- **THEN** each time the menu is open until the click, and the click chooses that item

### Requirement: The end of a menu is told with the chosen line

When a menu ends, the window program of Windows tells the app the number of the order with the line that the person chose, counted from 0 over the items and the lines between them, or with none when the person chose nothing.

#### Scenario: An item is chosen with the keys

- **WHEN** a menu of two items, a line and a third item is open under the number 7, and the person strikes the down arrow three times and then Return
- **THEN** the app is told that the menu 7 ended with the line 3

#### Scenario: An item is chosen with the mouse

- **WHEN** a menu is open under the number 7, and the person clicks its first item
- **THEN** the app is told that the menu 7 ended with the line 0

#### Scenario: The menu is left

- **WHEN** a menu is open under the number 7, and the person strikes Escape, in another case clicks beside the menu
- **THEN** each time the app is told that the menu 7 ended without a line

### Requirement: An open menu on Windows takes the keys

While a menu that the app ordered is open, the keys that the person strikes go to the menu and are not told to the app.

#### Scenario: Keys under an open menu

- **WHEN** a menu of two items, a line and a third item is open, and the person strikes `a`, the down arrow three times and Return
- **THEN** the menu ends with the line 3, and the app is told no key and no text

### Requirement: The window of Windows goes on under an open menu and under an open panel

While a menu or the folder panel is open, the window program of Windows draws the pictures that the app sends and follows its orders.

#### Scenario: A picture under an open menu and under an open panel

- **WHEN** a menu is open, in another case the folder panel, and the app sends a picture
- **THEN** each time the app is told that the picture was drawn, and the menu or the panel is still open

#### Scenario: Another order under an open menu

- **WHEN** a menu is open, and the app orders that the fonts of one width are told
- **THEN** the app is told them while the menu is open

### Requirement: The window of Windows takes nothing under an open panel

While the folder panel is open, the window of hanji takes no key and no press, as on macOS. It takes them again when the panel ended.

#### Scenario: The window under the panel

- **WHEN** the folder panel is open, and the person then leaves it with Escape
- **THEN** Windows gives the window no input while the panel is open, and gives it input after that

### Requirement: An order closes the menu or the panel that is open on Windows

On the order to close what is open, the window program of Windows closes the menu or the folder panel with the number of the order and tells the app that it ended without a choice. A menu or a panel whose order was followed by the order to close it, before the window program opened it, does not open, and the app is told no end of it. What the app orders after that opens.

#### Scenario: A menu is closed

- **WHEN** a menu is open under the number 7, and the app orders that 7 is closed
- **THEN** no menu is open, and the app is told that the menu 7 ended without a line

#### Scenario: Another number is closed

- **WHEN** a menu is open under the number 7, and the app orders that 6 is closed
- **THEN** the menu 7 is still open

#### Scenario: The folder panel is closed

- **WHEN** the folder panel is open under the number 9, and the app orders that 9 is closed and then orders a panel under the number 10
- **THEN** the app is told that the panel 9 ended without a folder, and the panel 10 opens and stays until the person ends it

#### Scenario: A menu and a panel that are not open yet

- **WHEN** the app orders the menu 7, that 7 is closed, the panel 9, that 9 is closed, and the menu 8, one right after the other
- **THEN** one menu opens and no panel, the app is told the end of the menu 8 and none of 7 and 9, and nothing opens after it

### Requirement: The folder panel of Windows gives the chosen folder

On the order to open the folder panel, the window program of Windows opens the dialog of Windows that chooses one folder, with the text of the order as its title and the word of the order on the button that chooses. The dialog shows folders and no files. It begins at the folder of the order, and opens also when that folder is not there. When it ends, the window program tells the app the number of the order with the path of the chosen folder as Windows writes it, or with none when the person chose nothing.

#### Scenario: The folder where the panel begins is chosen

- **GIVEN** the folder `begins-here` with a folder and a file in it
- **WHEN** the app of a test orders the panel under the number 9 with the text `새 탭을 열 폴더를 골라 주세요`, the word `열기` and the path of `begins-here` with a `/` in the place of a `\`, and the person strikes Return
- **THEN** the dialog had that text as its title and a button `열기`, and showed the folder in `begins-here` and not the file, and the app is told that the panel 9 ended with the path of `begins-here`, written with `\`

#### Scenario: The panel is left

- **WHEN** the panel is open under the number 9, and the person strikes Escape
- **THEN** the app is told that the panel 9 ended without a folder

#### Scenario: A folder that is not there

- **WHEN** the app of a test orders the panel with a folder that is not there
- **THEN** the dialog opens

### Requirement: hanji for Windows ends under an open menu and under an open panel

When `hanji-app.exe` ends while a menu or the folder panel is open, `hanji.exe` closes it and ends.

#### Scenario: The app ends under a menu and under a panel

- **WHEN** a menu is open, in another case the folder panel, and `hanji-app.exe` ends
- **THEN** each time the window, the menu and the panel are gone, and `hanji.exe` ends

### Requirement: The fonts of one width are told on Windows

On the order to tell the fonts of one width, the window program of Windows tells the app the names of the installed families of fonts whose letters `i`, `l`, `M`, `W` and `0` are there and are of one width, in the order of their names.

#### Scenario: The fonts of a computer with Windows

- **WHEN** the app of a test orders that the fonts of one width are told
- **THEN** the app is told a list in the order of the names that holds `Consolas`, `Courier New` and `Lucida Console` and neither `Arial` nor `Segoe UI`

#### Scenario: One letter is missing or of another width

- **WHEN** a family lacks one of the five letters, and another one has one of them in another width than the rest
- **THEN** neither of them is of one width

### Requirement: A folder has one name on Windows

When `hanji-app` on Windows notes a folder in the list of the folders used before, or gives one that was chosen to a command, it names a folder in the folder of the user as `~/` and the parts below it with `/` between them, and the folder of the user itself as `~/`. It names another folder as Windows writes it, with `\` between the parts and without one at the end, but for the folder of a drive itself. So a folder has one name with either separator and with or without one at its end. A name whose letters differ in their case, or that holds `..`, stays another name.

#### Scenario: A folder of the user in its forms

- **GIVEN** the folder of the user `C:\Users\person`
- **WHEN** a tab is opened in `C:\Users\person\work\a b`, in `~\work\a b` and in `~/work/a b/`
- **THEN** the list holds `~/work/a b` once

#### Scenario: The name that a command gets

- **GIVEN** the folder of the user `C:\Users\person`
- **WHEN** the person chooses `C:\Users\person\work\a b` in the panel, then `C:\Users\person` and then `C:\work`
- **THEN** the command gets `~/work/a b`, `~/` and `C:\work`, and the list gets the same names

#### Scenario: A folder outside the folder of the user

- **WHEN** a tab is opened in `C:/work`, in `C:\work\`, in `C:\` and in `\\server\share\work\`
- **THEN** the list holds `C:\work` once, `C:\` and `\\server\share\work`

#### Scenario: Another case and two dots

- **WHEN** a tab is opened in `C:\work`, in `C:\WORK` and in `C:\work\..\work`
- **THEN** the list holds the three names

### Requirement: A folder that the person chooses on Windows opens a tab

On Windows the key O with Control and Shift opens the menu of the folders used before. A folder that is chosen in it, or in the folder panel that its last item `폴더 고르기…` opens, gets a tab, as the spec `tabs` says of macOS.

#### Scenario: The menu and then the panel

- **GIVEN** a configuration whose folder of a new tab is `~\work`, one tab in it, and the folder `~/other` in the list from before
- **WHEN** the person strikes O with Control and Shift and chooses `~/other`, and then strikes the same key, chooses the last item and strikes Return in the panel
- **THEN** a second and a third tab are open in the folder `other` of the user, and the list holds `~/other` and `~/work` in this order

## MODIFIED Requirements

### Requirement: The window program of Windows speaks the messages of the window program of macOS

`hanji.exe` starts the `hanji-app.exe` that stands beside it and reads each message that the window program of macOS reads. It answers the messages that a picture waits for: it tells the room of the window, the measures of the fonts that it was told to use, and each picture that it drew. A message of a kind that it does not act on yet is read whole and passed over. When one of the two programs ends, the other ends within 1 s, as the spec `window` says of macOS. When no `hanji-app.exe` stands beside `hanji.exe`, the window says so in the words that the window program of macOS has for a missing file.

#### Scenario: The first pictures

- **WHEN** `hanji.exe` is started while a folder of the `PATH` holds another `hanji-app.exe`, and the program of the tab then writes a line
- **THEN** the app that runs is the file beside `hanji.exe`, it is told the room and the measures of the fonts, and it is told of the first picture and of the picture with the line that each was drawn

#### Scenario: A message that is not acted on yet

- **WHEN** `hanji-app.exe` sends a message of a kind that this window program does not act on, such as the one with the menus of the menu bar and the one that lists the emoji, and a picture after it
- **THEN** the window program draws that picture

#### Scenario: One of the two ends

- **WHEN** `hanji-app.exe` is ended from outside while the window shows a tab, and in another start `hanji.exe` is ended from outside
- **THEN** each time the other of the two ends within 1 s, and the holder and the program of the tab run on

#### Scenario: A missing app

- **WHEN** `hanji.exe` is started and no `hanji-app.exe` stands beside it
- **THEN** the window shows the words that the window program of macOS shows when a file of the app is missing
