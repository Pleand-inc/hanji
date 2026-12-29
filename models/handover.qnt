module handoverOfAHolder {
  const TRIES_THE_NEW_VERSION: bool
  const STOPS_READING_FIRST: bool
  const GIVES_THE_COUNT_TO_THE_VIEWER: bool
  const HANDS_ON_THE_SOCKETS: bool
  const ASKS_FOR_THE_ENDED_PROGRAMS: bool
  const HANDS_ON_THE_QUICK_SHELL: bool

  type Program = {
    state: str,
    printed: int,
    taken: int,
    typed: int,
    isEndNoticed: bool,
    told: List[int],
  }
  type Holder = {
    version: str,
    step: str,
    held: int -> int,
    input: List[int],
    handled: int,
    waited: int,
    stepsTaken: int,
    reason: str,
    sockets: Set[str],
    knowsItsQuickShell: bool,
  }
  type Written = { held: int -> int, input: List[int], namesTheQuickShell: bool }
  type Folder = { place: str, isTheLastKept: bool, hasPassed: bool }
  type Viewer = { isAttached: bool, sent: int, onTheirWay: List[int] }

  pure val PROGRAMS: Set[int] = Set(1, 2)
  pure val PROGRAM_THAT_IS_TYPED_TO: int = 1
  pure val QUICK_SHELL: int = 2
  pure val SOCKETS: Set[str] = Set("viewers", "trust")
  pure val MOST_OUTPUT: int = 2
  pure val MOST_MESSAGES: int = 2
  pure val LONGEST: int = 2
  pure val STEPS_OF_A_HANDOVER: int = 7
  pure val NONE: str = "none"
  pure val NEW_VERSIONS: Set[str] = Set(
    "good",
    "missing",
    "cannotReadTheState",
    "endsInItsTrial",
    "neverAnswers",
    "cannotBeStarted",
    "endsAfterItsStart"
  )
  pure val STEPS_WITH_A_LIMIT: Set[str] = Set("stopped", "written")
  pure val STEPS_OF_THE_OLD_VERSION: Set[str] =
    Set("stopped", "written", "tried", "handled", "placed")

  var newVersion: str
  var holder: Holder
  var written: Written
  var folder: Folder
  var programs: int -> Program
  var viewer: Viewer
  var faults: Set[str]

  pure def statusOf(program: int): int = program + 2

  pure def named(name: str, happened: bool): Set[str] = if (happened) Set(name) else Set()

  val isUnderWay: bool = holder.step.in(STEPS_OF_THE_OLD_VERSION.union(Set("started")))

  val isReading: bool = or {
    holder.step == "serving",
    not(STOPS_READING_FIRST) and holder.step.in(STEPS_OF_THE_OLD_VERSION),
  }

  action begin(version: str): bool = all {
    newVersion' = version,
    holder' = {
      version: "old",
      step: "serving",
      held: PROGRAMS.mapBy(_ => 0),
      input: [],
      handled: 0,
      waited: 0,
      stepsTaken: 0,
      reason: NONE,
      sockets: SOCKETS,
      knowsItsQuickShell: true,
    },
    written' = { held: PROGRAMS.mapBy(_ => 0), input: [], namesTheQuickShell: false },
    folder' = { place: "old", isTheLastKept: false, hasPassed: false },
    programs' = PROGRAMS.mapBy(_ => {
      state: "running",
      printed: 0,
      taken: 0,
      typed: 0,
      isEndNoticed: false,
      told: [],
    }),
    viewer' = { isAttached: true, sent: 0, onTheirWay: [] },
    faults' = Set(),
  }

  action init = {
    nondet version = NEW_VERSIONS.oneOf()
    begin(version)
  }

  action keepTheRest: bool = all {
    newVersion' = newVersion,
    written' = written,
    folder' = folder,
  }

  action changeAProgram(number: int, program: Program): bool = all {
    keepTheRest,
    programs' = programs.set(number, program),
    viewer' = viewer,
  }

  action print(number: int): bool = {
    val program = programs.get(number)
    all {
      program.state == "running",
      program.printed < MOST_OUTPUT,
      changeAProgram(number, { ...program, printed: program.printed + 1 }),
      holder' = holder,
      faults' = faults,
    }
  }

  action endAProgram(number: int): bool = {
    val program = programs.get(number)
    all {
      program.state == "running",
      changeAProgram(number, {
        ...program,
        state: "ended",
        isEndNoticed: holder.step != "started",
      }),
      holder' = holder,
      faults' = faults,
    }
  }

  action read(number: int): bool = {
    val program = programs.get(number)
    val byte = program.taken + 1
    all {
      isReading,
      program.taken < program.printed,
      changeAProgram(number, { ...program, taken: byte }),
      holder' = { ...holder, held: holder.held.set(number, byte) },
      faults' = faults.union(
        named("anOutputWasLostOrDoubled", byte != holder.held.get(number) + 1)
      ),
    }
  }

  action tellAnEnd(number: int): bool = {
    val program = programs.get(number)
    all {
      holder.step == "serving",
      program.isEndNoticed,
      program.taken == program.printed,
      changeAProgram(number, {
        ...program,
        isEndNoticed: false,
        told: program.told.append(statusOf(number)),
      }),
      holder' = holder,
      faults' = faults,
    }
  }

  action writeTheInput: bool = {
    val program = programs.get(PROGRAM_THAT_IS_TYPED_TO)
    all {
      holder.step == "serving",
      holder.input != [],
      changeAProgram(
        PROGRAM_THAT_IS_TYPED_TO,
        { ...program, typed: holder.input.head() }
      ),
      holder' = { ...holder, input: holder.input.tail() },
      faults' = faults.union(
        named("anInputWasLostOrDoubled", holder.input.head() != program.typed + 1)
      ),
    }
  }

  action sendAMessage: bool = all {
    viewer.isAttached,
    viewer.sent < MOST_MESSAGES,
    keepTheRest,
    viewer' = {
      ...viewer,
      sent: viewer.sent + 1,
      onTheirWay: viewer.onTheirWay.append(viewer.sent + 1),
    },
    holder' = holder,
    programs' = programs,
    faults' = faults,
  }

  action handleAMessage: bool = all {
    holder.step == "serving",
    viewer.onTheirWay != [],
    keepTheRest,
    viewer' = { ...viewer, onTheirWay: viewer.onTheirWay.tail() },
    holder' = {
      ...holder,
      input: holder.input.append(viewer.onTheirWay.head()),
      handled: viewer.onTheirWay.head(),
    },
    programs' = programs,
    faults' = faults,
  }

  action attachAgain: bool = all {
    holder.step == "serving",
    not(viewer.isAttached),
    keepTheRest,
    viewer' = { ...viewer, isAttached: true },
    holder' = holder,
    programs' = programs,
    faults' = faults,
  }

  action askForTheQuickShell: bool = all {
    holder.step == "serving",
    viewer.isAttached,
    programs.get(QUICK_SHELL).state == "running",
    keepTheRest,
    viewer' = viewer,
    holder' = { ...holder, knowsItsQuickShell: true },
    programs' = programs,
    faults' = faults.union(
      named("aSecondQuickShellWasStarted", not(holder.knowsItsQuickShell))
    ),
  }

  action goTo(step: str, after: Holder): bool =
    holder' = { ...after, step: step, stepsTaken: holder.stepsTaken + 1 }

  action giveUp(reason: str): bool = all {
    newVersion' = newVersion,
    written' = written,
    folder' = { ...folder, place: "old", isTheLastKept: false },
    holder' = { ...holder, step: "serving", waited: 0, stepsTaken: 0, reason: reason },
    programs' = programs,
    viewer' = viewer,
    faults' = faults,
  }

  action askForAHandover: bool = all {
    holder.step == "serving",
    holder.version == "old",
    if (newVersion == "missing") giveUp("new-version-missing")
    else all {
      goTo("stopped", { ...holder, reason: NONE }),
      keepTheRest,
      programs' = programs,
      viewer' = viewer,
      faults' = faults,
    },
  }

  action wait: bool = all {
    holder.step.in(STEPS_WITH_A_LIMIT),
    holder.waited < LONGEST,
    holder' = { ...holder, waited: holder.waited + 1 },
    keepTheRest,
    programs' = programs,
    viewer' = viewer,
    faults' = faults,
  }

  action timeIsOver: bool = all {
    holder.step.in(STEPS_WITH_A_LIMIT),
    holder.waited == LONGEST,
    giveUp("handover-timed-out"),
  }

  action writeTheState: bool = all {
    holder.step == "stopped",
    holder.waited < LONGEST,
    goTo("written", holder),
    newVersion' = newVersion,
    written' = {
      held: holder.held,
      input: holder.input,
      namesTheQuickShell: HANDS_ON_THE_QUICK_SHELL and holder.knowsItsQuickShell,
    },
    folder' = folder,
    programs' = programs,
    viewer' = viewer,
    faults' = faults,
  }

  action failToWrite: bool = all {
    holder.step == "stopped",
    giveUp("state-not-written"),
  }

  action goOnToTheTried(hasPassed: bool): bool = all {
    goTo("tried", { ...holder, waited: 0 }),
    newVersion' = newVersion,
    written' = written,
    folder' = { ...folder, hasPassed: hasPassed },
    programs' = programs,
    viewer' = viewer,
    faults' = faults,
  }

  action try: bool = all {
    holder.step == "written",
    holder.waited < LONGEST,
    if (not(TRIES_THE_NEW_VERSION)) goOnToTheTried(false)
    else all {
      newVersion != "neverAnswers",
      if (newVersion == "cannotReadTheState") giveUp("state-not-read")
      else if (newVersion == "endsInItsTrial") giveUp("trial-failed")
      else goOnToTheTried(true),
    },
  }

  action handleWhatWasSent: bool = {
    val input = holder.input.concat(viewer.onTheirWay)
    all {
      holder.step == "tried",
      goTo("handled", {
        ...holder,
        input: input,
        handled: holder.handled + viewer.onTheirWay.length(),
      }),
      newVersion' = newVersion,
      written' = { ...written, input: input },
      folder' = folder,
      programs' = programs,
      viewer' = { ...viewer, onTheirWay: [] },
      faults' = faults,
    }
  }

  action putInPlace: bool = all {
    holder.step == "handled",
    goTo("placed", holder),
    newVersion' = newVersion,
    written' = written,
    folder' = { ...folder, place: "new", isTheLastKept: true },
    programs' = programs,
    viewer' = {
      isAttached: false,
      sent: if (GIVES_THE_COUNT_TO_THE_VIEWER) holder.handled else 0,
      onTheirWay: [],
    },
    faults' = faults,
  }

  action failToPutInPlace: bool = all {
    holder.step == "handled",
    giveUp("new-version-not-started"),
  }

  action start: bool = all {
    holder.step == "placed",
    if (newVersion == "cannotBeStarted") giveUp("new-version-not-started")
    else all {
      goTo("started", {
        ...holder,
        version: "new",
        held: PROGRAMS.mapBy(_ => 0),
        input: [],
        sockets: if (HANDS_ON_THE_SOCKETS) holder.sockets else Set(),
        knowsItsQuickShell: false,
      }),
      keepTheRest,
      programs' = PROGRAMS.mapBy(number => { ...programs.get(number), isEndNoticed: false }),
      viewer' = viewer,
      faults' = faults,
    },
  }

  action takeOver: bool = all {
    holder.step == "started",
    newVersion == "good",
    holder' = {
      ...holder,
      step: "serving",
      stepsTaken: 0,
      held: written.held,
      input: written.input,
      sockets: SOCKETS,
      knowsItsQuickShell: written.namesTheQuickShell,
    },
    keepTheRest,
    programs' = PROGRAMS.mapBy(number => {
      val program = programs.get(number)
      {
        ...program,
        isEndNoticed:
          ASKS_FOR_THE_ENDED_PROGRAMS and program.state == "ended" and program.told == [],
      }
    }),
    viewer' = viewer,
    faults' = faults,
  }

  action endAfterTheStart: bool = all {
    holder.step == "started",
    newVersion != "good",
    holder' = { ...holder, step: "gone", stepsTaken: 0, sockets: Set() },
    keepTheRest,
    programs' = PROGRAMS.mapBy(number => {
      val program = programs.get(number)
      { ...program, state: if (program.state == "running") "hungUp" else program.state }
    }),
    viewer' = viewer,
    faults' = faults,
  }

  action step = any {
    nondet number = PROGRAMS.oneOf()
    any {
      print(number),
      endAProgram(number),
      read(number),
      tellAnEnd(number),
    },
    writeTheInput,
    sendAMessage,
    handleAMessage,
    attachAgain,
    askForTheQuickShell,
    askForAHandover,
    wait,
    timeIsOver,
    writeTheState,
    failToWrite,
    try,
    handleWhatWasSent,
    putInPlace,
    failToPutInPlace,
    start,
    takeOver,
    endAfterTheStart,
  }

  val noProgramIsHungUpByAHandover: bool =
    PROGRAMS.exists(number => programs.get(number).state == "hungUp") implies
      holder.version == "new" and holder.step == "gone"

  val eachOutputIsHeldOnce: bool = holder.step == "serving" implies PROGRAMS.forall(number =>
    holder.held.get(number) == programs.get(number).taken
  )

  val eachEndIsToldOnce: bool = PROGRAMS.forall(number => {
    val program = programs.get(number)
    and {
      program.told.in(Set([], [statusOf(number)])),
      holder.step == "serving" and program.state == "ended" implies
        program.isEndNoticed or program.told != [],
      program.isEndNoticed implies program.told == [],
    }
  })

  val versionAtThePlaceRunsOrPassed: bool = folder.place == holder.version or folder.hasPassed

  val bothSocketsAreOpen: bool = holder.step != "gone" implies holder.sockets == SOCKETS

  val handoverEnds: bool = and {
    isUnderWay implies holder.stepsTaken < STEPS_OF_A_HANDOVER,
    holder.step == "serving" and folder.isTheLastKept implies holder.version == "new",
    holder.version == "old" and not(isUnderWay) implies folder.place == "old",
  }

  val safe: bool = and {
    faults == Set(),
    noProgramIsHungUpByAHandover,
    eachOutputIsHeldOnce,
    eachEndIsToldOnce,
    versionAtThePlaceRunsOrPassed,
    bothSocketsAreOpen,
    handoverEnds,
  }

  run quickShellIsAskedForAfterAHandover =
    newVersionIsStarted.then(takeOver).then(attachAgain).then(askForTheQuickShell)

  run stateIsWritten(version: str): bool = begin(version).then(askForAHandover).then(writeTheState)

  run placeIsGiven = try.then(handleWhatWasSent).then(putInPlace)

  run newVersionIsStarted = stateIsWritten("good").then(placeIsGiven).then(start)

  run aProgramPrintsAfterTheStateWasWritten =
    stateIsWritten("good").then(print(1))

  run aMessageIsHandledBeforeTheHandover =
    begin("good").then(sendAMessage).then(handleAMessage).then(writeTheInput)
      .then(askForAHandover).then(writeTheState).then(placeIsGiven)

  run aProgramEndsBetweenTheVersions = newVersionIsStarted.then(endAProgram(1)).then(takeOver)

  def isOldWith(reason: str): bool = and {
    holder.version == "old",
    holder.step == "serving",
    holder.reason == reason,
    folder.place == "old",
  }
}

module handoverAsDesigned {
  import handoverOfAHolder(
    TRIES_THE_NEW_VERSION = true,
    STOPS_READING_FIRST = true,
    GIVES_THE_COUNT_TO_THE_VIEWER = true,
    HANDS_ON_THE_SOCKETS = true,
    ASKS_FOR_THE_ENDED_PROGRAMS = true,
    HANDS_ON_THE_QUICK_SHELL = true
  ).*

  run newVersionServesAfterAHandoverTest =
    newVersionIsStarted.then(takeOver)
      .expect(holder.version == "new" and holder.step == "serving" and folder.place == "new")
      .expect(safe)

  run outputThatWaitedIsReadByTheNewVersionTest =
    aProgramPrintsAfterTheStateWasWritten.then(read(1).fail())

  run outputGoesOnInTheNewVersionTest =
    aProgramPrintsAfterTheStateWasWritten.then(placeIsGiven).then(start).then(takeOver)
      .then(read(1))
      .expect(holder.held.get(1) == 1 and safe)

  run messageThatCameTooLateIsSentAgainTest =
    begin("good").then(sendAMessage).then(askForAHandover).then(writeTheState).then(try)
      .then(handleWhatWasSent).then(sendAMessage).then(putInPlace).then(start).then(takeOver)
      .then(attachAgain).then(sendAMessage).then(handleAMessage)
      .then(writeTheInput).then(writeTheInput)
      .expect(programs.get(1).typed == 2 and safe)

  run messageThatWasHandledIsNotSentAgainTest =
    aMessageIsHandledBeforeTheHandover.expect(viewer.sent == 1 and safe)

  run endBetweenTheVersionsIsToldTest =
    aProgramEndsBetweenTheVersions.then(tellAnEnd(1))
      .expect(programs.get(1).told == [statusOf(1)] and safe)

  run quickShellGoesOnInTheNewVersionTest =
    quickShellIsAskedForAfterAHandover
      .expect(programs.get(QUICK_SHELL).state == "running" and safe)

  run newVersionThatIsMissingChangesNothingTest =
    begin("missing").then(askForAHandover).expect(isOldWith("new-version-missing") and safe)

  run stateThatCannotBeWrittenLeavesTheOldVersionTest =
    begin("good").then(askForAHandover).then(failToWrite)
      .expect(isOldWith("state-not-written") and safe)

  run writingThatTakesTooLongLeavesTheOldVersionTest =
    begin("good").then(askForAHandover).then(LONGEST.reps(_ => wait)).then(timeIsOver)
      .expect(isOldWith("handover-timed-out") and safe)

  run stateThatIsNotReadLeavesTheOldVersionTest =
    stateIsWritten("cannotReadTheState").then(try)
      .expect(isOldWith("state-not-read") and safe)

  run trialThatFailsLeavesTheOldVersionTest =
    stateIsWritten("endsInItsTrial").then(try).expect(isOldWith("trial-failed") and safe)

  run trialThatNeverAnswersLeavesTheOldVersionTest =
    stateIsWritten("neverAnswers").then(LONGEST.reps(_ => wait)).then(timeIsOver)
      .expect(isOldWith("handover-timed-out") and safe)

  run placeThatCannotBeChangedLeavesTheOldVersionTest =
    stateIsWritten("good").then(try).then(handleWhatWasSent).then(failToPutInPlace)
      .expect(isOldWith("new-version-not-started") and safe)

  run versionThatCannotBeStartedGivesThePlaceBackTest =
    stateIsWritten("cannotBeStarted").then(placeIsGiven).then(start)
      .expect(isOldWith("new-version-not-started"))
      .then(attachAgain).then(print(1)).then(read(1))
      .expect(viewer.isAttached and holder.held.get(1) == 1 and safe)

  run versionThatEndsAfterItsStartLosesTheProgramsTest =
    stateIsWritten("endsAfterItsStart").then(placeIsGiven).then(start).then(endAfterTheStart)
      .expect(programs.get(1).state == "hungUp" and safe)

  run handoverDoesNotBeginInAnotherTest =
    begin("good").then(askForAHandover).then(askForAHandover.fail())
}

module handoverWithoutATrial {
  import handoverOfAHolder(
    TRIES_THE_NEW_VERSION = false,
    STOPS_READING_FIRST = true,
    GIVES_THE_COUNT_TO_THE_VIEWER = true,
    HANDS_ON_THE_SOCKETS = true,
    ASKS_FOR_THE_ENDED_PROGRAMS = true,
    HANDS_ON_THE_QUICK_SHELL = true
  ).*

  run versionThatWasNotTriedIsAtThePlaceTest =
    stateIsWritten("cannotReadTheState").then(placeIsGiven)
      .expect(not(versionAtThePlaceRunsOrPassed) and not(safe))
}

module handoverThatReadsOn {
  import handoverOfAHolder(
    TRIES_THE_NEW_VERSION = true,
    STOPS_READING_FIRST = false,
    GIVES_THE_COUNT_TO_THE_VIEWER = true,
    HANDS_ON_THE_SOCKETS = true,
    ASKS_FOR_THE_ENDED_PROGRAMS = true,
    HANDS_ON_THE_QUICK_SHELL = true
  ).*

  run outputThatTheOldVersionReadIsLostTest =
    aProgramPrintsAfterTheStateWasWritten.then(read(1)).then(placeIsGiven).then(start)
      .then(takeOver)
      .expect(not(eachOutputIsHeldOnce) and not(safe))
}

module handoverWithoutACount {
  import handoverOfAHolder(
    TRIES_THE_NEW_VERSION = true,
    STOPS_READING_FIRST = true,
    GIVES_THE_COUNT_TO_THE_VIEWER = false,
    HANDS_ON_THE_SOCKETS = true,
    ASKS_FOR_THE_ENDED_PROGRAMS = true,
    HANDS_ON_THE_QUICK_SHELL = true
  ).*

  run messageIsHandledTwiceTest =
    aMessageIsHandledBeforeTheHandover.then(start).then(takeOver).then(attachAgain)
      .then(sendAMessage).then(handleAMessage).then(writeTheInput)
      .expect(faults == Set("anInputWasLostOrDoubled") and not(safe))
}

module handoverThatOpensNewSockets {
  import handoverOfAHolder(
    TRIES_THE_NEW_VERSION = true,
    STOPS_READING_FIRST = true,
    GIVES_THE_COUNT_TO_THE_VIEWER = true,
    HANDS_ON_THE_SOCKETS = false,
    ASKS_FOR_THE_ENDED_PROGRAMS = true,
    HANDS_ON_THE_QUICK_SHELL = true
  ).*

  run noSocketIsOpenBetweenTheVersionsTest =
    newVersionIsStarted.expect(not(bothSocketsAreOpen) and not(safe))
}

module handoverThatDoesNotAskForTheEnded {
  import handoverOfAHolder(
    TRIES_THE_NEW_VERSION = true,
    STOPS_READING_FIRST = true,
    GIVES_THE_COUNT_TO_THE_VIEWER = true,
    HANDS_ON_THE_SOCKETS = true,
    ASKS_FOR_THE_ENDED_PROGRAMS = false,
    HANDS_ON_THE_QUICK_SHELL = true
  ).*

  run endBetweenTheVersionsIsNeverToldTest =
    aProgramEndsBetweenTheVersions.expect(not(eachEndIsToldOnce) and not(safe))
}

module handoverThatLeavesTheQuickShellOut {
  import handoverOfAHolder(
    TRIES_THE_NEW_VERSION = true,
    STOPS_READING_FIRST = true,
    GIVES_THE_COUNT_TO_THE_VIEWER = true,
    HANDS_ON_THE_SOCKETS = true,
    ASKS_FOR_THE_ENDED_PROGRAMS = true,
    HANDS_ON_THE_QUICK_SHELL = false
  ).*

  run secondQuickShellIsStartedTest =
    quickShellIsAskedForAfterAHandover
      .expect(faults == Set("aSecondQuickShellWasStarted") and not(safe))
}
