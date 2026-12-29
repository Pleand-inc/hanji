import AppKit
import Carbon.HIToolbox

extension Notification.Name {
  static let quickTerminalKeyPressed = Notification.Name("hanji.quick-terminal-key-pressed")
}

struct HotKey: Equatable {
  let code: UInt32
  let modifiers: UInt32

  init(code: UInt16, flags: NSEvent.ModifierFlags) {
    let ofCarbon: [(flag: NSEvent.ModifierFlags, modifier: Int)] = [
      (.command, cmdKey), (.shift, shiftKey), (.control, controlKey), (.option, optionKey),
    ]
    self.code = UInt32(code)
    modifiers = ofCarbon.filter { flags.contains($0.flag) }
      .reduce(0) { $0 | UInt32($1.modifier) }
  }
}

enum Refusal {
  case anotherProgramHasIt
  case other
}

@MainActor
protocol HoldsKeys {
  func take(_ key: HotKey, as number: UInt32) -> Refusal?
  func giveBack(_ number: UInt32)
}

struct HotKeysOfMacOS: HoldsKeys {
  func take(_ key: HotKey, as number: UInt32) -> Refusal? {
    .other
  }

  func giveBack(_ number: UInt32) {}

  func tellThePress() {
    NotificationCenter.default.post(name: .quickTerminalKeyPressed, object: nil)
  }
}
