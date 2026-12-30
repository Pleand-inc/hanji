# The quick terminal as a service of macOS

## Why

On Windows one key shows the quick terminal from every app. On a Mac it does so in the windows of hanji alone: the call of macOS that takes a key from other apps reaches a program through a pointer, and the code of hanji holds no such call. A person on a Mac who is in another app has to go to hanji first, and that is the step that the quick terminal takes away.

macOS has a place where an app offers something to the other apps and a person gives it a key: the services. Nothing of it needs a pointer or a permission.

## What Changes

- **`Hanji.app` offers macOS a service, `hanji 빠른 터미널 열기`.** The person gives it a key in the settings of macOS, under `키보드 단축키`, `서비스` and `일반`. The key shows the quick terminal from other apps and hides it, and the app in front stays the active one. The service can be chosen in the menu `서비스` of an app too.
- **The bundle holds a fifth program, `hanji-service`.** macOS brings the app of a service to the front, and hanji must not come to the front. So a small program without a window offers the service and tells `hanji` of each press.
- **hanji takes the same key while it is the active app or the quick terminal has the keyboard**, so that the second press hides the quick terminal.
- **A key with `global:` is told on a Mac** in a notice that says where the key is set, until the service has a key. The notice of before said that the key cannot open the quick terminal and asked for another key, and no other key could.

## What it costs

- One more program in the bundle. It runs from the first press until hanji ends, with about 7 MB of memory.
- On a Mac the key stands in the settings of macOS and not in the files of hanji. A file that is used on both systems needs its line with `global:` for Windows.
- An app without the menu `서비스` keeps the key. A key whose only modifier is Option does not reach a service from every app.
- hanji cannot tell when another app uses the same key.
- While hanji does not run, the key does nothing, and no app gets it, because macOS calls the service all the same.

## What stays out

- A key that hanji sets by itself, and a row for it in the settings of hanji.
- A change on Windows.
- A start of hanji by the key.
- The services of macOS that act on a selected text.
