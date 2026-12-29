import AppKit

private let secondsForMacOS = 1.5
private let secondsOfTheReading = 1.0
private let sizeWithoutTheOption = NSSize(width: 1200, height: 800)
private let programThatSaysNothing = URL(filePath: "/usr/bin/wc")

@MainActor
private final class SeenResizes: NSObject {
  private(set) var frames: [NSRect] = []

  init(of window: NSWindow) {
    super.init()
    NotificationCenter.default.addObserver(
      self, selector: #selector(resized(_:)), name: NSWindow.didResizeNotification,
      object: window)
  }

  @objc private func resized(_ notification: Notification) {
    if let window = notification.object as? NSWindow, window.isVisible {
      frames.append(window.frame)
    }
  }
}

@MainActor
private func open(_ desk: Desk, fillingItsScreen: Bool) throws(TestFailure) {
  desk.carryOut(try order(24) { $0.put(fillingItsScreen) })
}

private func act(_ act: Act) throws(TestFailure) -> FromApp {
  try order(12) { $0.put(act.rawValue) }
}

@MainActor
private func screen(of window: NSWindow) throws(TestFailure) -> NSScreen {
  try present(window.screen, "the screen of the window")
}

@MainActor
private func frameHeldToItsScreen(_ window: NSWindow) -> NSRect {
  window.constrainFrameRect(window.frame, to: window.screen)
}

@MainActor
private func makeHalfAsLargeAsItsScreen(_ window: NSWindow) throws(TestFailure) {
  let room = try screen(of: window).visibleFrame
  window.setContentSize(NSSize(width: room.width / 2, height: room.height / 2))
  window.center()
}

@MainActor
private func makeLargerThanItsScreen(_ window: NSWindow) throws(TestFailure) {
  let room = try screen(of: window).visibleFrame
  window.setContentSize(NSSize(width: room.width + 100, height: room.height + 100))
  window.center()
}

@MainActor
private func framesOnAScreenWithoutRoom(
  fillingItsScreen: Bool
) throws(TestFailure) -> [NSRect] {
  let desk = try OtherSide().desk
  let window = desk.window
  try makeLargerThanItsScreen(window)
  try open(desk, fillingItsScreen: fillingItsScreen)
  let opened = window.frame
  window.zoom(nil)
  pass(secondsForMacOS)
  let zoomed = window.frame
  window.close()
  return [opened, zoomed]
}

@MainActor
let testsOfTheOpening = [
  Test("The option is on") { () throws(TestFailure) in
    let desk = try OtherSide().desk
    let window = desk.window
    let room = try screen(of: window).visibleFrame
    let resizes = SeenResizes(of: window)
    try expect(!window.isVisible, "the window is hidden before")
    try open(desk, fillingItsScreen: true)
    let isVisible = window.isVisible
    let opened = window.frame
    pass(secondsForMacOS)
    let isZoomed = window.isZoomed
    window.close()
    try expect(isVisible, "the window is shown")
    try expect(opened, is: room)
    try expect(resizes.frames, is: [])
    try expect(isZoomed && !window.styleMask.contains(.fullScreen), "it is zoomed alone")
  },
  Test("The option is off") { () throws(TestFailure) in
    let desk = try OtherSide().desk
    let window = desk.window
    try expect(desk.content.frame.size, is: sizeWithoutTheOption)
    let held = frameHeldToItsScreen(window)
    try open(desk, fillingItsScreen: false)
    let isVisible = window.isVisible
    let opened = window.frame
    window.close()
    try expect(isVisible, "the window is shown")
    try expect(opened, is: held)
  },
  Test("The person takes the zoom back") { () throws(TestFailure) in
    let desk = try OtherSide().desk
    let window = desk.window
    try makeHalfAsLargeAsItsScreen(window)
    let withoutTheOption = window.frame
    try open(desk, fillingItsScreen: true)
    let opened = window.frame
    window.zoom(nil)
    pass(secondsForMacOS)
    let zoomedBack = window.frame
    window.close()
    try expect(opened, is: try screen(of: window).visibleFrame)
    try expect(zoomedBack, is: withoutTheOption)
  },
  Test("The zoom ends on a screen without room for that size") { () throws(TestFailure) in
    let withTheOption = try framesOnAScreenWithoutRoom(fillingItsScreen: true)
    let withoutIt = try framesOnAScreenWithoutRoom(fillingItsScreen: false)
    try expect(withTheOption, is: withoutIt)
    try expect(
      withTheOption[1].width < withTheOption[0].width
        && withTheOption[1].height < withTheOption[0].height,
      "a zoom makes the window smaller")
  },
  Test("The configuration takes a while to read") { () throws(TestFailure) in
    for fillsItsScreen in [false, true] {
      let desk = Desk(
        app: AppProgram(program: programThatSaysNothing), arguments: [],
        clipboard: Clipboard(board: .withUniqueName()))
      let window = desk.window
      desk.start()
      desk.carryOut(try act(.show))
      pass(secondsOfTheReading)
      let isVisibleDuringTheReading = window.isVisible
      try open(desk, fillingItsScreen: fillsItsScreen)
      let isVisible = window.isVisible
      window.close()
      try expect(!isVisibleDuringTheReading, "no window is shown before the configuration is read")
      try expect(isVisible, "the window is shown after that")
    }
  },
  Test("The bundle lacks hanji-app") { () throws(TestFailure) in
    let desk = Desk(
      app: AppProgram(program: URL(filePath: "/nowhere/hanji-app")), arguments: [],
      clipboard: Clipboard(board: .withUniqueName()))
    let window = desk.window
    desk.start()
    let isVisible = window.isVisible
    let showsTheReason = !desk.content.subviews.isEmpty
    window.close()
    try expect(isVisible, "the window is shown without an order of the app")
    try expect(showsTheReason, "the window shows the reason in the place of the terminals")
  },
  Test("hanji-app ends before it has read the configuration") { () throws(TestFailure) in
    let desk = Desk(
      app: AppProgram(program: programThatSaysNothing), arguments: [],
      clipboard: Clipboard(board: .withUniqueName()))
    let window = desk.window
    desk.start()
    desk.end(.appEnded)
    try expect(!window.isVisible, "no window is shown")
    try expect(desk.ending != nil, "the window program ends")
  },
  Test("The option changes while the app runs") { () throws(TestFailure) in
    for fillsItsScreen in [false, true] {
      let desk = try OtherSide().desk
      let window = desk.window
      try makeHalfAsLargeAsItsScreen(window)
      try open(desk, fillingItsScreen: fillsItsScreen)
      let opened = window.frame
      try open(desk, fillingItsScreen: !fillsItsScreen)
      pass(secondsForMacOS)
      let after = window.frame
      window.close()
      try expect(after, is: opened)
    }
  },
  Test("The window is closed and opened again") { () throws(TestFailure) in
    for fillsItsScreen in [true, false] {
      let desk = try OtherSide().desk
      let window = desk.window
      try open(desk, fillingItsScreen: fillsItsScreen)
      try makeHalfAsLargeAsItsScreen(window)
      let closed = window.frame
      window.close()
      pass(secondsForMacOS)
      let isVisibleAfterTheClosing = window.isVisible
      desk.carryOut(try act(.show))
      let isVisible = window.isVisible
      let openedAgain = window.frame
      window.close()
      try expect(!isVisibleAfterTheClosing && isVisible, "the window is shown again")
      try expect(openedAgain, is: closed)
    }
  },
]
