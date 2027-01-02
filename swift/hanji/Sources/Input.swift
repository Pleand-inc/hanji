import AppKit

private let none = NSRange(location: NSNotFound, length: 0)

private func words(of text: Any) -> String {
  if let styled = text as? NSAttributedString {
    styled.string
  } else {
    String(describing: text)
  }
}

private func isALetterOfHangul(_ text: String) -> Bool {
  text.unicodeScalars.count == 1 && text.unicodeScalars.allSatisfy { ("\u{3131}"..."\u{318E}").contains($0) }
}

final class Input: NSView {
  private var said = ""
  private var talk: Talk?
  private weak var shownIn: NSWindow?
  private var settings = KeySettings(everyKeyGoesToTheApp: false, optionIsAlt: true, bound: [])
  private var font = NSFont.systemFont(ofSize: NSFont.systemFontSize)
  private var confirmed = ""
  private var composition = ""
  private var chosen = none
  private var toldComposition = ""
  private var isVisitedByAKey = false
  private var isEndingAComposition = false
  private var isLeftToTheProgram = false
  private var isABackspace = false

  private func say(_ words: String) {
    said += words + "\n"
    try? said.write(toFile: "/tmp/view-\(ProcessInfo.processInfo.processIdentifier).log", atomically: false, encoding: .utf8)
  }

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
    say("  doCommand \(NSStringFromSelector(selector))")
    isLeftToTheProgram = true
    isABackspace = selector == #selector(deleteBackward(_:))
  }

  private func isAltWithoutAComposition(_ event: NSEvent) -> Bool {
    settings.optionIsAlt && event.modifierFlags.contains(.option) && !hasMarkedText()
  }

  private func passToTheApp(_ event: NSEvent) {
    endTheComposition()
    talk?.tell(.key(KeyFacts(event, event.isARepeat ? .again : .press, text: "")))
  }

  private func visitTheInputMethod(with event: NSEvent) {
    let wasComposing = hasMarkedText()
    isVisitedByAKey = true
    isLeftToTheProgram = false
    isABackspace = false
    say("key \(event.keyCode) \(event.characters ?? "") by \(inputContext?.selectedKeyboardInputSource ?? "no source"), marked \(composition)")
    interpretKeyEvents([event])
    if !wasComposing && composition.isEmpty && confirmed == event.characters
      && isALetterOfHangul(confirmed)
    {
      say("  again")
      confirmed = ""
      interpretKeyEvents([event])
    }
    isVisitedByAKey = false
    let typed = takeWhatWasTyped()
    let answer = KeyAnswer(
      KeyVisit(
        own: event.characters ?? "", wasComposing: wasComposing,
        isLeftToTheProgram: isLeftToTheProgram, isABackspace: isABackspace, typed: typed))
    tell(TypedText(confirmed: answer.text, composition: typed.composition))
    if let text = answer.keyText {
      talk?.tell(.key(KeyFacts(event, event.isARepeat ? .again : .press, text: text)))
    }
  }

  func endTheComposition() {
    guard hasMarkedText() else {
      return
    }
    let text = composition
    composition = ""
    isEndingAComposition = true
    inputContext?.discardMarkedText()
    isEndingAComposition = false
    tell(TypedText(confirmed: text, composition: ""))
  }

  private func takeWhatWasTyped() -> TypedText {
    let typed = TypedText(confirmed: confirmed, composition: composition)
    confirmed = ""
    return typed
  }

  private func take(_ typed: TypedText, chosen: NSRange) {
    guard !isEndingAComposition else {
      return
    }
    confirmed += typed.confirmed
    composition = typed.composition
    self.chosen = chosen
    if !isVisitedByAKey {
      tell(takeWhatWasTyped())
    }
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
    say("  insertText \(words(of: text)) replaces \(replacementRange)")
    take(TypedText(confirmed: words(of: text), composition: ""), chosen: none)
  }

  func setMarkedText(_ text: Any, selectedRange: NSRange, replacementRange: NSRange) {
    say("  setMarkedText \(words(of: text)) selected \(selectedRange) replaces \(replacementRange)")
    take(TypedText(confirmed: "", composition: words(of: text)), chosen: selectedRange)
  }

  func unmarkText() {
    say("  unmarkText")
    take(TypedText(confirmed: composition, composition: ""), chosen: none)
  }

  func hasMarkedText() -> Bool { !composition.isEmpty }

  func markedRange() -> NSRange {
    hasMarkedText() ? NSRange(location: 0, length: composition.utf16.count) : none
  }

  func selectedRange() -> NSRange {
    hasMarkedText() ? chosen : NSRange(location: 0, length: 0)
  }

  func validAttributesForMarkedText() -> [NSAttributedString.Key] { [] }

  func attributedSubstring(forProposedRange range: NSRange, actualRange: NSRangePointer?)
    -> NSAttributedString?
  {
    say("  attributedSubstring \(range)")
    return nil
  }

  func characterIndex(for point: NSPoint) -> Int { NSNotFound }

  func firstRect(forCharacterRange range: NSRange, actualRange: NSRangePointer?) -> NSRect {
    guard let shownIn else {
      return .zero
    }
    let before = composition.utf16.prefix(range.location == NSNotFound ? 0 : range.location)
    let width = (String(before) ?? composition as String).size(withAttributes: [.font: font]).width
    return shownIn.convertToScreen(convert(bounds.offsetBy(dx: width, dy: 0), to: nil))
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
