## ADDED Requirements

### Requirement: A row that asks for the person says so in words

The line under the name of a row is one text. In a row whose mark stands for a status that asks for the person, as the table of the requirement `A row tells the status of its tab by a mark` says, it starts with the accessible name of that mark, has the color of the mark, and goes on with ` · ` and the place text when the tab has one. The row of every other tab shows no words of its state.

#### Scenario: A tab with a place text asks

- **WHEN** the status of a tab named `결제` with the place text `payment` that nobody looks at is `blocked` with the kind `permission`, with the kind `question`, with the kind `auth` and without a kind, `error`, and `done`
- **THEN** its row shows `결제` and under it the one text `허락 필요 · payment`, `답변 필요 · payment`, `로그인 필요 · payment`, `확인 필요 · payment`, `오류 · payment` and `완료 · payment`, each time the whole of it in the color of its mark

#### Scenario: A tab without a place text asks

- **WHEN** the status of a tab named `결제` without a place text is `blocked` with the kind `permission`
- **THEN** its row shows `결제` and under it `허락 필요` alone, without ` · `, in the color of the mark `◆`

#### Scenario: A tab that does not ask

- **WHEN** a tab with the place text `payment` is `working`, is `idle`, has a `done` that was seen, has no status, is `off`, and is `ended` with the mark `■`
- **THEN** the line under its name is `payment` each time, in one color that is the same in all six, and the row shows no words but its name and `payment`

#### Scenario: The agent finished or failed, and ended

- **GIVEN** a tab with the place text `payment` that nobody looks at
- **WHEN** its agent reports `done` or `error` and ends
- **THEN** the line under its name is `완료 · payment` or `오류 · payment`, and `payment` after the person looked at the tab

## MODIFIED Requirements

### Requirement: A row tells the status of its tab by a mark

The row of a tab with a status shows the mark of the status. Each mark has the accessible name of the table, and the accessible name of the row ends with that of the mark.

| Status | Asks for the person | Mark | Accessible name |
| --- | --- | --- | --- |
| `blocked`, kind `permission` | yes | `◆` | `허락 필요` |
| `blocked`, kind `question` | yes | `◆` | `답변 필요` |
| `blocked`, kind `auth` | yes | `◆` | `로그인 필요` |
| `blocked` without a kind | yes | `◆` | `확인 필요` |
| `error` | yes | `✕` | `오류` |
| `done`, not yet seen | yes | `✓` | `완료` |
| `working` | no | a sign that turns | `작업 중` |
| `idle`, and `done` that was seen | no | `○` | `쉬는 중` |

#### Scenario: The agent waits for a permission

- **WHEN** the status of a tab named `결제` is `blocked` with the kind `permission`
- **THEN** its row shows `◆`, and the accessible name of the row holds `결제` and `허락 필요`

#### Scenario: The name of the mark ends the name of the row

- **WHEN** the status of a tab named `결제` with the place text `refund-twice` is `blocked` with the kind `permission`, and then `error`
- **THEN** the accessible name of its row ends with `허락 필요`, and then with `오류`, each after `refund-twice`

#### Scenario: The agent waits for an answer

- **WHEN** the status of a tab named `결제` is `blocked` with the kind `question`
- **THEN** its row shows `◆`, and the accessible name of the row holds `결제` and `답변 필요`

#### Scenario: The agent waits for a sign-in

- **WHEN** the status of a tab named `결제` is `blocked` with the kind `auth`
- **THEN** its row shows `◆`, and the accessible name of the row holds `결제` and `로그인 필요`

#### Scenario: The agent waits and gives no kind

- **WHEN** the status of a tab named `결제` is `blocked` without a kind
- **THEN** its row shows `◆`, and the accessible name of the row holds `결제` and `확인 필요`

#### Scenario: The agent failed

- **WHEN** the status of a tab named `결제` is `error`
- **THEN** its row shows `✕`, and the accessible name of the row holds `결제` and `오류`

#### Scenario: The agent finished

- **WHEN** the status of a tab named `결제` that nobody looks at becomes `done`
- **THEN** its row shows `✓`, and the accessible name of the row holds `결제` and `완료`

#### Scenario: The agent works

- **WHEN** the status of a tab is `working`
- **THEN** its row shows a sign that turns and no words of the status, and the accessible name of the mark is `작업 중`

#### Scenario: The agent rests

- **WHEN** the status of a tab is `idle`, or a `done` that was seen
- **THEN** its row shows `○` and no words of the status, and the accessible name of the mark is `쉬는 중`

#### Scenario: The marks that ask for the person are read

- **WHEN** the accessible names of the marks are read for `blocked` with the kinds `permission`, `question` and `auth` and without a kind, for `error`, and for a `done` that was not seen
- **THEN** they are `허락 필요`, `답변 필요`, `로그인 필요`, `확인 필요`, `오류` and `완료`

### Requirement: A change of status moves nothing in the list

The room of the mark is kept in a row in every status, and in a row without a mark, so that no name, no line under a name and no row moves when a status changes.

#### Scenario: Each status in turn

- **WHEN** a tab goes through `idle`, `working`, `blocked`, `error`, `done` and no status
- **THEN** the boxes of all names, of all lines under the names and of all rows have the same place and size after each change

### Requirement: The row of a tab shows its place text under its name

The row of a tab shows the place text of the tab in a line under the name. The row of a tab without a place text shows nothing in that line but the words of a row that asks for the person, and its name stands where it stands in every other row.

#### Scenario: A tab with a place text

- **WHEN** a tab has the name `로그인 고치기` and the place text `fix-login`
- **THEN** its row shows `로그인 고치기` and under it `fix-login`

#### Scenario: A tab without a place text

- **GIVEN** two tabs that do not ask for the person, of which the first has a place text and the second none
- **WHEN** the agent list is shown
- **THEN** the second row shows its name alone, is as high as the first, and has its name as far from its upper edge as the first

#### Scenario: A place text arrives

- **WHEN** a tab without a place text gets one
- **THEN** the boxes of all names and of all rows have the same place and size as before
