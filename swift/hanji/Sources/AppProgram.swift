import Foundation

let argumentForTheDefaultConfiguration = "--default-configuration"
private let nameOfTheAppProgram = "hanji-app"

enum AppProgramFailure: Error {
  case noFolder
  case notStarted(any Error)
}

struct RunningApp {
  let process: Process
  let fromApp: Pipe
  let toApp: Pipe
}

struct AppProgram {
  let program: URL

  init(program: URL) {
    self.program = program
  }

  init(besideTheProgramOf bundle: Bundle) throws(AppProgramFailure) {
    guard let own = bundle.executableURL else {
      throw .noFolder
    }
    program = own.resolvingSymlinksInPath().deletingLastPathComponent()
      .appending(path: nameOfTheAppProgram)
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
    return process.terminationStatus
  }

  private func run(_ process: Process, _ arguments: [String]) throws(AppProgramFailure) {
    process.executableURL = program
    process.arguments = arguments
    do {
      try process.run()
    } catch {
      throw .notStarted(error)
    }
  }
}
