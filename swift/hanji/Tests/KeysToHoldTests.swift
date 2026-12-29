import AppKit
import Carbon.HIToolbox

final class MadeUpSystem: HoldsKeys {
  private(set) var held: [UInt32: HotKey] = [:]
  private(set) var calls = 0
  var ofAnotherProgram: [HotKey] = []

  func take(_ key: HotKey, as number: UInt32) -> Refusal? {
    calls += 1
    guard !ofAnotherProgram.contains(key) else {
      return .anotherProgramHasIt
    }
    guard held[number] == nil, !held.values.contains(key) else {
      return .other
    }
    held[number] = key
    return nil
  }

  func giveBack(_ number: UInt32) {
    calls += 1
    held[number] = nil
  }

  var codes: [UInt32] { held.values.map(\.code).sorted() }
}

private let codeOfT = UInt16(kVK_ANSI_T)
private let codeOfK = UInt16(kVK_ANSI_K)
private let codeOfTheSemicolon = UInt16(kVK_ANSI_Semicolon)
private let codeOfReturn = UInt16(kVK_Return)
private let controlAndOption: NSEvent.ModifierFlags = [.control, .option]

private func key(_ code: UInt16, _ plain: String, withCommand: String) -> KeyOfALayout {
  KeyOfALayout(
    code: code,
    letters: KeyLetters(
      given: "", withoutModifiers: plain, withShift: "", withCommand: withCommand))
}

private let us = [
  key(codeOfT, "t", withCommand: "t"), key(codeOfK, "k", withCommand: "k"),
  key(codeOfTheSemicolon, ";", withCommand: ";"),
]
private let korean = [
  key(codeOfT, "ㅅ", withCommand: "t"), key(codeOfK, "ㅏ", withCommand: "k"),
  key(codeOfTheSemicolon, ";", withCommand: ";"),
]
private let withKAndTInEachOthersPlace = [
  key(codeOfT, "k", withCommand: "k"), key(codeOfK, "t", withCommand: "t"),
]

private func asked(_ written: String, _ key: BoundTo) -> KeyFromEveryApp {
  KeyFromEveryApp(written: written, flags: controlAndOption.told, key: key)
}

private let enter = asked("ctrl+opt+return", .code(codeOfReturn))
private let t = asked("ctrl+opt+t", .sign("t"))
private let k = asked("ctrl+opt+k", .sign("k"))
private let nothingRefused = KeysNotTaken(ofOtherPrograms: [], withoutUse: [])

@MainActor
let testsOfTheKeysToHold = [
  Test("No key is set") { () throws(TestFailure) in
    let system = MadeUpSystem()
    var keys = KeysToHold()
    try expect(keys.hold([], in: us, by: system), is: nothingRefused)
    try expect(system.calls, is: 0)
  },
  Test("Another key is saved") { () throws(TestFailure) in
    let system = MadeUpSystem()
    var keys = KeysToHold()
    try expect(keys.hold([enter, t], in: us, by: system), is: nothingRefused)
    let callsBefore = system.calls
    try expect(keys.hold([enter, k], in: us, by: system), is: nothingRefused)
    try expect(system.codes, is: [UInt32(codeOfReturn), UInt32(codeOfK)].sorted())
    try expect(system.calls - callsBefore, is: 2)
    try expect(keys.hold([], in: us, by: system), is: nothingRefused)
    try expect(system.codes, is: [])
  },
  Test("Another program has the key") { () throws(TestFailure) in
    let system = MadeUpSystem()
    system.ofAnotherProgram = [HotKey(code: codeOfReturn, flags: controlAndOption)]
    var keys = KeysToHold()
    let refused = KeysNotTaken(ofOtherPrograms: [enter.written], withoutUse: [])
    try expect(keys.hold([enter, t], in: us, by: system), is: refused)
    try expect(system.codes, is: [UInt32(codeOfT)])
    system.ofAnotherProgram = []
    try expect(keys.ask(system), is: nothingRefused)
    try expect(system.held.count, is: 2)
  },
  Test("The layout is Korean") { () throws(TestFailure) in
    try expect(HotKey(t, in: korean), is: HotKey(code: codeOfT, flags: controlAndOption))
  },
  Test("The layout changes") { () throws(TestFailure) in
    let system = MadeUpSystem()
    var keys = KeysToHold()
    try expect(keys.hold([t], in: us, by: system), is: nothingRefused)
    try expect(keys.follow(korean, by: system), is: nil)
    try expect(keys.follow(withKAndTInEachOthersPlace, by: system), is: nothingRefused)
    try expect(system.codes, is: [UInt32(codeOfK)])
  },
  Test("The layout has no key with the letter") { () throws(TestFailure) in
    let system = MadeUpSystem()
    var keys = KeysToHold()
    let withoutUse = KeysNotTaken(ofOtherPrograms: [], withoutUse: [t.written])
    try expect(keys.hold([t], in: [], by: system), is: withoutUse)
    try expect(system.calls, is: 0)
  },
  Test("The modifiers of a key as macOS numbers them") { () throws(TestFailure) in
    let each: [(NSEvent.ModifierFlags, Int)] = [
      (.command, cmdKey), (.shift, shiftKey), (.control, controlKey), (.option, optionKey),
      (controlAndOption, controlKey | optionKey),
    ]
    for (flags, modifiers) in each {
      try expect(HotKey(code: codeOfT, flags: flags).modifiers, is: UInt32(modifiers))
    }
  },
  Test("The keys of the layout in use are read") { () throws(TestFailure) in
    try expect(
      HotKey(asked("ctrl+opt+1", .sign("1")), in: KeyOfALayout.now()) != nil,
      "the layout has a key for the digit 1")
  },
]
