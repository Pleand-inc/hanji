## ADDED Requirements

### Requirement: A notification of Windows shows the icon of hanji

When the app asks what the system allows, the window program has the file `hanji.png` in the folder `%LOCALAPPDATA%\hanji` hold the picture of the notifications, and the value `IconUri` beside the name of hanji in the registry hold the path of that file, both before it answers. Windows shows that picture beside the name on the banner of each notification of hanji. The window program makes the folder when it is not there, and does not write a file that holds the picture already. It writes neither the file nor the value before the app asks. When the file or the value cannot be written, a value that is there stays, none is written where there is none, and the answer and the notifications are those that they are without the picture.

#### Scenario: A banner on the screen

- **GIVEN** a PC with Windows 11, and a hanji of which a version before gave notifications without the icon
- **WHEN** a tab calls, and after the person looked at it calls again
- **THEN** each of the two banners shows the light sheet with the dark prompt sign beside the name `hanji`, and not the picture that Windows gives a program without an icon

#### Scenario: The first question

- **GIVEN** a user whose registry holds the name of an identity and no value `IconUri`, and a folder for the picture that is not there
- **WHEN** a notifier with that identity is asked what the system allows
- **THEN** the file `hanji.png` in that folder holds the picture of the notifications, and the value `IconUri` of the identity holds the path of that file, when the answer is there

#### Scenario: The picture of another version

- **GIVEN** a file `hanji.png` in its folder that holds another picture
- **WHEN** a notifier is asked what the system allows
- **THEN** the file holds the picture of the notifications

#### Scenario: The picture is there already

- **GIVEN** a file `hanji.png` that holds the picture of the notifications and that nobody may write
- **WHEN** a notifier is asked what the system allows
- **THEN** the value `IconUri` holds the path of that file, and the file is as it was

#### Scenario: The picture cannot be written

- **GIVEN** a file that stands at the place of the folder for the picture
- **WHEN** a notifier is asked what the system allows and then given the notification 3
- **THEN** it answers that notifications and marks are allowed, and that the notification 3 was given, and the registry holds the name of hanji and no value `IconUri`

#### Scenario: The picture cannot be written over the one of another version

- **GIVEN** a file `hanji.png` that holds another picture and that nobody may write, and a value `IconUri` with its path
- **WHEN** a notifier is asked what the system allows
- **THEN** it answers that notifications and marks are allowed, and the value and the file are as they were

#### Scenario: The value cannot be written

- **GIVEN** a folder for the picture whose name holds half of a pair of UTF-16, which no text of the registry is written with
- **WHEN** a notifier is asked what the system allows
- **THEN** it answers that notifications and marks are allowed, and the registry holds the name of hanji and no value `IconUri`

#### Scenario: Nothing was asked yet

- **WHEN** a notifier starts and is given a notification, and was not asked what the system allows
- **THEN** there is no file `hanji.png` in its folder, and the registry holds no value `IconUri` for its identity

#### Scenario: The window program is asked

- **WHEN** the app of a test orders the window program to tell what the system allows
- **THEN** the key of `kr.co.salesmaker.hanji` holds the value `IconUri` with the path of `hanji.png` in the folder `hanji` of `%LOCALAPPDATA%`, and that file holds the picture of the notifications, when the app is told what is allowed

### Requirement: The command for the resource file makes the picture of the notifications

The repository holds the picture of the notifications, `crates/hanji-window/hanji.png`, which the command that makes the resource file of the icon makes with it from `bundle/icon.png`. It is a PNG of 256 by 256 pixels and of less than 50,000 bytes, each dot of which is that of the picture of 256 pixels in the resource file. When the command refuses `bundle/icon.png`, it leaves this picture as it was too.

#### Scenario: The picture of the repository

- **WHEN** the command is run with the `bundle/icon.png` of the repository in a folder that holds no picture of the notifications
- **THEN** it writes a PNG of 256 by 256 pixels and of less than 50,000 bytes, with the dots of the one that the repository holds, which are those of the picture of 256 pixels in the resource file

#### Scenario: A picture that the command refuses

- **WHEN** the command runs with each `bundle/icon.png` that it cannot use for the resource file, and without one
- **THEN** each time the picture of the notifications is as it was
