module passing {
  const LOOKS_BEFORE_ITS_TURN: bool
  const COMES_BACK_FOR_ITS_TURN: bool

  type Watcher = { phase: str, passedOver: bool }

  pure val W: str = "W"
  pure val SECOND_WORK: str = "second work"
  pure val WORKS: Set[str] = Set(W, SECOND_WORK)

  pure val NOBODY: str = "nobody"
  pure val RUN_OR_COMMAND: str = "run or command"

  pure val LAST_SECOND: int = 5
  pure val LONGEST_TURN: int = 1

  var second: int
  var waiting: Set[str]
  var watchers: str -> Watcher
  var turn: str
  var secondsOfTheTurn: int
  var aRunOrACommandWasAtWork: bool
  var untried: Set[str]
  var passedBesideNoTelling: bool

  def hasLooked(work: str): bool = watchers.get(work).phase == "has looked"

  def eachHasLooked: bool = WORKS.forall(hasLooked)

  def triesAgainAfterItsHeartbeat(work: str): bool =
    second == 0 and hasLooked(work) and watchers.get(work).passedOver

  def asksForTheTurn(work: str): bool =
    if (second == 0) (LOOKS_BEFORE_ITS_TURN implies work.in(waiting))
    else watchers.get(work).passedOver and work.in(waiting)

  def theTurnIsWithOneThatTells: bool = turn.in(WORKS) implies turn.in(waiting)

  action leaveTheTime = all {
    second' = second,
    secondsOfTheTurn' = secondsOfTheTurn,
  }

  action leaveTheSteps = all {
    waiting' = waiting,
    untried' = untried,
  }

  action goOn(work: str, watcher: Watcher): bool = watchers' = watchers.set(work, watcher)

  action beginWith(steps: Set[str]): bool = all {
    second' = 0,
    waiting' = steps,
    watchers' = WORKS.mapBy(_ => { phase: "looks", passedOver: false }),
    turn' = NOBODY,
    secondsOfTheTurn' = 0,
    aRunOrACommandWasAtWork' = false,
    untried' = steps,
    passedBesideNoTelling' = false,
  }

  action init = {
    nondet steps = WORKS.powerset().oneOf()
    beginWith(steps)
  }

  action look(work: str): bool = {
    val asks = asksForTheTurn(work)
    val getsIt = asks and turn == NOBODY
    val passes = asks and not(getsIt) and work.in(waiting)
    all {
      watchers.get(work).phase == "looks" or triesAgainAfterItsHeartbeat(work),
      goOn(work, {
        phase: if (getsIt) "tells" else "has looked",
        passedOver: passes and COMES_BACK_FOR_ITS_TURN,
      }),
      turn' = if (getsIt) work else turn,
      passedBesideNoTelling' =
        (passedBesideNoTelling or (passes and not(theTurnIsWithOneThatTells))),
      aRunOrACommandWasAtWork' = aRunOrACommandWasAtWork,
      leaveTheTime,
      leaveTheSteps,
    }
  }

  action tell(work: str, isTaken: bool): bool = all {
    watchers.get(work).phase == "tells",
    goOn(work, { phase: "has looked", passedOver: false }),
    turn' = NOBODY,
    waiting' = if (isTaken) waiting.exclude(Set(work)) else waiting,
    untried' = untried.exclude(Set(work)),
    second' = second,
    secondsOfTheTurn' = 0,
    aRunOrACommandWasAtWork' = aRunOrACommandWasAtWork,
    passedBesideNoTelling' = passedBesideNoTelling,
  }

  action beginARunOrACommand = all {
    turn == NOBODY,
    not(aRunOrACommandWasAtWork),
    turn' = RUN_OR_COMMAND,
    aRunOrACommandWasAtWork' = true,
    watchers' = watchers,
    passedBesideNoTelling' = passedBesideNoTelling,
    leaveTheTime,
    leaveTheSteps,
  }

  action endTheRunOrTheCommand(kept: Set[str], tried: Set[str], taken: Set[str]): bool = all {
    turn == RUN_OR_COMMAND,
    turn' = NOBODY,
    waiting' = waiting.union(kept).exclude(tried.intersect(taken)),
    untried' = untried.exclude(tried),
    second' = second,
    secondsOfTheTurn' = 0,
    aRunOrACommandWasAtWork' = aRunOrACommandWasAtWork,
    watchers' = watchers,
    passedBesideNoTelling' = passedBesideNoTelling,
  }

  action goToTheNextSecond = {
    val isTheEndOfTheMinute = second == LAST_SECOND
    all {
      WORKS.forall(work => watchers.get(work).phase != "looks"),
      turn == NOBODY or secondsOfTheTurn < LONGEST_TURN,
      second' = if (isTheEndOfTheMinute) 0 else second + 1,
      secondsOfTheTurn' = if (turn == NOBODY) 0 else secondsOfTheTurn + 1,
      watchers' = WORKS.mapBy(work =>
        if (hasLooked(work)) { ...watchers.get(work), phase: "looks" } else watchers.get(work)
      ),
      aRunOrACommandWasAtWork' =
        if (isTheEndOfTheMinute) turn == RUN_OR_COMMAND else aRunOrACommandWasAtWork,
      waiting' = waiting,
      untried' = if (isTheEndOfTheMinute) waiting else untried,
      turn' = turn,
      passedBesideNoTelling' = passedBesideNoTelling,
    }
  }

  action step = {
    nondet work = WORKS.oneOf()
    nondet isTaken = Set(true, false).oneOf()
    nondet kept = WORKS.powerset().oneOf()
    nondet tried = WORKS.powerset().oneOf()
    nondet taken = WORKS.powerset().oneOf()
    any {
      look(work),
      tell(work, isTaken),
      beginARunOrACommand,
      endTheRunOrTheCommand(kept, tried, taken),
      goToTheNextSecond,
    }
  }

  val triesEachStepInItsMinute: bool =
    second == LAST_SECOND and eachHasLooked implies untried == Set()

  val passesOnlyBesideATelling: bool = not(passedBesideNoTelling)

  val safe: bool = and {
    triesEachStepInItsMinute,
    passesOnlyBesideATelling,
  }

  run bothLook = look(W).then(look(SECOND_WORK))

  run laterBothLook = goToTheNextSecond.then(bothLook)
}

module asBuilt {
  import passing(
    LOOKS_BEFORE_ITS_TURN = true,
    COMES_BACK_FOR_ITS_TURN = true
  ).*

  run aStepIsToldBesideAWatcherThatHasNoneTest =
    beginWith(Set(SECOND_WORK))
      .then(bothLook)
      .then(tell(SECOND_WORK, true))
      .expect(waiting == Set() and second == 0 and safe)

  run aStepIsToldAfterTheStepOfAnotherWatcherTest =
    beginWith(WORKS)
      .then(bothLook)
      .then(tell(W, true))
      .then(laterBothLook)
      .then(tell(SECOND_WORK, true))
      .expect(waiting == Set() and second == 1 and safe)

  run aStepIsToldInTheSecondOfItsHeartbeatTest =
    beginWith(WORKS)
      .then(bothLook)
      .then(tell(W, true))
      .then(look(SECOND_WORK))
      .then(tell(SECOND_WORK, true))
      .expect(waiting == Set() and second == 0 and safe)

  run aStepIsToldAfterACommandOfAnotherWorkTest =
    beginWith(Set(SECOND_WORK))
      .then(beginARunOrACommand)
      .then(bothLook)
      .then(goToTheNextSecond)
      .then(endTheRunOrTheCommand(Set(W), Set(W), Set(W)))
      .then(bothLook)
      .then(tell(SECOND_WORK, true))
      .expect(waiting == Set() and second == 1 and safe)

  run aStepThatIsRefusedAfterItsTurnWaitsForTheNextHeartbeatTest =
    beginWith(WORKS)
      .then(bothLook)
      .then(tell(W, true))
      .then(laterBothLook)
      .then(tell(SECOND_WORK, false))
      .then(laterBothLook)
      .expect(waiting == Set(SECOND_WORK) and turn == NOBODY and safe)
}

module asksForItsTurnWithoutAStep {
  import passing(
    LOOKS_BEFORE_ITS_TURN = false,
    COMES_BACK_FOR_ITS_TURN = true
  ).*

  run aStepIsPassedOverBesideAWatcherThatHasNoneTest =
    beginWith(Set(SECOND_WORK))
      .then(bothLook)
      .expect(not(passesOnlyBesideATelling))
}

module leavesItsTurnForTheNextHeartbeat {
  import passing(
    LOOKS_BEFORE_ITS_TURN = true,
    COMES_BACK_FOR_ITS_TURN = false
  ).*

  run aStepWaitsForAMinuteAfterTheStepOfAnotherWatcherTest =
    beginWith(WORKS)
      .then(bothLook)
      .then(tell(W, true))
      .then(LAST_SECOND.reps(_ => laterBothLook))
      .expect(not(triesEachStepInItsMinute))
}
