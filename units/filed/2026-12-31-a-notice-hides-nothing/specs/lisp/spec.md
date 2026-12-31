## MODIFIED Requirements

### Requirement: A failure is shown in one sentence with its place

The app shows a failure as a notice, without the Lisp. The notice gives a sentence in Korean. For a failure that is an error of a kind, the file, the line and the column follow, and then what is wrong there in words for a person. What the error says beyond that, such as the nearest name or the text that was given to `error`, stands in the log.

| Failure | Sentence |
| --- | --- |
| At the start, when the copy is in force | 설정을 적용하지 못했어요. 마지막으로 적용된 설정을 써요 |
| At the start, when the default configuration is in force | 설정을 적용하지 못했어요. 기본 설정을 써요 |
| At a reload | 설정을 적용하지 못했어요. 앞의 설정을 그대로 써요 |
| A part of the user's configuration | 화면의 한 부분을 그리지 못했어요. 그 부분은 기본 모양으로 보여요 |
| A part of the default configuration | 화면의 한 부분을 그리지 못했어요. 그 부분은 비어 있어요 |
| A command | 명령을 끝내지 못했어요 |
| A refused command | 명령이 거절됐어요 |
| More commands than can wait | 앞의 명령이 끝나지 않았어요. 잠시 뒤에 다시 눌러 주세요 |
| A command that waited and is gone after a reload | 설정이 바뀌어서 명령을 실행하지 못했어요 |
| A command that ended because the window changed to another computer | 창이 다른 컴퓨터로 바뀌어서 명령을 멈췄어요: `<command>` |

The words for the kind of an error are these:

| Kind | Words |
| --- | --- |
| `read` | 쓰는 법에 맞지 않아요 |
| `file` | 파일을 읽지 못했어요 |
| `unknown-name` | 모르는 이름이에요 |
| `not-yet-defined` | 아직 정의하지 않은 이름이에요 |
| `duplicate` | 같은 이름을 두 번 정했어요 |
| `arguments` | 값의 개수가 맞지 않아요 |
| `type` | 값의 종류가 맞지 않아요 |
| `value` | 쓸 수 없는 값이에요 |
| `number` | 계산할 수 없는 수예요 |
| `not-allowed-here` | 여기에서는 쓸 수 없어요 |
| `raised` | 설정이 스스로 멈췄어요 |
| `limit-steps` | 계산이 너무 길어요 |
| `limit-depth` | 너무 깊이 겹쳤어요 |
| `limit-memory` | 메모리를 너무 많이 썼어요 |
| `limit-waiting` | 답을 너무 오래 기다렸어요 |
| `internal` | hanji 안에서 문제가 생겼어요 |

#### Scenario: Each kind of an error

- **WHEN** a configuration or a command fails with an error of each kind of the table
- **THEN** the notice ends with the place of the error and the words that stand beside its kind, and holds no word of the first column

#### Scenario: What an error says beyond its kind

- **WHEN** a saved `init.scm` holds `(opne-tab)`, and in another case a command calls `(error "no tab" 3)`
- **THEN** the notices end with `모르는 이름이에요` and `설정이 스스로 멈췄어요`, and the log holds `open-tab` and `no tab`

#### Scenario: A failure without a kind

- **WHEN** a command is refused, or more commands are asked for than can wait
- **THEN** the notice gives its sentence, and names no file and no line

#### Scenario: A reload fails

- **WHEN** a saved `init.scm` has an unknown name on line 12, column 5
- **THEN** the notice is `설정을 적용하지 못했어요. 앞의 설정을 그대로 써요. init.scm:12:5 모르는 이름이에요`, and the letters that the user types go on to the terminal

#### Scenario: Each failure of the table

- **WHEN** each failure of the table happens
- **THEN** the notice starts with the sentence that stands beside it

#### Scenario: The files and the copy do not work

- **WHEN** the files are broken at the start of the app, and the copy does not work either
- **THEN** the notice starts with `설정을 적용하지 못했어요. 기본 설정을 써요`

#### Scenario: The place of each other error

- **WHEN** a configuration fails at the start, a part fails or a command fails, each by an error on line 12, column 5 of `list.scm`
- **THEN** the notice holds `list.scm:12:5` and the words for the kind of the error after its sentence

#### Scenario: No Lisp can draw

- **WHEN** a test build of the app holds a default part `:window` that fails
- **THEN** a notice of the failure is shown, and no evaluation runs for it

### Requirement: The notice of a configuration stays until it is put right or pressed away

The notice of a configuration or of a part stays until a configuration comes into force or the user clicks the notice. The notice of a configuration takes the place of that of an earlier one that failed, which does not come back. The notice of a command leaves by itself, as the spec `window` says.

#### Scenario: The user presses the notice away

- **WHEN** the notice of a failed reload is shown, and the user clicks it
- **THEN** the notice is gone, what lay below it can be read, and the next failure shows a notice again

#### Scenario: Time passes

- **WHEN** a reload failed, a command failed after it, and a minute passes
- **THEN** the notice of the command is gone, and that of the reload is shown

#### Scenario: A part failed

- **WHEN** a part of the user failed, a minute passes, and a configuration then comes into force
- **THEN** the notice of the part is shown for that minute and is gone after it

#### Scenario: One failing configuration after another

- **WHEN** an agent saves `init.scm` ten times with another error each time, and the user then clicks the notice
- **THEN** the notice gave the place of the tenth error, and after the click no notice of the other nine appears
