## MODIFIED Requirements

### Requirement: The window asks at a start of the app alone

Once a folder was chosen, the first start does not stand again before the app is started again, also when the choice is taken out of the files. The same holds once the person opened a tab in another way, so that the window shows that tab. When a file of the folder of the configuration fails to load at the start, the window does not ask before the app is started again, because the file that fails can hold the folder.

#### Scenario: The choice is taken out while the app runs

- **GIVEN** a `settings.scm` that sets `:new-tab-folder`, and a window that shows the tab `로그인`
- **WHEN** the person takes the folder out of `settings.scm`
- **THEN** the window shows `로그인` as before, and after the app was quit and started again the first start stands

#### Scenario: A tab is opened in another way

- **GIVEN** a window that shows the first start
- **WHEN** the person chooses `Claude에게 설정 맡기기` in the menu `hanji`, and in another case opens the settings and presses `cmd+t`
- **THEN** the window shows the new tab, which is in `~/.config/hanji/` in the first case and in the home folder in the second, and the first start stands after the app was quit and started again

#### Scenario: A file fails to load at the start

- **GIVEN** an `init.scm` with a `)` missing, no chosen folder, and a holder without a tab
- **WHEN** the app starts, and the person then puts the `)` in its place
- **THEN** a tab opens in the home folder, the first start stands neither before the file was put right nor after it, and it stands after the app was quit and started again

#### Scenario: A file fails to load under the first start

- **WHEN** the window shows the first start, and the person saves an `init.scm` with a `)` missing
- **THEN** the notice of the file comes, and the first start stands as before

### Requirement: The settings and the panel of the computers go before the first start

While the settings are open, or the panel of the computers is, the window shows what it shows without the first start. When the settings close and still no folder is chosen, the first start stands again. While the window has no holder, it shows what the spec `window` says of that, and not the first start.

#### Scenario: The settings are opened and closed

- **GIVEN** a window that shows the first start
- **WHEN** the person presses `cmd+,`, changes the font and presses Escape
- **THEN** the settings stand beside the list, and after Escape the first start stands again

#### Scenario: The folder is chosen in the settings

- **GIVEN** a window that shows the first start, and a holder without a tab
- **WHEN** the person opens the settings, chooses `~/work` in the row `시작 폴더` and closes them
- **THEN** the first start does not come back, and a tab opens in `~/work`

#### Scenario: The panel of the computers is opened and closed

- **GIVEN** a window that shows the first start
- **WHEN** the person opens the panel of the computers from the menu and presses Escape
- **THEN** the panel stands beside the list, and after Escape the first start stands again

#### Scenario: The holder is lost

- **WHEN** the window shows the first start, and the connection to the holder is lost and cannot be made again
- **THEN** the window says so with the button `다시 시도`, and after the holder is there again the first start stands

### Requirement: A chosen folder that is gone is told over the window without a tab

When the tab of `시작` cannot be opened, the window without a tab says why, as the spec `tabs` says, and the first start does not come back. With tabs in the holder `시작` opens none, and the next new tab tells it.

#### Scenario: The folder was deleted meanwhile

- **GIVEN** a first start that offers `old` with `~/old`, which was deleted, as the chosen one, and a holder without a tab
- **WHEN** the person clicks `시작`
- **THEN** the window shows its list and, over the button `새 탭`, that the folder `~/old` cannot be opened

#### Scenario: The folder was deleted and the holder has tabs

- **GIVEN** a first start that offers `old` with `~/old`, which was deleted, as the chosen one, and a holder with two tabs
- **WHEN** the person clicks `시작`, and then presses `cmd+t`
- **THEN** the window shows the two tabs, and after the key the notice `폴더를 열 수 없어요: ~/old. 설정에서 시작 폴더를 바꿔 주세요`
