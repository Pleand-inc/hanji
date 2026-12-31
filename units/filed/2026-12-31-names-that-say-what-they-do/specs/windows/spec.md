## MODIFIED Requirements

### Requirement: The settings on Windows have no row for the Option key

On Windows the settings hold the rows that the spec `settings` gives, in their groups and in their order, without the row `Option 키`. A file may set `:option-key` on Windows as on macOS, and the option changes nothing there of what a key gives.

#### Scenario: The rows on Windows

- **WHEN** a person without a configuration opens the settings on Windows
- **THEN** they hold `새 탭의 폴더`, `꺼진 탭 시작`, `알림`, `시작할 때 최대화`, `글꼴`, `글자 크기`, `배경의 진하기`, `커서 모양`, `커서 깜빡임`, `굵은 글자 밝게`, `선택하면 복사`, `설정 파일` and `에이전트에게 맡기기` in this order, and no other row
- **AND** they stand in four groups, of 4, 6, 1 and 2 rows, of which the third holds `선택하면 복사` alone

#### Scenario: A file sets the option

- **WHEN** a file of the person on Windows sets `:option-key` to `:characters`
- **THEN** the configuration is in force with that value

#### Scenario: A letter with Alt under each value of the option

- **WHEN** the option is `:alt`, and in another case `:characters`, and the person presses B with Alt on Windows
- **THEN** the program in the tab gets Escape and `b` in each case
