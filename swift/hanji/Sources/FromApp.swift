import Foundation

struct FontSettings: Equatable {
  let number: UInt32
  let families: [String]
  let size: CGFloat

  init(number: UInt32, families: [String], size: CGFloat) {
    self.number = number
    self.families = families
    self.size = size
  }

  init(from reader: inout Reader) throws(Malformed) {
    number = try reader.number(UInt32.self)
    size = try reader.length()
    var families: [String] = []
    for _ in 0..<(try reader.number(UInt16.self)) {
      families.append(try reader.text())
    }
    self.families = families
  }
}

enum BoundTo: Equatable {
  case code(UInt16)
  case sign(String)

  init(from reader: inout Reader) throws(Malformed) {
    let isASign = try reader.flag()
    self = isASign ? .sign(try reader.text()) : .code(try reader.number(UInt16.self))
  }
}

struct BoundKey: Equatable {
  let withShift: Bool
  let withOption: Bool
  let key: BoundTo

  init(from reader: inout Reader) throws(Malformed) {
    withShift = try reader.flag()
    withOption = try reader.flag()
    key = try BoundTo(from: &reader)
  }
}

struct KeyFromEveryApp: Equatable {
  let written: String
  let flags: UInt32
  let key: BoundTo

  init(written: String, flags: UInt32, key: BoundTo) {
    self.written = written
    self.flags = flags
    self.key = key
  }

  init(from reader: inout Reader) throws(Malformed) {
    written = try reader.text()
    flags = try reader.number(UInt32.self)
    key = try BoundTo(from: &reader)
  }
}

struct KeySettings {
  let everyKeyGoesToTheApp: Bool
  let optionIsAlt: Bool
  let bound: [BoundKey]

  init(everyKeyGoesToTheApp: Bool, optionIsAlt: Bool, bound: [BoundKey]) {
    self.everyKeyGoesToTheApp = everyKeyGoesToTheApp
    self.optionIsAlt = optionIsAlt
    self.bound = bound
  }

  init(from reader: inout Reader) throws(Malformed) {
    everyKeyGoesToTheApp = try reader.flag()
    optionIsAlt = try reader.flag()
    var bound: [BoundKey] = []
    for _ in 0..<(try reader.number(UInt16.self)) {
      bound.append(try BoundKey(from: &reader))
    }
    self.bound = bound
  }
}

struct MenuEntry {
  let number: UInt32
  let title: String
  let key: String
  let flags: UInt32
  let isChecked: Bool
  let isEnabled: Bool

  init(from reader: inout Reader) throws(Malformed) {
    number = try reader.number(UInt32.self)
    title = try reader.text()
    key = try reader.text()
    flags = try reader.number(UInt32.self)
    isChecked = try reader.flag()
    isEnabled = try reader.flag()
  }
}

enum MenuLine {
  case entry(MenuEntry)
  case separator

  init(from reader: inout Reader) throws(Malformed) {
    self = try reader.flag() ? .entry(try MenuEntry(from: &reader)) : .separator
  }
}

struct MenuFacts {
  let title: String
  let lines: [MenuLine]

  init(from reader: inout Reader) throws(Malformed) {
    title = try reader.text()
    var lines: [MenuLine] = []
    for _ in 0..<(try reader.number(UInt16.self)) {
      lines.append(try MenuLine(from: &reader))
    }
    self.lines = lines
  }
}

struct ClipboardText {
  let number: UInt32
  let text: String

  init(from reader: inout Reader) throws(Malformed) {
    number = try reader.number(UInt32.self)
    text = try reader.text()
  }
}

struct ClipboardQuestion {
  let number: UInt32
  let longest: UInt32

  init(from reader: inout Reader) throws(Malformed) {
    number = try reader.number(UInt32.self)
    longest = try reader.number(UInt32.self)
  }
}

struct Address {
  let number: UInt32
  let text: String

  init(from reader: inout Reader) throws(Malformed) {
    number = try reader.number(UInt32.self)
    text = try reader.text()
  }
}

enum Act: UInt8 {
  case show = 1
  case close
  case minimise
  case listCharacters
  case showOrHideTheQuickTerminal
}

enum ConfigurationOfAWindow: UInt8 {
  case readsTheFilesAgain = 1
  case isTheDefault
  case isThatOfTheFiles
}

struct QuickTerminalOptions: Equatable {
  let place: PlaceAtAnEdge
  let hidesWithoutTheKeyboard: Bool

  init(place: PlaceAtAnEdge, hidesWithoutTheKeyboard: Bool) {
    self.place = place
    self.hidesWithoutTheKeyboard = hidesWithoutTheKeyboard
  }

  init(from reader: inout Reader) throws(Malformed) {
    let number = try reader.number(UInt8.self)
    guard let edge = EdgeOfTheScreen(rawValue: number) else {
      throw .value(number)
    }
    place = PlaceAtAnEdge(edge: edge, percent: try reader.length())
    hidesWithoutTheKeyboard = try reader.flag()
  }
}

enum FromApp {
  case picture(Picture)
  case fonts(FontSettings)
  case keys(KeySettings)
  case endComposition
  case menus([MenuFacts])
  case elements([ElementFacts])
  case announcement(String)
  case writeClipboard(ClipboardText)
  case readClipboard(ClipboardQuestion)
  case open(Address)
  case showInFinder(String)
  case act(Act)
  case end
  case openMenu(MenuToOpen)
  case openFolderPanel(FolderPanelToOpen)
  case closeWhatIsOpen(UInt32)
  case askWhatIsAllowed
  case askForPermission
  case giveNotification(NotificationToGive)
  case takeAwayNotification(UInt32)
  case markIcon(UInt32)
  case askForFontsOfOneWidth
  case openAsPlainText(String)
  case openWindow(fillsItsScreen: Bool)
  case tellTheOtherWindow(ConfigurationOfAWindow)
  case takeTheKeysFromEveryApp([KeyFromEveryApp])
  case useTheQuickTerminalOptions(QuickTerminalOptions)
  case shapeOfTheMouse(ShapeOfTheMouse)

  init(_ message: Message) throws(Malformed) {
    var reader = Reader(message.body)
    switch message.kind {
    case 1: self = .picture(try Picture(from: &reader))
    case 2: self = .fonts(try FontSettings(from: &reader))
    case 3: self = .keys(try KeySettings(from: &reader))
    case 4: self = .endComposition
    case 5: self = .menus(try FromApp.menus(from: &reader))
    case 6: self = .elements(try FromApp.elements(from: &reader))
    case 7: self = .announcement(try reader.text())
    case 8: self = .writeClipboard(try ClipboardText(from: &reader))
    case 9: self = .readClipboard(try ClipboardQuestion(from: &reader))
    case 10: self = .open(try Address(from: &reader))
    case 11: self = .showInFinder(try reader.text())
    case 12: self = .act(try FromApp.act(from: &reader))
    case 13: self = .end
    case 14: self = .openMenu(try MenuToOpen(from: &reader))
    case 15: self = .openFolderPanel(try FolderPanelToOpen(from: &reader))
    case 16: self = .closeWhatIsOpen(try reader.number(UInt32.self))
    case 17: self = .askWhatIsAllowed
    case 18: self = .askForPermission
    case 19: self = .giveNotification(try NotificationToGive(from: &reader))
    case 20: self = .takeAwayNotification(try reader.number(UInt32.self))
    case 21: self = .markIcon(try reader.number(UInt32.self))
    case 22: self = .askForFontsOfOneWidth
    case 23: self = .openAsPlainText(try reader.text())
    case 24: self = .openWindow(fillsItsScreen: try reader.flag())
    case 25: self = .tellTheOtherWindow(try FromApp.configuration(from: &reader))
    case 26: self = .takeTheKeysFromEveryApp(try FromApp.keysFromEveryApp(from: &reader))
    case 27: self = .useTheQuickTerminalOptions(try QuickTerminalOptions(from: &reader))
    case 28: self = .shapeOfTheMouse(try ShapeOfTheMouse(from: &reader))
    default: throw .kind(message.kind)
    }
    try reader.end()
  }

  private static func keysFromEveryApp(
    from reader: inout Reader
  ) throws(Malformed) -> [KeyFromEveryApp] {
    var keys: [KeyFromEveryApp] = []
    for _ in 0..<(try reader.number(UInt16.self)) {
      keys.append(try KeyFromEveryApp(from: &reader))
    }
    return keys
  }

  private static func menus(from reader: inout Reader) throws(Malformed) -> [MenuFacts] {
    var menus: [MenuFacts] = []
    for _ in 0..<(try reader.number(UInt16.self)) {
      menus.append(try MenuFacts(from: &reader))
    }
    return menus
  }

  private static func elements(from reader: inout Reader) throws(Malformed) -> [ElementFacts] {
    var elements: [ElementFacts] = []
    for _ in 0..<(try reader.number(UInt16.self)) {
      elements.append(try ElementFacts(from: &reader))
    }
    return elements
  }

  private static func act(from reader: inout Reader) throws(Malformed) -> Act {
    let value = try reader.number(UInt8.self)
    guard let act = Act(rawValue: value) else {
      throw .value(value)
    }
    return act
  }

  private static func configuration(
    from reader: inout Reader
  ) throws(Malformed) -> ConfigurationOfAWindow {
    let value = try reader.number(UInt8.self)
    guard let configuration = ConfigurationOfAWindow(rawValue: value) else {
      throw .value(value)
    }
    return configuration
  }
}
