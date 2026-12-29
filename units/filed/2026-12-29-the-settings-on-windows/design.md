# Design: the settings on Windows

## Context

The settings are a part of the default configuration, which is written in Scheme and shipped inside `hanji-app`. The files are the same on each system but for one, which held the fonts of the system. On Windows `hanji-app` reads the configuration of the person in `%APPDATA%\hanji` (`hanji_system::places`), opens `init.scm` there and writes the guide for an agent there. The row `설정 파일` held its path as a text of macOS, and the operation `open-tab-in-configuration` held `~/.config/hanji` as a constant.

A look on a PC with Windows 11 showed the wrong path in the row, and a reading of the code then gave the other four faults that the proposal lists.

## The fault of the button for the agent

1. The reason. The spec `settings` says that the button opens a tab in the folder of the configuration, and the spec `windows` puts that folder at `%APPDATA%\hanji`.
2. The scenario. "The tab for the agent" of the delta of `windows`. Its test was written with the fix, so no run showed it failing. That the button failed is a reading: the constant names a folder that hanji does not make on Windows, and the holder refuses a tab in a folder that is not there.
3. The cause. `operations.rs` named the folder by itself, beside the module of the places that owns it. The tests let it through because the ones that ask for the tab compared the folder with the same constant on each system, and none of them opened the tab. The spec let it through because it names the folder of macOS in the requirement of the button and the one of Windows in another requirement.
4. The kind is a meeting: the folder that hanji reads and the folder of the tab are each right on macOS and are set in two places.
5. The proposition: a path of the configuration is set in one place, and everything else takes it from there.
6. The other places. A search of `crates/` and `configuration/` for `.config/hanji` found four outside the tests: the constant (broken), the row `설정 파일` (broken), the module of the places for macOS (the owner) and the value of a window example without one, which this unit adds. The texts of the help and of the guide name no folder. The `README.md` named the folder of macOS alone and names both now.

## Decisions

### The app gives the view the folder of the configuration and the path of the first file

`ConfigurationOnDisk` knows the folder that it reads. When it starts, it writes the name of that folder and the name of `init.scm` in it into the view, with the function that names every other folder (`named_from_the_home`). `open-tab-in-configuration` takes the folder from the view, and the row `설정 파일` takes the path. A new view of the window keeps both.

Reason: one place owns the path, and a folder that `%APPDATA%` moved is right without a rule of its own.

The parts get the path as `:first-file` and not the folder, because a part shows a path and opens the tab through the operation.

Rejected: a second constant for Windows. It would be wrong for a person whose `%APPDATA%` is moved, and it leaves two owners. Rejected: an operation that gives the path. A part is built from the view alone and calls no operation.

### A window example without the entry gets the path of macOS on each system

A window example is a picture of the window that is compared between computers, as its device is `이 컴퓨터` on each of them.

Reason: a drawing that changes with the system on which it was made cannot be compared.

### One file of the default configuration holds what differs between the systems

`system.scm` takes the place of the file of the fonts, once for macOS and once for Windows, and is shipped under one name. It gives four names: the font of Hangul, the font of a window without a setting, the sentence for refused notifications and whether there is an Option key. The rows of the settings are written once and use these names.

Reason: the files that differ stay few and short, and a row is not written twice.

Rejected: an entry of the view that names the system, with a condition in each row. A part of a person could then depend on the system, which nothing asks for.

### The row for the Option key is left out, and the option stays

Reason: the option says what the Option key of a Mac gives. On Windows a letter that AltGr gives reaches `hanji-app` as a text without Alt, and a key with Alt alone reaches it without a text, so neither choice changes what a key gives there. That is a reading of `typing.rs` of the window program and of `keys.rs`, and a test shows it for a letter with Alt. A file that a person takes from a Mac still loads.

### The row of the font names the font without a look at what is installed

Reason: the font of a window without a setting is chosen by the window program, which has Cascadia Mono on Windows 11 and takes Consolas where it is missing. The parts get no list of the fonts, and an entry of the view for this one line would cost more than the line is worth.

What it accepts: on a Windows without Cascadia Mono the row names a font that is not drawn.

### A short name of Windows stays another name, and the test of the panel has a home with long names

The test that chooses a folder in the panel passed in run 52399608060 and failed in run 52405313545 with the same code. In the failed run the list held the chosen folder with the long name of its path, and not from `~/`. The test sets the folder of the user below the folder for temporary files, which the computers of GitHub write with a short name (`RUNNER~1`). So the panel gave the long name in the failed run, and it gave the short one in the run that passed. That is a conclusion: no run printed the two paths. The test now writes the folder of the user with `GetLongPathName`, and it passed in run 52410149465.

Reason: Windows gives a person the folder of the user in long names. By a reading of the function that names a folder, two writings of one folder could be joined only by asking Windows for each folder, and what a person would gain is one line less in a menu.

Rejected: `std::fs::canonicalize` in the naming. It turns the letter of a drive of the network into the path of its share, and a person knows the folder by the letter.

### The catalogue describes the parts with the file of macOS on each system

The committed catalogue holds a target for each control of its examples, and the settings are one of them. With `system.scm` of Windows the example has one row less and another sentence, so three tests of the catalogue failed on Windows in run 52410149465. The tests of the catalogue now put the file of macOS into the default configuration, whatever computer they run on. The rows of Windows have tests of their own, which name its file.

Rejected: a second catalogue for Windows. It would repeat each part for the difference of one row.

## The questions of the design levels

| Level | Question | Answer | Check |
| --- | --- | --- | --- |
| Architecture | Who owns the path of the configuration? | The module of the places. The view carries what it says | `windows`: "The tab for the agent", "A folder outside the folder of the user" |
| Architecture | What is compatible? | The view has one more name. A part of a person that does not read it is built as before. A file of a person still sets `:option-key` | `lisp`: "The path of the first file", `windows`: "A file sets the option" |
| Code | Does success also hold on the combined path? | One test presses a key with the three programs and reads the prompt of the tab that opened, and one reads the path that a command got from the view | `windows`: "The tab for the agent", "A folder outside the folder of the user" |
| UI | Does each choice of the screen do something? | The row `Option 키` is gone on Windows. The row `배경의 진하기` still changes nothing there, and a later unit gives the window of Windows its background | `windows`: "The rows on Windows" |
| Content | Does a thing of another product have the name that its own screens give it? | `Windows 설정의 알림` names the settings of Windows and their page `알림` | `windows`: "Windows does not allow the notifications" |

## Risks

- On Windows the row `알림` says how to turn notifications on only while Windows tells hanji that they are off, which it does not before the first notification of hanji was shown.

## Not verified

| What is not known | What shows it |
| --- | --- |
| How the rows look on a PC with Windows 11 | A look with the programs of `develop` |
| That Claude Code starts in the folder of the configuration on Windows, and that it asks there whether the folder is trusted | The same look. The tests run `cmd.exe` in the tab |

## Domains read

`domains/lisp/hanji.md` of Home for the files of the configuration.

## Scenario review

One run searched the five requirements that the delta adds, with 7 scenarios, and in the three that it modifies the sentences and the rows that the unit wrote, with 2 new scenarios. It returned 21 clauses, 8 of them not shown in whole or in part, and 5 behaviors.

Ended: 2026-12-29T00:08:48Z

Cut:

- Split: one requirement on the settings of Windows became five, one for each row that differs and one for the folder of the tab for the settings.
- Written: "The path of the first file" for the entry that the unit adds to the view.
- Written: "A short name of Windows" for the clause that the unit adds to the names of folders.
- Written: "A file sets the option" for the sentence that a file may still set `:option-key`.

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| The path is that of a file that is there or not, in part: one that is there | | "The path of the first file" names both |
| `:first-file` is written in another way than the row on Windows | The proposal: "The view of the parts gets that path". The requirement on the row now says that both hold the same text | "The folder that Windows gives a user", "A folder outside the folder of the user" |
| The value of an example without the entry is the same on each system | | "Each name that the view leaves out" names macOS and Windows |
| A short name stays another name where a folder was chosen for a command | | "A short name of Windows" chooses it in the panel |
| hanji reads the configuration from the folder of the tab, and writes the guide into it | | "The tab for the agent" names the `hanjirc` that binds its key, and the two files of the guide |
| The row shows the sentence of macOS beside the one of Windows | The requirement now says "and not the sentence that names the settings of macOS" | "Windows does not allow the notifications" |
| The sentence stays while the option is off or Windows allows the notifications | The spec `attention` says it for macOS. The requirement now says it for Windows | "The option is off, or Windows allows the notifications" |
| The row of the font shows nothing while the default configuration is in force beside a file with a family | The proposal names the font "while none is set". The requirement speaks of the configuration in force now, and no more of a file | "The default configuration is in force beside a file with a family" |
| The option `:option-key` changes what a key with Alt gives on Windows | The proposal says now that it changes nothing, as before this unit | "A letter with Alt under each value of the option" |

Reworded after the search:

- What the buttons `열기` of the two rows run is said in the specs `settings` and `components`, and no more in the requirements of this delta.

Asked: none

Dropped:

- A value of `:option-key` that was chosen in the settings before this unit stays in force without a row. The sentence "A file may set `:option-key` on Windows as on macOS" allows it, `settings.scm` is such a file, and no version of hanji for Windows was released before this unit.
- The help of two functions and the `README.md` have no requirement. They are texts that say what the other requirements hold.

Not searched: what the review added.
