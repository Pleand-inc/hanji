module configurationsOfTheApp {
  const DRAWS_ON_TRIAL: bool
  const FALLS_BACK_AT_THE_START: bool
  const WAITS_FOR_THE_END_OF_A_COMMAND: bool
  const KEEPS_A_PART_REPLACED: bool
  const LEAVES_OPERATIONS_TO_COMMANDS: bool
  const TAKES_ONLY_THE_ANSWER_TO_ITS_QUESTION: bool
  const ENDS_COMMANDS_WITH_THE_COMPUTER: bool
  const MOST_SAVES: int
  const MOST_PRESSES: int

  type Configuration = { number: int, kind: str }
  type Pressed = { command: int, pressedAt: int }
  type Running = {
    command: int,
    pressedAt: int,
    startedIn: int,
    question: int,
    waited: int,
    hasItsTab: bool,
  }
  type Operation = {
    question: int,
    what: str,
    command: int,
    tab: int,
    configuration: int,
    sentTo: int,
  }
  type App = {
    files: Configuration,
    copy: Configuration,
    inForce: Configuration,
    settled: Configuration,
    isPartReplaced: bool,
    isDefaultChosen: bool,
    running: Running,
    waiting: List[Pressed],
    isDark: bool,
    computer: int,
    asked: List[Operation],
    tabs: int -> (int -> int),
    lastNumber: int,
    lastCommand: int,
    lastQuestion: int,
    faults: Set[str],
  }
  type Act = { act: str, kind: str, copy: str, question: int, isSo: bool }

  pure val COMPUTERS: Set[int] = Set(1, 2)
  pure val MOST_THAT_WAIT: int = 2
  pure val LONGEST_WAIT: int = 3
  pure val NO_COMMAND: int = 0
  pure val NO_NAME: int = -1
  pure val KINDS: Set[str] =
    Set("absent", "works", "failsToLoad", "opensATab", "failsToDraw", "failsInTheDark")
  pure val KINDS_THAT_WORK: Set[str] = Set("works", "failsInTheDark")
  pure val THE_DEFAULT: Configuration = { number: 0, kind: "works" }
  pure val NOTHING: Configuration = { number: -1, kind: "absent" }
  pure val NONE_RUNS: Running = {
    command: NO_COMMAND,
    pressedAt: 0,
    startedIn: 0,
    question: 0,
    waited: 0,
    hasItsTab: false,
  }

  var app: App
  var last: Act

  pure def named(name: str, happened: bool): Set[str] = if (happened) Set(name) else Set()

  pure def failsToDrawIn(kind: str, isDark: bool): bool =
    kind == "failsToDraw" or (kind == "failsInTheDark" and isDark)

  pure def runsACommand(now: App): bool = now.running.command != NO_COMMAND

  pure def withAnOperation(before: App, operation: Operation): App = {
    ...before,
    lastQuestion: operation.question,
    asked: before.asked.append(operation),
    faults: before.faults
      .union(named("anOperationWasMadeByNoCommand", operation.command == NO_COMMAND))
      .union(named(
        "aCommandSawTwoConfigurations",
        operation.command != NO_COMMAND and operation.configuration != before.running.startedIn
      ))
      .union(named(
        "anOperationReachedAnotherComputer",
        operation.command != NO_COMMAND and operation.sentTo != before.running.pressedAt
      ))
      .union(named(
        "aCommandNamedTheTabOfAnother",
        operation.what == "name" and operation.tab != operation.command
      )),
  }

  pure def withTheOperationOfTheCommand(before: App, what: str, tab: int): App = {
    val question = before.lastQuestion + 1
    withAnOperation(
      { ...before, running: { ...before.running, question: question, hasItsTab: what == "name" } },
      {
        question: question,
        what: what,
        command: before.running.command,
        tab: tab,
        configuration:
          if (WAITS_FOR_THE_END_OF_A_COMMAND) before.running.startedIn else before.inForce.number,
        sentTo: before.computer,
      }
    )
  }

  pure def withTheSettledInForce(before: App): App = {
    val new = before.settled
    {
      ...before,
      inForce: new,
      settled: NOTHING,
      isPartReplaced: failsToDrawIn(new.kind, before.isDark),
      copy: if (new.number > THE_DEFAULT.number) new else before.copy,
      faults: before.faults.union(
        named("aFailingConfigurationCameIntoForce", not(new.kind.in(KINDS_THAT_WORK)))
      ),
    }
  }

  pure def withTheNextCommand(before: App): App = {
    val pressed = before.waiting.head()
    withTheOperationOfTheCommand({
      ...before,
      waiting: before.waiting.tail(),
      running: {
        ...NONE_RUNS,
        command: pressed.command,
        pressedAt: pressed.pressedAt,
        startedIn: before.inForce.number,
      },
    }, "open", pressed.command)
  }

  pure def onward(before: App): App = {
    val mayChange = not(WAITS_FOR_THE_END_OF_A_COMMAND) or not(runsACommand(before))
    val configured =
      if (before.settled != NOTHING and mayChange) withTheSettledInForce(before) else before
    if (runsACommand(configured) or configured.waiting == []) configured
    else withTheNextCommand(configured)
  }

  pure def loads(kind: str): bool =
    kind != "failsToLoad" and (kind != "opensATab" or not(LEAVES_OPERATIONS_TO_COMMANDS))

  pure def passes(kind: str, isDark: bool): bool =
    loads(kind) and (not(DRAWS_ON_TRIAL) or not(failsToDrawIn(kind, isDark)))

  pure def withWhatLoadingAsked(before: App, configuration: Configuration): App =
    if (configuration.kind != "opensATab" or LEAVES_OPERATIONS_TO_COMMANDS) before
    else withAnOperation(before, {
      question: before.lastQuestion + 1,
      what: "open",
      command: NO_COMMAND,
      tab: NO_COMMAND,
      configuration: configuration.number,
      sentTo: before.computer,
    })

  pure def orTheDefault(files: Configuration): Configuration =
    if (files.kind == "absent") THE_DEFAULT else files

  pure def withTheTrialOf(before: App, configuration: Configuration): App = {
    val tried = withWhatLoadingAsked({ ...before, settled: NOTHING }, configuration)
    onward(
      if (passes(configuration.kind, before.isDark)) { ...tried, settled: configuration }
      else tried
    )
  }

  pure def withTheCommandEnded(before: App): App = onward({ ...before, running: NONE_RUNS })

  pure def started(before: App): App = {
    val closed = {
      ...before,
      inForce: NOTHING,
      settled: NOTHING,
      isPartReplaced: false,
      isDefaultChosen: false,
      running: NONE_RUNS,
      waiting: [],
      asked: [],
      lastQuestion: 0,
    }
    val candidates =
      if (before.files.kind == "absent") [THE_DEFAULT]
      else if (before.copy.kind == "absent") [before.files, THE_DEFAULT]
      else [before.files, before.copy, THE_DEFAULT]
    val tried = if (FALLS_BACK_AT_THE_START) candidates else candidates.slice(0, 1)
    tried.foldl(closed, (reached, candidate) =>
      if (reached.inForce != NOTHING) reached else withTheTrialOf(reached, candidate)
    )
  }

  pure val NO_ACT: Act = { act: "begin", kind: "absent", copy: "absent", question: 0, isSo: false }

  action begin(files: str, copy: str): bool = all {
    app' = started({
      files: { number: 2, kind: files },
      copy: { number: 1, kind: copy },
      inForce: NOTHING,
      settled: NOTHING,
      isPartReplaced: false,
      isDefaultChosen: false,
      running: NONE_RUNS,
      waiting: [],
      isDark: false,
      computer: 1,
      asked: [],
      tabs: COMPUTERS.mapBy(_ => Map()),
      lastNumber: 2,
      lastCommand: NO_COMMAND,
      lastQuestion: 0,
      faults: Set(),
    }),
    last' = { ...NO_ACT, kind: files, copy: copy },
  }

  action init = {
    nondet files = KINDS.oneOf()
    nondet copy = Set("absent", "works", "failsToDraw").oneOf()
    begin(files, copy)
  }

  action become(act: Act, after: App): bool = all {
    app' = after,
    last' = act,
  }

  action save(kind: str): bool = {
    val files = { number: app.lastNumber + 1, kind: kind }
    val saved = { ...app, files: files, lastNumber: files.number }
    all {
      app.lastNumber < MOST_SAVES + 2,
      become(
        { ...NO_ACT, act: "save", kind: kind },
        if (app.isDefaultChosen) saved else withTheTrialOf(saved, orTheDefault(files))
      ),
    }
  }

  action startAgain: bool = become({ ...NO_ACT, act: "startAgain" }, started(app))

  action chooseTheDefault: bool = {
    val isChosen = not(app.isDefaultChosen)
    become(
      { ...NO_ACT, act: "chooseTheDefault", isSo: isChosen },
      withTheTrialOf(
        { ...app, isDefaultChosen: isChosen },
        if (isChosen) THE_DEFAULT else orTheDefault(app.files)
      )
    )
  }

  action pressTheKey: bool = {
    val command = app.lastCommand + 1
    all {
      command <= MOST_PRESSES,
      app.waiting.length() < MOST_THAT_WAIT,
      become({ ...NO_ACT, act: "pressTheKey" }, onward({
        ...app,
        lastCommand: command,
        waiting: app.waiting.append({ command: command, pressedAt: app.computer }),
      })),
    }
  }

  pure def withWhatTheHolderDid(before: App, operation: Operation): App = {
    val tabs = before.tabs.get(operation.sentTo)
    val after =
      if (operation.what == "open") tabs.put(operation.tab, NO_NAME)
      else if (operation.tab.in(tabs.keys())) tabs.put(operation.tab, operation.configuration)
      else tabs
    { ...before, tabs: before.tabs.set(operation.sentTo, after) }
  }

  action answer(question: int, isAccepted: bool): bool = {
    val operation = app.asked.foldl(
      { question: 0, what: "", command: 0, tab: 0, configuration: 0, sentTo: 1 },
      (found, asked) => if (asked.question == question) asked else found
    )
    val left = { ...app, asked: app.asked.select(asked => asked.question != question) }
    val done = if (isAccepted) withWhatTheHolderDid(left, operation) else left
    val isAwaited = runsACommand(app)
      and (app.running.question == question or not(TAKES_ONLY_THE_ANSWER_TO_ITS_QUESTION))
    all {
      app.asked.indices().exists(index => app.asked[index].question == question),
      become(
        { ...NO_ACT, act: "answer", question: question, isSo: isAccepted },
        if (not(isAwaited)) done
        else if (isAccepted and not(app.running.hasItsTab))
          withTheOperationOfTheCommand(done, "name", operation.tab)
        else withTheCommandEnded(done)
      ),
    }
  }

  action waitFiveSeconds: bool = {
    val waited = app.running.waited + 1
    all {
      runsACommand(app),
      become(
        { ...NO_ACT, act: "waitFiveSeconds" },
        if (waited == LONGEST_WAIT) withTheCommandEnded(app)
        else { ...app, running: { ...app.running, waited: waited } }
      ),
    }
  }

  action changeTheView: bool = {
    val isDark = not(app.isDark)
    val failsNow = failsToDrawIn(app.inForce.kind, isDark)
    become({ ...NO_ACT, act: "changeTheView", isSo: isDark }, {
      ...app,
      isDark: isDark,
      isPartReplaced: failsNow or (KEEPS_A_PART_REPLACED and app.isPartReplaced),
      faults: app.faults.union(named(
        "aReplacedPartCameBack",
        app.isPartReplaced and not(failsNow) and not(KEEPS_A_PART_REPLACED)
      )),
    })
  }

  action changeTheComputer: bool = {
    val changed = { ...app, computer: 3 - app.computer }
    become(
      { ...NO_ACT, act: "changeTheComputer" },
      if (ENDS_COMMANDS_WITH_THE_COMPUTER)
        onward({ ...changed, running: NONE_RUNS, waiting: [] })
      else changed
    )
  }

  action step = any {
    nondet kind = KINDS.oneOf()
    save(kind),
    startAgain,
    chooseTheDefault,
    pressTheKey,
    nondet question = app.asked.indices().map(index => app.asked[index].question).oneOf()
    nondet isAccepted = Set(true, false).oneOf()
    answer(question, isAccepted),
    waitFiveSeconds,
    changeTheView,
    changeTheComputer,
  }

  val aWorkingConfigurationIsInForce: bool = app.inForce.kind.in(KINDS_THAT_WORK)

  val partThatFailsIsReplaced: bool =
    failsToDrawIn(app.inForce.kind, app.isDark) implies app.isPartReplaced

  val configurationWaitsOnlyForACommand: bool =
    app.settled != NOTHING implies runsACommand(app)

  val chosenDefaultIsInForce: bool =
    app.isDefaultChosen and not(runsACommand(app)) implies app.inForce == THE_DEFAULT

  val safe: bool = and {
    app.faults == Set(),
    aWorkingConfigurationIsInForce,
    partThatFailsIsReplaced,
    configurationWaitsOnlyForACommand,
    chosenDefaultIsInForce,
  }

  run aFileIsSavedWhileACommandWaits =
    begin("works", "absent").then(pressTheKey).then(save("works"))

  run aPartIsReplaced = begin("failsInTheDark", "absent").then(changeTheView)

  run aCommandIsGivenUp =
    begin("works", "absent").then(pressTheKey).then(pressTheKey)
      .then(LONGEST_WAIT.reps(_ => waitFiveSeconds))

  run aCommandOpenedItsTab = begin("works", "absent").then(pressTheKey).then(answer(1, true))
}

module configurationsAsDesigned {
  import configurationsOfTheApp(
    DRAWS_ON_TRIAL = true,
    FALLS_BACK_AT_THE_START = true,
    WAITS_FOR_THE_END_OF_A_COMMAND = true,
    KEEPS_A_PART_REPLACED = true,
    LEAVES_OPERATIONS_TO_COMMANDS = true,
    TAKES_ONLY_THE_ANSWER_TO_ITS_QUESTION = true,
    ENDS_COMMANDS_WITH_THE_COMPUTER = true,
    MOST_SAVES = 2,
    MOST_PRESSES = 2
  ).*

  run startWithoutFilesUsesTheDefaultTest =
    begin("absent", "works").expect(app.inForce == THE_DEFAULT and safe)

  run failingFilesAtTheStartGiveWayToTheCopyTest =
    begin("failsToLoad", "works").expect(app.inForce.number == 1 and safe)

  run failingFilesWithoutACopyGiveWayToTheDefaultTest =
    begin("failsToDraw", "absent").expect(app.inForce == THE_DEFAULT and safe)

  run failingCopyGivesWayToTheDefaultTest =
    begin("failsToLoad", "failsToDraw").expect(app.inForce == THE_DEFAULT and safe)

  run lastConfigurationThatWorkedIsTheCopyTest =
    begin("works", "absent").then(save("failsToLoad")).then(startAgain)
      .expect(app.inForce.number == 2 and safe)

  run fileThatFailsToLoadLeavesTheOneInForceTest =
    begin("works", "absent").then(save("failsToLoad"))
      .expect(app.inForce.number == 2 and safe)

  run fileThatFailsToDrawLeavesTheOneInForceTest =
    begin("works", "absent").then(save("failsToDraw"))
      .expect(app.inForce.number == 2 and safe)

  run fileThatOpensATabWhileItLoadsFailsTest =
    begin("works", "absent").then(save("opensATab"))
      .expect(app.inForce.number == 2 and app.asked == [] and safe)

  run correctedFileComesIntoForceTest =
    begin("works", "absent").then(save("failsToLoad")).then(save("works"))
      .expect(app.inForce.number == 4 and safe)

  run fileThatGoesAwayLeavesTheDefaultTest =
    begin("works", "absent").then(save("absent")).expect(app.inForce == THE_DEFAULT and safe)

  run partThatFailsStaysReplacedTest =
    aPartIsReplaced.expect(app.isPartReplaced)
      .then(changeTheView)
      .expect(app.isPartReplaced and safe)
      .then(save("works"))
      .expect(not(app.isPartReplaced) and safe)

  run commandEndsInTheConfigurationOfItsStartTest =
    aFileIsSavedWhileACommandWaits
      .expect(app.inForce.number == 2 and app.settled.number == 3)
      .then(answer(1, true)).then(answer(2, true))
      .expect(app.tabs.get(1) == Map(1 -> 2) and app.inForce.number == 3 and safe)

  run waitingCommandRunsInTheNewConfigurationTest =
    begin("works", "absent").then(pressTheKey).then(pressTheKey).then(save("works"))
      .then(answer(1, false))
      .expect(app.running.command == 2 and app.running.startedIn == 3 and safe)

  run lateAnswerIsNoAnswerToTheNextCommandTest =
    aCommandIsGivenUp
      .expect(app.running.command == 2)
      .then(answer(1, true))
      .expect(not(app.running.hasItsTab) and safe)

  run waitsOfACommandAddUpTest =
    begin("works", "absent").then(pressTheKey).then(waitFiveSeconds).then(waitFiveSeconds)
      .then(answer(1, true)).then(waitFiveSeconds)
      .expect(not(runsACommand(app)) and safe)

  run commandEndsWhenTheComputerChangesTest =
    aCommandOpenedItsTab.then(pressTheKey).then(changeTheComputer).then(answer(2, false))
      .expect(not(runsACommand(app)) and app.waiting == [])
      .expect(app.tabs == Map(1 -> Map(1 -> NO_NAME), 2 -> Map()) and safe)

  run savedFileWaitsWhileTheDefaultIsChosenTest =
    begin("works", "absent").then(chooseTheDefault).then(save("works"))
      .expect(app.inForce == THE_DEFAULT and safe)
      .then(chooseTheDefault)
      .expect(app.inForce.number == 3 and safe)
}

module configurationsToReplay {
  import configurationsOfTheApp(
    DRAWS_ON_TRIAL = true,
    FALLS_BACK_AT_THE_START = true,
    WAITS_FOR_THE_END_OF_A_COMMAND = true,
    KEEPS_A_PART_REPLACED = true,
    LEAVES_OPERATIONS_TO_COMMANDS = true,
    TAKES_ONLY_THE_ANSWER_TO_ITS_QUESTION = true,
    ENDS_COMMANDS_WITH_THE_COMPUTER = true,
    MOST_SAVES = 1000,
    MOST_PRESSES = 1000
  ).*
}

module filesThatAreNotDrawnOnTrial {
  import configurationsOfTheApp(
    DRAWS_ON_TRIAL = false,
    FALLS_BACK_AT_THE_START = true,
    WAITS_FOR_THE_END_OF_A_COMMAND = true,
    KEEPS_A_PART_REPLACED = true,
    LEAVES_OPERATIONS_TO_COMMANDS = true,
    TAKES_ONLY_THE_ANSWER_TO_ITS_QUESTION = true,
    ENDS_COMMANDS_WITH_THE_COMPUTER = true,
    MOST_SAVES = 2,
    MOST_PRESSES = 2
  ).*

  run failingFileComesIntoForceTest =
    begin("works", "absent").then(save("failsToDraw"))
      .expect(app.faults == Set("aFailingConfigurationCameIntoForce") and not(safe))
}

module startThatDoesNotFallBack {
  import configurationsOfTheApp(
    DRAWS_ON_TRIAL = true,
    FALLS_BACK_AT_THE_START = false,
    WAITS_FOR_THE_END_OF_A_COMMAND = true,
    KEEPS_A_PART_REPLACED = true,
    LEAVES_OPERATIONS_TO_COMMANDS = true,
    TAKES_ONLY_THE_ANSWER_TO_ITS_QUESTION = true,
    ENDS_COMMANDS_WITH_THE_COMPUTER = true,
    MOST_SAVES = 2,
    MOST_PRESSES = 2
  ).*

  run nothingIsInForceTest =
    begin("failsToLoad", "works").expect(not(aWorkingConfigurationIsInForce) and not(safe))
}

module configurationThatDoesNotWait {
  import configurationsOfTheApp(
    DRAWS_ON_TRIAL = true,
    FALLS_BACK_AT_THE_START = true,
    WAITS_FOR_THE_END_OF_A_COMMAND = false,
    KEEPS_A_PART_REPLACED = true,
    LEAVES_OPERATIONS_TO_COMMANDS = true,
    TAKES_ONLY_THE_ANSWER_TO_ITS_QUESTION = true,
    ENDS_COMMANDS_WITH_THE_COMPUTER = true,
    MOST_SAVES = 2,
    MOST_PRESSES = 2
  ).*

  run commandSeesTwoConfigurationsTest =
    aFileIsSavedWhileACommandWaits.then(answer(1, true))
      .expect(app.faults == Set("aCommandSawTwoConfigurations") and not(safe))
}

module partThatIsTriedAgain {
  import configurationsOfTheApp(
    DRAWS_ON_TRIAL = true,
    FALLS_BACK_AT_THE_START = true,
    WAITS_FOR_THE_END_OF_A_COMMAND = true,
    KEEPS_A_PART_REPLACED = false,
    LEAVES_OPERATIONS_TO_COMMANDS = true,
    TAKES_ONLY_THE_ANSWER_TO_ITS_QUESTION = true,
    ENDS_COMMANDS_WITH_THE_COMPUTER = true,
    MOST_SAVES = 2,
    MOST_PRESSES = 2
  ).*

  run replacedPartComesBackTest =
    aPartIsReplaced.then(changeTheView)
      .expect(app.faults == Set("aReplacedPartCameBack") and not(safe))
}

module loadingThatMayOperate {
  import configurationsOfTheApp(
    DRAWS_ON_TRIAL = true,
    FALLS_BACK_AT_THE_START = true,
    WAITS_FOR_THE_END_OF_A_COMMAND = true,
    KEEPS_A_PART_REPLACED = true,
    LEAVES_OPERATIONS_TO_COMMANDS = false,
    TAKES_ONLY_THE_ANSWER_TO_ITS_QUESTION = true,
    ENDS_COMMANDS_WITH_THE_COMPUTER = true,
    MOST_SAVES = 2,
    MOST_PRESSES = 2
  ).*

  run fileOpensATabWithoutACommandTest =
    begin("works", "absent").then(save("opensATab"))
      .expect("anOperationWasMadeByNoCommand".in(app.faults) and not(safe))
}

module answerThatAnyCommandTakes {
  import configurationsOfTheApp(
    DRAWS_ON_TRIAL = true,
    FALLS_BACK_AT_THE_START = true,
    WAITS_FOR_THE_END_OF_A_COMMAND = true,
    KEEPS_A_PART_REPLACED = true,
    LEAVES_OPERATIONS_TO_COMMANDS = true,
    TAKES_ONLY_THE_ANSWER_TO_ITS_QUESTION = false,
    ENDS_COMMANDS_WITH_THE_COMPUTER = true,
    MOST_SAVES = 2,
    MOST_PRESSES = 2
  ).*

  run lateAnswerNamesTheTabOfAnotherCommandTest =
    aCommandIsGivenUp.then(answer(1, true))
      .expect(app.faults == Set("aCommandNamedTheTabOfAnother") and not(safe))
}

module commandThatOutlivesTheComputer {
  import configurationsOfTheApp(
    DRAWS_ON_TRIAL = true,
    FALLS_BACK_AT_THE_START = true,
    WAITS_FOR_THE_END_OF_A_COMMAND = true,
    KEEPS_A_PART_REPLACED = true,
    LEAVES_OPERATIONS_TO_COMMANDS = true,
    TAKES_ONLY_THE_ANSWER_TO_ITS_QUESTION = true,
    ENDS_COMMANDS_WITH_THE_COMPUTER = false,
    MOST_SAVES = 2,
    MOST_PRESSES = 2
  ).*

  run operationReachesAnotherComputerTest =
    begin("works", "absent").then(pressTheKey).then(changeTheComputer).then(answer(1, true))
      .expect(app.faults == Set("anOperationReachedAnotherComputer") and not(safe))
}
