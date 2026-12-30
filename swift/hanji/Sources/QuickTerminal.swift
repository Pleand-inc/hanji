import AppKit

extension NSScreen {
  static var inUse: NSScreen? {
    main ?? screens.first { NSMouseInRect(NSEvent.mouseLocation, $0.frame, false) }
  }

  var number: NSNumber? {
    deviceDescription[NSDeviceDescriptionKey("NSScreenNumber")] as? NSNumber
  }
}

final class PanelForTheKeyboard: NSPanel {
  override var canBecomeKey: Bool { true }
}

@MainActor
final class QuickTerminal: NSObject {
  let panel: NSPanel
  private(set) var desk: Desk?
  private var options: QuickTerminalOptions?
  private var place: PlaceAtAnEdge?
  private var presses = Presses()
  private var screen: NSNumber?
  private var keysPressedHere: Set<UInt16> = []
  private var keyThatHides: UInt16?
  private let key: () -> KeyOfTheService?

  init(key: @escaping () -> KeyOfTheService?) {
    self.key = key
    panel = PanelForTheKeyboard(
      contentRect: .zero, styleMask: [.borderless, .nonactivatingPanel], backing: .buffered,
      defer: false)
    super.init()
    panel.level = .floating
    panel.collectionBehavior = [.canJoinAllSpaces, .fullScreenAuxiliary, .ignoresCycle]
    panel.animationBehavior = .none
    panel.hidesOnDeactivate = false
    panel.canHide = false
    panel.isMovable = false
    panel.isExcludedFromWindowsMenu = true
    panel.isReleasedWhenClosed = false
  }

  var hasAKeyOfMacOS: Bool { key() != nil }

  var hasTheKeyboard: Bool { presses.stage == .withTheKeyboard }

  func start(beside main: Desk) {
    let desk = Desk(of: self, beside: main)
    self.desk = desk
    desk.watch()
    let center = NotificationCenter.default
    center.addObserver(
      self, selector: #selector(screensChanged),
      name: NSApplication.didChangeScreenParametersNotification, object: nil)
    center.addObserver(
      self, selector: #selector(theKeyboardCame), name: NSWindow.didBecomeKeyNotification,
      object: panel)
    center.addObserver(
      self, selector: #selector(theKeyboardWent), name: NSWindow.didResignKeyNotification,
      object: panel)
  }

  func use(_ options: QuickTerminalOptions) {
    self.options = options
  }

  func takes(_ event: NSEvent) -> Bool {
    if event.type == .keyUp {
      return takesTheRelease(of: event.keyCode)
    }
    guard event.type == .keyDown else {
      return false
    }
    return event.isARepeat ? !keysPressedHere.contains(event.keyCode) : takesThePress(event)
  }

  private func takesThePress(_ event: NSEvent) -> Bool {
    guard isTheKey(event) else {
      keysPressedHere.insert(event.keyCode)
      return false
    }
    keysPressedHere.remove(event.keyCode)
    if hasTheKeyboard {
      keyThatHides = event.keyCode
    } else {
      press()
    }
    return true
  }

  private func takesTheRelease(of code: UInt16) -> Bool {
    if code == keyThatHides {
      keyThatHides = nil
      press()
    }
    return keysPressedHere.remove(code) == nil
  }

  private func isTheKey(_ event: NSEvent) -> Bool {
    let mayBeIt = !event.modifierFlags.isDisjoint(with: [.command, .option, .control, .function])
    return mayBeIt && key()?.isPressed(by: event) == true
  }

  @objc func press() {
    if options != nil {
      carryOut(presses.press())
    }
  }

  func hide() {
    carryOut(presses.leave())
  }

  func hideUnlessItsScreen(isAmong numbers: [NSNumber]) {
    if let screen, !numbers.contains(screen) {
      hide()
    }
  }

  func standWithItsFont() {
    if panel.isVisible, let shownOn = NSScreen.screens.first(where: { $0.number == screen }) {
      stand(on: shownOn)
    }
  }

  @objc private func screensChanged() {
    hideUnlessItsScreen(isAmong: NSScreen.screens.compactMap(\.number))
  }

  @objc private func theKeyboardCame() {
    keysPressedHere = []
    presses.theKeyboardCame()
    desk?.hangTheMenuBar()
  }

  @objc private func theKeyboardWent() {
    keyThatHides = nil
    if let options {
      carryOut(presses.theKeyboardWent(hidesWithoutIt: options.hidesWithoutTheKeyboard))
    }
  }

  private func carryOut(_ order: Presses.Order?) {
    switch order {
    case nil: break
    case .show:
      place = options?.place
      comeToTheFront()
    case .askForTheKeyboard: comeToTheFront()
    case .hide:
      desk?.input.endTheComposition()
      panel.orderOut(nil)
    }
    desk?.hangTheMenuBar()
    desk?.tellTheState()
  }

  private func comeToTheFront() {
    if let screen = NSScreen.inUse {
      stand(on: screen)
    }
    panel.makeKeyAndOrderFront(nil)
    desk?.startTheAppUnlessItRuns()
  }

  private func stand(on screen: NSScreen) {
    guard let desk, let place else {
      return
    }
    self.screen = screen.number
    let cell = desk.canvas.cell(at: screen.backingScaleFactor)
    panel.setFrame(place.frame(in: screen.visibleFrame, withRoomFor: cell), display: false)
  }
}
