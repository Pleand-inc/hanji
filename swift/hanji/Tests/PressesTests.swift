import Foundation

private let quickTerminal = Model(file: "quick-terminal.qnt")
private let actsWithoutARefusal: Set = [
  "begin", "press", "giveTheKeyboard", "goTo", "closeTheWindowOfBefore", "pressTheKeyToClose",
  "endTheShell", "endTheApp", "takeTheScreenAway", "changeTheOption",
]

private struct State: Decodable {
  struct Act: Decodable {
    let act: String
    let told: String
    let order: String
  }

  struct Program: Decodable {
    let stage: String
    let hidesWithoutTheKeyboard: Bool
  }

  struct Screen: Decodable {
    let shown: NumberInATrace
  }

  let last: Act
  let program: Program
  let screen: Screen
}

private struct Seen: Equatable {
  let order: Presses.Order?
  let stage: Presses.Stage
  let shown: String
}

private func order(named name: String) throws(TestFailure) -> Presses.Order? {
  switch name {
  case "none": nil
  case "show": .show
  case "askForTheKeyboard": .askForTheKeyboard
  case "hide", "hideAndGiveTheKeyboardBack": .hide
  default: throw .missing("an order for \(name)")
  }
}

private func stage(named name: String) throws(TestFailure) -> Presses.Stage {
  switch name {
  case "hidden": .hidden
  case "asked", "askedAgain": .asked
  case "withTheKeyboard": .withTheKeyboard
  case "withoutTheKeyboard": .withoutTheKeyboard
  default: throw .missing("a stage for \(name)")
  }
}

extension Presses {
  fileprivate mutating func take(_ state: State) throws(TestFailure) -> Order? {
    switch state.last.told {
    case "nothing": return nil
    case "press": return press()
    case "theKeyboardCame":
      theKeyboardCame()
      return nil
    case "theKeyboardWent":
      return theKeyboardWent(hidesWithoutIt: state.program.hidesWithoutTheKeyboard)
    case "leave": return leave()
    default: throw .missing("a call for \(state.last.told)")
    }
  }
}

private func change(of shown: Int, by order: Presses.Order?) -> Int {
  switch order {
  case nil, .askForTheKeyboard: shown
  case .show: shown + 1
  case .hide: shown - 1
  }
}

private func firstDifference(in trace: [State]) throws(TestFailure) -> String? {
  var presses = Presses()
  var shown = 0
  for (index, state) in trace.enumerated() {
    let given = try presses.take(state)
    shown = change(of: shown, by: given)
    let got = Seen(order: given, stage: presses.stage, shown: String(shown))
    let wanted = Seen(
      order: try order(named: state.last.order), stage: try stage(named: state.program.stage),
      shown: state.screen.shown.digits)
    if got != wanted {
      return "step \(index) (\(state.last.act)): got \(got), wanted \(wanted)"
    }
  }
  return nil
}

let testsOfThePresses = [
  Test("The presses are decided as the model decides them") { () throws(TestFailure) in
    let traces: [[State]] = try quickTerminal.traces(
      of: "quickTerminalAsDesigned", takenBy: "stepWithoutARefusal")
    for trace in traces {
      try expect(try firstDifference(in: trace), is: nil)
    }
    try expect(Set(traces.joined().map(\.last.act)), is: actsWithoutARefusal)
  },
  Test("The presses are not decided as a model without a safeguard") { () throws(TestFailure) in
    for module in ["pressThatWaitsForTheKeyboard", "lateKeyboardThatIsBelieved"] {
      let traces: [[State]] = try quickTerminal.tracesOfTheRuns(of: module)
      var differences: [String] = []
      for trace in traces {
        differences += [try firstDifference(in: trace)].compactMap { $0 }
      }
      try expect(!differences.isEmpty, "the code does otherwise than \(module)")
    }
  },
]
