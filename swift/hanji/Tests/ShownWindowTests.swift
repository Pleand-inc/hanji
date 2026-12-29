import AppKit

private let secondsBehindTheDock = 60.0

@MainActor
func stateOfAWindowBehindOthers(_ desk: Desk, isMoving: Bool) -> WindowState {
  WindowState(
    size: desk.content.bounds.size, scale: desk.window.backingScaleFactor, isActive: false,
    isVisible: false, isMoving: isMoving,
    isDark: desk.content.effectiveAppearance.bestMatch(from: [.aqua, .darkAqua]) == .darkAqua,
    doubleClickMilliseconds: UInt32((NSEvent.doubleClickInterval * 1000).rounded()))
}

@MainActor
let testsOfTheShownWindow = [
  Test("The window goes to the full screen and back") { () throws(TestFailure) in
    let other = try OtherSide()
    let desk = other.desk
    let change = Notification(name: NSWindow.willEnterFullScreenNotification)
    let steps: [((Notification) -> Void, isMoving: Bool)] = [
      (desk.windowWillEnterFullScreen, true), (desk.windowDidEnterFullScreen, false),
      (desk.windowWillExitFullScreen, true), (desk.windowDidExitFullScreen, false),
    ]
    for (step, isMoving) in steps {
      step(change)
      try other.expectTold([.window(stateOfAWindowBehindOthers(desk, isMoving: isMoving))])
    }
  },
  Test("The window comes back after its memory was given back") { () throws(TestFailure) in
    let other = try OtherSide()
    let desk = other.desk
    let frames = try present(desk.frames, "the frames of the window")
    frames.start()
    desk.carryOut(try picture(1))
    try other.expectTold([.drawn(Answer(number: 1, done: true))])
    frames.stop()
    let event = NSApplication.shared.nextEvent(
      matching: [], until: Date(timeIntervalSinceNow: secondsBehindTheDock), inMode: .default,
      dequeue: false)
    try expect(event == nil, "the wait ends with its time")
    try expect(!desk.content.subviews.contains(desk.canvas), "the view that draws was let go")
    try expect(desk.canvas.isEmpty, "its picture was let go")
    frames.start()
    desk.carryOut(try picture(2))
    try other.expectTold([.drawn(Answer(number: 2, done: true))])
    try expect(desk.content.subviews.contains(desk.canvas), "the view that draws is back")
    try expect(desk.canvas.frame, is: desk.content.bounds)
    try expect(!desk.canvas.isEmpty, "it holds the picture")
    frames.stop()
  },
  Test("The app is asked to show its window") { () throws(TestFailure) in
    let desk = try OtherSide().desk
    desk.carryOut(try order(24) { $0.put(false) })
    desk.window.close()
    try expect(!desk.window.isVisible, "the window is hidden before")
    desk.carryOut(try order(12) { $0.put(UInt8(1)) })
    try expect(desk.window.isVisible, "the window is shown")
    desk.window.close()
  },
]
