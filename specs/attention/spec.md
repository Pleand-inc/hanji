# attention

## Purpose

A person works in another app or in another tab while their agents run. This spec says when a tab calls for them outside its row, what macOS then shows, how they get to the tab, and how the calling is turned off.

The words of this spec:

- A tab asks for the person when the table of the spec `tabs` says yes for its status. What it is to look at a tab is in that spec too.
- A call is what this spec adds to the row of the tab: a notification of macOS and the mark on the icon in the Dock. The sentence for VoiceOver is in the spec `window`.
- The mark is the badge that macOS draws on the icon of the app.

## Requirements

### Requirement: A tab calls when it begins to ask and nobody looks at it

A tab begins to call when its status turns to one that asks for the person while nobody looks at the tab in this app. Each kind of `blocked` is a status of its own for this. While the settings stand in the place of the terminals nobody looks at the shown tab, so it calls as a tab that is not shown does, and its `done` is not marked as seen: the app sends the holder a `looking` that gives its window as not in front when the settings open, and one that gives it as it is when they close. A tab that asked already when the app attached does not call for that.

#### Scenario: Each status that asks

- **GIVEN** six tabs that work and that nobody looks at
- **WHEN** their agents report `blocked` with the kinds `permission`, `question` and `auth` and without a kind, `error`, and `done`
- **THEN** each of the six calls

#### Scenario: A status that does not ask

- **WHEN** the agent of a tab that nobody looks at reports `idle` or `working`, or ends without an `error` and a `done`
- **THEN** the tab does not call

#### Scenario: The person looks at the tab

- **GIVEN** a window in front that has shown a tab for a minute
- **WHEN** its agent reports `blocked`
- **THEN** the tab does not call

#### Scenario: The window in front shows another tab

- **GIVEN** a window in front that has shown the first tab for a minute
- **WHEN** the agent of the second tab reports `blocked`
- **THEN** the second tab calls

#### Scenario: The window is not in view

- **WHEN** the window is closed or minimised, or another app is in front of it, and the agent of the shown tab reports `done`
- **THEN** the tab calls

#### Scenario: The holder is told that nobody looks

- **GIVEN** a window in front that shows a tab
- **WHEN** the person opens the settings and closes them
- **THEN** the app sends a `looking` with that tab and the window not in front at the opening, and one with that tab and the window in front at the closing

#### Scenario: The settings stand over the shown tab

- **GIVEN** a window in front in which the settings have stood in the place of the terminals of the shown tab for a minute
- **WHEN** the agent of that tab reports `done`, and a minute passes
- **THEN** the tab calls, and its row still shows `✓`

#### Scenario: The tab is looked at on another device

- **GIVEN** a tab that a viewer on another device has looked at for a minute, and a window of this app that shows another tab
- **WHEN** the agent of the tab reports `blocked`
- **THEN** the tab calls in this app

#### Scenario: The app starts beside tabs that wait

- **GIVEN** a holder with two tabs that are `blocked`
- **WHEN** the app starts
- **THEN** neither tab calls

#### Scenario: The same status again

- **GIVEN** a tab that called for a `done` and was looked at
- **WHEN** its agent reports `done` again without another status between them
- **THEN** the tab does not call

#### Scenario: Another kind of waiting

- **GIVEN** a tab that called for `blocked` with the kind `permission` and was looked at, and a window that shows another tab since then
- **WHEN** its agent reports `blocked` with the kind `question`
- **THEN** the tab calls again

### Requirement: A call ends when the tab is looked at, asks no more or is closed

The call of a tab ends when the tab is looked at, when its status asks for the person no more, and when the tab is closed. The calls belong to the computer that the window shows: when the window changes to another one, the calls of the tabs of the first end.

#### Scenario: The person comes to the tab

- **GIVEN** a tab that calls because its agent is `blocked`
- **WHEN** the person shows it in a window in front for 1 second
- **THEN** the call has ended, and the row still shows `◆`

#### Scenario: The agent goes on by itself

- **GIVEN** a tab that calls
- **WHEN** its agent reports `working`, or another viewer closes the tab
- **THEN** the call has ended

#### Scenario: The window shows another computer for a while

- **GIVEN** a tab of this computer that calls because its agent is `blocked`
- **WHEN** the window changes to the holder of 회사 맥 and then back to this computer, and shows another tab
- **THEN** the call has ended, and the row of the tab still shows `◆`

### Requirement: A notification gives the name, the place and the state of its tab

When a tab begins to call, macOS is given one notification without a sound. Its title is the name of the tab, its subtitle the place text, and its text the accessible name that the spec `tabs` gives the status. The app asks macOS to show it as a banner also while hanji is in front.

#### Scenario: An agent waits for a permission

- **WHEN** the tab `결제` with the place text `payment` begins to call because its agent waits for a permission
- **THEN** macOS gets a notification with the title `결제`, the subtitle `payment` and the text `허락 필요`, and no sound

#### Scenario: A tab without a place text

- **WHEN** the tab `결제` without a place text begins to call for a `done`
- **THEN** macOS gets a notification with the title `결제`, no subtitle and the text `완료`

#### Scenario: Two tabs call

- **WHEN** two tabs begin to call one after the other
- **THEN** each has a notification of its own

#### Scenario: hanji is in front

- **GIVEN** a window in front that shows the first tab, and a notification of the second
- **WHEN** macOS asks the app how to show the notification that arrives while the app is in front
- **THEN** the app answers that it is shown as a banner, and without a sound

### Requirement: A tab has one notification at a time

When the status of a tab that calls turns to another one that asks, a new notification takes the place of the one before. Another kind of `blocked` is another status here too.

#### Scenario: Another status that asks

- **GIVEN** a tab with a notification with the text `완료`
- **WHEN** its agent reports `error` while nobody looks at the tab
- **THEN** the tab has one notification, with the text `오류`

#### Scenario: Another kind of waiting while the tab calls

- **GIVEN** a tab with a notification with the text `허락 필요`
- **WHEN** its agent reports `blocked` with the kind `question` while nobody looks at the tab
- **THEN** the tab has one notification, with the text `답변 필요`

### Requirement: A notification goes with its call

A notification is taken away when the call of its tab ends, when the window changes to another computer, and when the app is quit. An app that starts takes away what an earlier run left.

#### Scenario: The person went to the tab by its row

- **GIVEN** a tab with a notification
- **WHEN** the person clicks its row and looks at the tab for 1 second
- **THEN** the notification is taken away

#### Scenario: The app is quit

- **GIVEN** two tabs with a notification each
- **WHEN** the person quits the app
- **THEN** both notifications are taken away

#### Scenario: The window changes to another computer

- **GIVEN** a tab of this computer with a notification
- **WHEN** the window changes to the holder of 회사 맥
- **THEN** the notification is taken away

#### Scenario: The app before ended without quitting

- **GIVEN** a notification of a run of the app that was killed
- **WHEN** the app starts
- **THEN** that notification is taken away

### Requirement: The mark in the Dock is the count of the tabs that call

The icon in the Dock has a mark with the number of the tabs that call, and none when no tab calls. Only tabs of the computer that the window shows are counted.

#### Scenario: Two tabs call and one is looked at

- **WHEN** two tabs begin to call, and the person then looks at one of them
- **THEN** the mark shows `2` and then `1`

#### Scenario: The last call ends

- **GIVEN** the mark `1`
- **WHEN** the person looks at the tab that calls
- **THEN** the icon has no mark

#### Scenario: Another computer is shown

- **GIVEN** two tabs of this computer that call, and the mark `2`
- **WHEN** the window changes to the holder of 회사 맥, and a tab of 회사 맥 that nobody looks at then begins to call
- **THEN** the icon has no mark after the change, and the mark `1` after the call

### Requirement: A click on a notification shows its tab

A click on a notification brings the window to the front, also when it was closed or minimised, and shows the tab with the keyboard in its agent terminal, also when the drawer of the tab had it last. When the tab is gone, the window comes to the front and shows the tab that it showed.

#### Scenario: Another app is in front

- **GIVEN** a window behind another app that shows the first tab, and a notification of the third
- **WHEN** the person clicks the notification and types `y`
- **THEN** the window is in front and shows the third tab, and its agent terminal gets `y`

#### Scenario: The drawer had the keyboard last

- **GIVEN** a notification of a tab whose open drawer had the keyboard last, and a window that shows another tab
- **WHEN** the person clicks the notification and types `y`
- **THEN** the agent terminal of the tab gets `y`, the shell in the drawer gets nothing, and the drawer is still open

#### Scenario: The window was closed or minimised

- **GIVEN** a window that was closed, or one that was minimised, and a notification of the third tab
- **WHEN** the person clicks the notification
- **THEN** the window is open and in front and shows the third tab

#### Scenario: The tab is gone

- **GIVEN** a window that shows the first tab, and a click on the notification of the third that comes after the third was closed
- **WHEN** the app gets the click
- **THEN** the window is in front and shows the first tab

### Requirement: macOS is asked for the permission at the first call

The app asks macOS for the permission to notify and to mark the icon when a tab calls for the first time, and at no earlier time. After an answer of the person the app does not ask again. When the question went by without an answer, the app asks again at the first call after its next start.

#### Scenario: No tab has called yet

- **WHEN** the app was installed, and the person opens it, opens a tab and works in it
- **THEN** macOS is not asked

#### Scenario: The first call

- **WHEN** a tab calls for the first time since the app was installed
- **THEN** macOS is asked for the permission to notify and to mark the icon

#### Scenario: The person refused it

- **GIVEN** a person who refused the permission
- **WHEN** a tab begins to call
- **THEN** no notification is given, and macOS is not asked again

#### Scenario: The question went by without an answer

- **GIVEN** a person who gave no answer to the question of macOS
- **WHEN** another tab begins to call, and the person then quits the app, starts it, and a tab begins to call
- **THEN** macOS is not asked again at the first of these two calls, and is asked at the second

### Requirement: The first calls wait for the answer of the person

No notification is given before the person answered the question of macOS. When the person allows it, each tab that still calls gets its notification.

#### Scenario: The question is open

- **WHEN** two tabs begin to call while the question of macOS is open
- **THEN** no notification is given

#### Scenario: The person allows it

- **GIVEN** two tabs that call while the question of macOS is open
- **WHEN** the person looks at one of them and then allows the notifications
- **THEN** the other tab gets its notification

### Requirement: What macOS allows is asked before each call

Before it gives a notification or changes the mark, the app asks macOS what the person allows, and does only that. A permission that was given or taken away in the System Settings holds from the next call on.

#### Scenario: Marks are not allowed

- **GIVEN** a person who allows notifications and turned the marks on the icon off
- **WHEN** a tab begins to call
- **THEN** the notification is given, and the icon has no mark

#### Scenario: The permission is given later

- **GIVEN** a person who refused the permission and then turned hanji on in the System Settings
- **WHEN** a tab begins to call
- **THEN** its notification is given

#### Scenario: The permission is taken away later

- **GIVEN** a person who allowed the notifications and then turned hanji off in the System Settings
- **WHEN** a tab begins to call
- **THEN** no notification is given

### Requirement: The settings say that macOS does not allow the notifications

While the option `:notifications` is on, the row `알림` of the settings shows `시스템 설정의 알림에서 hanji를 켜 주세요` when macOS does not allow the notifications. While macOS has no answer of the person the row shows no sentence. The sentence also stands there when a file of the person sets the option or the default configuration is chosen, in place of the words that the spec `settings` has for these. No other place of the window tells it.

#### Scenario: The person refused the permission

- **GIVEN** a person who refused the permission
- **WHEN** they open the settings
- **THEN** the row `알림` shows `시스템 설정의 알림에서 hanji를 켜 주세요`

#### Scenario: The person did not answer

- **GIVEN** a person who let the question of macOS go by without an answer
- **WHEN** they open the settings
- **THEN** the row `알림` shows its choices and no sentence

#### Scenario: The option is not chosen in the settings

- **GIVEN** a person who refused the permission, and an `init.scm` that sets `:notifications` to `#t`, or the check mark at `기본 설정 사용`
- **WHEN** they open the settings
- **THEN** the row `알림` shows `시스템 설정의 알림에서 hanji를 켜 주세요`, and neither the name of the file nor `기본 설정을 쓰고 있어요`

#### Scenario: A tab calls after the refusal

- **GIVEN** a person who refused the permission
- **WHEN** a tab begins to call
- **THEN** the window shows no notice for it, and the row of the tab shows the mark of its status

#### Scenario: macOS was not asked yet

- **WHEN** the person opens the settings before any tab has called
- **THEN** the row `알림` shows neither of the two sentences

#### Scenario: The option is off after a refusal

- **GIVEN** a person who refused the permission, and a configuration that sets `:notifications` to `#f`
- **WHEN** they open the settings
- **THEN** the row `알림` shows neither of the two sentences

### Requirement: The option `:notifications` turns the calling off

While the option `:notifications` is `#f`, no tab calls: no notification is given, the icon has no mark, and macOS is not asked for the permission. The rows of the list show their marks as before. When it turns to `#f`, the calls that are open end.

#### Scenario: The calling is off

- **GIVEN** a configuration that sets `:notifications` to `#f`, and an app in which no tab has called yet
- **WHEN** the agent of a tab that nobody looks at reports `blocked`
- **THEN** no notification is given, the icon has no mark, macOS is not asked for the permission, and the row shows `◆`

#### Scenario: The calling is turned off while tabs call

- **GIVEN** two tabs that call
- **WHEN** the person turns the switch of the row `알림` of the settings off
- **THEN** both notifications are taken away, and the icon has no mark

#### Scenario: The calling is turned on again

- **GIVEN** a tab that began to ask while the calling was off
- **WHEN** the person turns the switch of the row `알림` on
- **THEN** that tab does not call, and the next tab that begins to ask does
