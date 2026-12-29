import Foundation

let argumentForTheDefaultConfiguration = "--default-configuration"
let argumentForTheQuickTerminal = "--quick-terminal"
let argumentForTheVersion = "--version"
private let nameOfTheAppProgram = "hanji-app"
private let statusBeforeTheNumberOfASignal: Int32 = 128
private let digitsOfAByte = 3
private let shell = URL(filePath: "/bin/sh")
private let nameInTheMessagesOfTheShell = "hanji"
private let scriptThatBecomesTheProgram = """
  for word do
    word=$(printf "${word}x")
    set -- "$@" "${word%x}"
    shift
  done
  exec "$@"
  """

enum AppProgramFailure: Error {
  case noFolder
  case noAppThatCanBeRun
  case notStarted(any Error)
}

struct RunningApp {
  let process: Process
  let fromApp: Pipe
  let toApp: Pipe
}

struct AppProgram {
  let program: URL
  private let build: Build?

  init(program: URL, of build: Build? = nil) {
    self.program = program
    self.build = build
  }

  init(besideTheProgramOf bundle: Bundle) throws(AppProgramFailure) {
    guard let own = bundle.executableURL else {
      throw .noFolder
    }
    program = own.resolvingSymlinksInPath().deletingLastPathComponent()
      .appending(path: nameOfTheAppProgram)
    build = Build(of: bundle)
  }

  func start(_ arguments: [String]) throws(AppProgramFailure) -> RunningApp {
    let running = RunningApp(process: Process(), fromApp: Pipe(), toApp: Pipe())
    running.process.standardInput = running.toApp
    running.process.standardOutput = running.fromApp
    try run(running.process, arguments)
    return running
  }

  func answer(to arguments: [String]) throws(AppProgramFailure) -> Int32 {
    let process = Process()
    try run(process, arguments)
    process.waitUntilExit()
    return process.terminationReason == .uncaughtSignal
      ? statusBeforeTheNumberOfASignal + process.terminationStatus : process.terminationStatus
  }

  func isOfTheSameBuild() throws(AppProgramFailure) -> Bool {
    let process = Process()
    let output = Pipe()
    process.standardOutput = output
    try run(process, [argumentForTheVersion])
    let printed = output.fileHandleForReading.readDataToEndOfFile()
    return build.map { Data("\($0.versionLine(of: nameOfTheAppProgram))\n".utf8) } == printed
  }

  private func run(_ process: Process, _ arguments: [String]) throws(AppProgramFailure) {
    let path = program.path(percentEncoded: false)
    guard FileManager.default.isExecutableFile(atPath: path) else {
      throw .noAppThatCanBeRun
    }
    process.executableURL = shell
    process.arguments =
      ["-c", scriptThatBecomesTheProgram, nameInTheMessagesOfTheShell]
      + ([path] + arguments).map(bytesInOctal)
    do {
      try process.run()
    } catch {
      throw .notStarted(error)
    }
  }
}

private func bytesInOctal(of word: String) -> String {
  word.utf8.map { byte in
    let digits = String(byte, radix: 8)
    return "\\" + String(repeating: "0", count: digitsOfAByte - digits.count) + digits
  }.joined()
}
