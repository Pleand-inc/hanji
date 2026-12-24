import AppKit

@MainActor
let testsOfCompositions = [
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
