## MODIFIED Requirements

### Requirement: `시작` keeps the chosen folder and opens the first tab there

`시작`, or Enter without another key while the keys of the spec `moving-by-keys` reached nothing, keeps the chosen folder in `settings.scm` as the spec `settings` says, and the first start goes. When the holder has no tab, one opens in that folder with the start command, and each later new tab opens there too. When it has tabs, the window shows them as at each start.

#### Scenario: The first folder is taken with Enter

- **GIVEN** a first start that offers `홈 폴더` alone, and a holder without a tab
- **WHEN** the person presses Enter with Shift held, and then Enter alone
- **THEN** the first changes nothing, and after the second `settings.scm` holds `(set-options! :new-tab-folder "~/")`, and there is one tab, in the home folder, whose agent terminal runs the start command and has the keyboard

#### Scenario: Another folder is taken with the keys

- **GIVEN** a first start in which `workspace` with `~/workspace` is the chosen one, with `홈 폴더` under it, and a holder without a tab
- **WHEN** the person presses the arrow down twice and then Enter, and then Enter again
- **THEN** after the first Enter `홈 폴더` is the chosen one, no line stands around a row and the first start stands, and after the second there is one tab, in the home folder

#### Scenario: Another folder is taken with the button

- **GIVEN** a first start in which `workspace` with `~/workspace` is the chosen one, and a holder without a tab
- **WHEN** the person clicks `시작`, and then presses `cmd+t`
- **THEN** both tabs are in `~/workspace`

#### Scenario: Tabs from before are there

- **GIVEN** a first start, and a holder with the tabs `로그인` and `결제`, of which `결제` was shown last
- **WHEN** the person clicks `시작`
- **THEN** the window shows the list with the two tabs and the terminal of `결제`, and no further tab opens

#### Scenario: The app is started again

- **WHEN** the person clicked `시작`, quits the app and starts it again
- **THEN** the first start does not stand
