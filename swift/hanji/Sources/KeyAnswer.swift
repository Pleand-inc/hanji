private let lettersOfHangul: ClosedRange<Character> = "\u{3131}"..."\u{318E}"

enum CommandOfAKey {
  case backspace
  case another
}

struct KeyVisit {
  let own: String
  let wasComposing: Bool
  let command: CommandOfAKey?
  let typed: TypedText

  var confirmsTheFirstLetterOfASyllable: Bool {
    !wasComposing && typed.composition.isEmpty && typed.confirmed == own
      && own.count == 1 && own.allSatisfy(lettersOfHangul.contains)
  }
}

struct KeyAnswer: Equatable {
  let text: String
  let keyText: String?

  init(_ visit: KeyVisit) {
    let confirmed = visit.typed.confirmed
    let endsWithItself =
      visit.typed.composition.isEmpty && !visit.own.isEmpty && confirmed.hasSuffix(visit.own)
      && !(visit.wasComposing && confirmed == visit.own)
    if visit.wasComposing && visit.command == .backspace {
      text = String(confirmed.dropLast())
      keyText = nil
    } else if endsWithItself {
      text = String(confirmed.dropLast(visit.own.count))
      keyText = visit.own
    } else {
      text = confirmed
      keyText = visit.command == nil ? nil : ""
    }
  }
}
