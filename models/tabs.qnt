module tabsOfAHolder {
  const ASKS_BEFORE_WORK_STOPS: bool
  const OPENS_ONE_FIRST_TAB: bool
  const TAKES_A_SESSION_FROM_THE_OTHER_TAB: bool
  const SAVES_BEFORE_THE_ANSWER: bool
  const JOINS_A_START_UNDER_WAY: bool
  const TELLS_ITS_STEPS: bool
  const PARTS: Set[str]
  const HIGHEST_NUMBER: int

  type Drawer = { life: str, isStarting: bool, isOpen: bool }
  type Tab = {
    number: int,
    condition: str,
    isStarting: bool,
    sessionToUse: str,
    session: str,
    status: str,
    wasSeen: bool,
    drawer: Drawer,
  }
  type Terminal = { tab: int, isDrawer: bool }
  type Saved = { tabs: List[{ number: int, session: str }], highest: int }
  type Holder = {
    isRunning: bool,
    tabs: List[Tab],
    openings: List[Tab],
    highest: int,
    living: Set[Terminal],
    ending: Set[Terminal],
    lookedAt: str -> int,
    saved: Saved,
    closing: Set[int],
    closed: Set[int],
  }
  type Outcome = { holder: Holder, result: str, starts: int, continues: str }
  type Act = {
    act: str,
    tab: int,
    isDrawer: bool,
    place: int,
    isSo: bool,
    commandRuns: bool,
    text: str,
    result: str,
    starts: int,
    continues: str,
  }

  pure val MOST_TABS: int = 3
  pure val VIEWERS: Set[str] = Set("first", "second")
  pure val SESSIONS: Set[str] = Set("s1", "s2")
  pure val NO_TAB: int = 0
  pure val NONE: str = "none"
  pure val NO_DRAWER: Drawer = { life: NONE, isStarting: false, isOpen: false }

  var holder: Holder
  var faults: Set[str]
  var last: Act

  pure def tabThatIsOff(number: int, session: str): Tab = {
    number: number,
    condition: "off",
    isStarting: false,
    sessionToUse: NONE,
    session: session,
    status: NONE,
    wasSeen: false,
    drawer: NO_DRAWER,
  }

  pure def numbersIn(tabs: List[Tab]): Set[int] =
    tabs.indices().map(index => tabs[index].number)

  pure def tabWith(tabs: List[Tab], number: int): Tab =
    tabs.foldl(tabThatIsOff(NO_TAB, NONE), (found, tab) =>
      if (tab.number == number) tab else found
    )

  pure def without(tabs: List[Tab], number: int): List[Tab] =
    tabs.select(tab => tab.number != number)

  pure def each(tabs: List[Tab], change: (Tab) => Tab): List[Tab] =
    tabs.foldl([], (changed, tab) => changed.append(change(tab)))

  pure def withTab(before: Holder, tab: Tab): Holder = {
    ...before,
    tabs: each(before.tabs, other => if (other.number == tab.number) tab else other),
  }

  pure def agentOf(number: int): Terminal = { tab: number, isDrawer: false }
  pure def drawerOf(number: int): Terminal = { tab: number, isDrawer: true }

  pure def programsOf(tab: Tab): Set[Terminal] = Set(
    { terminal: agentOf(tab.number), runs: tab.condition == "running" or tab.isStarting },
    { terminal: drawerOf(tab.number), runs: tab.drawer.life == "running" or tab.drawer.isStarting }
  ).filter(program => program.runs).map(program => program.terminal)

  pure def isShown(drawer: Drawer): bool = drawer.life.in(Set("running", "failed"))

  pure def isLookedAt(from: Holder, number: int): bool =
    VIEWERS.exists(viewer => from.lookedAt.get(viewer) == number)

  pure def recordsOf(from: Holder): Saved = {
    tabs: from.tabs.foldl([], (kept, tab) =>
      kept.append({ number: tab.number, session: tab.session })
    ),
    highest: from.highest,
  }

  pure def quiet(after: Holder, result: str): Outcome =
    { holder: after, result: result, starts: 0, continues: NONE }

  pure def wouldStopWork(tab: Tab, commandRuns: bool): bool = or {
    tab.condition == "running" and tab.status != "done",
    tab.drawer.life == "running" and commandRuns,
  }

  pure def withATabThatStarts(before: Holder): Outcome = {
    holder: {
      ...before,
      highest: before.highest + 1,
      openings: before.openings.append({
        ...tabThatIsOff(before.highest + 1, NONE),
        isStarting: true,
      }),
    },
    result: "waits",
    starts: 1,
    continues: NONE,
  }

  pure def afterAnOpening(before: Holder, onlyTheFirst: bool): Outcome =
    if (onlyTheFirst and OPENS_ONE_FIRST_TAB and before.tabs.length() > 0) quiet(before, "accepted")
    else if (onlyTheFirst and OPENS_ONE_FIRST_TAB and before.openings.length() > 0)
      quiet(before, "waits")
    else withATabThatStarts(before)

  pure def afterAClosing(before: Holder, tab: Tab): Outcome = {
    val number = Set(tab.number)
    quiet({
      ...before,
      tabs: without(before.tabs, tab.number),
      ending: before.ending.union(programsOf(tab)),
      closing: if (SAVES_BEFORE_THE_ANSWER) before.closing.union(number) else before.closing,
      closed: if (SAVES_BEFORE_THE_ANSWER) before.closed else before.closed.union(number),
    }, "accepted")
  }

  pure def afterAMove(before: Holder, tab: Tab, place: int): Outcome =
    if (place > before.tabs.length()) quiet(before, "no-such-place")
    else {
      val others = without(before.tabs, tab.number)
      quiet({
        ...before,
        tabs: others.slice(0, place - 1).append(tab)
          .concat(others.slice(place - 1, others.length())),
      }, "accepted")
    }

  pure def afterAStart(before: Holder, tab: Tab): Outcome =
    if (tab.condition == "running") quiet(before, "already-running")
    else if (tab.isStarting and JOINS_A_START_UNDER_WAY) quiet(before, "waits")
    else {
      holder: withTab(before, { ...tab, isStarting: true, sessionToUse: tab.session }),
      result: "waits",
      starts: 1,
      continues: tab.session,
    }

  pure def withAShellThatStarts(before: Holder, tab: Tab): Outcome = {
    holder: withTab(before, {
      ...tab,
      drawer: {
        life: if (tab.drawer.life == NONE) "notStarted" else tab.drawer.life,
        isStarting: true,
        isOpen: true,
      },
    }),
    result: "waits",
    starts: 1,
    continues: NONE,
  }

  pure def afterAStartOfTheShell(before: Holder, tab: Tab): Outcome =
    if (not(isShown(tab.drawer))) quiet(before, "terminal-unknown")
    else if (tab.drawer.life == "running") quiet(before, "already-running")
    else if (tab.drawer.isStarting) quiet(before, "waits")
    else withAShellThatStarts(before, tab)

  pure def afterAnOpeningOfTheDrawer(before: Holder, tab: Tab): Outcome =
    if (tab.drawer.isStarting) quiet(before, "waits")
    else if (isShown(tab.drawer))
      quiet(withTab(before, { ...tab, drawer: { ...tab.drawer, isOpen: true } }), "accepted")
    else withAShellThatStarts(before, tab)

  pure def afterAClosingOfTheDrawer(before: Holder, tab: Tab): Outcome =
    if (not(tab.drawer.isOpen and isShown(tab.drawer))) quiet(before, "accepted")
    else if (tab.drawer.life == "running")
      quiet(withTab(before, { ...tab, drawer: { ...tab.drawer, isOpen: false } }), "accepted")
    else quiet({
      ...withTab(before, { ...tab, drawer: NO_DRAWER }),
      ending: before.ending.union(
        if (tab.drawer.isStarting) Set(drawerOf(tab.number)) else Set()
      ),
    }, "accepted")

  pure def withASession(before: Holder, number: int, session: str): Holder = {
    ...before,
    tabs: each(before.tabs, tab =>
      if (tab.number == number) { ...tab, session: session }
      else if (TAKES_A_SESSION_FROM_THE_OTHER_TAB and tab.session == session)
        { ...tab, session: NONE }
      else tab
    ),
  }

  pure def asItRuns(tab: Tab): Tab = {
    ...tab,
    condition: "running",
    isStarting: false,
    session: if (tab.sessionToUse == tab.session) NONE else tab.session,
    sessionToUse: NONE,
    status: NONE,
    wasSeen: false,
  }

  pure def withTheAgentRunning(before: Holder, number: int): Holder = {
    val living = before.living.union(Set(agentOf(number)))
    if (number.in(numbersIn(before.openings))) {
      ...before,
      openings: without(before.openings, number),
      tabs: before.tabs.append(asItRuns(tabWith(before.openings, number))),
      living: living,
    }
    else { ...withTab(before, asItRuns(tabWith(before.tabs, number))), living: living }
  }

  pure def withTheShellRunning(before: Holder, number: int): Holder = {
    val tab = tabWith(before.tabs, number)
    {
      ...withTab(before, {
        ...tab,
        drawer: { ...tab.drawer, life: "running", isStarting: false },
      }),
      living: before.living.union(Set(drawerOf(number))),
    }
  }

  pure def withTheStartGivenUp(before: Holder, terminal: Terminal): Holder = {
    val tab = tabWith(before.tabs, terminal.tab)
    if (terminal.isDrawer) withTab(before, {
      ...tab,
      drawer: if (isShown(tab.drawer)) { ...tab.drawer, isStarting: false } else NO_DRAWER,
    })
    else if (terminal.tab.in(numbersIn(before.openings)))
      { ...before, openings: without(before.openings, terminal.tab) }
    else withTab(before, { ...tab, isStarting: false, sessionToUse: NONE })
  }

  pure def withTheAgentEnded(before: Holder, tab: Tab, wasLeft: bool): Holder = {
    ...withTab(before, {
      ...tab,
      condition: "ended",
      session: if (wasLeft) NONE else tab.session,
      status: if (tab.status == "done") tab.status else NONE,
    }),
    living: before.living.exclude(Set(agentOf(tab.number))),
  }

  pure def withTheShellEnded(before: Holder, tab: Tab, failedAtTheStart: bool): Holder = {
    ...withTab(before, {
      ...tab,
      drawer:
        if (failedAtTheStart and tab.drawer.isOpen) { ...tab.drawer, life: "failed" }
        else NO_DRAWER,
    }),
    living: before.living.exclude(Set(drawerOf(tab.number))),
  }

  pure def withWhatIsLookedAtSeen(before: Holder): Holder = {
    ...before,
    tabs: each(before.tabs, tab => {
      ...tab,
      wasSeen: tab.wasSeen or (tab.status == "done" and isLookedAt(before, tab.number)),
    }),
  }

  pure def withAStatus(before: Holder, tab: Tab, status: str): Holder =
    withWhatIsLookedAtSeen(withTab(before, {
      ...tab,
      status: status,
      wasSeen: tab.wasSeen and status == "done",
    }))

  pure def isRefused(result: str): bool = not(result.in(Set("accepted", "waits", NONE)))

  pure def named(name: str, happened: bool): Set[str] = if (happened) Set(name) else Set()

  pure val NO_ACT: Act = {
    act: "begin",
    tab: NO_TAB,
    isDrawer: false,
    place: 0,
    isSo: false,
    commandRuns: false,
    text: NONE,
    result: NONE,
    starts: 0,
    continues: NONE,
  }

  action init = all {
    holder' = {
      isRunning: true,
      tabs: [],
      openings: [],
      highest: 0,
      living: Set(),
      ending: Set(),
      lookedAt: VIEWERS.mapBy(_ => NO_TAB),
      saved: { tabs: [], highest: 0 },
      closing: Set(),
      closed: Set(),
    },
    faults' = Set(),
    last' = NO_ACT,
  }

  action become(act: Act, outcome: Outcome, more: Set[str]): bool = all {
    holder' = outcome.holder,
    faults' = faults.union(more).union(
      named("aRefusalChangedTheState", isRefused(outcome.result) and outcome.holder != holder)
    ),
    last' =
      if (TELLS_ITS_STEPS)
        { ...act, result: outcome.result, starts: outcome.starts, continues: outcome.continues }
      else NO_ACT,
  }

  action takePlace(act: Act, after: Holder): bool = all {
    holder.isRunning,
    become(act, quiet(after, NONE), Set()),
  }

  action ask(
    act: Act,
    outcomeFor: (Tab) => Outcome,
    faultsFor: (Tab, Outcome) => Set[str]
  ): bool = {
    val tab = tabWith(holder.tabs, act.tab)
    val outcome =
      if (tab.number == NO_TAB) quiet(holder, "no-such-tab") else outcomeFor(tab)
    all {
      holder.isRunning,
      become(act, outcome, faultsFor(tab, outcome)),
    }
  }

  action open(onlyTheFirst: bool): bool = {
    val outcome = afterAnOpening(holder, onlyTheFirst)
    all {
      holder.isRunning,
      holder.highest < HIGHEST_NUMBER,
      holder.tabs.length() + holder.openings.length() < MOST_TABS,
      become({ ...NO_ACT, act: "open", isSo: onlyTheFirst }, outcome, named(
        "aSecondFirstTabWasOpened",
        onlyTheFirst and outcome.starts > 0
          and holder.tabs.length() + holder.openings.length() > 0
      )),
    }
  }

  action close(number: int, isConfirmed: bool, commandRuns: bool): bool = ask(
    { ...NO_ACT, act: "close", tab: number, isSo: isConfirmed, commandRuns: commandRuns },
    tab =>
      if (ASKS_BEFORE_WORK_STOPS and not(isConfirmed) and wouldStopWork(tab, commandRuns))
        quiet(holder, "needs-confirmation")
      else afterAClosing(holder, tab),
    (tab, outcome) => named(
      "workWasStoppedWithoutAQuestion",
      not(isConfirmed) and wouldStopWork(tab, commandRuns) and outcome.result == "accepted"
    )
  )

  action move(number: int, place: int): bool = all {
    "moves".in(PARTS),
    ask(
      { ...NO_ACT, act: "move", tab: number, place: place },
      tab => afterAMove(holder, tab, place),
      (_tab, _outcome) => Set()
    ),
  }

  action start(number: int): bool = all {
    number.in(numbersIn(holder.tabs)),
    ask(
      { ...NO_ACT, act: "start", tab: number },
      tab => afterAStart(holder, tab),
      (tab, outcome) => named("aSecondStartBegan", tab.isStarting and outcome.starts > 0)
    ),
  }

  action startTheShell(number: int): bool = all {
    "drawers".in(PARTS),
    tabWith(holder.tabs, number).drawer.isStarting or isShown(tabWith(holder.tabs, number).drawer),
    ask(
      { ...NO_ACT, act: "start", tab: number, isDrawer: true },
      tab => afterAStartOfTheShell(holder, tab),
      (_tab, _outcome) => Set()
    ),
  }

  action openTheDrawer(number: int): bool = all {
    "drawers".in(PARTS),
    ask(
      { ...NO_ACT, act: "openTheDrawer", tab: number },
      tab => afterAnOpeningOfTheDrawer(holder, tab),
      (_tab, _outcome) => Set()
    ),
  }

  action closeTheDrawer(number: int): bool = all {
    "drawers".in(PARTS),
    ask(
      { ...NO_ACT, act: "closeTheDrawer", tab: number },
      tab => afterAClosingOfTheDrawer(holder, tab),
      (_tab, _outcome) => Set()
    ),
  }

  action reportTheSession(number: int, session: str): bool = all {
    "sessions".in(PARTS),
    tabWith(holder.tabs, number).condition == "running",
    ask(
      { ...NO_ACT, act: "reportTheSession", tab: number, text: session },
      _ => quiet(withASession(holder, number, session), "accepted"),
      (_tab, _outcome) => Set()
    ),
  }

  action beginAConversation(number: int): bool = all {
    "sessions".in(PARTS),
    tabWith(holder.tabs, number).condition == "running",
    ask(
      { ...NO_ACT, act: "beginAConversation", tab: number },
      _ => quiet(withASession(holder, number, NONE), "accepted"),
      (_tab, _outcome) => Set()
    ),
  }

  action reportWithAnotherSecret(session: str): bool = all {
    "sessions".in(PARTS),
    holder.isRunning,
    become(
      { ...NO_ACT, act: "reportWithAnotherSecret", text: session },
      quiet(holder, "session-refused"),
      Set()
    ),
  }

  pure def terminalsThatStart(from: Holder): Set[Terminal] =
    from.tabs.indices().map(index => from.tabs[index])
      .union(from.openings.indices().map(index => from.openings[index]))
      .map(tab => programsOf({
        ...tab,
        condition: "off",
        drawer: { ...tab.drawer, life: NONE },
      })).flatten()

  action succeed(terminal: Terminal): bool = all {
    terminal.in(terminalsThatStart(holder)),
    takePlace(
      { ...NO_ACT, act: "succeed", tab: terminal.tab, isDrawer: terminal.isDrawer },
      if (terminal.isDrawer) withTheShellRunning(holder, terminal.tab)
      else withTheAgentRunning(holder, terminal.tab)
    ),
  }

  action giveUp(terminal: Terminal): bool = all {
    terminal.in(terminalsThatStart(holder)),
    takePlace(
      { ...NO_ACT, act: "giveUp", tab: terminal.tab, isDrawer: terminal.isDrawer },
      withTheStartGivenUp(holder, terminal)
    ),
  }

  action endTheAgent(number: int, wasLeft: bool): bool = {
    val tab = tabWith(holder.tabs, number)
    all {
      tab.condition == "running",
      takePlace(
        { ...NO_ACT, act: "endTheAgent", tab: number, isSo: wasLeft },
        withTheAgentEnded(holder, tab, wasLeft)
      ),
    }
  }

  action endTheShell(number: int, failedAtTheStart: bool): bool = {
    val tab = tabWith(holder.tabs, number)
    all {
      tab.drawer.life == "running",
      takePlace(
        { ...NO_ACT, act: "endTheShell", tab: number, isSo: failedAtTheStart },
        withTheShellEnded(holder, tab, failedAtTheStart)
      ),
    }
  }

  action go(terminal: Terminal): bool = {
    val tab = tabWith(holder.tabs, terminal.tab)
    all {
      terminal.in(holder.ending),
      takePlace({ ...NO_ACT, act: "go", tab: terminal.tab, isDrawer: terminal.isDrawer }, {
        ...holder,
        ending: holder.ending.exclude(Set(terminal)),
        living: holder.living.exclude(Set(terminal).exclude(programsOf(tab))),
      }),
    }
  }

  action report(number: int, status: str): bool = {
    val tab = tabWith(holder.tabs, number)
    all {
      "statuses".in(PARTS),
      tab.condition == "running",
      takePlace(
        { ...NO_ACT, act: "report", tab: number, text: status },
        withAStatus(holder, tab, status)
      ),
    }
  }

  action look(viewer: str, number: int): bool = all {
    "looks".in(PARTS),
    takePlace(
      { ...NO_ACT, act: "look", tab: number, text: viewer },
      withWhatIsLookedAtSeen({ ...holder, lookedAt: holder.lookedAt.set(viewer, number) })
    ),
  }

  action save: bool = all {
    holder.saved != recordsOf(holder) or holder.closing != Set(),
    takePlace({ ...NO_ACT, act: "save" }, {
      ...holder,
      saved: recordsOf(holder),
      closing: Set(),
      closed: holder.closed.union(holder.closing),
    }),
  }

  action endTheHolder: bool = takePlace({ ...NO_ACT, act: "endTheHolder" }, {
    ...holder,
    isRunning: false,
    tabs: [],
    openings: [],
    ending: Set(),
    closing: Set(),
    lookedAt: VIEWERS.mapBy(_ => NO_TAB),
  })

  action startTheHolder: bool = {
    val after = {
      ...holder,
      isRunning: true,
      living: Set(),
      highest: holder.saved.highest,
      tabs: holder.saved.tabs.foldl([], (tabs, kept) =>
        tabs.append(tabThatIsOff(kept.number, kept.session))
      ),
    }
    all {
      not(holder.isRunning),
      become({ ...NO_ACT, act: "startTheHolder" }, quiet(after, NONE), named(
        "aTabWasOnAtTheStartOfTheHolder",
        after.living != Set() or after.tabs.indices().exists(index =>
          after.tabs[index].condition != "off" or after.tabs[index].drawer != NO_DRAWER
        )
      )),
    }
  }

  action step = {
    nondet number = numbersIn(holder.tabs).union(Set(NO_TAB)).oneOf()
    nondet isSo = Set(true, false).oneOf()
    any {
      open(isSo),
      nondet commandRuns = Set(true, false).oneOf()
      close(number, isSo, commandRuns),
      nondet place = 1.to(MOST_TABS + 1).oneOf()
      move(number, place),
      start(number),
      startTheShell(number),
      openTheDrawer(number),
      closeTheDrawer(number),
      nondet session = SESSIONS.oneOf()
      reportTheSession(number, session),
      beginAConversation(number),
      nondet session = SESSIONS.oneOf()
      reportWithAnotherSecret(session),
      nondet terminal = terminalsThatStart(holder).oneOf()
      succeed(terminal),
      nondet terminal = terminalsThatStart(holder).oneOf()
      giveUp(terminal),
      endTheAgent(number, isSo),
      endTheShell(number, isSo),
      nondet terminal = holder.ending.oneOf()
      go(terminal),
      nondet status = Set("working", "done").oneOf()
      report(number, status),
      nondet viewer = VIEWERS.oneOf()
      look(viewer, number),
      save,
      endTheHolder,
      startTheHolder,
    }
  }

  action stepOfTheDrawers = {
    nondet number = numbersIn(holder.tabs).union(Set(NO_TAB)).oneOf()
    nondet isSo = Set(true, false).oneOf()
    any {
      open(isSo),
      startTheShell(number),
      openTheDrawer(number),
      closeTheDrawer(number),
      nondet terminal = terminalsThatStart(holder).oneOf()
      succeed(terminal),
      nondet terminal = terminalsThatStart(holder).oneOf()
      giveUp(terminal),
      endTheShell(number, isSo),
    }
  }

  val everyTab: Set[Tab] = holder.tabs.indices().map(index => holder.tabs[index])

  val eachTabHasItsOwnTerminals: bool = and {
    everyTab.size() == holder.tabs.length(),
    numbersIn(holder.tabs).size() == holder.tabs.length(),
    numbersIn(holder.openings).intersect(numbersIn(holder.tabs)) == Set(),
  }

  val noProgramLivesWithoutATab: bool = holder.isRunning implies holder.living.forall(terminal =>
    terminal.in(holder.ending) or terminal.in(programsOf(tabWith(holder.tabs, terminal.tab)))
  )

  val conditionIsThatOfTheProgram: bool = everyTab.forall(tab =>
    (tab.condition == "running") == agentOf(tab.number).in(holder.living)
  )

  val openDrawerHasAShell: bool = everyTab.forall(tab =>
    tab.drawer.isOpen implies or {
      tab.drawer.isStarting,
      tab.drawer.life == "failed",
      tab.drawer.life == "running" and drawerOf(tab.number).in(holder.living),
    }
  )

  val sessionIsOfOneTab: bool = SESSIONS.forall(session =>
    everyTab.filter(tab => tab.session == session).size() <= 1
  )

  val closedTabIsGone: bool = holder.closed.intersect(numbersIn(holder.tabs)) == Set()

  val safe: bool = and {
    faults == Set(),
    eachTabHasItsOwnTerminals,
    noProgramLivesWithoutATab,
    conditionIsThatOfTheProgram,
    openDrawerHasAShell,
    sessionIsOfOneTab,
    closedTabIsGone,
  }

  run oneTabRuns = init.then(open(false)).then(succeed(agentOf(1)))

  run twoTabsRun = oneTabRuns.then(open(false)).then(succeed(agentOf(2)))

  run oneDrawerRuns = oneTabRuns.then(openTheDrawer(1)).then(succeed(drawerOf(1)))

  run oneTabIsOff = oneTabRuns.then(save).then(endTheHolder).then(startTheHolder)

  run twoViewersAskForTheFirstTab = init.then(open(true)).then(open(true))

  run theSecondTabTakesTheSessionOfTheFirst =
    twoTabsRun.then(reportTheSession(1, "s1")).then(reportTheSession(2, "s1"))

  run aClosedTabMeetsTheEndOfTheHolder =
    oneTabRuns.then(save).then(close(1, true, false)).then(endTheHolder).then(startTheHolder)

  def tabNumbered(number: int): Tab = tabWith(holder.tabs, number)
}

module tabsAsBuilt {
  import tabsOfAHolder(
    ASKS_BEFORE_WORK_STOPS = true,
    OPENS_ONE_FIRST_TAB = true,
    TAKES_A_SESSION_FROM_THE_OTHER_TAB = true,
    SAVES_BEFORE_THE_ANSWER = true,
    JOINS_A_START_UNDER_WAY = true,
    TELLS_ITS_STEPS = true,
    PARTS = Set("drawers", "sessions", "looks", "moves", "statuses"),
    HIGHEST_NUMBER = 1000
  ).*

  run newTabIsInTheListOnceItRunsTest =
    init.then(open(false))
      .expect(holder.tabs == [] and safe)
      .then(succeed(agentOf(1)))
      .expect(numbersIn(holder.tabs) == Set(1) and tabNumbered(1).condition == "running" and safe)

  run openingThatFailsLeavesNoTabTest =
    init.then(open(false)).then(giveUp(agentOf(1)))
      .expect(holder.tabs == [] and holder.openings == [] and safe)

  run twoViewersGetOneFirstTabTest =
    twoViewersAskForTheFirstTab
      .expect(last.starts == 0 and holder.openings.length() == 1 and safe)
      .then(succeed(agentOf(1))).then(open(true))
      .expect(last.result == "accepted" and holder.tabs.length() == 1 and safe)

  run movedTabTakesThePlaceTest =
    twoTabsRun.then(move(2, 1))
      .expect(holder.tabs[0].number == 2 and holder.tabs[1].number == 1 and safe)

  run placeBehindTheLastIsRefusedTest =
    twoTabsRun.then(move(1, 3)).expect(last.result == "no-such-place" and safe)

  run requestForATabThatIsGoneIsRefusedTest =
    oneTabRuns.then(close(NO_TAB, true, false)).expect(last.result == "no-such-tab" and safe)

  run closingEndsBothProgramsTest =
    oneDrawerRuns.then(close(1, true, false))
      .expect(holder.tabs == [] and holder.ending == Set(agentOf(1), drawerOf(1)) and safe)
      .then(go(agentOf(1))).then(go(drawerOf(1)))
      .expect(holder.living == Set() and safe)

  run agentWithoutAStatusIsNotEndedWithoutAQuestionTest =
    oneTabRuns.then(close(1, false, false)).expect(last.result == "needs-confirmation" and safe)

  run agentThatWorksIsNotEndedWithoutAQuestionTest =
    oneTabRuns.then(report(1, "working")).then(close(1, false, false))
      .expect(last.result == "needs-confirmation" and safe)

  run agentThatIsDoneClosesWithoutAQuestionTest =
    oneTabRuns.then(report(1, "done")).then(close(1, false, false))
      .expect(last.result == "accepted" and safe)

  run commandInTheDrawerIsNotEndedWithoutAQuestionTest =
    oneDrawerRuns.then(report(1, "done")).then(close(1, false, true))
      .expect(last.result == "needs-confirmation" and safe)

  run endedAgentLeavesItsTabTest =
    oneTabRuns.then(endTheAgent(1, true))
      .expect(tabNumbered(1).condition == "ended" and holder.living == Set() and safe)

  run twoRequestsStartOneAgentTest =
    oneTabIsOff.then(start(1)).expect(last.starts == 1).then(start(1))
      .expect(last.starts == 0 and safe)

  run agentThatRunsIsNotStartedAgainTest =
    oneTabRuns.then(start(1)).expect(last.result == "already-running" and safe)

  run startThatFailsLeavesTheTabAsItWasTest =
    oneTabIsOff.then(start(1)).then(giveUp(agentOf(1)))
      .expect(tabNumbered(1).condition == "off" and not(tabNumbered(1).isStarting) and safe)

  run closedDrawerKeepsItsShellTest =
    oneDrawerRuns.then(closeTheDrawer(1))
      .expect(tabNumbered(1).drawer == { life: "running", isStarting: false, isOpen: false })
      .then(openTheDrawer(1))
      .expect(last.starts == 0 and tabNumbered(1).drawer.isOpen and safe)

  run drawerWhoseShellCannotStartStaysClosedTest =
    oneTabRuns.then(openTheDrawer(1)).then(giveUp(drawerOf(1)))
      .expect(tabNumbered(1).drawer == NO_DRAWER and safe)

  run drawerClosesWhenItsShellEndsTest =
    oneDrawerRuns.then(endTheShell(1, false)).expect(tabNumbered(1).drawer == NO_DRAWER and safe)

  run drawerStaysOpenWhenItsShellFailsAtTheStartTest =
    oneDrawerRuns.then(endTheShell(1, true))
      .expect(tabNumbered(1).drawer.life == "failed" and tabNumbered(1).drawer.isOpen and safe)
      .then(startTheShell(1)).then(succeed(drawerOf(1)))
      .expect(tabNumbered(1).drawer.life == "running" and safe)

  run drawerThatFailedIsGoneAfterItIsClosedTest =
    oneDrawerRuns.then(endTheShell(1, true)).then(closeTheDrawer(1))
      .expect(tabNumbered(1).drawer == NO_DRAWER and safe)

  run sessionGoesToTheTabThatReportedItLastTest =
    theSecondTabTakesTheSessionOfTheFirst
      .expect(tabNumbered(1).session == NONE and tabNumbered(2).session == "s1" and safe)

  run reportWithAnotherSecretIsRefusedTest =
    oneTabRuns.then(reportWithAnotherSecret("s1"))
      .expect(last.result == "session-refused" and tabNumbered(1).session == NONE and safe)

  run sessionIsUsedForOneStartTest =
    oneTabRuns.then(reportTheSession(1, "s1")).then(endTheAgent(1, false)).then(start(1))
      .expect(last.continues == "s1" and tabNumbered(1).session == "s1")
      .then(succeed(agentOf(1)))
      .expect(tabNumbered(1).session == NONE and safe)

  run conversationThatHoldsNothingIsNotContinuedTest =
    oneTabRuns.then(reportTheSession(1, "s1")).then(beginAConversation(1))
      .then(endTheAgent(1, false)).then(start(1))
      .expect(last.continues == NONE and safe)

  run agentThatThePersonLeftIsNotContinuedTest =
    oneTabRuns.then(reportTheSession(1, "s1")).then(endTheAgent(1, true)).then(start(1))
      .expect(last.continues == NONE and safe)

  run doneThatIsLookedAtIsSeenTest =
    oneTabRuns.then(report(1, "done"))
      .expect(not(tabNumbered(1).wasSeen))
      .then(look("first", 1))
      .expect(tabNumbered(1).wasSeen)
      .then(report(1, "done"))
      .expect(tabNumbered(1).wasSeen and safe)

  run doneAfterOtherWorkIsNewTest =
    oneTabRuns.then(report(1, "done")).then(look("first", 1)).then(look("first", NO_TAB))
      .then(report(1, "working")).then(report(1, "done"))
      .expect(not(tabNumbered(1).wasSeen) and safe)

  run closedTabThatWasSavedIsInNoLaterHolderTest =
    oneTabRuns.then(save).then(close(1, true, false)).then(save)
      .expect(holder.closed == Set(1))
      .then(endTheHolder).then(startTheHolder)
      .expect(holder.tabs == [] and safe)

  run closingThatWasNotSavedWasNotAnsweredTest =
    aClosedTabMeetsTheEndOfTheHolder
      .expect(holder.closed == Set() and numbersIn(holder.tabs) == Set(1) and safe)

  run tabsComeBackInTheirOrderAndAreOffTest =
    twoTabsRun.then(reportTheSession(1, "s1")).then(move(2, 1)).then(openTheDrawer(1))
      .then(succeed(drawerOf(1))).then(save).then(endTheHolder).then(startTheHolder)
      .expect(holder.tabs == [tabThatIsOff(2, NONE), tabThatIsOff(1, "s1")] and safe)

  run tabIsOpenedClosedEndedAndRestoredTest =
    twoTabsRun.then(close(1, true, false)).then(go(agentOf(1))).then(endTheAgent(2, false))
      .then(save).then(endTheHolder).then(startTheHolder).then(start(2)).then(succeed(agentOf(2)))
      .then(open(false)).then(succeed(agentOf(3)))
      .expect(numbersIn(holder.tabs) == Set(2, 3) and holder.living.size() == 2 and safe)
}

module tabsWithDrawers {
  import tabsOfAHolder(
    ASKS_BEFORE_WORK_STOPS = true,
    OPENS_ONE_FIRST_TAB = true,
    TAKES_A_SESSION_FROM_THE_OTHER_TAB = true,
    SAVES_BEFORE_THE_ANSWER = true,
    JOINS_A_START_UNDER_WAY = true,
    TELLS_ITS_STEPS = false,
    PARTS = Set("drawers", "statuses"),
    HIGHEST_NUMBER = 3
  ).*
}

module tabsWithSessions {
  import tabsOfAHolder(
    ASKS_BEFORE_WORK_STOPS = true,
    OPENS_ONE_FIRST_TAB = true,
    TAKES_A_SESSION_FROM_THE_OTHER_TAB = true,
    SAVES_BEFORE_THE_ANSWER = true,
    JOINS_A_START_UNDER_WAY = true,
    TELLS_ITS_STEPS = false,
    PARTS = Set("sessions", "moves"),
    HIGHEST_NUMBER = 3
  ).*
}

module tabsThatAreLookedAt {
  import tabsOfAHolder(
    ASKS_BEFORE_WORK_STOPS = true,
    OPENS_ONE_FIRST_TAB = true,
    TAKES_A_SESSION_FROM_THE_OTHER_TAB = true,
    SAVES_BEFORE_THE_ANSWER = true,
    JOINS_A_START_UNDER_WAY = true,
    TELLS_ITS_STEPS = false,
    PARTS = Set("looks", "statuses"),
    HIGHEST_NUMBER = 3
  ).*
}

module closingThatDoesNotAsk {
  import tabsOfAHolder(
    ASKS_BEFORE_WORK_STOPS = false,
    OPENS_ONE_FIRST_TAB = true,
    TAKES_A_SESSION_FROM_THE_OTHER_TAB = true,
    SAVES_BEFORE_THE_ANSWER = true,
    JOINS_A_START_UNDER_WAY = true,
    TELLS_ITS_STEPS = true,
    PARTS = Set("statuses"),
    HIGHEST_NUMBER = 3
  ).*

  run agentThatWorksIsEndedWithoutAQuestionTest =
    oneTabRuns.then(report(1, "working")).then(close(1, false, false))
      .expect(faults == Set("workWasStoppedWithoutAQuestion") and not(safe))
}

module firstTabThatIsNotLookedFor {
  import tabsOfAHolder(
    ASKS_BEFORE_WORK_STOPS = true,
    OPENS_ONE_FIRST_TAB = false,
    TAKES_A_SESSION_FROM_THE_OTHER_TAB = true,
    SAVES_BEFORE_THE_ANSWER = true,
    JOINS_A_START_UNDER_WAY = true,
    TELLS_ITS_STEPS = true,
    PARTS = Set("statuses"),
    HIGHEST_NUMBER = 3
  ).*

  run twoViewersGetTwoFirstTabsTest =
    twoViewersAskForTheFirstTab
      .expect(faults == Set("aSecondFirstTabWasOpened") and not(safe))
}

module sessionThatTwoTabsKeep {
  import tabsOfAHolder(
    ASKS_BEFORE_WORK_STOPS = true,
    OPENS_ONE_FIRST_TAB = true,
    TAKES_A_SESSION_FROM_THE_OTHER_TAB = false,
    SAVES_BEFORE_THE_ANSWER = true,
    JOINS_A_START_UNDER_WAY = true,
    TELLS_ITS_STEPS = true,
    PARTS = Set("sessions"),
    HIGHEST_NUMBER = 3
  ).*

  run twoTabsHaveOneSessionTest =
    theSecondTabTakesTheSessionOfTheFirst.expect(not(sessionIsOfOneTab) and not(safe))
}

module answerBeforeTheSaving {
  import tabsOfAHolder(
    ASKS_BEFORE_WORK_STOPS = true,
    OPENS_ONE_FIRST_TAB = true,
    TAKES_A_SESSION_FROM_THE_OTHER_TAB = true,
    SAVES_BEFORE_THE_ANSWER = false,
    JOINS_A_START_UNDER_WAY = true,
    TELLS_ITS_STEPS = true,
    PARTS = Set("statuses"),
    HIGHEST_NUMBER = 3
  ).*

  run closedTabIsBackAfterTheEndOfTheHolderTest =
    aClosedTabMeetsTheEndOfTheHolder.expect(not(closedTabIsGone) and not(safe))
}

module startThatIsBegunTwice {
  import tabsOfAHolder(
    ASKS_BEFORE_WORK_STOPS = true,
    OPENS_ONE_FIRST_TAB = true,
    TAKES_A_SESSION_FROM_THE_OTHER_TAB = true,
    SAVES_BEFORE_THE_ANSWER = true,
    JOINS_A_START_UNDER_WAY = false,
    TELLS_ITS_STEPS = true,
    PARTS = Set("statuses"),
    HIGHEST_NUMBER = 3
  ).*

  run twoRequestsStartTwoAgentsTest =
    oneTabIsOff.then(start(1)).then(start(1))
      .expect(faults == Set("aSecondStartBegan") and not(safe))
}
