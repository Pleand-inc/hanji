# A function runs when an agent waits or is done

## Why

A person with several agents presses a key or a row each time an agent waits for a permission or has ended its work. What they do then is often the same, such as showing that tab or opening its drawer. Emacs runs such a thing by itself, with functions that are added to a hook. hanji runs Lisp for a key, a click and an expression alone, so a person can write the command and still has to press for it.

## What changes

- `init.scm` may say which function runs when a tab begins to ask for the person:

  ```scheme
  (add-hook :tab-blocked (lambda (id) (select-tab id)))
  (add-hook :tab-done (lambda (id) (open-drawer id)))
  ```

- There are three moments, one for each status with which a tab asks: `:tab-blocked` when its agent waits for an answer, a permission or a sign-in, `:tab-done` when it has ended its work, and `:tab-error` when it reports an error. Any other word is an error when the file is read. The function gets the number of the tab, with which `(view)` gives its name, its folder and whether it is shown.
- The moment is the change to one of these statuses. It comes also for the tab that is shown, and also where the notifications are turned off.
- A function never takes the window from under the hands of the person. In a window in front it waits while they type, press or scroll, for up to a minute while a line stands there that they began and did not send, while something such as the command palette or a menu is open, and while the tab that they see waits for an answer itself. When three agents wait for an answer at once, the window shows the first, and the next after the person answered. Where the person begins to type while a function runs, or the tab that they see begins to wait for an answer, that tab, the place of the keyboard and the window stay.
- A key that the person presses within a second after a function showed another tab brings their own tab back and goes there.
- When the tab does not ask any more by the time its function can start, the function does not run.
- Several functions may be added to one moment. They run one after the other, in the order in which the files add them. A saved file takes the place of what it held before, its functions too.
- A function that fails shows a notice with the word of its moment, the file and the line. The others run, and it runs again at the next moment.

## What stays

- hanji adds no function by itself. Without `add-hook` nothing runs that no person pressed for.
- A function of a moment runs within the limits of a command, and may call what a command may call, but for the functions that need a person, which the next section names.
- It brings no window in front of another app. The tab and the drawer that it showed are there when the person comes back.
- It adds nothing to a line that the person began in a drawer less than a minute ago.

## Limits

- A function of a moment gives an agent no text: `(send-text id :agent …)` and `(paste)` are refused when it calls them. An agent that waits for a permission would otherwise get an answer that no person gave. Text for the drawer is sent.
- It opens nothing in which a person types or chooses, such as the command palette, the settings, a menu or a question, because nobody pressed for it and the next key would go there. These calls are refused. `(toggle-quick-terminal)` is refused too, because the person may be typing there.
- There is no moment for a tab that opens, closes or begins to work, and none for the look of the system.
- What a tab asked for already when hanji started, when the configuration was read again or when the window changed to another computer starts no function. A function that was just written runs when a tab asks the next time.
- When three agents are done at once, a function that shows the tab shows each of them and stays at the last. The others keep their mark in the list.
- Nothing shows that a function waits.
- The notice of a function leaves after 6 seconds or when another notice comes, as each notice of something that happened does, also while nobody is at the window. The log keeps what failed.
- Text for the drawer is added to a line that was left there for a minute or longer.
- A tab whose programs still run is not closed by a function, and a notice says so.
- There is no form that takes one function out. The line in the file is taken out.
- The functions run for the tabs of the window, and not for the quick terminal.

## Capabilities

- `events`, new: the moments, when a function runs and when it does not, where a key goes right after it, and what a function may not do.
- `lisp`: `add-hook` among the functions of loading, and the reasons `no-person` and `person-busy` of a refusal.
