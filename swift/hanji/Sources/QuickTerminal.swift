import AppKit

extension Notification.Name {
  static let quickTerminalKeyPressed = Notification.Name("hanji.quick-terminal-key-pressed")
}

extension NSScreen {
  static var inUse: NSScreen? {
    main ?? screens.first { NSMouseInRect(NSEvent.mouseLocation, $0.frame, false) }
  }

  var number: NSNumber? {
    deviceDescription[NSDeviceDescriptionKey("NSScreenNumber")] as? NSNumber
  }
}

struct QuickTerminalOptions {
  let place: PlaceAtAnEdge
  let hidesWithoutTheKeyboard: Bool
}

final class PanelForTheKeyboard: NSPanel {
  override var canBecomeKey: Bool { true }
}

@MainActor
final class QuickTerminal: NSObject {
  let panel: NSPanel
  private let options: QuickTerminalOptions
  private var presses = Presses()
  private var screen: NSNumber?
  private var desk: Desk?

  init(_ options: QuickTerminalOptions) {
    self.options = options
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
    panel.delegate = self
  }

  var hasTheKeyboard: Bool { presses.stage == .withTheKeyboard }

  func start(beside desk: Desk) {
    self.desk = desk
    let center = NotificationCenter.default
    center.addObserver(
      self, selector: #selector(press), name: .quickTerminalKeyPressed, object: nil)
    center.addObserver(
      self, selector: #selector(screensChanged),
      name: NSApplication.didChangeScreenParametersNotification, object: nil)
  }

  @objc func press() {
    carryOut(presses.press())
  }

  func hide() {
    carryOut(presses.leave())
  }

  func hideUnlessItsScreen(isAmong numbers: [NSNumber]) {
    if let screen, !numbers.contains(screen) {
      hide()
    }
  }

  @objc private func screensChanged() {
    hideUnlessItsScreen(isAmong: NSScreen.screens.compactMap(\.number))
  }

  private func carryOut(_ order: Presses.Order?) {
    switch order {
    case nil: break
    case .show, .askForTheKeyboard:
      standOnTheScreenInUse()
      panel.makeKeyAndOrderFront(nil)
    case .hide: panel.orderOut(nil)
    }
    desk?.hangTheMenuBar()
  }

  private func standOnTheScreenInUse() {
    guard let screen = NSScreen.inUse else {
      return
    }
    self.screen = screen.number
    let cell = Fonts(families: [], size: sizeWithoutASetting).cell(at: screen.backingScaleFactor)
    panel.setFrame(
      options.place.frame(in: screen.visibleFrame, withRoomFor: cell), display: false)
  }
}

extension QuickTerminal: NSWindowDelegate {
  func windowDidBecomeKey(_ notification: Notification) {
    presses.theKeyboardCame()
    desk?.hangTheMenuBar()
  }

  func windowDidResignKey(_ notification: Notification) {
    carryOut(presses.theKeyboardWent(hidesWithoutIt: options.hidesWithoutTheKeyboard))
  }
}
