## MODIFIED Requirements

### Requirement: The cursor blinks only when it is asked to

The cursor blinks only when the program or the description asks for it, and stands still after 10 s without a key, without output, without a configuration that came into force and without an opening of the settings. What the program asks for goes before what the description says.

#### Scenario: Nobody asks for a blinking cursor

- **WHEN** neither the program nor the description asks for a blinking cursor
- **THEN** the cursor stays drawn, and no frame is made for it

#### Scenario: A cursor that blinks

- **WHEN** a program asked for a blinking cursor, and 10 s pass without a key and without output
- **THEN** the cursor blinks during them and then stays drawn, and no further frame is made for it

#### Scenario: The description asks for a blinking cursor

- **WHEN** the description asks for a blinking cursor, the program asks for nothing, and the user presses a key
- **THEN** the cursor blinks

#### Scenario: A configuration comes into force while the cursor stands still

- **WHEN** the description asks for a blinking cursor, 10 s passed without a key and without output, and a file of the person is saved so that the configuration comes into force anew
- **THEN** the cursor blinks again, for 10 s

#### Scenario: The settings open while the cursor stands still

- **WHEN** the description asks for a blinking cursor, 10 s passed without a key and without output, and the person chooses `설정…` in the menu
- **THEN** the cursor of the sample in the settings blinks, for 10 s

#### Scenario: Output without a key

- **WHEN** the description asks for a blinking cursor, and a program prints a line every 6 s while no key is pressed
- **THEN** the cursor still blinks after 18 s

#### Scenario: The program asks for a steady cursor

- **WHEN** the description asks for a blinking cursor, and the program sends `CSI 2 SP q`
- **THEN** the cursor stays drawn, and no frame is made for it
