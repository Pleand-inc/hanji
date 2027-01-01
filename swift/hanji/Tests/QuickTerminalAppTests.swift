import AppKit

private let secondsForTheKeyboard = 0.5
private let secondsForAStart = 10.0
private let secondsBetweenTwoLooks = 0.05
private let secondsWithoutAStart = 1.0
private let updated = "hanji가 업데이트됐어요.\nhanji를 종료하고 다시 열어 주세요"
private let tryAgain = "다시 시도"
private let options = QuickTerminalOptions(
  place: PlaceAtAnEdge(edge: .top, percent: 40), hidesWithoutTheKeyboard: false)

@MainActor
private func passUntil(_ holds: () -> Bool) -> Bool {
  let end = Date(timeIntervalSinceNow: secondsForAStart)
  while !holds(), Date.now < end {
    pass(secondsBetweenTwoLooks)
  }
  return holds()
}

private func runs(_ process: pid_t) -> Bool {
  kill(process, 0) == 0
}

@MainActor
private struct Scene {
  let folder: URL
  let main: OtherSide
  let quickTerminal: QuickTerminal

  init(_ arguments: [String]) throws(TestFailure) {
    folder = FileManager.default.temporaryDirectory
      .appending(path: "hanji.test.\(UUID().uuidString)")
    let clipboard = NSPasteboard.withUniqueName()
    let desk = Desk(
      app: AppProgram(
        program: folder.appending(path: nameOfThePlayedApp), of: buildOfThePlayedApp),
      arguments: arguments, clipboard: Clipboard(board: clipboard))
    main = try OtherSide(of: desk, clipboard)
    quickTerminal = QuickTerminal { nil }
    quickTerminal.use(options)
    desk.stand(beside: quickTerminal)
    do {
      try FileManager.default.createDirectory(
        at: Stage(folder: folder).ofTheQuickTerminal.folder, withIntermediateDirectories: true)
    } catch {
      throw .notStarted(error)
    }
  }

  var panel: NSPanel { quickTerminal.panel }
  var whole: Stage { Stage(folder: folder) }
  var stage: Stage { whole.ofTheQuickTerminal }

  func desk() throws(TestFailure) -> Desk {
    try present(quickTerminal.desk, "the desk of the quick terminal")
  }

  func putTheApp() throws(TestFailure) {
    let own = try present(Bundle.main.executableURL, "the program of the tests")
    do {
      try FileManager.default.copyItem(
        at: own, to: folder.appending(path: nameOfThePlayedApp))
    } catch {
      throw .notStarted(error)
    }
  }

  func press() {
    quickTerminal.press()
    pass(secondsForTheKeyboard)
  }

  func starts() -> [pid_t] {
    let written = stage.bytes(of: stage.starts).map { String(decoding: $0, as: UTF8.self) }
    return written?.split(separator: "\0").compactMap { pid_t($0) } ?? []
  }

  func expectStarts(_ count: Int) throws(TestFailure) {
    try expect(passUntil { starts().count >= count }, "hanji-app was started \(count) times")
    pass(secondsForTheKeyboard)
    try expect(starts().count, is: count)
  }

  func expectWords(_ words: [String]) throws(TestFailure) {
    try expectStarts(1)
    let got = try present(stage.bytes(of: stage.words), "the words")
    try expect(Array(got), is: Array(bytes(ofWords: words)))
  }

  func expectTheReason(_ text: String) throws(TestFailure) {
    try expect(panel.isVisible, "the quick terminal is shown")
    try expect(Set(shownText(in: try desk().content)), is: [text, tryAgain])
  }

  func leave() throws(TestFailure) {
    try desk().end(.appEnded)
    NotificationCenter.default.removeObserver(quickTerminal)
    main.desk.window.close()
    do {
      try FileManager.default.removeItem(at: folder)
    } catch {
      throw .notWritten(error)
    }
  }
}

@MainActor
private func inAScene(
  _ arguments: [String] = [], _ look: (Scene) throws(TestFailure) -> Void
) throws(TestFailure) {
  let scene = try Scene(arguments)
  try scene.putTheApp()
  try look(scene)
  try scene.leave()
}

@MainActor
private func betweenTwoApps(
  _ look: (Scene, OtherSide) throws(TestFailure) -> Void
) throws(TestFailure) {
  let scene = try Scene([])
  let quick = try OtherSide(of: try scene.desk(), .withUniqueName())
  try look(scene, quick)
  try scene.leave()
}

private func menus(_ title: String) throws(TestFailure) -> FromApp {
  try order(5) { writer in
    writer.put(UInt16(1))
    writer.put(title)
    writer.put(UInt16(0))
  }
}

private func fonts(ofPoints size: CGFloat) throws(TestFailure) -> FromApp {
  try order(2) { writer in
    writer.put(UInt32(1))
    writer.put(size)
    writer.put(UInt16(0))
  }
}

private func act(_ act: Act) throws(TestFailure) -> FromApp {
  try order(12) { $0.put(act.rawValue) }
}

private func tellsTheOther(_ configuration: ConfigurationOfAWindow) throws(TestFailure) -> FromApp {
  try order(25) { $0.put(configuration.rawValue) }
}

@MainActor
private func titleOfTheMenus() -> String? {
  NSApplication.shared.mainMenu?.items.first?.submenu?.title
}

@MainActor
let testsOfTheAppOfTheQuickTerminal = [
  Test("The programs before the first press") { () throws(TestFailure) in
    try inAScene { scene throws(TestFailure) in
      pass(secondsWithoutAStart)
      try expect(scene.starts(), is: [])
    }
  },
  Test("After the first press") { () throws(TestFailure) in
    try inAScene { scene throws(TestFailure) in
      scene.press()
      try scene.expectWords([argumentForTheQuickTerminal])
      scene.press()
      try expect(!scene.panel.isVisible, "the second press hides it")
      scene.press()
      try expect(scene.panel.isVisible, "the third press shows it")
      try scene.expectStarts(1)
    }
  },
  Test("The program of the quick terminal fails") { () throws(TestFailure) in
    try inAScene { scene throws(TestFailure) in
      scene.press()
      try scene.expectStarts(1)
      let process = try present(scene.starts().first, "the process of hanji-app")
      try expect(kill(process, SIGKILL), is: 0)
      try expect(passUntil { !scene.panel.isVisible }, "the quick terminal is hidden")
      try expect(scene.main.desk.ending == nil, "the main window goes on")
      scene.press()
      try expect(scene.panel.isVisible, "the next press shows it")
      try scene.expectStarts(2)
    }
  },
  Test("The quick terminal gets another app") { () throws(TestFailure) in
    try inAScene { scene throws(TestFailure) in
      scene.press()
      try scene.expectStarts(1)
      let desk = try scene.desk()
      desk.carryOut(try order(28) { $0.put(ShapeOfTheMouse.hand.rawValue) })
      desk.end(.appEnded)
      try expect(desk.canvas.shape, is: .arrow)
      scene.press()
      try scene.expectStarts(2)
      try expect(desk.canvas.shape, is: .arrow)
    }
  },
  Test("Two windows with a shape each") { () throws(TestFailure) in
    try betweenTwoApps { (scene, quick) throws(TestFailure) in
      let desks = [scene.main.desk, quick.desk]
      let shapes = [ShapeOfTheMouse.hand, .text]
      for (desk, shape) in zip(desks, shapes) {
        desk.carryOut(try order(28) { $0.put(shape.rawValue) })
      }
      try expect(desks.map(\.canvas.shape), is: shapes)
    }
  },
  Test("The program of the quick terminal tells what hanji does not understand") {
    () throws(TestFailure) in
    try inAScene { scene throws(TestFailure) in
      scene.press()
      try scene.expectStarts(1)
      let process = try present(scene.starts().first, "the process of hanji-app")
      try scene.desk().end(.notUnderstood(.kind(255)))
      try expect(!scene.panel.isVisible, "the quick terminal is hidden")
      try expect(passUntil { !runs(process) }, "that hanji-app ends")
      try expect(scene.main.desk.ending == nil, "the main window goes on")
    }
  },
  Test("hanji is quit") { () throws(TestFailure) in
    try inAScene { scene throws(TestFailure) in
      scene.press()
      try scene.expectStarts(1)
      let process = try present(scene.starts().first, "the process of hanji-app")
      scene.main.desk.end(.appEnded)
      try expect(!scene.panel.isVisible, "the quick terminal goes with hanji")
      try expect(passUntil { !runs(process) }, "its hanji-app ends")
    }
  },
  Test("A program of hanji is missing") { () throws(TestFailure) in
    let scene = try Scene([])
    scene.press()
    try scene.expectTheReason(missing)
    try scene.putTheApp()
    try scene.desk().tryAgain(NSButton())
    try scene.expectStarts(1)
    try expect(shownText(in: try scene.desk().content), is: [])
    try scene.leave()
  },
  Test("hanji was updated while it runs") { () throws(TestFailure) in
    try inAScene { scene throws(TestFailure) in
      try write(Data(), to: scene.whole.anotherBuild)
      scene.press()
      try scene.expectTheReason(updated)
      pass(secondsWithoutAStart)
      try expect(scene.starts(), is: [])
      try expect(scene.main.desk.ending == nil, "the main window goes on")
    }
  },
  Test("hanji was started with the default configuration") { () throws(TestFailure) in
    try inAScene([argumentForTheDefaultConfiguration]) { scene throws(TestFailure) in
      scene.press()
      try scene.expectWords([argumentForTheQuickTerminal, argumentForTheDefaultConfiguration])
    }
  },
  Test("The default configuration is chosen before the first press") {
    () throws(TestFailure) in
    try inAScene { scene throws(TestFailure) in
      scene.main.desk.carryOut(try tellsTheOther(.isTheDefault))
      scene.press()
      try scene.expectWords([argumentForTheQuickTerminal, argumentForTheDefaultConfiguration])
    }
  },
  Test("The files are in force again before the first press") { () throws(TestFailure) in
    try inAScene([argumentForTheDefaultConfiguration]) { scene throws(TestFailure) in
      scene.main.desk.carryOut(try tellsTheOther(.isThatOfTheFiles))
      scene.press()
      try scene.expectWords([argumentForTheQuickTerminal])
    }
  },
  Test("The files are read again") { () throws(TestFailure) in
    try betweenTwoApps { (scene, quick) throws(TestFailure) in
      let sides = [(scene.main, quick), (quick, scene.main)]
      for (one, other) in sides {
        for told in [ConfigurationOfAWindow.readsTheFilesAgain, .isTheDefault, .isThatOfTheFiles] {
          one.desk.carryOut(try tellsTheOther(told))
          try other.expectTold([.ofTheOtherWindow(told)])
          try one.expectTold([])
        }
      }
    }
  },
  Test("The key to close") { () throws(TestFailure) in
    try betweenTwoApps { (scene, quick) throws(TestFailure) in
      scene.press()
      quick.desk.carryOut(try act(.close))
      try expect(!scene.panel.isVisible, "the quick terminal is hidden")
      try expect(scene.main.desk.ending == nil, "hanji runs on")
      quick.desk.carryOut(try fonts(ofPoints: 14))
      try expect(!quick.told().isEmpty, "its hanji-app is heard on")
    }
  },
  Test("The key is pressed in hanji") { () throws(TestFailure) in
    try betweenTwoApps { (scene, quick) throws(TestFailure) in
      scene.main.desk.carryOut(try act(.showOrHideTheQuickTerminal))
      try expect(scene.panel.isVisible, "the command of the main window shows it")
      pass(secondsForTheKeyboard)
      quick.desk.carryOut(try act(.showOrHideTheQuickTerminal))
      try expect(!scene.panel.isVisible, "the command of its own app hides it")
    }
  },
  Test("What the main window alone does") { () throws(TestFailure) in
    try betweenTwoApps { (scene, quick) throws(TestFailure) in
      NSApplication.shared.dockTile.badgeLabel = nil
      for order in [
        try act(.show), try act(.minimise), try order(24) { $0.put(true) },
        try order(21) { $0.put(UInt32(3)) },
      ] {
        quick.desk.carryOut(order)
      }
      try expect(!scene.panel.isVisible, "no order shows the quick terminal")
      try expect(!scene.main.desk.window.isVisible, "no order shows the main window")
      try expect(NSApplication.shared.dockTile.badgeLabel, is: nil)
    }
  },
  Test("hanji is quit from the quick terminal") { () throws(TestFailure) in
    try betweenTwoApps { (scene, quick) throws(TestFailure) in
      scene.press()
      quick.desk.carryOut(try order(13) { _ in })
      try expect(scene.main.desk.ending != nil, "hanji ends")
      try expect(!scene.panel.isVisible, "the quick terminal goes with it")
    }
  },
  Test("The menus of the window that has the keyboard") { () throws(TestFailure) in
    try betweenTwoApps { (scene, quick) throws(TestFailure) in
      scene.main.desk.carryOut(try menus("탭"))
      quick.desk.carryOut(try menus("편집"))
      try expect(titleOfTheMenus(), is: "탭")
      scene.press()
      try expect(titleOfTheMenus(), is: "편집")
      scene.press()
      try expect(titleOfTheMenus(), is: "탭")
    }
  },
  Test("The app of the quick terminal is told that it has the keyboard") {
    () throws(TestFailure) in
    try betweenTwoApps { (scene, quick) throws(TestFailure) in
      let desk = quick.desk
      scene.press()
      let state = WindowState(
        size: scene.panel.frame.size, scale: scene.panel.backingScaleFactor, isActive: true,
        isVisible: true, isMoving: false,
        isDark: stateOfAWindowBehindOthers(desk, isMoving: false).isDark,
        doubleClickMilliseconds:
          stateOfAWindowBehindOthers(desk, isMoving: false).doubleClickMilliseconds)
      try expect(
        quick.told().range(of: ToApp.window(state).message.bytes) != nil,
        "the state with the keyboard is told")
      scene.press()
      try expect(
        quick.told().range(
          of: ToApp.window(stateOfAWindowBehindOthers(desk, isMoving: false)).message.bytes)
          != nil, "the hidden state is told")
    }
  },
  Test("The quick terminal is hidden during a composition") { () throws(TestFailure) in
    try betweenTwoApps { (scene, quick) throws(TestFailure) in
      scene.press()
      quick.compose("한")
      scene.press()
      let told = quick.told()
      let bytes = ToApp.text("한").message.bytes
      let first = try present(told.range(of: bytes), "the composed text")
      try expect(
        told[first.upperBound...].range(of: bytes) == nil, "the composed text is told once")
    }
  },
  Test("The maximised start is on") { () throws(TestFailure) in
    try betweenTwoApps { (scene, quick) throws(TestFailure) in
      scene.press()
      let place = scene.panel.frame
      quick.desk.carryOut(try order(24) { $0.put(true) })
      try expect(scene.panel.isVisible, "the quick terminal is shown")
      try expect(scene.panel.frame, is: place)
    }
  },
  Test("A small share and a large text") { () throws(TestFailure) in
    try betweenTwoApps { (scene, quick) throws(TestFailure) in
      scene.press()
      quick.desk.carryOut(try fonts(ofPoints: 200))
      let screen = try present(scene.panel.screen, "the screen of the quick terminal")
      let large = Fonts(families: [], size: 200).cell(at: screen.backingScaleFactor)
      try expect(
        scene.panel.frame, is: options.place.frame(in: screen.visibleFrame, withRoomFor: large))
    }
  },
]
