## ADDED Requirements

### Requirement: The app says when the keys of the computer are gone

When the program of the keys answers an act that a key of the computer is not restored, the act is not done, and the app says `이 컴퓨터에서 만든 키를 더 쓸 수 없어서 적용하지 못했어요. 연결 설정을 새로 해 주세요`. The groups, the list of the devices and 다른 기기에서 열기 stay as they are until the person has the computer set up anew.

#### Scenario: An act with a key that is gone

- **WHEN** the person presses 켜기, and the program of the keys ends with the status of a key that is not restored
- **THEN** the app says that text, hands no act to the holder, and shows 다른 기기에서 열기 as off
- **AND** the settings of this computer have the button `연결 설정 새로 하기`
