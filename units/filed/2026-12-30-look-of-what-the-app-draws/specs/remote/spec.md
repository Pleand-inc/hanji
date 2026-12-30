# remote

## ADDED Requirements

### Requirement: Rows of the panel of the computers that follow each other stand on one surface

In the panel of the computers, rows that follow each other stand on one surface with round corners, with a line between two of them. The words of a row begin at the same distance from the left edge of the panel as the title over the surface and the texts outside it.

#### Scenario: Two computers of a person, and one of the organization

- **GIVEN** a device in a personal group with 회사 맥 and 집 맥북 and in the organization group 플랜드 with 지수의 맥
- **WHEN** the person opens the list of computers
- **THEN** 회사 맥 and 집 맥북 stand on one surface with round corners and one line between them, and 지수의 맥 on another without a line
- **AND** the words `회사 맥`, `지수의 맥`, `내 기기`, `플랜드`, `컴퓨터 선택` and the line that names the relay begin at one distance from the left edge of the panel

### Requirement: A row of the panel of the computers shows a name, what supports it and what can be done

A row shows its name, and under it the notes and the sentences that belong to it, smaller and quiet. Its buttons stand at its right, in the middle of its height. Words that are wider than the room beside the buttons go on in the next line, and the row grows with them. Where the buttons would leave less than 160 points for the words, they stand under the words, inside the row. The row of the computer that the window shows is filled inside its surface.

#### Scenario: The computer that the window shows

- **WHEN** the person opens the list of computers while the window shows 이 컴퓨터, and in another case while it shows 회사 맥
- **THEN** the row of 이 컴퓨터 is filled inside its surface in the first case and that of 회사 맥 is not, and in the second the other way round
- **AND** the digits of 이 컴퓨터 stand under its name, smaller and quiet

#### Scenario: A note that is wider than the room beside a button

- **GIVEN** 집 맥북 was added and has not joined yet
- **WHEN** the person opens the list of computers
- **THEN** the note of 집 맥북 stands under its name, smaller and quiet, in more than one line, and `관리` at the right of each line
- **AND** every line of the note stands inside the row, and `관리` in the middle of its height

#### Scenario: A name that is wider than the room beside a button

- **GIVEN** a computer whose name has 60 letters in several words
- **WHEN** the person opens the list of computers
- **THEN** the name stands in more than one line, and `관리` at the right of each

#### Scenario: The buttons of a row leave no room for its words

- **GIVEN** a window 420 points wide, and a device that is an administrator of an organization group
- **WHEN** the person opens the list of computers
- **THEN** the buttons of the row of the organization stand under its words and inside the row, and no button stands over a word or over another button

### Requirement: The list of computers is closed beside its title

In the list of computers, `닫기` stands at the right of the title `컴퓨터 선택`, and is read aloud right after it. The two are scrolled with the list, and Escape closes the list wherever it is scrolled to.

#### Scenario: A list that is longer than the window

- **GIVEN** so many computers in the groups of the device that the list is longer than the window
- **WHEN** the person opens the list of computers
- **THEN** `닫기` stands at the right of `컴퓨터 선택`, comes right after it for a screen reader, and can be pressed without scrolling

#### Scenario: The list is scrolled to its end

- **GIVEN** a list that is longer than the window
- **WHEN** the person scrolls to its end and presses Escape
- **THEN** the title had left the window, and the list is closed

### Requirement: A button that acts on a group stands in the row of the group

In the settings of 이 컴퓨터 for other devices, each group of the device has a row with its name, and `기기 추가`, `연장` and `조직에서 나가기` stand in it where the device may press them. What the panel says of the places that end soon and of the only administrator stands under the name. Where the relay does not admit a group, the next row says so, with the identity of the group under the sentence and `복사` at its right.

#### Scenario: The buttons of the groups

- **GIVEN** a device that is in a personal group, and is the only administrator of the organization group 플랜드, in which a place ends within 30 days
- **WHEN** the person opens the list of computers
- **THEN** `기기 추가` stands in the row 내 기기, and `기기 추가`, `연장` and `조직에서 나가기` in the row 플랜드
- **AND** the row 플랜드 says under its name how many places end, and that this computer is the only administrator

#### Scenario: A member that is no administrator

- **GIVEN** a device that is in the organization group 플랜드 and is no administrator of it
- **WHEN** the person opens the list of computers
- **THEN** the row 플랜드 holds `조직에서 나가기`, and neither `기기 추가` nor `연장`

#### Scenario: The relay admits neither group

- **GIVEN** a device in a personal group and in the organization group 플랜드
- **WHEN** the person opens the list of computers while the relay refuses both groups
- **THEN** the row after 내 기기 holds the identity of the personal group under the sentence that the relay does not admit the group, with `복사`, and the row after 플랜드 that of the organization group, with `복사`

### Requirement: The buttons that begin a connection stand beside each other

In the list of computers, `내 기기 만들기`, while the device has no personal group, `조직 만들기`, while it has no organization group, and `코드 입력` stand beside each other under the rows. A button that does not fit beside the one before it begins the next line. `내 기기 만들기` is the first choice while the device is in no group, and none of the three is once it is in one. `연결 설정 새로 하기` stands under them, further away than they are from the row above them, and is no first choice while the device has keys.

#### Scenario: The device is in no group

- **GIVEN** a device with keys that is in no group
- **WHEN** the person opens the list of computers
- **THEN** `내 기기 만들기`, `조직 만들기` and `코드 입력` stand beside each other, and only the first is filled
- **AND** `연결 설정 새로 하기` stands under them, further away than they are from the row above them, and is not filled

#### Scenario: The device is in one of the two groups

- **WHEN** the person opens the list of computers on a device that is in a personal group alone, and in another case on one that is in an organization group alone
- **THEN** `조직 만들기` stands beside `코드 입력` in the first case without `내 기기 만들기`, and `내 기기 만들기` beside it in the second without `조직 만들기`
- **AND** none of them is filled, and `연결 설정 새로 하기` is not

#### Scenario: The device is in both groups

- **WHEN** the person opens the list of computers on a device that is in a personal group and in an organization group
- **THEN** `코드 입력` stands there and is not filled, without `내 기기 만들기` and without `조직 만들기`

#### Scenario: A narrow window

- **GIVEN** a window so narrow that `조직 만들기` fits beside `내 기기 만들기` and `코드 입력` does not
- **WHEN** a person whose device is in no group opens the list of computers
- **THEN** `코드 입력` stands under `내 기기 만들기`, and each of the three is inside the panel
