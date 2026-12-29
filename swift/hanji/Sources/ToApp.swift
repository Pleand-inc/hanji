import Foundation

struct WindowState: Equatable {
  let size: CGSize
  let scale: CGFloat
  let isActive: Bool
  let isVisible: Bool
  let isMoving: Bool
  let isDark: Bool
  let doubleClickMilliseconds: UInt32
}

enum KeyPhase: UInt8 {
  case press = 1
  case again
  case release
}

struct KeyFacts: Equatable {
  let phase: KeyPhase
  let code: UInt16
  let flags: UInt32
  let text: String
  let letters: KeyLetters
}

struct KeyLetters: Equatable {
  let given: String
  let withoutModifiers: String
  let withShift: String
  let withCommand: String
}

struct ModifierFacts: Equatable {
  let code: UInt16
  let flags: UInt32
}

enum MousePhase: UInt8 {
  case press = 1
  case release
  case drag
  case motion
  case pressThatActivates
}

struct MouseFacts: Equatable {
  let phase: MousePhase
  let button: UInt8
  let clicks: UInt8
  let flags: UInt32
  let place: CGPoint
  let milliseconds: UInt64
}

struct WheelFacts: Equatable {
  let place: CGPoint
  let flags: UInt32
  let right: CGFloat
  let down: CGFloat
  let isInPoints: Bool
}

enum ClipboardHolds: Equatable {
  case neither
  case text(String)
  case files([String])
  case more
}

struct Metrics: Equatable {
  let number: UInt32
  let families: [String]
  let cell: CellSize
  let interfaceLine: CGFloat
  let terminalLine: CGFloat
}

struct Answer: Equatable {
  let number: UInt32
  let done: Bool
}

struct KeysNotTaken: Equatable {
  let ofOtherPrograms: [String]
  let withoutUse: [String]
}

enum ToApp: Equatable {
  case window(WindowState)
  case key(KeyFacts)
  case modifiers(ModifierFacts)
  case text(String)
  case composition(String)
  case mouse(MouseFacts)
  case wheel(WheelFacts)
  case pointerLeft
  case chosen(UInt32)
  case clipboard(UInt32, ClipboardHolds)
  case drawn(Answer)
  case metrics(Metrics)
  case startedAgain(withDefaultConfiguration: Bool)
  case pressed(UInt32)
  case opened(Answer)
  case clipboardWritten(Answer)
  case windowClosed
  case menuEnded(UInt32, line: UInt32?)
  case folderPanelEnded(UInt32, folder: String?)
  case askedForMenu(UInt32)
  case allowed(Allowed)
  case notificationClicked(UInt32)
  case notificationGiven(Answer)
  case fontsOfOneWidth([String])
  case ofTheOtherWindow(ConfigurationOfAWindow)
  case theKeysNotTaken(KeysNotTaken)

  var message: Message {
    var writer = Writer()
    write(into: &writer)
    return Message(kind: kind, body: writer.bytes)
  }

  private var kind: UInt8 {
    switch self {
    case .window: 1
    case .key: 2
    case .modifiers: 3
    case .text: 4
    case .composition: 5
    case .mouse: 6
    case .wheel: 7
    case .pointerLeft: 8
    case .chosen: 9
    case .clipboard: 10
    case .drawn: 11
    case .metrics: 12
    case .startedAgain: 13
    case .pressed: 14
    case .opened: 15
    case .clipboardWritten: 16
    case .windowClosed: 17
    case .menuEnded: 18
    case .folderPanelEnded: 19
    case .askedForMenu: 20
    case .allowed: 21
    case .notificationClicked: 22
    case .notificationGiven: 23
    case .fontsOfOneWidth: 24
    case .ofTheOtherWindow: 25
    case .theKeysNotTaken: 26
    }
  }

  private func write(into writer: inout Writer) {
    switch self {
    case .window(let state): writer.put(state)
    case .key(let key): writer.put(key)
    case .modifiers(let modifiers):
      writer.put(modifiers.code)
      writer.put(modifiers.flags)
    case .text(let text), .composition(let text): writer.put(text)
    case .mouse(let mouse): writer.put(mouse)
    case .wheel(let wheel): writer.put(wheel)
    case .pointerLeft, .windowClosed: break
    case .chosen(let number), .pressed(let number), .askedForMenu(let number),
      .notificationClicked(let number):
      writer.put(number)
    case .allowed(let allowed): writer.put(allowed.rawValue)
    case .clipboard(let number, let holds):
      writer.put(number)
      writer.put(holds)
    case .drawn(let answer), .opened(let answer), .clipboardWritten(let answer),
      .notificationGiven(let answer):
      writer.put(answer.number)
      writer.put(answer.done)
    case .metrics(let metrics): writer.put(metrics)
    case .startedAgain(let withDefaultConfiguration): writer.put(withDefaultConfiguration)
    case .menuEnded(let number, let line):
      writer.put(number)
      writer.put(line != nil)
      if let line {
        writer.put(line)
      }
    case .folderPanelEnded(let number, let folder):
      writer.put(number)
      writer.put(folder != nil)
      if let folder {
        writer.put(folder)
      }
    case .fontsOfOneWidth(let families): writer.put(families)
    case .ofTheOtherWindow(let configuration): writer.put(configuration.rawValue)
    case .theKeysNotTaken(let keys):
      writer.put(keys.ofOtherPrograms)
      writer.put(keys.withoutUse)
    }
  }
}

extension Writer {
  fileprivate mutating func put(_ place: CGPoint) {
    put(place.x)
    put(place.y)
  }

  fileprivate mutating func put(_ state: WindowState) {
    put(state.size.width)
    put(state.size.height)
    put(state.scale)
    put(state.isActive)
    put(state.isVisible)
    put(state.isMoving)
    put(state.isDark)
    put(state.doubleClickMilliseconds)
  }

  fileprivate mutating func put(_ key: KeyFacts) {
    put(key.phase.rawValue)
    put(key.code)
    put(key.flags)
    put(key.text)
    put(key.letters.given)
    put(key.letters.withoutModifiers)
    put(key.letters.withShift)
    put(key.letters.withCommand)
  }

  fileprivate mutating func put(_ mouse: MouseFacts) {
    put(mouse.phase.rawValue)
    put(mouse.button)
    put(mouse.clicks)
    put(mouse.flags)
    put(mouse.place)
    put(mouse.milliseconds)
  }

  fileprivate mutating func put(_ wheel: WheelFacts) {
    put(wheel.place)
    put(wheel.flags)
    put(wheel.right)
    put(wheel.down)
    put(wheel.isInPoints)
  }

  fileprivate mutating func put(_ holds: ClipboardHolds) {
    switch holds {
    case .neither: put(UInt8(0))
    case .text(let text):
      put(UInt8(1))
      put(text)
    case .files(let paths):
      put(UInt8(2))
      put(paths)
    case .more: put(UInt8(3))
    }
  }

  fileprivate mutating func put(_ metrics: Metrics) {
    put(metrics.number)
    put(CGFloat(metrics.cell.width) / metrics.cell.scale)
    put(CGFloat(metrics.cell.height) / metrics.cell.scale)
    put(UInt16(clamping: metrics.cell.width))
    put(UInt16(clamping: metrics.cell.height))
    put(metrics.interfaceLine)
    put(metrics.terminalLine)
    put(metrics.families)
  }

  fileprivate mutating func put(_ texts: [String]) {
    put(UInt16(clamping: texts.count))
    for text in texts.prefix(Int(UInt16.max)) {
      put(text)
    }
  }
}
