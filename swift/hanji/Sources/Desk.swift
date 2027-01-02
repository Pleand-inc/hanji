import AppKit
import UniformTypeIdentifiers

private let firstSize = NSSize(width: 1200, height: 800)
private let leastSize = NSSize(width: 480, height: 320)
private let titleOfTheWindow = "hanji"

enum Absence: CaseIterable {
  case screenIsLocked
  case screenSleeps
  case anotherPersonIsSignedIn

  var beginning: Notification.Name {
    switch self {
    case .screenIsLocked: Notification.Name("com.apple.screenIsLocked")
    case .screenSleeps: NSWorkspace.screensDidSleepNotification
    case .anotherPersonIsSignedIn: NSWorkspace.sessionDidResignActiveNotification
    }
  }

  var end: Notification.Name {
    switch self {
    case .screenIsLocked: Notification.Name("com.apple.screenIsUnlocked")
    case .screenSleeps: NSWorkspace.screensDidWakeNotification
    case .anotherPersonIsSignedIn: NSWorkspace.sessionDidBecomeActiveNotification
    }
  }
}

func isInFront(isKey: Bool, isInTheActiveApp: Bool, during absences: Set<Absence>) -> Bool {
  isKey && isInTheActiveApp && absences.isEmpty
}

extension NSWindow {
  fileprivate func fillItsScreen() {
    setFrame(constrainFrameRect(frame, to: screen), display: false)
    if !isZoomed {
      zoom(nil)
    }
  }
}

final class Content: NSView {
  private var desk: Desk?

  func join(_ desk: Desk) {
    self.desk = desk
  }

  override func viewDidChangeEffectiveAppearance() {
    super.viewDidChangeEffectiveAppearance()
    desk?.tellTheState()
  }
}

enum WindowOfHanji {
  case main
  case quickTerminal(QuickTerminal, beside: Desk)

  var isMain: Bool {
    switch self {
    case .main: true
    case .quickTerminal: false
    }
  }
}

@MainActor
final class Desk: NSObject {
  let window: NSWindow
  let content: Content
  let canvas: Canvas
  let input: Input
  private let own: WindowOfHanji
  private let clipboard: Clipboard
  private let app: AppProgram
  private let arguments: [String]
  private var running: RunningApp?
  private var talk: Talk?
  private(set) var frames: Frames?
  private var elements: Elements?
  private(set) var opened: Opened?
  private var notifier: (any Notifier)?
  private var quickTerminal: QuickTerminal?
  private var ownMenuBar: NSMenu?
  private var told: WindowState?
  private var keysForEveryApp: [String] = []
  private var missingApp: NSView?
  private var isTheDefaultInForce: Bool
  private var isOpened = false
  private var isMoving = false
  private var isLeaving = false
  private(set) var absences: Set<Absence> = []
  private(set) var ending: Ending?

  init(app: AppProgram, arguments: [String], clipboard: Clipboard) {
    own = .main
    self.app = app
    self.arguments = arguments
    self.clipboard = clipboard
    isTheDefaultInForce = arguments.contains(argumentForTheDefaultConfiguration)
    window = NSWindow(
      contentRect: NSRect(origin: .zero, size: firstSize),
      styleMask: [.titled, .closable, .miniaturizable, .resizable], backing: .buffered,
      defer: false)
    content = Content(frame: NSRect(origin: .zero, size: firstSize))
    canvas = Canvas(frame: content.bounds)
    input = Input(frame: .zero)
    super.init()
    window.isReleasedWhenClosed = false
    window.title = titleOfTheWindow
    window.contentMinSize = leastSize
    layOutTheWindow()
    window.center()
  }

  init(of quickTerminal: QuickTerminal, beside main: Desk) {
    own = .quickTerminal(quickTerminal, beside: main)
    app = main.app
    arguments = main.arguments
    clipboard = main.clipboard
    isTheDefaultInForce = main.isTheDefaultInForce
    window = quickTerminal.panel
    content = Content(frame: .zero)
    canvas = Canvas(frame: .zero)
    input = Input(frame: .zero)
    super.init()
    ownMenuBar = menuBarWithoutTheApp()
    layOutTheWindow()
  }

  private func layOutTheWindow() {
    window.colorSpace = .sRGB
    window.depthLimit = .twentyfourBitRGB
    window.contentView = content
    window.delegate = self
    canvas.autoresizingMask = [.width, .height]
    content.wantsLayer = true
    content.addSubview(canvas)
    content.addSubview(input)
    content.join(self)
    window.initialFirstResponder = input
  }

  private var main: Desk {
    switch own {
    case .main: self
    case .quickTerminal(_, let main): main
    }
  }

  private var other: Desk? {
    switch own {
    case .main: quickTerminal?.desk
    case .quickTerminal(_, let main): main
    }
  }

  func notify(through notifier: any Notifier) {
    self.notifier = notifier
    notifier.takeEverythingAway()
  }

  func stand(beside quickTerminal: QuickTerminal) {
    self.quickTerminal = quickTerminal
    quickTerminal.start(beside: self)
  }

  func hangTheMenuBar() {
    let withTheKeyboard = main.quickTerminal.flatMap { $0.hasTheKeyboard ? $0.desk : nil }
    NSApplication.shared.mainMenu = (withTheKeyboard ?? main).ownMenuBar
  }

  private func use(_ menuBar: NSMenu) {
    ownMenuBar = menuBar
    hangTheMenuBar()
  }

  func start() {
    watch()
    startTheApp()
  }

  func watch() {
    watchTheScreens()
    watchForAbsences()
  }

  func startTheAppUnlessItRuns() {
    if talk == nil {
      startTheApp()
    }
  }

  private func openTheWindow(fillingItsScreen: Bool) {
    guard own.isMain, !isOpened else {
      return
    }
    isOpened = true
    if fillingItsScreen {
      window.fillItsScreen()
    }
    showTheWindow()
    window.makeFirstResponder(input)
  }

  private func showTheWindow() {
    guard isOpened else {
      return
    }
    if window.isMiniaturized {
      window.deminiaturize(nil)
    }
    window.makeKeyAndOrderFront(nil)
    NSApplication.shared.activate()
  }

  private func startTheApp() {
    do throws(AppProgramFailure) {
      let isOfThisBuild = own.isMain ? true : try app.isOfTheSameBuild()
      guard isOfThisBuild else {
        show(.isOfAnotherBuild)
        return
      }
      let running = try app.start(argumentsForTheApp)
      self.running = running
      missingApp?.removeFromSuperview()
      missingApp = nil
      NotificationCenter.default.addObserver(
        self, selector: #selector(appEnded(_:)), name: Process.didTerminateNotification,
        object: running.process)
      begin(
        with: Talk(
          reading: running.fromApp.fileHandleForReading,
          writing: running.toApp.fileHandleForWriting))
    } catch {
      show(.hasNoFile)
    }
  }

  private var argumentsForTheApp: [String] {
    guard !own.isMain else {
      return arguments
    }
    let ofHanji = arguments.filter { $0 != argumentForTheDefaultConfiguration }
    let ofTheConfiguration = main.isTheDefaultInForce ? [argumentForTheDefaultConfiguration] : []
    return ofHanji + [argumentForTheQuickTerminal] + ofTheConfiguration
  }

  private func show(_ missingApp: MissingApp) {
    self.missingApp?.removeFromSuperview()
    let reason = reason(of: missingApp, for: self)
    reason.frame = content.bounds
    reason.autoresizingMask = [.width, .height]
    content.addSubview(reason)
    self.missingApp = reason
    use(menuBarWithoutTheApp())
    openTheWindow(fillingItsScreen: false)
  }

  @objc func tryAgain(_ sender: NSButton) {
    startTheApp()
  }

  func begin(with talk: Talk) {
    self.talk = talk
    canvas.use(scale: window.backingScaleFactor)
    canvas.join(talk, input)
    input.join(talk, in: window)
    frames = Frames(content: content, canvas: canvas, talk: talk)
    elements = Elements(talk: talk, view: content)
    opened = Opened(talk: talk, view: content)
    notifier?.join(talk)
    talk.begin(with: self)
    window.makeFirstResponder(input)
    tellTheState()
  }

  func tellTheState() {
    guard let talk else {
      return
    }
    let state = WindowState(
      size: content.bounds.size, scale: window.backingScaleFactor,
      isActive: isInFront(
        isKey: window.isKeyWindow,
        isInTheActiveApp: !own.isMain || NSApplication.shared.isActive, during: absences),
      isVisible: !isLeaving && window.isVisible && window.occlusionState.contains(.visible),
      isMoving: isMoving,
      isDark: content.effectiveAppearance.bestMatch(from: [.aqua, .darkAqua]) == .darkAqua,
      doubleClickMilliseconds: UInt32((NSEvent.doubleClickInterval * 1000).rounded()))
    guard state != told else {
      return
    }
    if !state.isActive {
      input.endTheComposition()
    }
    told = state
    talk.tell(.window(state))
    paceTheFrames(whileVisible: state.isVisible)
  }

  private func paceTheFrames(whileVisible isVisible: Bool) {
    guard let frames, frames.isRunning != isVisible else {
      return
    }
    if isVisible {
      frames.start()
    } else {
      frames.stop()
    }
  }

  @objc func startedAgain(_ notification: Notification) {
    talk?.tell(.startedAgain(withDefaultConfiguration: false))
  }

  @objc func startedAgainWithTheDefaultConfiguration(_ notification: Notification) {
    talk?.tell(.startedAgain(withDefaultConfiguration: true))
  }

  @objc func choose(_ item: NSMenuItem) {
    input.endTheComposition()
    talk?.tell(.chosen(UInt32(truncatingIfNeeded: item.tag)))
  }

  @objc private func appEnded(_ notification: Notification) {
    end(.appEnded)
  }

  func end(_ ending: Ending) {
    switch own {
    case .main: endHanji(ending)
    case .quickTerminal(let quickTerminal, _):
      letTheAppGo()
      quickTerminal.hide()
    }
  }

  private func letTheAppGo() {
    talk?.leave()
    talk = nil
    told = nil
    input.leave()
    opened?.closeEverything()
    frames?.end()
    canvas.use(.arrow, in: window)
    elements = nil
    content.setAccessibilityChildren(nil)
    if let running {
      NotificationCenter.default.removeObserver(
        self, name: Process.didTerminateNotification, object: running.process)
      running.process.terminate()
    }
    running = nil
    window.isOpaque = true
    window.backgroundColor = .windowBackgroundColor
    use(menuBarWithoutTheApp())
  }

  private func endHanji(_ ending: Ending) {
    guard self.ending == nil else {
      return
    }
    self.ending = ending
    talk = nil
    quickTerminal?.hide()
    quickTerminal?.desk?.letTheAppGo()
    window.orderOut(nil)
    NSApplication.shared.mainMenu?.cancelTracking()
    opened?.closeEverything()
    endEveryCall()
    perform(#selector(stopTheApplication), with: nil, afterDelay: 0)
  }

  private func endEveryCall() {
    notifier?.takeEverythingAway()
    markTheIcon(0)
  }

  private func markTheIcon(_ count: UInt32) {
    NSApplication.shared.dockTile.badgeLabel = count == 0 ? nil : String(count)
  }

  @objc private func stopTheApplication() {
    NSApplication.shared.stop(nil)
    wakeTheApplication()
  }
}

extension Desk {
  func carryOut(_ order: FromApp) {
    guard let talk else {
      return
    }
    switch order {
    case .picture(let picture): show(picture)
    case .fonts(let settings):
      canvas.use(settings)
      talk.tell(.metrics(canvas.metrics))
      standWithTheFont()
    case .keys(let settings): input.use(settings)
    case .endComposition: input.endTheComposition()
    case .menus(let menus): use(menuBar(menus, for: self))
    case .elements(let facts): elements?.noticeOfAChange(by: facts)?.post()
    case .announcement(let text): AccessibilityNotification.Announcement(text).post()
    case .writeClipboard(let copy):
      talk.tell(.clipboardWritten(Answer(number: copy.number, done: clipboard.write(copy.text))))
    case .readClipboard(let question):
      talk.tell(.clipboard(question.number, clipboard.holds(atMost: Int(question.longest))))
    case .open(let address):
      let done = URL(string: address.text).map(NSWorkspace.shared.open) ?? false
      talk.tell(.opened(Answer(number: address.number, done: done)))
    case .showInFinder(let path):
      NSWorkspace.shared.activateFileViewerSelecting([URL(filePath: path)])
    case .act(let act): carryOut(act)
    case .end: main.end(.appEnded)
    case .openMenu(let menu): opened?.open(menu)
    case .openFolderPanel(let panel): opened?.open(panel)
    case .closeWhatIsOpen(let number): opened?.close(number)
    case .askWhatIsAllowed:
      if let notifier {
        notifier.tellWhatIsAllowed()
      } else {
        talk.tell(.allowed(.nothing))
      }
    case .askForPermission: notifier?.askForPermission()
    case .giveNotification(let notification): notifier?.give(notification)
    case .takeAwayNotification(let number): notifier?.takeAway(number)
    case .markIcon(let count):
      if own.isMain {
        markTheIcon(count)
      }
    case .askForFontsOfOneWidth: talk.tell(.fontsOfOneWidth(familiesOfOneWidth()))
    case .openAsPlainText(let path): openAsPlainText(URL(filePath: path))
    case .openWindow(let fillsItsScreen): openTheWindow(fillingItsScreen: fillsItsScreen)
    case .tellTheOtherWindow(let configuration):
      main.keepInMind(configuration)
      other?.talk?.tell(.ofTheOtherWindow(configuration))
    case .takeTheKeysFromEveryApp(let keys):
      keysForEveryApp = keys.map(\.written)
      tellTheKeysWithoutUse()
    case .useTheQuickTerminalOptions(let options): quickTerminal?.use(options)
    case .shapeOfTheMouse(let shape): canvas.use(shape, in: window)
    }
  }

  private func keepInMind(_ configuration: ConfigurationOfAWindow) {
    switch configuration {
    case .readsTheFilesAgain: break
    case .isTheDefault: isTheDefaultInForce = true
    case .isThatOfTheFiles: isTheDefaultInForce = false
    }
  }

  private func standWithTheFont() {
    switch own {
    case .main: break
    case .quickTerminal(let quickTerminal, _): quickTerminal.standWithItsFont()
    }
  }

  private func openAsPlainText(_ file: URL) {
    guard let app = NSWorkspace.shared.urlForApplication(toOpen: .plainText) else {
      return
    }
    NSWorkspace.shared.open(
      [file], withApplicationAt: app, configuration: NSWorkspace.OpenConfiguration())
  }

  private func show(_ picture: Picture) {
    let isOpaque = picture.base.alpha == .max
    let background = isOpaque ? NSColor(cgColor: picture.base.drawn) : .clear
    if window.isOpaque != isOpaque || window.backgroundColor != background {
      window.isOpaque = isOpaque
      window.backgroundColor = background
    }
    frames?.take(picture)
  }

  private func carryOut(_ act: Act) {
    switch (own, act) {
    case (.main, .show): showTheWindow()
    case (.main, .close): window.close()
    case (.main, .minimise): window.miniaturize(nil)
    case (.quickTerminal(let quickTerminal, _), .close): quickTerminal.hide()
    case (.quickTerminal, .show), (.quickTerminal, .minimise): break
    case (.main, .listCharacters), (.quickTerminal, .listCharacters):
      NSApplication.shared.orderFrontCharacterPalette(nil)
    case (.main, .showOrHideTheQuickTerminal), (.quickTerminal, .showOrHideTheQuickTerminal):
      main.quickTerminal?.press()
    }
  }
}

extension Desk: NSWindowDelegate {
  func windowDidResize(_ notification: Notification) {
    tellTheState()
  }

  func windowWillStartLiveResize(_ notification: Notification) {
    move(true)
  }

  func windowDidEndLiveResize(_ notification: Notification) {
    move(false)
  }

  func windowWillEnterFullScreen(_ notification: Notification) {
    move(true)
  }

  func windowDidEnterFullScreen(_ notification: Notification) {
    move(false)
  }

  func windowWillExitFullScreen(_ notification: Notification) {
    move(true)
  }

  func windowDidExitFullScreen(_ notification: Notification) {
    move(false)
  }

  private func move(_ isMoving: Bool) {
    self.isMoving = isMoving
    tellTheState()
  }

  private func tellTheKeysWithoutUse() {
    let isServed = quickTerminal?.hasAKeyOfMacOS == true
    talk?.tell(
      .theKeysNotTaken(
        KeysNotTaken(ofOtherPrograms: [], withoutUse: isServed ? [] : keysForEveryApp)))
  }

  func windowDidBecomeKey(_ notification: Notification) {
    canvas.forgetThePointer()
    tellTheState()
    if !keysForEveryApp.isEmpty {
      tellTheKeysWithoutUse()
    }
  }

  func windowDidResignKey(_ notification: Notification) {
    canvas.forgetThePointer()
    tellTheState()
  }

  func windowDidChangeOcclusionState(_ notification: Notification) {
    tellTheState()
  }

  private func leave(_ giveBackTheSurface: () -> Void) {
    isLeaving = true
    tellTheState()
    giveBackTheSurface()
    showTheChangesOfTheLayers(in: content)
  }

  private func haveLeft() {
    isLeaving = false
    tellTheState()
  }

  func windowWillMiniaturize(_ notification: Notification) {
    leave(canvas.putAStillImageInPlaceOfTheSurface)
  }

  func windowDidMiniaturize(_ notification: Notification) {
    haveLeft()
  }

  func windowDidDeminiaturize(_ notification: Notification) {
    tellTheState()
  }

  func windowWillClose(_ notification: Notification) {
    leave(canvas.letGoOfTheSurface)
    perform(#selector(windowClosed), with: nil, afterDelay: 0)
  }

  @objc private func windowClosed() {
    haveLeft()
    talk?.tell(.windowClosed)
  }

  func windowDidChangeScreen(_ notification: Notification) {
    frames?.restartIfRunning()
  }

  func windowDidChangeBackingProperties(_ notification: Notification) {
    canvas.use(scale: window.backingScaleFactor)
    tellTheState()
    talk?.tell(.metrics(canvas.metrics))
  }

  private func watchTheScreens() {
    NotificationCenter.default.addObserver(
      self, selector: #selector(screensChanged(_:)),
      name: NSApplication.didChangeScreenParametersNotification, object: nil)
    for name in [NSWorkspace.didWakeNotification, NSWorkspace.screensDidWakeNotification] {
      NSWorkspace.shared.notificationCenter.addObserver(
        self, selector: #selector(screensChanged(_:)), name: name, object: nil)
    }
  }

  @objc private func screensChanged(_ notification: Notification) {
    frames?.restartIfRunning()
  }

  private func watchForAbsences() {
    for absence in Absence.allCases {
      observe(absence, #selector(absenceBegan(_:)), at: absence.beginning)
      observe(absence, #selector(absenceEnded(_:)), at: absence.end)
    }
  }

  private func observe(_ absence: Absence, _ selector: Selector, at name: Notification.Name) {
    switch absence {
    case .screenIsLocked:
      DistributedNotificationCenter.default().addObserver(
        self, selector: selector, name: name, object: nil,
        suspensionBehavior: .deliverImmediately)
    case .screenSleeps, .anotherPersonIsSignedIn:
      NSWorkspace.shared.notificationCenter.addObserver(
        self, selector: selector, name: name, object: nil)
    }
  }

  @objc func absenceBegan(_ notification: Notification) {
    absences.formUnion(Absence.allCases.filter { $0.beginning == notification.name })
    tellTheState()
  }

  @objc func absenceEnded(_ notification: Notification) {
    absences.subtract(Absence.allCases.filter { $0.end == notification.name })
    tellTheState()
  }
}

extension Desk: NSApplicationDelegate {
  func applicationShouldTerminateAfterLastWindowClosed(_ sender: NSApplication) -> Bool {
    false
  }

  func applicationShouldHandleReopen(_ sender: NSApplication, hasVisibleWindows: Bool) -> Bool {
    talk?.tell(.startedAgain(withDefaultConfiguration: false))
    return false
  }

  func applicationWillTerminate(_ notification: Notification) {
    endEveryCall()
  }

  func applicationDidBecomeActive(_ notification: Notification) {
    tellTheState()
  }

  func applicationDidResignActive(_ notification: Notification) {
    tellTheState()
  }

  func applicationWillHide(_ notification: Notification) {
    if window.isVisible {
      leave(canvas.letGoOfTheSurface)
    }
  }

  func applicationDidHide(_ notification: Notification) {
    haveLeft()
  }
}
