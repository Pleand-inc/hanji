# first-start

## Purpose

A new tab opens in one folder without a question, so that folder has to be the one in which the person works. This spec says when the window asks for it, what it offers and what the choice does.

The words of this spec:

- The first start is the part of the window that asks. How it looks is in the spec `components`, and the part that draws it in the spec `lisp`.
- The chosen folder is the value of the option `:new-tab-folder` when a file of the folder of the configuration sets it: `settings.scm`, which hanji writes, a file of the person, or a line of `hanjirc`. The value of the default configuration is no chosen folder.

## Requirements

### Requirement: The window asks for the folder while none is chosen

When the app starts and no folder is chosen, the first start stands in the place of the whole window, also when the holder has tabs. It goes when a folder is chosen, in whichever way.

#### Scenario: hanji is started for the first time

- **GIVEN** a computer on which hanji was never started
- **WHEN** the app starts
- **THEN** the window shows `Claude를 어느 폴더에서 시작할까요?` and neither a list nor a terminal, and no tab is there

#### Scenario: Tabs from before are there

- **GIVEN** a holder with the tabs `로그인` and `결제`, and no chosen folder
- **WHEN** the app starts
- **THEN** the window shows the first start

#### Scenario: A folder was chosen in the settings

- **GIVEN** a `settings.scm` that sets `:new-tab-folder` to `~/work`, and a holder without a tab
- **WHEN** the app starts
- **THEN** the first start does not stand, and a tab opens in `~/work`

#### Scenario: A file of the person sets the folder

- **GIVEN** an `init.scm` that sets `:new-tab-folder` to `~/`, and in another case a `hanjirc` with the line `set new-tab-folder ~/`
- **WHEN** the app starts
- **THEN** the first start does not stand in either case

#### Scenario: The files of the person set something else

- **GIVEN** an `init.scm` that sets `:font-size`, and a `settings.scm` that sets `:opacity`
- **WHEN** the app starts
- **THEN** the first start stands

#### Scenario: A file sets the folder while the window asks

- **GIVEN** a window that shows the first start, and a holder without a tab
- **WHEN** the person saves an `init.scm` that sets `:new-tab-folder` to `~/work`
- **THEN** the first start goes, and a tab opens in `~/work`

### Requirement: Nothing is started while the window asks

While the first start stands, and while the settings or the panel of the computers stand in its place, hanji opens no first tab and starts no agent of a tab that is `off`. What runs already goes on.

#### Scenario: A holder without a tab

- **GIVEN** a window that shows the first start, and a holder without a tab
- **WHEN** the person opens the panel of the computers and presses Escape, and then opens the settings and presses Escape
- **THEN** there is no tab at any of these moments

#### Scenario: Tabs whose agents are off

- **GIVEN** a holder with the tabs `로그인` and `결제`, whose agents are `off`, and an `init.scm` that sets `:start-agents` to `:at-once` and no folder
- **WHEN** the window shows the first start, and the person presses `시작` a minute later
- **THEN** neither agent runs before the press, and both run after it

#### Scenario: An agent that runs

- **GIVEN** a holder with a tab whose agent works, and no chosen folder
- **WHEN** the app starts and the window shows the first start
- **THEN** the agent goes on with its work, and its notification comes when it is done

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

### Requirement: The first start stands in the main window of this computer alone

The quick terminal never shows the first start. A window that shows another computer, and one under `기본 설정 사용`, do not show it. It comes back when the window shows this computer again, or when `기본 설정 사용` is taken away, and still no folder is chosen.

#### Scenario: The quick terminal is opened

- **GIVEN** no chosen folder, and a main window that shows the first start
- **WHEN** the person opens the quick terminal
- **THEN** it shows its shell

#### Scenario: The window changes to another computer

- **GIVEN** a window that shows the first start
- **WHEN** the person chooses 회사 맥 in the panel of the computers, and later this computer again
- **THEN** the window shows the tabs of 회사 맥 and its list, and then the first start

#### Scenario: The default configuration is chosen

- **GIVEN** a window that shows the first start
- **WHEN** the person chooses `기본 설정 사용`
- **THEN** the first start is gone, and a holder without a tab gets one in the home folder

#### Scenario: The default configuration is taken away

- **GIVEN** a window under `기본 설정 사용`, which the person chose while it showed the first start
- **WHEN** the person takes `기본 설정 사용` away
- **THEN** the first start stands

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

### Requirement: The first start offers the folders used before and the home folder

The first start offers, from the top, the last three folders other than the home folder in which hanji opened a tab on this computer, the last one first, and under them the home folder. The first of them is the chosen one until the person chooses another.

#### Scenario: No folder was used before

- **WHEN** hanji is started for the first time
- **THEN** the first start offers `홈 폴더` with `~/` alone, as the chosen one

#### Scenario: Four folders were used before

- **GIVEN** tabs that were opened on this computer in `~/a`, `~/b`, `~/c` and then `~/work/d`, and after them one in `~/far` on 회사 맥
- **WHEN** the first start stands
- **THEN** it offers `d` with `~/work/d`, `c` with `~/c`, `b` with `~/b` and `홈 폴더` with `~/` in this order, and `d` is the chosen one

#### Scenario: The home folder was used before

- **GIVEN** tabs that were opened in `~/a`, `~/shop`, `~/b` and then `~/`
- **WHEN** the first start stands
- **THEN** it offers `b`, `shop`, `a` and `홈 폴더` in this order, each once, and `b` is the chosen one

#### Scenario: Another folder is pressed

- **GIVEN** a first start that offers `shop`, which is the chosen one, and `홈 폴더`
- **WHEN** the person presses `홈 폴더`
- **THEN** `홈 폴더` is the chosen one and `shop` is not, and no tab opens

### Requirement: Another folder is chosen in the folder panel

`다른 폴더 고르기…` under the folders opens the folder panel with the text `Claude를 시작할 폴더를 골라 주세요`. The folder that the person chooses there is the chosen one. When it is not among the offered ones, it stands over them, and stays there when another folder is pressed after it. The next one that the panel gives takes its place. When the panel is cancelled, nothing changes.

#### Scenario: A folder that was not offered

- **GIVEN** a first start that offers `홈 폴더` alone
- **WHEN** the person presses `다른 폴더 고르기…` and chooses `/Users/person/workspace` in the panel
- **THEN** the panel showed `Claude를 시작할 폴더를 골라 주세요`, and the first start offers `workspace` with `~/workspace` over `홈 폴더`, and `workspace` is the chosen one

#### Scenario: Another folder is pressed after the panel

- **GIVEN** a first start that offers `workspace` of the panel over `홈 폴더`
- **WHEN** the person presses `홈 폴더`, and then chooses `/Users/person/shop` in the panel
- **THEN** after the press both are offered and `홈 폴더` is the chosen one, and after the panel `shop` and `홈 폴더` are offered and `shop` is the chosen one

#### Scenario: A folder that is offered already

- **GIVEN** a first start that offers `shop` and `홈 폴더`
- **WHEN** the person chooses the home folder in the panel
- **THEN** the first start offers the same two in the same order, and `홈 폴더` is the chosen one

#### Scenario: The panel is cancelled

- **WHEN** the person presses `다른 폴더 고르기…` and cancels the panel
- **THEN** the offered folders and the chosen one are as before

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

### Requirement: A folder that cannot be kept is used and told

When `settings.scm` cannot be written, `시작` opens the first tab in the chosen folder all the same, the notice of the spec `settings` tells that the value was not kept, and the first start does not come back before the app is started again. A later new tab opens in the folder of the configuration, because nothing keeps the choice.

#### Scenario: The folder of the configuration cannot be written

- **GIVEN** a first start in which `~/workspace` is the chosen one, a holder without a tab, and a folder of the configuration that the person may not write to
- **WHEN** the person clicks `시작`
- **THEN** a tab opens in `~/workspace`, a notice tells that the value was not kept, and the first start does not stand
- **AND** after `cmd+t` the second tab is in the home folder, and after the app was quit and started again the first start stands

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
