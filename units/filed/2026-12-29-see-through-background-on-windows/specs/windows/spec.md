## ADDED Requirements

### Requirement: The window of Windows lets through what is behind it

`hanji.exe` draws the ground of each picture with the opacity that the picture gives it, whatever the opacity of the picture before was, and what is behind the window of hanji is seen through that ground as far as it is not opaque. An item on the ground is drawn with its own opacity.

#### Scenario: A window of another program behind the terminal

- **WHEN** the description gives an opacity of 0.5, and a red window of another program lies behind the terminal
- **THEN** the ground of the terminal over that window has the colour halfway between its own and red
- **AND** the list of the tabs has its own colour

#### Scenario: Cells with a ground of the program

- **WHEN** the description gives an opacity of 0.5, and a program writes cells with a blue ground over a red window of another program
- **THEN** those cells are blue

#### Scenario: Letters and fills on a ground that is not opaque

- **WHEN** a picture has a ground with an opacity of 0.5, and holds an opaque red fill, a red fill with an opacity of 0.5 and opaque red letters
- **THEN** the first fill and the inside of the letters are opaque red
- **AND** the second fill has an opacity of 0.75 together with the ground under it

#### Scenario: Another opacity while the window is open

- **WHEN** the window is open over a red window of another program, and the description gives an opacity of 0.5, then one of 1 and then one of 0.5 again, without a key or a press in the window
- **THEN** the ground of the terminal is halfway to red, then has its own colour, and then is halfway to red again

### Requirement: A picture fills the window of Windows after a change of its size

After each change of the size of the window, `hanji.exe` draws the inside of the window anew: the ground over the whole of it, and each item at the place that the picture gives it. It does so also while the person still drags an edge, on a computer on which Windows shows the content of a window that is dragged.

#### Scenario: A window that became larger and then smaller

- **WHEN** the window is made wider and higher, and then as small as before
- **THEN** the part that was not in the window before is drawn in the ground of the terminal
- **AND** the list of the tabs, the line beside it, the row of the shown tab and the first line of the terminal keep their places in both sizes

#### Scenario: An edge that is still dragged

- **WHEN** Windows shows the content of a window that is dragged, and the person drags the right edge of the window outwards and holds it there
- **THEN** the part that was not in the window before is drawn in the ground of the terminal while the button is still held
- **AND** the list of the tabs, the line beside it, the row of the shown tab and the first line of the terminal keep their places

### Requirement: The window program of Windows answers for a picture after a refresh of the screen

`hanji.exe` tells `hanji-app` that a picture was drawn after the first refresh of the screen that follows the drawing. The answers for several pictures come in the order of the pictures.

#### Scenario: Each picture is drawn after the answer for the one before

- **WHEN** 30 pictures are drawn, each at once after the answer for the one before
- **THEN** the answers take about as long as 30 refreshes of the screen

#### Scenario: Pictures that do not wait for an answer

- **WHEN** 3 pictures are drawn without a pause
- **THEN** the app is told of the 3 in their order
