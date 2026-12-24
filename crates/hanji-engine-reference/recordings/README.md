# The recordings

A recording is the output of a program, byte for byte, with a file beside it that tells what it is. The comparison, the measurement of the speed and the measurement of the memory read every recording of this folder.

## The two files

`<name>.output` holds the bytes. `<name>.json` has this form, with no other key:

```json
{
  "program": "zsh",
  "version": "5.9",
  "screen": "main",
  "columns": 80,
  "rows": 24,
  "day": "2026-12-22"
}
```

`program` is `Claude Code`, `Codex CLI`, `zsh` or `vim`. `screen` is `main` or `alternate`, the screen that the program draws on.

## What is recorded

| Program | Screen | What it shows |
| --- | --- | --- |
| Claude Code | `main` | A long answer, a diff, a question for a permission, Korean text |
| Claude Code with its fullscreen renderer | `alternate` | The same |
| Codex CLI | `main` | A long answer |
| zsh | `main` | Completion, a colored `ls` and `grep`, file names in Korean in both forms |
| vim | `alternate` | A source file, scrolling, a search |

The sizes are 80 by 24, 120 by 40 and 200 by 50. Claude Code with its fullscreen renderer is recorded at 80 by 24 alone. The measurement of the memory needs those of the main screen at 200 by 50.

## How one is made

`../make-a-recording.ts` makes it on a Mac with Ghostty installed, whose description of the terminal it reads. This command, run at the root of the repository, makes one. Without a name it prints the names.

```sh
node crates/hanji-engine-reference/make-a-recording.ts zsh-main-80x24
```

It writes invented files into the new folder `/private/tmp/hanji-recording/zsh-main-80x24`, starts the program there, gives it the keys, and leaves the two files of the recording beside that folder. It stops when that folder exists.

The program runs under `record`, a program of this crate, in a pseudo-terminal of the size. `record` keeps the bytes as they come and gives them to the engine of hanji, whose replies go back to the program. So a query of the program gets the answer that it gets in hanji. The recordings of zsh and vim of 2026-12-22 were made under `script`, where nothing answers. The one query in them is the `CSI ? u` of vim.

The script refuses a recording that holds the name of the account, the first part of the name of the computer, the path of the home folder or an address of mail, in its bytes or on a screen that it gave. Delete a refused recording. Read the text of the others with `less` before you move both files into this folder, since the script does not search for other names. Do not edit the bytes.

## What is different for Claude Code and Codex CLI

They run with the account of the person who makes the recording, and each recording uses what that account may use. Give the folder that holds the program as a second word:

```sh
node crates/hanji-engine-reference/make-a-recording.ts claude-code-main-80x24 /opt/homebrew/bin
node crates/hanji-engine-reference/make-a-recording.ts codex-cli-main-80x24 /opt/homebrew/bin
```

- The program gets the home folder and the name of the account, by which it finds its sign-in, and no other variable of the shell that started the script.
- The script opens the new folder: it says to Claude Code that the folder is trusted, and to Codex CLI that it is opened restricted.
- It waits until the screen rests before it goes on, and it declines a question for a permission.
- It writes a request only when the input line shows the first character of it. On another screen of these programs a letter is a command: in the list of the tasks of Codex CLI, `p` pins a task of the account and `a` asks whether to archive one.
- Claude Code reads the settings of the project alone, and gets its renderer by the setting `tui`, which is `default` or `fullscreen`.
- Each program keeps the session of a recording among the sessions of the account. The recording ends with the identifier of that session.

A new version of one of them can ask something else. The script then stops with the last screen, and its steps are the lists `typed` in it.
