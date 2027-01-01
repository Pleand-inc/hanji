# A command is found by its name

## Why

The default configuration has 31 commands, and the menus hold 11 of them. A command without a menu item and without a key, such as the one that shows the quick terminal, is found only by reading the files of the default configuration, and a command that a person wrote runs only by a key or a click that they also wrote. Emacs runs each command by its name with `M-x`, and Ghostty and Windows Terminal have a command palette for the same.

## What changes

- `cmd+shift+p` opens the command palette: a field over a list of commands. On Windows the keys are Ctrl, Shift and P, as in Windows Terminal. The item `명령 찾기` of the menu `보기` opens it too.
- Typing a part of a title or of a name leaves the commands that hold it. Korean is found while a syllable is still being written, and spaces and hyphens do not count.
- The arrows choose, and Return or a click runs the chosen command. The palette closes before the command runs.
- Escape, the same key again and a press beside the palette close it.
- `define-command` takes a title for a person: `(define-command 'review :title "리뷰 탭 열기" (lambda () ...))`.
- A command that a person wrote is in the list with its title, or with its name when it has none. One that takes the place of a default command without a title is there only when it has a title, because those are steps of other commands.
- The palette is the part `:command-palette`, so a person can write it anew, as they can the find bar. `(open-command-palette)` opens it from a command.

## What stays

- Every key, every menu item and every command of a configuration that exists does what it did. A `define-command` without a title stays right.
- The terminals go on under the palette, and a program that works there is not stopped.
- Only the files of the configuration are read as Lisp. The field of the palette holds a text that is compared with titles and names, and nothing that is typed there is evaluated.

## Limits

- A command that needs a value is not in the list, because the palette asks for none.
- What the app does by itself is no command of the configuration, so 찾기, 복사, 붙여넣기, 컴퓨터 선택 and 글자 크기 되돌리기 are not in the list. They stay in the menus.
- 글자 크게 and 글자 작게 of the list keep the size in the settings, as `+` and `−` there do. The menu items with `⌘=` and `⌘−` change it until hanji ends. So the rows of the list show no key.
- The commands stand in the order of their definitions. Those that were run last do not come first.
- The initial consonants of several syllables, such as `ㅅㅌ` for 새 탭, find nothing.
- The palette is not there in the quick terminal, where nearly every command is refused, and not in the first start.

## Capabilities

- `command-palette`, new: how it opens and closes, what it lists, how a text finds a command, and what runs.
- `lisp`: the title of a command, the part `:command-palette` with its table, and `open-command-palette`.
- `tabs`: the default key.
- `window`: the place of the palette among those that take a key, and its menu item, which brings a closed window back.
- `components`, `design-tokens`, `catalog`: the look of the palette.
