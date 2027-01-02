import AppKit

private let startOfAnEmptyText = NSRange(location: 0, length: 0)

@MainActor
private func expectAnEmptyText(in input: Input) throws(TestFailure) {
  try expect(input.hasMarkedText(), is: false)
  try expect(input.markedRange(), is: noText)
  try expect(input.selectedRange(), is: startOfAnEmptyText)
}

@MainActor
let testsOfCompositions = [
  Test("The input method is told of an empty text") { () throws(TestFailure) in
    let other = try OtherSide()
    try expectAnEmptyText(in: other.desk.input)
    other.insert("한")
    try expectAnEmptyText(in: other.desk.input)
    other.compose("글")
    other.insert("글")
    try expectAnEmptyText(in: other.desk.input)
    other.compose("다")
    other.desk.input.endTheComposition()
    try expectAnEmptyText(in: other.desk.input)
  },
  Test("The input method is told of the composition") { () throws(TestFailure) in
    let other = try OtherSide()
    let input = other.desk.input
    let second = NSRange(location: 1, length: 1)
    let place = CGRect(x: 40, y: 60, width: 8, height: 16)
    let font = NSFont.systemFont(ofSize: 13)
    input.stand(at: place, font: font)
    input.setMarkedText("한글", selectedRange: second, replacementRange: noText)
    try expect(input.hasMarkedText(), is: true)
    try expect(input.markedRange(), is: NSRange(location: 0, length: 2))
    try expect(input.selectedRange(), is: second)
    let onTheScreen = other.desk.window.convertToScreen(place)
    try expect(input.placeOnTheScreen(ofLetter: 0), is: onTheScreen)
    let before = ("한" as NSString).size(withAttributes: [.font: font]).width
    try expect(
      input.placeOnTheScreen(ofLetter: 1), is: onTheScreen.offsetBy(dx: before, dy: 0))
  },
  Test("The input method reads the composition") { () throws(TestFailure) in
    let typed = TypedText(confirmed: "", composition: "한글")
    try expect(typed.text(in: NSRange(location: 1, length: 1)), is: "글")
    for range in [noText, startOfAnEmptyText, NSRange(location: 1, length: 2)] {
      try expect(typed.text(in: range), is: nil)
    }
  },
  Test("A text that the key confirmed stands before the composition") {
    () throws(TestFailure) in
    let confirmed = TypedText(confirmed: "한", composition: "")
    try expect(confirmed.rangeOfTheComposition, is: noText)
    try expect(
      confirmed.range(ofTheChosen: startOfAnEmptyText), is: NSRange(location: 1, length: 0))
    try expect(confirmed.text(in: NSRange(location: 0, length: 1)), is: "한")
    try expect(confirmed.text(before: 1), is: "한")
    let both = TypedText(confirmed: "한", composition: "글")
    try expect(both.rangeOfTheComposition, is: NSRange(location: 1, length: 1))
    try expect(
      both.range(ofTheChosen: NSRange(location: 1, length: 0)), is: NSRange(location: 2, length: 0))
    try expect(
      both.range(ofTheChosen: NSRange(location: NSNotFound, length: 0)),
      is: NSRange(location: 2, length: 0))
  },
  Test("The input method takes back a text that the key confirmed") { () throws(TestFailure) in
    let first = NSRange(location: 0, length: 1)
    let choice = TypedText(confirmed: "", composition: "韓")
    try expect(
      TypedText(confirmed: "한", composition: "").taking(choice, inPlaceOf: first), is: choice)
    try expect(
      TypedText(confirmed: "한1", composition: "").taking(
        TypedText(confirmed: "韓", composition: ""), inPlaceOf: first),
      is: TypedText(confirmed: "韓1", composition: ""))
    try expect(
      TypedText(confirmed: "한", composition: "").taking(
        TypedText(confirmed: "", composition: "ㄱ"), inPlaceOf: noText),
      is: TypedText(confirmed: "한", composition: "ㄱ"))
  },
  Test("A composition with attributes") { () throws(TestFailure) in
    let other = try OtherSide()
    other.desk.input.setMarkedText(
      NSAttributedString(string: "한"), selectedRange: startOfAnEmptyText,
      replacementRange: noText)
    other.desk.input.insertText(NSAttributedString(string: "韓"), replacementRange: noText)
    try other.expectTold([.composition("한"), .text("韓"), .composition("")])
  },
  Test("The same letter is typed again and again") { () throws(TestFailure) in
    let other = try OtherSide()
    other.desk.input.tell(TypedText(confirmed: "", composition: "ㅋ"))
    try other.expectTold([.composition("ㅋ")])
    for _ in 1...2 {
      other.desk.input.tell(TypedText(confirmed: "ㅋ", composition: "ㅋ"))
      try other.expectTold([.text("ㅋ"), .composition("ㅋ")])
    }
    other.desk.input.tell(TypedText(confirmed: "ㅋ", composition: ""))
    try other.expectTold([.text("ㅋ"), .composition("")])
  },
  Test("Three Backspaces on a syllable of three letters") { () throws(TestFailure) in
    let other = try composing("안")
    for rest in ["아", "ㅇ", ""] {
      other.compose(rest)
      try other.expectTold([.composition(rest)])
    }
  },
  Test("A click while a syllable is composed") { () throws(TestFailure) in
    let other = try composing("다")
    let canvas = other.desk.canvas
    canvas.mouseDown(with: try press(numbered: 1))
    try other.expectTold([.text("다"), .composition(""), told(.press, in: canvas.bounds)])
    other.compose("ㅎ")
    other.compose("하")
    try other.expectTold([.composition("ㅎ"), .composition("하")])
  },
  Test("The window is not active while a syllable is composed") { () throws(TestFailure) in
    let other = try composing("한")
    let desk = other.desk
    let change = Notification(name: NSWindow.willStartLiveResizeNotification)
    desk.windowWillStartLiveResize(change)
    try other.expectTold([
      .text("한"), .composition(""), .window(stateOfAWindowBehindOthers(desk, isMoving: true)),
    ])
    desk.windowDidEndLiveResize(change)
    try other.expectTold([.window(stateOfAWindowBehindOthers(desk, isMoving: false))])
  },
]
