## ADDED Requirements

### Requirement: A notification that the app orders is given to Windows

On Windows the window program follows the order to give a notification with a notification of Windows under the identity `kr.co.salesmaker.hanji`. Its lines are the title, then the subtitle when the subtitle is not empty, then the text, each as it was ordered, and it makes no sound. A character that a document of XML 1.0 cannot hold is left out of its line. It is given so that Windows shows it as a banner on the screen and keeps it in the notification center, also while the window of hanji is in front. The window program tells the app the number of the notification, with whether Windows took it.

#### Scenario: A tab with a place text

- **WHEN** the app orders the notification 3 with the title `결제`, the subtitle `payment` and the text `허락 필요`
- **THEN** Windows holds a notification of hanji with the lines `결제`, `payment` and `허락 필요` in that order and without a sound, and the app is told that the notification 3 was given

#### Scenario: A tab without a place text

- **WHEN** the app orders a notification with the title `결제`, an empty subtitle and the text `완료`
- **THEN** the notification has the two lines `결제` and `완료`

#### Scenario: Lines with characters of markup

- **WHEN** the app orders a notification with the title `a <b>`, the subtitle `c & d` and the text `"e" 'f'`
- **THEN** the lines of the notification are `a <b>`, `c & d` and `"e" 'f'`

#### Scenario: Characters that XML cannot hold

- **WHEN** the app orders a notification whose title, subtitle and text are each `a`, the character U+001B and `b`
- **THEN** each of the three lines of the notification is `ab`

#### Scenario: hanji is in front

- **GIVEN** a window of hanji in front that shows the second tab
- **WHEN** the first tab begins to call
- **THEN** the banner of its notification is on the screen

#### Scenario: Windows refuses the notification

- **GIVEN** a notifier with an empty identity, which Windows refuses
- **WHEN** the notification 3 is given
- **THEN** the answer says that the notification 3 was not given

### Requirement: Windows holds one notification for a number

A notification that is given with the number of one that Windows still holds takes its place, and Windows shows its banner again. The order to take a notification away removes the one with that number from the screen and from the notification center of Windows, and leaves each other one.

#### Scenario: The same number again

- **GIVEN** the notification 3 with the text `완료`
- **WHEN** the notification 3 is given with the text `오류`
- **THEN** Windows holds one notification of hanji, and its last line is `오류`

#### Scenario: A tab that calls asks for another thing

- **GIVEN** a tab that calls because its agent waits for a permission, whose banner left the screen
- **WHEN** its agent reports that it waits for an answer while nobody looks at the tab
- **THEN** a banner with the line `답변 필요` is on the screen

#### Scenario: Two numbers

- **WHEN** the notifications 3 and 4 are given
- **THEN** Windows holds two notifications of hanji

#### Scenario: One of two is taken away

- **GIVEN** the notifications 3 and 4
- **WHEN** the notification 3 is taken away
- **THEN** Windows holds one notification of hanji, the notification 4

#### Scenario: A banner that is on the screen

- **GIVEN** the banner of the notification of a tab on the screen
- **WHEN** the person looks at that tab for 1 second
- **THEN** the banner is gone from the screen

#### Scenario: A number that Windows does not hold

- **GIVEN** the notification 4
- **WHEN** the notification 9 is taken away
- **THEN** Windows still holds the notification 4

### Requirement: The window program writes the name of hanji for the notifications

When the app asks what the system allows, the window program writes the name `hanji` as the value `DisplayName` of the key `Software\Classes\AppUserModelId\kr.co.salesmaker.hanji` of the registry of the user, before it answers. It does not write the name before the app asks. When the name cannot be written, it answers that nothing is allowed.

#### Scenario: The first question

- **GIVEN** a user whose registry does not hold the key of an identity
- **WHEN** a notifier with that identity is asked what the system allows
- **THEN** the key of that identity holds the value `DisplayName` with `hanji` when the answer is there

#### Scenario: Nothing was asked yet

- **GIVEN** a user whose registry does not hold the key of an identity
- **WHEN** a notifier with that identity starts and takes away what an earlier run left
- **THEN** the registry does not hold the key of that identity

#### Scenario: The name cannot be written

- **GIVEN** a notifier with an identity of 300 letters, which is longer than the name of a key may be
- **WHEN** it is asked what the system allows
- **THEN** it answers that nothing is allowed

#### Scenario: The window program is asked

- **WHEN** the app of a test orders the window program to tell what the system allows
- **THEN** the app is told what is allowed, and the key of `kr.co.salesmaker.hanji` holds the value `DisplayName` with `hanji`

### Requirement: What Windows allows is notifications and marks, or nothing

The window program answers the question what the system allows from the setting that Windows holds for the notifications of hanji: nothing when the setting says that they are turned off, and notifications and marks when they are enabled and while Windows gives no setting, which it does until the first notification of hanji was shown. It does not answer that the person has not decided.

#### Scenario: The notifications of hanji are enabled

- **WHEN** the setting of Windows is `Enabled`
- **THEN** the answer is notifications and marks

#### Scenario: The notifications are turned off

- **WHEN** the setting of Windows is `DisabledForApplication`, `DisabledForUser`, `DisabledByGroupPolicy` or `DisabledByManifest`, each in turn
- **THEN** each answer is nothing

#### Scenario: Windows gives no setting

- **WHEN** Windows gives no setting
- **THEN** the answer is notifications and marks

#### Scenario: No notification was shown yet

- **GIVEN** an identity under which no notification was shown
- **WHEN** a notifier with that identity is asked what the system allows
- **THEN** it answers notifications and marks

### Requirement: The button on the taskbar shows the count of the tabs that call

On Windows the window program follows the order to mark the icon with a disc on the button of hanji on the taskbar that shows the count, and for the count 0 it takes the disc away. The description of the disc is `알림 <count>개`, with the count as it was ordered. When Windows tells the window that its button on the taskbar was made, the window program sets the disc of the last count again. The window program goes on after the order.

#### Scenario: Two tabs call

- **WHEN** the app orders the mark 2
- **THEN** the button of hanji on the taskbar has a red disc with `2`, whose description is `알림 2개`

#### Scenario: The last call ends

- **GIVEN** the button with a disc
- **WHEN** the app orders the mark 0
- **THEN** the button has no disc

#### Scenario: The description of a count

- **WHEN** the descriptions are written for the counts 1 and 12
- **THEN** they are `알림 1개` and `알림 12개`

#### Scenario: The button is made anew

- **GIVEN** a window program that was ordered the mark 2, and a button of hanji whose disc another program took away
- **WHEN** the window gets the message of a button that was made
- **THEN** the button has the disc with `2`

#### Scenario: A mark after a button that was made

- **GIVEN** a window program that was ordered the mark 2
- **WHEN** its window gets the message of a button that was made, and the app of a test then orders the mark 0 and orders the window program to tell what the system allows
- **THEN** the app is told what is allowed

#### Scenario: The message of a button that was made

- **WHEN** a message of the window has the number that Windows registered under the name `TaskbarButtonCreated`, and another message has another number above 49,151
- **THEN** the first is read as the button that was made, and the second as nothing

#### Scenario: A mark and then a question

- **WHEN** the app of a test orders the mark 2 and then orders the window program to tell what the system allows
- **THEN** the app is told what is allowed

### Requirement: The disc of a count is a red circle with the count in white

The disc is a circle of the colour `#c42b1c` that touches the four edges of its square, with the count in white for a count from 1 to 9, and with `9+` for each greater count. It is one icon file with a picture of 16 and one of 32 pixels. A dot of the picture is transparent, of the colour of the circle, or white, and only a dot at the edge of the circle is in part transparent.

The digits are of a font of 3 by 5 dots, and the `+` is of 3 by 3 dots. In the rows below `#` is white:

| `1` | `2` | `3` | `4` | `5` | `6` | `7` | `8` | `9` | `+` |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `.#.` | `###` | `###` | `#.#` | `###` | `###` | `###` | `###` | `###` | `.#.` |
| `##.` | `..#` | `..#` | `#.#` | `#..` | `#..` | `..#` | `#.#` | `#.#` | `###` |
| `.#.` | `###` | `###` | `###` | `###` | `###` | `..#` | `###` | `###` | `.#.` |
| `.#.` | `#..` | `..#` | `..#` | `..#` | `#.#` | `..#` | `#.#` | `..#` | |
| `###` | `###` | `###` | `..#` | `###` | `###` | `..#` | `###` | `###` | |

In the picture of 16 pixels a dot of a digit is 2 by 2 pixels. The digit of a count from 1 to 9 has its upper left corner at the pixel 5 from the left and 3 from the top, counted from 0. For a greater count the `9` has its upper left corner at the pixel 3 from the left and 3 from the top, and the `+`, with dots of 1 pixel, at the pixel 10 from the left and 3 from the top. The picture of 32 pixels is the same with each length doubled.

#### Scenario: The picture of each count up to nine

- **WHEN** the pictures of 16 and of 32 pixels are drawn for each count from 1 to 9
- **THEN** the white pixels of each picture are those of the digit of its count at its place and size, each other pixel whose middle is nearer to the middle of the picture than half its width less one pixel has the colour `#c42b1c` and is not transparent, and each pixel whose middle is farther than half its width and one pixel is transparent

#### Scenario: More than nine

- **WHEN** the pictures are drawn for the counts 10, 12 and 4,294,967,295
- **THEN** the three are the same picture, whose white pixels are those of the `9` and of the `+` at their places and sizes, on the same circle

#### Scenario: The file of a disc

- **WHEN** the icon file is written for the count 3
- **THEN** it names two pictures, of 16 and of 32 pixels with 32 bits a pixel, and each holds the picture that was drawn for that size

#### Scenario: Windows reads the file of a disc

- **WHEN** Windows is asked for an icon from the file of the count 3 and from that of the count 12
- **THEN** it gives an icon each time

### Requirement: A click on a notification of Windows is told to the app

When the person clicks a notification of hanji while the window program runs, the window program tells the app the number of that notification. A notification that the person closes, and one that leaves the screen by itself, is told to nobody.

#### Scenario: The person clicks a notification

- **GIVEN** a window of hanji that shows the second tab, and the notification of the first
- **WHEN** the person clicks the notification
- **THEN** the window shows the first tab

#### Scenario: The banner leaves the screen by itself

- **GIVEN** a window of hanji that shows the second tab, and the banner of the notification of the first
- **WHEN** the banner leaves the screen without a click
- **THEN** the window still shows the second tab

### Requirement: The window of Windows comes to the front on the order to show it

On the order to show the window, the window program restores a window that was minimised and brings the window to the front, so that the keys that the person then types reach hanji. A window that was not minimised keeps its size and its place.

#### Scenario: Another program is in front

- **GIVEN** a window of hanji behind the window of another program, and the notification of a tab
- **WHEN** the person clicks the notification and types a line
- **THEN** the window of hanji is in front, and the terminal of that tab gets the line

#### Scenario: The window was minimised

- **GIVEN** a window of hanji that was minimised, and the notification of a tab
- **WHEN** the person clicks the notification
- **THEN** the window is open and in front

#### Scenario: The window fills the screen

- **GIVEN** a window of hanji that was made as large as the screen
- **WHEN** the app of a test orders the window program to show the window
- **THEN** the window is still as large as the screen

### Requirement: The notifications of hanji are taken away at the start and at the end of the window program

When the window program starts, it takes away each notification of hanji that Windows still holds, also one that another window program of hanji gave. When it ends, it takes away each notification that it gave, and leaves those of another window program of hanji.

#### Scenario: A run before left a notification

- **GIVEN** a notification that a notifier gave and did not take away
- **WHEN** another notifier with the same identity takes everything away
- **THEN** Windows holds no notification of that identity

#### Scenario: A window program that was killed left a notification

- **GIVEN** a window program that gave a notification and was killed
- **WHEN** a window program starts
- **THEN** Windows holds no notification of hanji

#### Scenario: One of two ends

- **GIVEN** two notifiers with the same identity, each with a notification 3 that it gave after both started
- **WHEN** the first ends
- **THEN** Windows holds one notification of that identity, that of the second

#### Scenario: The window program ends

- **GIVEN** a window program that gave a notification
- **WHEN** the app of a test orders it to end
- **THEN** Windows holds no notification of hanji
