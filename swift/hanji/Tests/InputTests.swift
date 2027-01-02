import AppKit

private let controlC = KeyToPress(code: 8, letters: "\u{3}", flags: .control)
private let optionB = KeyToPress(code: 11, letters: "∫", flags: .option)
private let optionReturn = KeyToPress(code: 36, letters: "\r", flags: .option)
private let commandT = KeyToPress(code: 17, letters: "t", flags: .command)
private let letterY = KeyToPress(code: 16, letters: "y", flags: [])

private struct Visit {
  let scenario: String
  let key: KeyVisit
  let text: String
  let keyText: String?
}

private func visit(
  _ own: String, _ confirmed: String, composition: String = ""
) -> (_ wasComposing: Bool, _ command: CommandOfAKey?) -> KeyVisit {
  { wasComposing, command in
    KeyVisit(
      own: own, wasComposing: wasComposing, command: command,
      typed: TypedText(confirmed: confirmed, composition: composition))
  }
}

private let visits = [
  Visit(scenario: "Enter", key: visit("\r", "한")(true, .another), text: "한", keyText: ""),
  Visit(
    scenario: "Tab and Escape", key: visit("\u{1B}", "한")(true, .another), text: "한",
    keyText: ""),
  Visit(scenario: "Space", key: visit(" ", "한 ")(true, nil), text: "한", keyText: " "),
  Visit(
    scenario: "An arrow with an input method that leaves the key to the app",
    key: visit("\u{F702}", "한")(true, .another), text: "한", keyText: ""),
  Visit(
    scenario: "The input method takes a key",
    key: visit("ㅎ", "", composition: "ㅎ")(false, nil), text: "", keyText: nil),
  Visit(
    scenario: "The input method leaves a key", key: visit("\u{F700}", "")(false, .another),
    text: "", keyText: ""),
  Visit(scenario: "A digit in Korean", key: visit("1", "1")(false, nil), text: "", keyText: "1"),
  Visit(
    scenario: "A syllable of three letters",
    key: visit("\u{7F}", "", composition: "아")(true, nil), text: "", keyText: nil),
  Visit(
    scenario: "The input method confirms the last letter and deletes it",
    key: visit("\u{7F}", "ㅇ")(true, .backspace), text: "", keyText: nil),
  Visit(
    scenario: "One more Backspace", key: visit("\u{7F}", "")(false, .backspace), text: "",
    keyText: ""),
  Visit(
    scenario: "A letter that is meant alone",
    key: visit("ㅋ", "ㅋ", composition: "ㅋ")(true, nil), text: "ㅋ", keyText: nil),
  Visit(
    scenario: "An Option key that the input method leaves",
    key: visit("∫", "한∫")(true, nil), text: "한", keyText: "∫"),
  Visit(
    scenario: "An Option key that the input method takes",
    key: visit("\r", "", composition: "한")(true, nil), text: "", keyText: nil),
  Visit(
    scenario: "No choice is made", key: visit("\u{1B}", "한")(true, nil), text: "한",
    keyText: nil),
  Visit(
    scenario: "Option types characters", key: visit("©", "©")(false, nil), text: "",
    keyText: "©"),
]

private func settings(
  everyKey: Bool = false, optionWith bound: BoundTo? = nil
) throws(TestFailure) -> FromApp {
  try order(3) { writer in
    writer.put(everyKey)
    writer.put(true)
    writer.put(UInt16(bound == nil ? 0 : 1))
    guard let bound else {
      return
    }
    writer.put(false)
    writer.put(true)
    switch bound {
    case .sign(let sign):
      writer.put(true)
      writer.put(sign)
    case .code(let code):
      writer.put(false)
      writer.put(code)
    }
  }
}

private func optionIsBound(
  with sign: String, onTheKey plain: String, withCommand: String
) throws(TestFailure) -> Bool {
  guard case .keys(let keys) = try settings(optionWith: .sign(sign)) else {
    throw .missing("the keys of the order")
  }
  return keys.bind(
    KeyFacts(
      phase: .press, code: optionB.code, flags: optionB.flags.told, text: "",
      letters: KeyLetters(
        given: optionB.letters, withoutModifiers: plain, withShift: "",
        withCommand: withCommand)))
}

@MainActor
func composing(_ text: String) throws(TestFailure) -> OtherSide {
  let other = try OtherSide()
  other.compose(text)
  try other.expectTold([.composition(text)])
  return other
}

private func pressed(_ key: KeyToPress) throws(TestFailure) -> ToApp {
  .key(KeyFacts(try key.event(), .press, text: ""))
}

@MainActor
let testsOfInput =
  visits.map { visit in
    Test(visit.scenario) { () throws(TestFailure) in
      let answer = KeyAnswer(visit.key)
      try expect(answer.text, is: visit.text)
      try expect(answer.keyText, is: visit.keyText)
    }
  } + [
    Test("The input method confirms the first letter of a syllable") {
      () throws(TestFailure) in
      let confirmed = visit("ㅎ", "ㅎ")(false, nil)
      try expect(confirmed.confirmsTheFirstLetterOfASyllable, "the key is handed over again")
      for other in [
        visit("ㅎ", "", composition: "ㅎ")(false, nil),
        visit("ㅋ", "ㅋ", composition: "ㅋ")(true, nil), visit("ㅋ", "ㅋ")(true, nil),
        visit("1", "1")(false, nil), visit("", "ㅎ")(false, nil), visit("ㅎㅏ", "ㅎㅏ")(false, nil),
      ] {
        try expect(
          !other.confirmsTheFirstLetterOfASyllable, "the key of \(other) is not handed over again")
      }
    },
    Test("A syllable grows") { () throws(TestFailure) in
      let other = try OtherSide()
      for syllable in ["ㅎ", "하", "한"] {
        other.compose(syllable)
      }
      try other.expectTold([.composition("ㅎ"), .composition("하"), .composition("한")])
    },
    Test("A choice") { () throws(TestFailure) in
      let other = try composing("한")
      other.insert("韓")
      try other.expectTold([.text("韓"), .composition("")])
    },
    Test("Control-C") { () throws(TestFailure) in
      let other = try composing("한")
      other.desk.input.keyDown(with: try controlC.event())
      try other.expectTold([.text("한"), .composition(""), try pressed(controlC)])
    },
    Test("A shortcut") { () throws(TestFailure) in
      let other = try composing("한")
      let isTaken = other.desk.input.performKeyEquivalent(with: try commandT.event())
      try expect(isTaken, "macOS looks for no menu item")
      try other.expectTold([.text("한"), .composition(""), try pressed(commandT)])
    },
    Test("Another tab") { () throws(TestFailure) in
      let other = try composing("한")
      other.desk.carryOut(try order(4) { _ in })
      try other.expectTold([.text("한"), .composition("")])
    },
    Test("The input method confirms as well") { () throws(TestFailure) in
      let other = try composing("한")
      other.desk.input.endTheComposition()
      other.desk.input.unmarkText()
      other.desk.input.endTheComposition()
      try other.expectTold([.text("한"), .composition("")])
    },
    Test("Control goes past the input method") { () throws(TestFailure) in
      let other = try OtherSide()
      other.desk.input.keyDown(with: try controlC.event())
      try other.expectTold([try pressed(controlC)])
    },
    Test("Option goes past the input method") { () throws(TestFailure) in
      let other = try OtherSide()
      other.desk.input.keyDown(with: try optionB.event())
      try other.expectTold([try pressed(optionB)])
    },
    Test("A question is open") { () throws(TestFailure) in
      let other = try OtherSide()
      other.desk.carryOut(try settings(everyKey: true))
      other.desk.input.keyDown(with: try letterY.event())
      try other.expectTold([try pressed(letterY)])
    },
    Test("The configuration binds keys of the program and of the input method") {
      () throws(TestFailure) in
      let other = try composing("한")
      other.desk.carryOut(try settings(optionWith: .code(optionReturn.code)))
      other.desk.input.keyDown(with: try optionReturn.event())
      try other.expectTold([.text("한"), .composition(""), try pressed(optionReturn)])
    },
    Test("A binding with Option in Korean") { () throws(TestFailure) in
      try expect(
        try optionIsBound(with: "b", onTheKey: "ㅠ", withCommand: "b"), "the key ㅠ is b")
      try expect(
        try !optionIsBound(with: "n", onTheKey: "ㅠ", withCommand: "b"), "the key ㅠ is not n")
    },
    Test("A binding with Option in a Latin layout that changes with Command") {
      () throws(TestFailure) in
      try expect(
        try optionIsBound(with: "x", onTheKey: "x", withCommand: "b"),
        "the letter without Command counts")
      try expect(
        try !optionIsBound(with: "b", onTheKey: "x", withCommand: "b"),
        "the letter with Command does not")
    },
    Test("A binding with Option on a key without a Latin letter") { () throws(TestFailure) in
      try expect(
        try optionIsBound(with: "ㅠ", onTheKey: "ㅠ", withCommand: ""), "its own letter counts")
    },
    Test("A held key is told as a repeat") { () throws(TestFailure) in
      let other = try OtherSide()
      let event = try controlC.event(isARepeat: true)
      other.desk.input.keyDown(with: event)
      try other.expectTold([.key(KeyFacts(event, .again, text: ""))])
    },
    Test("An emoji from the list") { () throws(TestFailure) in
      let other = try OtherSide()
      other.insert("🙂")
      try other.expectTold([.text("🙂")])
    },
    Test("A text from dictation") { () throws(TestFailure) in
      let other = try OtherSide()
      other.insert("안녕하세요")
      try other.expectTold([.text("안녕하세요")])
    },
  ]
