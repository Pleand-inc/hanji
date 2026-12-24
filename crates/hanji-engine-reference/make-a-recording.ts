import { spawn, spawnSync } from "node:child_process";
import { once } from "node:events";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { homedir, hostname, userInfo } from "node:os";
import { join } from "node:path";
import { setTimeout as pause } from "node:timers/promises";

import { plain } from "code-checks/values/kind";
import { type Place, placed } from "code-checks/values/places";
import { exitStatus } from "code-checks/values/processes";

const REPOSITORY = join(import.meta.dirname, "../..");
const RECORDER = join(REPOSITORY, "target/release/record");
const PLACE = "/private/tmp/hanji-recording";
const TERMINFO = "/Applications/Ghostty.app/Contents/Resources/terminfo";
const PATH_OF_THE_SYSTEM = "/usr/bin:/bin";

const RETURN = "\r";
const TAB = "\t";
const ESCAPE = "\u001B";
const DOWN = "\u001B[B";
const END_OF_A_SCREEN = "\f";
const control = (letter: string) =>
  String.fromCharCode(letter.charCodeAt(0) - 64);

const CHARACTERS = new Intl.Segmenter("ko", { granularity: "grapheme" });

const PAUSE_AFTER_A_CHARACTER = 60;
const PAUSE_AFTER_A_COMMAND = 700;
const PAUSE_BEFORE_THE_FIRST_KEY = 2_000;
const PAUSE_BETWEEN_TWO_LOOKS = 100;
const LENGTH_OF_A_REST = 4_000;
const LONGEST_WAIT_FOR_A_SCREEN = 240_000;
const LONGEST_WAIT_FOR_THE_END = 10_000;
const MOST_QUESTIONS_DECLINED_IN_A_ROW = 3;

const SIZES = [
  { columns: 80, rows: 24 },
  { columns: 120, rows: 40 },
  { columns: 200, rows: 50 },
];

const NAME_IN_ONE_FORM = "가격표.txt".normalize("NFC");
const NAME_IN_THE_OTHER_FORM = "주문서.txt".normalize("NFD");

const ITEMS = [
  ["Apple", "사과"],
  ["Barley", "보리"],
  ["Candle", "양초"],
  ["Drum", "북"],
  ["Eraser", "지우개"],
  ["Fern", "고사리"],
  ["Guitar", "기타"],
  ["Hammer", "망치"],
  ["Inkwell", "잉크병"],
  ["Jar", "항아리"],
  ["Kettle", "주전자"],
  ["Lantern", "등불"],
] as const;

type PlacedItem = { item: (typeof ITEMS)[number]; place: Place };

const sourceOf = ({ item: [name, korean], place }: PlacedItem) =>
  `
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ${name} {
    pub count: u32,
    pub price: u32,
}

impl ${name} {
    pub const LABEL: &'static str = "${korean}";

    pub fn total(&self) -> u32 {
        self.count.saturating_mul(self.price).saturating_add(${plain(place) * 25})
    }

    pub fn line(&self) -> String {
        format!("{:>4} x {:<8} = {:>9}", self.count, Self::LABEL, self.total())
    }
}
` as const;

const UNTIL_IT_RESTS = "until it rests";
const MARKS_OF_THE_INPUT = ["❯", "›"];
const LENGTH_OF_THE_END_OF_A_TEXT = 10;
const QUESTION = /Do you want to|Would you like to/;

type Renderer = "default" | "fullscreen";

const claudeCode = (renderer: Renderer) => () =>
  [
    "claude",
    "--setting-sources",
    "project",
    "--strict-mcp-config",
    "--no-chrome",
    "--permission-mode",
    "manual",
    "--tools",
    "Read,Edit",
    "--model",
    "sonnet",
    "--settings",
    JSON.stringify({ tui: renderer }),
  ] as const;

const codexCli = (folder: string) =>
  [
    "codex",
    "--no-alt-screen",
    "--no-daemon",
    "--sandbox",
    "read-only",
    "--ask-for-approval",
    "on-request",
    "--disable",
    "hooks",
    "--disable",
    "plugins",
    "--config",
    "check_for_update_on_startup=false",
    "--config",
    "notify=[]",
    "--config",
    `projects={"${folder}"={trust_level="untrusted"}}`,
  ] as const;

const TYPED_INTO_CLAUDE_CODE = [
  { shows: /❯ No, exit\s+Yes, I trust this folder/ },
  DOWN,
  { shows: /❯ Yes, I trust this folder/ },
  RETURN,
  UNTIL_IT_RESTS,
  {
    writes:
      "example.rs 를 읽고 구조체마다 두 문장씩 한국어로 설명하고, 이름과 뜻의 표와 짧은 Rust 예시 하나를 붙여 줘. 파일은 고치지 마.",
  },
  RETURN,
  UNTIL_IT_RESTS,
  {
    writes: "example.toml 의 name 을 새 가게로, open 을 false 로 고쳐 줘.",
  },
  RETURN,
  { shows: QUESTION },
  UNTIL_IT_RESTS,
  { writes: "/exit" },
  RETURN,
] as const;

const PROGRAMS = [
  {
    program: "zsh",
    name: "zsh",
    screen: "main",
    command: () => ["zsh"] as const,
    signsIn: false,
    version: /^zsh (?<release>\S+)/,
    typed: [
      "ls -G",
      RETURN,
      "cat ex",
      TAB,
      TAB,
      "t",
      TAB,
      RETURN,
      "cat 가",
      TAB,
      RETURN,
      "cat 주",
      TAB,
      RETURN,
      "cat ",
      TAB,
      TAB,
      TAB,
      TAB,
      control("C"),
      "ls -G orders/",
      TAB,
      TAB,
      RETURN,
      "cat example.rs",
      RETURN,
      "grep --color=always -n price example.rs",
      RETURN,
      "grep --color=always -rn 합계 .",
      RETURN,
      "ls -1G",
      RETURN,
      "exit",
      RETURN,
    ],
  },
  {
    program: "vim",
    name: "vim",
    screen: "alternate",
    command: () =>
      ["vim", "-u", "NONE", "-c", "syntax on", "example.rs"] as const,
    signsIn: false,
    version: /IMproved (?<release>\S+)[^]*?Included patches: 1-(?<patch>\d+)/,
    typed: [
      control("F"),
      control("F"),
      control("B"),
      control("D"),
      control("D"),
      control("U"),
      control("E"),
      control("E"),
      control("Y"),
      "jjjjwwwkk",
      ":set hlsearch",
      RETURN,
      "/total",
      RETURN,
      "nnnNN",
      "/주전자",
      RETURN,
      "G",
      control("B"),
      "gg",
      ":q!",
      RETURN,
    ],
  },
  {
    program: "Claude Code",
    name: "claude-code",
    screen: "main",
    command: claudeCode("default"),
    signsIn: true,
    version: /^(?<release>\S+) \(Claude Code\)/,
    typed: TYPED_INTO_CLAUDE_CODE,
  },
  {
    program: "Claude Code",
    name: "claude-code",
    screen: "alternate",
    command: claudeCode("fullscreen"),
    signsIn: true,
    version: /^(?<release>\S+) \(Claude Code\)/,
    typed: TYPED_INTO_CLAUDE_CODE,
  },
  {
    program: "Codex CLI",
    name: "codex-cli",
    screen: "main",
    command: codexCli,
    signsIn: true,
    version: /^codex-cli (?<release>\S+)/,
    typed: [
      { shows: /› 1\. Open restricted/ },
      RETURN,
      UNTIL_IT_RESTS,
      { shows: /›.Ask Codex to do anything/ },
      {
        writes:
          "Read example.rs and explain it in a long answer: two sentences on each struct, a table of the labels with their meaning in English, and one short example in Rust. Do not change a file.",
      },
      RETURN,
      UNTIL_IT_RESTS,
      { writes: "/quit" },
      RETURN,
    ],
  },
] as const;

const RECORDINGS = PROGRAMS.flatMap((recorded) =>
  SIZES.map((size) => ({
    ...recorded,
    ...size,
    file: `${recorded.name}-${recorded.screen}-${size.columns}x${size.rows}` as const,
  })),
);
type Recording = (typeof RECORDINGS)[number];
type Step = Recording["typed"][number];

interface Folders {
  ofTheFiles: string;
  ofTheProgram: string;
}

function putTheInventedFilesInto(folder: string) {
  mkdirSync(PLACE, { recursive: true });
  mkdirSync(folder);
  mkdirSync(join(folder, "orders"));
  const files = {
    ".zshrc": "PS1='%# '\nautoload -Uz compinit && compinit\n",
    "example.rs": placed(ITEMS).map(sourceOf).join("").trimStart(),
    "example.toml": '[shop]\nname = "가게"\nopen = true\n',
    [NAME_IN_ONE_FORM]: "사과 1,200\n보리 3,400\n합계 4,600\n",
    [NAME_IN_THE_OTHER_FORM]: "양초 2\n북 1\n합계 3\n",
    "orders/first.txt": "주전자 1\n합계 1\n",
    "orders/second.txt": "등불 4\n합계 4\n",
  };
  for (const [file, text] of Object.entries(files)) {
    writeFileSync(join(folder, file), text);
  }
  writeFileSync(join(folder, "count.sh"), "wc -l example.rs\n", {
    mode: 0o755,
  });
}

function environmentOf({ signsIn }: Recording, folders: Folders) {
  const terminal = {
    LANG: "en_US.UTF-8",
    TERM: "xterm-ghostty",
    TERMINFO,
    COLORTERM: "truecolor",
    TERM_PROGRAM: "ghostty",
  };
  return signsIn
    ? {
        ...terminal,
        HOME: homedir(),
        USER: userInfo().username,
        PATH: `${folders.ofTheProgram}:${PATH_OF_THE_SYSTEM}` as const,
      }
    : { ...terminal, HOME: folders.ofTheFiles, PATH: PATH_OF_THE_SYSTEM };
}

function versionOf({ command, version }: Recording, env: NodeJS.ProcessEnv) {
  const [program] = command(PLACE);
  const told = spawnSync(program, ["--version"], {
    env,
    encoding: "utf8",
  }).stdout;
  const { release, patch } = version.exec(told)?.groups ?? {};
  if (release === undefined) {
    throw new Error(`${program} did not tell its version`);
  }
  return patch === undefined ? release : (`${release}.${patch}` as const);
}

function keysOf(text: string) {
  return text.startsWith(ESCAPE)
    ? [text]
    : Array.from(CHARACTERS.segment(text), ({ segment }) => segment);
}

const withoutSpaces = (text: string) => text.replaceAll(/\s/g, "");

class Session {
  readonly #recorder;
  readonly #ended;
  #hasEnded = false;
  #unread = "";
  #screen = "";
  #lastChange = Date.now();
  readonly #names = new Set<string>();

  constructor(
    words: readonly string[],
    place: { cwd: string; env: NodeJS.ProcessEnv },
  ) {
    this.#recorder = spawn(RECORDER, words, {
      ...place,
      stdio: ["pipe", "pipe", "inherit"],
    });
    this.#ended = once(this.#recorder, "close").then(([code]) => {
      this.#hasEnded = true;
      return code === null ? "a signal" : plain(exitStatus.of(Number(code)));
    });
    this.#recorder.stdout.setEncoding("utf8");
    this.#recorder.stdout.on("data", (told: string) => {
      this.#hear(told);
    });
  }

  #hear(told: string) {
    const screens = (this.#unread + told).split(END_OF_A_SCREEN);
    this.#unread = screens.pop() ?? "";
    for (const screen of screens) {
      for (const name of namesIn(screen)) {
        this.#names.add(name);
      }
      this.#screen = screen;
      this.#lastChange = Date.now();
    }
  }

  async #until(what: string, holds: () => boolean) {
    const began = Date.now();
    while (!holds()) {
      if (this.#hasEnded || Date.now() - began > LONGEST_WAIT_FOR_A_SCREEN) {
        throw new Error(`the program did not get to ${what}:\n${this.#screen}`);
      }
      await pause(PAUSE_BETWEEN_TWO_LOOKS);
    }
  }

  async #rests() {
    this.#lastChange = Date.now();
    await this.#until(
      "a rest",
      () => Date.now() - this.#lastChange > LENGTH_OF_A_REST,
    );
  }

  async #type(text: string) {
    for (const key of keysOf(text)) {
      if (this.#hasEnded) {
        throw new Error("the program ended before its last key");
      }
      this.#recorder.stdin.write(key);
      await pause(key < " " ? PAUSE_AFTER_A_COMMAND : PAUSE_AFTER_A_CHARACTER);
    }
  }

  async #write(text: string) {
    const [first = "", ...rest] = keysOf(text);
    await this.#type(first);
    await this.#until(`a line that begins with ${first}`, () =>
      MARKS_OF_THE_INPUT.some((mark) =>
        withoutSpaces(this.#screen).includes(`${mark}${first}`),
      ),
    );
    await this.#type(rest.join(""));
    const end = withoutSpaces(text).slice(-LENGTH_OF_THE_END_OF_A_TEXT);
    await this.#until(`the text ${end}`, () =>
      withoutSpaces(this.#screen).includes(end),
    );
  }

  async #restsWithEachQuestionDeclined() {
    await this.#rests();
    for (let declined = 0; QUESTION.test(this.#screen); declined += 1) {
      if (declined === MOST_QUESTIONS_DECLINED_IN_A_ROW) {
        throw new Error(`a question stays:\n${this.#screen}`);
      }
      await this.#type(ESCAPE);
      await this.#rests();
    }
  }

  async take(step: Step) {
    if (typeof step === "object" && "writes" in step) {
      await this.#write(step.writes);
    } else if (typeof step === "object") {
      await this.#until(String(step.shows), () =>
        step.shows.test(this.#screen),
      );
    } else if (step === UNTIL_IT_RESTS) {
      await this.#restsWithEachQuestionDeclined();
    } else {
      await this.#type(step);
    }
  }

  async end() {
    await Promise.race([
      this.#ended,
      pause(LONGEST_WAIT_FOR_THE_END, undefined, { ref: false }),
    ]);
    this.#recorder.stdin.end();
    const told = await this.#ended;
    if (told !== 0) {
      throw new Error(`the recording ended with ${told}`);
    }
    return [...this.#names];
  }

  async stop() {
    this.#recorder.stdin.destroy();
    await this.#ended;
  }
}

async function record(recording: Recording, folders: Folders) {
  const { command, columns, rows, typed } = recording;
  const output = `${folders.ofTheFiles}.output` as const;
  const session = new Session(
    [String(columns), String(rows), output, ...command(folders.ofTheFiles)],
    { cwd: folders.ofTheFiles, env: environmentOf(recording, folders) },
  );
  try {
    await pause(PAUSE_BEFORE_THE_FIRST_KEY);
    for (const step of typed) {
      await session.take(step);
    }
    const names = await session.end();
    refuse([...names, ...namesIn(readFileSync(output, "utf8"))], output);
  } finally {
    await session.stop();
  }
  return output;
}

function namesIn(text: string) {
  const [computer = ""] = hostname().split(".");
  return [
    userInfo().username,
    computer,
    homedir(),
    String.raw`[\w.+-]+@[\w-]+\.\w+`,
  ].filter((name) => new RegExp(name, "i").test(text));
}

function refuse(names: readonly string[], output: string) {
  if (names.length > 0) {
    throw new Error(`${output} holds ${[...new Set(names)].join(", ")}`);
  }
}

function buildTheRecorder() {
  const built = spawnSync(
    "cargo",
    [
      "build",
      "--release",
      "--quiet",
      "-p",
      "hanji-engine-reference",
      "--bin",
      "record",
    ],
    { cwd: REPOSITORY, stdio: "inherit" },
  );
  if (built.status !== 0) {
    throw new Error("the recorder was not built");
  }
}

const [file, ofTheProgram = ""] = process.argv.slice(2);
const recording = RECORDINGS.find((known) => known.file === file);
if (recording === undefined) {
  const files = RECORDINGS.map((known) => known.file).join("\n");
  throw new Error(`give the name of one recording:\n${files}`);
}
if (recording.signsIn && ofTheProgram === "") {
  throw new Error(`give the folder that holds the program too`);
}
const folders = { ofTheFiles: join(PLACE, recording.file), ofTheProgram };
buildTheRecorder();
putTheInventedFilesInto(folders.ofTheFiles);
const version = versionOf(recording, environmentOf(recording, folders));
const output = await record(recording, folders);
const { program, screen, columns, rows } = recording;
const told = {
  program,
  version,
  screen,
  columns,
  rows,
  day: new Date().toLocaleDateString("sv-SE"),
};
writeFileSync(
  `${folders.ofTheFiles}.json`,
  `${JSON.stringify(told, null, 2)}\n`,
);
console.log(output);
