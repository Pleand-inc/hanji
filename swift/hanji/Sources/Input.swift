import AppKit

private let startOfAnEmptyText = NSRange(location: 0, length: 0)

final class Input: NSView {
  private var talk: Talk?
  private weak var shownIn: NSWindow?
  private var settings = KeySettings(everyKeyGoesToTheApp: false, optionIsAlt: true, bound: [])
  private var font = NSFont.systemFont(ofSize: NSFont.systemFontSize)
  private var typed = TypedText(confirmed: "", composition: "")
  private var chosen = startOfAnEmptyText
  private var toldComposition = ""
  private var isVisitedByAKey = false
  private var isEndingAComposition = false
  private var commandForTheProgram: Selector?

  func join(_ talk: Talk, in window: NSWindow) {
    self.talk = talk
    shownIn = window
    setAccessibilityElement(false)
  }

  func leave() {
    endTheComposition()
    talk = nil
  }

  func use(_ settings: KeySettings) {
    self.settings = settings
  }

  func stand(at place: CGRect, font: NSFont) {
    self.font = font
    frame = place
    inputContext?.invalidateCharacterCoordinates()
  }

  override var acceptsFirstResponder: Bool { true }

  override func hitTest(_ point: NSPoint) -> NSView? { nil }

  override func performKeyEquivalent(with event: NSEvent) -> Bool {
    let flags = event.modifierFlags
    guard
      talk != nil, event.type == .keyDown, flags.contains(.command) || flags.contains(.control)
    else {
      return super.performKeyEquivalent(with: event)
    }
    passToTheApp(event)
    return true
  }

  override func keyDown(with event: NSEvent) {
    if settings.everyKeyGoesToTheApp || event.modifierFlags.contains(.control)
      || settings.bind(KeyFacts(event, .press, text: "")) || isAltWithoutAComposition(event)
    {
      passToTheApp(event)
    } else {
      visitTheInputMethod(with: event)
    }
  }

  override func keyUp(with event: NSEvent) {
    talk?.tell(.key(KeyFacts(event, .release, text: "")))
  }

  override func flagsChanged(with event: NSEvent) {
    talk?.tell(.modifiers(ModifierFacts(code: event.keyCode, flags: event.modifierFlags.told)))
  }

  override func doCommand(by selector: Selector) {
    commandForTheProgram = selector
  }

  private func isAltWithoutAComposition(_ event: NSEvent) -> Bool {
    settings.optionIsAlt && event.modifierFlags.contains(.option) && !hasMarkedText()
  }

  private func passToTheApp(_ event: NSEvent) {
    endTheComposition()
    talk?.tell(.key(KeyFacts(event, event.isARepeat ? .again : .press, text: "")))
  }

  private func visitTheInputMethod(with event: NSEvent) {
    let first = visit(with: event)
    let last = first.confirmsTheFirstLetterOfASyllable ? visit(with: event) : first
    let answer = KeyAnswer(last)
    tell(TypedText(confirmed: answer.text, composition: last.typed.composition))
    if let text = answer.keyText {
      talk?.tell(.key(KeyFacts(event, event.isARepeat ? .again : .press, text: text)))
    }
  }

  private func visit(with event: NSEvent) -> KeyVisit {
    let wasComposing = hasMarkedText()
    isVisitedByAKey = true
    commandForTheProgram = nil
    interpretKeyEvents([event])
    isVisitedByAKey = false
    return KeyVisit(
      own: event.characters ?? "", wasComposing: wasComposing,
      command: CommandOfAKey(commandForTheProgram), typed: takeWhatWasTyped())
  }

  func endTheComposition() {
    guard hasMarkedText() else {
      return
    }
    let text = typed.composition
    typed = TypedText(confirmed: "", composition: "")
    chosen = startOfAnEmptyText
    isEndingAComposition = true
    inputContext?.discardMarkedText()
    isEndingAComposition = false
    tell(TypedText(confirmed: text, composition: ""))
  }

  private func takeWhatWasTyped() -> TypedText {
    let all = typed
    typed = TypedText(confirmed: "", composition: all.composition)
    return all
  }

  private func confirm(_ text: String, inPlaceOf replaced: NSRange) {
    take(
      TypedText(confirmed: text, composition: ""), inPlaceOf: replaced,
      chosen: startOfAnEmptyText)
  }

  private func compose(_ text: String, inPlaceOf replaced: NSRange, chosen: NSRange) {
    take(TypedText(confirmed: "", composition: text), inPlaceOf: replaced, chosen: chosen)
  }

  private func take(_ given: TypedText, inPlaceOf replaced: NSRange, chosen: NSRange) {
    guard !isEndingAComposition else {
      return
    }
    typed = typed.taking(given, inPlaceOf: replaced)
    self.chosen = chosen
    if !isVisitedByAKey {
      tell(takeWhatWasTyped())
    }
  }

  func placeOnTheScreen(ofLetter number: Int) -> CGRect {
    guard let shownIn else {
      return .zero
    }
    let before = (typed.text(before: number) as NSString).size(withAttributes: [.font: font])
    return shownIn.convertToScreen(convert(bounds.offsetBy(dx: before.width, dy: 0), to: nil))
  }

  func tell(_ typed: TypedText) {
    if !typed.confirmed.isEmpty {
      talk?.tell(.text(typed.confirmed))
    }
    let beginsAnew = !typed.confirmed.isEmpty && !typed.composition.isEmpty
    if beginsAnew || typed.composition != toldComposition {
      toldComposition = typed.composition
      talk?.tell(.composition(typed.composition))
    }
  }
}

extension Input: @MainActor NSTextInputClient {
  func insertText(_ text: Any, replacementRange: NSRange) {
    switch text {
    case let text as String: confirm(text, inPlaceOf: replacementRange)
    case let text as NSAttributedString: confirm(text.string, inPlaceOf: replacementRange)
    default: break
    }
  }

  func setMarkedText(_ text: Any, selectedRange: NSRange, replacementRange: NSRange) {
    switch text {
    case let text as String:
      compose(text, inPlaceOf: replacementRange, chosen: selectedRange)
    case let text as NSAttributedString:
      compose(text.string, inPlaceOf: replacementRange, chosen: selectedRange)
    default: break
    }
  }

  func unmarkText() {
    confirm(typed.composition, inPlaceOf: noText)
  }

  func hasMarkedText() -> Bool { !typed.composition.isEmpty }

  func markedRange() -> NSRange { typed.rangeOfTheComposition }

  func selectedRange() -> NSRange { typed.range(ofTheChosen: chosen) }

  func validAttributesForMarkedText() -> [NSAttributedString.Key] { [] }

  func attributedSubstring(forProposedRange range: NSRange, actualRange: NSRangePointer?)
    -> NSAttributedString?
  { typed.text(in: range).map { NSAttributedString(string: $0) } }

  func characterIndex(for point: NSPoint) -> Int { NSNotFound }

  func firstRect(forCharacterRange range: NSRange, actualRange: NSRangePointer?) -> NSRect {
    placeOnTheScreen(ofLetter: range.location)
  }
}

extension CommandOfAKey {
  init?(_ selector: Selector?) {
    guard let selector else {
      return nil
    }
    self = selector == #selector(NSResponder.deleteBackward(_:)) ? .backspace : .another
  }
}

extension KeySettings {
  func bind(_ key: KeyFacts) -> Bool {
    let flags = NSEvent.ModifierFlags(rawValue: UInt(key.flags))
    return bound.contains { bound in
      guard
        bound.withShift == flags.contains(.shift), bound.withOption == flags.contains(.option)
      else {
        return false
      }
      return switch bound.key {
      case .code(let code): code == key.code
      case .sign(let sign): sign == key.letters.latin(with: [])
      }
    }
  }
}

extension KeyLetters {
  init(of event: NSEvent) {
    self.init(
      given: event.characters ?? "",
      withoutModifiers: event.characters(byApplyingModifiers: []) ?? "",
      withShift: event.characters(byApplyingModifiers: .shift) ?? "",
      withCommand: event.characters(byApplyingModifiers: .command) ?? "")
  }

  func latin(with flags: NSEvent.ModifierFlags) -> String {
    let isLatin = !withoutModifiers.isEmpty && withoutModifiers.allSatisfy(\.isASCII)
    let isByThePlainLetter = isLatin && !flags.contains(.command)
    return (isByThePlainLetter || withCommand.isEmpty ? withoutModifiers : withCommand)
      .lowercased()
  }
}

extension KeyFacts {
  init(_ event: NSEvent, _ phase: KeyPhase, text: String) {
    self.init(
      phase: phase, code: event.keyCode, flags: event.modifierFlags.told, text: text,
      letters: KeyLetters(of: event))
  }
}
