## ADDED Requirements

### Requirement: The agent list counts the other tabs that ask for the person

While one tab or more other than the shown one shows `◆`, `✕` or `✓`, the default agent list SHALL show a line with the sign `→`, the words `확인할 탭` and the count of those tabs with `개`, and with the key of `select-tab-to-check`. A press on the line SHALL run that command. While no tab other than the shown one shows one of these marks, the list SHALL show no such line, and a press at the place of the line SHALL show no other tab. While the settings stand in the place of the terminals, the shown tab SHALL be the tab behind them, which the line does not count.

#### Scenario: Tabs that ask beside the shown one

- **GIVEN** a viewer that shows the first of five tabs, of which the second works, the third shows `✓`, the fourth `✕` and the fifth `◆`
- **WHEN** the list is drawn
- **THEN** it shows the line `확인할 탭 3개` with the sign `→` and the key of `select-tab-to-check`, and the line is read as `확인할 탭 3개`

#### Scenario: The shown tab asks too

- **GIVEN** a viewer that shows a tab with `◆`, and two other tabs, of which one shows `◆`
- **WHEN** the list is drawn
- **THEN** it shows the line `확인할 탭 1개`

#### Scenario: No other tab asks

- **GIVEN** a viewer that shows a tab with `◆`, a tab that works, a tab that is `idle`, a tab whose agent has ended and was looked at, and a tab whose `done` was looked at
- **WHEN** the list is drawn, and the person presses the place where the line stands while another tab asks
- **THEN** the list shows no line with the words `확인할 탭`, and the viewer shows the same tab after the press

#### Scenario: A press on the line

- **GIVEN** four tabs, of which the first, the third and the fourth show `◆`, and a viewer that shows the second
- **WHEN** the person presses the line `확인할 탭 3개`
- **THEN** the viewer shows the third, and the line reads `확인할 탭 2개`

#### Scenario: The last other tab that asks is shown

- **GIVEN** a viewer that shows the first of two tabs, of which the second shows `✓`
- **WHEN** the person presses the line `확인할 탭 1개`, and then presses the same place again
- **THEN** after the first press the viewer shows the second tab and the list shows no line with the words `확인할 탭`, and after the second press the viewer still shows the second tab

#### Scenario: The settings stand over the tab that asks

- **GIVEN** three tabs, of which the second is the shown one, while the settings stand in the place of the terminals
- **WHEN** the second tab becomes `done`; and in another run the third too
- **THEN** the list shows no line with the words `확인할 탭` while the row of the second tab shows `✓`; and in the other run it shows the line `확인할 탭 1개`

#### Scenario: A row out of sight asks

- **GIVEN** 64 tabs, of which the 60th shows `◆` and no other asks, and a list whose rows are scrolled to the first
- **WHEN** the person presses the line `확인할 탭 1개`
- **THEN** before the press the row of the 60th tab was not in sight and the line was, and after it the viewer shows the 60th tab and its row is in sight
