# Design

The work is in the default configuration. No form of the language, no command and no option is new.

## The control shows the kind of the setting

| Kind | Settings | Control |
| --- | --- | --- |
| On or off | `최대화해서 열기`, `알림`, `커서 깜빡임`, `굵은 글자 밝게`, `선택하면 복사` | `스위치`, `C-15` |
| One of a few | `꺼진 탭`, `배경의 진하기`, `커서 모양`, `Option 키` | `고르는 칸`, `C-7`, on a track |
| A size | `글자 크기` | `크기 조절`, `C-16` |
| Chosen elsewhere | `시작 폴더`, `글꼴`, `Claude에게 맡기기`, `설정 파일` | `여는 줄`, `C-17` |

`setting-values.scm` holds for each setting its option, its name, its second line, the kind of its control and what the control takes. `settings-part.scm` builds the row from that. A setting whose value a file sets, or that stands while the default configuration is chosen, is a row without a control, of whichever kind it is.

## What a click takes

A switch is the target by itself, and the row around it is not. A row that opens something is the target as a whole. A text of a row has an equal share of the width, so a target that is as wide as the value alone cannot be made, and a whole row is the larger target.

The switch is 40 by 24. 24 is the least side of a target, and the drawing has 22.

## The layout of a row

A padding of a row is one number for its four sides, and a child that is higher than what the padding leaves stands at its upper edge. So a row has no padding: it has a gap of `spacing-setting` and an empty node at each end, as the row of a folder has since the first start.

## The colours

The contrast of each pair was computed as WCAG 2 defines it.

| Token | Light | Dark | What was asked of it |
| --- | --- | --- | --- |
| `color-background-page` | `#ffffff` | `#18181a` | `color-text-quiet` on it 7.39 and 7.95 |
| `color-background-raised` | `#f6f6f8` | `#222226` | It was `#fbfbfc` and `#2a2a2e`. `color-text-quiet` on it 6.85 and 7.11 |
| `color-background-track` | `#e6e6ea` | `#2e2e34` | The words on it 13.52 and 10.82 |
| `color-background-thumb` | `#ffffff` | `#4b4b54` | Against the track 1.24 and 1.56, the words on it 16.83 and 6.92 |
| `color-background-off` | `#8a8a94` | `#7c7c86` | Against the card 3.17 and 3.84 |
| `color-background-off-hover` | `#74747e` | `#8c8c96` | Against `color-background-off` 1.35 and 1.24 |
| `color-background-knob` | `#ffffff` | `#ffffff` | Against a switch that is off 3.42 and 4.13, one that is on 4.94 and 5.17 |

The switch that is on has `color-background-accent`, which has 4.58 and 3.07 against the card.

A line of the person that sets the panel gives its colour to the page, to the card and to the track, where no line sets them, and the thumb then has the colour of the shown tab. Without this a person with a look of their own would get a white page beside a list in their colour, and words in their colour on a track and a thumb that were chosen for other words. The card did so before this unit. `GROUNDS_OF_THE_SETTINGS` in `crates/hanji-configuration/src/tokens.rs` holds the four with the colour that each follows.

## What differs from the approved drawing

| In the drawing | In hanji | Reason |
| --- | --- | --- |
| A switch that is off is `#c9c9d1` and `#45454d` | `#8a8a94` and `#7c7c86` | Those of the drawing have 1.52 and 1.67 against the card, and what shows a state needs 3 |
| A switch is 38 by 22 with a knob of 18 | 40 by 24 with a knob of 20 | 24 is the least side of a target |
| The value with `›` is what is clicked | The whole row is | A target as wide as its words cannot be made, and the row is the larger one |
| A sample of the terminal stands over `모양` | None | A unit of its own |
| Tab and the arrows move through the rows | They do not | A unit of its own |

## Decisions

| Decision | Reason | Not chosen |
| --- | --- | --- |
| `단추` stays | The tab bar uses it | Taking it out: a person's tab bar would lose its button |
| The name of a close button is `닫기` and its sign `✕` | The act is read aloud by its word, and the sign is the one of the drawing | A button with the word: the weight of the head would be on it |
| A pressed switch has the background that it gets with the click | The press shows where it goes | `color-background-shown`: a grey switch looks as off |
| The card and the track have 1.15 and 1.17 between them, and no least ratio is asked | What stands on the track shows where it is | A darker track: the words on the choices that are not chosen would look pressed |
| `Claude에게 맡기기` stands over `설정 파일` | More people can use it, and the drawing has this order | The order of before |
| `꺼진 탭` has the second line `hanji를 다시 켰을 때` | Its two values say when a tab starts, and nothing else says after what | A longer name |
| The example of a choice is a value of `꺼진 탭` | No other row has a value of several words, and the example shows that the track is as wide as they need | A value of `커서 모양`: each is of two or three letters |
| The wheel scrolls the settings over the whole page, also beside the column | The column is in the middle, and the pointer of a person who just opened the settings is often beside it | The column alone |
| The row `설정 파일` names `init.scm`, also for a person who has a `hanjirc` alone | It is the file that the click opens | The name of the file that the person has |
| A second click on a switch keeps what the first one kept while a file of the person fails to load | Each click starts from the value in force, as a step of the size does | A switch that shows a value that is not in force |
| The words name Claude, whatever the start command is | hanji starts Claude where nobody set another command, and a name that follows the command would be the name of a program | `에이전트`, the word of before: the drawing took it out |
| The scenario of a fault inside a look misspells the panel as `color-background-pannel` | `color-background-pane`, its spelling before, is one letter from the new `color-background-page` too | A rule for two names that are equally near |

## The questions of the design levels

| Level | Question | Answer | Its check |
| --- | --- | --- | --- |
| Screen | Do the current state and the available actions match? | A switch shows what holds, and a row whose value a file sets has no control | `components`: "A switch that is on and one that is off"; `settings`: "`init.scm` sets the size" |
| Screen | Does a change of state move only what the user asked to move? | A knob moves inside its switch, and the chosen value is told by the thumb and by bold words. The steps stand around a place of a fixed width | `components`: "Another size moves no step" |
| Layout | Does each region keep its size? | The column is 600 wide at most and scrolls in a low window. A value that does not fit is cut | `components`: "A value that does not fit" |
| Content | Has one thing one name on each screen? | The folder in which a tab opens is `시작 폴더` in the settings and in the notice that names it | `tabs`: "An opening that fails leaves no tab" |
| Catalogue | Does each component name its states and tokens? | Three entries come, each with its states | `catalog` |

## Scenario review

The first run searched 54 requirements with 250 scenarios: 141 clauses, of which 17 were not shown or were shown in part, and 8 behaviors. The scenarios were counted after the run, as those of the unit less those that came later.

The second run searched 2 requirements that changed while the unit was built, "Each component has an example of each of its states" and "`look` applies the lines of a look under those of the file": 25 clauses, of which 4 were shown in part, and no behavior.

Ended: 2027-01-01T05:41:16Z

Cut:

- `components`, "Each button of the settings runs its command": taken out, because the settings hold no button with words. Its three behaviors stand in "The settings hold a head and a row for each setting" (the close button), in "The row that opens something is one target with an arrow" (the folder, the font, the file and the agent) and in "The steps of a size stand around it".
- `components`, "The choices of one setting stand in one frame": taken out, and written anew as "A track holds what belongs to one setting", because the frame is a track with a background and without a line, and holds the steps of a size too.
- `components`, "The row of a setting shows a name, what holds and what can be done": the rows that open something were split off into a requirement of their own, because the whole of such a row is a target and a row of a setting is none.
- `components`, "The switch turns one setting on and off": its command has a scenario of its own, "The command of a switch", apart from its look.
- `design-tokens`, "A switch can be seen, and so can its knob": written apart from "The backgrounds of the pointer and of a press can be told from what is around them", because its least ratio is 3 and not 1.15.

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| The switch and the steps end at the right of their row | | "A row without words", "A row with the steps of a size" |
| The region of the settings has a padding at each side | | "The wheel beside the column" |
| The second lines of the table | | "The settings of a person without a configuration", "The rows without a configuration of the user" |
| The first value in force holds for a row that the default configuration sets | | "The default configuration is chosen", with `꺼진 탭` |
| The examples of the switch are of `알림` | | "The examples of the settings" |
| The knob stands 2 points inside its switch | | "A switch that is on and one that is off" |
| The steps on a track without a height | | "A track that leaves its choices no height" |
| The corners of a step | | "The steps around 14" |
| The lines, the distances, the arrow and the halves of a row that opens something | | "The lines and the arrow of a row that opens something", "Lines that do not fit" |
| A least ratio is asked without rounding | | "A ratio that is 3 after rounding alone" |
| The ratios of a switch in the other appearance | | The scenarios of the knob and of a switch that is on |
| The page in a look, in the file, in both orders and in a line that was left out | | The scenarios of "The settings take the colours that a line gives the panel" |
| Only the strip of the column scrolls | "in a region that is as large as the place" | "The wheel beside the column" |
| A row of a folder or a font that cannot be changed still shows an arrow | "offers nothing" of the spec `settings` | "The default configuration is chosen", "A folder that a file sets" |
| The words of `Claude에게 맡기기` are others than those of the drawing | The column "Second line" of the table | "The commands of the rows" |
| The row `설정 파일` names `hanjirc` for a person who has no other file | "the file that the click opens, also when the person has no such file" | "The line of the file" |
| A line for the panel leaves the words on the track and on the thumb unreadable | The sentence on the track and on the thumb | "A panel, and a colour for the shown tab" |
| A second click on a switch takes the first one back while a file fails to load | "a second click on a switch keeps what the first one kept" | "A switch is clicked twice while a file fails to load" |
| The words follow the start command | "The row and the item name Claude, whatever the start command is" | "The options set the commands" |
| The proposal said that every folder of the first start stands on the card | The sentence of the proposal, which now names the chosen one | The spec `components` of the first start |
| What each example holds, such as the words of the buttons, the permission of a row that waits, the folder of a row that opens something and the home folder | | "The shown row and the long name", "The examples of the settings", "The examples of the lines and of the first start", "The examples that share what they hold" |
| The column in the place of a fault of a look | | "A fault inside a look" |
| A look with a name of another form is not read, also inside `looks/` | | "A name that is no name of a look" |

Asked:

- none

Dropped:

- none

Not searched: the sentences and the scenarios of the table above.
