# Design

The words stand in `configuration/agent-list.scm` and `configuration/setting-values.scm`. No program reads them.

| Decision | Reason | Not chosen |
| --- | --- | --- |
| `폴더…` | A button is 56 points wide whatever its words, which leaves 48 for them. The name says what the menu holds, and fits | `다른 폴더에서…`, the words of the item in the menu `탭`: it would be cut. `폴더 열기`: by the widths of Apple SD Gothic Neo it is 45 points wide, so that a font with wider letters would cut it. A button that grows with its words: each button of the window would change for one name |
| `꺼진 탭 시작` | It names the tabs with the word of the list, and leaves the two choices as they are | `탭을 볼 때` and `앱을 켤 때` as the choices: a choice leaves 36 points for its words, and they would be cut |
| The other buttons `열기` stay | Each stands in a row or a panel that names what is opened | One word for all of them: a row `설정 파일` with a button `폴더…` would be wrong |

## The questions of the design levels

| Level | Question | Answer | Its check |
| --- | --- | --- | --- |
| Content | Does the button state what it does? | It names what is chosen from, and the ellipsis says that a choice follows | `components`: "The second button" |
| Content | Has one thing one name on each screen? | A tab that is off is `꺼짐` in the list and `꺼진 탭` in the settings | `settings`: the table of the rows |
| Visual | Is the name shown whole? | It is narrower than the 48 points that the button leaves for it | `components`: "The second button" |

## Scenario review

12 requirements were searched for the clauses that hold one of the two names: 10 clauses, of which 1 was shown by no scenario and 2 in part, and 3 behaviors.

Ended: 2026-12-31T03:22:51Z

Cut:

- `components`, scenario "The second button" of "The agent list holds one row a tab above its buttons": reworded. The button shows `폴더…` whole, because a name that is cut would not say what the button opens

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| `tabs`: the button stands beside `새 탭` |  | "Two folders were used before" |
| `tabs`: `cmd+o` opens the menu too |  | "Two folders were used before" |
| `lisp`: the button stands beside `새 탭` |  | "The second button of the default agent list" |
| A screen reader reads the button as `열기` while it shows `폴더…` | "The button is named `폴더…`" of the proposal | `components`: "The second button" |
| The choice of `바로` starts the agents that are off at that moment | "What the button and the row do" under "What stays" of the proposal | `settings`: "Agents are off while `바로` is chosen" |

Asked:

- none

Dropped:

- The button `열기` of an agent list that a person wrote is shown as `폴더…`: rejected by "The user sets one of each kind" of "The files of the user stand on the default configuration" in the spec `lisp`, by which a part that a person sets is that of the person

Not searched: the wording that this review added to the scenarios, and the scenario "Agents are off while `바로` is chosen"
