## RENAMED Requirements

- FROM: `### Requirement: `hanji device create-group` founds 내 기기`
- TO: `### Requirement: `hanji device group add` founds 내 기기`

## MODIFIED Requirements

### Requirement: `hanji device add` lets one new device into 내 기기

`hanji device add` makes a code of the personal group of the computer, prints it with the command for the new device and the time until which it holds, and asks for the approval of the device that proved the code as soon as it did. It prints the name and the digits of that device before the question, and that the device can open every computer of the group on which 다른 기기에서 열기 is on. It ends when the new device joined, or when the pairing ended in another way.

#### Scenario: A new device joins

- **GIVEN** 회사 맥 has a personal group, and 집 PC is in none
- **WHEN** `hanji device add` runs on 회사 맥, the code is entered on 집 PC, the person at 회사 맥 confirms, and 집 PC joins
- **THEN** the command prints a code such as 4821 7301 9426, `hanji device join 4821 7301 9426` and the time of day until which it holds, then 집 PC with its digits and what it can open, then "집 PC를 추가했어요" and "추가를 마쳤어요", and ends with 0
- **AND** the system asked one question on 회사 맥, right after 집 PC with its digits and what it can open was printed, and without a press

#### Scenario: The device was approved and does not join

- **GIVEN** the person at 회사 맥 confirmed, and 집 PC did not join yet
- **WHEN** the person at 집 PC cancels, or the connection of 집 PC is cut
- **THEN** the command prints on its standard error the text of the window for a device that was added and did not join, and ends with 1

#### Scenario: The computer is in no personal group

- **WHEN** `hanji device add` runs on a computer that is in no personal group
- **THEN** it prints "내 기기가 아직 없어요. hanji device group add로 만들어 주세요" on its standard error and ends with 1, and no code is made

#### Scenario: Codes are stopped

- **GIVEN** three codes in a row failed, in the window or by the command
- **WHEN** `hanji device add` runs within the 10 minutes after the third
- **THEN** it prints the time of day at which the next code can be made, and ends with 1

#### Scenario: The code ends without a device

- **WHEN** nobody enters the code while it holds
- **THEN** the command prints "코드가 만료됐어요. 새 코드를 만들어 주세요" on its standard error and ends with 1

#### Scenario: The relay does not take the group

- **WHEN** the relay refuses the group of the computer because it does not list it
- **THEN** the command prints the text for that refusal and the identity of the group in the form in which an operator lists it, and ends with 1

#### Scenario: The device is a member already

- **GIVEN** 집 PC was approved and did not join
- **WHEN** it enters the code of a new `hanji device add`
- **THEN** it gets the record without a question of the system, and the command ends with 0 when it joined

### Requirement: `hanji device join` joins and opens the computer with one confirmation

`hanji device join <code>` takes the code with or without spaces, prints the digits of the computer, and waits until the other device approved it. For a personal group it then prints the name and the digits of the approving device, the group, and that the devices of the group will be able to open this computer, and does the act that joins the group and turns 다른 기기에서 열기 on, as the spec `remote` says. The person is asked by the system once, for this act. A computer without keys gets them first, as for `group add`. A computer that is in a personal group enters no room, unless `--organization` says that the code is of an organization.

#### Scenario: A computer joins

- **GIVEN** 집 PC has keys, is in no group and is not open to other devices
- **WHEN** `hanji device join` runs on it with the code of 회사 맥, the person at 회사 맥 approves it, and the person at 집 PC confirms
- **THEN** the command prints the digits of 집 PC, then 회사 맥 with its digits, 내 기기 and that its devices will be able to open this computer, then "내 기기에 참여했어요. 회사 맥에서 추가했어요" and "다른 기기에서 열기를 켰어요", and ends with 0
- **AND** the system asked one question on 집 PC, 집 PC is in the group of 회사 맥, and 회사 맥 can open it

#### Scenario: The forms of a code

- **WHEN** the command gets `4821 7301 9426`, `482173019426` or `"4821 7301 9426"`
- **THEN** it enters the room of the same code each time

#### Scenario: A computer without keys joins

- **GIVEN** 집 PC has no keys
- **WHEN** the command runs, and the persons at both computers confirm each question
- **THEN** 집 PC has keys, is in the group of 회사 맥 and is open to it
- **AND** the system asked for the keys what the spec `windows` says of making them on Windows and nothing on macOS, and one question for the act

#### Scenario: The code is wrong

- **WHEN** the command runs with a code whose digits another code has, or with one whose last digit does not fit the other 11
- **THEN** it prints "코드가 맞지 않아요. 다시 확인해 주세요" on its standard error and ends with 1, and the system asked nothing

#### Scenario: The other person does not approve

- **WHEN** the person at 회사 맥 does not approve 집 PC
- **THEN** the command prints "다른 기기에서 추가를 취소했어요" on its standard error and ends with 1, and the system asked nothing on 집 PC

#### Scenario: The computer is in a personal group

- **GIVEN** a computer that is in a personal group
- **WHEN** the command runs with the code of another personal group
- **THEN** it prints that the computer is in a group already and names `hanji device reset` and `--organization`, and ends with 1 before it enters the room of the code

#### Scenario: A computer in a personal group joins an organization

- **GIVEN** a computer that is in a personal group
- **WHEN** `hanji device join --organization` runs with the code of 플랜드, and the person confirms
- **THEN** the computer is in both groups, 다른 기기에서 열기 is as it was, and the command ends with 0

#### Scenario: The code of a personal group comes with --organization

- **GIVEN** a computer that is in a personal group
- **WHEN** `hanji device join --organization` runs with the code of another personal group, and the other person approves
- **THEN** it prints that the computer is in a group already, and ends with 1, and the system asked nothing on that computer

#### Scenario: The code is of an organization

- **WHEN** the code is of the organization group 플랜드, and the person confirms
- **THEN** the computer joined 플랜드, 다른 기기에서 열기 is as it was, and the command says that it did not turn it on, and ends with 0

#### Scenario: The holder is of a version before

- **GIVEN** a running holder that does not speak the version 7 of the protocol, and a new version that lies ready and fails in its trial
- **WHEN** the command runs without `--closed`
- **THEN** it prints the text for a holder of a version before and ends with 1, and the system asked nothing

### Requirement: `hanji device group add` founds 내 기기

`hanji device group add` founds the personal group of the computer after one question of the system for the group, and prints the identity of the group in the form in which the operator of a relay lists it. A computer without keys gets them first.

#### Scenario: The group is founded

- **WHEN** the command runs on a computer without keys and without a group, and the person confirms
- **THEN** the computer is the one member of a new personal group, the command prints the 64 digits of its identity, and ends with 0
- **AND** the system asked one question for the group, and for the keys what the spec `windows` says of making them on Windows and nothing on macOS

#### Scenario: There is a group already

- **WHEN** the command runs on a computer that is in a personal group
- **THEN** it prints that the computer is in a group already and names `hanji device reset`, and ends with 1, and the system asked nothing

#### Scenario: The computer cannot have keys

- **WHEN** the command runs on a computer that has none of what the spec `remote` asks for the keys
- **THEN** it prints the text of the window for that and ends with 1

### Requirement: `hanji device access` turns 다른 기기에서 열기 on and off

`hanji device access on` turns 다른 기기에서 열기 on after a question of the system, and `hanji device access off` turns it off without one. Each ends with 0 also when it stood so before, and then nothing is asked. On a computer that is in no group `on` turns nothing on, names `group add` and `join`, and ends with 1.

#### Scenario: It is turned on

- **GIVEN** 다른 기기에서 열기 is off
- **WHEN** `hanji device access on` runs, and the person confirms
- **THEN** it was off until the person confirmed and is on after it, and the command prints "다른 기기에서 열기를 켰어요" and ends with 0

#### Scenario: It is turned off

- **GIVEN** 다른 기기에서 열기 is on, and 회사 맥 is attached
- **WHEN** `hanji device access off` runs
- **THEN** it is off, the channel of 회사 맥 ends, the system asked nothing, and the command prints "다른 기기에서 열기를 껐어요" and ends with 0

#### Scenario: It stands so already

- **WHEN** `hanji device access on` runs while 다른 기기에서 열기 is on, and `hanji device access off` while it is off
- **THEN** each ends with 0, and the system asked nothing

#### Scenario: The computer is in no group

- **WHEN** `hanji device access on` runs on a computer in no group, with keys and without
- **THEN** it names `hanji device group add` and `hanji device join` and ends with 1, 다른 기기에서 열기 is off, no key is made, and the system asked nothing

### Requirement: The question of a command says that a command asked it

The question of the system for an act of a command names what the question of the same act in the window names, and ends with "hanji 명령이 요청했어요". The question for joining and opening names both. What the window of Windows shows while Windows Hello asks for a command ends with the same words.

#### Scenario: A command asks

- **WHEN** `hanji device group add`, `add`, `join`, `join --closed` and `access on` each come to their question
- **THEN** each question names its act and the device that the spec `remote` has it name, that of `join` names the joining of 내 기기 and 다른 기기에서 열기, and each ends with "hanji 명령이 요청했어요"

#### Scenario: Windows Hello asks for a command

- **WHEN** `hanji device group add` runs on a computer of Windows without keys
- **THEN** the window shows "이 컴퓨터의 연결 설정 만들기" while the keys are made and "내 기기 만들기: " with the name and the digits after it, and both notices end with "hanji 명령이 요청했어요"

#### Scenario: The window asks

- **WHEN** the person presses 추가 in the window
- **THEN** the question does not hold "hanji 명령이 요청했어요"

### Requirement: After a question was not confirmed, commands ask no other one for a while

A question of a command is not confirmed when the person cancels it, when nobody answers it within 60 seconds, for which the holder takes its act, and when the command ends while it stands. The command then says so and ends with 1, and its pairing ends as 취소 ends one. For 5 minutes from then on each command that would lead to a question ends with 1 at once, and says until when. Opening the list of computers in the window ends these 5 minutes, and so does the end of the app.

#### Scenario: A program asks again

- **GIVEN** the person cancelled the question of `hanji device access on`
- **WHEN** a program runs `hanji device access on`, `group add`, `add` and `join` with a code, each many times, within the 5 minutes
- **THEN** each ends with 1 and prints the time of day at which commands can ask again, no room is entered, and the system asks nothing

#### Scenario: The command says so

- **WHEN** the person cancels the question of `hanji device access on`
- **THEN** the command prints "확인하지 않아서 그만뒀어요" on its standard error, and ends with 1

#### Scenario: Nobody answers

- **WHEN** nobody answers the question of `hanji device access on` for 60 seconds, and the person confirms it after that
- **THEN** the command ended with 1 after the 60 seconds, 다른 기기에서 열기 is off, and commands ask nothing for 5 minutes

#### Scenario: A program ends the command and runs it again

- **WHEN** a program runs `hanji device access on`, ends it while the system asks, and does so again and again
- **THEN** the system asked one question, and each later command ends with 1 and says until when

#### Scenario: What asks nothing goes on

- **GIVEN** the person cancelled the question of a command a minute ago
- **WHEN** a person runs `hanji device list` and `hanji device access off`
- **THEN** each does what it is asked

#### Scenario: The person opens the list of computers

- **GIVEN** the person cancelled the question of a command a minute ago
- **WHEN** the person opens the list of computers in the window, and `hanji device access on` runs
- **THEN** the system asks

#### Scenario: The 5 minutes pass

- **WHEN** `hanji device access on` runs 5 minutes after the person cancelled a question of a command
- **THEN** the system asks

#### Scenario: The person cancels the approval

- **GIVEN** `hanji device add` asked about 집 PC
- **WHEN** the person cancels the question
- **THEN** 집 PC gets `not approved`, the record is as it was, and the command ends with 1

### Requirement: A command leaves the window as it is

A command opens no page of the list of computers, closes none and changes none, and takes no key from the terminals. The notices of the window that follow an act come after an act of a command too. Closing the list of computers does not end the pairing of a command.

#### Scenario: The person types while a command runs

- **GIVEN** the person types into an agent terminal
- **WHEN** `hanji device add` runs from its start to its end
- **THEN** each key reaches the terminal, no page opens, and the window shows "집 PC를 추가했어요" in a notice

#### Scenario: The list of computers is open at another page

- **GIVEN** the window shows the page of a device
- **WHEN** `hanji device group add`, `add`, `join`, `access on` and `access off` each run from their start to their end
- **THEN** the window shows that page after each

#### Scenario: The person looks at the list of computers

- **GIVEN** `hanji device add` shows a code
- **WHEN** the person opens the list of computers and closes it again
- **THEN** the code still holds, and the command goes on
