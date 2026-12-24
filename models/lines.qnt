module linesOfAScreen {
  const SOFT_ENDS_ARE_KEPT: bool
  const GAPS_ARE_LEFT_OUT: bool
  const ROWS_THAT_COME_BACK_LEAVE_THE_HISTORY: bool
  const MOST_STEPS: int

  type Character = { number: int, cells: int }
  type Row = { characters: List[Character], endsSoftly: bool }
  type Terminal = {
    columns: int,
    history: List[Row],
    screen: List[Row],
    rowOfTheCursor: int,
    isOnTheAlternate: bool,
    steps: int,
  }
  type Act = { act: str, cells: int, columns: int, rows: int }

  pure val COLUMNS: Set[int] = 2.to(4)
  pure val ROWS: Set[int] = 1.to(3)
  pure val GAP: Character = { number: 0, cells: 1 }
  pure val CURSOR: Character = { number: -1, cells: 1 }
  pure val EMPTY_ROW: Row = { characters: [], endsSoftly: false }

  var terminal: Terminal
  var written: List[List[Character]]
  var last: Act

  pure def most(first: int, second: int): int = if (first > second) first else second

  pure def cellsOf(characters: List[Character]): int =
    characters.foldl(0, (sum, character) => sum + character.cells)

  pure def lastOf(rows: List[Row]): Row =
    if (rows.length() == 0) EMPTY_ROW else rows[rows.length() - 1]

  pure def without(characters: List[Character], left: Character): List[Character] =
    characters.select(character => character != left)

  pure def emptyRows(count: int): List[Row] =
    range(0, most(count, 0)).foldl([], (rows, _) => rows.append(EMPTY_ROW))

  pure def leavesAGap(row: Row): bool = {
    val characters = row.characters
    row.endsSoftly and characters.length() > 0 and characters[characters.length() - 1] == GAP
  }

  pure def withoutItsGap(row: Row): List[Character] =
    if (leavesAGap(row)) row.characters.slice(0, row.characters.length() - 1) else row.characters

  pure def addedToTheLast(
    lines: List[List[Character]], more: List[Character]
  ): List[List[Character]] =
    lines.replaceAt(lines.length() - 1, lines[lines.length() - 1].concat(more))

  pure def joined(rows: List[Row], part: (Row) => List[Character]): List[List[Character]] =
    rows.foldl({ lines: [], goesOn: false }, (before, row) => {
      lines:
        if (before.goesOn) addedToTheLast(before.lines, part(row))
        else before.lines.append(part(row)),
      goesOn: row.endsSoftly,
    }).lines

  pure def withoutEmptyLinesAtTheEnd(lines: List[List[Character]]): List[List[Character]] = {
    val end = lines.indices().fold(0, (highest, index) =>
      if (lines[index].length() > 0) most(highest, index + 1) else highest
    )
    lines.slice(0, end)
  }

  pure def textOf(rows: List[Row]): List[List[Character]] =
    withoutEmptyLinesAtTheEnd(joined(rows, withoutItsGap))

  pure def wrapped(line: List[Character], columns: int): List[Row] = {
    val parts = line.foldl([[]], (rows, character) => {
      val index = rows.length() - 1
      val used = cellsOf(rows[index])
      if (used + character.cells <= columns) rows.replaceAt(index, rows[index].append(character))
      else if (used < columns) rows.replaceAt(index, rows[index].append(GAP)).append([character])
      else rows.append([character])
    })
    range(0, parts.length()).foldl([], (rows, index) =>
      rows.append({ characters: parts[index], endsSoftly: index + 1 < parts.length() })
    )
  }

  pure def everyWrapped(lines: List[List[Character]], columns: int): List[Row] =
    lines.foldl([], (rows, line) => rows.concat(wrapped(line, columns)))

  pure def partThatIsWrappedAgain(row: Row): List[Character] =
    if (GAPS_ARE_LEFT_OUT) withoutItsGap(row) else row.characters

  pure def wrappedAgain(rows: List[Row], columns: int): List[Row] =
    everyWrapped(joined(rows, partThatIsWrappedAgain), columns)

  pure def asTheyLeave(rows: List[Row]): List[Row] =
    rows.foldl([], (left, row) =>
      left.append(if (SOFT_ENDS_ARE_KEPT) row else { ...row, endsSoftly: false })
    )

  pure def countThatGoesOnIntoTheScreen(history: List[Row]): int =
    if (not(lastOf(history).endsSoftly)) 0
    else history.length() - history.indices().fold(0, (first, index) =>
      if (index + 1 < history.length() and not(history[index].endsSoftly)) most(first, index + 1)
      else first
    )

  pure def isAWrapPending(from: Terminal): bool =
    cellsOf(from.screen[from.rowOfTheCursor].characters) == from.columns

  pure def rowsWithTheCursor(from: Terminal): List[Row] = {
    val row = from.screen[from.rowOfTheCursor]
    val standing =
      if (isAWrapPending(from)) row
      else { ...row, characters: row.characters.append(CURSOR) }
    from.screen.slice(0, from.rowOfTheCursor).append(standing)
  }

  pure def rowInWhichTheScreenBegins(pulled: List[Row], arranged: List[Row]): int = {
    val before = wrappedAgain(pulled, 1000).foldl(0, (sum, row) => sum + row.characters.length())
    val end = arranged.indices().fold(arranged.length() - 1, (first, index) =>
      if (not(arranged[index].endsSoftly) and index < first) index else first
    )
    def countUpTo(row) = arranged.slice(0, row + 1).foldl(0, (sum, other) =>
      sum + without(other.characters, GAP).length()
    )
    0.to(end).fold(end, (first, index) =>
      if (countUpTo(index) > before and index < first) index else first
    )
  }

  pure def atTheSize(from: Terminal, columns: int, rows: int): Terminal = {
    val isTheWidthOther = columns != from.columns
    val pulledCount = if (isTheWidthOther) countThatGoesOnIntoTheScreen(from.history) else 0
    val keptCount = from.history.length() - pulledCount
    val pulled = from.history.slice(keptCount, from.history.length())
    val kept = {
      val left = from.history.slice(0, keptCount)
      if (isTheWidthOther) wrappedAgain(left, columns) else left
    }
    val inUse = rowsWithTheCursor(from)
    val arranged = if (isTheWidthOther) wrappedAgain(pulled.concat(inUse), columns) else inUse
    val isTheLastRowInUse = from.rowOfTheCursor + 1 == from.screen.length()
    val tooMany = most(arranged.length() - rows, 0)
    val leaving =
      if (isTheLastRowInUse or pulledCount == 0) tooMany
      else most(tooMany, rowInWhichTheScreenBegins(pulled, arranged))
    val missing = if (isTheLastRowInUse) most(rows - arranged.length(), 0) else 0
    val comingBack = if (missing < kept.length()) missing else kept.length()
    val end = kept.length() - comingBack
    val stays = if (ROWS_THAT_COME_BACK_LEAVE_THE_HISTORY) kept.slice(0, end) else kept
    val withoutTheCursor = arranged.foldl([], (rowsBefore, row) =>
      rowsBefore.append({ ...row, characters: without(row.characters, CURSOR) })
    )
    val shown = kept.slice(end, kept.length())
      .concat(withoutTheCursor.slice(leaving, arranged.length()))
    {
      ...from,
      columns: columns,
      history: stays.concat(asTheyLeave(withoutTheCursor.slice(0, leaving))),
      screen: shown.concat(emptyRows(rows - shown.length())),
      rowOfTheCursor: comingBack + arranged.length() - 1 - leaving,
    }
  }

  pure def inTheNextRow(from: Terminal, goesOn: bool): Terminal = {
    val row = from.rowOfTheCursor
    val ended = from.screen.replaceAt(row, { ...from.screen[row], endsSoftly: goesOn })
    if (row + 1 < ended.length()) { ...from, screen: ended, rowOfTheCursor: row + 1 }
    else {
      ...from,
      history: from.history.concat(asTheyLeave(ended.slice(0, 1))),
      screen: ended.slice(1, ended.length()).append(EMPTY_ROW),
    }
  }

  pure def withACharacter(from: Terminal, character: Character): Terminal = {
    val row = from.rowOfTheCursor
    val characters = from.screen[row].characters
    val used = cellsOf(characters)
    val placed =
      if (used + character.cells <= from.columns) from
      else if (used == from.columns) inTheNextRow(from, true)
      else inTheNextRow({
        ...from,
        screen: from.screen.replaceAt(row, {
          characters: characters.append(GAP),
          endsSoftly: false,
        }),
      }, true)
    val place = placed.rowOfTheCursor
    val before = placed.screen[place]
    {
      ...placed,
      screen: placed.screen.replaceAt(place, {
        ...before,
        characters: before.characters.append(character),
      }),
    }
  }

  action begin(columns: int, rows: int): bool = all {
    terminal' = {
      columns: columns,
      history: [],
      screen: emptyRows(rows),
      rowOfTheCursor: 0,
      isOnTheAlternate: false,
      steps: 0,
    },
    written' = [[]],
    last' = { act: "begin", cells: 0, columns: columns, rows: rows },
  }

  action init = {
    nondet columns = COLUMNS.oneOf()
    nondet rows = ROWS.oneOf()
    begin(columns, rows)
  }

  action take(act: Act, after: Terminal, text: List[List[Character]]): bool = all {
    terminal.steps < MOST_STEPS,
    terminal' = { ...after, steps: terminal.steps + 1 },
    written' = text,
    last' = act,
  }

  action write(cells: int): bool = {
    val character = { number: terminal.steps + 1, cells: cells }
    all {
      not(terminal.isOnTheAlternate),
      take(
        { act: "write", cells: cells, columns: 0, rows: 0 },
        withACharacter(terminal, character),
        addedToTheLast(written, [character])
      ),
    }
  }

  action endTheLine: bool = all {
    not(terminal.isOnTheAlternate),
    take(
      { act: "endTheLine", cells: 0, columns: 0, rows: 0 },
      inTheNextRow(terminal, false),
      written.append([])
    ),
  }

  action resize(columns: int, rows: int): bool = all {
    columns != terminal.columns or rows != terminal.screen.length(),
    take(
      { act: "resize", cells: 0, columns: columns, rows: rows },
      atTheSize(terminal, columns, rows),
      written
    ),
  }

  action switch: bool = take(
    { act: "switch", cells: 0, columns: 0, rows: 0 },
    { ...terminal, isOnTheAlternate: not(terminal.isOnTheAlternate) },
    written
  )

  action step = any {
    nondet cells = Set(1, 2).oneOf()
    write(cells),
    endTheLine,
    nondet columns = COLUMNS.oneOf()
    nondet rows = ROWS.oneOf()
    resize(columns, rows),
    switch,
  }

  val safe: bool =
    textOf(terminal.history.concat(terminal.screen)) == withoutEmptyLinesAtTheEnd(written)

  def rowsOf(rows: List[Row]): List[List[int]] =
    rows.foldl([], (before, row) => before.append(
      withoutItsGap(row).foldl([], (numbers, character) => numbers.append(character.number))
    ))

  run threeLettersInTwoRows = begin(2, 2).then(3.reps(_ => write(1)))

  run aWideCharacterBehindTwoLetters = begin(3, 2).then(2.reps(_ => write(1))).then(write(2))

  run aLineIsInTheHistoryAndOnTheScreen = begin(2, 1).then(3.reps(_ => write(1)))

  run twoLinesAndOneRow =
    begin(3, 2).then(write(1)).then(endTheLine).then(write(1)).then(resize(3, 1))
}

module linesAsBuilt {
  import linesOfAScreen(
    SOFT_ENDS_ARE_KEPT = true,
    GAPS_ARE_LEFT_OUT = true,
    ROWS_THAT_COME_BACK_LEAVE_THE_HISTORY = true,
    MOST_STEPS = 6
  ).*

  run lineThatIsLongerThanARowGoesOnInTheNextTest =
    threeLettersInTwoRows
      .expect(rowsOf(terminal.screen) == [[1, 2], [3]] and terminal.screen[0].endsSoftly and safe)

  run fullRowAndAnEndOfTheLineLeaveNoEmptyRowTest =
    begin(2, 3).then(2.reps(_ => write(1))).then(endTheLine).then(write(1))
      .expect(rowsOf(terminal.screen) == [[1, 2], [4], []] and not(terminal.screen[0].endsSoftly))

  run lineIsWrappedAgainAtAnotherWidthTest =
    threeLettersInTwoRows.then(resize(4, 2))
      .expect(rowsOf(terminal.screen) == [[1, 2, 3], []] and safe)
      .then(resize(2, 2))
      .expect(rowsOf(terminal.screen) == [[1, 2], [3]] and safe)

  run wideCharacterLeavesAGapThatIsNotTextTest =
    aWideCharacterBehindTwoLetters
      .expect(rowsOf(terminal.screen) == [[1, 2], [3]] and leavesAGap(terminal.screen[0]))
      .then(resize(4, 2))
      .expect(rowsOf(terminal.screen) == [[1, 2, 3], []] and safe)

  run lineOfTheHistoryAndTheScreenIsJoinedTest =
    aLineIsInTheHistoryAndOnTheScreen
      .expect(rowsOf(terminal.history) == [[1, 2]] and rowsOf(terminal.screen) == [[3]] and safe)
      .then(resize(4, 1))
      .expect(terminal.history == [] and rowsOf(terminal.screen) == [[1, 2, 3]] and safe)

  run rowsComeBackWhenTheLastRowIsInUseTest =
    twoLinesAndOneRow
      .expect(rowsOf(terminal.history) == [[1]] and rowsOf(terminal.screen) == [[3]] and safe)
      .then(resize(3, 2))
      .expect(terminal.history == [] and rowsOf(terminal.screen) == [[1], [3]] and safe)

  run emptyRowsBelowTheTextGoFirstTest =
    begin(3, 3).then(write(1)).then(resize(3, 1))
      .expect(terminal.history == [] and rowsOf(terminal.screen) == [[1]] and safe)
      .then(resize(3, 3))
      .expect(rowsOf(terminal.screen) == [[1], [], []] and safe)

  run pendingWrapStaysBehindItsCharacterTest =
    begin(2, 2).then(2.reps(_ => write(1))).then(resize(3, 2)).then(write(1))
      .expect(rowsOf(terminal.screen) == [[1, 2, 4], []] and safe)

  run mainScreenFollowsTheSizeBehindTheAlternateTest =
    threeLettersInTwoRows.then(switch).then(resize(4, 2)).then(switch)
      .expect(rowsOf(terminal.screen) == [[1, 2, 3], []] and safe)

  run nothingIsWrittenOnTheMainScreenBehindTheAlternateTest =
    begin(2, 2).then(switch).then(write(1).fail())
}

module linesToReplay {
  import linesOfAScreen(
    SOFT_ENDS_ARE_KEPT = true,
    GAPS_ARE_LEFT_OUT = true,
    ROWS_THAT_COME_BACK_LEAVE_THE_HISTORY = true,
    MOST_STEPS = 1000
  ).*
}

module softEndsThatAreLost {
  import linesOfAScreen(
    SOFT_ENDS_ARE_KEPT = false,
    GAPS_ARE_LEFT_OUT = true,
    ROWS_THAT_COME_BACK_LEAVE_THE_HISTORY = true,
    MOST_STEPS = 6
  ).*

  run lineIsTwoLinesAfterItsFirstRowLeftTest =
    aLineIsInTheHistoryAndOnTheScreen.expect(not(safe))
}

module gapsThatAreKept {
  import linesOfAScreen(
    SOFT_ENDS_ARE_KEPT = true,
    GAPS_ARE_LEFT_OUT = false,
    ROWS_THAT_COME_BACK_LEAVE_THE_HISTORY = true,
    MOST_STEPS = 6
  ).*

  run gapStandsInTheTextAtAnotherWidthTest =
    aWideCharacterBehindTwoLetters.expect(safe).then(resize(4, 2)).expect(not(safe))
}

module rowsThatStayInTheHistory {
  import linesOfAScreen(
    SOFT_ENDS_ARE_KEPT = true,
    GAPS_ARE_LEFT_OUT = true,
    ROWS_THAT_COME_BACK_LEAVE_THE_HISTORY = false,
    MOST_STEPS = 6
  ).*

  run rowThatCameBackIsThereTwiceTest =
    twoLinesAndOneRow.expect(safe).then(resize(3, 2)).expect(not(safe))
}
