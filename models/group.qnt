module groupsOfDevices {
  const CHECKS_SIGNATURES: bool
  const ASKS_WHETHER_THE_SIGNER_MAY_SIGN: bool
  const LETS_UNKNOWN_SIGNERS_WAIT: bool
  const HOLDS_A_REMOVAL_AGAINST_A_LATER_APPROVAL: bool
  const COUNTS_ONLY_WHAT_A_REMOVAL_KEEPS: bool
  const ENDS_PLACES_BY_TIME: bool
  const ENDS_CHANNELS_THAT_ARE_NOT_ALLOWED: bool
  const ASKS_THE_LIST_OF_THE_COMPUTER: bool
  const HOLDS_A_PERSONAL_REMOVAL_IN_THE_ORGANISATION: bool
  const PASSES_OVER_THE_WORD_OF_THE_RELAY: bool
  const MOST_STATEMENTS: int

  type Statement = {
    number: int,
    group: str,
    kind: str,
    signer: int,
    device: int,
    kept: Set[int],
    isSigned: bool,
    isOfAMember: bool,
  }
  type Record = { taken: Set[Statement], waiting: Set[Statement] }
  type Reached = { devices: Set[int], administrators: Set[int] }
  type Channel = { computer: int, device: int, group: str }
  type World = {
    stated: Set[Statement],
    ages: int -> int,
    records: int -> Record,
    received: int -> Set[Statement],
    isOpen: int -> bool,
    letIn: int -> Set[int],
    channels: Set[Channel],
    faults: Set[str],
  }
  type Act = {
    act: str,
    computer: int,
    device: int,
    group: str,
    statement: int,
    numbers: Set[int],
    members: int -> (str -> Set[int]),
  }

  pure val FOUNDER: int = 1
  pure val STRANGER: int = 4
  pure val COMPUTERS: Set[int] = Set(1, 2, 3)
  pure val DEVICES: Set[int] = Set(1, 2, 3, 4)
  pure val GROUPS: Set[str] = Set("personal", "organisation")
  pure val KINDS: Set[str] =
    Set("approve", "approveAsAdministrator", "makeAdministrator", "renew", "remove")
  pure val APPROVALS: Set[str] = Set("approve", "approveAsAdministrator")
  pure val HALVES_OF_A_PLACE: int = 2
  pure val LONGEST_CHAIN: int = 6

  var world: World
  var last: Act

  pure def named(name: str, happened: bool): Set[str] = if (happened) Set(name) else Set()

  pure def ofAGroup(statements: Set[Statement], group: str): Set[Statement] =
    statements.filter(statement => statement.group == group)

  pure def mayBeSigned(reached: Reached, statement: Statement): bool = {
    val isKnown = statement.signer.in(reached.devices)
    val isAdministrator = isKnown and statement.signer.in(reached.administrators)
    if (statement.group == "personal") isKnown
    else isAdministrator
      or (statement.kind == "remove" and statement.device == statement.signer and isKnown)
  }

  pure def maySign(reached: Reached, statement: Statement): bool =
    not(ASKS_WHETHER_THE_SIGNER_MAY_SIGN) or mayBeSigned(reached, statement)

  pure def keptByAll(removals: Set[Statement], statement: Statement): bool =
    removals.filter(removal => removal.device == statement.signer)
      .forall(removal => statement.number.in(removal.kept))

  pure def countsBeside(
    reached: Reached,
    removals: Set[Statement],
    statement: Statement
  ): bool = and {
    maySign(reached, statement),
    COUNTS_ONLY_WHAT_A_REMOVAL_KEEPS implies keptByAll(removals, statement),
  }

  pure def reachedBeside(statements: Set[Statement], removals: Set[Statement]): Reached =
    range(0, LONGEST_CHAIN).foldl(
      { devices: Set(FOUNDER), administrators: Set(FOUNDER) },
      (reached, _) => {
        val counting =
          statements.filter(statement => countsBeside(reached, removals, statement))
        {
          devices: reached.devices.union(
            counting.filter(statement => statement.kind.in(APPROVALS)).map(one => one.device)
          ),
          administrators: reached.administrators.union(
            counting
              .filter(statement =>
                statement.kind.in(Set("approveAsAdministrator", "makeAdministrator"))
              )
              .map(one => one.device)
          ),
        }
      }
    )

  pure def known(statements: Set[Statement]): Reached = reachedBeside(statements, Set())

  pure def removalsAmong(statements: Set[Statement]): Set[Statement] = {
    val reached = known(statements)
    statements.filter(statement => statement.kind == "remove" and maySign(reached, statement))
  }

  pure def isRemoved(statements: Set[Statement], device: int): bool =
    removalsAmong(statements).exists(removal => and {
      removal.device == device,
      or {
        HOLDS_A_REMOVAL_AGAINST_A_LATER_APPROVAL,
        statements.forall(statement =>
          statement.kind.in(APPROVALS) and statement.device == device
            implies statement.number < removal.number
        ),
      },
    })

  pure def membersOf(statements: Set[Statement], group: str, ages: int -> int): Set[int] = {
    val own = ofAGroup(statements, group)
    val removals = removalsAmong(own)
    val approved = reachedBeside(own, removals)
    approved.devices.filter(device => and {
      not(isRemoved(own, device)),
      or {
        group == "personal",
        device.in(approved.administrators),
        not(ENDS_PLACES_BY_TIME),
        own.exists(statement => and {
          statement.kind.in(APPROVALS.union(Set("renew"))),
          statement.device == device,
          countsBeside(approved, removals, statement),
          ages.get(statement.number) < HALVES_OF_A_PLACE,
        }),
      },
    })
  }

  pure def withTheWaiting(before: Record): Record =
    range(0, LONGEST_CHAIN).foldl(before, (record, _) => {
      val judged = record.waiting.map(statement => {
        val reached = known(ofAGroup(record.taken, statement.group))
        val hasAKnownSigner = or {
          not(ASKS_WHETHER_THE_SIGNER_MAY_SIGN),
          statement.signer.in(reached.devices),
        }
        val look =
          if (not(hasAKnownSigner)) "waits"
          else if (CHECKS_SIGNATURES and not(statement.isSigned)) "isDropped"
          else if (maySign(reached, statement)) "isTaken"
          else "waits"
        { statement: statement, look: look }
      })
      {
        taken: record.taken.union(
          judged.filter(one => one.look == "isTaken").map(one => one.statement)
        ),
        waiting: judged.filter(one => one.look == "waits").map(one => one.statement),
      }
    })

  pure def withStatements(before: Record, arriving: Set[Statement]): Record = {
    val after = withTheWaiting({
      ...before,
      waiting: before.waiting.union(arriving.exclude(before.taken)),
    })
    if (LETS_UNKNOWN_SIGNERS_WAIT) after else { ...after, waiting: Set() }
  }

  pure val EMPTY: Record = { taken: Set(), waiting: Set() }

  pure def membersAt(now: World, computer: int, group: str): Set[int] =
    membersOf(now.records.get(computer).taken, group, now.ages)

  pure def isKnownIn(now: World, channel: Channel): bool = channel.device.in(
    known(ofAGroup(now.records.get(channel.computer).taken, channel.group)).devices
  )

  pure def takesChannels(now: World, computer: int, group: str): bool =
    computer.in(membersAt(now, computer, group))

  pure def isAllowed(now: World, channel: Channel): bool = {
    val computer = channel.computer
    val device = channel.device
    and {
      now.isOpen.get(computer),
      takesChannels(now, computer, channel.group),
      isKnownIn(now, channel),
      or {
        and {
          takesChannels(now, computer, "personal"),
          device.in(membersAt(now, computer, "personal")),
        },
        and {
          takesChannels(now, computer, "organisation"),
          device.in(membersAt(now, computer, "organisation")),
          ASKS_THE_LIST_OF_THE_COMPUTER implies device.in(now.letIn.get(computer)),
          HOLDS_A_PERSONAL_REMOVAL_IN_THE_ORGANISATION implies
            not(isRemoved(ofAGroup(now.records.get(computer).taken, "personal"), device)),
        },
      },
    }
  }

  pure def withTheListsAndTheChannels(before: World): World = {
    val listed = {
      ...before,
      letIn: COMPUTERS.mapBy(computer =>
        before.letIn.get(computer).intersect(membersAt(before, computer, "organisation"))
      ),
    }
    {
      ...listed,
      channels: listed.channels.filter(channel =>
        not(ENDS_CHANNELS_THAT_ARE_NOT_ALLOWED) or isAllowed(listed, channel)
      ),
    }
  }

  pure def withADelivery(before: World, computer: int, arriving: Set[Statement]): World = {
    val after = withTheListsAndTheChannels({
      ...before,
      records: before.records.set(
        computer,
        withStatements(before.records.get(computer), arriving)
      ),
      received: before.received.set(computer, before.received.get(computer).union(arriving)),
    })
    val isMadeUp = arriving.forall(statement => not(statement.isSigned))
    {
      ...after,
      faults: after.faults.union(named(
        "aStatementWithoutASignatureChangedARecord",
        isMadeUp and after.records.get(computer).taken != before.records.get(computer).taken
      )),
    }
  }

  pure def withANewStatement(before: World, statement: Statement): World = {
    ...before,
    stated: before.stated.union(Set(statement)),
    ages: before.ages.put(statement.number, 0),
  }

  pure val NO_ACT: Act = {
    act: "begin",
    computer: 0,
    device: 0,
    group: "",
    statement: 0,
    numbers: Set(),
    members: Map(),
  }

  action init = all {
    world' = {
      stated: Set(),
      ages: Map(),
      records: COMPUTERS.mapBy(_ => EMPTY),
      received: COMPUTERS.mapBy(_ => Set()),
      isOpen: COMPUTERS.mapBy(_ => false),
      letIn: COMPUTERS.mapBy(_ => Set()),
      channels: Set(),
      faults: Set(),
    },
    last' = NO_ACT,
  }

  action become(act: Act, after: World): bool = all {
    world' = after,
    last' = {
      ...act,
      members: COMPUTERS.mapBy(computer =>
        GROUPS.mapBy(group => membersAt(after, computer, group))
      ),
    },
  }

  val nextNumber: int = world.stated.size() + 1

  action state(group: str, kind: str, signer: int, device: int, kept: Set[int]): bool = {
    val own = ofAGroup(world.records.get(signer).taken, group)
    val reached = known(own)
    val statement = {
      number: nextNumber,
      group: group,
      kind: kind,
      signer: signer,
      device: device,
      kept: kept,
      isSigned: true,
      isOfAMember: true,
    }
    all {
      nextNumber <= MOST_STATEMENTS,
      signer.in(membersAt(world, signer, group)),
      mayBeSigned(reached, statement),
      group == "personal" implies kind.in(Set("approve", "remove")),
      kind.in(APPROVALS) or device.in(reached.devices),
      not(isRemoved(own, device)),
      become(
        { ...NO_ACT, act: "state", statement: statement.number },
        withADelivery(withANewStatement(world, statement), signer, Set(statement))
      ),
    }
  }

  action makeUp(group: str, kind: str, signer: int, device: int): bool = all {
    nextNumber <= MOST_STATEMENTS,
    become(
      { ...NO_ACT, act: "makeUp", statement: nextNumber },
      withANewStatement(world, {
        number: nextNumber,
        group: group,
        kind: kind,
        signer: signer,
        device: device,
        kept: Set(),
        isSigned: signer == STRANGER,
        isOfAMember: false,
      })
    ),
  }

  action deliver(computer: int, numbers: Set[int]): bool = all {
    numbers != Set(),
    become(
      { ...NO_ACT, act: "deliver", computer: computer, numbers: numbers },
      withADelivery(
        world,
        computer,
        world.stated.filter(statement => statement.number.in(numbers))
      )
    ),
  }

  action ask(computer: int, device: int, group: str): bool = {
    val channel = { computer: computer, device: device, group: group }
    all {
      computer != device,
      become(
        { ...NO_ACT, act: "ask", computer: computer, device: device, group: group },
        if (isAllowed(world, channel))
          { ...world, channels: world.channels.union(Set(channel)) }
        else world
      ),
    }
  }

  action beNamedByTheRelay(computer: int, device: int, group: str): bool = {
    val channel = { computer: computer, device: device, group: group }
    all {
      computer != device,
      become(
        { ...NO_ACT, act: "beNamedByTheRelay", computer: computer, device: device, group: group },
        if (PASSES_OVER_THE_WORD_OF_THE_RELAY) world
        else { ...world, channels: world.channels.union(Set(channel)) }
      ),
    }
  }

  action turn(computer: int, isOn: bool): bool = all {
    world.isOpen.get(computer) != isOn,
    become(
      { ...NO_ACT, act: if (isOn) "turnOn" else "turnOff", computer: computer },
      withTheListsAndTheChannels({ ...world, isOpen: world.isOpen.set(computer, isOn) })
    ),
  }

  action letADeviceIn(computer: int, device: int): bool = all {
    computer != device,
    device.in(membersAt(world, computer, "organisation")),
    become(
      { ...NO_ACT, act: "letADeviceIn", computer: computer, device: device },
      {
        ...world,
        letIn: world.letIn.setBy(computer, devices => devices.union(Set(device))),
      }
    ),
  }

  action takeADeviceOff(computer: int, device: int): bool = all {
    device.in(world.letIn.get(computer)),
    become(
      { ...NO_ACT, act: "takeADeviceOff", computer: computer, device: device },
      withTheListsAndTheChannels({
        ...world,
        letIn: world.letIn.setBy(computer, devices => devices.exclude(Set(device))),
      })
    ),
  }

  action passFortyFiveDays: bool = become(
    { ...NO_ACT, act: "passFortyFiveDays" },
    withTheListsAndTheChannels({
      ...world,
      ages: world.ages.keys().mapBy(number => {
        val age = world.ages.get(number)
        if (age < HALVES_OF_A_PLACE) age + 1 else age
      }),
    })
  )

  action step = {
    nondet group = GROUPS.oneOf()
    nondet kind = KINDS.oneOf()
    nondet computer = COMPUTERS.oneOf()
    nondet device = COMPUTERS.oneOf()
    nondet asking = DEVICES.oneOf()
    any {
      nondet kept = world.stated
        .filter(statement => statement.signer == device and statement.group == group)
        .map(statement => statement.number)
        .powerset()
        .oneOf()
      state(group, kind, computer, device, if (kind == "remove") kept else Set()),
      nondet signer = DEVICES.oneOf()
      makeUp(group, kind, signer, asking),
      nondet numbers = world.stated.map(statement => statement.number).powerset().oneOf()
      deliver(computer, numbers),
      ask(computer, asking, group),
      beNamedByTheRelay(computer, asking, group),
      nondet isOn = Set(true, false).oneOf()
      turn(computer, isOn),
      letADeviceIn(computer, asking),
      takeADeviceOff(computer, asking),
      passFortyFiveDays,
    }
  }

  def recordOf(computer: int): Set[Statement] = world.records.get(computer).taken

  pure def letInByMembers(statements: Set[Statement], group: str): Set[int] = {
    val approvals = ofAGroup(statements, group).filter(statement =>
      statement.isOfAMember and statement.kind.in(APPROVALS)
    )
    range(0, LONGEST_CHAIN).foldl(Set(FOUNDER), (reached, _) => reached.union(
      approvals.filter(approval => approval.signer.in(reached)).map(approval => approval.device)
    ))
  }

  def hasARemovalOf(computer: int, group: str, device: int): bool =
    ofAGroup(recordOf(computer), group).exists(statement =>
      statement.kind == "remove" and statement.device == device and statement.isOfAMember
    )

  val nobodyComesInAlone: bool = COMPUTERS.forall(computer => GROUPS.forall(group =>
    membersAt(world, computer, group).subseteq(letInByMembers(world.stated, group))
  ))

  val removedKeyStaysOut: bool = COMPUTERS.forall(computer => GROUPS.forall(group =>
    membersAt(world, computer, group).forall(device =>
      not(hasARemovalOf(computer, group, device))
    )
  ))

  val equalSetsGiveEqualMembers: bool = COMPUTERS.forall(computer =>
    recordOf(computer) == withStatements(EMPTY, world.received.get(computer)).taken
  )

  val approvalOfARemovedDeviceCountsOnlyWhenKept: bool =
    COMPUTERS.forall(computer => GROUPS.forall(group => {
      val own = ofAGroup(recordOf(computer), group)
      val members = membersAt(world, computer, group)
      members.exclude(Set(FOUNDER)).forall(member => own.exists(approval => and {
        approval.kind.in(APPROVALS),
        approval.device == member,
        or {
          approval.signer.in(members),
          hasARemovalOf(computer, group, approval.signer)
            and keptByAll(own.filter(one => one.kind == "remove"), approval),
        },
      }))
    }))

  def hasAPlaceByTime(computer: int, device: int): bool = {
    val own = ofAGroup(recordOf(computer), "organisation")
    or {
      device == FOUNDER,
      own.exists(statement => and {
        statement.device == device,
        or {
          statement.kind.in(Set("approveAsAdministrator", "makeAdministrator")),
          statement.kind.in(Set("approve", "renew"))
            and world.ages.get(statement.number) < HALVES_OF_A_PLACE,
        },
      }),
    }
  }

  val placeEndsAfterNinetyDays: bool = COMPUTERS.forall(computer =>
    membersAt(world, computer, "organisation").forall(device => hasAPlaceByTime(computer, device))
  )

  val openChannelIsAllowed: bool = world.channels.forall(channel => {
    val computer = channel.computer
    val device = channel.device
    and {
      world.isOpen.get(computer),
      or {
        device.in(membersAt(world, computer, "personal")),
        and {
          device.in(membersAt(world, computer, "organisation")),
          device.in(world.letIn.get(computer)),
        },
      },
    }
  })

  val deviceRemovedFromThePersonalGroupHasNoChannel: bool = world.channels.forall(channel =>
    not(hasARemovalOf(channel.computer, "personal", channel.device))
  )

  val strangerHasNoChannel: bool =
    world.channels.forall(channel => channel.device != STRANGER)

  val safe: bool = and {
    world.faults == Set(),
    nobodyComesInAlone,
    removedKeyStaysOut,
    equalSetsGiveEqualMembers,
    approvalOfARemovedDeviceCountsOnlyWhenKept,
    placeEndsAfterNinetyDays,
    openChannelIsAllowed,
    deviceRemovedFromThePersonalGroupHasNoChannel,
    strangerHasNoChannel,
  }

  run approve(group: str, signer: int, device: int): bool =
    state(group, "approve", signer, device, Set())

  run remove(group: str, signer: int, device: int): bool =
    state(group, "remove", signer, device, Set())

  run twoDevicesAreInThePersonalGroup =
    init.then(approve("personal", 1, 2)).then(deliver(2, Set(1)))

  run aStatementIsMadeUp = init.then(makeUp("personal", "approve", 1, 4)).then(deliver(1, Set(1)))

  run aStrangerApprovesItself =
    init.then(makeUp("personal", "approve", 4, 4)).then(deliver(1, Set(1)))

  run anApprovalComesBeforeThatOfItsSigner =
    twoDevicesAreInThePersonalGroup.then(approve("personal", 2, 3))
      .then(deliver(3, Set(2))).then(deliver(3, Set(1)))

  run aRemovedDeviceIsApprovedAgain =
    twoDevicesAreInThePersonalGroup.then(approve("personal", 1, 3)).then(remove("personal", 1, 3))
      .then(approve("personal", 2, 3)).then(deliver(1, Set(4)))

  run theSignerOfAnApprovalIsRemoved(kept: Set[int]): bool =
    twoDevicesAreInThePersonalGroup.then(approve("personal", 2, 3)).then(deliver(1, Set(2)))
      .then(state("personal", "remove", 1, 2, kept))

  run aDeviceOfTheOrganisationHasAChannel =
    init.then(approve("organisation", 1, 2)).then(turn(1, true)).then(letADeviceIn(1, 2))
      .then(ask(1, 2, "organisation"))

  run aPlaceOfNinetyDaysIsOver =
    init.then(approve("organisation", 1, 2)).then(passFortyFiveDays).then(passFortyFiveDays)

  run aDeviceOfTheOrganisationIsNotLetIn =
    init.then(approve("organisation", 1, 2)).then(turn(1, true)).then(ask(1, 2, "organisation"))

  run aDeviceOfBothGroupsIsRemovedFromThePersonalOne =
    aDeviceOfTheOrganisationHasAChannel.then(approve("personal", 1, 2))
      .then(remove("personal", 1, 2)).then(ask(1, 2, "organisation"))

  run theRelayNamesAStranger = init.then(turn(1, true)).then(beNamedByTheRelay(1, 4, "personal"))
}

module groupsAsDesigned {
  import groupsOfDevices(
    CHECKS_SIGNATURES = true,
    ASKS_WHETHER_THE_SIGNER_MAY_SIGN = true,
    LETS_UNKNOWN_SIGNERS_WAIT = true,
    HOLDS_A_REMOVAL_AGAINST_A_LATER_APPROVAL = true,
    COUNTS_ONLY_WHAT_A_REMOVAL_KEEPS = true,
    ENDS_PLACES_BY_TIME = true,
    ENDS_CHANNELS_THAT_ARE_NOT_ALLOWED = true,
    ASKS_THE_LIST_OF_THE_COMPUTER = true,
    HOLDS_A_PERSONAL_REMOVAL_IN_THE_ORGANISATION = true,
    PASSES_OVER_THE_WORD_OF_THE_RELAY = true,
    MOST_STATEMENTS = 3
  ).*

  run memberOfAPersonalGroupApprovesTest =
    twoDevicesAreInThePersonalGroup.then(approve("personal", 2, 3))
      .expect(membersAt(world, 2, "personal") == Set(1, 2, 3) and safe)

  run memberOfAnOrganisationDoesNotApproveTest =
    init.then(approve("organisation", 1, 2)).then(deliver(2, Set(1)))
      .then(approve("organisation", 2, 3).fail())

  run administratorApprovesTest =
    init.then(state("organisation", "approveAsAdministrator", 1, 2, Set()))
      .then(deliver(2, Set(1))).then(approve("organisation", 2, 3))
      .expect(membersAt(world, 2, "organisation") == Set(1, 2, 3) and safe)

  run memberBecomesAnAdministratorTest =
    init.then(approve("organisation", 1, 2))
      .then(state("organisation", "makeAdministrator", 1, 2, Set()))
      .then(deliver(2, Set(1, 2))).then(approve("organisation", 2, 3))
      .expect(membersAt(world, 2, "organisation") == Set(1, 2, 3) and safe)

  run memberLeavesAnOrganisationTest =
    init.then(approve("organisation", 1, 2)).then(deliver(2, Set(1)))
      .then(remove("organisation", 2, 2))
      .expect(membersAt(world, 2, "organisation") == Set(1) and safe)

  run statementThatWasMadeUpChangesNothingTest =
    aStatementIsMadeUp.expect(membersAt(world, 1, "personal") == Set(1) and safe)

  run strangerDoesNotApproveItselfTest =
    aStrangerApprovesItself.expect(membersAt(world, 1, "personal") == Set(1) and safe)

  run approvalWaitsForThatOfItsSignerTest =
    anApprovalComesBeforeThatOfItsSigner
      .expect(membersAt(world, 3, "personal") == Set(1, 2, 3) and safe)

  run removalBeforeTheApprovalHoldsTest =
    init.then(approve("personal", 1, 2)).then(remove("personal", 1, 2))
      .then(deliver(3, Set(2))).then(deliver(3, Set(1)))
      .expect(membersAt(world, 3, "personal") == Set(1) and safe)

  run removalsThatCrossBothHoldTest =
    twoDevicesAreInThePersonalGroup.then(remove("personal", 1, 2)).then(remove("personal", 2, 1))
      .then(deliver(3, Set(1, 2, 3)))
      .expect(membersAt(world, 3, "personal") == Set() and safe)

  run approvalOfARemovedDeviceEndsTest =
    theSignerOfAnApprovalIsRemoved(Set())
      .expect(membersAt(world, 1, "personal") == Set(1) and safe)

  run approvalThatARemovalKeepsStaysTest =
    theSignerOfAnApprovalIsRemoved(Set(2))
      .expect(membersAt(world, 1, "personal") == Set(1, 3) and safe)

  run renewedPlaceHoldsTest =
    init.then(approve("organisation", 1, 2)).then(passFortyFiveDays)
      .then(state("organisation", "renew", 1, 2, Set())).then(passFortyFiveDays)
      .expect(membersAt(world, 1, "organisation") == Set(1, 2) and safe)

  run placeInAPersonalGroupDoesNotEndTest =
    twoDevicesAreInThePersonalGroup.then(passFortyFiveDays).then(passFortyFiveDays)
      .expect(membersAt(world, 1, "personal") == Set(1, 2) and safe)

  run channelEndsWithThePlaceTest =
    aDeviceOfTheOrganisationHasAChannel
      .expect(world.channels.size() == 1)
      .then(passFortyFiveDays).then(passFortyFiveDays)
      .expect(world.channels == Set() and world.letIn.get(1) == Set() and safe)

  run renewalDoesNotBringTheEntryBackTest =
    aDeviceOfTheOrganisationHasAChannel.then(passFortyFiveDays).then(passFortyFiveDays)
      .then(state("organisation", "renew", 1, 2, Set())).then(ask(1, 2, "organisation"))
      .expect(world.channels == Set() and safe)

  run deviceOfTheOrganisationHasToBeLetInTest =
    aDeviceOfTheOrganisationIsNotLetIn.expect(world.channels == Set() and safe)

  run channelEndsWhenTheDeviceIsTakenOffTest =
    aDeviceOfTheOrganisationHasAChannel.then(takeADeviceOff(1, 2))
      .expect(world.channels == Set() and safe)

  run channelEndsWhenTheComputerIsClosedTest =
    aDeviceOfTheOrganisationHasAChannel.then(turn(1, false))
      .expect(world.channels == Set() and safe)

  run memberOfThePersonalGroupOpensAComputerThatIsOpenTest =
    twoDevicesAreInThePersonalGroup.then(ask(1, 2, "personal"))
      .expect(world.channels == Set())
      .then(turn(1, true)).then(ask(1, 2, "personal"))
      .expect(world.channels.size() == 1 and safe)

  run removalFromThePersonalGroupHoldsInTheOrganisationTest =
    aDeviceOfBothGroupsIsRemovedFromThePersonalOne.expect(world.channels == Set() and safe)

  run wordOfTheRelayOpensNothingTest =
    theRelayNamesAStranger.expect(world.channels == Set() and safe)
}

module groupsToReplay {
  import groupsOfDevices(
    CHECKS_SIGNATURES = true,
    ASKS_WHETHER_THE_SIGNER_MAY_SIGN = true,
    LETS_UNKNOWN_SIGNERS_WAIT = true,
    HOLDS_A_REMOVAL_AGAINST_A_LATER_APPROVAL = true,
    COUNTS_ONLY_WHAT_A_REMOVAL_KEEPS = true,
    ENDS_PLACES_BY_TIME = true,
    ENDS_CHANNELS_THAT_ARE_NOT_ALLOWED = true,
    ASKS_THE_LIST_OF_THE_COMPUTER = true,
    HOLDS_A_PERSONAL_REMOVAL_IN_THE_ORGANISATION = true,
    PASSES_OVER_THE_WORD_OF_THE_RELAY = true,
    MOST_STATEMENTS = 8
  ).*

  action stateAsAMember(signer: int, device: int): bool = {
    nondet group = GROUPS.filter(group => signer.in(membersAt(world, signer, group))).oneOf()
    nondet kind = (if (group == "personal") Set("approve", "remove") else KINDS).oneOf()
    nondet kept = world.stated
      .filter(statement => statement.signer == device and statement.group == group)
      .map(statement => statement.number)
      .powerset()
      .oneOf()
    state(group, kind, signer, device, if (kind == "remove") kept else Set())
  }

  action stepOfTheMembers = {
    nondet computer = COMPUTERS.oneOf()
    nondet device = COMPUTERS.oneOf()
    nondet numbers = world.stated.map(statement => statement.number).powerset().oneOf()
    nondet other = COMPUTERS.exclude(Set(computer)).oneOf()
    nondet group = GROUPS.oneOf()
    any {
      stateAsAMember(computer, device),
      deliver(computer, numbers),
      deliver(computer, world.stated.map(statement => statement.number)),
      ask(computer, other, group),
      turn(computer, true),
      letADeviceIn(computer, other),
      step,
    }
  }
}

module signaturesThatAreNotChecked {
  import groupsOfDevices(
    CHECKS_SIGNATURES = false,
    ASKS_WHETHER_THE_SIGNER_MAY_SIGN = true,
    LETS_UNKNOWN_SIGNERS_WAIT = true,
    HOLDS_A_REMOVAL_AGAINST_A_LATER_APPROVAL = true,
    COUNTS_ONLY_WHAT_A_REMOVAL_KEEPS = true,
    ENDS_PLACES_BY_TIME = true,
    ENDS_CHANNELS_THAT_ARE_NOT_ALLOWED = true,
    ASKS_THE_LIST_OF_THE_COMPUTER = true,
    HOLDS_A_PERSONAL_REMOVAL_IN_THE_ORGANISATION = true,
    PASSES_OVER_THE_WORD_OF_THE_RELAY = true,
    MOST_STATEMENTS = 3
  ).*

  run relayMakesUpAMemberTest =
    aStatementIsMadeUp.expect(world.faults != Set() and not(nobodyComesInAlone) and not(safe))
}

module signersThatAreNotAskedAbout {
  import groupsOfDevices(
    CHECKS_SIGNATURES = true,
    ASKS_WHETHER_THE_SIGNER_MAY_SIGN = false,
    LETS_UNKNOWN_SIGNERS_WAIT = true,
    HOLDS_A_REMOVAL_AGAINST_A_LATER_APPROVAL = true,
    COUNTS_ONLY_WHAT_A_REMOVAL_KEEPS = true,
    ENDS_PLACES_BY_TIME = true,
    ENDS_CHANNELS_THAT_ARE_NOT_ALLOWED = true,
    ASKS_THE_LIST_OF_THE_COMPUTER = true,
    HOLDS_A_PERSONAL_REMOVAL_IN_THE_ORGANISATION = true,
    PASSES_OVER_THE_WORD_OF_THE_RELAY = true,
    MOST_STATEMENTS = 3
  ).*

  run strangerApprovesItselfTest =
    aStrangerApprovesItself.expect(not(nobodyComesInAlone) and not(safe))
}

module statementsThatDoNotWait {
  import groupsOfDevices(
    CHECKS_SIGNATURES = true,
    ASKS_WHETHER_THE_SIGNER_MAY_SIGN = true,
    LETS_UNKNOWN_SIGNERS_WAIT = false,
    HOLDS_A_REMOVAL_AGAINST_A_LATER_APPROVAL = true,
    COUNTS_ONLY_WHAT_A_REMOVAL_KEEPS = true,
    ENDS_PLACES_BY_TIME = true,
    ENDS_CHANNELS_THAT_ARE_NOT_ALLOWED = true,
    ASKS_THE_LIST_OF_THE_COMPUTER = true,
    HOLDS_A_PERSONAL_REMOVAL_IN_THE_ORGANISATION = true,
    PASSES_OVER_THE_WORD_OF_THE_RELAY = true,
    MOST_STATEMENTS = 3
  ).*

  run orderOfTheStatementsDecidesTest =
    anApprovalComesBeforeThatOfItsSigner.expect(not(equalSetsGiveEqualMembers) and not(safe))
}

module removalThatALaterApprovalUndoes {
  import groupsOfDevices(
    CHECKS_SIGNATURES = true,
    ASKS_WHETHER_THE_SIGNER_MAY_SIGN = true,
    LETS_UNKNOWN_SIGNERS_WAIT = true,
    HOLDS_A_REMOVAL_AGAINST_A_LATER_APPROVAL = false,
    COUNTS_ONLY_WHAT_A_REMOVAL_KEEPS = true,
    ENDS_PLACES_BY_TIME = true,
    ENDS_CHANNELS_THAT_ARE_NOT_ALLOWED = true,
    ASKS_THE_LIST_OF_THE_COMPUTER = true,
    HOLDS_A_PERSONAL_REMOVAL_IN_THE_ORGANISATION = true,
    PASSES_OVER_THE_WORD_OF_THE_RELAY = true,
    MOST_STATEMENTS = 4
  ).*

  run removedDeviceComesBackTest =
    aRemovedDeviceIsApprovedAgain.expect(not(removedKeyStaysOut) and not(safe))
}

module approvalThatOutlivesItsSigner {
  import groupsOfDevices(
    CHECKS_SIGNATURES = true,
    ASKS_WHETHER_THE_SIGNER_MAY_SIGN = true,
    LETS_UNKNOWN_SIGNERS_WAIT = true,
    HOLDS_A_REMOVAL_AGAINST_A_LATER_APPROVAL = true,
    COUNTS_ONLY_WHAT_A_REMOVAL_KEEPS = false,
    ENDS_PLACES_BY_TIME = true,
    ENDS_CHANNELS_THAT_ARE_NOT_ALLOWED = true,
    ASKS_THE_LIST_OF_THE_COMPUTER = true,
    HOLDS_A_PERSONAL_REMOVAL_IN_THE_ORGANISATION = true,
    PASSES_OVER_THE_WORD_OF_THE_RELAY = true,
    MOST_STATEMENTS = 3
  ).*

  run deviceStaysThatNoRemovalKeptTest =
    theSignerOfAnApprovalIsRemoved(Set())
      .expect(not(approvalOfARemovedDeviceCountsOnlyWhenKept) and not(safe))
}

module placeThatNeverEnds {
  import groupsOfDevices(
    CHECKS_SIGNATURES = true,
    ASKS_WHETHER_THE_SIGNER_MAY_SIGN = true,
    LETS_UNKNOWN_SIGNERS_WAIT = true,
    HOLDS_A_REMOVAL_AGAINST_A_LATER_APPROVAL = true,
    COUNTS_ONLY_WHAT_A_REMOVAL_KEEPS = true,
    ENDS_PLACES_BY_TIME = false,
    ENDS_CHANNELS_THAT_ARE_NOT_ALLOWED = true,
    ASKS_THE_LIST_OF_THE_COMPUTER = true,
    HOLDS_A_PERSONAL_REMOVAL_IN_THE_ORGANISATION = true,
    PASSES_OVER_THE_WORD_OF_THE_RELAY = true,
    MOST_STATEMENTS = 3
  ).*

  run memberStaysAfterNinetyDaysTest =
    aPlaceOfNinetyDaysIsOver.expect(not(placeEndsAfterNinetyDays) and not(safe))
}

module channelThatOutlivesItsGround {
  import groupsOfDevices(
    CHECKS_SIGNATURES = true,
    ASKS_WHETHER_THE_SIGNER_MAY_SIGN = true,
    LETS_UNKNOWN_SIGNERS_WAIT = true,
    HOLDS_A_REMOVAL_AGAINST_A_LATER_APPROVAL = true,
    COUNTS_ONLY_WHAT_A_REMOVAL_KEEPS = true,
    ENDS_PLACES_BY_TIME = true,
    ENDS_CHANNELS_THAT_ARE_NOT_ALLOWED = false,
    ASKS_THE_LIST_OF_THE_COMPUTER = true,
    HOLDS_A_PERSONAL_REMOVAL_IN_THE_ORGANISATION = true,
    PASSES_OVER_THE_WORD_OF_THE_RELAY = true,
    MOST_STATEMENTS = 3
  ).*

  run channelStaysAfterTheDeviceWasTakenOffTest =
    aDeviceOfTheOrganisationHasAChannel.then(takeADeviceOff(1, 2))
      .expect(not(openChannelIsAllowed) and not(safe))
}

module organisationThatOpensEveryComputer {
  import groupsOfDevices(
    CHECKS_SIGNATURES = true,
    ASKS_WHETHER_THE_SIGNER_MAY_SIGN = true,
    LETS_UNKNOWN_SIGNERS_WAIT = true,
    HOLDS_A_REMOVAL_AGAINST_A_LATER_APPROVAL = true,
    COUNTS_ONLY_WHAT_A_REMOVAL_KEEPS = true,
    ENDS_PLACES_BY_TIME = true,
    ENDS_CHANNELS_THAT_ARE_NOT_ALLOWED = true,
    ASKS_THE_LIST_OF_THE_COMPUTER = false,
    HOLDS_A_PERSONAL_REMOVAL_IN_THE_ORGANISATION = true,
    PASSES_OVER_THE_WORD_OF_THE_RELAY = true,
    MOST_STATEMENTS = 3
  ).*

  run deviceThatNobodyLetInHasAChannelTest =
    aDeviceOfTheOrganisationIsNotLetIn.expect(not(openChannelIsAllowed) and not(safe))
}

module personalRemovalThatTheOrganisationPassesOver {
  import groupsOfDevices(
    CHECKS_SIGNATURES = true,
    ASKS_WHETHER_THE_SIGNER_MAY_SIGN = true,
    LETS_UNKNOWN_SIGNERS_WAIT = true,
    HOLDS_A_REMOVAL_AGAINST_A_LATER_APPROVAL = true,
    COUNTS_ONLY_WHAT_A_REMOVAL_KEEPS = true,
    ENDS_PLACES_BY_TIME = true,
    ENDS_CHANNELS_THAT_ARE_NOT_ALLOWED = true,
    ASKS_THE_LIST_OF_THE_COMPUTER = true,
    HOLDS_A_PERSONAL_REMOVAL_IN_THE_ORGANISATION = false,
    PASSES_OVER_THE_WORD_OF_THE_RELAY = true,
    MOST_STATEMENTS = 3
  ).*

  run removedDeviceHasAChannelThroughTheOrganisationTest =
    aDeviceOfBothGroupsIsRemovedFromThePersonalOne
      .expect(not(deviceRemovedFromThePersonalGroupHasNoChannel) and not(safe))
}

module relayThatIsBelieved {
  import groupsOfDevices(
    CHECKS_SIGNATURES = true,
    ASKS_WHETHER_THE_SIGNER_MAY_SIGN = true,
    LETS_UNKNOWN_SIGNERS_WAIT = true,
    HOLDS_A_REMOVAL_AGAINST_A_LATER_APPROVAL = true,
    COUNTS_ONLY_WHAT_A_REMOVAL_KEEPS = true,
    ENDS_PLACES_BY_TIME = true,
    ENDS_CHANNELS_THAT_ARE_NOT_ALLOWED = true,
    ASKS_THE_LIST_OF_THE_COMPUTER = true,
    HOLDS_A_PERSONAL_REMOVAL_IN_THE_ORGANISATION = true,
    PASSES_OVER_THE_WORD_OF_THE_RELAY = false,
    MOST_STATEMENTS = 3
  ).*

  run strangerHasAChannelTest =
    theRelayNamesAStranger
      .expect(not(openChannelIsAllowed) and not(strangerHasNoChannel) and not(safe))
}
