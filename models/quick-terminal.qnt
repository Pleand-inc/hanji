module pressesOfTheQuickTerminal {
  const COUNTS_THE_KEYBOARD_THAT_WAS_ASKED_FOR: bool
  const STAYS_HIDDEN_WHEN_THE_KEYBOARD_COMES_LATE: bool
  const HIDES_AFTER_A_SECOND_REFUSAL: bool
  const GIVES_BACK_ONLY_A_KEYBOARD_THAT_IT_HAS: bool

  type Decision = { stage: str, order: str }
  type Program = { stage: str, hidesWithoutTheKeyboard: bool }
  type Screen = { shown: int, keyboard: str, before: str, isAsked: bool }
  type Running = { app: bool, shell: bool }
  type Act = { act: str, told: str, order: str }

  pure val WINDOWS_OF_THE_PERSON: Set[str] = Set("anotherApp", "mainWindow")
  pure val WAITING_FOR_THE_KEYBOARD: Set[str] = Set("asked", "askedAgain")

  var program: Program
  var screen: Screen
  var running: Running
  var last: Act
  var faults: Set[str]

  pure def named(name: str, happened: bool): Set[str] = if (happened) Set(name) else Set()

  pure def staying(stage: str): Decision = { stage: stage, order: "none" }

  pure def afterAPress(stage: str): Decision =
    if (stage == "hidden") { stage: "asked", order: "show" }
    else if (stage == "withoutTheKeyboard") { stage: "askedAgain", order: "askForTheKeyboard" }
    else if (stage == "withTheKeyboard") { stage: "hidden", order: "hideAndGiveTheKeyboardBack" }
    else if (COUNTS_THE_KEYBOARD_THAT_WAS_ASKED_FOR) { stage: "hidden", order: "hide" }
    else { stage: stage, order: "askForTheKeyboard" }

  pure def afterTheKeyboardCame(stage: str): Decision =
    if (stage == "hidden" and STAYS_HIDDEN_WHEN_THE_KEYBOARD_COMES_LATE) staying("hidden")
    else staying("withTheKeyboard")

  pure def afterTheKeyboardWent(before: Program): Decision =
    if (before.stage != "withTheKeyboard") staying(before.stage)
    else if (before.hidesWithoutTheKeyboard) { stage: "hidden", order: "hide" }
    else staying("withoutTheKeyboard")

  pure def afterARefusal(stage: str): Decision =
    if (stage == "askedAgain" and HIDES_AFTER_A_SECOND_REFUSAL) { stage: "hidden", order: "hide" }
    else if (stage.in(WAITING_FOR_THE_KEYBOARD)) staying("withoutTheKeyboard")
    else staying(stage)

  pure def afterLeaving(stage: str): Decision =
    if (stage == "hidden") staying("hidden")
    else if (stage == "withTheKeyboard" or not(GIVES_BACK_ONLY_A_KEYBOARD_THAT_IT_HAS))
      { stage: "hidden", order: "hideAndGiveTheKeyboardBack" }
    else { stage: "hidden", order: "hide" }

  pure def carriedOut(before: Screen, order: str): Screen =
    if (order == "show") { ...before, shown: before.shown + 1, isAsked: true }
    else if (order == "askForTheKeyboard") { ...before, isAsked: true }
    else if (order == "hideAndGiveTheKeyboardBack")
      { ...before, shown: before.shown - 1, keyboard: before.before }
    else if (order == "hide") {
      ...before,
      shown: before.shown - 1,
      keyboard: if (before.keyboard == "quickTerminal") "noWindow" else before.keyboard,
    }
    else before

  pure def withTheKeyboardIn(before: Screen, window: str): Screen = {
    ...before,
    keyboard: window,
    before:
      if (window == "quickTerminal" and before.keyboard != "quickTerminal") before.keyboard
      else before.before,
    isAsked: before.isAsked and window != "quickTerminal",
  }

  pure def isWhatAPressDoes(before: Screen, after: Screen): bool =
    if (before.shown == 0) after.shown == 1 and after.isAsked
    else if (before.keyboard == "quickTerminal")
      after.shown == 0 and after.keyboard == before.before
    else if (before.isAsked) after.shown == 0 and after.keyboard == before.keyboard
    else after.shown == 1 and after.isAsked

  action init = {
    nondet hidesWithoutTheKeyboard = Set(true, false).oneOf()
    nondet keyboard = WINDOWS_OF_THE_PERSON.union(Set("noWindow")).oneOf()
    begin(hidesWithoutTheKeyboard, keyboard)
  }

  action begin(hidesWithoutTheKeyboard: bool, keyboard: str): bool = all {
    program' = { stage: "hidden", hidesWithoutTheKeyboard: hidesWithoutTheKeyboard },
    screen' = { shown: 0, keyboard: keyboard, before: "noWindow", isAsked: false },
    running' = { app: false, shell: false },
    last' = { act: "begin", told: "nothing", order: "none" },
    faults' = Set(),
  }

  action decide(what: { act: str, told: str }, decision: Decision, now: Screen): bool = all {
    program' = { ...program, stage: decision.stage },
    screen' = carriedOut(now, decision.order),
    last' = { act: what.act, told: what.told, order: decision.order },
  }

  action press: bool = {
    val decision = afterAPress(program.stage)
    all {
      decide({ act: "press", told: "press" }, decision, screen),
      running' = if (decision.order == "show") { app: true, shell: true } else running,
      faults' = faults.union(named(
        "aPressDidNoneOfTheThreeThings",
        not(isWhatAPressDoes(screen, carriedOut(screen, decision.order)))
      )),
    }
  }

  action giveTheKeyboard: bool = all {
    screen.isAsked,
    decide(
      { act: "giveTheKeyboard", told: "theKeyboardCame" },
      afterTheKeyboardCame(program.stage),
      if (screen.shown == 0) { ...screen, isAsked: false }
      else withTheKeyboardIn(screen, "quickTerminal")
    ),
    running' = running,
    faults' = faults,
  }

  action refuseTheKeyboard: bool = all {
    screen.isAsked,
    decide(
      { act: "refuseTheKeyboard", told: "theKeyboardWasRefused" },
      afterARefusal(program.stage),
      { ...screen, isAsked: false }
    ),
    running' = running,
    faults' = faults.union(named(
      "aSecondRefusalChangedNothing",
      program.stage == "askedAgain" and afterARefusal(program.stage).order != "hide"
    )),
  }

  action goTo(window: str): bool = {
    val leaves = screen.keyboard == "quickTerminal"
    val now = withTheKeyboardIn(screen, window)
    val decision =
      if (window == "quickTerminal") afterTheKeyboardCame(program.stage)
      else if (leaves) afterTheKeyboardWent(program)
      else staying(program.stage)
    val after = carriedOut(now, decision.order)
    all {
      window != screen.keyboard,
      window == "quickTerminal" implies screen.shown == 1,
      decide(
        {
          act: "goTo",
          told:
            if (window == "quickTerminal") "theKeyboardCame"
            else if (leaves) "theKeyboardWent"
            else "nothing",
        },
        decision,
        now
      ),
      running' = running,
      faults' = faults
        .union(named("theWindowThatGotTheKeyboardLostIt", after.keyboard != window))
        .union(named(
          "itStaysShownWithoutTheKeyboard",
          leaves and program.hidesWithoutTheKeyboard and after.shown != 0
        )),
    }
  }

  action closeTheWindowOfBefore: bool = all {
    screen.keyboard == "quickTerminal",
    screen.before != "noWindow",
    screen' = { ...screen, before: "noWindow" },
    program' = program,
    running' = running,
    last' = { act: "closeTheWindowOfBefore", told: "nothing", order: "none" },
    faults' = faults,
  }

  action leave(act: str, after: Running): bool = {
    val decision = afterLeaving(program.stage)
    val now = carriedOut(screen, decision.order)
    all {
      decide({ act: act, told: "leave" }, decision, screen),
      running' = after,
      faults' = faults
        .union(named("itStaysShownWithNothingToShow", now.shown != 0))
        .union(named(
          "hidingMovedTheKeyboardOfAnotherWindow",
          screen.keyboard != "quickTerminal" and now.keyboard != screen.keyboard
        ))
        .union(named(
          "theKeyboardDidNotGoBack",
          screen.keyboard == "quickTerminal" and now.keyboard != screen.before
        )),
    }
  }

  action pressTheKeyToClose: bool = all {
    screen.keyboard == "quickTerminal",
    leave("pressTheKeyToClose", running),
  }

  action endTheShell: bool = all {
    running.shell,
    leave("endTheShell", { ...running, shell: false }),
  }

  action endTheApp: bool = all {
    running.app,
    leave("endTheApp", { ...running, app: false }),
  }

  action takeTheScreenAway: bool = all {
    screen.shown == 1,
    leave("takeTheScreenAway", running),
  }

  action changeTheOption: bool = all {
    program' = { ...program, hidesWithoutTheKeyboard: not(program.hidesWithoutTheKeyboard) },
    screen' = screen,
    running' = running,
    last' = { act: "changeTheOption", told: "nothing", order: "none" },
    faults' = faults,
  }

  action step = any {
    refuseTheKeyboard,
    stepWithoutARefusal,
  }

  action stepWithoutARefusal = any {
    press,
    giveTheKeyboard,
    nondet window = WINDOWS_OF_THE_PERSON.union(Set("noWindow", "quickTerminal")).oneOf()
    goTo(window),
    closeTheWindowOfBefore,
    pressTheKeyToClose,
    endTheShell,
    endTheApp,
    takeTheScreenAway,
    changeTheOption,
  }

  val itIsShownOnceAtMost: bool = screen.shown.in(Set(0, 1))

  val aHiddenOneGetsNoKey: bool = screen.shown == 0 implies screen.keyboard != "quickTerminal"

  val theProgramKnowsWhetherItIsShown: bool = program.stage == "hidden" iff screen.shown == 0

  val theProgramKnowsWhoHasTheKeyboard: bool =
    not(screen.isAsked)
      implies (program.stage == "withTheKeyboard" iff screen.keyboard == "quickTerminal")

  val aShownOneHasItsAppAndItsShell: bool =
    screen.shown == 1 implies running == { app: true, shell: true }

  val safe: bool = and {
    faults == Set(),
    itIsShownOnceAtMost,
    aHiddenOneGetsNoKey,
    theProgramKnowsWhetherItIsShown,
    theProgramKnowsWhoHasTheKeyboard,
    aShownOneHasItsAppAndItsShell,
  }

  run shownOverAnotherApp(hidesWithoutTheKeyboard: bool): bool =
    begin(hidesWithoutTheKeyboard, "anotherApp").then(press).then(giveTheKeyboard)

  run twoPressesBeforeTheKeyboardComes = begin(true, "anotherApp").then(press).then(press)

  run shownWithoutTheKeyboard = shownOverAnotherApp(false).then(goTo("mainWindow"))

  run twoRefusals =
    begin(true, "anotherApp").then(press).then(refuseTheKeyboard)
      .then(press).then(refuseTheKeyboard)
}

module quickTerminalAsDesigned {
  import pressesOfTheQuickTerminal(
    COUNTS_THE_KEYBOARD_THAT_WAS_ASKED_FOR = true,
    STAYS_HIDDEN_WHEN_THE_KEYBOARD_COMES_LATE = true,
    HIDES_AFTER_A_SECOND_REFUSAL = true,
    GIVES_BACK_ONLY_A_KEYBOARD_THAT_IT_HAS = true
  ).*

  run pressShowsItWithTheKeyboardTest =
    shownOverAnotherApp(true)
      .expect(screen.shown == 1 and screen.keyboard == "quickTerminal" and safe)

  run pressWithTheKeyboardHidesItAndGivesTheKeyboardBackTest =
    shownOverAnotherApp(true).then(press)
      .expect(screen.shown == 0 and screen.keyboard == "anotherApp" and safe)

  run pressWithoutTheKeyboardGivesItTheKeyboardTest =
    shownWithoutTheKeyboard.then(press).then(giveTheKeyboard)
      .expect(screen.shown == 1 and screen.keyboard == "quickTerminal" and safe)
      .then(press)
      .expect(screen.keyboard == "mainWindow" and safe)

  run secondPressBeforeTheKeyboardComesHidesItTest =
    twoPressesBeforeTheKeyboardComes.then(giveTheKeyboard)
      .expect(program.stage == "hidden" and screen.shown == 0)
      .expect(screen.keyboard == "anotherApp" and safe)

  run thirdPressBeforeTheKeyboardComesShowsItTest =
    twoPressesBeforeTheKeyboardComes.then(press).then(giveTheKeyboard)
      .expect(screen.shown == 1 and screen.keyboard == "quickTerminal" and safe)

  run itHidesWhenAnotherWindowTakesTheKeyboardTest =
    shownOverAnotherApp(true).then(goTo("mainWindow"))
      .expect(screen.shown == 0 and screen.keyboard == "mainWindow" and safe)

  run itHidesWhenNoWindowTakesTheKeyboardTest =
    shownOverAnotherApp(true).then(goTo("noWindow"))
      .expect(screen.shown == 0 and screen.keyboard == "noWindow" and safe)

  run itStaysWithoutTheKeyboardWhenTheOptionIsOffTest =
    shownWithoutTheKeyboard
      .expect(screen.shown == 1 and screen.keyboard == "mainWindow" and safe)

  run clickIntoItGivesItTheKeyboardTest =
    shownWithoutTheKeyboard.then(goTo("quickTerminal")).then(press)
      .expect(screen.shown == 0 and screen.keyboard == "mainWindow" and safe)

  run endOfTheShellLeavesTheKeyboardOfAnotherWindowTest =
    shownWithoutTheKeyboard.then(endTheShell)
      .expect(screen.shown == 0 and screen.keyboard == "mainWindow" and safe)

  run endOfTheShellGivesTheKeyboardBackTest =
    shownOverAnotherApp(true).then(endTheShell)
      .expect(screen.shown == 0 and screen.keyboard == "anotherApp" and safe)
      .then(press)
      .expect(running.shell and safe)

  run endOfTheShellShowsNoHiddenOneTest =
    shownOverAnotherApp(true).then(press).then(endTheShell)
      .expect(screen.shown == 0 and not(running.shell) and safe)

  run endOfTheAppKeepsTheShellTest =
    shownOverAnotherApp(true).then(endTheApp)
      .expect(screen.shown == 0 and running == { app: false, shell: true } and safe)

  run keyToCloseGivesTheKeyboardBackTest =
    shownOverAnotherApp(true).then(pressTheKeyToClose)
      .expect(screen.shown == 0 and screen.keyboard == "anotherApp" and safe)

  run itHidesWithItsScreenTest =
    shownOverAnotherApp(true).then(takeTheScreenAway)
      .expect(screen.shown == 0 and running == { app: true, shell: true } and safe)

  run keyboardStaysAwayWhenTheWindowOfBeforeIsGoneTest =
    shownOverAnotherApp(true).then(closeTheWindowOfBefore).then(press)
      .expect(screen.shown == 0 and screen.keyboard == "noWindow" and safe)

  run firstRefusalLeavesItShownTest =
    begin(true, "anotherApp").then(press).then(refuseTheKeyboard)
      .expect(screen.shown == 1 and screen.keyboard == "anotherApp" and safe)

  run secondRefusalHidesItTest =
    twoRefusals.expect(screen.shown == 0 and screen.keyboard == "anotherApp" and safe)
}

module pressThatWaitsForTheKeyboard {
  import pressesOfTheQuickTerminal(
    COUNTS_THE_KEYBOARD_THAT_WAS_ASKED_FOR = false,
    STAYS_HIDDEN_WHEN_THE_KEYBOARD_COMES_LATE = true,
    HIDES_AFTER_A_SECOND_REFUSAL = true,
    GIVES_BACK_ONLY_A_KEYBOARD_THAT_IT_HAS = true
  ).*

  run secondPressIsLostTest =
    twoPressesBeforeTheKeyboardComes
      .expect(screen.shown == 1 and faults == Set("aPressDidNoneOfTheThreeThings"))
}

module lateKeyboardThatIsBelieved {
  import pressesOfTheQuickTerminal(
    COUNTS_THE_KEYBOARD_THAT_WAS_ASKED_FOR = true,
    STAYS_HIDDEN_WHEN_THE_KEYBOARD_COMES_LATE = false,
    HIDES_AFTER_A_SECOND_REFUSAL = true,
    GIVES_BACK_ONLY_A_KEYBOARD_THAT_IT_HAS = true
  ).*

  run hiddenOneIsTakenForAShownOneTest =
    twoPressesBeforeTheKeyboardComes.then(giveTheKeyboard)
      .expect(not(theProgramKnowsWhetherItIsShown) and not(safe))
}

module refusalWithoutAnEnd {
  import pressesOfTheQuickTerminal(
    COUNTS_THE_KEYBOARD_THAT_WAS_ASKED_FOR = true,
    STAYS_HIDDEN_WHEN_THE_KEYBOARD_COMES_LATE = true,
    HIDES_AFTER_A_SECOND_REFUSAL = false,
    GIVES_BACK_ONLY_A_KEYBOARD_THAT_IT_HAS = true
  ).*

  run noPressHidesItTest =
    twoRefusals
      .expect(screen.shown == 1 and faults == Set("aSecondRefusalChangedNothing"))
}

module hidingThatTakesTheKeyboard {
  import pressesOfTheQuickTerminal(
    COUNTS_THE_KEYBOARD_THAT_WAS_ASKED_FOR = true,
    STAYS_HIDDEN_WHEN_THE_KEYBOARD_COMES_LATE = true,
    HIDES_AFTER_A_SECOND_REFUSAL = true,
    GIVES_BACK_ONLY_A_KEYBOARD_THAT_IT_HAS = false
  ).*

  run windowInUseLosesTheKeyboardTest =
    shownWithoutTheKeyboard.then(endTheShell)
      .expect(faults == Set("hidingMovedTheKeyboardOfAnotherWindow") and not(safe))
}
