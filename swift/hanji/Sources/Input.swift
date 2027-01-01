import AppKit

private let widthForALongComposition: CGFloat = 2000
private let trial = UserDefaults.standard.string(forKey: "trial") ?? "plain"

private func write(_ line: String) {
  let data = Data("\(line)\n".utf8)
  let file = "/tmp/hanji-input.log"
  if let handle = FileHandle(forWritingAtPath: file) {
    handle.seekToEndOfFile()
    handle.write(data)
    try? handle.close()
  } else {
    FileManager.default.createFile(atPath: file, contents: data)
  }
}

private func shown(_ range: NSRange) -> String {
  range.location == NSNotFound ? "none" : "\(range.location)+\(range.length)"
}

final class Input: NSTextView {
  private var talk: Talk?
  private var settings = KeySettings(everyKeyGoesToTheApp: false, optionIsAlt: true, bound: [])
  private var sentLetters = 0
  private var toldComposition = ""
  private var isVisitedByAKey = false
  private var isEndingAComposition = false
  private var isLeftToTheProgram = false
  private var place = CGRect.zero
  private let blankBeforeTheText = NSTextContainer().lineFragmentPadding

  func join(_ talk: Talk) {
    self.talk = talk
    delegate = self
    alphaValue = trial == "opaque" ? 1 : 0
    drawsBackground = false
    isRichText = false
    importsGraphics = false
    allowsUndo = false
    textContainerInset = .zero
    leaveTextAsItIsTyped()
    unregisterDraggedTypes()
    setAccessibilityElement(false)
  }

  func leave() {
    endTheComposition()
    talk = nil
  }

  private func leaveTextAsItIsTyped() {
    isAutomaticQuoteSubstitutionEnabled = false
    isAutomaticDashSubstitutionEnabled = false
    isAutomaticTextReplacementEnabled = false
    isAutomaticSpellingCorrectionEnabled = false
    isAutomaticLinkDetectionEnabled = false
    isAutomaticDataDetectionEnabled = false
    isAutomaticTextCompletionEnabled = false
    isContinuousSpellCheckingEnabled = false
    isGrammarCheckingEnabled = false
    smartInsertDeleteEnabled = false
    inlinePredictionType = .no
    if #available(macOS 15.0, *) {
      writingToolsBehavior = .none
    }
  }

  func use(_ settings: KeySettings) {
    self.settings = settings
  }

  func stand(at place: CGRect, font: NSFont) {
    self.font = font
    self.place = place
    setFrameSize(NSSize(width: widthForALongComposition, height: place.height))
    moveToThePlace()
  }

  private func moveToThePlace() {
    let sent = (string as NSString).substring(to: min(sentLetters, string.utf16.count))
    let before = sent.isEmpty ? 0 : (sent as NSString).size(withAttributes: typingAttributes).width
    setFrameOrigin(NSPoint(x: place.minX - before - blankBeforeTheText, y: place.minY))
    inputContext?.invalidateCharacterCoordinates()
  }

  override var shouldDrawInsertionPoint: Bool { false }

  override func hitTest(_ point: NSPoint) -> NSView? { nil }

  override func addTrackingArea(_ trackingArea: NSTrackingArea) {}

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

  override func setMarkedText(_ text: Any, selectedRange: NSRange, replacementRange: NSRange) {
    write("  setMarkedText \(text) replaces \(shown(replacementRange))")
    super.setMarkedText(text, selectedRange: selectedRange, replacementRange: replacementRange)
  }

  override func insertText(_ text: Any, replacementRange: NSRange) {
    write("  insertText \(text) replaces \(shown(replacementRange))")
    super.insertText(text, replacementRange: replacementRange)
  }

  override func unmarkText() {
    write("  unmarkText")
    super.unmarkText()
  }

  override func selectedRange() -> NSRange {
    let isHidden = trial == "no-selection" && isVisitedByAKey && !super.hasMarkedText()
    let range = isHidden ? NSRange(location: NSNotFound, length: 0) : super.selectedRange()
    if isVisitedByAKey {
      write("  selectedRange -> \(shown(range))")
    }
    return range
  }

  override func keyUp(with event: NSEvent) {
    talk?.tell(.key(KeyFacts(event, .release, text: "")))
  }

  override func flagsChanged(with event: NSEvent) {
    talk?.tell(.modifiers(ModifierFacts(code: event.keyCode, flags: event.modifierFlags.told)))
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
    write("key \(event.characters ?? "-") before: '\(string)'")
    super.keyDown(with: event)
    isVisitedByAKey = false
    write("  after: '\(string)' marked \(shown(super.markedRange()))")
    let typed = takeWhatWasTyped()
    let answer = KeyAnswer(
      KeyVisit(
        own: event.characters ?? "", wasComposing: wasComposing,
        isLeftToTheProgram: isLeftToTheProgram, typed: typed))
    tell(TypedText(confirmed: answer.text, composition: typed.composition))
    if let text = answer.keyText {
      talk?.tell(.key(KeyFacts(event, event.isARepeat ? .again : .press, text: text)))
    }
  }

  func endTheComposition() {
    let text = markedText()
    guard !text.isEmpty else {
      return
    }
    isEndingAComposition = true
    inputContext?.discardMarkedText()
    unmarkText()
    isEndingAComposition = false
    empty()
    tell(TypedText(confirmed: text, composition: ""))
  }

  private func markedText() -> String {
    let marked = markedRange()
    return marked.location == NSNotFound ? "" : (string as NSString).substring(with: marked)
  }

  private func empty() {
    string = ""
    sentLetters = 0
    moveToThePlace()
  }

  private func takeWhatWasTyped() -> TypedText {
    let all = string as NSString
    let composition = markedText()
    let end = composition.isEmpty ? all.length : markedRange().location
    let confirmed =
      end > sentLetters
      ? all.substring(with: NSRange(location: sentLetters, length: end - sentLetters)) : ""
    if composition.isEmpty && trial == "keeps" {
      sentLetters = all.length
    } else if composition.isEmpty {
      empty()
    } else {
      sentLetters = end
      moveToThePlace()
    }
    return TypedText(confirmed: confirmed, composition: composition)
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

extension Input: NSTextViewDelegate {
  func textDidChange(_ notification: Notification) {
    if !isVisitedByAKey && !isEndingAComposition {
      tell(takeWhatWasTyped())
    }
  }

  func textView(_ textView: NSTextView, doCommandBy commandSelector: Selector) -> Bool {
    isLeftToTheProgram = true
    return true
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
