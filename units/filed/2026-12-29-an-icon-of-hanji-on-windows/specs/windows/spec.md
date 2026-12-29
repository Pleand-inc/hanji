# windows

## ADDED Requirements

### Requirement: The three programs for Windows hold the icon of hanji

`hanji.exe`, `hanji-app.exe` and `hanji-holder.exe` each hold one icon and no other: the icon of hanji, with a picture of 16, 20, 24, 30, 32, 36, 40, 48, 64 and 256 pixels. Windows gives that icon for the file of each program.

#### Scenario: The icon in the programs of a build

- **WHEN** hanji is built on Windows and the resources of each of the three programs are read
- **THEN** each holds one icon, whose ten pictures, with the sides 16, 20, 24, 30, 32, 36, 40, 48, 64 and 256, are byte for byte those of the resource file of the repository

#### Scenario: Windows is asked for the icon of a file

- **GIVEN** a display with the scale 100 percent
- **WHEN** Windows is asked for the small and for the large icon of each of the three files
- **THEN** it gives the light sheet with the dark prompt sign, with 16 and with 32 pixels, and not the icon that it gives for a program without one

### Requirement: The button on the taskbar shows the icon of hanji

While the window of `hanji.exe` is open, its button on the taskbar shows the icon of hanji, also after the disc with the count was on the button. Windows takes the icon from the file of the program: the window sets no icon and answers no question of Windows for one, and its title bar shows the picture that Windows gives a window without an icon.

#### Scenario: The button of an open window

- **GIVEN** a taskbar that shows the light sheet of the icon nowhere
- **WHEN** the window of hanji opens
- **THEN** the taskbar shows the light sheet with the dark prompt sign, and not the picture that Windows gives a program without an icon

#### Scenario: The button after the disc with the count

- **GIVEN** an open window of hanji whose button on the taskbar shows the disc with a count
- **WHEN** the count goes back to none and the disc leaves the button
- **THEN** the button shows the light sheet with the dark prompt sign

#### Scenario: The title bar of an open window

- **WHEN** the window of hanji is open and the screen is read at the left end of its title bar
- **THEN** no dot there has the color of the light sheet

#### Scenario: The window is asked for its icon

- **WHEN** Windows asks the open window for its small and for its large icon
- **THEN** the window gives none

### Requirement: One command makes the resource file of the icon from the picture of the icon of macOS

The repository holds the resource file of the icon, in the form that the linker of Windows takes, which a command of the repository makes from `bundle/icon.png`. The file begins with an empty entry of 32 bytes, without which that linker refuses it, and holds the picture in the ten sizes. A dot of a smaller picture is the mean of the dots of `bundle/icon.png` that it covers, each weighted by the part of it that is covered, and rounded to the nearest value. From the same picture the command makes the same bytes on macOS and on Windows.

#### Scenario: The file of the repository

- **WHEN** the command is run in the repository, on macOS and on Windows
- **THEN** each time it ends with the status 0, and the resource file is byte for byte the one that the repository holds

#### Scenario: The start of the file

- **WHEN** the resource file is made from the `bundle/icon.png` of the repository
- **THEN** it begins with the bytes `00 00 00 00 20 00 00 00 ff ff 00 00 ff ff 00 00` and 16 bytes `00`, and the entry of a picture follows them

#### Scenario: The picture in each size

- **WHEN** the resource file is made from a picture whose upper left quarter is red and whose other dots are green
- **THEN** it holds ten pictures, with the sides 16, 20, 24, 30, 32, 36, 40, 48, 64 and 256, and each is red in its upper left quarter and green everywhere else

#### Scenario: A dot over more than one color

- **WHEN** the resource file is made from a picture whose left 48 columns are black and whose other columns are white
- **THEN** in the picture of 16 pixels each dot of the first column has the value 64 of 255 in red, green and blue, and every other dot is white

#### Scenario: A column that two dots share

- **WHEN** the resource file is made from a black picture whose 26th column from the left is white, of which in the picture of 40 pixels the first column covers three fifths and the second two fifths
- **THEN** in the picture of 40 pixels each dot of the first column has the value 6 of 255 in red, green and blue, each dot of the second column the value 4, and every other dot is black

#### Scenario: A row that two dots share

- **WHEN** the resource file is made from a black picture whose 26th row from the top is white
- **THEN** in the picture of 40 pixels each dot of the first row has the value 6 of 255 in red, green and blue, each dot of the second row the value 4, and every other dot is black

#### Scenario: A value below a half and one above it

- **WHEN** the resource file is made from a black picture whose dot in the upper left corner is white
- **THEN** the first dot of the picture of 16 pixels, whose exact value is below a half, is black, the first dot of the picture of 256 pixels has the value 16 of 255 in red, green and blue, and every other dot of both is black

### Requirement: The command for the resource file of the icon refuses a picture that it cannot use

When `bundle/icon.png` is missing, is cut off, is not a square of 1,024 pixels, holds a dot that is not opaque, or does not hold 8 bits for each of red, green and blue of a dot, the command ends with an error that names the picture, and leaves the resource file as it was. It converts no picture.

#### Scenario: A picture that cannot be used

- **WHEN** the command runs without a `bundle/icon.png`, and in other cases with one that ends in the middle of its data, with one of 512 by 512 pixels, with one of 1,024 by 512, with one of 1,024 by 1,024 in which one dot is half transparent, with one of 16 bits for each color, and with one in shades of gray
- **THEN** each time it ends with another status than 0 and an error that names `bundle/icon.png`, and the resource file is as it was
