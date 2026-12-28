import { spawnSync } from "node:child_process";

const throughTheLoginShell =
  'exec "${SHELL:-/bin/sh}" -l -i -c \'exec "$0" "$@"\' "$0" "$@"';
const temporaryFolder = process.env["RUNNER_TEMP"] ?? "C:\\";
const words = ["one", "two words", 'a "quote"', "$HOME", "back\\slash", "it's", ""];

const trials = [
  {
    name: "exec splits the arguments",
    folder: temporaryFolder,
    words: ["--exec", "/bin/sh", "-c", 'printf "[%s]" "$0" "$@"', ...words],
  },
  {
    name: "what a program of exec has",
    folder: temporaryFolder,
    words: [
      "--exec",
      "/bin/sh",
      "-c",
      'echo "shell=$SHELL home=$HOME user=$USER term=$TERM colorterm=$COLORTERM program=$TERM_PROGRAM"; pwd; echo "$PATH"',
    ],
  },
  {
    name: "a profile that adds a folder",
    folder: temporaryFolder,
    words: [
      "--exec",
      "/bin/sh",
      "-c",
      'mkdir -p "$HOME/only" && printf \'#!/bin/sh\\nprintf "[%%s]" from-the-profile "$@"\\n\' > "$HOME/only/only-here" && chmod +x "$HOME/only/only-here" && echo \'PATH="$HOME/only:$PATH"\' >> "$HOME/.profile" && cat "$HOME/.profile" "$HOME/only/only-here"',
    ],
  },
  {
    name: "exec does not read the profile",
    folder: temporaryFolder,
    words: ["--exec", "/bin/sh", "-c", 'exec "$0" "$@"', "only-here", ...words],
  },
  {
    name: "through the login shell",
    folder: temporaryFolder,
    words: ["--exec", "/bin/sh", "-c", throughTheLoginShell, "only-here", ...words],
  },
  {
    name: "a program that is missing",
    folder: temporaryFolder,
    words: ["--exec", "/bin/sh", "-c", throughTheLoginShell, "no-such-program", "x"],
  },
  {
    name: "the status of a program",
    folder: temporaryFolder,
    words: ["--exec", "/bin/sh", "-c", throughTheLoginShell, "sh", "-c", "exit 7"],
  },
  {
    name: "the folder of the process",
    folder: temporaryFolder,
    words: ["--exec", "/bin/pwd"],
  },
  {
    name: "a named folder of windows",
    folder: "C:\\",
    words: ["--cd", temporaryFolder, "--exec", "/bin/pwd"],
  },
  {
    name: "a named folder of the share",
    folder: "C:\\",
    words: ["--cd", "\\\\wsl.localhost\\trial\\etc", "--exec", "/bin/pwd"],
  },
  {
    name: "the process in a folder of the share",
    folder: "\\\\wsl.localhost\\trial\\etc",
    words: ["--exec", "/bin/pwd"],
  },
  {
    name: "the shell line without exec",
    folder: temporaryFolder,
    words: ["--shell-type", "login", "--", "only-here", "one", "two words"],
  },
];

for (const trial of trials) {
  const start = Date.now();
  const outcome = spawnSync("wsl.exe", trial.words, {
    cwd: trial.folder,
    encoding: "utf8",
    env: {
      ...process.env,
      COLORTERM: "truecolor",
      TERM_PROGRAM: "hanji",
      WSLENV: "COLORTERM:TERM_PROGRAM",
    },
    stdio: ["ignore", "pipe", "pipe"],
    timeout: 120_000,
  });
  console.log(
    JSON.stringify(
      {
        name: trial.name,
        status: outcome.status,
        signal: outcome.signal,
        failure: outcome.error?.message,
        milliseconds: Date.now() - start,
        output: outcome.stdout,
        errors: outcome.stderr,
      },
      undefined,
      2,
    ),
  );
}
