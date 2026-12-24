import Foundation

let nameOfThePlayedApp = "hanji-app"
let statusOfAnAnswer: Int32 = 3
private let argumentOfAnAnswer = "check"

struct Stage {
  let folder: URL

  var leaves: URL { folder.appending(path: "leaves") }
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

func playTheApp(on stage: Stage) throws(TestFailure) -> Int32 {
  let arguments = CommandLine.arguments.dropFirst()
  if arguments.first == argumentOfAnAnswer {
    print(arguments.joined(separator: " "))
    return statusOfAnAnswer
  }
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
