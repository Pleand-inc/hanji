import AppKit

private let secondsForMacOS = 1.5
private let secondsUntilTheMemoryIsBack = 13.0
private let secondsBetweenTwoLooks = 0.1
private let bytesOfAPixel: CGFloat = 4
private let shareThatIsNoSurface = 0.5
private let categoriesOfSurfaces = ["IOSurface", "Owned physical footprint (unmapped)"]

@MainActor
func pass(_ seconds: Double) {
  let application = NSApplication.shared
  let end = Date(timeIntervalSinceNow: seconds)
  while Date.now < end {
    autoreleasepool {
      if let event = application.nextEvent(
        matching: .any, until: end, inMode: .default, dequeue: true)
      {
        application.sendEvent(event)
      }
    }
  }
}

@MainActor
private func passUntil(
  _ holds: () throws(TestFailure) -> Bool
) throws(TestFailure) -> Bool {
  let end = Date(timeIntervalSinceNow: secondsUntilTheMemoryIsBack)
  while Date.now < end {
    if try holds() {
      return true
    }
    pass(secondsBetweenTwoLooks)
  }
  return try holds()
}

private func bytesOfSurfaces() throws(TestFailure) -> Int {
  let reading = Process()
  let output = Pipe()
  reading.executableURL = URL(filePath: "/usr/bin/footprint")
  reading.arguments = ["--format", "bytes", "--pid", String(getpid())]
  reading.standardOutput = output
  do {
    try reading.run()
  } catch {
    throw .notStarted(error)
  }
  let printed = String(
    decoding: output.fileHandleForReading.readDataToEndOfFile(), as: UTF8.self)
  let rows = printed.split(separator: "\n")
  try expect(rows.contains { $0.hasSuffix(" TOTAL") }, "footprint lists the memory: \(printed)")
  let ofSurfaces = rows.filter { row in
    categoriesOfSurfaces.contains { row.hasSuffix(" \($0)") }
  }
  return ofSurfaces.compactMap { $0.split(separator: " ").first.flatMap { Int($0) } }
    .reduce(0, +)
}

@MainActor
private struct ShownWindow {
  let desk: Desk
  private let other: OtherSide

  init() throws(TestFailure) {
    other = try OtherSide()
    desk = other.desk
    let screen = try present(
      NSScreen.screens.max { $0.backingScaleFactor < $1.backingScaleFactor }, "a screen")
    desk.window.setFrameOrigin(screen.visibleFrame.origin)
    try expect(
      try passUntil { () throws(TestFailure) in try heldSurfaces() < shareThatIsNoSurface },
      "the windows of the tests before gave their surfaces back")
    desk.window.level = .floating
    desk.window.orderFrontRegardless()
    pass(secondsForMacOS)
    try expect(desk.window.occlusionState.contains(.visible), "the window is seen")
    var sheet = Sheet(1200, 800)
    sheet.fill(CGRect(x: 0, y: 0, width: 1200, height: 800), navy)
    sheet.cells(Row("안녕하세요 hanji"))
    desk.carryOut(try order(1, sheet.write))
    pass(secondsForMacOS)
    try expect(try heldSurfaces() >= 1, "the window holds a surface while it is shown")
    try expect(hasDrawn(1), "the window tells that the picture is drawn")
  }

  func heldSurfaces() throws(TestFailure) -> Double {
    let pixels = desk.window.convertToBacking(desk.content.bounds).size
    let surface = Double(pixels.width * pixels.height * bytesOfAPixel)
    return Double(try bytesOfSurfaces()) / surface
  }

  func heldSurfacesOnceHidden() throws(TestFailure) -> Double {
    pass(secondsUntilTheMemoryIsBack)
    let held = try heldSurfaces()
    try expect(!other.told().isEmpty, "the window tells that it is hidden")
    try expect(desk.ending == nil, "the window goes on")
    return held
  }

  func hasDrawn(_ number: UInt32) -> Bool {
    let answer = ToApp.drawn(Answer(number: number, done: true)).message.bytes
    return other.told().range(of: answer) != nil
  }
}

@MainActor
private func shownImage(of canvas: Canvas) throws(TestFailure) -> Picked {
  let bitmap = try present(
    try blank(canvas.bounds.size).retagging(with: .sRGB), "a bitmap in the colours of the window")
  let context = try present(NSGraphicsContext(bitmapImageRep: bitmap), "a place to draw")
  try present(canvas.layer, "the layer of the canvas").render(in: context.cgContext)
  return try Picked(try present(bitmap.tiffRepresentation, "the shown image"))
}

private func expectNoSurface(_ held: Double) throws(TestFailure) {
  try expect(held < shareThatIsNoSurface, "the hidden window holds \(held) surfaces of its size")
}

@MainActor
let testsOfTheMemory = [
  Test("The window is minimised") { () throws(TestFailure) in
    let shown = try ShownWindow()
    shown.desk.carryOut(try order(12) { $0.put(Act.minimise.rawValue) })
    let held = try shown.heldSurfacesOnceHidden()
    let canvas = shown.desk.canvas
    let isWhole = canvas.isStill && shown.desk.content.subviews.contains(canvas)
    shown.desk.window.close()
    try expectNoSurface(held)
    try expect(isWhole, "an image of the whole content waits for the window to come back")
  },
  Test("The window comes back after its memory was given back: it was minimised") {
    () throws(TestFailure) in
    let shown = try ShownWindow()
    let desk = shown.desk
    desk.window.miniaturize(nil)
    pass(secondsForMacOS)
    let image = try shownImage(of: desk.canvas)
    desk.window.deminiaturize(nil)
    pass(secondsForMacOS)
    desk.carryOut(try picture(2))
    pass(secondsForMacOS)
    let isDrawn = shown.hasDrawn(2)
    let isStill = desk.canvas.isStill
    desk.window.close()
    try expect(
      image.at(image.width / 2, image.height / 2),
      is: Pixel(red: 0x12, green: 0x34, blue: 0x56, alpha: 0xFF))
    try expect(Set(image.pixels).count > 1, "the image holds the text as well")
    try expect(isDrawn && !isStill, "the next picture takes the place of the image")
  },
  Test("The window is hidden in another way: it is closed") { () throws(TestFailure) in
    let shown = try ShownWindow()
    shown.desk.carryOut(try order(12) { $0.put(Act.close.rawValue) })
    try expectNoSurface(try shown.heldSurfacesOnceHidden())
  },
  Test("The window is hidden in another way: its app is hidden") { () throws(TestFailure) in
    let shown = try ShownWindow()
    let application = NSApplication.shared
    application.delegate = shown.desk
    application.hide(nil)
    let held = try shown.heldSurfacesOnceHidden()
    application.unhideWithoutActivation()
    application.delegate = nil
    shown.desk.window.close()
    try expectNoSurface(held)
  },
]
