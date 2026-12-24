module endOfATerminal {
  const HOLDS_A_REPLICA: bool
  const SENDS_THE_SIGNALS: bool
  const WAITS_FOR_THE_END_OF_THE_PROGRAM: bool

  type Program = { state: str, ignoresTheHangUp: bool, hangUpWaits: bool }
  type Terminal = {
    program: Program,
    isPrimaryOpen: bool,
    printed: int,
    unread: int,
    dropped: int,
    closing: str,
    isToldAsEnded: bool,
  }

  pure val MOST_OUTPUT: int = 3
  pure val LIVING: Set[str] = Set("starting", "running", "stopped")

  var terminal: Terminal

  pure def withProgram(before: Terminal, program: Program): Terminal =
    { ...before, program: program }

  pure def withTheProgramEnded(before: Terminal): Terminal = {
    ...before,
    program: { ...before.program, state: "ended", hangUpWaits: false },
    unread: if (HOLDS_A_REPLICA) before.unread else 0,
    dropped: if (HOLDS_A_REPLICA) before.dropped else before.dropped + before.unread,
  }

  val isClosed: bool = terminal.closing != "no"

  val isLiving: bool = terminal.program.state.in(LIVING)

  action init = {
    nondet ignoresTheHangUp = Set(true, false).oneOf()
    begin(ignoresTheHangUp)
  }

  action begin(ignoresTheHangUp: bool): bool = terminal' = {
    program: { state: "starting", ignoresTheHangUp: ignoresTheHangUp, hangUpWaits: false },
    isPrimaryOpen: true,
    printed: 0,
    unread: 0,
    dropped: 0,
    closing: "no",
    isToldAsEnded: false,
  }

  action beginToRun: bool = all {
    terminal.program.state == "starting",
    terminal' = withProgram(terminal, { ...terminal.program, state: "running" }),
  }

  action stop: bool = all {
    terminal.program.state == "running",
    terminal.closing == "no",
    terminal' = withProgram(terminal, { ...terminal.program, state: "stopped" }),
  }

  action goOn: bool = all {
    terminal.program.state == "stopped",
    terminal' = withProgram(terminal, { ...terminal.program, state: "running" }),
  }

  action print: bool = all {
    terminal.program.state == "running",
    terminal.isPrimaryOpen,
    terminal.printed < MOST_OUTPUT,
    terminal' = { ...terminal, printed: terminal.printed + 1, unread: terminal.unread + 1 },
  }

  action endByItself: bool = all {
    terminal.program.state == "running",
    terminal' = withTheProgramEnded(terminal),
  }

  action read: bool = all {
    terminal.unread > 0,
    terminal.isPrimaryOpen,
    terminal' = { ...terminal, unread: terminal.unread - 1 },
  }

  action close(isTheHangUpMissed: bool): bool = {
    val program = terminal.program
    val afterTheSignals =
      if (not(SENDS_THE_SIGNALS) or not(isLiving)) program
      else {
        ...program,
        state: if (program.state == "stopped") "running" else program.state,
        hangUpWaits: not(isTheHangUpMissed),
      }
    all {
      terminal.closing == "no",
      isTheHangUpMissed implies program.state == "starting",
      terminal' = { ...terminal, program: afterTheSignals, closing: "hungUp" },
    }
  }

  action takeTheHangUp: bool = {
    val program = terminal.program
    all {
      program.hangUpWaits,
      program.state.in(Set("starting", "running")),
      terminal' =
        if (program.ignoresTheHangUp and program.state == "running")
          withProgram(terminal, { ...program, hangUpWaits: false })
        else withTheProgramEnded(terminal),
    }
  }

  action waitFiveSeconds: bool = all {
    terminal.closing == "hungUp",
    terminal' = {
      ...(if (SENDS_THE_SIGNALS and isLiving) withTheProgramEnded(terminal) else terminal),
      closing: "killed",
    },
  }

  action reap: bool = all {
    terminal.program.state == "ended",
    terminal.unread == 0,
    terminal' = {
      ...withProgram(terminal, { ...terminal.program, state: "reaped" }),
      isToldAsEnded: not(isClosed),
    },
  }

  action giveBack: bool = all {
    terminal.isPrimaryOpen,
    or {
      terminal.program.state == "reaped",
      not(WAITS_FOR_THE_END_OF_THE_PROGRAM) and isClosed,
    },
    terminal' = { ...terminal, isPrimaryOpen: false },
  }

  action rest: bool = all {
    terminal.program.state == "reaped",
    not(terminal.isPrimaryOpen),
    terminal' = terminal,
  }

  action step = any {
    beginToRun,
    stop,
    goOn,
    print,
    endByItself,
    read,
    nondet isTheHangUpMissed = Set(true, false).oneOf()
    close(isTheHangUpMissed),
    takeTheHangUp,
    waitFiveSeconds,
    reap,
    giveBack,
    rest,
  }

  val programEndsAfterAClosing: bool = terminal.closing == "killed" implies not(isLiving)

  val primaryOutlivesTheProgram: bool =
    not(terminal.isPrimaryOpen) implies terminal.program.state == "reaped"

  val noOutputIsDroppedWithoutAClosing: bool = not(isClosed) implies terminal.dropped == 0

  val lastOutputIsReadBeforeTheEndIsTold: bool = terminal.isToldAsEnded implies terminal.unread == 0

  val safe: bool = and {
    programEndsAfterAClosing,
    primaryOutlivesTheProgram,
    noOutputIsDroppedWithoutAClosing,
    lastOutputIsReadBeforeTheEndIsTold,
  }

  run aShortProgramPrintsAndEnds = begin(false).then(beginToRun).then(print).then(endByItself)

  run aProgramThatIgnoresTheHangUpIsClosed = begin(true).then(beginToRun).then(close(false))
}

module endAsDesigned {
  import endOfATerminal(
    HOLDS_A_REPLICA = true,
    SENDS_THE_SIGNALS = true,
    WAITS_FOR_THE_END_OF_THE_PROGRAM = true
  ).*

  run lastOutputOfAShortProgramIsReadTest =
    aShortProgramPrintsAndEnds
      .expect(terminal.unread == 1)
      .then(read).then(reap).then(giveBack)
      .expect(terminal.isToldAsEnded and terminal.dropped == 0 and safe)

  run endIsNotToldBeforeTheLastOutputIsReadTest = aShortProgramPrintsAndEnds.then(reap.fail())

  run programThatTakesTheHangUpEndsTest =
    begin(false).then(beginToRun).then(close(false)).then(takeTheHangUp).then(reap).then(giveBack)
      .expect(not(terminal.isToldAsEnded) and safe)

  run programThatIgnoresTheHangUpIsKilledTest =
    aProgramThatIgnoresTheHangUpIsClosed.then(takeTheHangUp)
      .expect(isLiving)
      .then(waitFiveSeconds)
      .expect(not(isLiving) and safe)

  run stoppedProgramGoesOnAndTakesTheHangUpTest =
    begin(false).then(beginToRun).then(stop).then(close(false)).then(takeTheHangUp)
      .expect(terminal.program.state == "ended" and terminal.closing == "hungUp" and safe)

  run shellThatStartsTakesTheHangUpTest =
    begin(true).then(close(false)).then(takeTheHangUp).expect(not(isLiving) and safe)

  run shellThatMissedTheHangUpIsKilledTest =
    begin(false).then(close(true)).then(beginToRun).then(waitFiveSeconds)
      .expect(not(isLiving) and safe)

  run outputIsReadAfterAClosingTest =
    begin(false).then(beginToRun).then(close(false)).then(print).then(read)
      .expect(terminal.unread == 0 and safe)

  run primaryStaysOpenUntilTheProgramWasReapedTest =
    aProgramThatIgnoresTheHangUpIsClosed.then(waitFiveSeconds).then(giveBack.fail())
}

module endWithoutAReplica {
  import endOfATerminal(
    HOLDS_A_REPLICA = false,
    SENDS_THE_SIGNALS = true,
    WAITS_FOR_THE_END_OF_THE_PROGRAM = true
  ).*

  run lastOutputOfAShortProgramIsDroppedTest =
    aShortProgramPrintsAndEnds
      .expect(terminal.dropped == 1 and not(noOutputIsDroppedWithoutAClosing) and not(safe))
}

module closingWithoutASignal {
  import endOfATerminal(
    HOLDS_A_REPLICA = true,
    SENDS_THE_SIGNALS = false,
    WAITS_FOR_THE_END_OF_THE_PROGRAM = true
  ).*

  run programLivesOnAfterItsTerminalWasClosedTest =
    aProgramThatIgnoresTheHangUpIsClosed.then(waitFiveSeconds)
      .expect(not(programEndsAfterAClosing) and not(safe))
}

module primaryThatIsClosedAtOnce {
  import endOfATerminal(
    HOLDS_A_REPLICA = true,
    SENDS_THE_SIGNALS = true,
    WAITS_FOR_THE_END_OF_THE_PROGRAM = false
  ).*

  run primaryIsClosedBeforeTheProgramEndedTest =
    aProgramThatIgnoresTheHangUpIsClosed.then(giveBack)
      .expect(not(primaryOutlivesTheProgram) and not(safe))
}
