import Foundation

let nameOfThePlayedApp = "hanji-app"
let statusOfAnAnswer: Int32 = 3
let buildOfThePlayedApp = Build(version: "1.2.3", commit: "abc1234")
private let argumentOfAnAnswer = "check"

struct Stage {
  let folder: URL

  var ofTheQuickTerminal: Stage { Stage(folder: folder.appending(path: "quick-terminal")) }
  var anotherBuild: URL { folder.appending(path: "another-build") }
  var starts: URL { folder.appending(path: "starts") }
  var leaves: URL { folder.appending(path: "leaves") }
  var words: URL { folder.appending(path: "words") }
  var parent: URL { folder.appending(path: "parent") }
  var received: URL { folder.appending(path: "received") }
  var ended: URL { folder.appending(path: "ended") }

  func holds(_ file: URL) -> Bool {
    FileManager.default.fileExists(atPath: file.path(percentEncoded: false))
  }

  func bytes(of file: URL) -> Data? {
    FileManager.default.contents(atPath: file.path(percentEncoded: false))
  }
}

func write(_ bytes: Data, to file: URL) throws(TestFailure) {
  do {
    try bytes.write(to: file, options: .atomic)
  } catch {
    throw .notWritten(error)
  }
}

func bytes(ofWords words: some Sequence<String>) -> Data {
  words.reduce(into: Data()) { $0 += Data($1.utf8) + [0] }
}

func playTheApp(on whole: Stage) throws(TestFailure) -> Int32 {
  let arguments = CommandLine.arguments.dropFirst()
  if arguments.first == argumentOfAnAnswer {
    print(arguments.joined(separator: " "))
    return statusOfAnAnswer
  }
  if arguments.first == argumentForTheVersion {
    let line = buildOfThePlayedApp.versionLine(of: nameOfThePlayedApp)
    print(whole.holds(whole.anotherBuild) ? "\(line)5" : line)
    return 0
  }
  let stage =
    arguments.contains(argumentForTheQuickTerminal) ? whole.ofTheQuickTerminal : whole
  let startsOfBefore = stage.bytes(of: stage.starts)
  try write(
    (startsOfBefore ?? Data()) + bytes(ofWords: [String(getpid())]), to: stage.starts)
  try write(bytes(ofWords: arguments), to: stage.words)
  try write(Data(String(getppid()).utf8), to: stage.parent)
  var received = Data()
  while true {
    let bytes = FileHandle.standardInput.availableData
    if bytes.isEmpty {
      try write(Data(), to: stage.ended)
      return 0
    }
    received += bytes
    try write(received, to: stage.received)
    if stage.holds(stage.leaves) {
      return 0
    }
  }
}
