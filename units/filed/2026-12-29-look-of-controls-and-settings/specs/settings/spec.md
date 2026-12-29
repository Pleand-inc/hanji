# settings

## MODIFIED Requirements

### Requirement: The settings offer the options that can be chosen

The settings hold one row for each option whose value is one of a few, a size, a folder or a font, in the groups and in the order of the table. The commands of a new tab and the colours are written in a file. No group shows a title.

The row `글자 크기` shows the size that the window draws, and a choice steps from that size. The size that `cmd+=` or `cmd+-` gave the window for now ends with the choice. While the window shows another computer, `고르기` in the row `새 탭의 폴더` opens no panel, and the notice of the spec `tabs` for the folders of another computer is shown.

| Group | Row | Option | What is offered |
| --- | --- | --- | --- |
| 1 | `새 탭의 폴더` | `:new-tab-folder` | `고르기`, which opens the folder panel of macOS |
| 1 | `에이전트 시작` | `:start-agents` | `볼 때` for `:when-shown`, `바로` for `:at-once` |
| 1 | `알림` | `:notifications` | `켬`, `끔` |
| 1 | `시작할 때 최대화` | `:start-maximised` | `켬`, `끔` |
| 2 | `글꼴` | `:font-families` | `고르기`, which opens a menu of the fonts of one width that are installed |
| 2 | `글자 크기` | `:font-size` | `작게` and `크게`, one point each, from 6 to 72 |
| 2 | `배경의 진하기` | `:opacity` | `100%`, `90%`, `80%` |
| 2 | `커서 모양` | `:cursor-shape` | `네모` for `:block`, `막대` for `:bar`, `밑줄` for `:underline` |
| 2 | `커서 깜빡임` | `:cursor-blink` | `켬`, `끔` |
| 2 | `굵은 글자 밝게` | `:bright-bold` | `켬`, `끔` |
| 3 | `선택하면 복사` | `:copy-on-select` | `켬`, `끔` |
| 3 | `Option 키` | `:option-key` | `Alt` for `:alt`, `글자` for `:characters` |

A fourth group holds the rows `설정 파일` and `에이전트에게 맡기기`, which belong to no option.

#### Scenario: The rows without a configuration of the user

- **WHEN** a person without a configuration opens the settings
- **THEN** they hold the twelve rows of the table in its order, with the folder `~/`, `볼 때`, `켬`, `끔`, `Menlo`, 14, `100%`, `네모`, `끔`, `끔`, `켬` and `Alt` as the values in force
- **AND** under them stand the rows `설정 파일` and `에이전트에게 맡기기`, and the settings hold no other row

#### Scenario: The groups without a configuration of the user

- **WHEN** a person without a configuration opens the settings on macOS
- **THEN** they hold four groups, of 4, 6, 2 and 2 rows, whose first rows are `새 탭의 폴더`, `글꼴`, `선택하면 복사` and `설정 파일`
- **AND** the settings show no word but `설정` outside the rows and the button `닫기`

#### Scenario: Each value of each row is chosen

- **WHEN** the person chooses each value of each row that offers a few, one after the other
- **THEN** the option of the row has that value after each choice, and the row shows it as the chosen one

#### Scenario: A folder is chosen

- **WHEN** the person clicks `고르기` in the row `새 탭의 폴더` and chooses `/Users/person/work` in the panel
- **THEN** the row shows `~/work`, and the next `cmd+t` opens a tab there

#### Scenario: The folder panel is cancelled

- **WHEN** the person clicks `고르기` in the row `새 탭의 폴더` and cancels the panel
- **THEN** the row shows the folder from before

#### Scenario: A folder is asked for while another computer is shown

- **WHEN** the window shows the holder of 회사 맥, and the person clicks `고르기` in the row `새 탭의 폴더`
- **THEN** no panel opens, the folder in force stays, and the notice shows `다른 폴더는 이 컴퓨터에서만 고를 수 있어요. 이 컴퓨터를 고르고 다시 시도해 주세요`

#### Scenario: The fonts that are offered

- **GIVEN** a Mac on which `Menlo` and `Monaco`, whose letters have one width, and `Helvetica`, whose letters have not, are installed
- **WHEN** the person clicks `고르기` in the row `글꼴`
- **THEN** a menu opens that holds `Menlo` and `Monaco`, and not `Helvetica`

#### Scenario: The size is changed

- **GIVEN** the size 14
- **WHEN** the person clicks `크게` twice and `작게` once
- **THEN** the row shows 15, 16 and 15, and the terminals are drawn at that size each time

#### Scenario: The size is changed after a key changed it

- **GIVEN** the size 14, and a window that draws the text at 20 after `cmd+=`
- **WHEN** the person opens the settings, clicks `크게`, and then presses `cmd+0`
- **THEN** the row shows 20 before the click and 21 after it, `settings.scm` holds the size 21, and the terminals are drawn at 21 after the click and after the key

#### Scenario: The size is at an end

- **GIVEN** the size 72, or the size 6
- **WHEN** the person clicks `크게`, or `작게`
- **THEN** the size stays

### Requirement: `settings.scm` holds one form with the chosen options

`settings.scm` holds one `set-options!` form with the options that were chosen, each on a line of its own in the order in which the spec `lisp` lists the options of `set-options!`. Another option that the form holds stays at a choice.

#### Scenario: Two choices

- **WHEN** the person chooses the size 15 and then `끔` in the row `알림`
- **THEN** the file holds one form with `:notifications #f` on a line above `:font-size 15`, and `hanji check` ends with 0

#### Scenario: Two options whose rows stand in another order

- **WHEN** the person chooses `끔` in the row `알림` and then `켬` in the row `시작할 때 최대화`, which stands under it
- **THEN** the file holds one form with `:start-maximised #t` on a line above `:notifications #f`

#### Scenario: An option that the settings do not offer

- **GIVEN** a `settings.scm` whose form also holds `:new-tab-command '("codex")`
- **WHEN** the person chooses a value
- **THEN** the form still holds `:new-tab-command '("codex")`

