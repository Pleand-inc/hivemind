module following {
  const KEEPS_A_NOTE_OF_EACH_SESSION: bool
  const KEEPS_NOTES_UNTIL_THE_ANSWER: bool
  const TAKES_OUT_ONLY_WHAT_IT_NAMED: bool
  const NAMES_ALL_IN_ONE_REQUEST: bool
  const FORGETS_A_SESSION_THAT_STARTS: bool
  const LEAVES_A_NOTE_OF_THE_LATER_SESSION: bool
  const FORGETS_WHAT_WAS_REFUSED: bool

  type Request = { earlier: Set[int], later: int }
  type Hook = { phase: str, names: Set[int] }

  pure val FIRST: int = 0
  pure val SECOND: int = 1
  pure val THIRD: int = 2
  pure val SESSIONS: Set[int] = Set(FIRST, SECOND, THIRD)
  pure val NOT_BEGUN: Hook = { phase: "not begun", names: Set() }

  var window: int
  var notes: Set[int]
  var hooks: int -> Hook
  var underWay: Set[Request]
  var taken: Set[Request]
  var refused: Set[Request]
  var toldAsRefused: Set[int]
  var holder: int
  var goesOnElsewhere: bool

  pure def requestsOf(session: int, names: Set[int]): Set[Request] =
    if (names == Set()) Set()
    else if (NAMES_ALL_IN_ONE_REQUEST) Set({ earlier: names, later: session })
    else names.map(name => { earlier: Set(name), later: session })

  def isIn(session: int, phase: str): bool = hooks.get(session).phase == phase

  def isBeingPassedOn(session: int): bool = or {
    underWay.exists(request => session.in(request.earlier)),
    SESSIONS.exists(later => isIn(later, "read") and session.in(hooks.get(later).names)),
  }

  action hookGoesOn(session: int, hook: Hook): bool = hooks' = hooks.set(session, hook)

  def notesWithout(named: Set[int]): Set[int] =
    if (TAKES_OUT_ONLY_WHAT_IT_NAMED) notes.exclude(named) else Set()

  action nothingChangesAtTheServer = all {
    underWay' = underWay,
    taken' = taken,
    refused' = refused,
    holder' = holder,
  }

  action nothingChangesInTheWindows = all {
    window' = window,
    goesOnElsewhere' = goesOnElsewhere,
    toldAsRefused' = toldAsRefused,
  }

  action nothingChangesOnTheComputer = all {
    hooks' = hooks,
    notes' = notes,
    nothingChangesInTheWindows,
  }

  action init = all {
    window' = FIRST,
    notes' = Set(),
    hooks' = SESSIONS.mapBy(_ => NOT_BEGUN),
    underWay' = Set(),
    taken' = Set(),
    refused' = Set(),
    toldAsRefused' = Set(),
    holder' = FIRST,
    goesOnElsewhere' = false,
  }

  action clear = all {
    window < THIRD,
    notes' = if (KEEPS_A_NOTE_OF_EACH_SESSION) notes.union(Set(window)) else Set(window),
    window' = window + 1,
    hookGoesOn(window + 1, { phase: "begun", names: Set() }),
    nothingChangesAtTheServer,
    goesOnElsewhere' = goesOnElsewhere,
    toldAsRefused' = toldAsRefused,
  }

  action read(session: int): bool = all {
    isIn(session, "begun"),
    hookGoesOn(session, { phase: "read", names: notes.exclude(Set(session)) }),
    notes' =
      if (not(KEEPS_NOTES_UNTIL_THE_ANSWER)) Set()
      else if (LEAVES_A_NOTE_OF_THE_LATER_SESSION) notes
      else notes.exclude(Set(session)),
    nothingChangesAtTheServer,
    nothingChangesInTheWindows,
  }

  action send(session: int): bool = {
    val hook = hooks.get(session)
    all {
      isIn(session, "read"),
      hookGoesOn(session, { ...hook, phase: "asking" }),
      underWay' = underWay.union(requestsOf(session, hook.names)),
      taken' = taken,
      refused' = refused,
      holder' = holder,
      notes' = notes,
      nothingChangesInTheWindows,
    }
  }

  action take(request: Request): bool = all {
    request.in(underWay),
    underWay' = underWay.exclude(Set(request)),
    taken' = taken.union(Set(request)),
    refused' = refused,
    holder' = if (holder.in(request.earlier)) request.later else holder,
    nothingChangesOnTheComputer,
  }

  action refuse(request: Request): bool = all {
    request.in(underWay),
    underWay' = underWay.exclude(Set(request)),
    taken' = taken,
    refused' = refused.union(Set(request)),
    holder' = holder,
    nothingChangesOnTheComputer,
  }

  action lose(request: Request): bool = all {
    request.in(underWay),
    underWay' = underWay.exclude(Set(request)),
    taken' = taken,
    refused' = refused,
    holder' = holder,
    nothingChangesOnTheComputer,
  }

  action getTheAnswer(session: int): bool = {
    val hook = hooks.get(session)
    all {
      isIn(session, "asking"),
      requestsOf(session, hook.names).subseteq(taken),
      hookGoesOn(session, { ...hook, phase: "passed on" }),
      notes' = notesWithout(hook.names),
      nothingChangesAtTheServer,
      nothingChangesInTheWindows,
    }
  }

  action getTheRefusal(session: int): bool = {
    val hook = hooks.get(session)
    all {
      isIn(session, "asking"),
      requestsOf(session, hook.names).intersect(refused) != Set(),
      hookGoesOn(session, { ...hook, phase: "refused" }),
      notes' = if (FORGETS_WHAT_WAS_REFUSED) notesWithout(hook.names) else notes,
      toldAsRefused' = toldAsRefused.union(hook.names),
      window' = window,
      goesOnElsewhere' = goesOnElsewhere,
      nothingChangesAtTheServer,
    }
  }

  action giveUp(session: int): bool = all {
    isIn(session, "asking"),
    hookGoesOn(session, { ...hooks.get(session), phase: "gave up" }),
    notes' = notes,
    nothingChangesAtTheServer,
    nothingChangesInTheWindows,
  }

  action stopAtAnyPoint(session: int): bool = all {
    hooks.get(session).phase.in(Set("begun", "read", "asking")),
    hookGoesOn(session, { ...hooks.get(session), phase: "stopped" }),
    notes' = notes,
    nothingChangesAtTheServer,
    nothingChangesInTheWindows,
  }

  action resumeTheFirstElsewhere = all {
    window != FIRST,
    not(goesOnElsewhere),
    holder == FIRST,
    not(isBeingPassedOn(FIRST)),
    window' = window,
    goesOnElsewhere' = true,
    toldAsRefused' = toldAsRefused,
    notes' = if (FORGETS_A_SESSION_THAT_STARTS) notes.exclude(Set(FIRST)) else notes,
    hooks' = hooks,
    nothingChangesAtTheServer,
  }

  action step = {
    nondet session = SESSIONS.oneOf()
    any {
      clear,
      read(session),
      send(session),
      nondet arrived = underWay.oneOf()
      take(arrived),
      nondet unwanted = underWay.oneOf()
      refuse(unwanted),
      nondet lost = underWay.oneOf()
      lose(lost),
      getTheAnswer(session),
      getTheRefusal(session),
      giveUp(session),
      stopAtAnyPoint(session),
      resumeTheFirstElsewhere,
    }
  }

  val keepsTheWorkInReach: bool = or {
    holder == window,
    holder.in(notes),
    holder.in(toldAsRefused),
    holder == FIRST and goesOnElsewhere,
  }

  val namesNoRefusedSessionAgain: bool = notes.intersect(toldAsRefused) == Set()

  val saysPassedOnOnlyWhenItWas: bool =
    SESSIONS.forall(session =>
      isIn(session, "passed on") implies not(holder.in(hooks.get(session).names))
    )

  val takesNothingFromASessionThatGoesOn: bool =
    goesOnElsewhere implies holder == FIRST

  val safe: bool = and {
    keepsTheWorkInReach,
    namesNoRefusedSessionAgain,
    saysPassedOnOnlyWhenItWas,
    takesNothingFromASessionThatGoesOn,
  }

  pure def following(earlier: Set[int], later: int): Request = { earlier: earlier, later: later }

  run readAndSent(session: int): bool = read(session).then(send(session))
}

module asBuilt {
  import following(
    KEEPS_A_NOTE_OF_EACH_SESSION = true,
    KEEPS_NOTES_UNTIL_THE_ANSWER = true,
    TAKES_OUT_ONLY_WHAT_IT_NAMED = true,
    NAMES_ALL_IN_ONE_REQUEST = true,
    FORGETS_A_SESSION_THAT_STARTS = true,
    LEAVES_A_NOTE_OF_THE_LATER_SESSION = true,
    FORGETS_WHAT_WAS_REFUSED = true
  ).*

  run theNextSessionHoldsTheWorkAndNoNoteIsLeftTest =
    init
      .then(clear)
      .then(readAndSent(SECOND))
      .then(take(following(Set(FIRST), SECOND)))
      .then(getTheAnswer(SECOND))
      .expect(holder == SECOND and notes == Set() and safe)

  run aRequestThatArrivesAfterTheOneOfTheNextClearMovesNothingTest =
    init
      .then(clear)
      .then(readAndSent(SECOND))
      .then(clear)
      .then(stopAtAnyPoint(SECOND))
      .then(readAndSent(THIRD))
      .then(take(following(Set(FIRST, SECOND), THIRD)))
      .then(take(following(Set(FIRST), SECOND)))
      .then(getTheAnswer(THIRD))
      .expect(holder == THIRD and notes == Set() and safe)

  run aWorkThatWasNotPassedOnComesWithTheNextClearTest =
    init
      .then(clear)
      .then(readAndSent(SECOND))
      .then(lose(following(Set(FIRST), SECOND)))
      .then(giveUp(SECOND))
      .then(clear)
      .then(readAndSent(THIRD))
      .then(take(following(Set(FIRST, SECOND), THIRD)))
      .then(getTheAnswer(THIRD))
      .expect(holder == THIRD and notes == Set() and safe)

  run aRefusedSessionIsToldAndNamedNoMoreTest =
    init
      .then(clear)
      .then(readAndSent(SECOND))
      .then(refuse(following(Set(FIRST), SECOND)))
      .then(getTheRefusal(SECOND))
      .expect(holder == FIRST and toldAsRefused == Set(FIRST) and notes == Set())
      .then(clear)
      .then(readAndSent(THIRD))
      .expect(underWay == Set(following(Set(SECOND), THIRD)) and safe)

  run aClearedSessionThatGoesOnElsewhereKeepsItsWorkTest =
    init
      .then(clear)
      .then(stopAtAnyPoint(SECOND))
      .then(resumeTheFirstElsewhere)
      .then(clear)
      .then(readAndSent(THIRD))
      .then(take(following(Set(SECOND), THIRD)))
      .then(getTheAnswer(THIRD))
      .expect(holder == FIRST and safe)
}

module keepsOneNote {
  import following(
    KEEPS_A_NOTE_OF_EACH_SESSION = false,
    KEEPS_NOTES_UNTIL_THE_ANSWER = true,
    TAKES_OUT_ONLY_WHAT_IT_NAMED = true,
    NAMES_ALL_IN_ONE_REQUEST = true,
    FORGETS_A_SESSION_THAT_STARTS = true,
    LEAVES_A_NOTE_OF_THE_LATER_SESSION = true,
    FORGETS_WHAT_WAS_REFUSED = true
  ).*

  run theSecondClearWritesOverTheNoteOfTheFirstTest =
    init
      .then(clear)
      .then(stopAtAnyPoint(SECOND))
      .then(clear)
      .expect(holder == FIRST and not(keepsTheWorkInReach))
}

module takesTheNoteOutBeforeTheAnswer {
  import following(
    KEEPS_A_NOTE_OF_EACH_SESSION = true,
    KEEPS_NOTES_UNTIL_THE_ANSWER = false,
    TAKES_OUT_ONLY_WHAT_IT_NAMED = true,
    NAMES_ALL_IN_ONE_REQUEST = true,
    FORGETS_A_SESSION_THAT_STARTS = true,
    LEAVES_A_NOTE_OF_THE_LATER_SESSION = true,
    FORGETS_WHAT_WAS_REFUSED = true
  ).*

  run aHookThatStopsTakesTheNoteWithItTest =
    init
      .then(clear)
      .then(read(SECOND))
      .then(stopAtAnyPoint(SECOND))
      .expect(holder == FIRST and not(keepsTheWorkInReach))
}

module takesOutEachNote {
  import following(
    KEEPS_A_NOTE_OF_EACH_SESSION = true,
    KEEPS_NOTES_UNTIL_THE_ANSWER = true,
    TAKES_OUT_ONLY_WHAT_IT_NAMED = false,
    NAMES_ALL_IN_ONE_REQUEST = true,
    FORGETS_A_SESSION_THAT_STARTS = true,
    LEAVES_A_NOTE_OF_THE_LATER_SESSION = true,
    FORGETS_WHAT_WAS_REFUSED = true
  ).*

  run theFirstHookTakesTheNoteOfTheSecondClearTest =
    init
      .then(clear)
      .then(readAndSent(SECOND))
      .then(take(following(Set(FIRST), SECOND)))
      .then(clear)
      .then(getTheAnswer(SECOND))
      .expect(holder == SECOND and not(keepsTheWorkInReach))
}

module namesEachInARequestOfItsOwn {
  import following(
    KEEPS_A_NOTE_OF_EACH_SESSION = true,
    KEEPS_NOTES_UNTIL_THE_ANSWER = true,
    TAKES_OUT_ONLY_WHAT_IT_NAMED = true,
    NAMES_ALL_IN_ONE_REQUEST = false,
    FORGETS_A_SESSION_THAT_STARTS = true,
    LEAVES_A_NOTE_OF_THE_LATER_SESSION = true,
    FORGETS_WHAT_WAS_REFUSED = true
  ).*

  run theLateRequestOfTheFirstHookComesBetweenTheTwoTest =
    init
      .then(clear)
      .then(readAndSent(SECOND))
      .then(clear)
      .then(stopAtAnyPoint(SECOND))
      .then(readAndSent(THIRD))
      .then(take(following(Set(SECOND), THIRD)))
      .then(take(following(Set(FIRST), SECOND)))
      .then(take(following(Set(FIRST), THIRD)))
      .then(getTheAnswer(THIRD))
      .expect(holder == SECOND and not(keepsTheWorkInReach) and not(saysPassedOnOnlyWhenItWas))
}

module takesOutTheNoteOfTheLaterSession {
  import following(
    KEEPS_A_NOTE_OF_EACH_SESSION = true,
    KEEPS_NOTES_UNTIL_THE_ANSWER = true,
    TAKES_OUT_ONLY_WHAT_IT_NAMED = true,
    NAMES_ALL_IN_ONE_REQUEST = true,
    FORGETS_A_SESSION_THAT_STARTS = true,
    LEAVES_A_NOTE_OF_THE_LATER_SESSION = false,
    FORGETS_WHAT_WAS_REFUSED = true
  ).*

  run aSlowStartTakesTheNoteOfTheClearAfterItTest =
    init
      .then(clear)
      .then(clear)
      .then(readAndSent(SECOND))
      .then(take(following(Set(FIRST), SECOND)))
      .expect(holder == SECOND and not(keepsTheWorkInReach))
}

module keepsTheNoteOfASessionThatStarts {
  import following(
    KEEPS_A_NOTE_OF_EACH_SESSION = true,
    KEEPS_NOTES_UNTIL_THE_ANSWER = true,
    TAKES_OUT_ONLY_WHAT_IT_NAMED = true,
    NAMES_ALL_IN_ONE_REQUEST = true,
    FORGETS_A_SESSION_THAT_STARTS = false,
    LEAVES_A_NOTE_OF_THE_LATER_SESSION = true,
    FORGETS_WHAT_WAS_REFUSED = true
  ).*

  run theNextClearTakesTheWorkFromTheSessionThatGoesOnTest =
    init
      .then(clear)
      .then(stopAtAnyPoint(SECOND))
      .then(resumeTheFirstElsewhere)
      .then(clear)
      .then(readAndSent(THIRD))
      .then(take(following(Set(FIRST, SECOND), THIRD)))
      .expect(holder == THIRD and not(takesNothingFromASessionThatGoesOn))
}

module keepsTheNotesAfterARefusal {
  import following(
    KEEPS_A_NOTE_OF_EACH_SESSION = true,
    KEEPS_NOTES_UNTIL_THE_ANSWER = true,
    TAKES_OUT_ONLY_WHAT_IT_NAMED = true,
    NAMES_ALL_IN_ONE_REQUEST = true,
    FORGETS_A_SESSION_THAT_STARTS = true,
    LEAVES_A_NOTE_OF_THE_LATER_SESSION = true,
    FORGETS_WHAT_WAS_REFUSED = false
  ).*

  run theNextClearNamesTheRefusedSessionAgainTest =
    init
      .then(clear)
      .then(readAndSent(SECOND))
      .then(refuse(following(Set(FIRST), SECOND)))
      .then(getTheRefusal(SECOND))
      .then(clear)
      .then(readAndSent(THIRD))
      .expect(
        underWay == Set(following(Set(FIRST, SECOND), THIRD)) and not(namesNoRefusedSessionAgain)
      )
}
