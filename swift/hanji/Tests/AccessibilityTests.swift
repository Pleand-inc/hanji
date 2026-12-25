import AppKit

private let cell = CGSize(width: 10, height: 20)

private struct ShownTerminal {
  var number: UInt32 = 1
  var box = CGRect(x: 0, y: 0, width: 200, height: 100)
  var isFocused = true
  var start = (row: 0, column: 0)
  var end = (row: 0, column: 0)
  var rows = ["ls", "", "a한b"]

  func write(into writer: inout Writer) {
    writer.put(number)
    writer.put(UInt32(0))
    writer.put(box: box)
    writer.put("터미널")
    writer.put(false)
    writer.put(UInt8(5))
    writer.put(cell.width)
    writer.put(cell.height)
    writer.put(isFocused)
    for place in [start, end] {
      writer.put(UInt16(place.row))
      writer.put(UInt16(place.column))
    }
    writer.put(UInt16(rows.count))
    for row in rows {
      writer.put(clusters: Row(row).letters)
    }
  }
}

private struct ShownNode {
  let number: UInt32
  let list: UInt32
  let label: String
  var hasAMenu = false
  let kind: [UInt8]

  func write(into writer: inout Writer) {
    writer.put(number)
    writer.put(list)
    writer.put(box: CGRect(x: 0, y: 0, width: 100, height: 20))
    writer.put(label)
    writer.put(hasAMenu)
    for byte in kind {
      writer.put(byte)
    }
  }
}

private func orderOfElements(
  _ terminals: [ShownTerminal], _ nodes: [ShownNode] = []
) throws(TestFailure) -> FromApp {
  try order(6) { writer in
    writer.put(UInt16(terminals.count + nodes.count))
    for terminal in terminals {
      terminal.write(into: &writer)
    }
    for node in nodes {
      node.write(into: &writer)
    }
  }
}

private func facts(_ terminals: [ShownTerminal]) throws(TestFailure) -> [ElementFacts] {
  guard case .elements(let facts) = try orderOfElements(terminals) else {
    throw .missing("the elements of the order")
  }
  return facts
}

@MainActor
private func elements(
  in other: OtherSide, _ terminals: [ShownTerminal], _ nodes: [ShownNode] = []
) throws(TestFailure) -> [Element] {
  other.desk.carryOut(try orderOfElements(terminals, nodes))
  return try present(
    other.desk.content.accessibilityChildren() as? [Element], "the elements of the window")
}

@MainActor
private func element(_ terminal: ShownTerminal) throws(TestFailure) -> Element {
  try present(try elements(in: try OtherSide(), [terminal]).first, "the terminal")
}

@MainActor
private func elementsOfAView() -> Elements {
  Elements(
    talk: Talk(reading: Pipe().fileHandleForReading, writing: Pipe().fileHandleForWriting),
    view: NSView(frame: CGRect(x: 0, y: 0, width: 200, height: 200)))
}

private let rowsOfTheList = [
  ShownNode(number: 10, list: 0, label: "에이전트", kind: [1]),
  ShownNode(number: 11, list: 10, label: "정산, 허락 필요", kind: [2, 0]),
  ShownNode(number: 12, list: 10, label: "결제", kind: [2, 1]),
  ShownNode(number: 13, list: 10, label: "배송", hasAMenu: true, kind: [2, 0]),
  ShownNode(number: 14, list: 0, label: "새 탭 열기", kind: [3]),
]

@MainActor
private func entries(_ all: [Element]) throws(TestFailure) -> [Element] {
  try present(all.first?.accessibilityChildren() as? [Element], "the entries of the list")
}

@MainActor
let testsOfAccessibility = [
  Test("The drawer is open") { () throws(TestFailure) in
    let drawer = ShownTerminal(
      number: 2, box: CGRect(x: 0, y: 100, width: 200, height: 40), isFocused: false,
      rows: ["pwd"])
    let areas = try elements(in: try OtherSide(), [ShownTerminal(), drawer])
    try expect(
      areas.map { $0.accessibilityValue() as? String }, is: ["ls\n\na한b", "pwd"])
    try expect(areas.map { $0.accessibilityRole() == .textArea }, is: [true, true])
  },
  Test("A long history") { () throws(TestFailure) in
    let area = try element(ShownTerminal())
    try expect(
      area.accessibilityString(for: area.accessibilityVisibleCharacterRange()), is: "ls\n\na한b")
  },
  Test("A tool asks for a line, a text and a point") { () throws(TestFailure) in
    let area = try element(ShownTerminal())
    let syllable = NSRange(location: 5, length: 1)
    try expect(area.accessibilityLine(for: syllable.location), is: 2)
    try expect(area.accessibilityString(for: syllable), is: "한")
    let frame = area.accessibilityFrame()
    for column in [CGFloat(1.5), 2.5] {
      let point = NSPoint(x: frame.minX + column * cell.width, y: frame.maxY - 2.5 * cell.height)
      try expect(area.accessibilityRange(for: point), is: syllable)
    }
    try expect(area.accessibilityRange(forLine: 2), is: NSRange(location: 4, length: 3))
  },
  Test("The frame of a syllable") { () throws(TestFailure) in
    let other = try OtherSide()
    let area = try present(try elements(in: other, [ShownTerminal()]).first, "the terminal")
    let content = other.desk.content.bounds
    let wanted = other.desk.window.convertToScreen(
      NSRect(x: 10, y: content.height - 60, width: 20, height: 20))
    try expect(area.accessibilityFrame(for: NSRange(location: 5, length: 1)), is: wanted)
  },
  Test("The user scrolls") { () throws(TestFailure) in
    let other = try OtherSide()
    let before = try elements(in: other, [ShownTerminal()])
    let after = try elements(in: other, [ShownTerminal(rows: ["earlier"])])
    try expect(before.first === after.first, "the text area is the same element")
    try expect(after.first?.accessibilityValue() as? String, is: "earlier")
  },
  Test("The focus moves to the drawer") { () throws(TestFailure) in
    let agent = ShownTerminal(isFocused: false)
    let areas = try elements(in: try OtherSide(), [agent, ShownTerminal(number: 2)])
    try expect(areas.map { $0.isAccessibilityFocused() }, is: [false, true])
    let focused = NSApplication.shared.accessibilityApplicationFocusedUIElement() as? Element
    try expect(focused === areas.last, "the app names the drawer as its focused element")
  },
  Test("The cursor moves") { () throws(TestFailure) in
    let area = try element(ShownTerminal(start: (2, 3), end: (2, 3)))
    try expect(area.accessibilitySelectedTextRange(), is: NSRange(location: 6, length: 0))
    try expect(area.accessibilityInsertionPointLineNumber(), is: 2)
  },
  Test("A word is selected") { () throws(TestFailure) in
    let area = try element(ShownTerminal(start: (2, 0), end: (2, 3)))
    try expect(area.accessibilitySelectedTextRange(), is: NSRange(location: 4, length: 2))
    try expect(area.accessibilitySelectedText(), is: "a한")
  },
  Test("A notice for each change of the focused terminal") { () throws(TestFailure) in
    let elements = elementsOfAView()
    let drawer = ShownTerminal(number: 2, isFocused: false)
    let changes: [(shown: [ShownTerminal], what: String?)] = [
      ([ShownTerminal(), drawer], "the first focus"),
      ([ShownTerminal(), drawer], nil),
      ([ShownTerminal(), ShownTerminal(number: 2, isFocused: false, rows: ["pwd"])], nil),
      ([ShownTerminal(start: (2, 1), end: (2, 1)), drawer], "the cursor"),
      ([ShownTerminal(start: (2, 0), end: (2, 3)), drawer], "the selected range"),
      ([ShownTerminal(start: (2, 0), end: (2, 3), rows: ["ls", "", "abc"]), drawer], "the text"),
      ([ShownTerminal(isFocused: false), ShownTerminal(number: 2)], "the focus"),
      ([ShownTerminal(isFocused: false)], nil),
    ]
    for change in changes {
      let changed = elements.focusedOneThatChanged(by: try facts(change.shown))
      try expect((changed == nil) == (change.what == nil), change.what ?? "nothing changed")
      try expect(changed?.isAccessibilityFocused() != false, "the notice is of the focused one")
    }
  },
  Test("The text, the selection and the focus change") { () throws(TestFailure) in
    let elements = elementsOfAView()
    let drawer = ShownTerminal(number: 2, isFocused: false)
    let written = ShownTerminal(rows: ["ls", "", "abc"])
    let selected = ShownTerminal(start: (2, 0), end: (2, 3), rows: ["ls", "", "abc"])
    let shown = [
      [ShownTerminal(), drawer], [written, drawer], [selected, drawer],
      [ShownTerminal(isFocused: false), ShownTerminal(number: 2)],
    ]
    for terminals in shown {
      let notice: AccessibilityNotification.LayoutChanged? = elements.noticeOfAChange(
        by: try facts(terminals))
      try expect(notice != nil, "a change of the layout is told")
    }
  },
  Test("An agent that waits") { () throws(TestFailure) in
    let all = try elements(in: try OtherSide(), [], rowsOfTheList)
    try expect(all.first?.accessibilityRole() == .list, "the list is a list")
    try expect(try entries(all).first?.accessibilityLabel(), is: "정산, 허락 필요")
  },
  Test("The entry of the shown tab") { () throws(TestFailure) in
    let all = try elements(in: try OtherSide(), [], rowsOfTheList)
    try expect(try entries(all).map { $0.isAccessibilitySelected() }, is: [false, true, false])
  },
  Test("A node outside the list") { () throws(TestFailure) in
    let button = try elements(in: try OtherSide(), [], rowsOfTheList).last
    try expect(button?.accessibilityRole() == .button, "it is a button")
    try expect(button?.accessibilityLabel(), is: "새 탭 열기")
  },
  Test("A press") { () throws(TestFailure) in
    let other = try OtherSide()
    let all = try elements(in: other, [], rowsOfTheList)
    let entry = try present(try entries(all).last, "the last entry")
    try expect(entry.accessibilityPerformPress(), "the entry takes the press")
    try other.expectTold([.pressed(13)])
  },
  Test("The menu of a node") { () throws(TestFailure) in
    let other = try OtherSide()
    let all = try entries(try elements(in: other, [], rowsOfTheList))
    let showing = #selector(NSAccessibilityElement.accessibilityPerformShowMenu)
    try expect(
      all.map { $0.isAccessibilitySelectorAllowed(showing) }, is: [false, false, true])
    try expect(all.map { $0.accessibilityPerformShowMenu() }, is: [false, false, true])
    try other.expectTold([.askedForMenu(13)])
  },
]
