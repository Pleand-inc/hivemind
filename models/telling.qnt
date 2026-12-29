module telling {
  const SENDS_THE_FIRST_THAT_WAITS: bool
  const KEEPS_BEFORE_SENDING: bool
  const TAKES_TURNS: bool

  type Kept = { step: str, told: bool }
  type Process = { phase: str, tells: str, record: List[Kept], sent: str }

  pure val NOTHING: str = "nothing"
  pure val START: str = "start"
  pure val PULL_REQUESTS: Set[str] = Set("pull/12", "pull/9")
  pure val ENDS: Set[str] = Set("completed", "failed")

  pure val RUN: str = "run"
  pure val COMMANDS: Set[str] = Set("command", "other command")

  pure val NO_PROCESS: Process = { phase: "off", tells: NOTHING, record: [], sent: NOTHING }
  pure val START_THAT_WAITS: List[Kept] = [{ step: START, told: false }]

  var processes: str -> Process
  var disk: List[Kept]
  var kept: List[str]
  var underWay: Set[str]
  var heard: List[str]

  pure def steps(record: List[Kept]): Set[str] = record.indices().map(i => record[i].step)

  pure def hasAnEnd(record: List[Kept]): bool = steps(record).intersect(ENDS) != Set()

  pure def withTold(record: List[Kept], step: str): List[Kept] =
    record.foldl([], (done, each) =>
      done.append(if (each.step == step) { ...each, told: true } else each)
    )

  pure def stepsToSend(record: List[Kept]): Set[str] = {
    val waiting = record.select(each => not(each.told))
    if (waiting == []) Set()
    else if (SENDS_THE_FIRST_THAT_WAITS) Set(waiting.head().step)
    else steps(waiting)
  }

  def isAtWork(who: str): bool = not(processes.get(who).phase.in(Set("off", "waiting")))

  def nobodyIsAtWork: bool = not(processes.keys().exists(isAtWork))

  action goOn(who: str, process: Process): bool = processes' = processes.set(who, process)

  action writeNothing = all {
    disk' = disk,
    kept' = kept,
  }

  action leaveTheServer = all {
    underWay' = underWay,
    heard' = heard,
  }

  action init = all {
    processes' =
      COMMANDS.mapBy(_ => NO_PROCESS)
        .put(RUN, { ...NO_PROCESS, phase: "starting", record: START_THAT_WAITS }),
    disk' = START_THAT_WAITS,
    kept' = [START],
    underWay' = Set(),
    heard' = [],
  }

  action begin(who: str, tells: str): bool = all {
    processes.get(who).phase == "off",
    goOn(who, { ...NO_PROCESS, phase: "waiting", tells: tells }),
    writeNothing,
    leaveTheServer,
  }

  action takeTheTurn(who: str): bool = all {
    processes.get(who).phase == "waiting",
    TAKES_TURNS implies nobodyIsAtWork,
    goOn(who, { ...processes.get(who), phase: "reading" }),
    writeNothing,
    leaveTheServer,
  }

  action read(who: str): bool = {
    val process = processes.get(who)
    val isNew = process.tells != NOTHING and not(process.tells.in(steps(disk)))
    all {
      process.phase == "reading",
      goOn(who,
        if (not(isNew)) { ...process, phase: "telling", record: disk }
        else if (hasAnEnd(disk)) NO_PROCESS
        else {
          ...process,
          phase: if (KEEPS_BEFORE_SENDING) "keeping" else "telling",
          record: disk.append({ step: process.tells, told: false }),
        }
      ),
      writeNothing,
      leaveTheServer,
    }
  }

  action keepTheStep(who: str): bool = {
    val process = processes.get(who)
    all {
      process.phase == "keeping",
      goOn(who, { ...process, phase: "telling" }),
      disk' = process.record,
      kept' = kept.append(process.tells),
      leaveTheServer,
    }
  }

  action writeTheEndOfTheStart = {
    val process = processes.get(RUN)
    all {
      process.phase == "starting",
      goOn(RUN, { ...process, phase: "telling" }),
      disk' = process.record,
      kept' = kept,
      leaveTheServer,
    }
  }

  action send(who: str, step: str): bool = {
    val process = processes.get(who)
    all {
      process.phase == "telling",
      step.in(stepsToSend(process.record)),
      goOn(who, { ...process, phase: "asking", sent: step }),
      writeNothing,
      underWay' = underWay.union(Set(step)),
      heard' = heard,
    }
  }

  action hear(step: str): bool = all {
    step.in(underWay),
    processes' = processes,
    writeNothing,
    underWay' = underWay.exclude(Set(step)),
    heard' = if (heard.indices().exists(i => heard[i] == step)) heard else heard.append(step),
  }

  action getTheAnswer(who: str): bool = {
    val process = processes.get(who)
    all {
      process.phase == "asking",
      not(process.sent.in(underWay)),
      goOn(who, { ...process, phase: "answered" }),
      writeNothing,
      leaveTheServer,
    }
  }

  action writeTheAnswer(who: str): bool = {
    val process = processes.get(who)
    val record = withTold(process.record, process.sent)
    all {
      process.phase == "answered",
      goOn(who, { ...process, phase: "telling", record: record, sent: NOTHING }),
      disk' = record,
      kept' = kept,
      leaveTheServer,
    }
  }

  action endWithNothingThatWaits(who: str): bool = all {
    processes.get(who).phase == "telling",
    stepsToSend(processes.get(who).record) == Set(),
    goOn(who, NO_PROCESS),
    writeNothing,
    leaveTheServer,
  }

  action stopAtAnyPoint(who: str): bool = all {
    processes.get(who).phase != "off",
    goOn(who, NO_PROCESS),
    writeNothing,
    leaveTheServer,
  }

  action step = {
    nondet who = COMMANDS.union(Set(RUN)).oneOf()
    nondet command = COMMANDS.oneOf()
    nondet tells = PULL_REQUESTS.union(ENDS).oneOf()
    any {
      begin(RUN, NOTHING),
      begin(command, tells),
      takeTheTurn(who),
      read(who),
      keepTheStep(who),
      writeTheEndOfTheStart,
      nondet sent = stepsToSend(processes.get(who).record).oneOf()
      send(who, sent),
      nondet arrived = underWay.oneOf()
      hear(arrived),
      getTheAnswer(who),
      writeTheAnswer(who),
      endWithNothingThatWaits(who),
      stopAtAnyPoint(who),
    }
  }

  val hearsInOrder: bool = and {
    heard.length() <= kept.length(),
    heard.indices().forall(i => i < kept.length() implies heard[i] == kept[i]),
  }

  val endsOnce: bool =
    heard.indices().filter(i => heard[i].in(ENDS)).size() <= 1

  val losesNoStep: bool =
    kept.indices().forall(i => or {
      kept[i].in(steps(disk)),
      heard.indices().exists(j => heard[j] == kept[i]),
    })

  val safe: bool = and {
    hearsInOrder,
    endsOnce,
    losesNoStep,
  }

  run takenAndRead(who: str, tells: str): bool =
    begin(who, tells).then(takeTheTurn(who)).then(read(who))

  run sentAndAnswered(who: str, step: str): bool =
    send(who, step)
      .then(hear(step))
      .then(getTheAnswer(who))
      .then(writeTheAnswer(who))

  run startTold =
    init
      .then(writeTheEndOfTheStart)
      .then(sentAndAnswered(RUN, START))
      .then(endWithNothingThatWaits(RUN))
}

module asBuilt {
  import telling(
    SENDS_THE_FIRST_THAT_WAITS = true,
    KEEPS_BEFORE_SENDING = true,
    TAKES_TURNS = true
  ).*

  run aWorkGoesFromItsStartToTheToldEndTest =
    startTold
      .then(takenAndRead("command", "pull/12"))
      .then(keepTheStep("command"))
      .then(sentAndAnswered("command", "pull/12"))
      .then(endWithNothingThatWaits("command"))
      .then(takenAndRead("command", "completed"))
      .then(keepTheStep("command"))
      .then(sentAndAnswered("command", "completed"))
      .then(endWithNothingThatWaits("command"))
      .expect(and {
        heard == [START, "pull/12", "completed"],
        stepsToSend(disk) == Set(),
        nobodyIsAtWork,
        safe,
      })

  run aStepThatIsHeardAfterItsCommandStoppedIsSentAgainAndHeardOnceTest =
    startTold
      .then(takenAndRead("command", "pull/12"))
      .then(keepTheStep("command"))
      .then(send("command", "pull/12"))
      .then(stopAtAnyPoint("command"))
      .then(hear("pull/12"))
      .then(takenAndRead("other command", "completed"))
      .then(keepTheStep("other command"))
      .then(sentAndAnswered("other command", "pull/12"))
      .then(sentAndAnswered("other command", "completed"))
      .expect(heard == [START, "pull/12", "completed"] and safe)
}

module sendsAnyStepThatWaits {
  import telling(
    SENDS_THE_FIRST_THAT_WAITS = false,
    KEEPS_BEFORE_SENDING = true,
    TAKES_TURNS = true
  ).*

  run anEndIsHeardBeforeThePullRequestThatWaitsTest =
    startTold
      .then(takenAndRead("command", "pull/12"))
      .then(keepTheStep("command"))
      .then(stopAtAnyPoint("command"))
      .then(takenAndRead("command", "completed"))
      .then(keepTheStep("command"))
      .then(send("command", "completed"))
      .then(hear("completed"))
      .expect(not(hearsInOrder))
}

module sendsBeforeTheStepIsKept {
  import telling(
    SENDS_THE_FIRST_THAT_WAITS = true,
    KEEPS_BEFORE_SENDING = false,
    TAKES_TURNS = true
  ).*

  run anEndFollowsTheOneOfACommandThatStoppedTest =
    startTold
      .then(takenAndRead("command", "completed"))
      .then(send("command", "completed"))
      .then(hear("completed"))
      .then(stopAtAnyPoint("command"))
      .then(takenAndRead("command", "failed"))
      .then(send("command", "failed"))
      .then(hear("failed"))
      .expect(not(endsOnce))
}

module takesNoTurns {
  import telling(
    SENDS_THE_FIRST_THAT_WAITS = true,
    KEEPS_BEFORE_SENDING = true,
    TAKES_TURNS = false
  ).*

  run aRunWritesOverTheStepOfAQuickSessionTest =
    init
      .then(takenAndRead("command", "completed"))
      .then(keepTheStep("command"))
      .then(writeTheEndOfTheStart)
      .expect(not(losesNoStep))
}
