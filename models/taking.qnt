module taking {
  const RECORDS_BEFORE_THE_START: bool
  const LOOKS_FOR_A_RECORD: bool
  const LEAVES_TIME_FOR_A_START: bool
  const TELLS_THE_UNKNOWN: bool

  type Process = { phase: str, gone: int, held: int, asksAfterwards: bool }
  type Disk = { record: str, told: bool }
  type Agent = { state: str, starts: int, hasStartedLate: bool }
  type Server = { left: int, heard: Set[str] }

  pure val HOLD: int = 3
  pure val START: int = 1
  pure val MOST_RUNS: int = 3

  pure val NO_PROCESS: Process = { phase: "off", gone: 0, held: 0, asksAfterwards: false }
  pure val PHASES_WITH_A_CLOCK: Set[str] = Set("asking", "answered", "taken", "recorded")

  var process: Process
  var runs: int
  var disk: Disk
  var agent: Agent
  var underWay: Set[str]
  var server: Server

  pure def oneTickLess(ticks: int): int = if (ticks > 0) ticks - 1 else 0

  pure def oneTickMore(ticks: int): int = if (ticks < HOLD) ticks + 1 else HOLD

  pure def unknownOutcome: str = if (TELLS_THE_UNKNOWN) "outcome-unknown" else "agent-failed"

  def stepOfTheRecord: str = if (disk.record == "starting") unknownOutcome else disk.record

  def aStepWaits: bool = disk.record != "none" and not(disk.told)

  def hasTimeForAStart: bool = process.held - process.gone >= START

  action init = all {
    process' = NO_PROCESS,
    runs' = 0,
    disk' = { record: "none", told: false },
    agent' = { state: "none", starts: 0, hasStartedLate: false },
    underWay' = Set(),
    server' = { left: 0, heard: Set() },
  }

  action begin = all {
    process.phase == "off",
    runs < MOST_RUNS,
    process' = { ...NO_PROCESS, phase: "ready" },
    runs' = runs + 1,
    disk' = disk,
    agent' = agent,
    underWay' = underWay,
    server' = server,
  }

  action send(asksAfterwards: bool): bool = all {
    process' = { ...NO_PROCESS, phase: "telling", asksAfterwards: asksAfterwards },
    runs' = runs,
    disk' = disk,
    agent' = agent,
    underWay' = underWay.union(Set(stepOfTheRecord)),
    server' = server,
  }

  action tellWhatWaits = all {
    process.phase == "ready",
    aStepWaits,
    send(true),
  }

  action tellTheEnd = all {
    process.phase == "ended",
    send(false),
  }

  action ask = all {
    process.phase == "ready",
    not(aStepWaits),
    process' = { ...NO_PROCESS, phase: "asking" },
    runs' = runs,
    disk' = disk,
    agent' = agent,
    underWay' = underWay,
    server' = server,
  }

  action give = {
    val left = if (server.left > 0) server.left else HOLD
    all {
      process.phase == "asking",
      process' = { ...process, phase: "answered", held: left },
      runs' = runs,
      disk' = disk,
      agent' = agent,
      underWay' = underWay,
      server' = { ...server, left: left },
    }
  }

  action loseTheAnswer = all {
    process.phase.in(Set("asking", "answered")),
    process' = NO_PROCESS,
    runs' = runs,
    disk' = disk,
    agent' = agent,
    underWay' = underWay,
    server' = server,
  }

  action getTheAnswer = all {
    process.phase == "answered",
    process' =
      if (LOOKS_FOR_A_RECORD and disk.record != "none") { ...NO_PROCESS, phase: "ended" }
      else { ...process, phase: "taken" },
    runs' = runs,
    disk' = disk,
    agent' = agent,
    underWay' = underWay,
    server' = server,
  }

  action writeTheRecord = all {
    process.phase == "taken",
    process' = { ...process, phase: "recorded" },
    runs' = runs,
    disk' = if (RECORDS_BEFORE_THE_START) { record: "starting", told: false } else disk,
    agent' = agent,
    underWay' = underWay,
    server' = server,
  }

  action startTheAgent = all {
    process.phase == "recorded",
    LEAVES_TIME_FOR_A_START implies hasTimeForAStart,
    process' = { ...NO_PROCESS, phase: "waiting" },
    runs' = runs,
    disk' = disk,
    agent' = {
      state: "starting",
      starts: agent.starts + 1,
      hasStartedLate: (agent.hasStartedLate or server.left < START),
    },
    underWay' = underWay,
    server' = server,
  }

  action writeTheEnd(record: str): bool = all {
    process' = { ...NO_PROCESS, phase: "ended" },
    runs' = runs,
    disk' = { record: record, told: false },
    agent' = agent,
    underWay' = underWay,
    server' = server,
  }

  action startNoAgent = all {
    process.phase == "recorded",
    LEAVES_TIME_FOR_A_START,
    not(hasTimeForAStart),
    writeTheEnd("hold-too-short"),
  }

  action seeTheAgentEnd = all {
    process.phase == "waiting",
    agent.state.in(Set("session", "failed")),
    writeTheEnd(if (agent.state == "session") "session-started" else "agent-failed"),
  }

  action waitTooLong = all {
    process.phase == "waiting",
    agent.state == "starting",
    writeTheEnd(unknownOutcome),
  }

  action endTheAgent(state: str): bool = all {
    agent.state == "starting",
    process' = process,
    runs' = runs,
    disk' = disk,
    agent' = { ...agent, state: state },
    underWay' = underWay,
    server' = server,
  }

  action hear(told: str): bool = all {
    told.in(underWay),
    process' = process,
    runs' = runs,
    disk' = disk,
    agent' = agent,
    underWay' = underWay.exclude(Set(told)),
    server' = { ...server, heard: server.heard.union(Set(told)) },
  }

  action getTheStepTaken = all {
    process.phase == "telling",
    not(stepOfTheRecord.in(underWay)),
    process' = if (process.asksAfterwards) { ...NO_PROCESS, phase: "ready" } else NO_PROCESS,
    runs' = runs,
    disk' = { ...disk, told: true },
    agent' = agent,
    underWay' = underWay,
    server' = server,
  }

  action getNoAnswerToTheStep = all {
    process.phase == "telling",
    process' = NO_PROCESS,
    runs' = runs,
    disk' = { ...disk, told: false },
    agent' = agent,
    underWay' = underWay,
    server' = server,
  }

  action stopTheComputer = all {
    process.phase != "off",
    process' = NO_PROCESS,
    runs' = runs,
    disk' = disk,
    agent' = agent,
    underWay' = underWay,
    server' = server,
  }

  action letTimePass = all {
    process' =
      if (process.phase.in(PHASES_WITH_A_CLOCK)) { ...process, gone: oneTickMore(process.gone) }
      else process,
    runs' = runs,
    disk' = disk,
    agent' = agent,
    underWay' = underWay,
    server' = { ...server, left: oneTickLess(server.left) },
  }

  action step = any {
    begin,
    tellWhatWaits,
    tellTheEnd,
    ask,
    give,
    loseTheAnswer,
    getTheAnswer,
    writeTheRecord,
    startTheAgent,
    startNoAgent,
    seeTheAgentEnd,
    waitTooLong,
    endTheAgent("session"),
    endTheAgent("failed"),
    nondet told = underWay.oneOf()
    hear(told),
    getTheStepTaken,
    getNoAnswerToTheStep,
    stopTheComputer,
    letTimePass,
  }

  val startsOnce: bool = agent.starts <= 1

  val startsWithinTheHold: bool = not(agent.hasStartedLate)

  val tellsWhatHappened: bool = and {
    "session-started".in(server.heard) implies agent.state == "session",
    server.heard.intersect(Set("agent-failed", "hold-too-short")) != Set()
      implies agent.state != "session",
  }

  val safe: bool = and {
    startsOnce,
    startsWithinTheHold,
    tellsWhatHappened,
  }

  run given = init.then(begin).then(ask).then(give)

  run recorded = given.then(getTheAnswer).then(writeTheRecord)

  run started = recorded.then(startTheAgent)

  run stoppedInTheStart = started.then(stopTheComputer).then(begin)

  run late = given.then(HOLD.reps(_ => letTimePass)).then(getTheAnswer).then(writeTheRecord)

  run toldAsStarted =
    started
      .then(endTheAgent("session"))
      .then(seeTheAgentEnd)
      .then(tellTheEnd)
      .then(hear("session-started"))
      .then(getTheStepTaken)

  run givenOnceMore = toldAsStarted.then(begin).then(ask).then(give).then(getTheAnswer)
}

module asBuilt {
  import taking(
    RECORDS_BEFORE_THE_START = true,
    LOOKS_FOR_A_RECORD = true,
    LEAVES_TIME_FOR_A_START = true,
    TELLS_THE_UNKNOWN = true
  ).*

  run aWorkGoesFromTheGivingToTheToldStepTest =
    toldAsStarted.expect(and {
      process.phase == "off",
      disk == { record: "session-started", told: true },
      server.heard == Set("session-started"),
      agent.starts == 1,
      safe,
    })

  run aWorkWhoseAnswerWasLostIsStartedInTheNextRunTest =
    given
      .then(loseTheAnswer)
      .then(begin)
      .then(ask)
      .then(give)
      .then(getTheAnswer)
      .then(writeTheRecord)
      .then(startTheAgent)
      .expect(agent.starts == 1 and safe)

  run aWorkThatIsGivenOnceMoreIsToldAndNotStartedTest =
    givenOnceMore
      .expect(process.phase == "ended")
      .then(tellTheEnd)
      .then(hear("session-started"))
      .then(getTheStepTaken)
      .expect(agent.starts == 1 and server.heard == Set("session-started") and safe)

  run aStartThatWasStoppedIsToldAsUnknownTest =
    stoppedInTheStart
      .then(tellWhatWaits)
      .then(hear("outcome-unknown"))
      .then(endTheAgent("session"))
      .expect(server.heard == Set("outcome-unknown") and agent.starts == 1 and safe)

  run anAgentThatDoesNotEndIsToldAsUnknownTest =
    started
      .then(waitTooLong)
      .then(tellTheEnd)
      .then(hear("outcome-unknown"))
      .then(endTheAgent("session"))
      .expect(server.heard == Set("outcome-unknown") and safe)

  run anAgentThatFailedIsToldAsFailedTest =
    started
      .then(endTheAgent("failed"))
      .then(seeTheAgentEnd)
      .then(tellTheEnd)
      .then(hear("agent-failed"))
      .expect(server.heard == Set("agent-failed") and safe)

  run aHoldThatIsTooShortIsToldAndNotStartedTest =
    late
      .then(startNoAgent)
      .then(tellTheEnd)
      .then(hear("hold-too-short"))
      .expect(server.heard == Set("hold-too-short") and agent.starts == 0 and safe)

  run noAgentIsStartedAfterTheHoldTest = late.then(startTheAgent).fail()

  run noWorkIsAskedForWhileAStepWaitsTest = stoppedInTheStart.then(ask).fail()

  run aStepWithoutAnAnswerIsToldBeforeTheNextWorkIsAskedForTest =
    stoppedInTheStart
      .then(tellWhatWaits)
      .then(getNoAnswerToTheStep)
      .then(begin)
      .then(tellWhatWaits)
      .then(hear("outcome-unknown"))
      .then(getTheStepTaken)
      .then(ask)
      .expect(process.phase == "asking" and disk.told and safe)
}

module startsBeforeTheRecord {
  import taking(
    RECORDS_BEFORE_THE_START = false,
    LOOKS_FOR_A_RECORD = true,
    LEAVES_TIME_FOR_A_START = true,
    TELLS_THE_UNKNOWN = true
  ).*

  run aStartThatWasStoppedIsMadeASecondTimeTest =
    stoppedInTheStart
      .then(ask)
      .then(give)
      .then(getTheAnswer)
      .then(writeTheRecord)
      .then(startTheAgent)
      .expect(not(startsOnce))
}

module looksForNoRecord {
  import taking(
    RECORDS_BEFORE_THE_START = true,
    LOOKS_FOR_A_RECORD = false,
    LEAVES_TIME_FOR_A_START = true,
    TELLS_THE_UNKNOWN = true
  ).*

  run aWorkThatIsGivenOnceMoreIsStartedASecondTimeTest =
    givenOnceMore
      .then(writeTheRecord)
      .then(startTheAgent)
      .expect(not(startsOnce))
}

module leavesNoTimeForAStart {
  import taking(
    RECORDS_BEFORE_THE_START = true,
    LOOKS_FOR_A_RECORD = true,
    LEAVES_TIME_FOR_A_START = false,
    TELLS_THE_UNKNOWN = true
  ).*

  run anAgentIsStartedAfterTheHoldTest =
    late.then(startTheAgent).expect(not(startsWithinTheHold))
}

module tellsAnUnknownStartAsFailed {
  import taking(
    RECORDS_BEFORE_THE_START = true,
    LOOKS_FOR_A_RECORD = true,
    LEAVES_TIME_FOR_A_START = true,
    TELLS_THE_UNKNOWN = false
  ).*

  run aStartThatWasStoppedIsToldAsFailedWhileASessionRunsTest =
    stoppedInTheStart
      .then(tellWhatWaits)
      .then(hear("agent-failed"))
      .then(endTheAgent("session"))
      .expect(not(tellsWhatHappened))
}
