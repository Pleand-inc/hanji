struct TypedText: Equatable {
  let confirmed: String
  let composition: String
}

struct KeyVisit {
  let own: String
  let wasComposing: Bool
  let isLeftToTheProgram: Bool
  let isABackspace: Bool
  let typed: TypedText
}

struct KeyAnswer: Equatable {
  let text: String
  let keyText: String?

  init(_ visit: KeyVisit) {
    let confirmed = visit.typed.confirmed
    let endsWithItself =
      visit.typed.composition.isEmpty && !visit.own.isEmpty && confirmed.hasSuffix(visit.own)
      && !(visit.wasComposing && confirmed == visit.own)
    if visit.wasComposing && visit.isABackspace && visit.typed.composition.isEmpty {
      text = String(confirmed.dropLast())
      keyText = nil
    } else if endsWithItself {
      text = String(confirmed.dropLast(visit.own.count))
      keyText = visit.own
    } else {
      text = confirmed
      keyText = visit.isLeftToTheProgram ? "" : nil
    }
  }
}
