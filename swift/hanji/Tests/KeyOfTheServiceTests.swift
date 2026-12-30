import AppKit

private let codeOfK = UInt16(40)
private let codeOfF5 = UInt16(96)
private let f5 = "\u{F708}"

private struct Press {
  let scenario: String
  let written: String
  let key: KeyToPress
  let isTheKey: Bool
}

private let presses = [
  Press(
    scenario: "The key of the settings", written: "^~k",
    key: KeyToPress(code: codeOfK, letters: "k", flags: [.control, .option]), isTheKey: true),
  Press(
    scenario: "The key with one more modifier", written: "^~k",
    key: KeyToPress(code: codeOfK, letters: "K", flags: [.control, .option, .shift]),
    isTheKey: false),
  Press(
    scenario: "The key without one of its modifiers", written: "^~k",
    key: KeyToPress(code: codeOfK, letters: "k", flags: .control), isTheKey: false),
  Press(
    scenario: "Another letter with the same modifiers", written: "^~j",
    key: KeyToPress(code: codeOfK, letters: "k", flags: [.control, .option]), isTheKey: false),
  Press(
    scenario: "A key with Command and Shift", written: "@$k",
    key: KeyToPress(code: codeOfK, letters: "K", flags: [.command, .shift]), isTheKey: true),
  Press(
    scenario: "A key while Caps Lock is on", written: "^~k",
    key: KeyToPress(code: codeOfK, letters: "k", flags: [.control, .option, .capsLock]),
    isTheKey: true),
  Press(
    scenario: "The input source is Korean", written: "^~k",
    key: KeyToPress(code: codeOfK, letters: "ㅏ", flags: [.control, .option]), isTheKey: true),
  Press(
    scenario: "A function key", written: f5,
    key: KeyToPress(code: codeOfF5, letters: f5, flags: .function), isTheKey: true),
]

let testsOfTheKeyOfTheService =
  presses.map { press in
    Test(press.scenario) { () throws(TestFailure) in
      let key = try present(KeyOfTheService(written: press.written), "the key of the settings")
      try expect(key.isPressed(by: try press.key.event()), is: press.isTheKey)
    }
  } + [
    Test("A service without a key") { () throws(TestFailure) in
      try expect(KeyOfTheService(written: "") == nil, "no key is read")
    }
  ]
