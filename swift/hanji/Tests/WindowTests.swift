import AppKit

private let missing = "앱에 필요한 파일이 없어요.\nhanji를 다시 설치해 주세요"

@MainActor
private func answerOfTheClipboard(
  longest: UInt32 = 1_048_576, _ fill: (NSPasteboard) -> Void
) throws(TestFailure) -> ClipboardHolds {
  let other = try OtherSide()
  other.clipboard.clearContents()
  fill(other.clipboard)
  other.desk.carryOut(
    try order(9) { writer in
      writer.put(UInt32(3))
      writer.put(longest)
    })
  let told = Array(other.told())
  let answers: [ClipboardHolds] = [
    .neither, .more, .text("안녕"), .files(["/Users/ada/my notes.md"]),
    .files(["/Users/ada/my notes.md", "/Users/ada/to do.md"]),
  ]
  return try present(
    answers.first { Array(ToApp.clipboard(3, $0).message.bytes) == told },
    "an answer among the known ones, instead of \(told)")
}

private func files(_ paths: String...) -> (NSPasteboard) -> Void {
  { board in board.writeObjects(paths.map { NSURL(fileURLWithPath: $0) }) }
}

func picture(_ number: UInt32) throws(TestFailure) -> FromApp {
  var sheet = Sheet(20, 20)
  sheet.number = number
  return try order(1, sheet.write)
}

private func menuOfCopying(isEnabled: Bool) throws(TestFailure) -> FromApp {
  try order(5) { writer in
    writer.put(UInt16(1))
    writer.put("편집")
    writer.put(UInt16(2))
    writer.put(true)
    writer.put(UInt32(7))
    writer.put("복사")
    writer.put("c")
    writer.put(NSEvent.ModifierFlags.command.told)
    writer.put(true)
    writer.put(isEnabled)
    writer.put(false)
  }
}

@MainActor
private func shownText(in view: NSView) -> [String] {
  view.subviews.flatMap { shownText(in: $0) }
    + [(view as? NSButton)?.title, (view as? NSTextField)?.stringValue].compactMap { $0 }
}

func press(numbered number: Int) throws(TestFailure) -> NSEvent {
  try present(
    NSEvent.mouseEvent(
      with: .leftMouseDown, location: .zero, modifierFlags: [], timestamp: 1, windowNumber: 0,
      context: nil, eventNumber: number, clickCount: 1, pressure: 1),
    "an event of the mouse")
}

func told(_ phase: MousePhase, in canvas: CGRect) -> ToApp {
  .mouse(
    MouseFacts(
      phase: phase, button: 0, clicks: 1, flags: 0, place: CGPoint(x: 0, y: canvas.height),
      milliseconds: 1000))
}

@MainActor
let testsOfTheWindow = [
  Test("A click from another app") { () throws(TestFailure) in
    let other = try OtherSide()
    let canvas = other.desk.canvas
    let first = try press(numbered: 7)
    try expect(canvas.acceptsFirstMouse(for: first), "the first click is taken")
    canvas.mouseDown(with: first)
    canvas.mouseDown(with: try press(numbered: 8))
    try other.expectTold([
      told(.pressThatActivates, in: canvas.bounds), told(.press, in: canvas.bounds),
    ])
  },
  Test("The screen is locked and sleeps") { () throws(TestFailure) in
    let desk = try OtherSide().desk
    desk.absenceBegan(Notification(name: Absence.screenIsLocked.beginning))
    desk.absenceBegan(Notification(name: Absence.screenSleeps.beginning))
    desk.absenceEnded(Notification(name: Absence.screenSleeps.end))
    try expect(desk.absences, is: [.screenIsLocked])
    desk.absenceEnded(Notification(name: Absence.screenIsLocked.end))
    try expect(desk.absences, is: [])
  },
  Test("The person is away from the screen") { () throws(TestFailure) in
    let desk = try OtherSide().desk
    let absences: [(beginning: Notification.Name, end: Notification.Name)] = [
      (.init("com.apple.screenIsLocked"), .init("com.apple.screenIsUnlocked")),
      (NSWorkspace.screensDidSleepNotification, NSWorkspace.screensDidWakeNotification),
      (
        NSWorkspace.sessionDidResignActiveNotification,
        NSWorkspace.sessionDidBecomeActiveNotification
      ),
    ]
    for (beginning, end) in absences {
      desk.absenceBegan(Notification(name: beginning))
      try expect(
        !isInFront(isKey: true, isInTheActiveApp: true, during: desk.absences),
        "the key window of the active app is not in front after \(beginning.rawValue)")
      desk.absenceEnded(Notification(name: end))
      try expect(
        isInFront(isKey: true, isInTheActiveApp: true, during: desk.absences),
        "it is in front again after \(end.rawValue)")
    }
  },
  Test("The user makes the window small") { () throws(TestFailure) in
    let window = try OtherSide().desk.window
    try expect(window.contentMinSize, is: NSSize(width: 480, height: 320))
  },
  Test("The focused terminal") { () throws(TestFailure) in
    let other = try OtherSide()
    other.desk.carryOut(
      try order(8) { writer in
        writer.put(UInt32(3))
        writer.put("안녕")
      })
    try expect(other.clipboard.string(forType: .string), is: "안녕")
    try other.expectTold([.clipboardWritten(Answer(number: 3, done: true))])
  },
  Test("The clipboard holds a text") { () throws(TestFailure) in
    let answer = try answerOfTheClipboard { $0.setString("안녕", forType: .string) }
    try expect(answer, is: .text("안녕"))
  },
  Test("A larger text") { () throws(TestFailure) in
    let answer = try answerOfTheClipboard(longest: 5) { $0.setString("안녕", forType: .string) }
    try expect(answer, is: .more)
  },
  Test("The largest text") { () throws(TestFailure) in
    let answer = try answerOfTheClipboard(longest: 6) { $0.setString("안녕", forType: .string) }
    try expect(answer, is: .text("안녕"))
  },
  Test("A file with a space in its name") { () throws(TestFailure) in
    let answer = try answerOfTheClipboard(files("/Users/ada/my notes.md"))
    try expect(answer, is: .files(["/Users/ada/my notes.md"]))
  },
  Test("Two files") { () throws(TestFailure) in
    let answer = try answerOfTheClipboard(
      files("/Users/ada/my notes.md", "/Users/ada/to do.md"))
    try expect(answer, is: .files(["/Users/ada/my notes.md", "/Users/ada/to do.md"]))
  },
  Test("An image without a file") { () throws(TestFailure) in
    let answer = try answerOfTheClipboard { $0.setData(Data([1]), forType: .png) }
    try expect(answer, is: .neither)
  },
  Test("Agents work behind a hidden window") { () throws(TestFailure) in
    let other = try OtherSide()
    other.desk.carryOut(try picture(1))
    try other.expectTold([.drawn(Answer(number: 1, done: false))])
    try expect(other.desk.canvas.isEmpty, "nothing was given to the view that draws")
  },
  Test("Output faster than the screen") { () throws(TestFailure) in
    let other = try OtherSide()
    let frames = try present(other.desk.frames, "the frames of the window")
    frames.start()
    for number in UInt32(1)...3 {
      other.desk.carryOut(try picture(number))
    }
    try other.expectTold([
      .drawn(Answer(number: 1, done: true)), .drawn(Answer(number: 2, done: false)),
    ])
    frames.stop()
    try other.expectTold([.drawn(Answer(number: 3, done: false))])
  },
  Test("A window at rest") { () throws(TestFailure) in
    let other = try OtherSide()
    let frames = try present(other.desk.frames, "the frames of the window")
    frames.start()
    try expect(frames.isAtRest, "no refresh of the screen is asked for")
    frames.stop()
  },
  Test("The window comes back") { () throws(TestFailure) in
    let other = try OtherSide()
    let frames = try present(other.desk.frames, "the frames of the window")
    frames.start()
    frames.stop()
    frames.start()
    other.desk.carryOut(try picture(4))
    try other.expectTold([.drawn(Answer(number: 4, done: true))])
    frames.stop()
  },
  Test("The items are read") { () throws(TestFailure) in
    let other = try OtherSide()
    other.desk.carryOut(try menuOfCopying(isEnabled: true))
    let menu = try present(NSApplication.shared.mainMenu?.items.first?.submenu, "the menu")
    let copying = try present(menu.items.first, "the item for copying")
    try expect([menu.title, copying.title, copying.keyEquivalent], is: ["편집", "복사", "c"])
    try expect(copying.keyEquivalentModifierMask, is: .command)
    try expect(copying.state == .on && copying.isEnabled, "it has a check mark and is enabled")
    try expect(menu.items.last?.isSeparatorItem, is: true)
    menu.performActionForItem(at: 0)
    try other.expectTold([.chosen(7)])
  },
  Test("The window is closed") { () throws(TestFailure) in
    let other = try OtherSide()
    let application = NSApplication.shared
    try expect(
      !other.desk.applicationShouldTerminateAfterLastWindowClosed(application), "the app goes on")
    let isHandledByMacOS = other.desk.applicationShouldHandleReopen(
      application, hasVisibleWindows: false)
    try expect(!isHandledByMacOS, "the app is asked")
    try other.expectTold([.startedAgain(withDefaultConfiguration: false)])
  },
  Test("The program of the app is missing") { () throws(TestFailure) in
    let desk = Desk(
      app: AppProgram(program: URL(filePath: "/nowhere/hanji-app")), arguments: [],
      clipboard: Clipboard(board: .withUniqueName()))
    desk.start()
    try expect(desk.window.isVisible, "the window waits for nothing")
    try expect(Set(shownText(in: desk.content)), is: [missing, "다시 시도"])
    desk.tryAgain(NSButton())
    try expect(shownText(in: desk.content).count, is: 2)
    desk.window.close()
  },
]
