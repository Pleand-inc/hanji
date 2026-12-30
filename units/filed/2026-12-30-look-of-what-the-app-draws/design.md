# Design: the look of what the app draws by itself

## Context

The parts of the window come from the configuration (`configuration/*.scm`) and take their measures and colours from its tokens. Four things do not, in three modules:

| What | File | Its numbers before |
| --- | --- | --- |
| The panel of the computers | `crates/hanji-app/src/others/panel.rs` | Text 14, title 16, button 32 high, radius 6, edge in the full colour of the text, words of a button from the left in a width that is estimated |
| A question, and a text in the place of a terminal | `crates/hanji-app/src/block.rs` | Text 14, button 88 by 32, radius 6, the same edge, words 15 from the left |
| A window without a holder | `crates/hanji-app/src/without_a_holder.rs` | The same numbers, written once more |

Each has the same reason to stand outside the configuration: it has to be there when the configuration is not, or it carries a decision about trust that no file of a person may redraw. All get `Colors`, which holds the text and the background of the terminals, and nothing of the tokens.

## Decisions

### One module gives the look

`crates/hanji-app/src/own_look.rs` holds the measures and `OwnLook`, which is made from `Colors`: the colours, the button, the outline and the sheet under a panel. The three modules place their parts and ask it for the shapes. No measure of a button or of an edge stands in one of them any more.

Dropped:

- Drawing the four with the parts of the configuration. A window without a holder is shown when no configuration is loaded, and a part of a person could hide the digits that they are to compare.
- Reading the tokens for the measures. They would then have two forms, one with a configuration and one without, and the second would need the numbers anyway. The accepted cost is that `set size-control` does not reach them. A test holds the numbers and the tokens of the default configuration together.

### The colours are mixed from two

The background and the text of the terminals are the only colours that are always there, and a look of a person sets them. The parts of the mix were chosen so that the result is close to the tokens of the default configuration in both appearances:

| Colour | Part of the text | Token beside it | Light, mix and token | Dark, mix and token |
| --- | --- | --- | --- | --- |
| Edge | 20% | `color-border-edge` | `#d2d2d2`, `#cfcfd6` | `#444446`, `#3f3f46` |
| Surface under rows | 3% | `color-background-raised` | `#f8f8f8`, `#fbfbfc` | `#222224`, `#2a2a2e` |
| What is chosen | 10% | `color-background-hover` | `#e8e8e9`, `#e8e8ec` | `#303032`, `#2e2e33` |
| Supporting text | 75% | `color-text-quiet` | `#565657`, `#55555c` | `#b4b4b6`, `#adadb5` |

Digits are a supporting text only where they stand under the name of a device. On the pages of a code a person compares them with those on another screen, so there they have the size and the colour of a text.

In both appearances the supporting text has a contrast of 5.99 to 1 or more with the surface and with what is chosen. A supporting text has to be read. When its mix has a contrast below 4.5 to 1 with the surface or with what is chosen, it takes the full colour of the text. The computation of the contrast moves from `hanji-catalog`, which checks the tokens with it, to `hanji-configuration`, which both crates use.

### The rows of the panel are placed together

`Panel` stays a list of parts that the pages push. `placing.rs` places runs of rows as one: it places the rows, measures what they took, and puts the surface and the lines below them. `placed_panel.rs` holds the result, with the elements and the presses.

The surface reaches 12 points further out on both sides than the words, so that the words of a row begin where the title and the texts begin.

The buttons of a row stand beside its words while 160 points are left for the words. In a narrower window they stand under the words, inside the row, and begin a new line where they do not fit. The row of an organization can hold three buttons, which take 267 points with their gaps, and a window can be narrower than that and the words together.

A row has two kinds of supporting text. A note belongs to what the row is, such as the digits of a computer, and is read together with its name. A text is a sentence of its own, such as the one on the only administrator, and is an element of its own for a screen reader, as it was before it stood in a row.

### The arrangement of the panel

| What | Before | Now | Why |
| --- | --- | --- | --- |
| `닫기` | Under everything | At the right of the title | It is needed at each look, and in a long list it was reached by scrolling |
| `기기 추가`, `연장`, `조직에서 나가기` | Under the name of the group, each on a line | In the row of the group | What stands in one row belongs together |
| That the relay does not admit a group, with the identity to copy | Above the name of the group | In the row after that of the group | A device can be in two groups that are both refused, and the sentence names neither |
| `내 기기 만들기`, `조직 만들기`, `코드 입력` | Each on a line | Beside each other | They are three ways to begin the same thing |
| `연결 설정 새로 하기` | In the same stack | Further away, under them | It ends the place of the computer in its groups |
| The first choice | None | `내 기기 만들기`, on a computer in no group | The other two need another person or another device to have begun |

A person whose organization gave them a code presses `코드 입력`, which stands in the same line. It is not the filled one, because the app does not know of the code.

## The questions of the design levels

| Level | Question | Answer | Where it is checked |
| --- | --- | --- | --- |
| Code | Is each responsibility clear? | The pages say what is shown, `placing.rs` where, `own_look.rs` how it looks | By the reading of the modules |
| Architecture | What is compatible? | Nothing that a person writes changes its meaning. No message between the app and the holder changes | The tests of the panel, which press by the words of a button |
| Screen | Do the current state and the available actions match? | The first choice follows the groups of the device | `remote`: "The device is in no group", "The device is in one of the two groups" |
| Screen | Does a change of state move only what was asked to move? | A chosen row is filled inside its surface and has the size of another | `remote`: "The computer that the window shows" |
| Layout | Is a border drawn only where the grouping needs it? | A surface joins the rows of one title. Texts and buttons outside rows have none | `remote`: "Two computers of a person, and one of the organization" |
| Layout | How many sizes are on one screen? | Three: 16, 13 and 12. A code and the digits of a new device are 28 and stand alone | `window`: "The measures as drawn in the panel", "The digits of a code" |
| Layout | What happens in a narrow window? | The buttons of a row go under its words, and those that begin a connection go on in the next line | `remote`: "The buttons of a row leave no room for its words", "A narrow window" |
| Content | Which words does the screen show? | The same as before | The tests of the panel |
| Catalog | Which entries change? | None. The four are not in the catalogue | |

## Scenario review

8 requirements with 16 scenarios were searched. The run returned 45 clauses, 26 clauses that no scenario showed or that the scenarios showed in part, and 11 behaviors.

Ended: 2026-12-30T09:55:31Z

Cut:

- `remote`, "Rows of the panel of the computers that follow each other stand on one surface": split. The surface with its lines, and what a row shows, are two behaviors. The second became "A row of the panel of the computers shows a name, what supports it and what can be done", with the scenarios "The computer that the window shows" and "A note that is wider than the room beside a button".
- `remote`, "The panel of the computers puts what a person does beside what it is done to": split into three. It stated where the list is closed, where the buttons of a group stand and where a connection begins. They became "The list of computers is closed beside its title", "A button that acts on a group stands in the row of the group" and "The buttons that begin a connection stand beside each other".
- `remote`, "The device is in no group": reworded. The place of `닫기` went out, because "A list that is longer than the window" shows it under its own requirement.
- `remote`, "A list that is longer than the window": written, for the place of `닫기`, which stood under the arrangement of the buttons.
- `remote`, "Two computers of a person, and one of the organization": reworded. It names the title of the panel too, because the requirement treats the first title and the ones over a surface alike.
- `window`: read against the shape, and nothing was cut.

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| The four things that the app draws, and the measures as they are drawn | | "The measures as drawn in the panel", "The other three as drawn" |
| Each token but `size-control`, and each measure but the height of a button | | "Sizes that the person sets" |
| All titles have 13 points and none is bold | "The title of the panel has 16 points and a title under it 13, both in bold" | "The measures as drawn in the panel" |
| An edge is 2 points wide | "an edge is 1 point wide" | "The measures as drawn in the panel", "The other three as drawn" |
| The buttons of the panel, of a window without a tab and of one without a holder, with the colours of their words | | "A first choice and another button", "The only button", "A try runs, and ends without a holder" |
| The words of a button touch its edges | "is wider than its words, with a blank at each side" | "Words that are wider than the least width" |
| The colours of the other three, of the edge of a button and of a field, and of a supporting text that is no digits | | "Black on white", "Black on white in the other three", "The field of a name" |
| A mix that can be read on a surface and not on what is chosen | | "A look whose mix cannot be read" |
| The line that names the relay has the full colour of the text | "A supporting text is a note or a sentence of a row, the digits under the name of a device, and the line that names the relay" | "Black on white" |
| Digits that a person compares are small and quiet | "Digits that a person compares with those on another device and the code that a person types have the full colour of the text" | "Digits that a person compares" |
| Round corners, and the texts outside a surface | | "Two computers of a person, and one of the organization" |
| The line between two rows has the full colour of the text | "An edge and the line between two rows have 20% of the text" | "Black on white" |
| A note that is no digits, the side of the buttons, a wide name, and a window that shows another computer | | "A note that is wider than the room beside a button", "A name that is wider than the room beside a button", "The computer that the window shows" |
| The buttons of a row stand over its words in a narrow window | "Where the buttons would leave less than 160 points for the words, they stand under the words" | "The buttons of a row leave no room for its words" |
| The title leaves the window with the list, and only scrolling back closes it | "Escape closes the list wherever it is scrolled to" | "The list is scrolled to its end" |
| A screen reader reads `닫기` in its former place | "is read aloud right after it" | "A list that is longer than the window" |
| A device that may not press each button | | "A member that is no administrator" |
| Both groups are refused, and neither row says whose identity it holds | "Where the relay does not admit a group, the next row says so" | "The relay admits neither group", which took the place of "The relay does not admit a group" |
| `코드 입력` on a device in both groups | | "The device is in both groups" |
| `연결 설정 새로 하기` is filled as a first choice | "is no first choice while the device has keys" | "The device is in no group", "The device is in one of the two groups" |

Asked:

- none. The room for the buttons of a row, how the list is closed while it is scrolled, the order for a screen reader, the row of a refused group and the digits that a person compares were in no written sentence. They are details of the screen, and the sections above settle them

Dropped:

- none

Not searched: the sentences and the scenarios of the table above.

## Risks

- The width of words is still estimated in the panel, because the layout knows no width of words: 0.95 of the size for a letter that is not ASCII and 0.58 for one that is. Words are centred now, so a wrong estimate shows as room on both sides and not on one.
- A text in a row has less width than one across the panel, so the sentence on the only administrator takes three lines in place of two.

## Not verified

| What is not known | What shows it |
| --- | --- |
| How the four look in the built app, on a Mac and on Windows | A look at the built app |

## Domains read

`disciplines/design` of the notes of the team that are kept outside this repository: the levels, UI/UX and layout.
