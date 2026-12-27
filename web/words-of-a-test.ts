export const COMMANDS_OF_THE_PAGE = [
  "git clone --recursive https://github.com/Pleand-inc/hanji.git",
  "cd hanji",
  "pnpm install",
  "pnpm run bundle --make-certificate",
  "pnpm run bundle",
];

export const TITLE_OF_THE_PAGE = "hanji: a terminal for coding agents on macOS";

export const ADDRESS_OF_THE_SOURCE = "https://github.com/Pleand-inc/hanji";

export const NAME_OF_THE_WINDOW =
  "The window of hanji. The list at the left has five tabs: Login is working, Payment needs permission, Settlement is done, Deployment is idle, and Documents has ended. The terminal at the right is empty";

export const WORDS_OF_THE_PAGE = [
  "hanji",
  "GitHub",
  "A macOS terminal that runs several coding agents and shows which ones wait for you",
  "See how to get hanji",
  "The agent in the tab marked ◆ is waiting for you. The window of hanji is in Korean. The names in this drawing are examples, and its terminal is left empty.",
  "What hanji does",
  "One tab for each agent",
  "Each tab runs one coding agent, and the list at the left marks each tab with the status that its agent reported.",
  "A shell under the agent",
  "Press ⌘J to open a drawer under the agent and run shell commands without leaving the tab.",
  "Settings you change line by line",
  "Change the font, the colours and the keys, one line each, in the file hanjirc. A file that holds only colours and sizes can be passed on to another person.",
  "How to get hanji",
  "There is no release yet, so for now you build the app from the source on GitHub.",
  "The build needs macOS, Git, Node 26, pnpm, rustup and a compiler for Swift 6.2 or later.",
  "See the source on GitHub",
  "Commands to enter in a terminal",
  "Copy",
  ...COMMANDS_OF_THE_PAGE,
  "The certificate that signs the app is made only once and stays in the keychain of your Mac. The last command writes Hanji.app into target/bundle. The app runs on macOS 14 and later, on Macs with an Apple processor and on Macs with an Intel processor.",
  "hanji",
  "Apache-2.0 licence",
  "See the source on GitHub",
];

export const WORDS_WITHOUT_THE_BUTTON = WORDS_OF_THE_PAGE.filter(
  (words) => words !== "Copy",
);
