module viewerOfATerminal {
  const SENDS_WITHOUT_NEW_OUTPUT: bool
  const COUNTS_THE_SCREENS_ON_THEIR_WAY: bool
  const GOES_ON_FROM_THE_NUMBER_OF_THE_VIEWER: bool
  const SENDS_A_CHANGE_BEFORE_ITS_ANSWER: bool
  const SENDS_ANSWERS_BEFORE_SCREENS: bool
  const SENDS_SCREENS_WHILE_THE_DISK_IS_AWAITED: bool

  type Row = { text: int, change: int }
  type Request = { number: int, isKeptOnDisk: bool }
  type Answer = { request: int, changes: int }
  type FromHolder =
    | Screen({ number: int, rows: int -> int, whole: int -> int })
    | Changed(int)
    | Answered(Answer)
  type FromViewer = Taken | Asked(Request) | Typed(int)
  type Holder = {
    rows: int -> Row,
    number: int,
    sent: int,
    owesAScreen: bool,
    outputCame: bool,
    screensOnTheirWay: int,
    changes: int,
    owesTheList: bool,
    answersHeldForTheDisk: List[Answer],
    answers: List[Answer],
    typed: int,
  }
  type Viewer = {
    isAttached: bool,
    rows: int -> int,
    number: int,
    changes: int,
    asked: Set[int],
    answered: Set[int],
    typed: int,
    requests: int,
    inputs: int,
  }

  pure val PLACES: Set[int] = 1.to(2)
  pure val MOST_CHANGES: int = 4
  pure val MOST_REQUESTS: int = 2
  pure val MOST_INPUTS: int = 1
  pure val MOST_ON_THEIR_WAY: int = 2
  pure val NO_NUMBER: int = -1

  var holder: Holder
  var viewer: Viewer
  var toTheViewer: List[FromHolder]
  var toTheHolder: List[FromViewer]
  var faults: Set[str]

  pure def textsOf(rows: int -> Row): int -> int = PLACES.mapBy(place => rows.get(place).text)

  pure def named(name: str, happened: bool): Set[str] = if (happened) Set(name) else Set()

  val nothingWaitsBeforeAScreen: bool = not(holder.owesTheList) and holder.answers == []

  val aScreenIsDue: bool = and {
    viewer.isAttached,
    holder.owesAScreen or holder.number > holder.sent,
    SENDS_WITHOUT_NEW_OUTPUT or holder.owesAScreen or holder.outputCame,
    COUNTS_THE_SCREENS_ON_THEIR_WAY implies holder.screensOnTheirWay < MOST_ON_THEIR_WAY,
  }

  val aScreenMayBeBegun: bool = and {
    aScreenIsDue,
    SENDS_ANSWERS_BEFORE_SCREENS implies nothingWaitsBeforeAScreen,
    SENDS_SCREENS_WHILE_THE_DISK_IS_AWAITED or holder.answersHeldForTheDisk == [],
  }

  action init = all {
    holder' = {
      rows: PLACES.mapBy(_ => { text: 0, change: 0 }),
      number: 0,
      sent: NO_NUMBER,
      owesAScreen: false,
      outputCame: false,
      screensOnTheirWay: 0,
      changes: 0,
      owesTheList: false,
      answersHeldForTheDisk: [],
      answers: [],
      typed: 0,
    },
    viewer' = {
      isAttached: false,
      rows: PLACES.mapBy(_ => 0),
      number: NO_NUMBER,
      changes: 0,
      asked: Set(),
      answered: Set(),
      typed: 0,
      requests: 0,
      inputs: 0,
    },
    toTheViewer' = [],
    toTheHolder' = [],
    faults' = Set(),
  }

  action attach: bool = all {
    not(viewer.isAttached),
    viewer' = { ...viewer, isAttached: true, asked: Set(), answered: Set(), typed: 0 },
    holder' = {
      ...holder,
      sent:
        if (GOES_ON_FROM_THE_NUMBER_OF_THE_VIEWER or viewer.number == NO_NUMBER) viewer.number
        else holder.sent,
      owesAScreen: true,
      owesTheList: true,
      screensOnTheirWay: 0,
      typed: 0,
    },
    toTheViewer' = [],
    toTheHolder' = [],
    faults' = faults,
  }

  action breakTheConnection: bool = all {
    viewer.isAttached,
    viewer' = { ...viewer, isAttached: false },
    holder' = {
      ...holder,
      owesAScreen: false,
      owesTheList: false,
      answersHeldForTheDisk: [],
      answers: [],
    },
    toTheViewer' = [],
    toTheHolder' = [],
    faults' = faults,
  }

  action changeARow(place: int): bool = {
    val number = holder.number + 1
    all {
      number <= MOST_CHANGES,
      holder' = {
        ...holder,
        rows: holder.rows.set(place, { text: number, change: number }),
        number: number,
        outputCame: true,
      },
      viewer' = viewer,
      toTheViewer' = toTheViewer,
      toTheHolder' = toTheHolder,
      faults' = faults,
    }
  }

  action send(message: FromHolder, after: Holder, more: Set[str]): bool = all {
    viewer.isAttached,
    toTheViewer' = toTheViewer.append(message),
    holder' = after,
    viewer' = viewer,
    toTheHolder' = toTheHolder,
    faults' = faults.union(more),
  }

  action sendAScreen: bool = {
    val whole = textsOf(holder.rows)
    val changed = PLACES.filter(place => holder.rows.get(place).change > holder.sent)
    all {
      aScreenMayBeBegun,
      send(
        Screen({
          number: holder.number,
          rows: changed.mapBy(place => whole.get(place)),
          whole: whole,
        }),
        {
          ...holder,
          sent: holder.number,
          owesAScreen: false,
          outputCame: false,
          screensOnTheirWay: holder.screensOnTheirWay + 1,
        },
        named("aScreenWasBegunWhileAnAnswerWaited", holder.answers != [])
      ),
    }
  }

  action sendTheList: bool = all {
    holder.owesTheList,
    send(Changed(holder.changes), { ...holder, owesTheList: false }, Set()),
  }

  action sendAnAnswer: bool = all {
    holder.answers != [],
    SENDS_A_CHANGE_BEFORE_ITS_ANSWER implies not(holder.owesTheList),
    send(Answered(holder.answers.head()), { ...holder, answers: holder.answers.tail() }, Set()),
  }

  action settleTheDisk: bool = all {
    holder.answersHeldForTheDisk != [],
    holder' = {
      ...holder,
      answersHeldForTheDisk: [],
      answers: holder.answers.concat(holder.answersHeldForTheDisk),
    },
    viewer' = viewer,
    toTheViewer' = toTheViewer,
    toTheHolder' = toTheHolder,
    faults' = faults,
  }

  action say(message: FromViewer, after: Viewer): bool = all {
    viewer.isAttached,
    toTheHolder' = toTheHolder.append(message),
    viewer' = after,
    holder' = holder,
    toTheViewer' = toTheViewer,
    faults' = faults,
  }

  action ask(isKeptOnDisk: bool): bool = {
    val request = viewer.requests + 1
    all {
      request <= MOST_REQUESTS,
      say(Asked({ number: request, isKeptOnDisk: isKeptOnDisk }), {
        ...viewer,
        requests: request,
        asked: viewer.asked.union(Set(request)),
      }),
    }
  }

  action typeAKey: bool = all {
    viewer.inputs < MOST_INPUTS,
    say(
      Typed(viewer.typed + 1),
      { ...viewer, inputs: viewer.inputs + 1, typed: viewer.typed + 1 }
    ),
  }

  pure def withTheRows(before: Viewer, rows: int -> int, number: int): Viewer = {
    ...before,
    number: number,
    rows: PLACES.mapBy(place =>
      if (place.in(rows.keys())) rows.get(place) else before.rows.get(place)
    ),
  }

  action arrive: bool = all {
    toTheViewer != [],
    toTheViewer' = toTheViewer.tail(),
    holder' = holder,
    match toTheViewer.head() {
      | Screen(screen) => {
          val after = withTheRows(viewer, screen.rows, screen.number)
          all {
            viewer' = after,
            toTheHolder' = toTheHolder.append(Taken),
            faults' = faults.union(
              named("aScreenGaveOtherRowsThanTheHolderHad", after.rows != screen.whole)
            ),
          }
        }
      | Changed(changes) => all {
          viewer' = { ...viewer, changes: changes },
          toTheHolder' = toTheHolder,
          faults' = faults,
        }
      | Answered(answer) => all {
          viewer' = { ...viewer, answered: viewer.answered.union(Set(answer.request)) },
          toTheHolder' = toTheHolder,
          faults' = faults
            .union(named(
              "anAnswerCameWithoutItsRequest",
              not(answer.request.in(viewer.asked)) or answer.request.in(viewer.answered)
            ))
            .union(named("anAnswerCameBeforeItsChange", viewer.changes < answer.changes)),
        }
    },
  }

  action takeUp: bool = all {
    toTheHolder != [],
    toTheHolder' = toTheHolder.tail(),
    viewer' = viewer,
    toTheViewer' = toTheViewer,
    match toTheHolder.head() {
      | Taken => all {
          holder' = {
            ...holder,
            screensOnTheirWay: holder.screensOnTheirWay - 1,
            outputCame: false,
          },
          faults' = faults,
        }
      | Asked(request) => {
          val changes = holder.changes + 1
          val answer = { request: request.number, changes: changes }
          val changed = { ...holder, changes: changes, owesTheList: true }
          all {
            holder' =
              if (request.isKeptOnDisk) {
                ...changed,
                answersHeldForTheDisk: holder.answersHeldForTheDisk.append(answer),
              } else { ...changed, answers: holder.answers.append(answer) },
            faults' = faults,
          }
        }
      | Typed(number) => all {
          holder' = { ...holder, typed: number },
          faults' = faults.union(named("anInputWasLostOrDoubled", number != holder.typed + 1)),
        }
    },
  }

  action step = any {
    breakTheConnection,
    stepOfAViewerThatStays,
  }

  action stepOfAViewerThatStays = any {
    attach,
    nondet place = PLACES.oneOf()
    changeARow(place),
    sendAScreen,
    sendTheList,
    sendAnAnswer,
    settleTheDisk,
    nondet isKeptOnDisk = Set(true, false).oneOf()
    ask(isKeptOnDisk),
    typeAKey,
    arrive,
    takeUp,
  }

  val atMostTwoScreensAreOnTheirWay: bool = holder.screensOnTheirWay <= MOST_ON_THEIR_WAY

  val everythingRests: bool = and {
    viewer.isAttached,
    toTheViewer == [],
    toTheHolder == [],
    nothingWaitsBeforeAScreen,
    holder.answersHeldForTheDisk == [],
    not(aScreenIsDue),
  }

  val noScreenWaitsForTheDisk: bool =
    (aScreenIsDue and nothingWaitsBeforeAScreen) implies aScreenMayBeBegun

  val viewerAtRestHasThePresentRows: bool =
    everythingRests implies viewer.rows == textsOf(holder.rows)

  val viewerAtRestHasEachAnswer: bool = everythingRests implies viewer.answered == viewer.asked

  val safe: bool = and {
    faults == Set(),
    atMostTwoScreensAreOnTheirWay,
    noScreenWaitsForTheDisk,
    viewerAtRestHasThePresentRows,
    viewerAtRestHasEachAnswer,
  }

  run firstScreenArrived =
    init.then(attach).then(sendTheList).then(arrive).then(sendAScreen).then(arrive).then(takeUp)

  run changeIsSent(place: int): bool = changeARow(place).then(sendAScreen)

  run twoScreensAreOnTheirWay =
    firstScreenArrived.then(changeIsSent(1)).then(changeIsSent(1))

  run theLastChangeComesWhileTwoScreensAreOnTheirWay =
    twoScreensAreOnTheirWay.then(changeARow(2))
      .then(arrive).then(arrive).then(takeUp).then(takeUp)

  run aScreenIsLostWithTheConnection =
    firstScreenArrived.then(changeIsSent(1)).then(breakTheConnection).then(attach)
      .then(sendTheList).then(arrive)

  run aRequestIsTakenUp = firstScreenArrived.then(ask(false)).then(takeUp)

  run anAnswerIsHeldForTheDisk =
    firstScreenArrived.then(ask(true)).then(takeUp).then(sendTheList).then(arrive)

  run aScreenIsDueWhileAnAnswerIsHeld = anAnswerIsHeldForTheDisk.then(changeARow(1))
}

module viewerAsDesigned {
  import viewerOfATerminal(
    SENDS_WITHOUT_NEW_OUTPUT = true,
    COUNTS_THE_SCREENS_ON_THEIR_WAY = true,
    GOES_ON_FROM_THE_NUMBER_OF_THE_VIEWER = true,
    SENDS_A_CHANGE_BEFORE_ITS_ANSWER = true,
    SENDS_ANSWERS_BEFORE_SCREENS = true,
    SENDS_SCREENS_WHILE_THE_DISK_IS_AWAITED = true
  ).*

  run viewerThatAttachesGetsThePresentRowsTest =
    init.then(changeARow(1)).then(attach).then(sendTheList).then(arrive)
      .then(sendAScreen).then(arrive).then(takeUp)
      .expect(everythingRests and viewer.rows == Map(1 -> 1, 2 -> 0) and safe)

  run thirdScreenWaitsForATakenTest =
    twoScreensAreOnTheirWay.then(changeARow(2)).then(sendAScreen.fail())

  run viewerThatFellBehindGetsThePresentRowsTest =
    theLastChangeComesWhileTwoScreensAreOnTheirWay
      .expect(not(everythingRests))
      .then(sendAScreen).then(arrive).then(takeUp)
      .expect(everythingRests and viewer.rows == Map(1 -> 2, 2 -> 3) and safe)

  run viewerThatComesBackGetsTheScreenThatWasLostTest =
    aScreenIsLostWithTheConnection.then(sendAScreen).then(arrive)
      .expect(viewer.rows == Map(1 -> 1, 2 -> 0) and safe)

  run viewerThatComesBackGetsAScreenWithoutARowTest =
    firstScreenArrived.then(breakTheConnection).then(attach).then(sendTheList).then(sendAScreen)
      .expect(match toTheViewer[1] {
        | Screen(screen) => screen.rows == Map()
        | Changed(_) => false
        | Answered(_) => false
      })

  run answerComesAfterItsChangeTest =
    aRequestIsTakenUp.then(sendTheList).then(sendAnAnswer).then(arrive).then(arrive)
      .expect(everythingRests and viewer.answered == Set(1) and viewer.changes == 1 and safe)

  run answerWaitsForItsChangeTest = aRequestIsTakenUp.then(sendAnAnswer.fail())

  run screenWaitsForAnAnswerTest =
    aRequestIsTakenUp.then(sendTheList).then(changeARow(1)).then(sendAScreen.fail())

  run answerThatIsHeldForTheDiskIsNotSentTest = anAnswerIsHeldForTheDisk.then(sendAnAnswer.fail())

  run screenGoesBeforeAnAnswerThatIsHeldTest =
    aScreenIsDueWhileAnAnswerIsHeld.then(sendAScreen).then(settleTheDisk).then(sendAnAnswer)
      .then(arrive).then(arrive).then(takeUp)
      .expect(everythingRests and viewer.answered == Set(1) and safe)

  run screenWaitsForAnAnswerOnceTheDiskSettledTest =
    aScreenIsDueWhileAnAnswerIsHeld.then(settleTheDisk).then(sendAScreen.fail())

  run keyReachesTheHolderTest =
    firstScreenArrived.then(typeAKey).then(takeUp).expect(holder.typed == 1 and safe)
}

module screensThatNeedNewOutput {
  import viewerOfATerminal(
    SENDS_WITHOUT_NEW_OUTPUT = false,
    COUNTS_THE_SCREENS_ON_THEIR_WAY = true,
    GOES_ON_FROM_THE_NUMBER_OF_THE_VIEWER = true,
    SENDS_A_CHANGE_BEFORE_ITS_ANSWER = true,
    SENDS_ANSWERS_BEFORE_SCREENS = true,
    SENDS_SCREENS_WHILE_THE_DISK_IS_AWAITED = true
  ).*

  run viewerRestsWithoutTheLastChangeTest =
    theLastChangeComesWhileTwoScreensAreOnTheirWay
      .expect(everythingRests and not(viewerAtRestHasThePresentRows) and not(safe))
}

module screensThatAreNotCounted {
  import viewerOfATerminal(
    SENDS_WITHOUT_NEW_OUTPUT = true,
    COUNTS_THE_SCREENS_ON_THEIR_WAY = false,
    GOES_ON_FROM_THE_NUMBER_OF_THE_VIEWER = true,
    SENDS_A_CHANGE_BEFORE_ITS_ANSWER = true,
    SENDS_ANSWERS_BEFORE_SCREENS = true,
    SENDS_SCREENS_WHILE_THE_DISK_IS_AWAITED = true
  ).*

  run threeScreensAreOnTheirWayTest =
    twoScreensAreOnTheirWay.then(changeIsSent(2))
      .expect(not(atMostTwoScreensAreOnTheirWay) and not(safe))
}

module returnThatForgetsTheNumberOfTheViewer {
  import viewerOfATerminal(
    SENDS_WITHOUT_NEW_OUTPUT = true,
    COUNTS_THE_SCREENS_ON_THEIR_WAY = true,
    GOES_ON_FROM_THE_NUMBER_OF_THE_VIEWER = false,
    SENDS_A_CHANGE_BEFORE_ITS_ANSWER = true,
    SENDS_ANSWERS_BEFORE_SCREENS = true,
    SENDS_SCREENS_WHILE_THE_DISK_IS_AWAITED = true
  ).*

  run screenThatWasLostIsMissedTest =
    aScreenIsLostWithTheConnection.then(sendAScreen).then(arrive)
      .expect(faults == Set("aScreenGaveOtherRowsThanTheHolderHad") and not(safe))
}

module answerThatOvertakesItsChange {
  import viewerOfATerminal(
    SENDS_WITHOUT_NEW_OUTPUT = true,
    COUNTS_THE_SCREENS_ON_THEIR_WAY = true,
    GOES_ON_FROM_THE_NUMBER_OF_THE_VIEWER = true,
    SENDS_A_CHANGE_BEFORE_ITS_ANSWER = false,
    SENDS_ANSWERS_BEFORE_SCREENS = true,
    SENDS_SCREENS_WHILE_THE_DISK_IS_AWAITED = true
  ).*

  run answerComesBeforeItsChangeTest =
    aRequestIsTakenUp.then(sendAnAnswer).then(arrive)
      .expect(faults == Set("anAnswerCameBeforeItsChange") and not(safe))
}

module screenThatOvertakesAnAnswer {
  import viewerOfATerminal(
    SENDS_WITHOUT_NEW_OUTPUT = true,
    COUNTS_THE_SCREENS_ON_THEIR_WAY = true,
    GOES_ON_FROM_THE_NUMBER_OF_THE_VIEWER = true,
    SENDS_A_CHANGE_BEFORE_ITS_ANSWER = true,
    SENDS_ANSWERS_BEFORE_SCREENS = false,
    SENDS_SCREENS_WHILE_THE_DISK_IS_AWAITED = true
  ).*

  run screenIsBegunWhileAnAnswerWaitsTest =
    aRequestIsTakenUp.then(changeARow(1)).then(sendAScreen)
      .expect(faults == Set("aScreenWasBegunWhileAnAnswerWaited") and not(safe))
}

module screensThatWaitForTheDisk {
  import viewerOfATerminal(
    SENDS_WITHOUT_NEW_OUTPUT = true,
    COUNTS_THE_SCREENS_ON_THEIR_WAY = true,
    GOES_ON_FROM_THE_NUMBER_OF_THE_VIEWER = true,
    SENDS_A_CHANGE_BEFORE_ITS_ANSWER = true,
    SENDS_ANSWERS_BEFORE_SCREENS = true,
    SENDS_SCREENS_WHILE_THE_DISK_IS_AWAITED = false
  ).*

  run screenIsHeldWithAnAnswerTest =
    aScreenIsDueWhileAnAnswerIsHeld.expect(not(noScreenWaitsForTheDisk) and not(safe))
}
