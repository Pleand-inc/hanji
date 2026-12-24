module pairingOfTwoDevices {
  const CHECKS_THE_PROOF: bool
  const GIVES_A_CODE_UP_AFTER_ONE_PROOF: bool
  const ENDS_A_CODE_BY_TIME: bool
  const INTRODUCES_ITSELF_AFTER_THE_PROOF: bool
  const TAKES_ONLY_WHAT_THE_OTHER_END_SEALED: bool
  const GIVES_THE_RECORD_AFTER_THE_APPROVAL: bool
  const KEEPS_ITS_GROUP: bool
  const MAY_GUESS_RIGHT: bool
  const MOST_CODES: int
  const MOST_ENTRIES: int

  type End = { name: str, entry: int }
  type Message = { from: End, to: End, kind: str, code: int, isWhole: bool }
  type Approving = {
    step: str,
    entry: int,
    age: int,
    other: End,
    codeOfTheOther: int,
    proofs: int,
    approved: Set[str],
  }
  type Joining = { step: str, entry: int, code: int, other: End, codeOfTheOther: int, group: str }
  type Line = { toTheApproving: List[Message], toTheNew: List[Message] }
  type World = {
    approving: Approving,
    joining: Joining,
    line: Line,
    hasGuessed: bool,
    wasGuessRight: bool,
    faults: Set[str],
  }
  type Act = { act: str, kind: str, isToTheNew: bool }

  pure val HALVES_OF_FIVE_MINUTES: int = 2
  pure val NO_CODE: int = 0
  pure val NOBODY: End = { name: "nobody", entry: 0 }
  pure val STRANGER: End = { name: "stranger", entry: 0 }
  pure val KINDS: Set[str] = Set("exchange", "handshake", "introduction", "record", "joined")
  pure val STEPS_BEFORE_THE_PROOF: Set[str] = Set("exchanging", "confirming")
  pure val STEPS_WITH_A_LIMIT: Set[str] =
    Set("shown", "exchanging", "confirming", "takingTheCard", "asking")
  pure val NO_ACT: Act = { act: "begin", kind: "", isToTheNew: false }

  var world: World
  var last: Act

  pure def named(name: str, happened: bool): Set[str] = if (happened) Set(name) else Set()

  pure def approvingEnd(now: World): End = { name: "approving", entry: now.approving.entry }
  pure def newEnd(now: World): End = { name: "new", entry: now.joining.entry }

  pure def isAnEnd(step: str): bool = step.in(Set("none", "over"))

  pure def withAMessageToTheNew(before: World, kind: str): World = {
    ...before,
    line: {
      ...before.line,
      toTheNew: before.line.toTheNew.append({
        from: approvingEnd(before),
        to: before.approving.other,
        kind: kind,
        code: before.approving.entry,
        isWhole: true,
      }),
    },
  }

  pure def withAMessageToTheApproving(before: World, kind: str): World = {
    ...before,
    line: {
      ...before.line,
      toTheApproving: before.line.toTheApproving.append({
        from: newEnd(before),
        to: before.joining.other,
        kind: kind,
        code: before.joining.code,
        isWhole: true,
      }),
    },
  }

  pure def withTheApprovingAt(before: World, step: str): World =
    { ...before, approving: { ...before.approving, step: step } }

  pure def withTheNewAt(before: World, step: str): World =
    { ...before, joining: { ...before.joining, step: step } }

  pure def kindOfAnEndAt(step: str): str =
    if (step.in(STEPS_BEFORE_THE_PROOF)) "ended" else "sealedEnd"

  pure def withTheApprovingEnded(before: World, isTold: bool): World = {
    val kind = kindOfAnEndAt(before.approving.step)
    withTheApprovingAt(if (isTold) withAMessageToTheNew(before, kind) else before, "over")
  }

  pure def withTheNewEnded(before: World, isTold: bool): World = {
    val kind = kindOfAnEndAt(before.joining.step)
    withTheNewAt(if (isTold) withAMessageToTheApproving(before, kind) else before, "over")
  }

  pure def comesFromTheOtherEnd(message: Message, own: End, other: End): bool = and {
    message.isWhole,
    message.from == other,
    message.to == own,
  }

  pure def withTheRecordGiven(before: World): World = withAMessageToTheNew(before, "record")

  pure def withAProofAtTheApproving(before: World, message: Message): World = {
    val approving = before.approving
    val holds = comesFromTheOtherEnd(message, approvingEnd(before), approving.other)
      and approving.codeOfTheOther == approving.entry
      and message.kind == "handshake"
    val tried = { ...before, approving: { ...approving, proofs: approving.proofs + 1 } }
    if (holds or (not(CHECKS_THE_PROOF) and message.kind == "handshake"))
      withTheApprovingAt(withAMessageToTheNew(tried, "handshake"), "takingTheCard")
    else if (GIVES_A_CODE_UP_AFTER_ONE_PROOF) withTheApprovingEnded(tried, true)
    else withTheApprovingAt(tried, "shown")
  }

  pure def withACard(before: World, message: Message): World = {
    val approving = before.approving
    val isSealed = comesFromTheOtherEnd(message, approvingEnd(before), approving.other)
    val asked = withTheApprovingAt(
      { ...before, approving: { ...approving, step: "asking", other: message.from } },
      "asking"
    )
    if (message.kind != "introduction"
      or (TAKES_ONLY_WHAT_THE_OTHER_END_SEALED and not(isSealed)))
      withTheApprovingEnded(before, false)
    else if (GIVES_THE_RECORD_AFTER_THE_APPROVAL) asked
    else withTheRecordGiven(asked)
  }

  pure def withAMessageAtTheApproving(before: World, message: Message): World = {
    val approving = before.approving
    if (isAnEnd(approving.step) or approving.step == "shown") before
    else if (approving.step == "exchanging")
      if (message.kind == "exchange" and message.isWhole) {
        ...before,
        approving: {
          ...approving,
          step: "confirming",
          other: message.from,
          codeOfTheOther: message.code,
        },
      }
      else withTheApprovingEnded(before, true)
    else if (approving.step == "confirming") withAProofAtTheApproving(before, message)
    else if (approving.step == "takingTheCard") withACard(before, message)
    else withTheApprovingEnded(before, false)
  }

  pure def withAProofAtTheNew(before: World, message: Message): World = {
    val joining = before.joining
    val holds = comesFromTheOtherEnd(message, newEnd(before), joining.other)
      and joining.codeOfTheOther == joining.code
      and message.kind == "handshake"
    if (not(holds)) withTheNewEnded(before, true)
    else if (INTRODUCES_ITSELF_AFTER_THE_PROOF)
      withTheNewAt(withAMessageToTheApproving(before, "introduction"), "waitingForTheRecord")
    else withTheNewAt(before, "waitingForTheRecord")
  }

  pure def withAnExchangeAtTheNew(before: World, message: Message): World = {
    val met = {
      ...before,
      joining: {
        ...before.joining,
        step: "confirming",
        other: message.from,
        codeOfTheOther: message.code,
      },
    }
    if (message.kind != "exchange" or not(message.isWhole)) withTheNewEnded(before, true)
    else {
      val proven = withAMessageToTheApproving(met, "handshake")
      if (INTRODUCES_ITSELF_AFTER_THE_PROOF) proven
      else {
        val introduced = withAMessageToTheApproving(proven, "introduction")
        { ...introduced, faults: introduced.faults.union(Set("aNameLeftBeforeTheProof")) }
      }
    }
  }

  pure def withAMessageAtTheNew(before: World, message: Message): World = {
    val joining = before.joining
    if (isAnEnd(joining.step)) before
    else if (message.kind == "ended" and message.isWhole
      and joining.step.in(STEPS_BEFORE_THE_PROOF))
      withTheNewEnded(before, false)
    else if (joining.step == "exchanging") withAnExchangeAtTheNew(before, message)
    else if (joining.step == "confirming") withAProofAtTheNew(before, message)
    else if (joining.step == "waitingForTheRecord" and message.kind == "record"
      and comesFromTheOtherEnd(message, newEnd(before), joining.other))
      withTheNewAt(before, "asking")
    else withTheNewEnded(before, false)
  }

  pure def isAuthentic(before: World, message: Message, isToTheNew: bool): bool =
    if (isToTheNew)
      comesFromTheOtherEnd(message, newEnd(before), before.joining.other)
        and before.joining.codeOfTheOther == before.joining.code
    else
      comesFromTheOtherEnd(message, approvingEnd(before), before.approving.other)
        and before.approving.codeOfTheOther == before.approving.entry

  pure def withAMessageAt(before: World, message: Message, isToTheNew: bool): World = {
    val after =
      if (isToTheNew) withAMessageAtTheNew(before, message)
      else withAMessageAtTheApproving(before, message)
    val steps =
      if (isToTheNew) (before.joining.step, after.joining.step)
      else (before.approving.step, after.approving.step)
    val isActedOn = and {
      steps._1 != steps._2,
      steps._2 != "over",
      steps._1 != "exchanging",
      not(isAuthentic(before, message, isToTheNew)),
    }
    {
      ...after,
      faults: after.faults.union(named("aMessageOfNeitherEndWasActedOn", isActedOn)),
    }
  }

  action become(act: Act, after: World): bool = all {
    world' = after,
    last' = act,
  }

  action init = all {
    world' = {
      approving: {
        step: "none",
        entry: NO_CODE,
        age: 0,
        other: NOBODY,
        codeOfTheOther: NO_CODE,
        proofs: 0,
        approved: Set(),
      },
      joining: {
        step: "none",
        entry: 0,
        code: NO_CODE,
        other: NOBODY,
        codeOfTheOther: NO_CODE,
        group: "none",
      },
      line: { toTheApproving: [], toTheNew: [] },
      hasGuessed: false,
      wasGuessRight: false,
      faults: Set(),
    },
    last' = NO_ACT,
  }

  action showACode: bool = all {
    isAnEnd(world.approving.step),
    world.approving.entry < MOST_CODES,
    become({ ...NO_ACT, act: "showACode" }, {
      ...world,
      approving: {
        ...world.approving,
        step: "shown",
        entry: world.approving.entry + 1,
        age: 0,
        other: NOBODY,
        codeOfTheOther: NO_CODE,
        proofs: 0,
      },
    }),
  }

  action typeTheCode: bool = all {
    isAnEnd(world.joining.step),
    world.approving.entry != NO_CODE,
    world.joining.entry < MOST_ENTRIES,
    become({ ...NO_ACT, act: "typeTheCode" }, withAMessageToTheApproving({
      ...world,
      joining: {
        ...world.joining,
        step: "exchanging",
        entry: world.joining.entry + 1,
        code: world.approving.entry,
        other: NOBODY,
        codeOfTheOther: NO_CODE,
      },
    }, "exchange")),
  }

  action enterTheRoom: bool = become(
    { ...NO_ACT, act: "enterTheRoom" },
    if (world.approving.step != "shown") world
    else withTheApprovingAt(withAMessageToTheNew(world, "exchange"), "exchanging")
  )

  pure def withoutTheFirst(before: World, isToTheNew: bool): World = {
    val line = before.line
    {
      ...before,
      line:
        if (isToTheNew) { ...line, toTheNew: line.toTheNew.tail() }
        else { ...line, toTheApproving: line.toTheApproving.tail() },
    }
  }

  action pass(isToTheNew: bool, isChanged: bool): bool = {
    val messages = if (isToTheNew) world.line.toTheNew else world.line.toTheApproving
    all {
      messages != [],
      become(
        { ...NO_ACT, act: if (isChanged) "change" else "pass", isToTheNew: isToTheNew },
        withAMessageAt(
          withoutTheFirst(world, isToTheNew),
          { ...messages.head(), isWhole: not(isChanged) },
          isToTheNew
        )
      ),
    }
  }

  action holdBack(isToTheNew: bool): bool = all {
    (if (isToTheNew) world.line.toTheNew else world.line.toTheApproving) != [],
    become(
      { ...NO_ACT, act: "holdBack", isToTheNew: isToTheNew },
      withoutTheFirst(world, isToTheNew)
    ),
  }

  action makeUp(kind: str, isToTheNew: bool, isRight: bool): bool = {
    val code =
      if (not(isRight)) NO_CODE
      else if (isToTheNew) world.joining.code
      else world.approving.entry
    val message = {
      from: STRANGER,
      to: if (isToTheNew) newEnd(world) else approvingEnd(world),
      kind: kind,
      code: code,
      isWhole: true,
    }
    val isAGuess = kind == "exchange"
    all {
      isRight implies MAY_GUESS_RIGHT and isAGuess and not(world.hasGuessed),
      become({ ...NO_ACT, act: "makeUp", kind: kind, isToTheNew: isToTheNew }, withAMessageAt({
        ...world,
        hasGuessed: world.hasGuessed or isAGuess,
        wasGuessRight: world.wasGuessRight or isRight,
      }, message, isToTheNew)),
    }
  }

  action approve: bool = {
    val approving = world.approving
    val approved = {
      ...world,
      approving: {
        ...approving,
        step: "approved",
        approved: approving.approved.union(Set(approving.other.name)),
      },
      faults: world.faults.union(
        named("aCodeServedAfterItsEnd", approving.age >= HALVES_OF_FIVE_MINUTES)
      ),
    }
    all {
      approving.step == "asking",
      become(
        { ...NO_ACT, act: "approve" },
        if (GIVES_THE_RECORD_AFTER_THE_APPROVAL) withTheRecordGiven(approved) else approved
      ),
    }
  }

  action refuse: bool = all {
    world.approving.step == "asking",
    become({ ...NO_ACT, act: "refuse" }, withTheApprovingEnded(world, true)),
  }

  action join: bool = {
    val joining = world.joining
    val group = joining.other.name
    val isRefused = KEEPS_ITS_GROUP and joining.group != "none" and joining.group != group
    val joined = {
      ...world,
      joining: { ...joining, group: group },
      faults: world.faults.union(
        named("aDeviceChangedItsGroup", joining.group != "none" and joining.group != group)
      ),
    }
    all {
      joining.step == "asking",
      become(
        { ...NO_ACT, act: "join" },
        if (isRefused) withTheNewEnded(world, true)
        else withTheNewAt(withAMessageToTheApproving(joined, "joined"), "over")
      ),
    }
  }

  action cancelAtTheNew: bool = all {
    not(isAnEnd(world.joining.step)),
    become({ ...NO_ACT, act: "cancelAtTheNew" }, withTheNewEnded(world, true)),
  }

  action cut: bool = become({ ...NO_ACT, act: "cut" }, {
    ...world,
    approving: {
      ...world.approving,
      step: if (world.approving.step == "none") "none" else "over",
    },
    joining: { ...world.joining, step: if (world.joining.step == "none") "none" else "over" },
    line: { toTheApproving: [], toTheNew: [] },
  })

  action passHalfOfTheTime: bool = {
    val age = world.approving.age + 1
    val aged = { ...world, approving: { ...world.approving, age: age } }
    val isOver = and {
      ENDS_A_CODE_BY_TIME,
      age == HALVES_OF_FIVE_MINUTES,
      world.approving.step.in(STEPS_WITH_A_LIMIT),
    }
    all {
      not(isAnEnd(world.approving.step)),
      age <= HALVES_OF_FIVE_MINUTES,
      become(
        { ...NO_ACT, act: "passHalfOfTheTime" },
        if (isOver) withTheApprovingEnded(aged, world.approving.step != "shown") else aged
      ),
    }
  }

  action step = {
    nondet isToTheNew = Set(true, false).oneOf()
    any {
      showACode,
      typeTheCode,
      enterTheRoom,
      nondet isChanged = Set(true, false).oneOf()
      pass(isToTheNew, isChanged),
      holdBack(isToTheNew),
      nondet kind = KINDS.oneOf()
      nondet isRight = Set(true, false).oneOf()
      makeUp(kind, isToTheNew, isRight),
      approve,
      refuse,
      join,
      cancelAtTheNew,
      cut,
      passHalfOfTheTime,
    }
  }

  val codeIsTriedOnce: bool = world.approving.proofs <= 1

  val approvalNamesTheDeviceThatProvedTheCode: bool =
    world.approving.approved.subseteq(Set("new")) or world.wasGuessRight

  val newDeviceAloneMayBeBehind: bool =
    world.joining.group == "approving" implies "new".in(world.approving.approved)

  val groupOfAStrangerNeedsTheRightGuess: bool =
    world.joining.group == "stranger" implies world.wasGuessRight

  val safe: bool = and {
    world.faults == Set(),
    codeIsTriedOnce,
    approvalNamesTheDeviceThatProvedTheCode,
    newDeviceAloneMayBeBehind,
    groupOfAStrangerNeedsTheRightGuess,
  }

  run aCodeIsShownAndTyped = init.then(showACode).then(typeTheCode).then(enterTheRoom)

  run bothEndsMeet =
    aCodeIsShownAndTyped.then(pass(false, false)).then(pass(true, false))

  run bothEndsProved = bothEndsMeet.then(pass(false, false)).then(pass(true, false))

  run thePersonIsAsked = bothEndsProved.then(pass(false, false))

  run theNewDeviceIsAsked = thePersonIsAsked.then(approve).then(pass(true, false))

  run theNewDeviceJoins = theNewDeviceIsAsked.then(join).then(pass(false, false))

  run aStrangerProvesNothing =
    init.then(showACode).then(enterTheRoom).then(makeUp("exchange", false, false))
      .then(makeUp("handshake", false, false))

  run aStrangerGuessesRightAtTheNew =
    init.then(showACode).then(typeTheCode).then(makeUp("exchange", true, true))
      .then(makeUp("handshake", true, false)).then(makeUp("record", true, false))
}

module pairingAsDesigned {
  import pairingOfTwoDevices(
    CHECKS_THE_PROOF = true,
    GIVES_A_CODE_UP_AFTER_ONE_PROOF = true,
    ENDS_A_CODE_BY_TIME = true,
    INTRODUCES_ITSELF_AFTER_THE_PROOF = true,
    TAKES_ONLY_WHAT_THE_OTHER_END_SEALED = true,
    GIVES_THE_RECORD_AFTER_THE_APPROVAL = true,
    KEEPS_ITS_GROUP = true,
    MAY_GUESS_RIGHT = true,
    MOST_CODES = 2,
    MOST_ENTRIES = 2
  ).*

  run deviceJoinsWithACodeTest =
    theNewDeviceJoins
      .expect(world.approving.approved == Set("new") and world.joining.group == "approving")
      .expect(isAnEnd(world.approving.step) and isAnEnd(world.joining.step) and safe)

  run codeWithoutADeviceEndsByTimeTest =
    init.then(showACode).then(passHalfOfTheTime).then(passHalfOfTheTime)
      .expect(world.approving.step == "over" and world.line.toTheNew == [] and safe)

  run approvalThatComesTooLateIsNoneTest =
    thePersonIsAsked.then(passHalfOfTheTime).then(passHalfOfTheTime).then(approve.fail())

  run approvedDeviceMayTakeItsTimeTest =
    theNewDeviceIsAsked.then(passHalfOfTheTime).then(passHalfOfTheTime).then(join)
      .then(pass(false, false))
      .expect(world.joining.group == "approving" and safe)

  run failedProofUsesTheCodeUpTest =
    aStrangerProvesNothing.then(typeTheCode).then(enterTheRoom).then(pass(false, false))
      .expect(world.approving.step == "over" and world.approving.approved == Set() and safe)

  run relayBetweenTheEndsLearnsNoNameTest =
    aCodeIsShownAndTyped.then(makeUp("exchange", true, false))
      .then(makeUp("handshake", true, false))
      .expect(world.joining.step == "over" and safe)

  run messageThatWasChangedEndsThePairingTest =
    bothEndsProved.then(pass(false, true))
      .expect(world.approving.step == "over" and world.approving.approved == Set() and safe)

  run introductionThatWasMadeUpEndsThePairingTest =
    bothEndsProved.then(makeUp("introduction", false, false))
      .expect(world.approving.step == "over" and safe)

  run personRefusesTheDeviceTest =
    thePersonIsAsked.then(refuse).then(pass(true, false))
      .expect(world.approving.approved == Set() and world.joining.step == "over" and safe)

  run personAtTheNewDeviceCancelsTest =
    theNewDeviceIsAsked.then(cancelAtTheNew).then(pass(false, false))
      .expect(world.joining.group == "none" and world.approving.approved == Set("new") and safe)

  run cutBeforeTheApprovalChangesNothingTest =
    thePersonIsAsked.then(cut)
      .expect(world.approving.approved == Set() and world.joining.group == "none" and safe)

  run cutAfterTheApprovalIsFinishedByANewCodeTest =
    thePersonIsAsked.then(approve).then(cut)
      .expect(world.approving.approved == Set("new") and world.joining.group == "none" and safe)
      .then(showACode).then(typeTheCode).then(enterTheRoom)
      .then(pass(false, false)).then(pass(true, false)).then(pass(false, false))
      .then(pass(true, false)).then(pass(false, false)).then(approve).then(pass(true, false))
      .then(join)
      .expect(world.approving.approved == Set("new") and world.joining.group == "approving")
      .expect(safe)

  run rightGuessBringsTheStrangerInTest =
    init.then(showACode).then(enterTheRoom).then(makeUp("exchange", false, true))
      .then(makeUp("handshake", false, false)).then(makeUp("introduction", false, false))
      .then(approve)
      .expect(world.approving.approved == Set("stranger") and safe)

  run deviceKeepsTheGroupThatItJoinedTest =
    theNewDeviceJoins.then(typeTheCode).then(makeUp("exchange", true, true))
      .then(makeUp("handshake", true, false)).then(makeUp("record", true, false)).then(join)
      .expect(world.joining.group == "approving" and safe)
}

module pairingToReplay {
  import pairingOfTwoDevices(
    CHECKS_THE_PROOF = true,
    GIVES_A_CODE_UP_AFTER_ONE_PROOF = true,
    ENDS_A_CODE_BY_TIME = true,
    INTRODUCES_ITSELF_AFTER_THE_PROOF = true,
    TAKES_ONLY_WHAT_THE_OTHER_END_SEALED = true,
    GIVES_THE_RECORD_AFTER_THE_APPROVAL = true,
    KEEPS_ITS_GROUP = true,
    MAY_GUESS_RIGHT = false,
    MOST_CODES = 1000,
    MOST_ENTRIES = 1000
  ).*

  action stepOfTheEnds = any {
    showACode,
    typeTheCode,
    enterTheRoom,
    pass(false, false),
    pass(true, false),
    approve,
    refuse,
    join,
  }
}

module proofThatIsNotChecked {
  import pairingOfTwoDevices(
    CHECKS_THE_PROOF = false,
    GIVES_A_CODE_UP_AFTER_ONE_PROOF = true,
    ENDS_A_CODE_BY_TIME = true,
    INTRODUCES_ITSELF_AFTER_THE_PROOF = true,
    TAKES_ONLY_WHAT_THE_OTHER_END_SEALED = true,
    GIVES_THE_RECORD_AFTER_THE_APPROVAL = true,
    KEEPS_ITS_GROUP = true,
    MAY_GUESS_RIGHT = true,
    MOST_CODES = 2,
    MOST_ENTRIES = 2
  ).*

  run strangerIsApprovedWithoutTheCodeTest =
    aStrangerProvesNothing.then(makeUp("introduction", false, false)).then(approve)
      .expect("aMessageOfNeitherEndWasActedOn".in(world.faults))
      .expect(not(approvalNamesTheDeviceThatProvedTheCode) and not(safe))
}

module codeThatAllowsMoreProofs {
  import pairingOfTwoDevices(
    CHECKS_THE_PROOF = true,
    GIVES_A_CODE_UP_AFTER_ONE_PROOF = false,
    ENDS_A_CODE_BY_TIME = true,
    INTRODUCES_ITSELF_AFTER_THE_PROOF = true,
    TAKES_ONLY_WHAT_THE_OTHER_END_SEALED = true,
    GIVES_THE_RECORD_AFTER_THE_APPROVAL = true,
    KEEPS_ITS_GROUP = true,
    MAY_GUESS_RIGHT = true,
    MOST_CODES = 2,
    MOST_ENTRIES = 2
  ).*

  run strangerTriesACodeTwiceTest =
    aStrangerProvesNothing.then(enterTheRoom).then(makeUp("exchange", false, false))
      .then(makeUp("handshake", false, false))
      .expect(not(codeIsTriedOnce) and not(safe))
}

module codeThatNeverEnds {
  import pairingOfTwoDevices(
    CHECKS_THE_PROOF = true,
    GIVES_A_CODE_UP_AFTER_ONE_PROOF = true,
    ENDS_A_CODE_BY_TIME = false,
    INTRODUCES_ITSELF_AFTER_THE_PROOF = true,
    TAKES_ONLY_WHAT_THE_OTHER_END_SEALED = true,
    GIVES_THE_RECORD_AFTER_THE_APPROVAL = true,
    KEEPS_ITS_GROUP = true,
    MAY_GUESS_RIGHT = true,
    MOST_CODES = 2,
    MOST_ENTRIES = 2
  ).*

  run codeServesAfterFiveMinutesTest =
    thePersonIsAsked.then(passHalfOfTheTime).then(passHalfOfTheTime).then(approve)
      .expect(world.faults == Set("aCodeServedAfterItsEnd") and not(safe))
}

module nameBeforeTheProof {
  import pairingOfTwoDevices(
    CHECKS_THE_PROOF = true,
    GIVES_A_CODE_UP_AFTER_ONE_PROOF = true,
    ENDS_A_CODE_BY_TIME = true,
    INTRODUCES_ITSELF_AFTER_THE_PROOF = false,
    TAKES_ONLY_WHAT_THE_OTHER_END_SEALED = true,
    GIVES_THE_RECORD_AFTER_THE_APPROVAL = true,
    KEEPS_ITS_GROUP = true,
    MAY_GUESS_RIGHT = true,
    MOST_CODES = 2,
    MOST_ENTRIES = 2
  ).*

  run strangerLearnsTheNameTest =
    aCodeIsShownAndTyped.then(makeUp("exchange", true, false))
      .expect(world.faults == Set("aNameLeftBeforeTheProof") and not(safe))
}

module introductionOfAnybody {
  import pairingOfTwoDevices(
    CHECKS_THE_PROOF = true,
    GIVES_A_CODE_UP_AFTER_ONE_PROOF = true,
    ENDS_A_CODE_BY_TIME = true,
    INTRODUCES_ITSELF_AFTER_THE_PROOF = true,
    TAKES_ONLY_WHAT_THE_OTHER_END_SEALED = false,
    GIVES_THE_RECORD_AFTER_THE_APPROVAL = true,
    KEEPS_ITS_GROUP = true,
    MAY_GUESS_RIGHT = true,
    MOST_CODES = 2,
    MOST_ENTRIES = 2
  ).*

  run relayPutsItsKeysInThePlaceOfTheOthersTest =
    bothEndsProved.then(makeUp("introduction", false, false)).then(approve)
      .expect("aMessageOfNeitherEndWasActedOn".in(world.faults))
      .expect(not(approvalNamesTheDeviceThatProvedTheCode) and not(safe))
}

module recordBeforeTheApproval {
  import pairingOfTwoDevices(
    CHECKS_THE_PROOF = true,
    GIVES_A_CODE_UP_AFTER_ONE_PROOF = true,
    ENDS_A_CODE_BY_TIME = true,
    INTRODUCES_ITSELF_AFTER_THE_PROOF = true,
    TAKES_ONLY_WHAT_THE_OTHER_END_SEALED = true,
    GIVES_THE_RECORD_AFTER_THE_APPROVAL = false,
    KEEPS_ITS_GROUP = true,
    MAY_GUESS_RIGHT = true,
    MOST_CODES = 2,
    MOST_ENTRIES = 2
  ).*

  run newDeviceJoinsWithoutAnApprovalTest =
    thePersonIsAsked.then(pass(true, false)).then(join)
      .expect(not(newDeviceAloneMayBeBehind) and not(safe))
}

module groupThatIsExchanged {
  import pairingOfTwoDevices(
    CHECKS_THE_PROOF = true,
    GIVES_A_CODE_UP_AFTER_ONE_PROOF = true,
    ENDS_A_CODE_BY_TIME = true,
    INTRODUCES_ITSELF_AFTER_THE_PROOF = true,
    TAKES_ONLY_WHAT_THE_OTHER_END_SEALED = true,
    GIVES_THE_RECORD_AFTER_THE_APPROVAL = true,
    KEEPS_ITS_GROUP = false,
    MAY_GUESS_RIGHT = true,
    MOST_CODES = 2,
    MOST_ENTRIES = 2
  ).*

  run recordOfAStrangerTakesThePlaceTest =
    theNewDeviceJoins.then(typeTheCode).then(makeUp("exchange", true, true))
      .then(makeUp("handshake", true, false)).then(makeUp("record", true, false)).then(join)
      .expect(world.faults == Set("aDeviceChangedItsGroup") and not(safe))
}
