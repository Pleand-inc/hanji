## MODIFIED Requirements

### Requirement: The default window has the agent list at the left

The part `:window` of the default configuration places the agent list at the left of the terminals of the shown tab, and no tab bar. The default agent list holds at its top the line `새 탭`, which opens a tab, and beside it the button `▾`, which opens the menu of the folders, then the rows of the tabs, as the spec `tabs` says, and at its foot the line `설정`, which opens the settings, and closes them when they are open, and over that line, while another tab asks for the person and at no other time, the line that counts those tabs, with its key, as the spec `tabs` says, in a place that is kept without it, as the spec `components` says. The lines `새 탭` and `설정` each show the key that does the same. The rows scroll between the two lines, which stay in view. The default tab bar holds one button for each tab, with the name of the tab, in the order of the tabs and without a heading, and after them the button `새 탭`. The button of a tab shows that tab and is marked while the window shows it. It is shown in a window of the user that places `(tab-bar)`.

#### Scenario: The window without a configuration of the user

- **WHEN** the app runs without a configuration of the user, two tabs are open, and the drawer of the shown one is open
- **THEN** the window shows the agent list at the left of the agent terminal and of the drawer, over the whole height of the window, and no tab bar

#### Scenario: The button of the default agent list

- **WHEN** the app runs without a configuration of the user, the tabs `로그인` and `결제` are open, and the user clicks the line `새 탭` of the agent list
- **THEN** the list holds, from the top, `새 탭` with the button `▾`, the rows `로그인` and `결제`, and at its foot `설정` before the click, and a third row after it

#### Scenario: The second button of the default agent list

- **WHEN** the app runs without a configuration of the user, and the user clicks the button `▾`, which stands at the right of `새 탭` at the top of the agent list
- **THEN** the menu of the folders opens, as the spec `tabs` says, and no tab opens

#### Scenario: More rows than the list is high

- **WHEN** the app runs without a configuration of the user, 64 tabs are open, and the user scrolls the rows of the list to the first and then to the last
- **THEN** `새 탭` stands at the top of the list and `설정` at its foot at both ends, and no row is drawn over them

#### Scenario: The line of the settings

- **WHEN** the app runs without a configuration of the user, and the user clicks `설정` at the foot of the agent list, and clicks it again
- **THEN** the settings stand in the place of the terminals and `설정` is the marked line after the first click, and the terminals are shown after the second

#### Scenario: The line over the settings

- **WHEN** the app runs without a configuration of the user with four tabs, of which the first, the third and the fourth show `◆` and the second is shown, and the user clicks the line over `설정`
- **THEN** that line reads `확인할 탭 3개` before the click, and the window shows the third tab after it

#### Scenario: The place of the line over the settings

- **WHEN** the default agent list is built in a place of 240 by 320 points with 64 tabs, of which none asks for the person; and in another run with the 60th `blocked`
- **THEN** the first list holds no line and no word between its rows and the line `설정`, the second holds the line `확인할 탭 1개` there, and each row stands at the same place in both

#### Scenario: The keys of the lines

- **WHEN** the app runs on macOS without a configuration of the user, on Windows, and on macOS with an `init.scm` that binds `cmd+n` to `new-tab`
- **THEN** the line `새 탭` shows `⌘T`, `Ctrl+Shift+T` and `⌘N`, and the line `설정` `⌘,`, `Ctrl+Shift+,` and `⌘,`

#### Scenario: The buttons of the default tab bar

- **WHEN** the part `:window` of the user places `(tab-bar)`, the user sets no part `:tab-bar`, and the tabs `로그인` in `~/a`, `결제` in `~/b` and `정산` in `~/a` are open
- **THEN** the tab bar holds the buttons `로그인`, `결제`, `정산` and `새 탭` in this order, and nothing else

#### Scenario: The buttons of the default tab bar are used

- **WHEN** the part `:window` of the user places `(tab-bar)`, the user sets no part `:tab-bar`, the window shows the tab `로그인`, and the user clicks the button `결제` and then the button `새 탭`
- **THEN** the first click shows the tab `결제`, whose button alone is then marked, and the second opens a tab

