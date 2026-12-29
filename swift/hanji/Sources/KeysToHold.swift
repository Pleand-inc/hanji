import AppKit

private let codesOfTheKeysWithALetter = 0...UInt16(95)

struct KeyOfALayout {
  let code: UInt16
  let letters: KeyLetters

  @MainActor
  static func now() -> [KeyOfALayout] {
    codesOfTheKeysWithALetter.compactMap { code in
      let event = NSEvent.keyEvent(
        with: .keyDown, location: .zero, modifierFlags: [], timestamp: 0, windowNumber: 0,
        context: nil, characters: "", charactersIgnoringModifiers: "", isARepeat: false,
        keyCode: code)
      return event.map { KeyOfALayout(code: code, letters: KeyLetters(of: $0)) }
    }
  }
}

extension HotKey {
  init?(_ key: KeyFromEveryApp, in layout: [KeyOfALayout]) {
    let flags = NSEvent.ModifierFlags(rawValue: UInt(key.flags))
    switch key.key {
    case .code(let code): self.init(code: code, flags: flags)
    case .sign(let sign):
      guard let found = layout.first(where: { $0.letters.latin(with: flags) == sign }) else {
        return nil
      }
      self.init(code: found.code, flags: flags)
    }
  }
}

struct KeysToHold {
  private struct Taken {
    let number: UInt32
    let key: HotKey
  }

  private var asked: [KeyFromEveryApp] = []
  private var found: [HotKey?] = []
  private var taken: [Taken] = []

  var isEmpty: Bool { asked.isEmpty }

  @MainActor
  mutating func hold(
    _ keys: [KeyFromEveryApp], in layout: [KeyOfALayout], by system: any HoldsKeys
  ) -> KeysNotTaken {
    asked = keys
    found = keys.map { HotKey($0, in: layout) }
    return ask(system)
  }

  @MainActor
  mutating func follow(
    _ layout: [KeyOfALayout], by system: any HoldsKeys
  ) -> KeysNotTaken? {
    let foundNow = asked.map { HotKey($0, in: layout) }
    guard foundNow != found else {
      return nil
    }
    found = foundNow
    return ask(system)
  }

  @MainActor
  mutating func ask(_ system: any HoldsKeys) -> KeysNotTaken {
    for one in taken where !found.contains(one.key) {
      system.giveBack(one.number)
    }
    taken.removeAll { !found.contains($0.key) }
    var ofOtherPrograms: [String] = []
    var withoutUse: [String] = []
    for (key, hotKey) in zip(asked, found) {
      guard let hotKey else {
        withoutUse.append(key.written)
        continue
      }
      switch take(hotKey, from: system) {
      case nil: break
      case .anotherProgramHasIt: ofOtherPrograms.append(key.written)
      case .other: withoutUse.append(key.written)
      }
    }
    return KeysNotTaken(ofOtherPrograms: ofOtherPrograms, withoutUse: withoutUse)
  }

  @MainActor
  private mutating func take(_ key: HotKey, from system: any HoldsKeys) -> Refusal? {
    guard !taken.contains(where: { $0.key == key }) else {
      return nil
    }
    let number = taken.reduce(0) { max($0, $1.number) } + 1
    let refusal = system.take(key, as: number)
    if refusal == nil {
      taken.append(Taken(number: number, key: key))
    }
    return refusal
  }
}
