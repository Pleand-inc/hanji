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
  private(set) var desk: Desk?
  private let options: QuickTerminalOptions
  private var presses = Presses()
  private var screen: NSNumber?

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
  }

  var hasTheKeyboard: Bool { presses.stage == .withTheKeyboard }

  func start(beside main: Desk) {
    let desk = Desk(of: self, beside: main)
    self.desk = desk
    desk.watch()
    let center = NotificationCenter.default
    center.addObserver(
      self, selector: #selector(press), name: .quickTerminalKeyPressed, object: nil)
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

  func standWithItsFont() {
    if panel.isVisible, let shownOn = NSScreen.screens.first(where: { $0.number == screen }) {
      stand(on: shownOn)
    }
  }

  @objc private func screensChanged() {
    hideUnlessItsScreen(isAmong: NSScreen.screens.compactMap(\.number))
  }

  @objc private func theKeyboardCame() {
    presses.theKeyboardCame()
    desk?.hangTheMenuBar()
  }

  @objc private func theKeyboardWent() {
    carryOut(presses.theKeyboardWent(hidesWithoutIt: options.hidesWithoutTheKeyboard))
  }

  private func carryOut(_ order: Presses.Order?) {
    switch order {
    case nil: break
    case .show, .askForTheKeyboard:
      if let screen = NSScreen.inUse {
        stand(on: screen)
      }
      panel.makeKeyAndOrderFront(nil)
      desk?.startTheAppUnlessItRuns()
    case .hide:
      desk?.input.endTheComposition()
      panel.orderOut(nil)
    }
    desk?.hangTheMenuBar()
    desk?.tellTheState()
  }

  private func stand(on screen: NSScreen) {
    guard let desk else {
      return
    }
    self.screen = screen.number
    let cell = desk.canvas.cell(at: screen.backingScaleFactor)
    panel.setFrame(
      options.place.frame(in: screen.visibleFrame, withRoomFor: cell), display: false)
  }
}
