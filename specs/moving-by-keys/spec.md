# moving-by-keys

## Purpose

A person who has their hands on the keys chooses a setting, and the folder of the first start, without the mouse. This spec says what the keys go through, in which order they go, what presses, and how the person sees where they are.

The words of this spec:

- The keys go through one part of the window at a time: the settings of the spec `settings` while they are open, and the first start of the spec `first-start` while it stands. In every other part of the window this spec says nothing.
- A place is a node of that part with an `:on-click` and a width and a height over 0. The reached place is the one at which the keys are.
- A row is made of the places that stand beside each other: of two of them, the middle of one lies within the height of the other.
- The accent colour is the token `color-border-accent` of the spec `design-tokens`.

## Requirements

### Requirement: Tab goes through every place

Tab without another key reaches the next place, in the order in which the nodes stand in the part, also one that is scrolled out of view. Shift with Tab reaches the one before. After the last place comes the first, and before the first the last. While no place is reached, Tab reaches the first place and Shift with Tab the last. A Tab with Control, Option or Command is none of these keys.

#### Scenario: Through the settings and around

- **GIVEN** open settings of the default configuration
- **WHEN** the person presses Tab once for each place, and once more
- **THEN** it reaches `닫기`, then each place of the rows from the first row to the last, and then `닫기` again

#### Scenario: Backwards

- **GIVEN** open settings in which no place is reached
- **WHEN** the person presses Shift with Tab as many times as there are places, and once more
- **THEN** the last row, which opens the file of the configuration, is reached, then each place before it up to `닫기`, and then the last row again

#### Scenario: Through the first start

- **GIVEN** a first start that offers `workspace` and `홈 폴더`
- **WHEN** the person presses Tab five times
- **THEN** it reaches `workspace`, `홈 폴더`, `다른 폴더 고르기…`, `시작`, and then `workspace` again

#### Scenario: Tab with another key

- **GIVEN** open settings in which no place is reached
- **WHEN** the person presses Control with Tab, and in other cases Command with Tab, and Option and Shift with Tab
- **THEN** no place is reached

### Requirement: The arrows go between the rows and along one

The arrow down reaches a place in the nearest row under the reached place, and the arrow up one in the nearest row over it: the place whose middle is nearest to that of the reached one from left to right. The arrow to the right and the one to the left reach the next place of the same row to that side. Where no place lies that way, the reached place stays. While no place is reached, each arrow reaches the first place. An arrow with another key is none of these keys.

#### Scenario: Down and up

- **GIVEN** open settings in which the third choice of `커서 모양` is reached, over the switch `커서 깜빡임`
- **WHEN** the person presses the arrow down and then the arrow up
- **THEN** the switch is reached, and then the third choice of `커서 모양`, whose middle is nearest to that of the switch

#### Scenario: From a place as wide as the row

- **WHEN** the row under a place that is as wide as the settings holds three choices at its right side, and the person presses the arrow down there
- **THEN** the first of the three is reached

#### Scenario: Along a row

- **GIVEN** open settings in which the first choice of `커서 모양` is reached
- **WHEN** the person presses the arrow to the right three times, and then the arrow to the left three times
- **THEN** the second choice is reached, then the third, which stays reached, and then the second and the first, which stays reached

#### Scenario: At the first and the last row

- **WHEN** the first place is reached and the person presses the arrow up, and in another case the last one is reached and the person presses the arrow down
- **THEN** the reached place stays in both

#### Scenario: The first arrow

- **WHEN** no place is reached, and the person presses the arrow down, and in other cases the arrow up, to the left and to the right
- **THEN** the first place is reached in each

#### Scenario: An arrow with another key

- **GIVEN** open settings in which no place is reached
- **WHEN** the person presses the arrow down with Shift, and in other cases with Control, with Option and with Command
- **THEN** no place is reached

### Requirement: Space and Return press the reached place

Space and Return, each without another key, do what a click on the reached place does, and its command runs once for a press, however long the key is held. A menu that the command opens stands under that place. In the settings the place stays the reached one after either key. In the first start it stays after Space, and after Return no place is reached. While no place is reached, Space does nothing, Return does nothing in the settings, and in the first start it does what the spec `first-start` says.

#### Scenario: A switch

- **GIVEN** open settings in which the switch `최대화해서 열기` is reached and off
- **WHEN** the person presses Space, and then Return
- **THEN** the switch is on, and then off again, it is the reached place after each, and no program gets a byte

#### Scenario: A held key

- **GIVEN** open settings in which the `+` of `글자 크기` is reached, with the size 14
- **WHEN** the person holds Space until the key repeats, and then Return until it repeats
- **THEN** the size is 15, and then 16

#### Scenario: Return is held on a folder of the first start

- **GIVEN** a first start in which `홈 폴더` is reached
- **WHEN** the person holds Return until the key repeats
- **THEN** `홈 폴더` is the chosen folder, the first start stands, and no tab opens

#### Scenario: Space and Return with another key

- **GIVEN** open settings in which the switch `최대화해서 열기` is reached and off
- **WHEN** the person presses Shift with Space, and then Shift with Return
- **THEN** the switch is off and stays the reached place

#### Scenario: A menu

- **GIVEN** open settings in which the row `글꼴` is reached
- **WHEN** the person presses Return
- **THEN** the menu of the fonts opens with its upper left corner at the lower left one of that row

#### Scenario: Nothing is reached

- **GIVEN** open settings in which no place is reached, and in another case a first start
- **WHEN** the person presses Space, and in the settings then Return
- **THEN** the settings and the first start stand as they did, and no value changes

#### Scenario: A folder of the first start

- **GIVEN** a first start that offers `workspace` and `홈 폴더`, of which `workspace` is the chosen one and `홈 폴더` is reached
- **WHEN** the person presses Space, and in another case Return
- **THEN** `홈 폴더` is the chosen folder in both, and the first start stands. After Space `홈 폴더` is the reached place, and after Return none is

### Requirement: A held key goes on through the places

Tab, Shift with Tab and the arrows reach one place more with each repeat of a held key.

#### Scenario: Tab is held

- **GIVEN** open settings in which no place is reached
- **WHEN** the person holds Tab until the key repeats once
- **THEN** the second place is reached

#### Scenario: An arrow and Shift with Tab are held

- **GIVEN** open settings in which the first choice of `커서 모양` is reached
- **WHEN** the person holds the arrow to the right until the key repeats once, and then Shift with Tab until it repeats once
- **THEN** the third choice is reached, and then the first

### Requirement: A line stands around the reached place

A line of 2 points stands around the reached place with 2 points between the two, and its corners have the radius of the place and 4 points more. Its colour is the `:focus-border` of the place or else of the nearest node around it that has one, and the `:foreground` of the terminal colours where no node has one. In the default configuration it is the accent colour. It takes no room, lies over what the part shows, and is cut where a `scroll` around the place is cut. It stands around the reached place alone, and while the app asks a question or the panel of the computers is open it is not drawn. What VoiceOver reads, and where its cursor stands, do not follow the keys.

#### Scenario: The line in the default configuration

- **WHEN** a place of the settings is reached in the light appearance, and in other cases in the dark one, and a folder of the first start in the light one
- **THEN** a line of 2 points stands 2 points around it, in `#2f6bdb` in the light appearance and in `#6f9cf3` in the dark one, and no other node has moved

#### Scenario: The next place

- **GIVEN** open settings in which a place is reached
- **WHEN** the person presses Tab
- **THEN** one line stands, around the next place

#### Scenario: A choice beside the chosen one

- **WHEN** the choice beside the chosen one of `커서 모양` is reached
- **THEN** the line around it lies over the background of the chosen one where the two meet

#### Scenario: VoiceOver is on

- **WHEN** the keys reach a place while VoiceOver is on
- **THEN** the elements that VoiceOver goes through are those of before, and nothing is announced

#### Scenario: The corners

- **WHEN** a place of 80 by 20 points at 10 and 10 with a radius of 6 is reached
- **THEN** the line lies around the area of 88 by 28 points at 6 and 6, with a radius of 10

#### Scenario: The colour comes from the nearest node

- **WHEN** a `column` has the `:focus-border` `"#ff0000"`, and of its places one has none, one has `"#00ff00"`, and one stands in a row that has `"#00ff00"`
- **THEN** the line is `#ff0000` around the first, and `#00ff00` around the two others

#### Scenario: A part without the property

- **WHEN** the part `:settings` of the person gives no node a `:focus-border`, and a place in it is reached
- **THEN** the line has the `:foreground` of the terminal colours of the present appearance

#### Scenario: A question is asked

- **GIVEN** open settings in which a place is reached
- **WHEN** the app asks whether to close a tab, and the person presses the arrow down and then Escape
- **THEN** no line stands while the question stands, and after it the line stands around the same place

#### Scenario: The panel of the computers

- **GIVEN** open settings in which a place is reached
- **WHEN** the panel of the computers opens, and then closes
- **THEN** no line stands while it is open, and after it the line stands around the same place

#### Scenario: A place at the edge of a scroll

- **WHEN** the reached place is higher than the `scroll` that it stands in
- **THEN** nothing of the line is drawn outside that `scroll`

### Requirement: The part scrolls to the reached place

When the keys reach a place, and when Space or Return presses one, each `scroll` around it scrolls as far as the line around the place needs to be seen whole, and no further. A notice that the spec `window` puts over the lower end of the part covers the place and its line as it covers what else lies there.

#### Scenario: The last place of a low window

- **GIVEN** open settings in a window so low that the last row is out of view
- **WHEN** the person presses Shift with Tab, and then the arrow up until the first place is reached
- **THEN** the last row is seen with its whole line, whose lower edge is that of the `scroll` or stands over it, and at the end the first place is seen with its whole line

#### Scenario: A scroll in a scroll

- **WHEN** the reached place stands out of view in a `scroll` that itself stands partly out of view in another one
- **THEN** both scroll, until the whole line is in view

#### Scenario: Space after the wheel

- **GIVEN** open settings in a low window, in which a switch was reached and the wheel then turned until it was out of view
- **WHEN** the person presses Space
- **THEN** the switch has the other value and is in view with its line

#### Scenario: A notice over the last place

- **GIVEN** open settings in a low window with a notice at their lower end
- **WHEN** the person presses Shift with Tab
- **THEN** the last place is reached, the settings are scrolled to their end, and the notice stands over them

#### Scenario: A place in view

- **WHEN** the next place is in view with room for the line, and the person presses Tab
- **THEN** nothing scrolls

#### Scenario: Several keys at once

- **GIVEN** open settings in a low window
- **WHEN** the person presses Tab as many times as there are places before the window draws again
- **THEN** the last place is reached and seen

### Requirement: The reached place is given up

No place is reached after a press of a button of the mouse, after the settings open, close or change to the first start, and after the number of the places of the part changed. The next of these keys begins as at the opening. When what the part shows changes and the number stays, the place that is now at the same number is the reached one, and the line stands around it.

#### Scenario: A click

- **GIVEN** open settings in which a place is reached
- **WHEN** the person clicks a choice of `커서 모양`, and then presses Tab
- **THEN** the choice is taken and no line stands, and after Tab `닫기` is reached

#### Scenario: A press beside the places

- **GIVEN** open settings in which a place is reached
- **WHEN** the person presses the left button beside every place, and in another case the right button over one
- **THEN** no line stands

#### Scenario: The first start comes

- **GIVEN** open settings in which a place is reached
- **WHEN** the first start comes in their place
- **THEN** no line stands, and the next Tab reaches its first place

#### Scenario: The settings are opened again

- **GIVEN** open settings in which a place is reached
- **WHEN** the person closes them and opens them again
- **THEN** no line stands

#### Scenario: A folder more

- **GIVEN** a first start in which `다른 폴더 고르기…` is reached
- **WHEN** the person presses Space and chooses a folder in the folder panel that the rows do not hold
- **THEN** one row more stands, and no line

#### Scenario: A choice that leaves the number as it is

- **GIVEN** open settings in which the second choice of `커서 모양` is reached
- **WHEN** the person presses Space
- **THEN** the choice is taken, and the line stands around it

#### Scenario: Another setting at the same number

- **GIVEN** open settings in which a switch is reached
- **WHEN** a file is saved that sets the option of that switch and no longer that of another, so that one place goes and one comes
- **THEN** the line stands around the place that is now at the same number
