import AppKit

private let secondsForTheKeyboard = 0.5
private let edgeOfTheOptions = PlaceAtAnEdge(edge: .top, percent: 40)

@MainActor
private struct Scene {
  let other: OtherSide
  let quickTerminal: QuickTerminal

  var panel: NSPanel { quickTerminal.panel }
  var desk: Desk { other.desk }

  init(hidesWithoutTheKeyboard: Bool = true) throws(TestFailure) {
    other = try OtherSide()
    quickTerminal = QuickTerminal { KeyOfTheService(written: "^~k") }
    other.desk.stand(beside: quickTerminal)
    try use(edgeOfTheOptions, hidesWithoutTheKeyboard: hidesWithoutTheKeyboard)
  }

  func use(
    _ place: PlaceAtAnEdge, hidesWithoutTheKeyboard: Bool = true
  ) throws(TestFailure) {
    desk.carryOut(
      try order(27) { writer in
        writer.put(place.edge.rawValue)
        writer.put(CGFloat(place.percent))
        writer.put(hidesWithoutTheKeyboard)
      })
  }

  func expectAt(_ place: PlaceAtAnEdge) throws(TestFailure) {
    let screen = try present(NSScreen.main, "the screen with the keyboard")
    let cell = Fonts(families: [], size: 14).cell(at: screen.backingScaleFactor)
    try expect(panel.frame, is: place.frame(in: screen.visibleFrame, withRoomFor: cell))
  }

  func press() {
    quickTerminal.press()
    pass(secondsForTheKeyboard)
  }

  func leave() {
    quickTerminal.hide()
    NotificationCenter.default.removeObserver(quickTerminal)
    desk.window.close()
  }

  func expectTaken(_ event: NSEvent) throws(TestFailure) {
    try expect(quickTerminal.takes(event), "hanji takes the key")
  }

  func expectShown(withTheKeyboard hasIt: Bool) throws(TestFailure) {
    try expect(panel.isVisible, "the quick terminal is shown")
    try expect(panel.isKeyWindow, is: hasIt)
  }
}

@MainActor
private func windowThatTakesTheKeyboard() -> NSPanel {
  let window = PanelForTheKeyboard(
    contentRect: NSRect(x: 0, y: 0, width: 200, height: 100),
    styleMask: [.borderless, .nonactivatingPanel], backing: .buffered, defer: false)
  window.isReleasedWhenClosed = false
  window.makeKeyAndOrderFront(nil)
  pass(secondsForTheKeyboard)
  return window
}

@MainActor
private func inAScene(
  hidesWithoutTheKeyboard: Bool = true, _ look: (Scene) throws(TestFailure) -> Void
) throws(TestFailure) {
  let scene = try Scene(hidesWithoutTheKeyboard: hidesWithoutTheKeyboard)
  defer { scene.leave() }
  try look(scene)
}

private let key = KeyToPress(code: 40, letters: "k", flags: [.control, .option])
private let keyWithoutModifiers = KeyToPress(code: 40, letters: "k", flags: [])

private func withoutUse(_ keys: [String]) -> ToApp {
  .theKeysNotTaken(KeysNotTaken(ofOtherPrograms: [], withoutUse: keys))
}

private func orderToTakeTheKey(written: String) throws(TestFailure) -> FromApp {
  try order(26) { writer in
    writer.put(UInt16(1))
    writer.put(written)
    writer.put(key.flags.told)
    writer.put(false)
    writer.put(key.code)
  }
}

@MainActor
let testsOfTheQuickTerminal = [
  Test("The person gives the service a key and takes it away") { () throws(TestFailure) in
    var key: KeyOfTheService?
    let other = try OtherSide()
    defer { other.desk.window.close() }
    other.desk.stand(beside: QuickTerminal { key })
    other.desk.carryOut(try orderToTakeTheKey(written: "global:ctrl+opt+k"))
    try other.expectTold([withoutUse(["global:ctrl+opt+k"])])
    key = KeyOfTheService(written: "^~k")
    other.desk.windowDidBecomeKey(Notification(name: NSWindow.didBecomeKeyNotification))
    try other.expectTold([withoutUse([])])
    key = nil
    other.desk.windowDidBecomeKey(Notification(name: NSWindow.didBecomeKeyNotification))
    try other.expectTold([withoutUse(["global:ctrl+opt+k"])])
  },
  Test("The service has a key at the start") { () throws(TestFailure) in
    try inAScene { scene throws(TestFailure) in
      scene.desk.carryOut(try orderToTakeTheKey(written: "global:f5"))
      try scene.other.expectTold([withoutUse([])])
    }
  },
  Test("The configuration binds the same key") { () throws(TestFailure) in
    try inAScene { scene throws(TestFailure) in
      try scene.expectTaken(try key.event())
      pass(secondsForTheKeyboard)
      try scene.expectShown(withTheKeyboard: true)
      try scene.expectTaken(try key.event(as: .keyUp))
      try scene.expectShown(withTheKeyboard: true)
    }
  },
  Test("The key is held while it hides on macOS") { () throws(TestFailure) in
    try inAScene { scene throws(TestFailure) in
      scene.press()
      try scene.expectTaken(try key.event())
      try scene.expectTaken(try key.event(isARepeat: true))
      try scene.expectShown(withTheKeyboard: true)
      try scene.expectTaken(try key.event(as: .keyUp))
      try expect(!scene.panel.isVisible, "the quick terminal is hidden")
    }
  },
  Test("A modifier is let go before the key") { () throws(TestFailure) in
    try inAScene { scene throws(TestFailure) in
      scene.press()
      try scene.expectTaken(try key.event())
      try scene.expectTaken(try keyWithoutModifiers.event(isARepeat: true))
      try scene.expectShown(withTheKeyboard: true)
      try scene.expectTaken(try keyWithoutModifiers.event(as: .keyUp))
      try expect(!scene.panel.isVisible, "the quick terminal is hidden")
    }
  },
  Test("The key is still held when the quick terminal comes from another app") {
    () throws(TestFailure) in
    try inAScene { scene throws(TestFailure) in
      scene.press()
      try scene.expectTaken(try keyWithoutModifiers.event(isARepeat: true))
      try scene.expectTaken(try keyWithoutModifiers.event(as: .keyUp))
      try scene.expectShown(withTheKeyboard: true)
    }
  },
  Test("Another key is held in the quick terminal") { () throws(TestFailure) in
    try inAScene { scene throws(TestFailure) in
      scene.press()
      let events = [
        try keyWithoutModifiers.event(), try keyWithoutModifiers.event(isARepeat: true),
        try keyWithoutModifiers.event(as: .keyUp),
      ]
      try expect(events.map(scene.quickTerminal.takes), is: [false, false, false])
    }
  },
  Test("The keyboard goes while the key is held") { () throws(TestFailure) in
    try inAScene(hidesWithoutTheKeyboard: false) { scene throws(TestFailure) in
      scene.press()
      try scene.expectTaken(try key.event())
      let window = windowThatTakesTheKeyboard()
      defer { window.close() }
      try scene.expectTaken(try key.event(as: .keyUp))
      try scene.expectShown(withTheKeyboard: false)
    }
  },
  Test("The second press") { () throws(TestFailure) in
    try inAScene { scene throws(TestFailure) in
      scene.press()
      try scene.expectShown(withTheKeyboard: true)
      scene.press()
      try expect(!scene.panel.isVisible, "the quick terminal is hidden")
    }
  },
  Test("Two presses before the quick terminal is in view") { () throws(TestFailure) in
    try inAScene { scene throws(TestFailure) in
      scene.quickTerminal.press()
      scene.quickTerminal.press()
      try expect(!scene.panel.isVisible, "the quick terminal is hidden")
      pass(secondsForTheKeyboard)
      try expect(!scene.panel.isVisible, "it does not come into view later")
    }
  },
  Test("The main window is minimised") { () throws(TestFailure) in
    try inAScene { scene throws(TestFailure) in
      scene.desk.carryOut(try order(24) { $0.put(false) })
      scene.desk.window.miniaturize(nil)
      pass(secondsForTheKeyboard)
      scene.press()
      try scene.expectShown(withTheKeyboard: true)
      try expect(scene.desk.window.isMiniaturized, "the main window is still minimised")
    }
  },
  Test("The main window is closed on macOS") { () throws(TestFailure) in
    try inAScene { scene throws(TestFailure) in
      scene.desk.carryOut(try order(24) { $0.put(false) })
      scene.desk.window.close()
      scene.press()
      try scene.expectShown(withTheKeyboard: true)
      try expect(!scene.desk.window.isVisible, "the main window stays closed")
    }
  },
  Test("A click into another window") { () throws(TestFailure) in
    try inAScene { scene throws(TestFailure) in
      scene.press()
      let window = windowThatTakesTheKeyboard()
      defer { window.close() }
      try expect(!scene.panel.isVisible, "the quick terminal is hidden")
      try expect(window.isKeyWindow, "the window that got the keyboard keeps it")
    }
  },
  Test("The option is off") { () throws(TestFailure) in
    try inAScene(hidesWithoutTheKeyboard: false) { scene throws(TestFailure) in
      scene.press()
      let window = windowThatTakesTheKeyboard()
      defer { window.close() }
      try scene.expectShown(withTheKeyboard: false)
      try expect(window.isKeyWindow, "the other window has the keyboard")
      try expect(scene.panel.level > .normal, "it stands above the windows of other apps")
    }
  },
  Test("The person went to another app") { () throws(TestFailure) in
    try inAScene(hidesWithoutTheKeyboard: false) { scene throws(TestFailure) in
      scene.press()
      let window = windowThatTakesTheKeyboard()
      defer { window.close() }
      scene.press()
      try scene.expectShown(withTheKeyboard: true)
    }
  },
  Test("The quick terminal is hidden without the keyboard") { () throws(TestFailure) in
    try inAScene(hidesWithoutTheKeyboard: false) { scene throws(TestFailure) in
      scene.press()
      let window = windowThatTakesTheKeyboard()
      defer { window.close() }
      scene.quickTerminal.hideUnlessItsScreen(isAmong: [])
      pass(secondsForTheKeyboard)
      try expect(!scene.panel.isVisible, "the quick terminal is hidden")
      try expect(window.isKeyWindow, "the other window still has the keyboard")
    }
  },
  Test("The cable of the screen is pulled") { () throws(TestFailure) in
    try inAScene { scene throws(TestFailure) in
      let numbers = NSScreen.screens.compactMap(\.number)
      scene.press()
      scene.quickTerminal.hideUnlessItsScreen(isAmong: numbers)
      try scene.expectShown(withTheKeyboard: true)
      scene.quickTerminal.hideUnlessItsScreen(isAmong: [])
      try expect(!scene.panel.isVisible, "the quick terminal is hidden first")
      scene.press()
      try scene.expectShown(withTheKeyboard: true)
    }
  },
  Test("The pointer is on another screen") { () throws(TestFailure) in
    try inAScene { scene throws(TestFailure) in
      scene.press()
      try scene.expectAt(edgeOfTheOptions)
    }
  },
  Test("The file is saved while the quick terminal is shown") { () throws(TestFailure) in
    try inAScene { scene throws(TestFailure) in
      let edgeOfTheFile = PlaceAtAnEdge(edge: .bottom, percent: 20)
      scene.press()
      try scene.use(edgeOfTheFile)
      scene.quickTerminal.standWithItsFont()
      try scene.expectAt(edgeOfTheOptions)
      scene.press()
      try expect(!scene.panel.isVisible, "the first press hides it")
      scene.press()
      try scene.expectAt(edgeOfTheFile)
    }
  },
  Test("Hiding without the keyboard is chosen while the quick terminal is shown") {
    () throws(TestFailure) in
    try inAScene { scene throws(TestFailure) in
      scene.press()
      try scene.use(edgeOfTheOptions, hidesWithoutTheKeyboard: false)
      let window = windowThatTakesTheKeyboard()
      defer { window.close() }
      try scene.expectShown(withTheKeyboard: false)
    }
  },
  Test("Another app is active") { () throws(TestFailure) in
    try inAScene { scene throws(TestFailure) in
      let active = NSWorkspace.shared.frontmostApplication
      scene.press()
      try scene.expectShown(withTheKeyboard: true)
      try expect(NSWorkspace.shared.frontmostApplication, is: active)
    }
  },
  Test("What is around the terminal") { () throws(TestFailure) in
    try inAScene { scene throws(TestFailure) in
      try expect(scene.panel.styleMask, is: [.borderless, .nonactivatingPanel])
    }
  },
  Test("A drag inside it") { () throws(TestFailure) in
    try inAScene { scene throws(TestFailure) in
      try expect(!scene.panel.isMovable, "the person cannot move it")
    }
  },
  Test("A drag at its edge") { () throws(TestFailure) in
    try inAScene { scene throws(TestFailure) in
      try expect(!scene.panel.styleMask.contains(.resizable), "the person cannot resize it")
    }
  },
  Test("The person goes to another Space") { () throws(TestFailure) in
    try inAScene { scene throws(TestFailure) in
      try expect(
        scene.panel.collectionBehavior.contains(.canJoinAllSpaces), "it is on each Space")
    }
  },
  Test("An app in full screen on macOS") { () throws(TestFailure) in
    try inAScene { scene throws(TestFailure) in
      try expect(
        scene.panel.collectionBehavior.contains(.fullScreenAuxiliary),
        "it may stand on the Space of an app in full screen")
    }
  },
  Test("The lists on macOS") { () throws(TestFailure) in
    try inAScene { scene throws(TestFailure) in
      try expect(scene.panel.isExcludedFromWindowsMenu, "no menu of windows names it")
    }
  },
  Test("It is hidden") { () throws(TestFailure) in
    try inAScene { scene throws(TestFailure) in
      try expect(scene.panel.animationBehavior, is: .none)
    }
  },
  Test("The menus while the quick terminal has the keyboard") { () throws(TestFailure) in
    try inAScene { scene throws(TestFailure) in
      let application = NSApplication.shared
      let menus = try order(5) { writer in
        writer.put(UInt16(1))
        writer.put("편집")
        writer.put(UInt16(0))
      }
      scene.press()
      scene.desk.carryOut(menus)
      let items = application.mainMenu?.items.compactMap(\.submenu).flatMap(\.items)
      try expect(items?.map(\.keyEquivalent), is: ["q"])
      scene.press()
      try expect(application.mainMenu?.items.first?.submenu?.title, is: "편집")
    }
  },
  Test("The quick terminal goes from the screen when hanji ends") { () throws(TestFailure) in
    try inAScene { scene throws(TestFailure) in
      scene.press()
      scene.desk.end(.appEnded)
      try expect(!scene.panel.isVisible, "the quick terminal goes with hanji")
    }
  },
]
