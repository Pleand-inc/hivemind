module watching {
  const LOOKS_THREE_TIMES: bool
  const READS_IN_ITS_TURN: bool
  const WRITES_THE_PROCESS_IN_ITS_TURN: bool
  const LOCKS_THE_SESSION: bool
  const COUNTS_ITS_TRIES: bool
  const STARTS_THE_MISSING: bool

  type Kept = { step: str, told: bool }
  type Record = { process: int, steps: List[Kept] }
  type Session = { state: str, process: int }
  type Watcher = {
    phase: str,
    process: int,
    isWritten: bool,
    looksWithoutIt: int,
    tries: int,
    looksAfterTheEnd: int,
  }
  type Teller = { phase: str, record: Record }

  pure val SESSION_ENDED: str = "session-ended"
  pure val COMPLETED: str = "work-completed"

  pure val WATCHERS: Set[str] = Set("watcher", "other watcher")
  pure val COMMAND: str = "command"
  pure val RUN: str = "run"
  pure val TELLERS: Set[str] = WATCHERS.union(Set(COMMAND, RUN))

  pure val LAST_PROCESS: int = 2
  pure val LOOKS_UNTIL_A_PROCESS_IS_REPLACED: int = 2
  pure val LOOKS: int = 3
  pure val TRIES: int = 5
  pure val PAST_THE_END: int = LOOKS + TRIES

  pure val NO_RECORD: Record = { process: 0, steps: [] }
  pure val NO_TELLER: Teller = { phase: "off", record: NO_RECORD }
  pure val NO_WATCHER: Watcher = {
    phase: "off",
    process: 0,
    isWritten: true,
    looksWithoutIt: 0,
    tries: 0,
    looksAfterTheEnd: 0,
  }

  var session: Session
  var disk: Record
  var lastProcessWritten: int
  var watchers: str -> Watcher
  var tellers: str -> Teller
  var underWay: Set[str]
  var heard: List[str]
  var runBeganAfterTheEnd: bool
  var aRunPutItRight: bool

  pure def looksThatConclude: int = if (LOOKS_THREE_TIMES) LOOKS else 1

  pure def oneMore(count: int, most: int): int = if (count < most) count + 1 else most

  pure def holds(record: Record, step: str): bool =
    record.steps.indices().exists(i => record.steps[i].step == step)

  pure def holdsAnEnd(record: Record): bool =
    holds(record, COMPLETED) or holds(record, SESSION_ENDED)

  pure def waiting(record: Record): List[Kept] = record.steps.select(kept => not(kept.told))

  pure def hasToTell(record: Record): bool =
    waiting(record) != [] or not(holdsAnEnd(record))

  pure def withKept(record: Record, step: str): Record =
    if (holds(record, step) or holds(record, COMPLETED)) record
    else { ...record, steps: record.steps.append({ step: step, told: false }) }

  pure def withTold(record: Record, step: str): Record = {
    ...record,
    steps: record.steps.foldl([], (done, kept) =>
      done.append(if (kept.step == step) { ...kept, told: true } else kept)
    ),
  }

  def isTelling(who: str): bool = tellers.get(who).phase.in(Set("telling", "asking"))

  def theTurnIsFree: bool = not(TELLERS.exists(isTelling))

  def isWatching(who: str): bool = watchers.get(who).phase == "watching"

  def theSessionIsLocked: bool = WATCHERS.exists(isWatching)

  def nothingRuns: bool = and {
    TELLERS.forall(who => tellers.get(who).phase == "off"),
    WATCHERS.forall(who => watchers.get(who).phase == "off"),
  }

  action leaveTheSession = all { session' = session }

  action leaveTheDisk = all {
    disk' = disk,
    lastProcessWritten' = lastProcessWritten,
  }

  action leaveTheServer = all {
    underWay' = underWay,
    heard' = heard,
  }

  action leaveWhatRunsDid = all {
    runBeganAfterTheEnd' = runBeganAfterTheEnd,
    aRunPutItRight' = aRunPutItRight,
  }

  action init = all {
    session' = { state: "lives", process: 1 },
    disk' = { process: 1, steps: [] },
    lastProcessWritten' = 1,
    watchers' = WATCHERS.mapBy(_ => NO_WATCHER),
    tellers' = TELLERS.mapBy(_ => NO_TELLER),
    underWay' = Set(),
    heard' = [],
    runBeganAfterTheEnd' = false,
    aRunPutItRight' = false,
  }

  action becomeOfTheSession(after: Session): bool = all {
    session' = after,
    leaveTheDisk,
    watchers' = watchers,
    tellers' = tellers,
    leaveTheServer,
    leaveWhatRunsDid,
  }

  action endTheProcess(state: str): bool = all {
    session.state == "lives",
    state == "is replaced" implies session.process < LAST_PROCESS,
    becomeOfTheSession({ ...session, state: state }),
  }

  action replaceTheProcess = all {
    session.state == "is replaced",
    becomeOfTheSession({ state: "lives", process: session.process + 1 }),
  }

  pure def begun(record: Record): Watcher =
    { ...NO_WATCHER, phase: "starting", process: record.process }

  action beginToWatch(who: str): bool = all {
    watchers.get(who).phase == "off",
    leaveTheSession,
    leaveTheDisk,
    watchers' = watchers.set(who, begun(disk)),
    tellers' = tellers,
    leaveTheServer,
    leaveWhatRunsDid,
  }

  action lockTheSession(who: str): bool = all {
    watchers.get(who).phase == "starting",
    leaveTheSession,
    leaveTheDisk,
    watchers' = watchers.set(who,
      if (LOCKS_THE_SESSION and theSessionIsLocked) NO_WATCHER
      else { ...watchers.get(who), phase: "watching" }
    ),
    tellers' = tellers,
    leaveTheServer,
    leaveWhatRunsDid,
  }

  def lookedAt(watcher: Watcher): Watcher =
    if (watcher.tries > 0) watcher
    else if (session.state != "lives")
      { ...watcher, looksWithoutIt: oneMore(watcher.looksWithoutIt, looksThatConclude) }
    else {
      ...watcher,
      process: session.process,
      isWritten: watcher.isWritten and watcher.process == session.process,
      looksWithoutIt: 0,
    }

  pure def actWithoutTheProcess(watcher: Watcher, record: Record): str =
    if (watcher.looksWithoutIt < looksThatConclude) "wait"
    else if (hasToTell(record) and (COUNTS_ITS_TRIES implies watcher.tries < TRIES)) "tell the end"
    else "end"

  action look(who: str, aHeartbeatIsDue: bool): bool = {
    val looked = lookedAt(watchers.get(who))
    val writes = not(looked.isWritten) and (WRITES_THE_PROCESS_IN_ITS_TURN implies theTurnIsFree)
    val record = if (writes) { ...disk, process: looked.process } else disk
    val act =
      if (looked.looksWithoutIt > 0) actWithoutTheProcess(looked, record)
      else if (aHeartbeatIsDue and theTurnIsFree) "tell what waits"
      else "wait"
    all {
      isWatching(who),
      tellers.get(who).phase == "off",
      session.state == "is replaced" implies
        watchers.get(who).looksWithoutIt < LOOKS_UNTIL_A_PROCESS_IS_REPLACED,
      leaveTheSession,
      disk' = record,
      lastProcessWritten' = if (writes) looked.process else lastProcessWritten,
      watchers' = watchers.set(who,
        if (act == "end") NO_WATCHER
        else {
          ...looked,
          isWritten: looked.isWritten or writes,
          tries: if (act == "tell the end") oneMore(looked.tries, TRIES) else looked.tries,
          looksAfterTheEnd:
            if (session.state == "gone") oneMore(looked.looksAfterTheEnd, PAST_THE_END) else 0,
        }
      ),
      tellers' = tellers.set(who,
        if (act == "tell what waits") { phase: "telling", record: record }
        else if (act == "tell the end") {
          phase: "waiting",
          record: if (READS_IN_ITS_TURN) NO_RECORD else record,
        }
        else NO_TELLER
      ),
      leaveTheServer,
      leaveWhatRunsDid,
    }
  }

  action tellWhatWasPassedOver(who: str): bool = all {
    isWatching(who),
    tellers.get(who).phase == "off",
    theTurnIsFree,
    leaveTheSession,
    leaveTheDisk,
    watchers' = watchers,
    tellers' = tellers.set(who, { phase: "telling", record: disk }),
    leaveTheServer,
    leaveWhatRunsDid,
  }

  action waitForATurn(who: str): bool = all {
    tellers.get(who).phase == "off",
    leaveTheSession,
    leaveTheDisk,
    watchers' = watchers,
    tellers' = tellers.set(who, { ...NO_TELLER, phase: "waiting" }),
    leaveTheServer,
    leaveWhatRunsDid,
  }

  action keepInItsTurn(who: str, step: str): bool = {
    val read =
      if (who.in(WATCHERS) and not(READS_IN_ITS_TURN)) tellers.get(who).record else disk
    val record = withKept(read, step)
    all {
      tellers.get(who).phase == "waiting",
      theTurnIsFree,
      leaveTheSession,
      disk' = record,
      lastProcessWritten' = lastProcessWritten,
      watchers' = watchers,
      tellers' = tellers.set(who, { phase: "telling", record: record }),
      leaveTheServer,
      leaveWhatRunsDid,
    }
  }

  action beginToTakeWork(starts: str): bool = {
    val isMissing = not(theSessionIsLocked) and not(holdsAnEnd(disk))
    all {
      tellers.get(RUN).phase == "waiting",
      theTurnIsFree,
      leaveTheSession,
      leaveTheDisk,
      watchers' =
        if (STARTS_THE_MISSING and isMissing and watchers.get(starts).phase == "off")
          watchers.set(starts, begun(disk))
        else watchers,
      tellers' = tellers.set(RUN, { phase: "telling", record: disk }),
      leaveTheServer,
      runBeganAfterTheEnd' = (session.state == "gone"),
      aRunPutItRight' = aRunPutItRight,
    }
  }

  action stopTelling(who: str): bool = all {
    leaveTheSession,
    leaveTheDisk,
    watchers' = watchers,
    tellers' = tellers.set(who, NO_TELLER),
    leaveTheServer,
    runBeganAfterTheEnd' = (runBeganAfterTheEnd and who != RUN),
    aRunPutItRight' = (aRunPutItRight or (who == RUN and runBeganAfterTheEnd)),
  }

  action send(who: str): bool = {
    val teller = tellers.get(who)
    all {
      teller.phase == "telling",
      waiting(teller.record) != [],
      leaveTheSession,
      leaveTheDisk,
      watchers' = watchers,
      tellers' = tellers.set(who, { ...teller, phase: "asking" }),
      underWay' = underWay.union(Set(waiting(teller.record).head().step)),
      heard' = heard,
      leaveWhatRunsDid,
    }
  }

  action hear(step: str): bool = all {
    step.in(underWay),
    leaveTheSession,
    leaveTheDisk,
    watchers' = watchers,
    tellers' = tellers,
    underWay' = underWay.exclude(Set(step)),
    heard' = if (heard.indices().exists(i => heard[i] == step)) heard else heard.append(step),
    leaveWhatRunsDid,
  }

  action getTheAnswer(who: str): bool = {
    val teller = tellers.get(who)
    all {
      teller.phase == "asking",
      not(waiting(teller.record).head().step.in(underWay)),
      leaveTheSession,
      disk' = withTold(teller.record, waiting(teller.record).head().step),
      lastProcessWritten' = lastProcessWritten,
      watchers' = watchers,
      tellers' = tellers.set(who, {
        phase: "telling",
        record: withTold(teller.record, waiting(teller.record).head().step),
      }),
      leaveTheServer,
      leaveWhatRunsDid,
    }
  }

  action getNoAnswer(who: str): bool = all {
    tellers.get(who).phase == "asking",
    stopTelling(who),
  }

  action endWithNothingThatWaits(who: str): bool = all {
    tellers.get(who).phase == "telling",
    waiting(tellers.get(who).record) == [],
    stopTelling(who),
  }

  action kill(who: str): bool = {
    val isAWatcher = who.in(WATCHERS)
    all {
      if (isAWatcher) watchers.get(who).phase != "off" else tellers.get(who).phase != "off",
      leaveTheSession,
      leaveTheDisk,
      watchers' = if (isAWatcher) watchers.set(who, NO_WATCHER) else watchers,
      tellers' = tellers.set(who, NO_TELLER),
      leaveTheServer,
      runBeganAfterTheEnd' = (runBeganAfterTheEnd and who == COMMAND),
      aRunPutItRight' = (aRunPutItRight and not(isAWatcher)),
    }
  }

  action watch(who: str): bool = any {
    beginToWatch(who),
    lockTheSession(who),
    look(who, true),
    look(who, false),
    tellWhatWasPassedOver(who),
    keepInItsTurn(who, SESSION_ENDED),
  }

  action tell(who: str): bool = any {
    send(who),
    getTheAnswer(who),
    getNoAnswer(who),
    endWithNothingThatWaits(who),
    kill(who),
  }

  action step = any {
    endTheProcess("is replaced"),
    endTheProcess("gone"),
    replaceTheProcess,
    waitForATurn(COMMAND),
    keepInItsTurn(COMMAND, COMPLETED),
    waitForATurn(RUN),
    nondet starts = WATCHERS.oneOf()
    beginToTakeWork(starts),
    nondet watcher = WATCHERS.oneOf()
    watch(watcher),
    nondet who = TELLERS.oneOf()
    tell(who),
    nondet step = underWay.oneOf()
    hear(step),
  }

  val endsOnlyWhatIsGone: bool = holds(disk, SESSION_ENDED) implies session.state == "gone"

  val saysNothingAfterTheEnd: bool =
    heard.indices().forall(i => i > 0 implies heard[i] != SESSION_ENDED)

  val namesTheLastProcess: bool = disk.process == lastProcessWritten

  val isWatchedOnce: bool = WATCHERS.filter(isWatching).size() <= 1

  val outlivesNoSession: bool =
    WATCHERS.forall(who => watchers.get(who).looksAfterTheEnd < PAST_THE_END)

  val leavesNoSessionBehind: bool = nothingRuns and aRunPutItRight implies holdsAnEnd(disk)

  val safe: bool = and {
    endsOnlyWhatIsGone,
    saysNothingAfterTheEnd,
    namesTheLastProcess,
    isWatchedOnce,
    outlivesNoSession,
    leavesNoSessionBehind,
  }

  run watched = init.then(beginToWatch("watcher")).then(lockTheSession("watcher"))

  run told(who: str, step: str): bool =
    send(who).then(hear(step)).then(getTheAnswer(who)).then(endWithNothingThatWaits(who))

  run completed = waitForATurn(COMMAND).then(keepInItsTurn(COMMAND, COMPLETED))

  run toldNothing = send("watcher").then(getNoAnswer("watcher"))
}

module asBuilt {
  import watching(
    LOOKS_THREE_TIMES = true,
    READS_IN_ITS_TURN = true,
    WRITES_THE_PROCESS_IN_ITS_TURN = true,
    LOCKS_THE_SESSION = true,
    COUNTS_ITS_TRIES = true,
    STARTS_THE_MISSING = true
  ).*

  run theEndOfASessionIsToldAndItsWatcherEndsTest =
    watched
      .then(endTheProcess("gone"))
      .then(LOOKS.reps(_ => look("watcher", true)))
      .then(keepInItsTurn("watcher", SESSION_ENDED))
      .then(told("watcher", SESSION_ENDED))
      .then(look("watcher", true))
      .expect(heard == [SESSION_ENDED] and nothingRuns and safe)

  run aProcessThatIsReplacedIsFollowedTest =
    watched
      .then(endTheProcess("is replaced"))
      .then(2.reps(_ => look("watcher", true)))
      .then(replaceTheProcess)
      .then(look("watcher", false))
      .expect(and {
        disk == { process: 2, steps: [] },
        watchers.get("watcher").looksWithoutIt == 0,
        safe,
      })

  run aSessionThatToldTheEndOfItsWorkIsNotToldAsEndedTest =
    watched
      .then(completed)
      .then(told(COMMAND, COMPLETED))
      .then(endTheProcess("gone"))
      .then(LOOKS.reps(_ => look("watcher", true)))
      .expect(heard == [COMPLETED] and nothingRuns and safe)

  run anEndThatIsToldWhileTheWatcherWaitsForItsTurnIsTheOnlyOneTest =
    watched
      .then(completed)
      .then(endTheProcess("gone"))
      .then(LOOKS.reps(_ => look("watcher", true)))
      .then(told(COMMAND, COMPLETED))
      .then(keepInItsTurn("watcher", SESSION_ENDED))
      .then(endWithNothingThatWaits("watcher"))
      .then(look("watcher", true))
      .expect(heard == [COMPLETED] and nothingRuns and safe)

  run aStepThatACommandLeftIsToldAfterItsTurnTest =
    watched
      .then(completed)
      .then(look("watcher", true))
      .expect(tellers.get("watcher").phase == "off")
      .then(send(COMMAND))
      .then(getNoAnswer(COMMAND))
      .then(tellWhatWasPassedOver("watcher"))
      .then(told("watcher", COMPLETED))
      .expect(heard == [COMPLETED] and safe)

  run aWatcherEndsAfterFiveTriesTest =
    watched
      .then(endTheProcess("gone"))
      .then((LOOKS - 1).reps(_ => look("watcher", true)))
      .then(TRIES.reps(_ =>
        look("watcher", true).then(keepInItsTurn("watcher", SESSION_ENDED)).then(toldNothing)
      ))
      .expect(isWatching("watcher"))
      .then(look("watcher", true))
      .expect(nothingRuns and hasToTell(disk) and safe)

  run theNextRunStartsTheWatcherOfASessionThatEndedUnseenTest =
    watched
      .then(kill("watcher"))
      .then(endTheProcess("gone"))
      .then(waitForATurn(RUN))
      .then(beginToTakeWork("other watcher"))
      .then(endWithNothingThatWaits(RUN))
      .then(lockTheSession("other watcher"))
      .then(LOOKS.reps(_ => look("other watcher", true)))
      .then(keepInItsTurn("other watcher", SESSION_ENDED))
      .then(told("other watcher", SESSION_ENDED))
      .then(look("other watcher", true))
      .expect(heard == [SESSION_ENDED] and nothingRuns and aRunPutItRight and safe)

  run aRunStartsNoSecondWatcherTest =
    watched
      .then(waitForATurn(RUN))
      .then(beginToTakeWork("other watcher"))
      .expect(watchers.get("other watcher").phase == "off" and safe)
}

module looksOnce {
  import watching(
    LOOKS_THREE_TIMES = false,
    READS_IN_ITS_TURN = true,
    WRITES_THE_PROCESS_IN_ITS_TURN = true,
    LOCKS_THE_SESSION = true,
    COUNTS_ITS_TRIES = true,
    STARTS_THE_MISSING = true
  ).*

  run theEndOfASessionThatGoesOnIsKeptTest =
    watched
      .then(endTheProcess("is replaced"))
      .then(look("watcher", true))
      .then(keepInItsTurn("watcher", SESSION_ENDED))
      .then(replaceTheProcess)
      .expect(not(endsOnlyWhatIsGone))
}

module readsBeforeItsTurn {
  import watching(
    LOOKS_THREE_TIMES = true,
    READS_IN_ITS_TURN = false,
    WRITES_THE_PROCESS_IN_ITS_TURN = true,
    LOCKS_THE_SESSION = true,
    COUNTS_ITS_TRIES = true,
    STARTS_THE_MISSING = true
  ).*

  run theEndOfTheSessionIsHeardAfterTheEndOfTheWorkTest =
    watched
      .then(endTheProcess("gone"))
      .then(LOOKS.reps(_ => look("watcher", true)))
      .then(completed)
      .then(told(COMMAND, COMPLETED))
      .then(keepInItsTurn("watcher", SESSION_ENDED))
      .then(told("watcher", SESSION_ENDED))
      .expect(not(saysNothingAfterTheEnd))
}

module writesTheProcessAtAnyTime {
  import watching(
    LOOKS_THREE_TIMES = true,
    READS_IN_ITS_TURN = true,
    WRITES_THE_PROCESS_IN_ITS_TURN = false,
    LOCKS_THE_SESSION = true,
    COUNTS_ITS_TRIES = true,
    STARTS_THE_MISSING = true
  ).*

  run aCommandWritesTheProcessThatWasReplacedBackTest =
    watched
      .then(completed)
      .then(endTheProcess("is replaced"))
      .then(replaceTheProcess)
      .then(look("watcher", false))
      .then(told(COMMAND, COMPLETED))
      .expect(not(namesTheLastProcess))
}

module locksNoSession {
  import watching(
    LOOKS_THREE_TIMES = true,
    READS_IN_ITS_TURN = true,
    WRITES_THE_PROCESS_IN_ITS_TURN = true,
    LOCKS_THE_SESSION = false,
    COUNTS_ITS_TRIES = true,
    STARTS_THE_MISSING = true
  ).*

  run twoWatchersLookAtOneSessionTest =
    watched
      .then(beginToWatch("other watcher"))
      .then(lockTheSession("other watcher"))
      .expect(not(isWatchedOnce))
}

module countsNoTries {
  import watching(
    LOOKS_THREE_TIMES = true,
    READS_IN_ITS_TURN = true,
    WRITES_THE_PROCESS_IN_ITS_TURN = true,
    LOCKS_THE_SESSION = true,
    COUNTS_ITS_TRIES = false,
    STARTS_THE_MISSING = true
  ).*

  run aWatcherWhoseServerIsAwayGoesOnTest =
    watched
      .then(endTheProcess("gone"))
      .then((LOOKS - 1).reps(_ => look("watcher", true)))
      .then((TRIES + 1).reps(_ =>
        look("watcher", true).then(keepInItsTurn("watcher", SESSION_ENDED)).then(toldNothing)
      ))
      .expect(not(outlivesNoSession))
}

module startsNoWatcherAgain {
  import watching(
    LOOKS_THREE_TIMES = true,
    READS_IN_ITS_TURN = true,
    WRITES_THE_PROCESS_IN_ITS_TURN = true,
    LOCKS_THE_SESSION = true,
    COUNTS_ITS_TRIES = true,
    STARTS_THE_MISSING = false
  ).*

  run aSessionThatEndedUnseenStaysWithoutAnEndTest =
    watched
      .then(kill("watcher"))
      .then(endTheProcess("gone"))
      .then(waitForATurn(RUN))
      .then(beginToTakeWork("other watcher"))
      .then(endWithNothingThatWaits(RUN))
      .expect(not(leavesNoSessionBehind))
}
