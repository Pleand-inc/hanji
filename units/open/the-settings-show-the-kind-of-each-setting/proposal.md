# The settings look as drawn

## Why

The settings are rows of framed buttons with one weight. `켬` and `끔` stand beside each other as two buttons, a folder and a font are changed by a button `고르기` that says nothing of the value, the groups have no name, and the rows run over the whole width of a wide window. A person who looks for a setting reads every row.

The settings get the look that was drawn for them: one column in the middle, groups with a title, and a control that shows the kind of the setting.

## What changes

- The settings are one column of at most 600 points in the middle of their place, on a page of their own colour. The title is `설정`, and a small `✕` beside it closes them.
- The rows stand in four groups with the titles `시작`, `모양`, `입력` and `직접 만들기`.
- A setting with the values on and off is a switch. One of a few values stands on a track with the others. The size of the text stands between `−` and `+`. A folder and a font are a row that shows the value and opens the choice when it is clicked.
- The rows are 52 points high, with the name at 14 points. Some have a second line that says what the setting does.
- Rows are named anew: `새 탭의 폴더` is `시작 폴더`, `꺼진 탭 시작` is `꺼진 탭` with `볼 때 시작` and `바로 시작`, `시작할 때 최대화` is `최대화해서 열기`, and `에이전트에게 맡기기` is `Claude에게 맡기기`. The item of the menu `hanji` and the notice of a folder that is gone say the same words.
- The first start stands on the same page colour, and its chosen folder has the colour of the card.
- The signs `+`, `⚙︎`, `▾` and `✕` are 16 points and not 12.

## What stays

- Every option that the settings offer, its values, where a choice is kept, and what a row says of a value that a file sets.
- The ways to open and to close the settings.
- The rows of the tabs, their marks, their colours and their height.
- The button with words, which the tab bar and a window without a tab use.

## Limits

- No sample shows how the terminal will look before a font or a colour is chosen. It comes in a unit of its own.
- No key moves through the rows. They are pressed with the mouse or through VoiceOver. It comes in a unit of its own.
- A person whose file of lines holds the whole output of `hanji lines` keeps the sizes and the colours that they saved, and sees the new settings with them.
- In a window 480 points wide the column is 192 points wide. The controls are whole there, and a name or a value beside them can be cut with an ellipsis, such as `배경의 진하기` and `커서 모양` beside their three choices.
- The background of a row that opens something covers the thin line of its group while the pointer is over the row, and beside its round lower corners a few pixels keep the colour of the group.
- While a file of the person fails to load, a switch keeps the opposite of the value in force at each click. A second click does not take the first one back before the file loads, as a second click on `+` adds nothing there.
- The words name Claude, also for a person whose start command is another agent.
- A person who wrote the part `:settings` of their own keeps it. It can call the components of the default configuration, of which two changed what they take.

## Capabilities

- `settings`: the groups, the rows and their words.
- `components`: the switch, the steps of a size and the row that opens something are new. The choice, the row of a setting, the settings, the first start and the small button change.
- `design-tokens`: six colours and eleven sizes are new. The card and the distance of the groups have other values.
- `catalog`: the entries of the new components, and the counts that they change.
- `lines`: a line for the panel reaches the page and the track too, and the count of the tokens that `hanji lines` prints.
- `tabs`, `first-start`, `window`, `windows`, `attention`, `lisp`: the new words of the rows, of an item of the menu and of a notice.
