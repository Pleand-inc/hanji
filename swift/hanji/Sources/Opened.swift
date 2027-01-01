import AppKit

enum LineToChoose: Equatable {
  case separator
  case item(String)
  case title(String)

  init(from reader: inout Reader) throws(Malformed) {
    let kind = try reader.number(UInt8.self)
    switch kind {
    case 1: self = .separator
    case 2: self = .item(try reader.text())
    case 3: self = .title(try reader.text())
    default: throw .value(kind)
    }
  }
}

struct MenuToOpen {
  let number: UInt32
  let place: CGPoint
  let lines: [LineToChoose]

  init(from reader: inout Reader) throws(Malformed) {
    number = try reader.number(UInt32.self)
    place = CGPoint(x: try reader.length(), y: try reader.length())
    var lines: [LineToChoose] = []
    for _ in 0..<(try reader.number(UInt16.self)) {
      lines.append(try LineToChoose(from: &reader))
    }
    self.lines = lines
  }
}

struct FolderPanelToOpen {
  let number: UInt32
  let text: String
  let button: String
  let beginsAt: String

  init(from reader: inout Reader) throws(Malformed) {
    number = try reader.number(UInt32.self)
    text = try reader.text()
    button = try reader.text()
    beginsAt = try reader.text()
  }
}

@MainActor
func folderPanel(_ facts: FolderPanelToOpen) -> NSOpenPanel {
  let panel = NSOpenPanel()
  panel.canChooseFiles = false
  panel.canChooseDirectories = true
  panel.allowsMultipleSelection = false
  panel.message = facts.text
  panel.prompt = facts.button
  panel.directoryURL = URL(filePath: facts.beginsAt, directoryHint: .isDirectory)
  return panel
}

private enum ToOpen {
  case menu(MenuToOpen)
  case folderPanel(FolderPanelToOpen)

  var number: UInt32 {
    switch self {
    case .menu(let menu): menu.number
    case .folderPanel(let panel): panel.number
    }
  }
}

private enum Shown {
  case menu(NSMenu)
  case folderPanel(NSOpenPanel)
}

@MainActor
final class Opened: NSObject {
  private let talk: Talk
  private let view: NSView
  private var waiting: ToOpen?
  private var shown: (number: UInt32, what: Shown)?
  private(set) var chosenLine: UInt32?

  init(talk: Talk, view: NSView) {
    self.talk = talk
    self.view = view
  }

  func open(_ menu: MenuToOpen) {
    open(.menu(menu))
  }

  func open(_ panel: FolderPanelToOpen) {
    open(.folderPanel(panel))
  }

  private func open(_ next: ToOpen) {
    waiting = next
    perform(#selector(openWhatWaits), with: nil, afterDelay: 0)
  }

  func close(_ number: UInt32) {
    if waiting?.number == number {
      waiting = nil
    }
    if shown?.number == number {
      closeWhatIsShown()
    }
  }

  func closeEverything() {
    waiting = nil
    closeWhatIsShown()
  }

  private func closeWhatIsShown() {
    switch shown?.what {
    case .menu(let menu): menu.cancelTracking()
    case .folderPanel(let panel):
      panel.cancel(nil)
      wakeTheApplication()
    case nil: break
    }
  }

  @objc private func openWhatWaits() {
    guard let next = waiting else {
      return
    }
    waiting = nil
    switch next {
    case .menu(let menu): show(menu)
    case .folderPanel(let panel): show(panel)
    }
  }

  private func show(_ facts: MenuToOpen) {
    let menu = menuOfTheLines(facts.lines)
    shown = (facts.number, .menu(menu))
    chosenLine = nil
    let place = NSPoint(x: facts.place.x, y: view.bounds.height - facts.place.y)
    menu.popUp(positioning: nil, at: place, in: view)
    shown = nil
    talk.tell(.menuEnded(facts.number, line: chosenLine))
  }

  func menuOfTheLines(_ lines: [LineToChoose]) -> NSMenu {
    let menu = NSMenu()
    menu.autoenablesItems = false
    for (place, line) in lines.enumerated() {
      switch line {
      case .separator: menu.addItem(.separator())
      case .title(let text): menu.addItem(.sectionHeader(title: text))
      case .item(let text):
        let item = NSMenuItem(title: text, action: #selector(choose(_:)), keyEquivalent: "")
        item.target = self
        item.tag = place
        menu.addItem(item)
      }
    }
    return menu
  }

  @objc private func choose(_ item: NSMenuItem) {
    chosenLine = UInt32(truncatingIfNeeded: item.tag)
  }

  private func show(_ facts: FolderPanelToOpen) {
    let panel = folderPanel(facts)
    shown = (facts.number, .folderPanel(panel))
    let isChosen = panel.runModal() == .OK
    shown = nil
    let folder = isChosen ? panel.url?.path(percentEncoded: false) : nil
    talk.tell(.folderPanelEnded(facts.number, folder: folder))
  }
}

@MainActor
func wakeTheApplication() {
  let nothing = NSEvent.otherEvent(
    with: .applicationDefined, location: .zero, modifierFlags: [], timestamp: 0,
    windowNumber: 0, context: nil, subtype: 0, data1: 0, data2: 0)
  if let nothing {
    NSApplication.shared.postEvent(nothing, atStart: true)
  }
}
