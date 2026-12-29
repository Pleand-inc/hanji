# The settings on Windows

## Why

The settings of hanji open on Windows with the same rows and the same words as on macOS, and five of them are wrong there:

- The button `열기` of the row `에이전트에게 맡기기` asks for a tab in `~/.config/hanji`. On Windows hanji reads its configuration in `%APPDATA%\hanji` and writes the guide for the agent there, so the folder of the tab is not there and no agent opens.
- The row `설정 파일` shows `~/.config/hanji/init.scm`, while its button opens the file in `%APPDATA%\hanji`.
- The row `Option 키` offers a choice for a key that a keyboard of Windows does not have.
- When Windows does not allow notifications, the row `알림` sends the person to `시스템 설정`, which is the name of the settings of macOS.
- The row `글꼴` shows no font while the person set none, because the default configuration on Windows describes no family.

## What Changes

- **The tab for an agent opens in the folder of the configuration that hanji reads**, on each system, also where `%APPDATA%` names a folder outside the folder of the user.
- **The row `설정 파일` shows the path of the file that its button opens.** The view of the parts gets that path as `:first-file`, so a part that a person wrote can show it too.
- **On Windows the settings have no row `Option 키`.** A file may still set the option, which changes nothing on Windows of what a key gives, as before.
- **The row `알림` names the settings of the system**: `Windows 설정의 알림에서 hanji를 켜 주세요` on Windows, and the sentence of before on macOS.
- **The row `글꼴` names the font that the text is in while the configuration in force sets none**: Cascadia Mono on Windows.
- One file of the default configuration, `system.scm`, holds what differs between the systems. The help of two functions and the `README.md` no longer name macOS or its folder alone.
- The spec says that a folder that is written with a short name of Windows, such as `C:\Users\PERSON~1`, keeps a name of its own.

## What it costs

- The table of the view has one more name. A window example whose written view leaves the name out gets the path of macOS for it, on each system, so that an example is drawn the same everywhere.

## What stays out

- The row `배경의 진하기`. Its choice is saved on Windows and changes nothing in the window, because the window of Windows is drawn without a see-through background. That is a later unit.
- On a Windows without Cascadia Mono the text is in Consolas, and the row `글꼴` names Cascadia Mono all the same.
- The menu bar with its items for the file and for the agent, which the window program of Windows does not show yet.
- An agent that runs in a distribution of WSL. It gets the folder of Windows, and the guide in it names the program with a path of Windows.
- Two paths of one folder, one with a short and one with a long name, become no single name.

## Capabilities

### Modified Capabilities

- `lisp`
- `windows`

## Impact

- `configuration/`: `system.scm` and `windows/system.scm` in the place of the two files of the fonts, and the rows of the settings.
- `crates/hanji-configuration`: the view with the folder of the configuration and the path of the first file, and the written view of a window example.
- `crates/hanji-app`: the places of the configuration are given to the view.
- No code of `hanji-holder`, of the window programs or of Swift changes.
