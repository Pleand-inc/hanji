import AppKit

private let secondsForTheShape = 0.5
private let sizeOfThePicture = NSSize(width: 300, height: 200)
private let middleOfThePicture = NSPoint(x: 150, y: 100)
private let heightOfARow: CGFloat = 20
private let pointsBelowTheTopOfTheTitle: CGFloat = 10
private let pointsOfAMove: CGFloat = 3
private let pointsBesideTheWindow: CGFloat = 40

@MainActor
private func shapeOnTheScreen() -> ShapeOfTheMouse? {
  let shown = NSCursor.currentSystem
  return [ShapeOfTheMouse.arrow, .hand, .text].first { shape in
    shape.cursor.image.size == shown?.image.size && shape.cursor.hotSpot == shown?.hotSpot
  }
}

@MainActor
private func move(to place: NSPoint, in window: NSWindow) throws(TestFailure) {
  let screen = try present(NSScreen.screens.first, "the first screen")
  let onTheScreen = window.convertPoint(toScreen: place)
  let event = CGEvent(
    mouseEventSource: nil, mouseType: .mouseMoved,
    mouseCursorPosition: CGPoint(x: onTheScreen.x, y: screen.frame.maxY - onTheScreen.y),
    mouseButton: .left)
  try present(event, "an event of the mouse").post(tap: .cghidEventTap)
  pass(secondsForTheShape)
}

@MainActor
private struct PointedWindow {
  let window = PanelForTheKeyboard(
    contentRect: NSRect(origin: .zero, size: sizeOfThePicture),
    styleMask: [.titled, .resizable, .nonactivatingPanel], backing: .buffered, defer: false)
  let canvas = Canvas(frame: NSRect(origin: .zero, size: sizeOfThePicture))
  let input = Input(frame: .zero)

  init() throws(TestFailure) {
    let content = NSView(frame: canvas.frame)
    content.addSubview(canvas)
    content.addSubview(input)
    window.contentView = content
    window.isReleasedWhenClosed = false
    window.center()
    window.makeKeyAndOrderFront(nil)
    pass(secondsForTheShape)
    try expect(window.isKeyWindow, "the window has the keyboard")
    try move(to: middleOfThePicture, in: window)
  }

  func show(_ shape: ShapeOfTheMouse) {
    canvas.use(shape, in: window)
    pass(secondsForTheShape)
  }
}

@MainActor
private func inAPointedWindow(
  _ look: (PointedWindow) throws(TestFailure) -> Void
) throws(TestFailure) {
  let pointed = try PointedWindow()
  defer { pointed.window.close() }
  try look(pointed)
}

@MainActor
private func lookAt(_ name: String, _ desk: Desk) throws(TestFailure) {
  let window = desk.window
  for shape in [ShapeOfTheMouse.hand, .text] {
    try move(to: middleOfThePicture, in: window)
    desk.carryOut(try order(28) { $0.put(shape.rawValue) })
    pass(secondsForTheShape)
    let atOnce = shapeOnTheScreen()
    try move(to: NSPoint(x: 156, y: 100), in: window)
    let later = shapeOnTheScreen()
    window.makeKey()
    window.invalidateCursorRects(for: desk.canvas)
    pass(secondsForTheShape)
    let again = shapeOnTheScreen()
    print(
      "look \(name) \(shape), kept \(desk.canvas.shape): active \(NSApplication.shared.isActive) at once \(String(describing: atOnce)), later \(String(describing: later)), again \(String(describing: again)); key \(window.isKeyWindow) shown \(window.isVisible) frame \(window.frame) canvas \(desk.canvas.frame) content \(window.contentView?.frame ?? .zero) rects \(window.areCursorRectsEnabled) hidden \(desk.canvas.isHiddenOrHasHiddenAncestor) under \(String(describing: NSWindow.windowNumber(at: NSEvent.mouseLocation, belowWindowWithWindowNumber: 0))) own \(window.windowNumber) pointer \(NSEvent.mouseLocation)"
    )
  }
}

@MainActor
private func lookAtAQuickTerminal(
  _ name: String, _ change: (NSWindow, Desk) -> Void
) throws(TestFailure) {
  let main = try OtherSide()
  let quickTerminal = QuickTerminal { nil }
  let desk = Desk(of: quickTerminal, beside: main.desk)
  let other = try OtherSide(of: desk, main.clipboard)
  change(desk.window, desk)
  desk.window.setFrame(NSRect(x: 100, y: 200, width: 700, height: 400), display: true)
  desk.window.makeKeyAndOrderFront(nil)
  pass(secondsForTheShape)
  try lookAt(name, other.desk)
  desk.window.close()
}

@MainActor
private func lookAtAPressedQuickTerminal() throws(TestFailure) {
  let main = try OtherSide()
  let quickTerminal = QuickTerminal { nil }
  main.desk.stand(beside: quickTerminal)
  main.desk.carryOut(
    try order(27) { writer in
      writer.put(PlaceAtAnEdge(edge: .top, percent: 40).edge.rawValue)
      writer.put(CGFloat(40))
      writer.put(false)
    })
  quickTerminal.press()
  pass(secondsForTheShape)
  try lookAt("pressed", try present(quickTerminal.desk, "the desk"))
  quickTerminal.hide()
}

@MainActor
private func expectTheShapeStays(in desk: Desk) throws(TestFailure) {
  desk.window.makeKeyAndOrderFront(nil)
  defer { desk.window.close() }
  pass(secondsForTheShape)
  try expect(desk.window.isKeyWindow, "the window has the keyboard")
  try expect(desk.window.firstResponder === desk.input, "the input has the keyboard")
  for shape in [ShapeOfTheMouse.hand, .arrow] {
    try move(to: middleOfThePicture, in: desk.window)
    desk.carryOut(try order(28) { $0.put(shape.rawValue) })
    pass(secondsForTheShape)
    for step in 0...2 {
      let across = middleOfThePicture.x + CGFloat(step) * pointsOfAMove
      try move(to: NSPoint(x: across, y: middleOfThePicture.y), in: desk.window)
      try expect(shapeOnTheScreen(), is: shape)
    }
  }
}

@MainActor
let testsOfTheShapeOfTheMouse = [
  Test("Each shape") { () throws(TestFailure) in
    try inAPointedWindow { (pointed) throws(TestFailure) in
      for shape in [ShapeOfTheMouse.hand, .text, .arrow] {
        pointed.show(shape)
        try expect(shapeOnTheScreen(), is: shape)
      }
    }
  },
  Test("Before the first shape") { () throws(TestFailure) in
    try inAPointedWindow { (_) throws(TestFailure) in
      try expect(shapeOnTheScreen(), is: .arrow)
    }
  },
  Test("The title and the edges") { () throws(TestFailure) in
    try inAPointedWindow { (pointed) throws(TestFailure) in
      let frame = pointed.window.frame
      pointed.show(.hand)
      try move(
        to: NSPoint(x: frame.width / 2, y: frame.height - pointsBelowTheTopOfTheTitle),
        in: pointed.window)
      try expect(shapeOnTheScreen(), is: .arrow)
      try move(to: middleOfThePicture, in: pointed.window)
      try expect(shapeOnTheScreen(), is: .hand)
      try move(to: NSPoint(x: frame.width, y: middleOfThePicture.y), in: pointed.window)
      try expect(shapeOnTheScreen(), is: nil)
    }
  },
  Test("The place where a text is typed") { () throws(TestFailure) in
    try inAPointedWindow { (pointed) throws(TestFailure) in
      pointed.input.stand(
        at: CGRect(
          x: 0, y: middleOfThePicture.y - heightOfARow / 2, width: 8, height: heightOfARow),
        font: .systemFont(ofSize: 13))
      pass(secondsForTheShape)
      try expect(shapeOnTheScreen(), is: .arrow)
      pointed.show(.hand)
      try expect(shapeOnTheScreen(), is: .hand)
    }
  },
  Test("The looks") { () throws(TestFailure) in
    try lookAtAQuickTerminal("as it is") { _, _ in }
    try lookAtAQuickTerminal("with a title") { window, _ in
      window.styleMask = [.titled, .resizable, .nonactivatingPanel]
    }
    try lookAtAQuickTerminal("sized by its edges") { window, _ in
      window.styleMask = [.borderless, .resizable, .nonactivatingPanel]
    }
    try lookAtAQuickTerminal("with its title taken out") { window, _ in
      window.styleMask = [.titled, .resizable, .nonactivatingPanel]
      window.styleMask.remove(.titled)
    }
    try lookAtAQuickTerminal("with a hidden title") { window, _ in
      window.styleMask = [.titled, .fullSizeContentView, .nonactivatingPanel]
      window.titleVisibility = .hidden
      window.titlebarAppearsTransparent = true
    }
    try lookAtAQuickTerminal("that may activate the app") { window, _ in
      window.styleMask = [.borderless]
    }
    try lookAtAPressedQuickTerminal()
    NSApplication.shared.activate()
    pass(secondsForTheShape)
    try lookAtAQuickTerminal("of an active app") { _, _ in }
  },
  Test("The pointer moves on") { () throws(TestFailure) in
    let main = try OtherSide()
    let quickTerminal = QuickTerminal { nil }
    let desk = Desk(of: quickTerminal, beside: main.desk)
    let other = try OtherSide(of: desk, main.clipboard)
    desk.window.setFrame(NSRect(x: 100, y: 200, width: 700, height: 400), display: true)
    try expectTheShapeStays(in: other.desk)
  },
  Test("The pointer moves on in the main window") { () throws(TestFailure) in
    let main = try OtherSide()
    NSApplication.shared.activate()
    try expectTheShapeStays(in: main.desk)
  },
  Test("The pointer leaves the picture") { () throws(TestFailure) in
    try inAPointedWindow { (pointed) throws(TestFailure) in
      pointed.show(.hand)
      try move(
        to: NSPoint(x: -pointsBesideTheWindow, y: middleOfThePicture.y), in: pointed.window)
      try expect(shapeOnTheScreen(), is: .arrow)
    }
  },
  Test("The app gives the window a shape") { () throws(TestFailure) in
    let desk = try OtherSide().desk
    try expect(desk.canvas.shape, is: .arrow)
    for shape in [ShapeOfTheMouse.hand, .text, .arrow] {
      desk.carryOut(try order(28) { $0.put(shape.rawValue) })
      try expect(desk.canvas.shape, is: shape)
    }
  },
]
