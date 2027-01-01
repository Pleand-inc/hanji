import AppKit

private let secondsForTheWindow = 0.5
private let kindOfTheMouse: UInt8 = 6
private let bytesBeforeThePlace = 7
private let pointsOfTheWheel: Int32 = 3
private let placeBesideTheWindow = NSPoint(x: -pointsBesideTheWindow, y: middleOfThePicture.y)

private enum OfThePointer: Equatable {
  case stands(CGPoint)
  case left
}

private func placeOfAMove(in body: [UInt8]) throws(Malformed) -> CGPoint? {
  guard body.first == MousePhase.motion.rawValue else {
    return nil
  }
  var reader = Reader(Array(body.dropFirst(bytesBeforeThePlace)))
  return CGPoint(x: try reader.length(), y: try reader.length())
}

private func ofThePointer(in message: Message) throws(Malformed) -> OfThePointer? {
  if message.bytes == ToApp.pointerLeft.message.bytes {
    return .left
  }
  guard message.kind == kindOfTheMouse, let place = try placeOfAMove(in: message.body) else {
    return nil
  }
  return .stands(place)
}

@MainActor
private func expectTold(_ wanted: [OfThePointer], to other: OtherSide) throws(TestFailure) {
  pass(secondsForTheWindow)
  var incoming = Incoming()
  incoming.add(other.told())
  var got: [OfThePointer] = []
  do throws(Malformed) {
    while let message = try incoming.next() {
      if let one = try ofThePointer(in: message) {
        got.append(one)
      }
    }
  } catch {
    throw .notRead(error)
  }
  try expect(got, is: wanted)
}

@MainActor
private func middle(of desk: Desk) -> OfThePointer {
  let height = desk.canvas.bounds.height
  return .stands(CGPoint(x: middleOfThePicture.x, y: height - middleOfThePicture.y))
}

@MainActor
private func inFront(_ window: NSWindow) throws(TestFailure) {
  window.makeKeyAndOrderFront(nil)
  pass(secondsForTheWindow)
  try expect(window.isKeyWindow, "the window has the keyboard")
}

@MainActor
private func anotherWindow() -> NSWindow {
  let window = PanelForTheKeyboard(
    contentRect: NSRect(x: 0, y: 0, width: 50, height: 50),
    styleMask: [.titled, .nonactivatingPanel], backing: .buffered, defer: false)
  window.isReleasedWhenClosed = false
  return window
}

@MainActor
private func deskOfTheQuickTerminal(beside main: OtherSide) -> Desk {
  let desk = Desk(of: QuickTerminal { nil }, beside: main.desk)
  desk.window.setFrame(placeAboveTheDock, display: true)
  return desk
}

@MainActor
private func press(
  _ types: [CGEventType] = [.leftMouseDown, .leftMouseUp], in window: NSWindow
) throws(TestFailure) {
  for type in types {
    try post(type, at: middleOfThePicture, in: window)
  }
}

@MainActor
private func pressTheRightButton(in window: NSWindow) throws(TestFailure) {
  try press([.rightMouseDown, .rightMouseUp], in: window)
}

@MainActor
private func turnTheWheel(in window: NSWindow) throws(TestFailure) {
  try move(to: middleOfThePicture, in: window)
  let event = CGEvent(
    scrollWheelEvent2Source: nil, units: .pixel, wheelCount: 1, wheel1: pointsOfTheWheel,
    wheel2: 0, wheel3: 0)
  try present(event, "an event of the wheel").post(tap: .cghidEventTap)
  pass(secondsForTheWindow)
}

@MainActor
private func makeTheAppActive() throws(TestFailure) {
  let window = NSWindow(
    contentRect: placeAboveTheDock, styleMask: [.titled], backing: .buffered, defer: false)
  window.isReleasedWhenClosed = false
  defer { window.close() }
  window.orderFrontRegardless()
  try move(to: middleOfThePicture, in: window)
  try press(in: window)
  try expect(NSApplication.shared.isActive, "the app is active")
}

@MainActor
private func mainWindowOfTheActiveApp() throws(TestFailure) -> OtherSide {
  try makeTheAppActive()
  let main = try OtherSide()
  main.desk.window.setFrame(placeAboveTheDock, display: true)
  return main
}

@MainActor
private func expectThePlaceIsToldEachTime(to other: OtherSide) throws(TestFailure) {
  let window = other.desk.window
  let another = anotherWindow()
  defer {
    another.close()
    window.close()
  }
  try move(to: middleOfThePicture, in: window)
  try expectTold([], to: other)
  for _ in 1...2 {
    try inFront(window)
    try expectTold([middle(of: other.desk)], to: other)
    try inFront(another)
    try expectTold([.left], to: other)
  }
}

@MainActor
private func expectNoPlaceBeside(_ other: OtherSide) throws(TestFailure) {
  let window = other.desk.window
  defer { window.close() }
  try move(to: placeBesideTheWindow, in: window)
  try inFront(window)
  try expectTold([], to: other)
}

@MainActor
private func expectThePlaceIsForgotten(by other: OtherSide) throws(TestFailure) {
  let window = other.desk.window
  let another = anotherWindow()
  defer {
    another.close()
    window.close()
  }
  try move(to: middleOfThePicture, in: window)
  try inFront(window)
  try expectTold([middle(of: other.desk)], to: other)
  try inFront(another)
  try move(to: placeBesideTheWindow, in: window)
  try inFront(window)
  try expectTold([.left], to: other)
}

@MainActor
private func expectThePressIsForgotten(
  by other: OtherSide, after moves: [NSPoint]
) throws(TestFailure) {
  let window = other.desk.window
  let another = anotherWindow()
  defer {
    another.close()
    window.close()
  }
  window.orderFrontRegardless()
  try inFront(another)
  try press(in: window)
  try expect(window.isKeyWindow, "the press gives the window the keyboard")
  for place in moves {
    try move(to: place, in: window)
  }
  try expectTold([], to: other)
  try inFront(another)
  try expectTold([.left], to: other)
}

@MainActor
private func expectAnActInTheBackIsForgotten(
  by other: OtherSide, _ act: (NSWindow) throws(TestFailure) -> Void, then nextPlace: NSPoint
) throws(TestFailure) {
  let window = other.desk.window
  let another = anotherWindow()
  defer {
    another.close()
    window.close()
  }
  window.orderFrontRegardless()
  try inFront(another)
  try act(window)
  try expect(!window.isKeyWindow, "the act leaves the keyboard where it is")
  try move(to: nextPlace, in: window)
  try expectTold([], to: other)
  try inFront(window)
  let stays = nextPlace == middleOfThePicture
  try expectTold(stays ? [.left, middle(of: other.desk)] : [.left], to: other)
}

@MainActor
private func expectTold(
  _ wanted: [OfThePointer], under cover: NSWindow, to other: OtherSide
) throws(TestFailure) {
  let window = other.desk.window
  defer {
    cover.close()
    window.close()
  }
  let inside = window.convertPoint(toScreen: middleOfThePicture)
  cover.level = .popUpMenu
  cover.setFrameOrigin(
    NSPoint(x: inside.x - cover.frame.width / 2, y: inside.y - cover.frame.height / 2))
  cover.orderFrontRegardless()
  try move(to: middleOfThePicture, in: window)
  try inFront(window)
  try expectTold(wanted, to: other)
}

@MainActor
let testsOfThePointerUnderAWindow = [
  Test("The quick terminal becomes active again and again") { () throws(TestFailure) in
    let main = try OtherSide()
    let desk = deskOfTheQuickTerminal(beside: main)
    try expectThePlaceIsToldEachTime(to: try OtherSide(of: desk, main.clipboard))
  },
  Test("The main window becomes active again and again") { () throws(TestFailure) in
    try expectThePlaceIsToldEachTime(to: try mainWindowOfTheActiveApp())
  },
  Test("The app starts after the quick terminal opened") { () throws(TestFailure) in
    let main = try OtherSide()
    let desk = deskOfTheQuickTerminal(beside: main)
    defer { desk.window.close() }
    try move(to: middleOfThePicture, in: desk.window)
    desk.window.makeKeyAndOrderFront(nil)
    let other = try OtherSide(of: desk, main.clipboard)
    try expectTold([middle(of: desk)], to: other)
  },
  Test("The pointer stands beside the main window") { () throws(TestFailure) in
    try expectNoPlaceBeside(try mainWindowOfTheActiveApp())
  },
  Test("The pointer stands beside the quick terminal") { () throws(TestFailure) in
    let main = try OtherSide()
    let desk = deskOfTheQuickTerminal(beside: main)
    try expectNoPlaceBeside(try OtherSide(of: desk, main.clipboard))
  },
  Test("The pointer leaves a window that is not active") { () throws(TestFailure) in
    try expectThePlaceIsForgotten(by: try mainWindowOfTheActiveApp())
  },
  Test("Another window takes the keyboard right after the press that made this one active") {
    () throws(TestFailure) in
    try expectThePressIsForgotten(by: try mainWindowOfTheActiveApp(), after: [])
  },
  Test("The first move after the press that made the window active leads out of it") {
    () throws(TestFailure) in
    try expectThePressIsForgotten(
      by: try mainWindowOfTheActiveApp(), after: [placeBesideTheWindow])
  },
  Test("The right button is pressed in a window that is not active") { () throws(TestFailure) in
    try expectAnActInTheBackIsForgotten(
      by: try mainWindowOfTheActiveApp(), pressTheRightButton, then: placeBesideTheWindow)
  },
  Test("The wheel turns in a window that is not active") { () throws(TestFailure) in
    try expectAnActInTheBackIsForgotten(
      by: try mainWindowOfTheActiveApp(), turnTheWheel, then: placeBesideTheWindow)
  },
  Test("The pointer stays where the right button was pressed in a window that is not active") {
    () throws(TestFailure) in
    try expectAnActInTheBackIsForgotten(
      by: try mainWindowOfTheActiveApp(), pressTheRightButton, then: middleOfThePicture)
  },
  Test("Another window covers the place of the pointer") { () throws(TestFailure) in
    try expectTold([], under: anotherWindow(), to: try mainWindowOfTheActiveApp())
  },
  Test("Another window covers the place of the pointer on the quick terminal") {
    () throws(TestFailure) in
    let main = try OtherSide()
    let desk = deskOfTheQuickTerminal(beside: main)
    try expectTold(
      [], under: anotherWindow(), to: try OtherSide(of: desk, main.clipboard))
  },
  Test("A window that lets presses through covers the place of the pointer") {
    () throws(TestFailure) in
    let main = try mainWindowOfTheActiveApp()
    let cover = anotherWindow()
    cover.ignoresMouseEvents = true
    try expectTold([middle(of: main.desk)], under: cover, to: main)
  },
]
