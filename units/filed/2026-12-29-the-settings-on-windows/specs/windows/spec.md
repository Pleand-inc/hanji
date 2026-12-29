## MODIFIED Requirements

### Requirement: A folder has one name on Windows

When `hanji-app` on Windows notes a folder in the list of the folders used before, or gives one that was chosen to a command, it names a folder in the folder of the user as `~/` and the parts below it with `/` between them, and the folder of the user itself as `~/`. It names another folder as Windows writes it, with `\` between the parts and without one at the end, but for the folder of a drive itself. So a folder has one name with either separator and with or without one at its end. A name whose letters differ in their case, that holds `..`, or that has a short name of Windows in the place of a long one, such as `PERSON~1`, stays another name.

#### Scenario: A folder of the user in its forms

- **GIVEN** the folder of the user `C:\Users\person`
- **WHEN** a tab is opened in `C:\Users\person\work\a b`, in `~\work\a b` and in `~/work/a b/`
- **THEN** the list holds `~/work/a b` once

#### Scenario: The name that a command gets

- **GIVEN** the folder of the user `C:\Users\person`
- **WHEN** the person chooses `C:\Users\person\work\a b` in the panel, then `C:\Users\person` and then `C:\work`
- **THEN** the command gets `~/work/a b`, `~/` and `C:\work`, and the list gets the same names

#### Scenario: A folder outside the folder of the user

- **WHEN** a tab is opened in `C:/work`, in `C:\work\`, in `C:\` and in `\\server\share\work\`
- **THEN** the list holds `C:\work` once, `C:\` and `\\server\share\work`

#### Scenario: Another case and two dots

- **WHEN** a tab is opened in `C:\work`, in `C:\WORK` and in `C:\work\..\work`
- **THEN** the list holds the three names

#### Scenario: A short name of Windows

- **GIVEN** the folder of the user `C:\Users\person`, whose short name is `PERSON~1`
- **WHEN** a tab is opened in `C:\Users\person\work`, and the person then chooses `C:\Users\PERSON~1\work` in the panel
- **THEN** the command gets `C:\Users\PERSON~1\work`, and the list holds that name and `~/work`

## ADDED Requirements

### Requirement: The row of the file shows its path on Windows

On Windows the row `설정 파일` of the settings shows the path of the `init.scm` in `%APPDATA%\hanji`, and `:first-file` of the view holds the same text. The path is written as the requirement "A folder has one name on Windows" writes the name of a folder.

#### Scenario: The folder that Windows gives a user

- **GIVEN** the folder of the user `C:\Users\person`, and `%APPDATA%` with `C:\Users\person\AppData\Roaming`
- **WHEN** the person opens the settings
- **THEN** the row `설정 파일` shows `~/AppData/Roaming/hanji/init.scm`, and `:first-file` is that text

#### Scenario: A folder outside the folder of the user

- **WHEN** `%APPDATA%` is `D:\roaming`, and the person opens the settings
- **THEN** the row `설정 파일` shows `D:\roaming\hanji\init.scm`, and `:first-file` is that text

### Requirement: The tab for the settings on Windows opens in the folder that hanji reads

On Windows the tab that `open-tab-in-configuration` opens is in `%APPDATA%\hanji`, the folder from which hanji reads the configuration and into which it writes the guide for the agent.

#### Scenario: The tab for the agent

- **GIVEN** `%APPDATA%` with a folder outside the folder of the user, a `hanjirc` in its folder `hanji` that binds a key to `open-settings-agent`, and a command of a new tab that shows the folder that it runs in
- **WHEN** the person presses that key
- **THEN** a second tab is open in the folder of that `hanjirc`, which holds `init.scm`, `AGENTS.md` and `CLAUDE.md` too

### Requirement: The settings on Windows have no row for the Option key

On Windows the settings hold the rows that the spec `settings` gives, in their order, without the row `Option 키`. A file may set `:option-key` on Windows as on macOS, and the option changes nothing there of what a key gives.

#### Scenario: The rows on Windows

- **WHEN** a person without a configuration opens the settings on Windows
- **THEN** they hold `새 탭의 폴더`, `에이전트 시작`, `알림`, `글꼴`, `글자 크기`, `배경의 진하기`, `커서 모양`, `커서 깜빡임`, `선택하면 복사`, `설정 파일` and `에이전트에게 맡기기` in this order, and no other row

#### Scenario: A file sets the option

- **WHEN** a file of the person on Windows sets `:option-key` to `:characters`
- **THEN** the configuration is in force with that value

#### Scenario: A letter with Alt under each value of the option

- **WHEN** the option is `:alt`, and in another case `:characters`, and the person presses B with Alt on Windows
- **THEN** the program in the tab gets Escape and `b` in each case

### Requirement: Refused notifications are told on Windows with the settings of Windows

While the option `:notifications` is on and Windows does not allow the notifications of hanji, the row `알림` of the settings on Windows shows `Windows 설정의 알림에서 hanji를 켜 주세요`, and not the sentence that names the settings of macOS. While the option is off, or Windows allows them, the row shows neither.

#### Scenario: Windows does not allow the notifications

- **WHEN** the settings are open on Windows, the option is on, and Windows does not allow the notifications of hanji
- **THEN** the row `알림` shows `Windows 설정의 알림에서 hanji를 켜 주세요` and no sentence about `시스템 설정`

#### Scenario: The option is off, or Windows allows the notifications

- **WHEN** the settings are open on Windows, in one case with the option off while Windows does not allow the notifications, and in another with the option on while Windows allows them
- **THEN** the row `알림` shows neither of the two sentences in each case

### Requirement: The row of the font on Windows names Cascadia Mono while no family is set

While the configuration in force sets no family, the row `글꼴` of the settings on Windows shows `Cascadia Mono` as the font. It does not look at which fonts are installed, so it shows that name also where the text is in Consolas because Cascadia Mono is missing.

#### Scenario: No family is set

- **WHEN** the settings are open on Windows and no file sets a family, on a computer with Cascadia Mono and on one without it
- **THEN** the row `글꼴` shows `Cascadia Mono` each time

#### Scenario: The default configuration is in force beside a file with a family

- **WHEN** `settings.scm` holds the family Consolas, and the person chose `기본 설정 사용` on Windows
- **THEN** the row `글꼴` shows `기본 설정을 쓰고 있어요: Cascadia Mono`
