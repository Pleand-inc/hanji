import AppKit

private let secondsForTheShape = 0.5
private let sizeOfThePicture = NSSize(width: 300, height: 200)
private let middleOfThePicture = NSPoint(x: 150, y: 100)
private let heightOfARow: CGFloat = 20
private let pointsBelowTheTopOfTheTitle: CGFloat = 10

@MainActor
private func shapeOnTheScreen() -> ShapeOfTheMouse? {
  let shown = NSCursor.currentSystem
  return [ShapeOfTheMouse.arrow, .hand, .text].first { shape in
    shape.cursor.image.size == shown?.image.size && shape.cursor.hotSpot == shown?.hotSpot
  }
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
    try move(to: middleOfThePicture)
  }

  func move(to place: NSPoint) throws(TestFailure) {
    let screen = try present(NSScreen.screens.first, "the first screen")
    let onTheScreen = window.convertPoint(toScreen: place)
    let event = CGEvent(
      mouseEventSource: nil, mouseType: .mouseMoved,
      mouseCursorPosition: CGPoint(x: onTheScreen.x, y: screen.frame.maxY - onTheScreen.y),
      mouseButton: .left)
    try present(event, "an event of the mouse").post(tap: .cghidEventTap)
    pass(secondsForTheShape)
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
      try pointed.move(
        to: NSPoint(x: frame.width / 2, y: frame.height - pointsBelowTheTopOfTheTitle))
      try expect(shapeOnTheScreen(), is: .arrow)
      try pointed.move(to: middleOfThePicture)
      try expect(shapeOnTheScreen(), is: .hand)
      try pointed.move(to: NSPoint(x: frame.width, y: middleOfThePicture.y))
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
  Test("The app gives the window a shape") { () throws(TestFailure) in
    let desk = try OtherSide().desk
    try expect(desk.canvas.shape, is: .arrow)
    for shape in [ShapeOfTheMouse.hand, .text, .arrow] {
      desk.carryOut(try order(28) { $0.put(shape.rawValue) })
      try expect(desk.canvas.shape, is: shape)
    }
  },
]
