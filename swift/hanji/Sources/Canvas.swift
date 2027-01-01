import AppKit

final class Canvas: NSView {
  private var painter = Painter(scale: 1)
  private var picture: Picture?
  private var talk: Talk?
  private var input: Input?
  private var numberOfTheFirstClick: Int?
  private var knowsThePointer = false
  private(set) var shape = ShapeOfTheMouse.arrow
  private(set) var isStill = false

  func join(_ talk: Talk, _ input: Input) {
    self.talk = talk
    self.input = input
    trackingAreas.forEach(removeTrackingArea)
    addTrackingArea(
      NSTrackingArea(
        rect: .zero,
        options: [.mouseMoved, .mouseEnteredAndExited, .activeInKeyWindow, .inVisibleRect],
        owner: self, userInfo: nil))
  }

  var metrics: Metrics { painter.metrics }
  var cell: CellSize { painter.cell }
  var isEmpty: Bool { picture == nil }

  func cell(at scale: CGFloat) -> CellSize {
    painter.fonts.cell(at: scale)
  }

  func use(_ settings: FontSettings) {
    painter.use(settings)
  }

  func use(scale: CGFloat) {
    painter.use(scale: scale)
    needsDisplay = true
  }

  func use(_ shape: ShapeOfTheMouse, in window: NSWindow) {
    self.shape = shape
    window.invalidateCursorRects(for: self)
  }

  override func resetCursorRects() {
    addCursorRect(bounds, cursor: shape.cursor)
  }

  func show(_ picture: Picture) {
    self.picture = picture
    isStill = false
    needsDisplay = true
  }

  func moveTheInputToItsPlace() {
    if let place = painter.inputPlace {
      input?.stand(
        at: CGRect(
          x: place.minX, y: bounds.height - place.maxY, width: place.width, height: place.height),
        font: painter.fonts.first.font)
    }
  }

  func forget() {
    picture = nil
    painter.forgetTexts()
  }

  func letGoOfTheSurface() {
    layer?.contents = nil
    isStill = false
  }

  func putAStillImageInPlaceOfTheSurface() {
    guard !isEmpty, let image = bitmapImageRepForCachingDisplay(in: bounds) else {
      letGoOfTheSurface()
      return
    }
    cacheDisplay(in: bounds, to: image)
    layer?.contents = image.cgImage
    isStill = true
  }

  override func draw(_ dirtyRect: NSRect) {
    guard let context = NSGraphicsContext.current?.cgContext, let picture else {
      return
    }
    painter.draw(
      picture, on: Surface(context: context, size: bounds.size, scale: painter.cell.scale))
  }

  override func acceptsFirstMouse(for event: NSEvent?) -> Bool {
    numberOfTheFirstClick = event?.eventNumber
    return true
  }

  override func mouseDown(with event: NSEvent) {
    press(event)
  }

  override func rightMouseDown(with event: NSEvent) {
    press(event)
  }

  override func otherMouseDown(with event: NSEvent) {
    press(event)
  }

  override func mouseUp(with event: NSEvent) {
    tell(.release, event)
  }

  override func rightMouseUp(with event: NSEvent) {
    tell(.release, event)
  }

  override func otherMouseUp(with event: NSEvent) {
    tell(.release, event)
  }

  override func mouseDragged(with event: NSEvent) {
    tell(.drag, event)
  }

  override func rightMouseDragged(with event: NSEvent) {
    tell(.drag, event)
  }

  override func otherMouseDragged(with event: NSEvent) {
    tell(.drag, event)
  }

  override func mouseMoved(with event: NSEvent) {
    tell(.motion, event)
  }

  override func mouseEntered(with event: NSEvent) {
    tell(.motion, event)
  }

  override func mouseExited(with event: NSEvent) {
    forgetThePointer()
  }

  func forgetThePointer() {
    guard knowsThePointer else {
      return
    }
    knowsThePointer = false
    talk?.tell(.pointerLeft)
  }

  override func scrollWheel(with event: NSEvent) {
    knowsThePointer = true
    talk?.tell(
      .wheel(
        WheelFacts(
          place: place(of: event), flags: event.modifierFlags.told,
          right: event.scrollingDeltaX, down: event.scrollingDeltaY,
          isInPoints: event.hasPreciseScrollingDeltas)))
  }

  private func press(_ event: NSEvent) {
    input?.endTheComposition()
    let activates = event.eventNumber == numberOfTheFirstClick
    numberOfTheFirstClick = nil
    tell(activates ? .pressThatActivates : .press, event)
  }

  private func tell(_ phase: MousePhase, _ event: NSEvent) {
    knowsThePointer = true
    talk?.tell(
      .mouse(
        MouseFacts(
          phase: phase, button: UInt8(clamping: event.buttonNumber),
          clicks: phase == .motion ? 0 : UInt8(clamping: event.clickCount),
          flags: event.modifierFlags.told, place: place(of: event),
          milliseconds: UInt64(event.timestamp * 1000))))
  }

  private func place(of event: NSEvent) -> CGPoint {
    let place = convert(event.locationInWindow, from: nil)
    return CGPoint(x: place.x, y: bounds.height - place.y)
  }
}

extension NSEvent.ModifierFlags {
  var told: UInt32 { UInt32(truncatingIfNeeded: rawValue) }
}
