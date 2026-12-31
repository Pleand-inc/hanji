## MODIFIED Requirements

### Requirement: The lines that were left out are told in one notice

While the configuration in force left lines out, a notice gives the sentence `설정의 <n>줄을 빼고 적용했어요` with their count, lines of a look included, and then the place of the first of them, the words of the spec `lisp` for its kind and, where the fault gives one, `비슷한 이름: ` with the nearest name. The first is the one that is read first: the file of lines from its first line on, with the lines of the look at the `look` line. A file that is applied in no line counts as one line. The notice stays until a configuration comes into force or the person clicks it, as the notice of a configuration of the spec `lisp` does, and a configuration that leaves no line out shows none.

#### Scenario: One line was left out

- **WHEN** line 2 of the file of lines is `set color-background-show #d2e3ff`, and each other line is applied
- **THEN** the notice is `설정의 1줄을 빼고 적용했어요. hanjirc:2:5 모르는 이름이에요. 비슷한 이름: color-background-shown`

#### Scenario: Lines of the file and of the look were left out

- **WHEN** line 1 of the file of lines is `look paper`, line 3 of `looks/paper` and lines 4 and 6 of the file of lines have a fault
- **THEN** the notice holds `설정의 3줄을 빼고 적용했어요` and the place `looks/paper:3` with its column

#### Scenario: A line before the look was left out

- **WHEN** line 1 of the file of lines has a fault, line 2 is `look paper`, and line 3 of `looks/paper` has a fault
- **THEN** the notice holds `설정의 2줄을 빼고 적용했어요` and the place `hanjirc:1` with its column

#### Scenario: The file is put right

- **WHEN** the notice of a line that was left out is shown, and the person saves the file of lines with that line corrected
- **THEN** the configuration comes into force, and the notice goes away

#### Scenario: Time passes

- **WHEN** the notice of a line that was left out is shown, and a minute passes without a change of a file and without a click
- **THEN** the notice is still shown

#### Scenario: The person clicks the notice

- **WHEN** the notice of a line that was left out is shown, and the person clicks it
- **THEN** the notice is gone, and the lines that were applied stay in force

#### Scenario: A file that is applied in no line

- **WHEN** the file of lines holds bytes that are no UTF-8, or it names the look `paper` and that look holds such bytes
- **THEN** the notice holds `설정의 1줄을 빼고 적용했어요`, `쓰는 법에 맞지 않아요`, and `hanjirc` for the first or `looks/paper` for the second

#### Scenario: A fault without a nearest name

- **WHEN** the one fault of `hanjirc` is the value `wide` for `font-size` on line 1, column 15
- **THEN** the notice is `설정의 1줄을 빼고 적용했어요. hanjirc:1:15 쓸 수 없는 값이에요`
