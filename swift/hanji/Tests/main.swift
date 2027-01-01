import AppKit

if let own = Bundle.main.executableURL, own.lastPathComponent == nameOfThePlayedApp {
  do throws(TestFailure) {
    exit(try playTheApp(on: Stage(folder: own.deletingLastPathComponent())))
  } catch {
    print("the played hanji-app failed: \(error)")
    exit(1)
  }
}

guard let hanji = CommandLine.arguments.dropFirst().first else {
  print("the first argument is the path of the built hanji")
  exit(2)
}

NSApplication.shared.setActivationPolicy(.accessory)
signal(SIGPIPE, SIG_IGN)

let tests =
  testsOfGlyphs + testsOfKeptGlyphs + testsOfStyles + testsOfThePicture + testsOfShapes
  + testsOfMessages + testsOfInput + testsOfCompositions + testsOfTheWindow
  + testsOfTheShownWindow + testsOfTheOpening + testsOfTheMemory + testsOfAccessibility
  + testsOfWhatOpens + testsOfNotifications + testsOfThePresses + testsOfThePlace
  + testsOfTheKeyOfTheService + testsOfTheShapeOfTheMouse + testsOfTheQuickTerminal
  + testsOfTheAppOfTheQuickTerminal
  + testsOfTheProgram(URL(filePath: hanji))
let only = ProcessInfo.processInfo.environment["ONLY_THE_SHAPE"]
var failures = 0
for test in only == nil ? tests : testsOfTheShapeOfTheMouse {
  FileHandle.standardError.write(Data("begins  \(test.scenario)\n".utf8))
  do throws(TestFailure) {
    try test.run()
    print("ok      \(test.scenario)")
  } catch {
    failures += 1
    print("failed  \(test.scenario): \(error)")
  }
}
print("\(tests.count) tests, \(failures) failed")
exit(failures == 0 ? 0 : 1)
