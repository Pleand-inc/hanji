# Design

## The cause

`Session::paste` orders the window to read the clipboard and goes on. A paste into a terminal keeps what is typed after it, and sends it behind the text. For a field nothing was kept: a key went to the field at once, and the text of the clipboard was put in later, at the place where the cursor stood by then.

The paste knew its field by the kind alone, and a field that closes did not end it in two of the four kinds. So the text went into whichever field of that kind was open when the window answered.

Three tests showed it before the change: a letter stood before the pasted text in each field, Enter kept `fix ` in place of `fix the login`, and a text that was pasted into a closed field stood in the next one.

The specs promised the order for a terminal alone, and no test gave a field a key between a paste and the answer of the window.

## The change

- A `TextField` holds the number of the last question to the window that a paste into it asked. A text of the clipboard goes into the field that holds its number, and into none when no open field does.
- `session/pastes_into_fields.rs` is the part that waits. What a person types while the field in front waits for an answer is kept behind that paste as the window told it: a key, a confirmed text, a composition, and a choice of a menu that acts on a field.
- When the window answers, the text goes into the field, and each kept thing then goes through the same code as one that is told at that moment. One that pastes again begins a new wait, and the rest goes on waiting behind it.
- The kept things are taken one after another. A key that starts a command of the configuration has its effect in the next turn of the session, so the session takes the next kept thing after that turn. So a field that a command opened gets the letters that follow.
- Where the app ends a composition that stands behind a paste, such as when a question opens, it asks the window for that once, and the text that the window then confirms goes behind the same paste.

## Decisions

- **The wait is kept with the paste and not in a queue of all that the window tells.** A change of the focus, a picture that was drawn and an answer of the system do not wait for a clipboard. Rejected: one queue in front of the session.
- **Everything that is typed waits, also a letter that is being composed and a key that the field does not take.** Rejected: to show a composed letter at once. It stood before the paste, and was lost when a waiting Enter closed the field.
- **A click does not wait.** It is meant for what stands under the pointer when it is pressed, and the pasted text can move that: the rows of the palette change with its text. Rejected: a click that waits as the keys do.
- **Enter does nothing behind a paste that brought no text.** It was meant for the field with the pasted text. In the palette it would run whichever command stands first. Rejected: Enter as without a paste.
- **A key that waited does not answer a question, and is dropped while one stands.** Enter would otherwise close a tab whose question the person had not seen. A text is dropped with it. Rejected: to keep them until the question was answered, because they would then act long after they were typed.
- **A release waits only behind its own press.** A key that was pressed before the paste is let go at once, so that no program goes on holding it.
- **At another computer the paste and what waited are dropped.** A command that was meant for the tabs of one computer would otherwise run at another. A question of hanji ends there too.
- **A paste without a text is told, in a terminal too.** The person pasted and pressed Enter, and neither did anything. One sentence serves an image, a clipboard that could not be read and an empty first line: it says what was not found and not why, as the window does not tell the app which of them it met. Rejected: a notice for fields alone, because the same key would then speak in one place and not in the other.
- **Nothing says that the field waits.** macOS reads the clipboard when it gets the order, and on Windows the window gives up after 200 ms.

## The other places

Each way in which a field gets something was read in the code for the sentence "what a person gives a field acts in the order in which it was given, and a paste goes to the field for which it was asked or nowhere":

| Place | Before the change |
| --- | --- |
| A key, a confirmed text, a composed letter and a second paste after a paste, in each of the five fields | broken |
| The name of a tab and the two fields of the panel, closed before the answer | broken: the text went into the next field of the kind |
| The find bar and the palette, closed before the answer | held: closing ended the paste |
| A paste into a field when the holder is lost | broken: the paste ended, and the field stayed |
| A paste into a field when the window goes to another computer | held: the paste ended |
| A letter that the app itself ended, such as by a paste in the middle of a syllable | held: the window confirms it before it reads the clipboard |
| A paste into a terminal | held |

## Scenario review

One run searched the 2 requirements with their 12 scenarios. It returned 14 clauses, 7 of them not shown (2 without a scenario of their requirement and 5 in part), and 3 behaviors.

A second run searched the first requirement alone, "What is typed into a text field after a paste comes after it", after the build had changed two of its sentences: what comes after a key goes into a field that this key opened, and what waited does nothing while a question stands. It returned 15 clauses, 2 of them shown in part, and 2 behaviors.

A third run searched "A notice says that the clipboard gave no text" alone, which the look after the build brought. It returned 4 clauses, each shown, and 1 behavior.

Ended: 2027-01-01T19:50:49Z
Ended: 2027-01-01T19:57:19Z
Ended: 2027-01-01T20:10:56Z

Cut:

- none

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| A text that comes without a key waits | | "Letters and keys after a paste" chooses `3` in the list of characters of the system |
| What waited acts as if it had been given after the pasted text, also where it changes the clipboard | | "A cut between two pastes" |
| What a key that closes the field leaves goes where the keys go then, also a key and a further paste | | "A command is pasted and run, and the person types on" has both |
| No question takes what was given before it stood | | "A question stands when the clipboard is told". A question that the pasted command itself raises is met by the same sentence and has no scenario of its own |
| `cmd+t` behind a waiting Enter acts at once | "each key, also one that the field does not take" | "A key that the field does not take" |
| A syllable that is composed behind a waiting Enter is lost | "each letter that is being composed" | "A syllable is composed after a key that closes the field" |
| The text goes nowhere when the field was closed, also when it was opened again | | "Another name is edited by then", in two cases, and no program gets a byte |
| What waited goes nowhere with it | | "Another name is edited by then", "The other field of the panel" and "The person types on after a click" |
| The paste where the window goes to another computer and the field stays | | "The window goes to another computer" |
| `복사` and `이모지 및 기호` of the menu wait | | "The menu after a paste" |
| A text whose turn comes while a question stands does nothing | | "A question stands when the clipboard is told" chooses `c` in the list of characters |
| An Enter acts behind a paste that is refused for its size | "does nothing when the paste put no text into the field" | "The clipboard holds no text for the field", its third case |
| A key that is pressed at a question waits, and acts in the field after the question is gone | "What the person types at a question does not wait: it goes to the question" | "A key at a question" |
| A paste into a field whose first line is empty brings nothing and no notice | "it says the same when the first line of the text in the clipboard is empty" | "A line end alone in a field" |
| An Enter that was given at one computer runs a command at another | "the text and what waited go nowhere" | "The window goes to another computer" |

Asked:

- none

Dropped:

- none

Not searched: what the second and the third run added.

## Use as the user

### The look before the build

The run was handed a developer with agents on Windows 11 and the same one on a Mac, what each uses today, what they came for, and the sections on what changes and what stays of the proposal in its first version. Not recorded were which window the terminal of today has on Windows, and what the developer came for in these fields beyond "try hanji yourself and improve the UX".

| What the run met | What was done |
| --- | --- |
| Nothing says that the field waits, or how long (heaviest) | The proposal gives the time. No sign: see Decisions |
| Escape waits too, and what happens when no answer comes is not said (heaviest) | The window always answers, on Windows after 200 ms at the latest. A click closes the field at once |
| Enter behind an empty clipboard runs whichever command stands first in the palette (heaviest) | An Enter that waited does nothing there |
| A click in the list acts on what is shown before the paste (heaviest) | Left, see Decisions. "A click before the clipboard is told" shows it |
| A click elsewhere, or on the next tab, drops the name with the paste, where Finder and File Explorer keep it (heaviest) | Left. The spec `tabs` has it: a click elsewhere leaves the old name |
| Where letters go that are typed after such a click | To where the keys go, at once. The requirement says so, and "The person types on after a click" shows it |
| A composed letter is shown before the paste and may vanish | It waits as the others do |
| A paste of several lines, over a selected part, and its undo | Left. The requirement "Every text field of hanji takes the same keys" and the one on taking back have them |
| Which keys paste in a field on Windows | Left. The README and the spec `windows` name them |
| Enter on a name while the holder is lost | Not of this unit: it does what it does without a paste, which is to drop the name without a word. A finding of the spec `tabs` has it |
| Whether the find bar and the palette keep their text when they are opened again | Left. They open empty, as the specs `finding` and `command-palette` say |
| Which clipboard a second paste gives | That of the moment at which the window reads it. For a second paste behind a first it is read after the first was answered. "A cut between two pastes" shows it |
| A text that was copied on an iPhone can take seconds | Left. macOS reads the clipboard at the order, and the window stands still meanwhile, as before |
| A code with spaces or a line break | Left. A field takes the first line, and a code is read without its spaces |
| WSL, the key list, the installers and the update in the README of the newest release | Not of this unit |

No run looked at the mends. Nothing was built at that time, so the run read the text of the proposal alone and tried no key.

Ended: 2027-01-01T19:50:49Z

### The look after the build

The run was handed the same developer on Windows 11, the section on the keys of a field of the README, and nine pictures of the built app on a computer with Windows 11. In five of them another program held the clipboard open for 123 to 140 ms, and in a sixth for 464 ms, while the keys came one right after the other. Not recorded were the same two things as before.

| What the run met | What was done |
| --- | --- |
| A paste that the window could not read and the Enter behind it left no trace, and the letter after them went into the field of the palette (heaviest) | The notice of "A notice says that the clipboard gave no text". The letter goes where the keys are, and the palette is open |
| The README does not say whether `Ctrl+Shift+V` pastes in a field, nor what Enter and Escape do there | The README says both |
| The README does not say that a paste can bring nothing | The notice says it at the moment of the paste |
| A name that is being written looks as a finished one does | Not of this unit: a finding of the spec `tabs` has it |
| The list matches `새 탭` for the letter `a`, and does not show that it goes on | Not of this unit: two findings of the spec `command-palette` have them |
| The words `명령 이름이나 (식)` do not say what an expression is | Left. The approved drawing of the palette holds them |
| The find bar covers the first two rows of the output | Left. The spec `finding` has it: the bar goes to the last rows when it would cover the current match |

No run looked at the mends. The session that built them saw the notice on the same computer in three pictures: over the palette while another program held the clipboard for 462 ms, over the name of a tab for a line end alone, and over a terminal for an image. There were no pictures of a Mac, where the window reads the clipboard at the order and the wait is not met at the keyboard; the two fields of `컴퓨터 선택` and a find with a match were in no picture either. The run could not try how long a wait is felt.

Ended: 2027-01-01T20:10:56Z

## The questions of the design levels

- Screens: one notice is new, in the place and the form of the notice about a large paste. No colour and no size changes.
- Data, calls and services: none is touched.
