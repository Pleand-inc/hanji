# The keys are shown

## Why

A person who uses hanji cannot find out from the window which keys it has.

- The question before a tab closes is answered by Command with Return and by Escape alone. Return does nothing, and nothing on the screen says so.
- The menu bar holds no command for tabs. That there are keys for a new tab, for the tab before and after, for the drawer and for the name of a tab stands in a file only.
- With many agents, no key goes to the one that waits for an answer. The person reads the marks of the list and clicks the row.
- On macOS the menu bar stays when the window is closed. `설정…` can be chosen there, and nothing is seen to happen.

## What changes

- Each button of a question shows its key behind its title: `닫기 ⌘↩` and `취소 esc`, and on Windows `닫기 Ctrl+Shift+Enter` and `취소 Esc`.
- A menu `탭` stands beside `hanji` in the menu bar, and on Windows in the menu of the window. It holds the commands for tabs, each with the key that the configuration in force binds to it.
- `cmd+shift+u` shows the next tab that waits for the person, failed or has finished. The menu holds it as `확인할 다음 탭`.
- An item that puts something into the window, such as `새 탭` or `설정…`, first shows a window again that was closed.

## What stays

- The keys that answer a question, and that no other key does.
- Each key of the default configuration, and what a person bound or defined. The menu follows them.
- What the items of the other menus do while the window can be seen.

## Limits

- A menu shows no key such as F5 or an arrow. The key works, and the item stands without it.
- The keys that show a tab by its place and move a tab are not in the menu.
- When no other tab asks for the person, `cmd+shift+u` does nothing and says nothing, like the other keys for tabs that find none.

## Capabilities

- `window`: the buttons of a question name their keys, the menu `탭`, which key an item shows, and what an item does without a window.
- `tabs`: the command `select-tab-to-check` and its key.
- `windows`: the menu of the window holds `탭` too.
