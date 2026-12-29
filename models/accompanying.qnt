module accompanying {
  const CONCURRENT: int
  const LOCKS_THE_RUN: bool
  const READS_THE_PAUSE_AGAIN: bool
  const LOOKS_RIGHT_BEFORE_A_ROUND: bool
  const COUNTS_UNDER_THE_LOCK: bool
  const READS_THE_RECORDS_UNDER_THE_LOCK: bool
  const LOOKS_FOR_THE_PROCESS: bool
  const LEAVES_THE_FILE_TO_THE_HOOK: bool

  type Asker = {
    phase: str,
    work: int,
    hasItsFile: bool,
    isRemoved: bool,
    sawRoom: bool,
    sawItsWork: bool,
  }

  pure val FIRST: str = "first session"
  pure val SECOND: str = "second session"
  pure val OF_A_WORK: str = "session of the first work"
  pure val RUN: str = "run"

  pure val OPENED_BY_A_PERSON: Set[str] = Set(FIRST, SECOND)
  pure val SESSIONS: Set[str] = OPENED_BY_A_PERSON.union(Set(OF_A_WORK))
  pure val ASKERS: Set[str] = SESSIONS.union(Set(RUN))

  pure val WORKS: int = 3
  pure val NO_WORK: int = -1
  pure val FIRST_WORK: int = 0

  pure val NOBODY: Asker = {
    phase: "off",
    work: NO_WORK,
    hasItsFile: false,
    isRemoved: false,
    sawRoom: true,
    sawItsWork: false,
  }

  pure val PHASES_OF_A_ROUND: Set[str] = Set("asking", "opening", "telling")
  pure val PHASES_WITH_THE_LOCK: Set[str] = PHASES_OF_A_ROUND.union(Set("waiting"))

  var sessions: str -> str
  var askers: str -> Asker
  var works: List[str]
  var pauseIsOver: bool
  var broken: Set[str]

  pure def stateOf(work: int, known: List[str]): str =
    if (work < known.length()) known[work] else "not given"

  pure def countAtWork(known: List[str]): int =
    known.select(state => state == "at work").length()

  pure def withoutStartsThatWereCutOff(known: List[str]): List[str] =
    known.foldl([], (done, state) => done.append(if (state == "starting") "lost" else state))

  pure def when(isSo: bool, fault: str): Set[str] = if (isSo) Set(fault) else Set()

  def hasRoom: bool = countAtWork(works) < CONCURRENT

  def isIn(who: str, phase: str): bool = askers.get(who).phase == phase

  def isInARound(who: str): bool = askers.get(who).phase.in(PHASES_OF_A_ROUND)

  def theLockIsFree: bool =
    LOCKS_THE_RUN implies not(ASKERS.exists(who => askers.get(who).phase.in(PHASES_WITH_THE_LOCK)))

  def isOpen(session: str): bool = sessions.get(session) == "open"

  def isNamedInARecord(session: str): bool =
    session == OF_A_WORK and stateOf(FIRST_WORK, works).in(Set("at work", "ended"))

  def isBeingOpenedFor(session: str): bool =
    session == OF_A_WORK and ASKERS.exists(who =>
      isIn(who, "opening") and askers.get(who).work == FIRST_WORK
    )

  def goesOn(session: str): bool =
    askers.get(session).hasItsFile and (LOOKS_FOR_THE_PROCESS implies isOpen(session))

  def knowsItsWork(session: str): bool =
    if (READS_THE_RECORDS_UNDER_THE_LOCK) isNamedInARecord(session)
    else askers.get(session).sawItsWork

  def findsRoom(session: str): bool =
    if (COUNTS_UNDER_THE_LOCK) hasRoom else askers.get(session).sawRoom

  action leaveTheSessions = all { sessions' = sessions }

  action leaveTheDisk = all {
    works' = works,
    pauseIsOver' = pauseIsOver,
  }

  action breakNothing = all { broken' = broken }

  action become(who: str, after: Asker): bool = all { askers' = askers.set(who, after) }

  action init = all {
    sessions' = SESSIONS.mapBy(_ => "not yet"),
    askers' = ASKERS.mapBy(_ => NOBODY),
    works' = [],
    pauseIsOver' = true,
    broken' = Set(),
  }

  action becomeOfASession(session: str, state: str): bool = all {
    sessions' = sessions.set(session, state),
    askers' = askers,
    leaveTheDisk,
    breakNothing,
  }

  action open(session: str): bool = all {
    sessions.get(session) == "not yet",
    session == OF_A_WORK implies stateOf(FIRST_WORK, works).in(Set("starting", "lost")),
    becomeOfASession(session, "open"),
  }

  action close(session: str): bool = all {
    isOpen(session),
    becomeOfASession(session, "closed"),
  }

  action letThePauseGoBy = all {
    not(pauseIsOver),
    leaveTheSessions,
    askers' = askers,
    works' = works,
    pauseIsOver' = true,
    breakNothing,
  }

  action endTheWork(work: int): bool = all {
    stateOf(work, works) == "at work",
    leaveTheSessions,
    askers' = askers,
    works' = works.replaceAt(work, "ended"),
    pauseIsOver' = pauseIsOver,
    breakNothing,
  }

  action becomeOfAnAsker(who: str, after: Asker): bool = all {
    leaveTheSessions,
    become(who, after),
    leaveTheDisk,
    breakNothing,
  }

  action runTheHook(session: str): bool = all {
    isOpen(session),
    isIn(session, "off"),
    becomeOfAnAsker(session, { ...NOBODY, phase: "starting", hasItsFile: true }),
  }

  action removeTheHook = all {
    SESSIONS.exists(session => askers.get(session).hasItsFile),
    leaveTheSessions,
    askers' = askers.keys().mapBy(who =>
      if (askers.get(who).hasItsFile) { ...askers.get(who), hasItsFile: false, isRemoved: true }
      else askers.get(who)
    ),
    leaveTheDisk,
    breakNothing,
  }

  action beginToAccompany(session: str): bool = {
    val companion = askers.get(session)
    all {
      companion.phase == "starting",
      becomeOfAnAsker(session,
        if (companion.hasItsFile or not(LEAVES_THE_FILE_TO_THE_HOOK))
          { ...companion, phase: "resting", hasItsFile: true }
        else NOBODY
      ),
    }
  }

  action look(session: str): bool = {
    val companion = askers.get(session)
    all {
      companion.phase == "resting",
      leaveTheSessions,
      become(session,
        if (not(goesOn(session))) NOBODY
        else if (not(pauseIsOver)) companion
        else {
          ...companion,
          phase: "due",
          sawRoom: COUNTS_UNDER_THE_LOCK or hasRoom,
          sawItsWork: not(READS_THE_RECORDS_UNDER_THE_LOCK) and isNamedInARecord(session),
        }
      ),
      leaveTheDisk,
      broken' = broken.union(when(goesOn(session) and not(isOpen(session)), "outlives a session")),
    }
  }

  action lockTheRun(session: str): bool = {
    val companion = askers.get(session)
    val isStillDue = READS_THE_PAUSE_AGAIN implies pauseIsOver
    all {
      companion.phase == "due",
      becomeOfAnAsker(session,
        if (not(theLockIsFree) or not(isStillDue))
          { ...companion, phase: "resting", sawRoom: true, sawItsWork: false }
        else if (knowsItsWork(session)) NOBODY
        else { ...companion, phase: "waiting" }
      ),
    }
  }

  action endInsteadOfARound(session: str): bool = all {
    isIn(session, "waiting"),
    knowsItsWork(session) or (LOOKS_RIGHT_BEFORE_A_ROUND and not(goesOn(session))),
    becomeOfAnAsker(session, NOBODY),
  }

  action beginARound(session: str): bool = {
    val companion = askers.get(session)
    all {
      companion.phase == "waiting",
      not(knowsItsWork(session)),
      LOOKS_RIGHT_BEFORE_A_ROUND implies goesOn(session),
      leaveTheSessions,
      become(session, { ...companion, phase: if (findsRoom(session)) "asking" else "telling" }),
      works' = withoutStartsThatWereCutOff(works),
      pauseIsOver' = false,
      broken' = Set(
        when(not(pauseIsOver), "asks in a pause"),
        when(not(isOpen(session)), "asks without a session"),
        when(isNamedInARecord(session) or isBeingOpenedFor(session), "asks for the session of a work"),
        when(companion.isRemoved, "asks after the removal")
      ).flatten().union(broken),
    }
  }

  action beginARun = all {
    isIn(RUN, "off"),
    theLockIsFree,
    leaveTheSessions,
    become(RUN, { ...NOBODY, phase: "asking" }),
    works' = withoutStartsThatWereCutOff(works),
    pauseIsOver' = pauseIsOver,
    breakNothing,
  }

  action getNoWork(who: str): bool = all {
    isIn(who, "asking"),
    becomeOfAnAsker(who, { ...askers.get(who), phase: "telling" }),
  }

  action getAWork(who: str): bool = all {
    isIn(who, "asking"),
    works.length() < WORKS,
    leaveTheSessions,
    become(who, { ...askers.get(who), phase: "opening", work: works.length() }),
    works' = works.append("starting"),
    pauseIsOver' = pauseIsOver,
    breakNothing,
  }

  action endTheStart(who: str, state: str): bool = {
    val asker = askers.get(who)
    all {
      asker.phase == "opening",
      state == "at work" and asker.work == FIRST_WORK implies sessions.get(OF_A_WORK) != "not yet",
      leaveTheSessions,
      become(who, { ...asker, phase: "telling", work: NO_WORK }),
      works' = works.replaceAt(asker.work, state),
      pauseIsOver' = pauseIsOver,
      broken' = broken.union(
        when(who != RUN and state == "at work" and not(hasRoom), "starts more than allowed")
      ),
    }
  }

  action endTheRound(who: str): bool = all {
    isIn(who, "telling"),
    leaveTheSessions,
    become(who,
      if (who == RUN) NOBODY
      else { ...askers.get(who), phase: "resting", sawRoom: true, sawItsWork: false }
    ),
    works' = works,
    pauseIsOver' = (who == RUN and pauseIsOver),
    breakNothing,
  }

  action kill(who: str): bool = all {
    not(isIn(who, "off")),
    becomeOfAnAsker(who, NOBODY),
  }

  action accompany(session: str): bool = any {
    runTheHook(session),
    beginToAccompany(session),
    look(session),
    lockTheRun(session),
    endInsteadOfARound(session),
    beginARound(session),
  }

  action takeWork(who: str): bool = any {
    getNoWork(who),
    getAWork(who),
    endTheStart(who, "at work"),
    endTheStart(who, "lost"),
    endTheRound(who),
    kill(who),
  }

  action step = any {
    letThePauseGoBy,
    removeTheHook,
    beginARun,
    nondet opened = SESSIONS.oneOf()
    open(opened),
    nondet closed = SESSIONS.oneOf()
    close(closed),
    nondet work = FIRST_WORK.to(WORKS - 1).oneOf()
    endTheWork(work),
    nondet session = SESSIONS.oneOf()
    accompany(session),
    nondet who = ASKERS.oneOf()
    takeWork(who),
  }

  val asksOneAtATime: bool = ASKERS.filter(isInARound).size() <= 1

  val keepsThePause: bool = not("asks in a pause".in(broken))

  val asksBesideASession: bool = not("asks without a session".in(broken))

  val startsNoMoreThanAllowed: bool = not("starts more than allowed".in(broken))

  val asksForNoWorkOfItsOwn: bool = not("asks for the session of a work".in(broken))

  val outlivesNoSession: bool = not("outlives a session".in(broken))

  val asksNothingAfterTheRemoval: bool = not("asks after the removal".in(broken))

  val safe: bool = and {
    asksOneAtATime,
    keepsThePause,
    asksBesideASession,
    startsNoMoreThanAllowed,
    asksForNoWorkOfItsOwn,
    outlivesNoSession,
    asksNothingAfterTheRemoval,
  }

  run accompanied(session: str): bool = runTheHook(session).then(beginToAccompany(session))

  run waitsForItsTurn(session: str): bool = look(session).then(lockTheRun(session))

  run asks(session: str): bool = waitsForItsTurn(session).then(beginARound(session))

  run getsNothing(who: str): bool = getNoWork(who).then(endTheRound(who))

  run startsTheFirstWork(who: str): bool =
    getAWork(who).then(open(OF_A_WORK)).then(endTheStart(who, "at work")).then(endTheRound(who))

  run startsAnotherWork(who: str): bool =
    getAWork(who).then(endTheStart(who, "at work")).then(endTheRound(who))

  run oneIsOpen = init.then(open(FIRST)).then(accompanied(FIRST))

  run bothAreOpen = oneIsOpen.then(open(SECOND)).then(accompanied(SECOND))
}

module asBuilt {
  import accompanying(
    CONCURRENT = 1,
    LOCKS_THE_RUN = true,
    READS_THE_PAUSE_AGAIN = true,
    LOOKS_RIGHT_BEFORE_A_ROUND = true,
    COUNTS_UNDER_THE_LOCK = true,
    READS_THE_RECORDS_UNDER_THE_LOCK = true,
    LOOKS_FOR_THE_PROCESS = true,
    LEAVES_THE_FILE_TO_THE_HOOK = true
  ).*

  run theSecondAsksAfterTheSessionOfTheFirstWasClosedTest =
    bothAreOpen
      .then(asks(FIRST))
      .then(getsNothing(FIRST))
      .then(close(FIRST))
      .then(look(FIRST))
      .then(look(SECOND))
      .expect(isIn(FIRST, "off") and isIn(SECOND, "resting"))
      .then(letThePauseGoBy)
      .then(asks(SECOND))
      .expect(isIn(SECOND, "asking") and safe)

  run theSecondAsksAfterTheFirstWasKilledInTheMiddleOfARoundTest =
    bothAreOpen
      .then(asks(FIRST))
      .then(getAWork(FIRST))
      .then(kill(FIRST))
      .then(look(SECOND))
      .expect(isIn(SECOND, "resting"))
      .then(letThePauseGoBy)
      .then(asks(SECOND))
      .expect(isIn(SECOND, "asking") and works == ["lost"] and safe)

  run theCompanionOfTheSessionOfAWorkEndsWithoutARoundTest =
    oneIsOpen
      .then(asks(FIRST))
      .then(getAWork(FIRST))
      .then(open(OF_A_WORK))
      .then(accompanied(OF_A_WORK))
      .then(letThePauseGoBy)
      .then(look(OF_A_WORK))
      .then(lockTheRun(OF_A_WORK))
      .expect(isIn(OF_A_WORK, "resting"))
      .then(endTheStart(FIRST, "at work"))
      .then(endTheRound(FIRST))
      .then(letThePauseGoBy)
      .then(look(OF_A_WORK))
      .then(lockTheRun(OF_A_WORK))
      .expect(isIn(OF_A_WORK, "off") and isOpen(OF_A_WORK) and safe)

  run noWorkIsAskedForUntilTheOneAtWorkEndedTest =
    oneIsOpen
      .then(asks(FIRST))
      .then(startsTheFirstWork(FIRST))
      .then(letThePauseGoBy)
      .then(asks(FIRST))
      .expect(isIn(FIRST, "telling"))
      .then(endTheRound(FIRST))
      .then(endTheWork(FIRST_WORK))
      .then(letThePauseGoBy)
      .then(asks(FIRST))
      .expect(isIn(FIRST, "asking") and safe)

  run aRunAsksWhileEnoughSessionsAreAtWorkTest =
    init
      .then(beginARun)
      .then(startsTheFirstWork(RUN))
      .then(beginARun)
      .then(startsAnotherWork(RUN))
      .expect(works == ["at work", "at work"] and pauseIsOver and safe)

  run aRoundThatWaitsForItsTurnEndsAfterTheRemovalTest =
    oneIsOpen
      .then(waitsForItsTurn(FIRST))
      .then(removeTheHook)
      .then(endInsteadOfARound(FIRST))
      .expect(isIn(FIRST, "off") and isOpen(FIRST) and theLockIsFree and safe)

  run aCompanionThatAHookIsStartingEndsAfterTheRemovalTest =
    init
      .then(open(FIRST))
      .then(runTheHook(FIRST))
      .then(removeTheHook)
      .then(beginToAccompany(FIRST))
      .expect(isIn(FIRST, "off") and safe)

  run aSessionTakesWorkAgainAfterTheHookWasPutInAgainTest =
    oneIsOpen
      .then(removeTheHook)
      .then(look(FIRST))
      .then(accompanied(FIRST))
      .then(asks(FIRST))
      .expect(isIn(FIRST, "asking") and safe)
}

module asBuiltForTwo {
  import accompanying(
    CONCURRENT = 2,
    LOCKS_THE_RUN = true,
    READS_THE_PAUSE_AGAIN = true,
    LOOKS_RIGHT_BEFORE_A_ROUND = true,
    COUNTS_UNDER_THE_LOCK = true,
    READS_THE_RECORDS_UNDER_THE_LOCK = true,
    LOOKS_FOR_THE_PROCESS = true,
    LEAVES_THE_FILE_TO_THE_HOOK = true
  ).*

  run twoOfThreeWorksAreTakenUntilOneEndedTest =
    oneIsOpen
      .then(asks(FIRST))
      .then(startsTheFirstWork(FIRST))
      .then(letThePauseGoBy)
      .then(asks(FIRST))
      .then(startsAnotherWork(FIRST))
      .then(letThePauseGoBy)
      .then(asks(FIRST))
      .expect(isIn(FIRST, "telling"))
      .then(endTheRound(FIRST))
      .then(endTheWork(FIRST_WORK))
      .then(letThePauseGoBy)
      .then(asks(FIRST))
      .then(startsAnotherWork(FIRST))
      .expect(works == ["ended", "at work", "at work"] and safe)
}

module locksNoRun {
  import accompanying(
    CONCURRENT = 1,
    LOCKS_THE_RUN = false,
    READS_THE_PAUSE_AGAIN = true,
    LOOKS_RIGHT_BEFORE_A_ROUND = true,
    COUNTS_UNDER_THE_LOCK = true,
    READS_THE_RECORDS_UNDER_THE_LOCK = true,
    LOOKS_FOR_THE_PROCESS = true,
    LEAVES_THE_FILE_TO_THE_HOOK = true
  ).*

  run twoRoundsGoOnAtOnceTest =
    bothAreOpen
      .then(waitsForItsTurn(FIRST))
      .then(waitsForItsTurn(SECOND))
      .then(beginARound(FIRST))
      .then(beginARound(SECOND))
      .expect(not(asksOneAtATime))
}

module readsThePauseOnce {
  import accompanying(
    CONCURRENT = 1,
    LOCKS_THE_RUN = true,
    READS_THE_PAUSE_AGAIN = false,
    LOOKS_RIGHT_BEFORE_A_ROUND = true,
    COUNTS_UNDER_THE_LOCK = true,
    READS_THE_RECORDS_UNDER_THE_LOCK = true,
    LOOKS_FOR_THE_PROCESS = true,
    LEAVES_THE_FILE_TO_THE_HOOK = true
  ).*

  run aRoundFollowsAnotherAtOnceTest =
    bothAreOpen
      .then(look(SECOND))
      .then(asks(FIRST))
      .then(getsNothing(FIRST))
      .then(lockTheRun(SECOND))
      .then(beginARound(SECOND))
      .expect(not(keepsThePause))
}

module looksOnlyBeforeItsTurn {
  import accompanying(
    CONCURRENT = 1,
    LOCKS_THE_RUN = true,
    READS_THE_PAUSE_AGAIN = true,
    LOOKS_RIGHT_BEFORE_A_ROUND = false,
    COUNTS_UNDER_THE_LOCK = true,
    READS_THE_RECORDS_UNDER_THE_LOCK = true,
    LOOKS_FOR_THE_PROCESS = true,
    LEAVES_THE_FILE_TO_THE_HOOK = true
  ).*

  run aRoundThatWaitedAsksAfterItsSessionEndedTest =
    oneIsOpen
      .then(waitsForItsTurn(FIRST))
      .then(close(FIRST))
      .then(beginARound(FIRST))
      .expect(not(asksBesideASession))

  run aRoundThatWaitedAsksAfterTheRemovalTest =
    oneIsOpen
      .then(waitsForItsTurn(FIRST))
      .then(removeTheHook)
      .then(beginARound(FIRST))
      .expect(not(asksNothingAfterTheRemoval))
}

module countsBeforeTheLock {
  import accompanying(
    CONCURRENT = 1,
    LOCKS_THE_RUN = true,
    READS_THE_PAUSE_AGAIN = true,
    LOOKS_RIGHT_BEFORE_A_ROUND = true,
    COUNTS_UNDER_THE_LOCK = false,
    READS_THE_RECORDS_UNDER_THE_LOCK = true,
    LOOKS_FOR_THE_PROCESS = true,
    LEAVES_THE_FILE_TO_THE_HOOK = true
  ).*

  run aRoundStartsASessionBesideThatOfARunTest =
    oneIsOpen
      .then(look(FIRST))
      .then(beginARun)
      .then(startsTheFirstWork(RUN))
      .then(lockTheRun(FIRST))
      .then(beginARound(FIRST))
      .then(startsAnotherWork(FIRST))
      .expect(not(startsNoMoreThanAllowed))
}

module readsTheRecordsBeforeTheLock {
  import accompanying(
    CONCURRENT = 1,
    LOCKS_THE_RUN = true,
    READS_THE_PAUSE_AGAIN = true,
    LOOKS_RIGHT_BEFORE_A_ROUND = true,
    COUNTS_UNDER_THE_LOCK = true,
    READS_THE_RECORDS_UNDER_THE_LOCK = false,
    LOOKS_FOR_THE_PROCESS = true,
    LEAVES_THE_FILE_TO_THE_HOOK = true
  ).*

  run theSessionOfAWorkAsksBecauseItLookedBeforeTheRecordTest =
    init
      .then(beginARun)
      .then(getAWork(RUN))
      .then(open(OF_A_WORK))
      .then(accompanied(OF_A_WORK))
      .then(look(OF_A_WORK))
      .then(endTheStart(RUN, "at work"))
      .then(endTheRound(RUN))
      .then(lockTheRun(OF_A_WORK))
      .then(beginARound(OF_A_WORK))
      .expect(not(asksForNoWorkOfItsOwn))
}

module looksForNoProcess {
  import accompanying(
    CONCURRENT = 1,
    LOCKS_THE_RUN = true,
    READS_THE_PAUSE_AGAIN = true,
    LOOKS_RIGHT_BEFORE_A_ROUND = true,
    COUNTS_UNDER_THE_LOCK = true,
    READS_THE_RECORDS_UNDER_THE_LOCK = true,
    LOOKS_FOR_THE_PROCESS = false,
    LEAVES_THE_FILE_TO_THE_HOOK = true
  ).*

  run aCompanionGoesOnAfterItsSessionTest =
    oneIsOpen.then(close(FIRST)).then(look(FIRST)).expect(not(outlivesNoSession))
}

module makesTheFileAnew {
  import accompanying(
    CONCURRENT = 1,
    LOCKS_THE_RUN = true,
    READS_THE_PAUSE_AGAIN = true,
    LOOKS_RIGHT_BEFORE_A_ROUND = true,
    COUNTS_UNDER_THE_LOCK = true,
    READS_THE_RECORDS_UNDER_THE_LOCK = true,
    LOOKS_FOR_THE_PROCESS = true,
    LEAVES_THE_FILE_TO_THE_HOOK = false
  ).*

  run aCompanionThatAHookIsStartingAsksAfterTheRemovalTest =
    init
      .then(open(FIRST))
      .then(runTheHook(FIRST))
      .then(removeTheHook)
      .then(beginToAccompany(FIRST))
      .then(asks(FIRST))
      .expect(not(asksNothingAfterTheRemoval))
}
