## MODIFIED Requirements

### Requirement: A tab stays when its agent ends by itself

When the program of an agent terminal ends without a request to close, the tab becomes `ended`. It keeps its place, its name, its drawer shell and what the agent left on the screen of its terminal, which the spec `engine` gives for a program that ended, and shows `에이전트가 끝났어요. Enter를 누르면 다시 시작해요` in a box over it, which has the place and the size of the box that a drawer shows when its shell failed. An open drawer stays open, and the keyboard stays in the terminal that had it.

#### Scenario: The person leaves the agent

- **GIVEN** three tabs, of which the second is named `로그인`, has a drawer shell and has an agent terminal that is 1,000 points wide
- **WHEN** the agent of the second ends with the exit status 0
- **THEN** the tab is `ended`, it is still the second and named `로그인`, its drawer shell runs on, and the tab shows what the agent left on the screen, with `에이전트가 끝났어요. Enter를 누르면 다시 시작해요` in a box whose lower edge is 8 points above the end of the agent terminal, 608 points wide, and as high as its two lines of text with a blank of 12 points above and below them

#### Scenario: The agent ends while the drawer has the keyboard

- **GIVEN** a tab with an open drawer that has the keyboard
- **WHEN** the agent of the tab ends with the exit status 0, and the person presses `l`
- **THEN** the tab is `ended`, its drawer is still open, and the drawer shell receives `l`

#### Scenario: The agent ends while its terminal has the keyboard

- **GIVEN** a tab with an open drawer, whose agent terminal has the keyboard
- **WHEN** the agent of the tab ends with the exit status 0, and the person presses `l`
- **THEN** the drawer shell receives nothing

#### Scenario: The agent terminal is narrow and low

- **GIVEN** a tab that is 400 points wide, with an agent terminal of 5 rows of 12 points above an open drawer
- **WHEN** the agent of the tab ends with the exit status 0
- **THEN** the box is 400 points wide, its lower edge is 8 points above the end of the agent terminal, and no part of it is over the drawer

#### Scenario: The agent is killed

- **WHEN** a signal ends the agent of a tab
- **THEN** the tab is `ended`, and the other tabs are unchanged

### Requirement: The drawer stays open when its shell fails at the start

When the drawer shell ends within 2 seconds of its start with an exit status other than 0 or by a signal, the drawer stays open with the last output of the shell and shows `셸이 시작하자마자 끝났어요. Enter를 누르면 다시 시작해요` in a box over it. The box stands at the end of the drawer, with 8 points between its lower edge and that end. It is as wide as the drawer and 608 points at most, and as high as its two lines of text with a blank of 12 points above and below them. In a drawer that is too low for that, the two blanks are smaller, down to none, so that the box stays in the drawer. What it does not cover stays in view, as the ends of the rows beside it do in a drawer wider than the box, and the 8 points under it. Enter starts a new shell, every other key that is no key of hanji does nothing there, and closing the drawer drops the output.

#### Scenario: A startup file of the shell is broken

- **GIVEN** a shell whose startup file prints `bad option`, and then exits with 1 or ends the shell by a signal
- **WHEN** the person opens the drawer
- **THEN** the drawer stays open and shows `bad option` and `셸이 시작하자마자 끝났어요. Enter를 누르면 다시 시작해요`

#### Scenario: The output of the shell fills the drawer

- **GIVEN** a drawer of 20 rows that is 1,000 points wide, and a shell whose startup file fills them with `row 1` to `row 20` and then exits with 1
- **WHEN** the person opens the drawer
- **THEN** `셸이 시작하자마자 끝났어요. Enter를 누르면 다시 시작해요` stands in a box that is 608 points wide, as high as its two lines of text with a blank of 12 points above and below them, and whose lower edge is 8 points above the end of the drawer, and `row 1` to `row 20` are in view, those beside the box at its left

#### Scenario: The output of the shell fills a narrow drawer

- **GIVEN** a drawer that is 500 points wide and that 20 rows of 16 points fill, and the same shell
- **WHEN** the person opens the drawer
- **THEN** the box with the text is 500 points wide and covers `row 17` to `row 19`, the lower part of `row 16` and the upper half of `row 20`, and `row 1` to `row 15` and the lower half of `row 20` are in view

#### Scenario: The drawer is lower than the box with its blanks

- **GIVEN** a drawer of 5 rows of 12 points under the agent terminal, and the same shell
- **WHEN** the person opens the drawer
- **THEN** the box is lower than in a high drawer and holds both lines of its text, its lower edge is 8 points above the end of the drawer, and no part of it is over the agent terminal

#### Scenario: The shell fails later

- **GIVEN** an open drawer whose shell started more than 2 seconds ago
- **WHEN** the shell ends with the exit status 1
- **THEN** the drawer closes

#### Scenario: Enter is pressed

- **GIVEN** a drawer that shows that its shell ended at the start
- **WHEN** the person presses Enter in it
- **THEN** a new shell starts in the folder of the tab

#### Scenario: A letter is pressed

- **GIVEN** a drawer that shows `bad option` of a shell that ended at the start
- **WHEN** the person presses `a` in it
- **THEN** no shell starts, and the drawer still shows `bad option` and `셸이 시작하자마자 끝났어요. Enter를 누르면 다시 시작해요`

#### Scenario: The drawer is closed after the failure

- **GIVEN** a drawer that shows `bad option` of a shell that ended at the start
- **WHEN** the person closes the drawer, repairs the startup file and opens the drawer again
- **THEN** a new shell runs in the drawer, and `bad option` is not shown
