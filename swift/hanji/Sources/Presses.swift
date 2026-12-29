struct Presses {
  enum Stage {
    case hidden
    case asked
    case withTheKeyboard
    case withoutTheKeyboard
  }

  enum Order {
    case show
    case askForTheKeyboard
    case hide
  }

  private(set) var stage = Stage.hidden

  mutating func press() -> Order {
    switch stage {
    case .hidden:
      stage = .asked
      return .show
    case .withoutTheKeyboard:
      stage = .asked
      return .askForTheKeyboard
    case .asked, .withTheKeyboard:
      stage = .hidden
      return .hide
    }
  }

  mutating func theKeyboardCame() {
    if stage != .hidden {
      stage = .withTheKeyboard
    }
  }

  mutating func theKeyboardWent(hidesWithoutIt: Bool) -> Order? {
    guard stage == .withTheKeyboard else {
      return nil
    }
    stage = hidesWithoutIt ? .hidden : .withoutTheKeyboard
    return hidesWithoutIt ? .hide : nil
  }

  mutating func leave() -> Order? {
    guard stage != .hidden else {
      return nil
    }
    stage = .hidden
    return .hide
  }
}
