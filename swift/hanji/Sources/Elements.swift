import AppKit

enum ElementKind {
  case list
  case entry(isSelected: Bool)
  case button
  case text
  case terminal(TerminalFacts)
}

struct ElementFacts {
  let number: UInt32
  let list: UInt32
  let box: CGRect
  let label: String
  let hasAMenu: Bool
  let kind: ElementKind

  init(from reader: inout Reader) throws(Malformed) {
    number = try reader.number(UInt32.self)
    list = try reader.number(UInt32.self)
    box = try CGRect(from: &reader)
    label = try reader.text()
    hasAMenu = try reader.flag()
    let value = try reader.number(UInt8.self)
    switch value {
    case 1: kind = .list
    case 2: kind = .entry(isSelected: try reader.flag())
    case 3: kind = .button
    case 4: kind = .text
    case 5: kind = .terminal(try TerminalFacts(from: &reader))
    default: throw .value(value)
    }
  }
}

struct GivenText: Equatable {
  let text: String
  let selected: NSRange
}

final class Element: NSAccessibilityElement {
  private(set) var given: GivenText?
  private var number: UInt32 = 0
  private var takesAPress = false
  private var hasAMenu = false
  private var elements: Elements?
  private var shown = ShownText([])
  private var cell = CGSize.zero

  func join(_ elements: Elements, number: UInt32) {
    self.elements = elements
    self.number = number
  }

  func show(_ facts: ElementFacts) {
    setAccessibilityLabel(facts.label)
    takesAPress = false
    hasAMenu = facts.hasAMenu
    given = nil
    switch facts.kind {
    case .list:
      setAccessibilityRole(.list)
    case .entry(let isSelected):
      setAccessibilityRole(.button)
      setAccessibilitySelected(isSelected)
      takesAPress = true
    case .button:
      setAccessibilityRole(.button)
      takesAPress = true
    case .text:
      setAccessibilityRole(.staticText)
      setAccessibilityValue(facts.label)
    case .terminal(let terminal):
      setAccessibilityRole(.textArea)
      show(terminal)
    }
  }

  private func show(_ terminal: TerminalFacts) {
    cell = terminal.cell
    shown = ShownText(terminal.rows)
    let selected = shown.range(from: terminal.start, to: terminal.end)
    given = GivenText(text: shown.text, selected: selected)
    setAccessibilityValue(shown.text)
    setAccessibilityNumberOfCharacters(shown.length)
    setAccessibilityVisibleCharacterRange(NSRange(location: 0, length: shown.length))
    setAccessibilitySelectedTextRange(selected)
    setAccessibilitySelectedText(shown.part(selected))
    setAccessibilityInsertionPointLineNumber(shown.line(of: selected.location))
    setAccessibilityFocused(terminal.isFocused)
  }

  override func accessibilityPerformPress() -> Bool {
    guard takesAPress, let elements else {
      return false
    }
    elements.performSelector(
      onMainThread: #selector(Elements.press(_:)), with: NSNumber(value: number),
      waitUntilDone: true)
    return true
  }

  override func accessibilityPerformShowMenu() -> Bool {
    guard hasAMenu, let elements else {
      return false
    }
    elements.performSelector(
      onMainThread: #selector(Elements.askForTheMenu(_:)), with: NSNumber(value: number),
      waitUntilDone: true)
    return true
  }

  override func isAccessibilitySelectorAllowed(_ selector: Selector) -> Bool {
    selector == #selector(accessibilityPerformShowMenu)
      ? hasAMenu : super.isAccessibilitySelectorAllowed(selector)
  }

  override func accessibilityLine(for index: Int) -> Int {
    shown.line(of: index)
  }

  override func accessibilityRange(forLine line: Int) -> NSRange {
    shown.lines.indices.contains(line)
      ? shown.lines[line] : NSRange(location: NSNotFound, length: 0)
  }

  override func accessibilityString(for range: NSRange) -> String? {
    shown.part(range)
  }

  override func accessibilityRange(for point: NSPoint) -> NSRange {
    let frame = accessibilityFrame()
    guard frame.contains(point), cell.width > 0, cell.height > 0 else {
      return NSRange(location: NSNotFound, length: 0)
    }
    return shown.range(
      at: TextPlace(
        row: Int((frame.maxY - point.y) / cell.height),
        column: Int((point.x - frame.minX) / cell.width)))
  }

  override func accessibilityFrame(for range: NSRange) -> NSRect {
    let frame = accessibilityFrame()
    let cells = shown.cells(of: range)
    guard !cells.isNull else {
      return .zero
    }
    return NSRect(
      x: frame.minX + cells.minX * cell.width, y: frame.maxY - cells.maxY * cell.height,
      width: cells.width * cell.width, height: cells.height * cell.height)
  }
}

@MainActor
final class Elements: NSObject {
  private let talk: Talk
  private let view: NSView
  private var kept: [UInt32: Element] = [:]
  private var focused: Element?

  init(talk: Talk, view: NSView) {
    self.talk = talk
    self.view = view
  }

  @objc func press(_ number: NSNumber) {
    talk.tell(.pressed(number.uint32Value))
  }

  @objc func askForTheMenu(_ number: NSNumber) {
    talk.tell(.askedForMenu(number.uint32Value))
  }

  func noticeOfAChange(by facts: [ElementFacts]) -> AccessibilityNotification.LayoutChanged? {
    focusedOneThatChanged(by: facts).map { AccessibilityNotification.LayoutChanged($0) }
  }

  func focusedOneThatChanged(by facts: [ElementFacts]) -> Element? {
    let before = focused
    let givenBefore = before?.given
    show(facts)
    guard let focused, focused !== before || focused.given != givenBefore else {
      return nil
    }
    return focused
  }

  private func show(_ facts: [ElementFacts]) {
    let before = kept
    kept = [:]
    for one in facts {
      let element = before[one.number] ?? Element()
      element.join(self, number: one.number)
      kept[one.number] = element
    }
    for one in facts {
      show(one, among: facts)
    }
    view.setAccessibilityChildren(facts.filter { $0.list == 0 }.compactMap { kept[$0.number] })
    let terminal = facts.first { one in
      if case .terminal(let terminal) = one.kind { terminal.isFocused } else { false }
    }
    focused = terminal.flatMap { kept[$0.number] }
    NSApplication.shared.setAccessibilityApplicationFocusedUIElement(focused)
  }

  private func show(_ one: ElementFacts, among facts: [ElementFacts]) {
    guard let element = kept[one.number] else {
      return
    }
    element.show(one)
    let list = facts.first { $0.number == one.list }
    if let list, let parent = kept[list.number] {
      element.setAccessibilityParent(parent)
      element.setAccessibilityFrameInParentSpace(placed(one.box, in: list.box))
    } else {
      element.setAccessibilityParent(view)
      element.setAccessibilityFrameInParentSpace(placed(one.box, in: view.bounds))
    }
    let children = facts.filter { $0.list == one.number }
    if case .list = one.kind {
      element.setAccessibilityChildren(children.compactMap { kept[$0.number] })
    }
  }

  private func placed(_ box: CGRect, in parent: CGRect) -> CGRect {
    CGRect(
      x: box.minX - parent.minX, y: parent.maxY - box.maxY, width: box.width, height: box.height)
  }
}
