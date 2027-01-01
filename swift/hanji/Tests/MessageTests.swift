import AppKit

private let hangulInUTF8: [UInt8] = [3, 0, 0, 0, 0xED, 0x95, 0x9C]
private let two: [UInt8] = [0, 0, 0, 0x40]
private let half: [UInt8] = [0, 0, 0, 0x3F]

private let told: [(message: ToApp, bytes: [UInt8])] = [
  (
    .window(
      WindowState(
        size: CGSize(width: 2, height: 0.5), scale: 2, isActive: true, isVisible: false,
        isMoving: true, isDark: false, doubleClickMilliseconds: 500)),
    [1] + two + half + two + [1, 0, 1, 0, 0xF4, 1, 0, 0]
  ),
  (
    .key(
      KeyFacts(
        phase: .again, code: 8, flags: 0x4_0000, text: "",
        letters: KeyLetters(
          given: "\u{3}", withoutModifiers: "c", withShift: "C", withCommand: "c"))),
    [2, 2, 8, 0, 0, 0, 4, 0, 0, 0, 0, 0]
      + [1, 0, 0, 0, 3, 1, 0, 0, 0, 0x63, 1, 0, 0, 0, 0x43, 1, 0, 0, 0, 0x63]
  ),
  (.modifiers(ModifierFacts(code: 0x38, flags: 0x2_0002)), [3, 0x38, 0, 2, 0, 2, 0]),
  (.text("한"), [4] + hangulInUTF8),
  (.composition("한"), [5] + hangulInUTF8),
  (
    .mouse(
      MouseFacts(
        phase: .drag, button: 1, clicks: 2, flags: 0, place: CGPoint(x: 0.5, y: 2),
        milliseconds: 258)),
    [6, 3, 1, 2, 0, 0, 0, 0] + half + two + [2, 1, 0, 0, 0, 0, 0, 0]
  ),
  (
    .wheel(
      WheelFacts(
        place: CGPoint(x: 0.5, y: 2), flags: 0, right: 2, down: 0.5, isInPoints: true)),
    [7] + half + two + [0, 0, 0, 0] + two + half + [1]
  ),
  (.pointerLeft, [8]),
  (.chosen(7), [9, 7, 0, 0, 0]),
  (.clipboard(7, .neither), [10, 7, 0, 0, 0, 0]),
  (.clipboard(7, .text("한")), [10, 7, 0, 0, 0, 1] + hangulInUTF8),
  (.clipboard(7, .files(["한"])), [10, 7, 0, 0, 0, 2, 1, 0] + hangulInUTF8),
  (.clipboard(7, .more), [10, 7, 0, 0, 0, 3]),
  (.drawn(Answer(number: 7, done: true)), [11, 7, 0, 0, 0, 1]),
  (
    .metrics(
      Metrics(
        number: 7, families: ["한"], cell: CellSize(width: 4, height: 1, baseline: 1, scale: 2),
        interfaceLine: 2, terminalLine: 0.5)),
    [12, 7, 0, 0, 0] + two + half + [4, 0, 1, 0] + two + half + [1, 0] + hangulInUTF8
  ),
  (.startedAgain(withDefaultConfiguration: true), [13, 1]),
  (.pressed(7), [14, 7, 0, 0, 0]),
  (.opened(Answer(number: 7, done: false)), [15, 7, 0, 0, 0, 0]),
  (.clipboardWritten(Answer(number: 7, done: true)), [16, 7, 0, 0, 0, 1]),
  (.windowClosed, [17]),
  (.menuEnded(7, line: nil), [18, 7, 0, 0, 0, 0]),
  (.menuEnded(7, line: 2), [18, 7, 0, 0, 0, 1, 2, 0, 0, 0]),
  (.folderPanelEnded(7, folder: nil), [19, 7, 0, 0, 0, 0]),
  (.folderPanelEnded(7, folder: "한"), [19, 7, 0, 0, 0, 1] + hangulInUTF8),
  (.askedForMenu(7), [20, 7, 0, 0, 0]),
  (.allowed(.undecided), [21, 0]),
  (.allowed(.nothing), [21, 1]),
  (.allowed(.notifications), [21, 2]),
  (.allowed(.notificationsAndMarks), [21, 3]),
  (.notificationClicked(7), [22, 7, 0, 0, 0]),
  (.notificationGiven(Answer(number: 7, done: true)), [23, 7, 0, 0, 0, 1]),
  (.fontsOfOneWidth(["한"]), [24, 1, 0] + hangulInUTF8),
  (.ofTheOtherWindow(.readsTheFilesAgain), [25, 1]),
  (.ofTheOtherWindow(.isTheDefault), [25, 2]),
  (.ofTheOtherWindow(.isThatOfTheFiles), [25, 3]),
  (
    .theKeysNotTaken(KeysNotTaken(ofOtherPrograms: ["한"], withoutUse: [])),
    [26, 1, 0] + hangulInUTF8 + [0, 0]
  ),
  (
    .theKeysNotTaken(KeysNotTaken(ofOtherPrograms: [], withoutUse: ["한"])),
    [26, 0, 0, 1, 0] + hangulInUTF8
  ),
]

private let refused: [(message: [UInt8], why: Malformed)] = [
  ([1, 0, 0, 0, 255], .kind(255)),
  ([2, 0, 0, 0, 13, 0], .goesOn(1)),
  ([2, 0, 0, 0, 12, 6], .value(6)),
  ([2, 0, 0, 0, 25, 4], .value(4)),
  ([3, 0, 0, 0, 26, 1, 0], .endsEarly),
  ([7, 0, 0, 0, 27, 5, 0, 0, 0x20, 0x42, 1], .value(5)),
  ([2, 0, 0, 0, 28, 0], .value(0)),
  ([2, 0, 0, 0, 28, 4], .value(4)),
  ([5, 0, 0, 0, 7, 1, 0, 0, 0], .endsEarly),
  ([5, 0, 0, 0, 3, 2, 0, 0, 0], .value(2)),
  ([0, 0, 0, 0], .length(0)),
  ([1, 0, 0, 1], .length(16_777_217)),
]

private func whyRefused(_ bytes: [UInt8]) -> Malformed? {
  var incoming = Incoming()
  incoming.add(Data(bytes))
  do throws(Malformed) {
    let order = try incoming.next().map { message throws(Malformed) in try FromApp(message) }
    return order == nil ? .endsEarly : nil
  } catch {
    return error
  }
}

private func messages(in incoming: inout Incoming) throws(TestFailure) -> [[UInt8]] {
  var bodies: [[UInt8]] = []
  do throws(Malformed) {
    while let message = try incoming.next() {
      bodies.append([message.kind] + message.body)
    }
  } catch {
    throw .notRead(error)
  }
  return bodies
}

private func keysFromEveryApp(in bytes: [UInt8]) throws(TestFailure) -> [KeyFromEveryApp] {
  let got = try order(26) { writer in
    for byte in bytes {
      writer.put(byte)
    }
  }
  guard case .takeTheKeysFromEveryApp(let keys) = got else {
    throw .missing("the keys from every app")
  }
  return keys
}

private func options(_ edge: UInt8, hides: Bool) throws(TestFailure) -> QuickTerminalOptions {
  let got = try order(27) { writer in
    writer.put(edge)
    writer.put(CGFloat(33.5))
    writer.put(hides)
  }
  guard case .useTheQuickTerminalOptions(let options) = got else {
    throw .missing("the options of the quick terminal")
  }
  return options
}

@MainActor
let testsOfMessages = [
  Test("The options of the quick terminal") { () throws(TestFailure) in
    let edges: [(number: UInt8, edge: EdgeOfTheScreen)] = [
      (1, .top), (2, .bottom), (3, .left), (4, .right),
    ]
    for (number, edge) in edges {
      for hides in [true, false] {
        let place = PlaceAtAnEdge(edge: edge, percent: 33.5)
        try expect(
          try options(number, hides: hides),
          is: QuickTerminalOptions(place: place, hidesWithoutTheKeyboard: hides))
      }
    }
  },
  Test("The keys that the configuration names") { () throws(TestFailure) in
    let bytes: [UInt8] =
      [2, 0] + hangulInUTF8 + [0, 0, 0xC, 0, 0, 0x24, 0]
      + hangulInUTF8 + [0, 0, 0x10, 0, 1, 1, 0, 0, 0, 0x74]
    try expect(
      try keysFromEveryApp(in: bytes),
      is: [
        KeyFromEveryApp(written: "한", flags: 0xC_0000, key: .code(0x24)),
        KeyFromEveryApp(written: "한", flags: 0x10_0000, key: .sign("t")),
      ])
    try expect(try keysFromEveryApp(in: [0, 0]), is: [])
  },
  Test("The bytes of what the window tells") { () throws(TestFailure) in
    for one in told {
      let length = UInt8(one.bytes.count)
      try expect(Array(one.message.message.bytes), is: [length, 0, 0, 0] + one.bytes)
    }
  },
  Test("Messages arrive in pieces and together") { () throws(TestFailure) in
    var incoming = Incoming()
    incoming.add(Data([5, 0, 0, 0, 7, 0]))
    try expect(try messages(in: &incoming), is: [])
    incoming.add(Data([0, 0, 0, 1, 0, 0, 0, 13, 1]))
    try expect(try messages(in: &incoming), is: [[7, 0, 0, 0, 0], [13]])
  },
  Test("A message that is not one of the app is refused") { () throws(TestFailure) in
    for one in refused {
      try expect(whyRefused(one.message), is: one.why)
    }
  },
]
