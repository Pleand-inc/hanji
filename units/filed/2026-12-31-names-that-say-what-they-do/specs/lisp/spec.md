## MODIFIED Requirements

### Requirement: The default window has the agent list at the left

The part `:window` of the default configuration places the agent list at the left of the terminals of the shown tab, and no tab bar. The default agent list holds the rows of the tabs, as the spec `tabs` says, and at its foot the button `새 탭`, which opens a tab, and beside it the button `폴더…`, which opens the menu of the folders. The rows scroll above the buttons, which stay in view. The default tab bar holds one button for each tab, with the name of the tab, in the order of the tabs and without a heading, and after them the button `새 탭`. The button of a tab shows that tab and is marked while the window shows it. It is shown in a window of the user that places `(tab-bar)`.

#### Scenario: The window without a configuration of the user

- **WHEN** the app runs without a configuration of the user, two tabs are open, and the drawer of the shown one is open
- **THEN** the window shows the agent list at the left of the agent terminal and of the drawer, over the whole height of the window, and no tab bar

#### Scenario: The button of the default agent list

- **WHEN** the app runs without a configuration of the user, the tabs `로그인` and `결제` are open, and the user clicks the button `새 탭` of the agent list
- **THEN** the list holds the rows `로그인` and `결제` and at its foot the buttons `새 탭` and `폴더…` before the click, and a third row after it

#### Scenario: The second button of the default agent list

- **WHEN** the app runs without a configuration of the user, and the user clicks the button `폴더…`, which stands at the right of `새 탭` at the foot of the agent list
- **THEN** the menu of the folders opens, as the spec `tabs` says, and no tab opens

#### Scenario: More rows than the list is high

- **WHEN** the app runs without a configuration of the user, 64 tabs are open, and the user scrolls the rows of the list to the first and then to the last
- **THEN** the buttons `새 탭` and `폴더…` stand at the foot of the list at both ends, and no row is drawn over them

#### Scenario: The buttons of the default tab bar

- **WHEN** the part `:window` of the user places `(tab-bar)`, the user sets no part `:tab-bar`, and the tabs `로그인` in `~/a`, `결제` in `~/b` and `정산` in `~/a` are open
- **THEN** the tab bar holds the buttons `로그인`, `결제`, `정산` and `새 탭` in this order, and nothing else

#### Scenario: The buttons of the default tab bar are used

- **WHEN** the part `:window` of the user places `(tab-bar)`, the user sets no part `:tab-bar`, the window shows the tab `로그인`, and the user clicks the button `결제` and then the button `새 탭`
- **THEN** the first click shows the tab `결제`, whose button alone is then marked, and the second opens a tab
