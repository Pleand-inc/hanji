module keysOfTheWindow {
  const GIVES_A_PRESS_TO_ONE_PLACE: bool
  const REMEMBERS_THE_PLACE_OF_A_PRESS: bool
  const CONFIRMS_BEFORE_THE_KEY: bool
  const CONFIRMS_WHERE_IT_BEGAN: bool
  const TAKES_ONE_CONFIRMATION: bool
  const RELEASES_WHEN_ANOTHER_APP_IS_ACTIVE: bool
  const MOST_PRESSES: int

  type Item = { what: str, letters: List[int] }
  type Composition = { terminal: int, letters: List[int] }
  type Held = { place: str, terminal: int, number: int }
  type Window = {
    focused: int,
    living: Set[int],
    isActive: bool,
    open: str,
    composition: Composition,
    held: str -> Held,
    got: int -> List[Item],
    typedFor: int -> int,
    takenBack: Set[int],
    places: int -> Set[str],
    ran: List[int],
    presses: int,
    repeats: int,
  }
  type Act = { act: str, key: str, terminal: int, confirmsAsWell: bool }

  pure val TERMINALS: Set[int] = Set(1, 2)
  pure val KEYS: Set[str] = Set("letter", "backspace", "enter", "control", "bound", "menu")
  pure val MOST_REPEATS: int = 1
  pure val NO_COMPOSITION: Composition = { terminal: 0, letters: [] }

  var window: Window
  var last: Act

  pure def increases(numbers: List[int]): bool =
    numbers.indices().forall(index => index == 0 or numbers[index - 1] < numbers[index])

  pure def valuesIn(numbers: List[int]): Set[int] = numbers.indices().map(index => numbers[index])

  pure def lettersOf(items: List[Item], kinds: Set[str]): List[int] =
    items.foldl([], (letters, given) =>
      if (given.what.in(kinds)) letters.concat(given.letters) else letters
    )

  pure def isComposing(now: Window): bool = now.composition.letters != []

  pure def withAnItem(before: Window, terminal: int, given: Item): Window = {
    ...before,
    got: before.got.set(terminal, before.got.get(terminal).append(given)),
  }

  pure def confirmed(before: Window, focusedNext: int, confirmsAsWell: bool): Window = {
    val text = { what: "text", letters: before.composition.letters }
    val terminal = if (CONFIRMS_WHERE_IT_BEGAN) before.composition.terminal else focusedNext
    if (not(isComposing(before))) before
    else {
      val once = withAnItem({ ...before, composition: NO_COMPOSITION }, terminal, text)
      if (confirmsAsWell and not(TAKES_ONE_CONFIRMATION)) withAnItem(once, terminal, text)
      else once
    }
  }

  pure def withoutTheField(before: Window): Window =
    if (before.open == "field") { ...before, open: "nothing" } else before

  pure def withTheFieldTold(before: Window, place: str, key: str): Window =
    if (place == "field" and key == "enter") withoutTheField(before) else before

  pure def placeOf(now: Window, key: str): str =
    if (now.open != "nothing") now.open
    else if (key == "bound") "binding"
    else if (key == "menu") "menu"
    else if (key == "control" or key == "enter") "program"
    else if (key == "letter" or isComposing(now)) "inputMethod"
    else "program"

  pure def withTheKeyAt(before: Window, place: str, number: int): Window =
    if (place == "program") withAnItem(
      { ...before, typedFor: before.typedFor.put(number, before.focused) },
      before.focused,
      { what: "press", letters: [number] }
    )
    else if (place == "binding") { ...before, ran: before.ran.append(number) }
    else before

  pure def withTheInputMethod(before: Window, key: str, number: int): Window = {
    val open = before.composition
    if (key == "letter") {
      val terminal = if (isComposing(before)) open.terminal else before.focused
      {
        ...before,
        composition: { terminal: terminal, letters: open.letters.append(number) },
        typedFor: before.typedFor.put(number, terminal),
      }
    } else {
      val left = open.letters.slice(0, open.letters.length() - 1)
      {
        ...before,
        composition: if (left == []) NO_COMPOSITION else { ...open, letters: left },
        takenBack: before.takenBack.union(Set(open.letters[open.letters.length() - 1])),
      }
    }
  }

  pure def withAPress(before: Window, key: str, confirmsAsWell: bool): Window = {
    val number = before.presses + 1
    val place = placeOf(before, key)
    val places =
      if (GIVES_A_PRESS_TO_ONE_PLACE or place != "binding") Set(place)
      else Set(place, "program")
    val pressed = {
      ...withTheFieldTold(before, place, key),
      presses: number,
      places: before.places.put(number, places),
      held: before.held.put(
        key,
        { place: place, terminal: before.focused, number: number }
      ),
    }
    if (place == "inputMethod") withTheInputMethod(pressed, key, number)
    else {
      val first =
        if (CONFIRMS_BEFORE_THE_KEY) confirmed(pressed, before.focused, confirmsAsWell)
        else pressed
      confirmed(
        places.fold(first, (reached, taker) => withTheKeyAt(reached, taker, number)),
        before.focused,
        confirmsAsWell
      )
    }
  }

  pure def withTheKeyAgain(before: Window, held: Held, what: str): Window = {
    val place = if (REMEMBERS_THE_PLACE_OF_A_PRESS) held.place else "program"
    val terminal = if (REMEMBERS_THE_PLACE_OF_A_PRESS) held.terminal else before.focused
    if (place != "program" or not(terminal.in(before.living))) before
    else withAnItem(before, terminal, { what: what, letters: [held.number] })
  }

  pure def withAnotherFocus(before: Window, terminal: int, confirmsAsWell: bool): Window =
    { ...withoutTheField(confirmed(before, terminal, confirmsAsWell)), focused: terminal }

  pure val NO_ACT: Act = { act: "begin", key: "", terminal: 0, confirmsAsWell: false }

  action init = all {
    window' = {
      focused: 1,
      living: TERMINALS,
      isActive: true,
      open: "nothing",
      composition: NO_COMPOSITION,
      held: Map(),
      got: TERMINALS.mapBy(_ => []),
      typedFor: Map(),
      takenBack: Set(),
      places: Map(),
      ran: [],
      presses: 0,
      repeats: 0,
    },
    last' = NO_ACT,
  }

  action become(act: Act, after: Window): bool = all {
    window' = after,
    last' = act,
  }

  action press(key: str, confirmsAsWell: bool): bool = all {
    window.isActive,
    window.presses < MOST_PRESSES,
    not(key.in(window.held.keys())),
    become(
      { ...NO_ACT, act: "press", key: key, confirmsAsWell: confirmsAsWell },
      withAPress(window, key, confirmsAsWell)
    ),
  }

  action repeat(key: str): bool = all {
    window.repeats < MOST_REPEATS,
    key.in(window.held.keys()),
    become({ ...NO_ACT, act: "repeat", key: key }, {
      val held = window.held.get(key)
      {
        ...withTheFieldTold(withTheKeyAgain(window, held, "repeat"), held.place, key),
        repeats: window.repeats + 1,
      }
    }),
  }

  action release(key: str): bool = all {
    key.in(window.held.keys()),
    become({ ...NO_ACT, act: "release", key: key }, {
      ...withTheKeyAgain(window, window.held.get(key), "release"),
      held: window.held.keys().exclude(Set(key)).mapBy(other => window.held.get(other)),
    }),
  }

  action paste(confirmsAsWell: bool): bool = {
    val number = window.presses + 1
    val ready = confirmed(window, window.focused, confirmsAsWell)
    all {
      window.isActive,
      window.open == "nothing",
      number <= MOST_PRESSES,
      become(
        { ...NO_ACT, act: "paste", confirmsAsWell: confirmsAsWell },
        withAnItem(
          {
            ...ready,
            presses: number,
            typedFor: ready.typedFor.put(number, window.focused),
          },
          window.focused,
          { what: "paste", letters: [number] }
        )
      ),
    }
  }

  action focus(terminal: int, confirmsAsWell: bool): bool = all {
    terminal.in(window.living),
    terminal != window.focused,
    become(
      { ...NO_ACT, act: "focus", terminal: terminal, confirmsAsWell: confirmsAsWell },
      withAnotherFocus(window, terminal, confirmsAsWell)
    ),
  }

  action giveTheKeysTo(what: str, act: Act): bool = all {
    window.isActive,
    window.open == "nothing",
    become(act, { ...confirmed(window, window.focused, act.confirmsAsWell), open: what }),
  }

  action openAField(confirmsAsWell: bool): bool =
    giveTheKeysTo("field", { ...NO_ACT, act: "openAField", confirmsAsWell: confirmsAsWell })

  action openAQuestion(confirmsAsWell: bool): bool =
    giveTheKeysTo("question", { ...NO_ACT, act: "openAQuestion", confirmsAsWell: confirmsAsWell })

  action closeWithEscape: bool = all {
    window.isActive,
    window.open != "nothing",
    become({ ...NO_ACT, act: "closeWithEscape" }, { ...window, open: "nothing" }),
  }

  action leaveTheApp(confirmsAsWell: bool): bool = {
    val ready = confirmed(window, window.focused, confirmsAsWell)
    val released = window.held.keys().fold(ready, (reached, key) =>
      if (RELEASES_WHEN_ANOTHER_APP_IS_ACTIVE)
        withTheKeyAgain(reached, window.held.get(key), "release")
      else reached
    )
    all {
      window.isActive,
      become(
        { ...NO_ACT, act: "leaveTheApp", confirmsAsWell: confirmsAsWell },
        { ...released, isActive: false, held: Map() }
      ),
    }
  }

  action comeBack: bool = all {
    not(window.isActive),
    become({ ...NO_ACT, act: "comeBack" }, { ...window, isActive: true }),
  }

  action endATerminal(terminal: int): bool = all {
    window.living == TERMINALS,
    become({ ...NO_ACT, act: "endATerminal", terminal: terminal }, {
      ...if (window.focused == terminal) withoutTheField(window) else window,
      living: window.living.exclude(Set(terminal)),
      focused: if (window.focused == terminal) 3 - terminal else window.focused,
      composition:
        if (window.composition.terminal == terminal) NO_COMPOSITION else window.composition,
    }),
  }

  action step = {
    nondet key = KEYS.oneOf()
    nondet terminal = TERMINALS.oneOf()
    nondet confirmsAsWell = Set(true, false).oneOf()
    any {
      press(key, confirmsAsWell),
      repeat(key),
      release(key),
      paste(confirmsAsWell),
      focus(terminal, confirmsAsWell),
      openAField(confirmsAsWell),
      openAQuestion(confirmsAsWell),
      closeWithEscape,
      leaveTheApp(confirmsAsWell),
      comeBack,
      endATerminal(terminal),
    }
  }

  pure val TYPED: Set[str] = Set("press", "text", "paste")

  def typedInto(terminal: int): List[int] = lettersOf(window.got.get(terminal), TYPED)

  val eachPressHasOnePlace: bool =
    window.places.keys().forall(number => window.places.get(number).size() == 1)

  val whatIsTypedKeepsItsOrder: bool =
    window.living.forall(terminal => increases(typedInto(terminal)))

  val whatIsTypedReachesItsProgram: bool = TERMINALS.forall(terminal =>
    valuesIn(typedInto(terminal)).forall(number => and {
      number.in(window.typedFor.keys()),
      window.typedFor.get(number) == terminal,
    })
  )

  val nothingThatWasTypedIsLost: bool = window.typedFor.keys().forall(number => or {
    not(window.typedFor.get(number).in(window.living)),
    number.in(window.takenBack),
    number.in(valuesIn(window.composition.letters)),
    number.in(valuesIn(typedInto(window.typedFor.get(number)))),
  })

  val releaseFollowsItsPress: bool = TERMINALS.forall(terminal => {
    val items = window.got.get(terminal)
    val pressed = valuesIn(lettersOf(items, Set("press")))
    val releases = lettersOf(items, Set("release"))
    val stillHeld = window.held.keys().map(key => window.held.get(key).number)
    and {
      valuesIn(lettersOf(items, Set("release", "repeat"))).subseteq(pressed),
      valuesIn(releases).size() == releases.length(),
      terminal.in(window.living) implies
        pressed.subseteq(valuesIn(releases).union(stillHeld)),
    }
  })

  val commandRunsOnceForAPress: bool = increases(window.ran)

  val safe: bool = and {
    eachPressHasOnePlace,
    whatIsTypedKeepsItsOrder,
    whatIsTypedReachesItsProgram,
    nothingThatWasTypedIsLost,
    releaseFollowsItsPress,
    commandRunsOnceForAPress,
  }

  run aLetterIsComposed = init.then(press("letter", false)).then(release("letter"))

  run aSyllableIsComposed = aLetterIsComposed.then(press("letter", false)).then(release("letter"))

  def programGot(terminal: int): List[Item] = window.got.get(terminal)
}

module keysAsDesigned {
  import keysOfTheWindow(
    GIVES_A_PRESS_TO_ONE_PLACE = true,
    REMEMBERS_THE_PLACE_OF_A_PRESS = true,
    CONFIRMS_BEFORE_THE_KEY = true,
    CONFIRMS_WHERE_IT_BEGAN = true,
    TAKES_ONE_CONFIRMATION = true,
    RELEASES_WHEN_ANOTHER_APP_IS_ACTIVE = true,
    MOST_PRESSES = 4
  ).*

  run enterClosesTheFieldAndReachesNoProgramTest =
    init.then(openAField(false)).then(press("enter", false)).then(release("enter"))
      .expect(window.open == "nothing" and programGot(1) == [] and safe)
      .then(press("control", false))
      .expect(programGot(1) == [{ what: "press", letters: [2] }] and safe)

  run anotherKeyLeavesTheFieldOpenAndReachesNoProgramTest =
    init.then(openAField(false)).then(press("letter", false)).then(press("bound", false))
      .expect(window.open == "field" and programGot(1) == [] and window.ran == [] and safe)

  run repeatOfAnEnterThatAFieldTookClosesTheNextFieldTest =
    init.then(openAField(false)).then(press("enter", false)).then(openAField(false))
      .then(repeat("enter"))
      .expect(window.open == "nothing" and programGot(1) == [] and safe)

  run enterLeavesAQuestionOpenAndReachesNoProgramTest =
    init.then(openAQuestion(false)).then(press("enter", false)).then(release("enter"))
      .expect(window.open == "question" and programGot(1) == [] and safe)

  run anotherFocusClosesTheFieldTest =
    init.then(openAField(false)).then(focus(2, false)).expect(window.open == "nothing" and safe)

  run anotherFocusLeavesAQuestionOpenTest =
    init.then(openAQuestion(false)).then(focus(2, false))
      .expect(window.open == "question" and safe)

  run escapeClosesTheFieldTest =
    init.then(openAField(false)).then(closeWithEscape)
      .expect(window.open == "nothing" and programGot(1) == [] and safe)

  run escapeClosesAQuestionTest =
    init.then(openAQuestion(false)).then(closeWithEscape)
      .expect(window.open == "nothing" and programGot(1) == [] and safe)

  run escapeIsNotTakenWhileAnotherAppIsActiveTest =
    init.then(openAField(false)).then(leaveTheApp(false)).then(closeWithEscape.fail())

  run fieldOfAnEndedTerminalIsClosedTest =
    init.then(openAField(false)).then(endATerminal(1)).expect(window.open == "nothing" and safe)

  run fieldStaysWhenAnotherTerminalEndsTest =
    init.then(openAField(false)).then(endATerminal(2)).expect(window.open == "field" and safe)

  run questionStaysWhenATerminalEndsTest =
    init.then(openAQuestion(false)).then(endATerminal(1))
      .expect(window.open == "question" and safe)

  run boundKeyReachesNoProgramTest =
    init.then(press("bound", false)).then(repeat("bound")).then(release("bound"))
      .expect(programGot(1) == [] and window.ran == [1] and safe)

  run keyOfTheMenuReachesNoProgramTest =
    init.then(press("menu", false)).then(release("menu"))
      .expect(programGot(1) == [] and safe)

  run keyThatIsComposedReachesNoProgramTest =
    aLetterIsComposed.expect(programGot(1) == [] and window.composition.letters == [1] and safe)

  run enterEndsTheSyllableAndActsOnceTest =
    aSyllableIsComposed.then(press("enter", false))
      .expect(programGot(1) == [
        { what: "text", letters: [1, 2] },
        { what: "press", letters: [3] }
      ] and safe)

  run controlEndsTheSyllableAndActsOnceTest =
    aLetterIsComposed.then(press("control", true))
      .expect(lettersOf(programGot(1), TYPED) == [1, 2] and safe)

  run backspaceTakesALetterBackTest =
    aSyllableIsComposed.then(press("backspace", false))
      .expect(window.composition.letters == [1] and programGot(1) == [] and safe)

  run backspaceWithoutACompositionReachesTheProgramTest =
    aLetterIsComposed.then(press("backspace", false)).then(release("backspace"))
      .then(press("backspace", false))
      .expect(programGot(1) == [{ what: "press", letters: [3] }] and safe)

  run pasteComesAfterTheSyllableTest =
    aLetterIsComposed.then(paste(false))
      .expect(programGot(1) == [
        { what: "text", letters: [1] },
        { what: "paste", letters: [2] }
      ] and safe)

  run syllableIsConfirmedWhereItBeganTest =
    aLetterIsComposed.then(focus(2, true))
      .expect(programGot(1) == [{ what: "text", letters: [1] }] and programGot(2) == [])
      .expect(safe)

  run syllableOfAnEndedTerminalIsDroppedTest =
    aLetterIsComposed.then(endATerminal(1))
      .expect(not(isComposing(window)) and programGot(2) == [] and safe)

  run releaseGoesWhereThePressWentTest =
    init.then(press("enter", false)).then(focus(2, false)).then(repeat("enter"))
      .then(release("enter"))
      .expect(programGot(1).length() == 3 and programGot(2) == [] and safe)

  run keyIsReleasedWhenAnotherAppIsActiveTest =
    init.then(press("enter", false)).then(leaveTheApp(false))
      .expect(programGot(1).length() == 2 and safe)
      .then(comeBack).then(release("enter").fail())
}

module pressWithTwoPlaces {
  import keysOfTheWindow(
    GIVES_A_PRESS_TO_ONE_PLACE = false,
    REMEMBERS_THE_PLACE_OF_A_PRESS = true,
    CONFIRMS_BEFORE_THE_KEY = true,
    CONFIRMS_WHERE_IT_BEGAN = true,
    TAKES_ONE_CONFIRMATION = true,
    RELEASES_WHEN_ANOTHER_APP_IS_ACTIVE = true,
    MOST_PRESSES = 4
  ).*

  run boundKeyReachesTheProgramTest =
    init.then(press("bound", false)).expect(not(eachPressHasOnePlace) and not(safe))
}

module releaseThatFollowsTheFocus {
  import keysOfTheWindow(
    GIVES_A_PRESS_TO_ONE_PLACE = true,
    REMEMBERS_THE_PLACE_OF_A_PRESS = false,
    CONFIRMS_BEFORE_THE_KEY = true,
    CONFIRMS_WHERE_IT_BEGAN = true,
    TAKES_ONE_CONFIRMATION = true,
    RELEASES_WHEN_ANOTHER_APP_IS_ACTIVE = true,
    MOST_PRESSES = 4
  ).*

  run releaseReachesAnotherProgramTest =
    init.then(press("enter", false)).then(focus(2, false)).then(release("enter"))
      .expect(not(releaseFollowsItsPress) and not(safe))
}

module keyThatOvertakesTheSyllable {
  import keysOfTheWindow(
    GIVES_A_PRESS_TO_ONE_PLACE = true,
    REMEMBERS_THE_PLACE_OF_A_PRESS = true,
    CONFIRMS_BEFORE_THE_KEY = false,
    CONFIRMS_WHERE_IT_BEGAN = true,
    TAKES_ONE_CONFIRMATION = true,
    RELEASES_WHEN_ANOTHER_APP_IS_ACTIVE = true,
    MOST_PRESSES = 4
  ).*

  run enterComesBeforeTheSyllableTest =
    aLetterIsComposed.then(press("enter", false))
      .expect(not(whatIsTypedKeepsItsOrder) and not(safe))
}

module syllableThatFollowsTheFocus {
  import keysOfTheWindow(
    GIVES_A_PRESS_TO_ONE_PLACE = true,
    REMEMBERS_THE_PLACE_OF_A_PRESS = true,
    CONFIRMS_BEFORE_THE_KEY = true,
    CONFIRMS_WHERE_IT_BEGAN = false,
    TAKES_ONE_CONFIRMATION = true,
    RELEASES_WHEN_ANOTHER_APP_IS_ACTIVE = true,
    MOST_PRESSES = 4
  ).*

  run syllableReachesAnotherProgramTest =
    aLetterIsComposed.then(focus(2, false))
      .expect(not(whatIsTypedReachesItsProgram) and not(safe))
}

module syllableThatIsConfirmedTwice {
  import keysOfTheWindow(
    GIVES_A_PRESS_TO_ONE_PLACE = true,
    REMEMBERS_THE_PLACE_OF_A_PRESS = true,
    CONFIRMS_BEFORE_THE_KEY = true,
    CONFIRMS_WHERE_IT_BEGAN = true,
    TAKES_ONE_CONFIRMATION = false,
    RELEASES_WHEN_ANOTHER_APP_IS_ACTIVE = true,
    MOST_PRESSES = 4
  ).*

  run programGetsTheSyllableTwiceTest =
    aLetterIsComposed.then(focus(2, true))
      .expect(not(whatIsTypedKeepsItsOrder) and not(safe))
}

module keyThatIsNeverReleased {
  import keysOfTheWindow(
    GIVES_A_PRESS_TO_ONE_PLACE = true,
    REMEMBERS_THE_PLACE_OF_A_PRESS = true,
    CONFIRMS_BEFORE_THE_KEY = true,
    CONFIRMS_WHERE_IT_BEGAN = true,
    TAKES_ONE_CONFIRMATION = true,
    RELEASES_WHEN_ANOTHER_APP_IS_ACTIVE = false,
    MOST_PRESSES = 4
  ).*

  run programWaitsForTheReleaseTest =
    init.then(press("enter", false)).then(leaveTheApp(false))
      .expect(not(releaseFollowsItsPress) and not(safe))
}
