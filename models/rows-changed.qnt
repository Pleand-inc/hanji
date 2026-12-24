module rowsChanged {
  const NUMBER_RISES_AT_A_HOLD: bool
  const EACH_CALLER_HAS_A_NUMBER: bool
  const CHANGED_ROWS_ARE_PUT_ASIDE: bool
  const MOST_CHANGES: int

  type Content = { text: int, columns: int }
  type Row = { content: Content, change: int }
  type Hold = {
    isOn: bool,
    number: int,
    screen: str,
    aside: int -> Row,
    pictured: int -> Content,
  }
  type Terminal = {
    screens: str -> (int -> Row),
    inUse: str,
    columns: int,
    number: int,
    isInACall: bool,
    hold: Hold,
    mark: int,
    changes: int,
  }
  type Caller = { number: int, rows: int -> Content }
  type Act = { act: str, place: int, caller: str, given: Set[int] }

  pure val PLACES: Set[int] = 1.to(2)
  pure val SCREENS: Set[str] = Set("main", "alternate")
  pure val CALLERS: Set[str] = Set("first", "second")
  pure val NARROW: int = 10
  pure val WIDE: int = 12
  pure val NO_TEXT: int = 0
  pure val NO_NUMBER: int = -1

  pure val NO_HOLD: Hold =
    { isOn: false, number: 0, screen: "main", aside: Map(), pictured: Map() }

  var terminal: Terminal
  var callers: str -> Caller
  var aReadWasWrong: bool
  var aNumberFell: bool
  var last: Act

  pure def emptyAt(columns: int): Content = { text: NO_TEXT, columns: columns }

  pure def contentsOf(rows: int -> Row): int -> Content =
    rows.keys().mapBy(place => rows.get(place).content)

  pure def rowsPutAside(before: Terminal, screen: str, changed: Set[int]): int -> Row = {
    val aside = before.hold.aside
    val isKept = CHANGED_ROWS_ARE_PUT_ASIDE and before.hold.isOn and before.hold.screen == screen
    if (isKept)
      aside.keys().union(changed).mapBy(place =>
        if (place.in(aside.keys())) aside.get(place) else before.screens.get(screen).get(place)
      )
    else aside
  }

  pure def withRows(before: Terminal, screen: str, changed: int -> Content): Terminal = {
    ...before,
    hold: { ...before.hold, aside: rowsPutAside(before, screen, changed.keys()) },
    screens: before.screens.set(screen, PLACES.mapBy(place =>
      if (place.in(changed.keys())) { content: changed.get(place), change: before.number }
      else before.screens.get(screen).get(place)
    )),
  }

  pure def inACall(before: Terminal): Terminal =
    if (before.isInACall) before
    else { ...before, number: before.number + 1, isInACall: true }

  pure def withTheScreenEmptied(before: Terminal, screen: str): Terminal =
    withRows(before, screen, PLACES.mapBy(_ => emptyAt(before.columns)))

  pure def withTheOtherScreen(before: Terminal): Terminal =
    if (before.inUse == "main")
      withTheScreenEmptied({ ...before, inUse: "alternate" }, "alternate")
    else
      withRows(
        withTheScreenEmptied({ ...before, inUse: "main" }, "alternate"),
        "main",
        contentsOf(before.screens.get("main"))
      )

  pure def withAHold(before: Terminal): Terminal =
    if (before.hold.isOn) before
    else {
      ...before,
      number: if (NUMBER_RISES_AT_A_HOLD) before.number + 1 else before.number,
      hold: {
        isOn: true,
        number: before.number,
        screen: before.inUse,
        aside: Map(),
        pictured: contentsOf(before.screens.get(before.inUse)),
      },
    }

  pure def atTheOtherWidth(before: Terminal): Terminal = {
    val columns = if (before.columns == NARROW) WIDE else NARROW
    val number = before.number + 1
    {
      ...before,
      hold: NO_HOLD,
      columns: columns,
      number: number,
      isInACall: false,
      screens: SCREENS.mapBy(screen => PLACES.mapBy(place => {
        content: { ...before.screens.get(screen).get(place).content, columns: columns },
        change: number,
      })),
    }
  }

  pure def rowToRead(from: Terminal, place: int): Row =
    if (not(from.hold.isOn)) from.screens.get(from.inUse).get(place)
    else if (place.in(from.hold.aside.keys())) from.hold.aside.get(place)
    else from.screens.get(from.hold.screen).get(place)

  pure def whatAReadStandsFor(from: Terminal): int -> Content =
    if (from.hold.isOn) from.hold.pictured else contentsOf(from.screens.get(from.inUse))

  action init = all {
    terminal' = {
      screens: SCREENS.mapBy(_ => PLACES.mapBy(_ => { content: emptyAt(NARROW), change: 0 })),
      inUse: "main",
      columns: NARROW,
      number: 0,
      isInACall: false,
      hold: NO_HOLD,
      mark: 0,
      changes: 0,
    },
    callers' = CALLERS.mapBy(_ => { number: NO_NUMBER, rows: PLACES.mapBy(_ => emptyAt(NARROW)) }),
    aReadWasWrong' = false,
    aNumberFell' = false,
    last' = { act: "begin", place: 0, caller: "", given: Set() },
  }

  action change(act: str, place: int, after: Terminal): bool = all {
    terminal.changes < MOST_CHANGES,
    terminal' = { ...after, changes: terminal.changes + 1 },
    callers' = callers,
    aReadWasWrong' = aReadWasWrong,
    aNumberFell' = aNumberFell,
    last' = { act: act, place: place, caller: "", given: Set() },
  }

  action write(place: int): bool = {
    val content = { text: terminal.changes + 1, columns: terminal.columns }
    change("write", place, withRows(inACall(terminal), terminal.inUse, Map(place -> content)))
  }

  action scroll: bool = {
    val rows = terminal.screens.get(terminal.inUse)
    change("scroll", 0, withRows(inACall(terminal), terminal.inUse, Map(
      1 -> rows.get(2).content,
      2 -> emptyAt(terminal.columns)
    )))
  }

  action switch: bool = change("switch", 0, withTheOtherScreen(inACall(terminal)))

  action resize: bool = change("resize", 0, atTheOtherWidth(terminal))

  action beginAPicture: bool = change("beginAPicture", 0, withAHold(inACall(terminal)))

  action endThePicture: bool = all {
    terminal.hold.isOn,
    change("endThePicture", 0, { ...inACall(terminal), hold: NO_HOLD }),
  }

  action giveTheHoldUp: bool = all {
    terminal.hold.isOn,
    change("giveTheHoldUp", 0, { ...terminal, hold: NO_HOLD, isInACall: false }),
  }

  action read(caller: str): bool = {
    val had = callers.get(caller)
    val since =
      if (EACH_CALLER_HAS_A_NUMBER or had.number == NO_NUMBER) had.number else terminal.mark
    val given = PLACES.filter(place => rowToRead(terminal, place).change > since)
    val rows = PLACES.mapBy(place =>
      if (place.in(given)) rowToRead(terminal, place).content else had.rows.get(place)
    )
    val number = if (terminal.hold.isOn) terminal.hold.number else terminal.number
    all {
      terminal' = { ...terminal, isInACall: false, mark: number },
      callers' = callers.set(caller, { number: number, rows: rows }),
      aReadWasWrong' = (aReadWasWrong or rows != whatAReadStandsFor(terminal)),
      aNumberFell' = (aNumberFell or number < had.number),
      last' = { act: "read", place: 0, caller: caller, given: given },
    }
  }

  action step = any {
    nondet place = PLACES.oneOf()
    write(place),
    scroll,
    switch,
    resize,
    beginAPicture,
    endThePicture,
    giveTheHoldUp,
    nondet caller = CALLERS.oneOf()
    read(caller),
  }

  val safe: bool = and {
    not(aReadWasWrong),
    not(aNumberFell),
  }

  def textsOf(caller: str): int -> int =
    PLACES.mapBy(place => callers.get(caller).rows.get(place).text)

  run bothRead = init.then(read("first")).then(read("second"))

  run oneRowIsShown = bothRead.then(write(1)).then(read("first"))

  run aRowChangesOnBothSidesOfABeginning =
    bothRead
      .then(write(1))
      .then(beginAPicture)
      .then(write(1))
      .then(read("first"))
      .then(endThePicture)
      .then(read("first"))
}

module rowsAsBuilt {
  import rowsChanged(
    NUMBER_RISES_AT_A_HOLD = true,
    EACH_CALLER_HAS_A_NUMBER = true,
    CHANGED_ROWS_ARE_PUT_ASIDE = true,
    MOST_CHANGES = 6
  ).*

  run firstReadGivesEveryRowTest = init.then(read("first")).expect(last.given == PLACES and safe)

  run rowThatChangedIsGivenAloneTest =
    bothRead.then(write(2)).then(read("first")).expect(last.given == Set(2) and safe)

  run secondReadWithoutAChangeGivesNoRowTest =
    oneRowIsShown.then(read("first")).expect(last.given == Set() and safe)

  run rowsThatScrolledAreGivenTest =
    oneRowIsShown.then(write(2)).then(scroll).then(read("first"))
      .expect(last.given == PLACES and textsOf("first") == Map(1 -> 2, 2 -> NO_TEXT) and safe)

  run otherScreenGivesEveryRowTest =
    oneRowIsShown.then(switch).then(read("first"))
      .expect(last.given == PLACES and textsOf("first") == Map(1 -> NO_TEXT, 2 -> NO_TEXT) and safe)

  run mainScreenComesBackWithItsTextTest =
    oneRowIsShown.then(switch).then(read("first")).then(switch).then(read("first"))
      .expect(last.given == PLACES and textsOf("first") == Map(1 -> 1, 2 -> NO_TEXT) and safe)

  run otherSizeGivesEveryRowTest =
    oneRowIsShown.then(resize).then(read("first")).expect(last.given == PLACES and safe)

  run slowCallerGetsWhatTheFastOneGotTest =
    oneRowIsShown.then(write(2)).then(read("first")).then(write(1)).then(read("first"))
      .then(read("second"))
      .expect(textsOf("second") == textsOf("first") and safe)

  run readInTheMiddleOfAPictureGivesTheOldRowsTest =
    oneRowIsShown.then(beginAPicture).then(write(1)).then(read("first"))
      .expect(textsOf("first") == Map(1 -> 1, 2 -> NO_TEXT) and safe)
      .then(endThePicture).then(read("first"))
      .expect(textsOf("first") == Map(1 -> 3, 2 -> NO_TEXT) and safe)

  run secondBeginningChangesNothingTest =
    oneRowIsShown.then(beginAPicture).then(write(1)).then(beginAPicture).then(read("first"))
      .expect(textsOf("first") == Map(1 -> 1, 2 -> NO_TEXT) and safe)

  run pictureThatEndedIsWholeWhileTheNextIsDrawnTest =
    oneRowIsShown.then(beginAPicture).then(write(1)).then(endThePicture)
      .then(beginAPicture).then(write(2)).then(read("first"))
      .expect(textsOf("first") == Map(1 -> 3, 2 -> NO_TEXT) and safe)

  run rowThatChangedOnBothSidesOfABeginningIsGivenTwiceTest =
    aRowChangesOnBothSidesOfABeginning
      .expect(last.given == Set(1) and textsOf("first") == Map(1 -> 3, 2 -> NO_TEXT) and safe)

  run screenThatIsLeftInTheMiddleIsStillReadTest =
    oneRowIsShown.then(beginAPicture).then(switch).then(read("second"))
      .expect(textsOf("second") == Map(1 -> 1, 2 -> NO_TEXT) and safe)

  run holdThatIsGivenUpShowsWhatIsThereTest =
    oneRowIsShown.then(beginAPicture).then(write(1)).then(giveTheHoldUp).then(read("first"))
      .expect(textsOf("first") == Map(1 -> 3, 2 -> NO_TEXT) and safe)

  run otherSizeEndsTheHoldTest =
    oneRowIsShown.then(beginAPicture).then(write(1)).then(resize).then(read("first"))
      .expect(textsOf("first") == Map(1 -> 3, 2 -> NO_TEXT) and safe)
}

module rowsToReplay {
  import rowsChanged(
    NUMBER_RISES_AT_A_HOLD = true,
    EACH_CALLER_HAS_A_NUMBER = true,
    CHANGED_ROWS_ARE_PUT_ASIDE = true,
    MOST_CHANGES = 1000
  ).*
}

module numberThatStaysAtAHold {
  import rowsChanged(
    NUMBER_RISES_AT_A_HOLD = false,
    EACH_CALLER_HAS_A_NUMBER = true,
    CHANGED_ROWS_ARE_PUT_ASIDE = true,
    MOST_CHANGES = 6
  ).*

  run rowThatChangedOnBothSidesOfABeginningIsMissedTest =
    aRowChangesOnBothSidesOfABeginning
      .expect(textsOf("first") == Map(1 -> 1, 2 -> NO_TEXT) and aReadWasWrong and not(safe))
}

module oneMarkForEveryCaller {
  import rowsChanged(
    NUMBER_RISES_AT_A_HOLD = true,
    EACH_CALLER_HAS_A_NUMBER = false,
    CHANGED_ROWS_ARE_PUT_ASIDE = true,
    MOST_CHANGES = 6
  ).*

  run rowThatOneCallerReadIsMissedByTheOtherTest =
    oneRowIsShown.then(read("second"))
      .expect(textsOf("second") == Map(1 -> NO_TEXT, 2 -> NO_TEXT) and aReadWasWrong and not(safe))
}

module rowsThatAreNotPutAside {
  import rowsChanged(
    NUMBER_RISES_AT_A_HOLD = true,
    EACH_CALLER_HAS_A_NUMBER = true,
    CHANGED_ROWS_ARE_PUT_ASIDE = false,
    MOST_CHANGES = 6
  ).*

  run readInTheMiddleOfAPictureGivesANewRowTest =
    oneRowIsShown.then(beginAPicture).then(write(1)).then(read("first"))
      .expect(textsOf("first") == Map(1 -> 3, 2 -> NO_TEXT) and aReadWasWrong and not(safe))
}
