# Design

A press over a terminal is taken by `press_in_a_terminal` of `crates/hanji-app/src/session/pointing.rs`. It notes there that the terminal is to get a menu, and the menu opens after the button is noted as held, because the opening of a menu forgets the held buttons whose release the window will not be told.

| Decision | Reason | Not chosen |
| --- | --- | --- |
| The app gives the three items, and the configuration does not | `복사`, `붙여넣기` and `찾기` are items of the app in the menu `편집`, and no command of the configuration does what they do | Commands of the configuration for the three, with a part of the default configuration that builds the menu: each would be a second name for an item of the app |
| `복사` is there only while text of the terminal is selected | A menu that the app orders has no item that is off. An item that does nothing would be a promise that is not kept | An item that is off: the order of a menu and the window programs of both systems would change for one item |
| The left button with Control held stays with the selection | The requirements on the selection give it a drag, and a menu at the press would take the drag away | The menu at the press on macOS alone: one press would mean two things on two systems |
| The press selects no word | A person who selected a part and presses beside it wants that part | Selecting the word under the pointer |

## The questions of the design levels

| Level | Question | Answer | Its check |
| --- | --- | --- | --- |
| Screen | Do the current state and the available actions match? | `복사` is offered only while it has something to copy | `window`: "Nothing is selected", "A word is selected" |
| Screen | Is an action that the pointer does also done with a key? | Each item has a key in the menu `편집` | `window`: the items do what those of `편집` do |
| Content | Has one thing one name on each screen? | The items take their names from the menu `편집` | `window`: "A word is selected" |

## Scenario review

One requirement was searched whole and the last sentence of another: 12 clauses, of which 1 was shown by no scenario and 3 in part, and 3 behaviors.

Ended: 2026-12-31T03:35:45Z

Cut:

- none

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| The menu takes the keys: a letter, an arrow and Return |  | "Keys under the menu" |
| The menu holds up nothing else |  | "The agent prints under the menu" |
| The menu gives way to another holder and to a saved configuration |  | "Another holder and a saved configuration" |
| Over a terminal the press belongs to the terminal, as the requirement on the menu says |  | "A press over a terminal whose program did not ask for the mouse" names the menu |
| A chosen item acts on another terminal, which got the keyboard while the menu was open | "nothing when that terminal lost the keyboard while the menu was open" | "The drawer closes under the menu" |
| A press that gives a program with the mouse the keyboard opens the menu | "when the program of that terminal did not ask for the mouse" | "The program asked for the mouse, and another terminal has the keyboard" |
| A click with Control held opens the menu | "No other button opens it, also not the left one with Control held" | "The left button with Control held" |

Asked:

- none

Dropped:

- none

Not searched: the sentences and the scenarios that this review added, "The view is in the history" among them
