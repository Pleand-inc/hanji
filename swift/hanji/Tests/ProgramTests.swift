import AppKit

private let secondsForAStart = 10.0
private let secondsForAnEnd = 1.0

private struct Installed {
  let folder: URL
  let program: URL
  let stage: Stage

  init(_ hanji: URL, withTheApp: Bool = true) throws(TestFailure) {
    let identifier = "hanji.test.\(UUID().uuidString)"
    folder = FileManager.default.temporaryDirectory.appending(path: identifier)
    let contents = folder.appending(path: "Hanji.app/Contents")
    let programs = contents.appending(path: "MacOS")
    program = programs.appending(path: "hanji")
    stage = Stage(folder: programs)
    let facts = """
      <plist version="1.0"><dict>
      <key>CFBundleIdentifier</key><string>\(identifier)</string>
      <key>CFBundleExecutable</key><string>hanji</string>
      <key>CFBundlePackageType</key><string>APPL</string>
      <key>CFBundleShortVersionString</key><string>1.2.3</string>
      <key>HanjiCommit</key><string>abc1234</string>
      </dict></plist>
      """
    do {
      let files = FileManager.default
      try files.createDirectory(at: programs, withIntermediateDirectories: true)
      try Data(facts.utf8).write(to: contents.appending(path: "Info.plist"))
      try files.copyItem(at: hanji, to: program)
      if withTheApp, let own = Bundle.main.executableURL {
        try files.copyItem(at: own, to: programs.appending(path: nameOfThePlayedApp))
      }
    } catch {
      throw .notStarted(error)
    }
  }

  func start(_ arguments: String...) throws(TestFailure) -> Started {
    let started = Started(process: Process(), output: Pipe())
    started.process.executableURL = program
    started.process.arguments = arguments
    started.process.standardOutput = started.output
    do {
      try started.process.run()
    } catch {
      throw .notStarted(error)
    }
    return started
  }

  func startWithTheApp() throws(TestFailure) -> Started {
    let started = try start()
    try expect(
      waitUntil(secondsForAStart) { stage.holds(stage.received) },
      "hanji-app was started and got the state of the window")
    return started
  }

  func leave(_ started: Started) throws(TestFailure) {
    started.process.terminate()
    started.process.waitUntilExit()
    if stage.holds(stage.parent), !stage.holds(stage.leaves) {
      try expect(
        waitUntil(secondsForAnEnd) { stage.holds(stage.ended) },
        "hanji-app ends before its folder is removed")
    }
    do {
      try FileManager.default.removeItem(at: folder)
    } catch {
      throw .notStarted(error)
    }
  }
}

private struct Started {
  let process: Process
  let output: Pipe

  func printed() -> String {
    let bytes = output.fileHandleForReading.readDataToEndOfFile()
    process.waitUntilExit()
    return String(decoding: bytes, as: UTF8.self)
  }
}

private func waitUntil(_ seconds: Double, _ holds: () -> Bool) -> Bool {
  let end = Date.now.addingTimeInterval(seconds)
  while Date.now < end {
    if holds() {
      return true
    }
    usleep(20_000)
  }
  return holds()
}

@MainActor
private func expectASecondStart(
  _ hanji: URL, _ arguments: [String], tells: ToApp
) throws(TestFailure) {
  let installed = try Installed(hanji)
  let first = try installed.startWithTheApp()
  let second = arguments.isEmpty ? try installed.start() : try installed.start(arguments[0])
  try expect(
    waitUntil(secondsForAStart) { !second.process.isRunning }, "no second process stays")
  try expect(first.process.isRunning, "the first process stays")
  let told = tells.message.bytes
  try expect(
    waitUntil(secondsForAStart) {
      installed.stage.bytes(of: installed.stage.received)?.range(of: told) != nil
    }, "the first one is told of the second start")
  try installed.leave(first)
}

private func expectTheAppOfTheWindow(
  besideThe hanji: URL, gets words: [String]
) throws(TestFailure) {
  let installed = try Installed(hanji)
  let app = AppProgram(program: installed.stage.folder.appending(path: nameOfThePlayedApp))
  let running: RunningApp
  do throws(AppProgramFailure) {
    running = try app.start(words)
  } catch {
    throw .notStarted(error)
  }
  running.toApp.fileHandleForWriting.closeFile()
  running.process.waitUntilExit()
  let got = try present(installed.stage.bytes(of: installed.stage.words), "the words")
  try expect(Array(got), is: Array(bytes(ofWords: words)))
  try installed.leave(Started(process: running.process, output: running.fromApp))
}

@MainActor
func testsOfTheProgram(_ hanji: URL) -> [Test] {
  [
    Test("The programs of an opened bundle") { () throws(TestFailure) in
      let installed = try Installed(hanji)
      let started = try installed.startWithTheApp()
      let parent = installed.stage.bytes(of: installed.stage.parent).map {
        String(decoding: $0, as: UTF8.self)
      }
      try expect(parent, is: String(started.process.processIdentifier))
      try installed.leave(started)
    },
    Test("The program that decides ends") { () throws(TestFailure) in
      let installed = try Installed(hanji)
      try expect(
        FileManager.default.createFile(
          atPath: installed.stage.leaves.path(percentEncoded: false), contents: nil),
        "hanji-app is told to end")
      let started = try installed.startWithTheApp()
      try expect(waitUntil(secondsForAnEnd) { !started.process.isRunning }, "hanji ends")
      try installed.leave(started)
    },
    Test("The program of the window ends") { () throws(TestFailure) in
      let installed = try Installed(hanji)
      let started = try installed.startWithTheApp()
      started.process.terminate()
      try expect(
        waitUntil(secondsForAnEnd) { installed.stage.holds(installed.stage.ended) },
        "hanji-app ends")
      try installed.leave(started)
    },
    Test("The programs are of one build") { () throws(TestFailure) in
      let installed = try Installed(hanji)
      let started = try installed.start("--version")
      try expect(started.printed(), is: "hanji 1.2.3 abc1234\n")
      try installed.leave(started)
    },
    Test("A second start") { () throws(TestFailure) in
      try expectASecondStart(
        hanji, [], tells: .startedAgain(withDefaultConfiguration: false))
    },
    Test("A second start with the default configuration") { () throws(TestFailure) in
      try expectASecondStart(
        hanji, [argumentForTheDefaultConfiguration],
        tells: .startedAgain(withDefaultConfiguration: true))
    },
    Test("The window is opened with a Korean folder") { () throws(TestFailure) in
      for folder in [
        "/Users/person/\u{C791}\u{C5C5} $(id)",
        "/Users/person/\u{110C}\u{1161}\u{11A8}\u{110B}\u{1165}\u{11B8} $(id)",
      ] {
        try expectTheAppOfTheWindow(
          besideThe: hanji, gets: [argumentForTheDefaultConfiguration, "--folder", folder])
      }
    },
    Test("Another command is answered by hanji-app") { () throws(TestFailure) in
      let installed = try Installed(hanji)
      let started = try installed.start("check", "my.lisp")
      try expect(started.printed(), is: "check my.lisp\n")
      try expect(started.process.terminationStatus, is: statusOfAnAnswer)
      try installed.leave(started)
    },
    Test("A picture is drawn into a file") { () throws(TestFailure) in
      let installed = try Installed(hanji)
      var sheet = Sheet(4, 4)
      sheet.fill(CGRect(x: 0, y: 0, width: 4, height: 4), navy)
      let messages = installed.folder.appending(path: "messages")
      let image = installed.folder.appending(path: "picture.png")
      try write(Fontset().bytes + message(1, sheet.write).bytes, to: messages)
      let started = try installed.start(
        "--draw", messages.path(percentEncoded: false), image.path(percentEncoded: false), "2")
      try expect(!started.printed().isEmpty, "the metrics are answered")
      let picture = try Picked(try present(installed.stage.bytes(of: image), "the image"))
      try expect(
        Set(picture.pixels), is: [Pixel(red: 0x12, green: 0x34, blue: 0x56, alpha: 0xFF)])
      try installed.leave(started)
    },
  ]
}
