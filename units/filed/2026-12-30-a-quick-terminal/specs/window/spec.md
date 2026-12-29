# window

## MODIFIED Requirements

### Requirement: hanji takes keys only while it is active

While another app is active, no key does anything in hanji, except a key that the configuration binds with `global:` and each key that the person presses while the quick terminal has the keyboard, of which the spec `quick-terminal` tells. No key of the whole system shows the window of this spec. While the window is closed or minimised, no program in it gets a key.

#### Scenario: A bound key in another app

- **WHEN** another app is active, the quick terminal does not have the keyboard, and the user presses a key that the configuration of hanji binds without `global:`
- **THEN** the other app gets the key, no command of hanji runs, and the window of hanji does not come to the front

#### Scenario: A key with `global:` in another app

- **GIVEN** a window of hanji behind the window of another app that is active
- **WHEN** the user presses a key that the configuration binds with `global:`
- **THEN** the window of hanji stays behind that window, and the program of its tab gets no byte

#### Scenario: Other keys in another app

- **WHEN** another app is active, the quick terminal does not have the keyboard, and the user presses `a` and then Option-Space, which the configuration does not bind
- **THEN** no program in hanji gets a byte, and the window of hanji does not come to the front

#### Scenario: hanji is active without a window in view

- **WHEN** hanji is the active app, its window is closed or minimised, and the user types `ls` and Enter
- **THEN** no program gets a byte, also after the window is shown again

### Requirement: Hanji.app holds its four programs

The bundle `Hanji.app` holds the programs `hanji`, `hanji-app`, `hanji-holder` and `hanji-enclave` of the same build, and `hanji-app` holds the configuration that hanji ships. macOS starts `hanji`, which has the window, and `hanji` starts `hanji-app`. The app of this spec is these two programs together. When one of the two ends, the other ends within 1 s. The quick terminal has a second `hanji-app`, whose start and end are in the spec `quick-terminal`. It is of the same build as the `hanji` that runs: where a new build was put in place meanwhile, no `hanji-app` of it serves the quick terminal, which shows the text that the spec `quick-terminal` has for this. `hanji-enclave` reaches the Secure Enclave for the keys of the spec `remote`, and runs only while it answers a request. When it cannot be started or ends without an answer while a person sets up remote access, the app says `이 컴퓨터의 연결 설정을 만들지 못했어요. 다시 시도해 주세요`, and the person can start the setting up again.

#### Scenario: The programs are of one build

- **WHEN** each of the four programs of one bundle runs with `--version`
- **THEN** the four print the same version and the same commit

#### Scenario: The programs of an opened bundle

- **WHEN** the bundle is opened
- **THEN** `hanji` runs and has the window, and `hanji-app` runs as a child of `hanji`

#### Scenario: A new build is in place at the first press

- **GIVEN** `hanji` that runs with its window, whose quick terminal was not shown yet, and a new build that was put in the place of its bundle since
- **WHEN** the person presses a key of the quick terminal
- **THEN** the quick terminal shows `hanji가 업데이트됐어요. hanji를 종료하고 다시 열어 주세요`, the one `hanji-app` that runs then is that of the window, and the window shows its tabs as before

#### Scenario: The program that decides ends

- **WHEN** `hanji-app` is ended from outside while the window shows tabs whose agents work
- **THEN** the window closes and `hanji` ends within 1 s, and the agents work on in the holder

#### Scenario: The program of the window ends

- **WHEN** `hanji` is ended from outside while the window shows tabs whose agents work
- **THEN** `hanji-app` ends within 1 s, and the agents work on in the holder

#### Scenario: The keys are made through the program of the enclave

- **WHEN** a person sets up remote access on a computer with a Secure Enclave
- **THEN** `hanji-enclave` of the bundle was started, and it has ended when the app shows the result

#### Scenario: A signature is made through the program of the enclave

- **GIVEN** a computer on which remote access is set up and `hanji-enclave` does not run
- **WHEN** the computer answers a challenge of the relay with its device key, or its person approves another device
- **THEN** `hanji-enclave` of the bundle was started for that signature, and it has ended when the signature is sent

#### Scenario: The program of the enclave gives no answer

- **WHEN** a person sets up remote access on a computer with a Secure Enclave, and `hanji-enclave` cannot be started or crashes
- **THEN** the app says `이 컴퓨터의 연결 설정을 만들지 못했어요. 다시 시도해 주세요`
- **AND** when the person starts the setting up again and `hanji-enclave` answers, the keys are made

#### Scenario: The bundle is all that a computer has of hanji

- **WHEN** the bundle is opened on a Mac that has no other file of hanji
- **THEN** the window opens with the configuration that hanji ships in force

#### Scenario: The program that decides without the rest of the bundle

- **WHEN** `hanji-app` runs from a folder that holds no other file of the bundle, and the user has no configuration
- **THEN** the configuration that hanji ships is in force
