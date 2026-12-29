module questioning {
  const INPUTS: List[str]
  const LEAVES_A_CUT_INPUT_UNDECIDED: bool
  const READS_THE_SETTINGS_BEFORE_A_REQUEST: bool
  const READS_THE_SETTINGS_AFTER_AN_ANSWER: bool
  const MAKES_A_NEW_IDENTIFIER: bool
  const LOCKS_THE_HOOK: bool
  const LEAVES_THE_END_TO_THE_WATCHER: bool
  const COUNTS_THE_ENDS_THAT_WAIT: bool
  const LOOKS_FOR_THE_PROCESS: bool
  const TELLS_A_SECOND_END: bool
  const COUNTS_THE_CALLS: bool
  const COUNTS_THE_QUESTIONS_THAT_ENDED: bool

  type Session = { state: str, process: int }
  type Question = {
    process: int,
    call: str,
    askedBefore: Set[int],
    hook: str,
    tells: str,
    isTaken: bool,
    keepsToTheSettings: bool,
  }
  type File = { state: str, calls: Set[int], told: str }
  type AtTheServer = { heard: str, answer: str, end: str }
  type Watcher = { phase: str, question: int, says: str }

  pure val WHOLE: str = "whole"
  pure val CUT: str = "cut"

  pure val ALLOW: str = "allow"
  pure val DENY: str = "deny"
  pure val NULL: str = "null"
  pure val NOTHING: str = "nothing"

  pure val THE_TEXT: str = "the text"
  pure val ITSELF_ALONE: str = "itself alone"

  pure val FIRST: int = 0
  pure val SECOND: int = 1
  pure val NONE: int = -1

  pure val LAST_PROCESS: int = 2

  pure val NOT_ASKED: Question = {
    process: 0,
    call: "not asked",
    askedBefore: Set(),
    hook: "none",
    tells: THE_TEXT,
    isTaken: false,
    keepsToTheSettings: true,
  }
  pure val NEW_FILE: File = { state: "open", calls: Set(), told: NOTHING }
  pure val NOT_HEARD_OF: AtTheServer = { heard: NOTHING, answer: NOTHING, end: NOTHING }
  pure val LOOKING: Watcher = { phase: "looks", question: NONE, says: NOTHING }

  pure val QUESTIONS: Set[int] = INPUTS.indices()

  var session: Session
  var answersAreOn: bool
  var questions: int -> Question
  var files: int -> File
  var server: int -> AtTheServer
  var watcher: Watcher
  var broken: Set[str]

  pure def when(isSo: bool, fault: str): Set[str] = if (isSo) Set(fault) else Set()

  pure def identifierOf(question: int): int =
    if (MAKES_A_NEW_IDENTIFIER) question
    else QUESTIONS.filter(other => INPUTS[other] == INPUTS[question])
      .fold(question, (least, other) => if (other < least) other else least)

  pure def withHookEnded(question: Question, hook: str): Question =
    { ...question, hook: hook, tells: THE_TEXT, isTaken: false, keepsToTheSettings: true }

  pure def withTheEnd(shown: AtTheServer, says: str): AtTheServer =
    { ...shown, end: if (shown.end == NULL) NULL else says }

  def isIn(question: int, call: str): bool = questions.get(question).call == call

  def isAsked(question: int): bool = not(isIn(question, "not asked"))

  def isOfTheState(question: int, state: str): bool = files.get(question).state == state

  def hasNoCall(question: int): bool = files.get(question).calls == Set()

  def equalsOf(question: int): Set[int] =
    QUESTIONS.filter(other => and {
      other != question,
      INPUTS[other] == INPUTS[question],
      questions.get(other).process == questions.get(question).process,
    })

  def runsItsHook(question: int): bool =
    questions.get(question).hook.in(Set("waits", "has allow", "has deny"))

  def isAtTheServer(question: int): AtTheServer = server.get(identifierOf(question))

  def anEndWasSent(question: int): bool = isAtTheServer(question).end != NOTHING

  def endOf(question: int): str =
    if (isOfTheState(question, "allowed")) ALLOW
    else if (isOfTheState(question, "denied") and hasNoCall(question)) DENY
    else NULL

  def hasAnEndToTell(question: int): bool = {
    val told = files.get(question).told
    and {
      isAsked(question),
      LOCKS_THE_HOOK implies not(runsItsHook(question)),
      or {
        told == NOTHING,
        TELLS_A_SECOND_END and told == DENY and endOf(question) == NULL,
      },
    }
  }

  action leaveTheSession = all {
    session' = session,
    answersAreOn' = answersAreOn,
  }

  action leaveTheQuestions = all { questions' = questions }

  action leaveTheFiles = all { files' = files }

  action leaveTheServer = all { server' = server }

  action leaveTheWatcher = all { watcher' = watcher }

  action breakNothing = all { broken' = broken }

  action begin(areOn: bool): bool = all {
    session' = { state: "lives", process: 1 },
    answersAreOn' = areOn,
    questions' = QUESTIONS.mapBy(_ => NOT_ASKED),
    files' = QUESTIONS.mapBy(_ => NEW_FILE),
    server' = QUESTIONS.mapBy(_ => NOT_HEARD_OF),
    watcher' = LOOKING,
    broken' = Set(),
  }

  action init = {
    nondet areOn = Set(true, false).oneOf()
    begin(areOn)
  }

  action turnTheAnswers = all {
    QUESTIONS.exists(runsItsHook),
    session' = session,
    answersAreOn' = not(answersAreOn),
    leaveTheQuestions,
    leaveTheFiles,
    leaveTheServer,
    leaveTheWatcher,
    breakNothing,
  }

  action endTheProcess(state: str): bool = all {
    session.state == "lives",
    state == "is replaced" implies session.process < LAST_PROCESS,
    session' = { ...session, state: state },
    answersAreOn' = answersAreOn,
    questions' = questions.keys().mapBy(question =>
      if (questions.get(question).call.in(Set("waits", "runs")))
        { ...questions.get(question), call: "is cut off" }
      else questions.get(question)
    ),
    leaveTheFiles,
    leaveTheServer,
    leaveTheWatcher,
    breakNothing,
  }

  action replaceTheProcess = all {
    session.state == "is replaced",
    session' = { state: "lives", process: session.process + 1 },
    answersAreOn' = answersAreOn,
    leaveTheQuestions,
    leaveTheFiles,
    leaveTheServer,
    leaveTheWatcher,
    breakNothing,
  }

  action becomeOfAQuestion(question: int, after: Question): bool = all {
    leaveTheSession,
    questions' = questions.set(question, after),
    leaveTheFiles,
    leaveTheServer,
    leaveTheWatcher,
    breakNothing,
  }

  action ask(question: int): bool = all {
    session.state == "lives",
    not(isAsked(question)),
    QUESTIONS.forall(other =>
      other < question and INPUTS[other] == INPUTS[question] implies isAsked(other)
    ),
    becomeOfAQuestion(question,
      { ...NOT_ASKED, process: session.process, call: "waits", hook: "waits" }
    ),
  }

  action answerAtTheTerminal(question: int, call: str): bool = all {
    isIn(question, "waits"),
    becomeOfAQuestion(question, { ...questions.get(question), call: call }),
  }

  action endTheCall(question: int): bool = all {
    isIn(question, "runs"),
    becomeOfAQuestion(question,
      { ...questions.get(question), call: "ran", askedBefore: equalsOf(question).filter(isAsked) }
    ),
  }

  def couldHaveRun(call: int): Set[int] = questions.get(call).askedBefore.union(Set(call))

  def withoutAnAnswer(call: int): Set[int] =
    couldHaveRun(call).filter(question => and {
      isOfTheState(question, "open"),
      COUNTS_THE_QUESTIONS_THAT_ENDED or runsItsHook(question),
    })

  def answeredWithoutACall(call: int, state: str): Set[int] =
    couldHaveRun(call).filter(question => isOfTheState(question, state) and hasNoCall(question))

  def countsFor(call: int): Set[int] = {
    val allowed = answeredWithoutACall(call, "allowed")
    val denied = answeredWithoutACall(call, "denied")
    if (allowed != Set()) allowed
    else if (denied == Set() or withoutAnAnswer(call).exists(runsItsHook)) Set(NONE)
    else denied
  }

  def countedForOne(call: int, answered: int): int -> File =
    files.set(answered, { ...files.get(answered), calls: Set(call) })

  def countedForAllWithoutAnAnswer(call: int): int -> File = {
    val theirs = withoutAnAnswer(call)
    val calls = theirs.map(question => files.get(question).calls).flatten().union(Set(call))
    val haveAllRun = COUNTS_THE_CALLS implies calls.size() >= theirs.size()
    files.keys().mapBy(question => {
      val file = files.get(question)
      if (not(question.in(theirs))) file
      else {
        ...file,
        state: if (haveAllRun) "ran" else file.state,
        calls: file.calls.union(Set(call)),
      }
    })
  }

  def wasDeniedAfterItsCallHadBegun(question: int): bool = and {
    isOfTheState(question, "denied"),
    questions.get(question).call.in(Set("runs", "ran", "is settled")),
  }

  action settle(call: int, answered: int): bool = {
    val after =
      if (answered == NONE) countedForAllWithoutAnAnswer(call) else countedForOne(call, answered)
    val takesOneThatWaits = and {
      QUESTIONS.exists(question =>
        isIn(question, "waits") and after.get(question).state != files.get(question).state
      ),
      not(couldHaveRun(call).exists(wasDeniedAfterItsCallHadBegun)),
    }
    all {
      isIn(call, "ran"),
      answered.in(countsFor(call)),
      leaveTheSession,
      questions' = questions.set(call,
        { ...questions.get(call), call: "is settled", askedBefore: Set() }
      ),
      files' = after,
      leaveTheServer,
      leaveTheWatcher,
      broken' = broken.union(when(takesOneThatWaits, "takes a question that waits from the web")),
    }
  }

  action endTheHook(question: int): bool = all {
    runsItsHook(question),
    becomeOfAQuestion(question, withHookEnded(questions.get(question), "ended")),
  }

  def readsThatAnswersAreOn: bool = READS_THE_SETTINGS_BEFORE_A_REQUEST implies answersAreOn

  action tell(question: int, isTaken: bool): bool = {
    val hook = questions.get(question)
    val shown = isAtTheServer(question)
    val tells = if (readsThatAnswersAreOn) hook.tells else ITSELF_ALONE
    all {
      hook.hook == "waits",
      not(hook.isTaken),
      leaveTheSession,
      questions' = questions.set(question, {
        ...hook,
        tells: tells,
        isTaken: isTaken,
        keepsToTheSettings: hook.keepsToTheSettings and (tells == THE_TEXT implies answersAreOn),
      }),
      leaveTheFiles,
      server' = server.set(identifierOf(question),
        { ...shown, heard: if (shown.heard == THE_TEXT) THE_TEXT else tells }
      ),
      leaveTheWatcher,
      broken' = broken.union(when(anEndWasSent(question), "tells a question after its end")),
    }
  }

  action askForTheAnswer(question: int): bool = {
    val hook = questions.get(question)
    val shown = isAtTheServer(question)
    all {
      hook.hook == "waits",
      hook.isTaken and hook.tells == THE_TEXT,
      readsThatAnswersAreOn,
      leaveTheSession,
      questions' = questions.set(question,
        if (shown.answer == NOTHING or shown.end != NOTHING) hook
        else {
          ...hook,
          hook: if (shown.answer == ALLOW) "has allow" else "has deny",
          keepsToTheSettings: hook.keepsToTheSettings and answersAreOn,
        }
      ),
      leaveTheFiles,
      leaveTheServer,
      leaveTheWatcher,
      broken' = broken.union(when(anEndWasSent(question), "tells a question after its end")),
    }
  }

  action answerOnTheWeb(question: int, answer: str): bool = {
    val shown = server.get(question)
    all {
      shown == { heard: THE_TEXT, answer: NOTHING, end: NOTHING },
      leaveTheSession,
      leaveTheQuestions,
      leaveTheFiles,
      server' = server.set(question, { ...shown, answer: answer }),
      leaveTheWatcher,
      breakNothing,
    }
  }

  def decisionOn(question: int): str = {
    val hook = questions.get(question).hook
    if (not(isOfTheState(question, "open"))) NOTHING
    else if (READS_THE_SETTINGS_AFTER_AN_ANSWER and not(answersAreOn)) NOTHING
    else if (hook == "has deny") DENY
    else if (LEAVES_A_CUT_INPUT_UNDECIDED and INPUTS[question] == CUT) NOTHING
    else ALLOW
  }

  action passOverTheAnswer(question: int): bool = all {
    questions.get(question).hook.in(Set("has allow", "has deny")),
    decisionOn(question) == NOTHING,
    becomeOfAQuestion(question, { ...questions.get(question), hook: "waits" }),
  }

  def callsThatCanGoWith(question: int): Set[int] =
    if (hasNoCall(question)) Set(NONE) else files.get(question).calls

  def answered(question: int, state: str, call: int): int -> File =
    files.keys().mapBy(other => {
      val file = files.get(other)
      if (other == question)
        { ...file, state: state, calls: if (call == NONE) Set() else Set(call) }
      else if (other.in(equalsOf(question)) and file.state == "open")
        { ...file, calls: file.calls.exclude(Set(call)) }
      else file
    })

  action handOver(question: int, call: int, isWritten: bool): bool = {
    val hook = questions.get(question)
    val decision = decisionOn(question)
    val isAllowedByTheWeb = and {
      server.get(question) == { heard: THE_TEXT, answer: ALLOW, end: NOTHING },
      INPUTS[question] == WHOLE,
      hook.keepsToTheSettings,
      answersAreOn,
    }
    all {
      hook.hook.in(Set("has allow", "has deny")),
      decision != NOTHING,
      call.in(callsThatCanGoWith(question)),
      leaveTheSession,
      questions' = questions.set(question, {
        ...withHookEnded(hook, "handed over"),
        call:
          if (hook.call != "waits") hook.call
          else if (decision == ALLOW) "runs"
          else "is refused",
      }),
      files' =
        if (isWritten) answered(question, if (decision == ALLOW) "allowed" else "denied", call)
        else files,
      leaveTheServer,
      leaveTheWatcher,
      broken' = broken.union(
        when(decision == ALLOW and not(isAllowedByTheWeb), "allows what the web did not allow")
      ),
    }
  }

  action tellTheEndFromTheHook(question: int): bool = all {
    not(LEAVES_THE_END_TO_THE_WATCHER),
    questions.get(question).hook == "waits",
    leaveTheSession,
    leaveTheQuestions,
    leaveTheFiles,
    server' = server.set(identifierOf(question), withTheEnd(isAtTheServer(question), NULL)),
    leaveTheWatcher,
    broken' = broken.union(Set("ends a question that is open")),
  }

  action tellTheEnd(question: int): bool = all {
    watcher.phase == "looks",
    hasAnEndToTell(question),
    leaveTheSession,
    leaveTheQuestions,
    leaveTheFiles,
    server' =
      server.set(identifierOf(question), withTheEnd(isAtTheServer(question), endOf(question))),
    watcher' = { phase: "asks", question: question, says: endOf(question) },
    broken' = broken.union(when(runsItsHook(question), "ends a question that is open")),
  }

  action getTheEndTaken = all {
    watcher.phase == "asks",
    leaveTheSession,
    leaveTheQuestions,
    files' = files.set(watcher.question, { ...files.get(watcher.question), told: watcher.says }),
    leaveTheServer,
    watcher' = LOOKING,
    breakNothing,
  }

  action becomeOfTheWatcher(after: Watcher): bool = all {
    leaveTheSession,
    leaveTheQuestions,
    leaveTheFiles,
    leaveTheServer,
    watcher' = after,
    breakNothing,
  }

  action getNoAnswerToTheEnd = all {
    watcher.phase == "asks",
    becomeOfTheWatcher(LOOKING),
  }

  action killTheWatcher = all {
    watcher.phase.in(Set("looks", "asks")),
    becomeOfTheWatcher({ ...LOOKING, phase: "was killed" }),
  }

  action startAnotherWatcher = all {
    watcher.phase == "was killed",
    becomeOfTheWatcher(LOOKING),
  }

  action endTheWatcher = all {
    watcher.phase == "looks",
    session.state == "gone",
    LOOKS_FOR_THE_PROCESS implies not(QUESTIONS.exists(runsItsHook)),
    COUNTS_THE_ENDS_THAT_WAIT implies not(QUESTIONS.exists(hasAnEndToTell)),
    becomeOfTheWatcher({ ...LOOKING, phase: "ended" }),
  }

  action decide(question: int): bool = any {
    passOverTheAnswer(question),
    nondet call = callsThatCanGoWith(question).oneOf()
    nondet isWritten = Set(true, false).oneOf()
    handOver(question, call, isWritten),
  }

  action goOnWith(question: int): bool = any {
    ask(question),
    answerAtTheTerminal(question, "runs"),
    answerAtTheTerminal(question, "is refused"),
    endTheCall(question),
    nondet answered = countsFor(question).oneOf()
    settle(question, answered),
    tell(question, true),
    tell(question, false),
    answerOnTheWeb(question, ALLOW),
    answerOnTheWeb(question, DENY),
    askForTheAnswer(question),
    decide(question),
    endTheHook(question),
    tellTheEndFromTheHook(question),
    tellTheEnd(question),
  }

  action step = any {
    turnTheAnswers,
    endTheProcess("is replaced"),
    endTheProcess("gone"),
    replaceTheProcess,
    nondet question = QUESTIONS.oneOf()
    goOnWith(question),
    getTheEndTaken,
    getNoAnswerToTheEnd,
    killTheWatcher,
    startAnotherWatcher,
    endTheWatcher,
  }

  val allowsOnlyWhatTheWebAllowed: bool = not("allows what the web did not allow".in(broken))

  val decidesOnce: bool = {
    val handedOver = QUESTIONS.filter(question => questions.get(question).hook == "handed over")
    handedOver.map(identifierOf).size() == handedOver.size()
  }

  val endsNoQuestionThatIsOpen: bool = not("ends a question that is open".in(broken))

  val tellsNoQuestionAfterItsEnd: bool = not("tells a question after its end".in(broken))

  val leavesNoQuestionOpen: bool =
    watcher.phase == "ended" and not(QUESTIONS.exists(runsItsHook)) implies
      QUESTIONS.forall(question =>
        server.get(question).heard != NOTHING implies server.get(question).end != NOTHING
      )

  def allIsTold(question: int): bool = and {
    files.get(question).told != NOTHING,
    not(hasAnEndToTell(question)),
    watcher.phase != "asks",
  }

  val showsNoDenialOfACallThatRan: bool =
    QUESTIONS.forall(question =>
      and {
        isIn(question, "is settled"),
        not(equalsOf(question).exists(isAsked)),
        allIsTold(question),
      } implies server.get(question).end != DENY
    )

  val keepsAnEqualQuestionOnTheWeb: bool =
    not("takes a question that waits from the web".in(broken))

  val safe: bool = and {
    allowsOnlyWhatTheWebAllowed,
    decidesOnce,
    endsNoQuestionThatIsOpen,
    tellsNoQuestionAfterItsEnd,
    leavesNoQuestionOpen,
    showsNoDenialOfACallThatRan,
    keepsAnEqualQuestionOnTheWeb,
  }

  run asked(question: int): bool = ask(question).then(tell(question, true))

  run answeredOnTheWeb(question: int, answer: str): bool =
    answerOnTheWeb(question, answer).then(askForTheAnswer(question))

  run decided(question: int, answer: str): bool =
    answeredOnTheWeb(question, answer).then(handOver(question, NONE, true))

  run ranAfterAYes(question: int): bool =
    answerAtTheTerminal(question, "runs").then(endTheCall(question))

  run endTaken(question: int): bool = tellTheEnd(question).then(getTheEndTaken)

  run firstAsked = begin(true).then(asked(FIRST))

  run bothAsked = firstAsked.then(asked(SECOND))

  run sessionEndedAtAQuestion = firstAsked.then(endTheProcess("gone"))

  run deniedWhileItRan =
    firstAsked
      .then(answerAtTheTerminal(FIRST, "runs"))
      .then(decided(FIRST, DENY))
      .then(endTaken(FIRST))
      .then(endTheCall(FIRST))
      .then(settle(FIRST, FIRST))

  run oneOfTwoRanWithoutItsHook =
    bothAsked.then(endTheHook(FIRST)).then(ranAfterAYes(FIRST)).then(settle(FIRST, NONE))

  run oneOfTwoRanWithoutAWrittenAnswer =
    bothAsked
      .then(answeredOnTheWeb(FIRST, ALLOW))
      .then(handOver(FIRST, NONE, false))
      .then(endTheCall(FIRST))
      .then(settle(FIRST, NONE))
}

module asBuilt {
  import questioning(
    INPUTS = ["whole", "whole"],
    LEAVES_A_CUT_INPUT_UNDECIDED = true,
    READS_THE_SETTINGS_BEFORE_A_REQUEST = true,
    READS_THE_SETTINGS_AFTER_AN_ANSWER = true,
    MAKES_A_NEW_IDENTIFIER = true,
    LOCKS_THE_HOOK = true,
    LEAVES_THE_END_TO_THE_WATCHER = true,
    COUNTS_THE_ENDS_THAT_WAIT = true,
    LOOKS_FOR_THE_PROCESS = true,
    TELLS_A_SECOND_END = true,
    COUNTS_THE_CALLS = true,
    COUNTS_THE_QUESTIONS_THAT_ENDED = true
  ).*

  run aCallThatTheWebAllowsRunsAndIsToldAsAllowedTest =
    firstAsked
      .then(decided(FIRST, ALLOW))
      .expect(isIn(FIRST, "runs"))
      .then(endTaken(FIRST))
      .then(endTheCall(FIRST))
      .then(settle(FIRST, FIRST))
      .expect(server.get(FIRST).end == ALLOW and not(hasAnEndToTell(FIRST)) and safe)

  run anEqualQuestionWaitsForAnAnswerOfItsOwnTest =
    firstAsked
      .then(decided(FIRST, ALLOW))
      .then(asked(SECOND))
      .then(askForTheAnswer(SECOND))
      .expect(questions.get(SECOND).hook == "waits" and isIn(SECOND, "waits"))
      .then(decided(SECOND, ALLOW))
      .expect(isIn(SECOND, "runs") and safe)

  run anAnswerThatArrivesWhileTheAnswersAreOffCountsWhenTheyAreOnAgainTest =
    firstAsked
      .then(answeredOnTheWeb(FIRST, ALLOW))
      .then(turnTheAnswers)
      .then(passOverTheAnswer(FIRST))
      .expect(isIn(FIRST, "waits"))
      .then(turnTheAnswers)
      .then(askForTheAnswer(FIRST))
      .then(handOver(FIRST, NONE, true))
      .expect(isIn(FIRST, "runs") and safe)

  run aQuestionThatIsToldWhileTheAnswersAreOffStaysWithoutItsTextTest =
    begin(false)
      .then(asked(FIRST))
      .then(turnTheAnswers)
      .expect(server.get(FIRST).heard == ITSELF_ALONE)
      .then(askForTheAnswer(FIRST))
      .fail()

  run theEndOfAQuestionWaitsForItsHookTest = firstAsked.then(tellTheEnd(FIRST)).fail()

  run aNoAtTheTerminalIsToldAsNullTest =
    firstAsked
      .then(answerAtTheTerminal(FIRST, "is refused"))
      .then(endTheHook(FIRST))
      .then(endTaken(FIRST))
      .expect(server.get(FIRST).end == NULL and not(hasAnEndToTell(FIRST)) and safe)

  run aQuestionIsToldNoMoreAfterItsEndTest =
    firstAsked
      .then(endTheHook(FIRST))
      .then(tellTheEnd(FIRST))
      .then(askForTheAnswer(FIRST))
      .fail()

  run theWatcherOfASessionThatIsGoneWaitsForTheEndOfAQuestionTest =
    sessionEndedAtAQuestion.then(endTheHook(FIRST)).then(endTheWatcher).fail()

  run theEndOfTheLastQuestionIsToldBeforeTheWatcherEndsTest =
    sessionEndedAtAQuestion
      .then(endTheHook(FIRST))
      .then(tellTheEnd(FIRST))
      .then(getNoAnswerToTheEnd)
      .then(endTaken(FIRST))
      .then(endTheWatcher)
      .expect(server.get(FIRST).end == NULL and safe)

  run anotherWatcherTellsTheEndThatWaitedTest =
    firstAsked
      .then(killTheWatcher)
      .then(endTheHook(FIRST))
      .then(startAnotherWatcher)
      .then(endTaken(FIRST))
      .expect(server.get(FIRST).end == NULL and safe)

  run aQuestionThatANewProcessAsksAgainIsAnotherOneTest =
    firstAsked
      .then(endTheProcess("is replaced"))
      .then(replaceTheProcess)
      .then(asked(SECOND))
      .then(endTheHook(FIRST))
      .then(endTaken(FIRST))
      .then(ranAfterAYes(SECOND))
      .then(settle(SECOND, NONE))
      .expect(isOfTheState(FIRST, "open") and isOfTheState(SECOND, "ran") and safe)

  run aDenialOfACallThatRanIsTakenBackTest =
    deniedWhileItRan
      .expect(server.get(FIRST).end == DENY)
      .then(endTaken(FIRST))
      .expect(server.get(FIRST).end == NULL and not(hasAnEndToTell(FIRST)) and safe)

  run twoEqualQuestionsEndWhenTwoCallsRanTest =
    bothAsked
      .then(ranAfterAYes(FIRST))
      .then(settle(FIRST, NONE))
      .expect(isOfTheState(FIRST, "open") and isOfTheState(SECOND, "open"))
      .then(ranAfterAYes(SECOND))
      .then(settle(SECOND, NONE))
      .expect(isOfTheState(FIRST, "ran") and isOfTheState(SECOND, "ran") and safe)

  run aCallThatCountedGoesWithTheQuestionThatTheWebAnswersTest =
    bothAsked
      .then(ranAfterAYes(FIRST))
      .then(settle(FIRST, NONE))
      .then(answeredOnTheWeb(FIRST, DENY))
      .then(handOver(FIRST, FIRST, true))
      .expect(endOf(FIRST) == NULL and isOfTheState(SECOND, "open") and hasNoCall(SECOND))
      .then(ranAfterAYes(SECOND))
      .then(settle(SECOND, NONE))
      .expect(isOfTheState(SECOND, "ran") and safe)

  run theWebStillAllowsAnEqualQuestionAfterTheHookOfTheOtherEndedTest =
    oneOfTwoRanWithoutItsHook
      .expect(isOfTheState(SECOND, "open"))
      .then(answeredOnTheWeb(SECOND, ALLOW))
      .then(handOver(SECOND, FIRST, true))
      .expect(isIn(SECOND, "runs") and safe)

  run anEqualQuestionStaysOpenWhenTheAnswerOfTheOtherIsNotWrittenTest =
    oneOfTwoRanWithoutAWrittenAnswer.expect(isOfTheState(SECOND, "open") and safe)
}

module asBuiltWithACutInput {
  import questioning(
    INPUTS = ["whole", "cut"],
    LEAVES_A_CUT_INPUT_UNDECIDED = true,
    READS_THE_SETTINGS_BEFORE_A_REQUEST = true,
    READS_THE_SETTINGS_AFTER_AN_ANSWER = true,
    MAKES_A_NEW_IDENTIFIER = true,
    LOCKS_THE_HOOK = true,
    LEAVES_THE_END_TO_THE_WATCHER = true,
    COUNTS_THE_ENDS_THAT_WAIT = true,
    LOOKS_FOR_THE_PROCESS = true,
    TELLS_A_SECOND_END = true,
    COUNTS_THE_CALLS = true,
    COUNTS_THE_QUESTIONS_THAT_ENDED = true
  ).*

  run anAllowForACutInputDecidesNothingTest =
    bothAsked
      .then(answeredOnTheWeb(SECOND, ALLOW))
      .then(passOverTheAnswer(SECOND))
      .expect(isIn(SECOND, "waits") and questions.get(SECOND).hook == "waits" and safe)

  run aDenyForACutInputIsHandedOverTest =
    bothAsked.then(decided(SECOND, DENY)).expect(isIn(SECOND, "is refused") and safe)

  run aCallCountsForNoQuestionWithAnotherInputTest =
    bothAsked
      .then(ranAfterAYes(FIRST))
      .then(settle(FIRST, NONE))
      .expect(isOfTheState(FIRST, "ran") and isOfTheState(SECOND, "open") and safe)
}

module allowsACutInput {
  import questioning(
    INPUTS = ["cut"],
    LEAVES_A_CUT_INPUT_UNDECIDED = false,
    READS_THE_SETTINGS_BEFORE_A_REQUEST = true,
    READS_THE_SETTINGS_AFTER_AN_ANSWER = true,
    MAKES_A_NEW_IDENTIFIER = true,
    LOCKS_THE_HOOK = true,
    LEAVES_THE_END_TO_THE_WATCHER = true,
    COUNTS_THE_ENDS_THAT_WAIT = true,
    LOOKS_FOR_THE_PROCESS = true,
    TELLS_A_SECOND_END = true,
    COUNTS_THE_CALLS = true,
    COUNTS_THE_QUESTIONS_THAT_ENDED = true
  ).*

  run aCallRunsThatNobodyReadAsAWholeTest =
    firstAsked
      .then(decided(FIRST, ALLOW))
      .expect(isIn(FIRST, "runs") and not(allowsOnlyWhatTheWebAllowed))
}

module readsNoSettingsBeforeARequest {
  import questioning(
    INPUTS = ["whole"],
    LEAVES_A_CUT_INPUT_UNDECIDED = true,
    READS_THE_SETTINGS_BEFORE_A_REQUEST = false,
    READS_THE_SETTINGS_AFTER_AN_ANSWER = true,
    MAKES_A_NEW_IDENTIFIER = true,
    LOCKS_THE_HOOK = true,
    LEAVES_THE_END_TO_THE_WATCHER = true,
    COUNTS_THE_ENDS_THAT_WAIT = true,
    LOOKS_FOR_THE_PROCESS = true,
    TELLS_A_SECOND_END = true,
    COUNTS_THE_CALLS = true,
    COUNTS_THE_QUESTIONS_THAT_ENDED = true
  ).*

  run anAnswerThatWasAskedForWhileTheAnswersWereOffAllowsTheCallTest =
    firstAsked
      .then(turnTheAnswers)
      .then(answeredOnTheWeb(FIRST, ALLOW))
      .then(turnTheAnswers)
      .then(handOver(FIRST, NONE, true))
      .expect(isIn(FIRST, "runs") and not(allowsOnlyWhatTheWebAllowed))
}

module readsNoSettingsAfterAnAnswer {
  import questioning(
    INPUTS = ["whole"],
    LEAVES_A_CUT_INPUT_UNDECIDED = true,
    READS_THE_SETTINGS_BEFORE_A_REQUEST = true,
    READS_THE_SETTINGS_AFTER_AN_ANSWER = false,
    MAKES_A_NEW_IDENTIFIER = true,
    LOCKS_THE_HOOK = true,
    LEAVES_THE_END_TO_THE_WATCHER = true,
    COUNTS_THE_ENDS_THAT_WAIT = true,
    LOOKS_FOR_THE_PROCESS = true,
    TELLS_A_SECOND_END = true,
    COUNTS_THE_CALLS = true,
    COUNTS_THE_QUESTIONS_THAT_ENDED = true
  ).*

  run anAnswerThatWasOnItsWayAllowsTheCallAfterTheAnswersWereTurnedOffTest =
    firstAsked
      .then(answeredOnTheWeb(FIRST, ALLOW))
      .then(turnTheAnswers)
      .then(handOver(FIRST, NONE, true))
      .expect(isIn(FIRST, "runs") and not(allowsOnlyWhatTheWebAllowed))
}

module takesTheInputAsIdentifier {
  import questioning(
    INPUTS = ["whole", "whole"],
    LEAVES_A_CUT_INPUT_UNDECIDED = true,
    READS_THE_SETTINGS_BEFORE_A_REQUEST = true,
    READS_THE_SETTINGS_AFTER_AN_ANSWER = true,
    MAKES_A_NEW_IDENTIFIER = false,
    LOCKS_THE_HOOK = true,
    LEAVES_THE_END_TO_THE_WATCHER = true,
    COUNTS_THE_ENDS_THAT_WAIT = true,
    LOOKS_FOR_THE_PROCESS = true,
    TELLS_A_SECOND_END = true,
    COUNTS_THE_CALLS = true,
    COUNTS_THE_QUESTIONS_THAT_ENDED = true
  ).*

  run oneAnswerAllowsTwoCallsTest =
    firstAsked
      .then(decided(FIRST, ALLOW))
      .then(asked(SECOND))
      .then(askForTheAnswer(SECOND))
      .then(handOver(SECOND, NONE, true))
      .expect(isIn(SECOND, "runs") and not(decidesOnce))
}

module locksNoHook {
  import questioning(
    INPUTS = ["whole"],
    LEAVES_A_CUT_INPUT_UNDECIDED = true,
    READS_THE_SETTINGS_BEFORE_A_REQUEST = true,
    READS_THE_SETTINGS_AFTER_AN_ANSWER = true,
    MAKES_A_NEW_IDENTIFIER = true,
    LOCKS_THE_HOOK = false,
    LEAVES_THE_END_TO_THE_WATCHER = true,
    COUNTS_THE_ENDS_THAT_WAIT = true,
    LOOKS_FOR_THE_PROCESS = true,
    TELLS_A_SECOND_END = true,
    COUNTS_THE_CALLS = true,
    COUNTS_THE_QUESTIONS_THAT_ENDED = true
  ).*

  run anEndIsToldWhileTheHookRunsTest =
    firstAsked.then(tellTheEnd(FIRST)).expect(not(endsNoQuestionThatIsOpen))

  run aQuestionIsToldAfterItsEndTest =
    begin(true)
      .then(ask(FIRST))
      .then(tellTheEnd(FIRST))
      .then(tell(FIRST, true))
      .expect(not(tellsNoQuestionAfterItsEnd))
}

module tellsTheEndFromTheHook {
  import questioning(
    INPUTS = ["whole"],
    LEAVES_A_CUT_INPUT_UNDECIDED = true,
    READS_THE_SETTINGS_BEFORE_A_REQUEST = true,
    READS_THE_SETTINGS_AFTER_AN_ANSWER = true,
    MAKES_A_NEW_IDENTIFIER = true,
    LOCKS_THE_HOOK = true,
    LEAVES_THE_END_TO_THE_WATCHER = false,
    COUNTS_THE_ENDS_THAT_WAIT = true,
    LOOKS_FOR_THE_PROCESS = true,
    TELLS_A_SECOND_END = true,
    COUNTS_THE_CALLS = true,
    COUNTS_THE_QUESTIONS_THAT_ENDED = true
  ).*

  run anAnswerIsAskedForAfterTheEndTest =
    firstAsked
      .then(tellTheEndFromTheHook(FIRST))
      .then(askForTheAnswer(FIRST))
      .expect(not(tellsNoQuestionAfterItsEnd))
}

module forgetsTheEndsThatWait {
  import questioning(
    INPUTS = ["whole"],
    LEAVES_A_CUT_INPUT_UNDECIDED = true,
    READS_THE_SETTINGS_BEFORE_A_REQUEST = true,
    READS_THE_SETTINGS_AFTER_AN_ANSWER = true,
    MAKES_A_NEW_IDENTIFIER = true,
    LOCKS_THE_HOOK = true,
    LEAVES_THE_END_TO_THE_WATCHER = true,
    COUNTS_THE_ENDS_THAT_WAIT = false,
    LOOKS_FOR_THE_PROCESS = true,
    TELLS_A_SECOND_END = true,
    COUNTS_THE_CALLS = true,
    COUNTS_THE_QUESTIONS_THAT_ENDED = true
  ).*

  run theWatcherEndsBeforeItToldTheEndOfTheLastQuestionTest =
    sessionEndedAtAQuestion
      .then(endTheHook(FIRST))
      .then(endTheWatcher)
      .expect(not(leavesNoQuestionOpen))
}

module looksForNoProcess {
  import questioning(
    INPUTS = ["whole"],
    LEAVES_A_CUT_INPUT_UNDECIDED = true,
    READS_THE_SETTINGS_BEFORE_A_REQUEST = true,
    READS_THE_SETTINGS_AFTER_AN_ANSWER = true,
    MAKES_A_NEW_IDENTIFIER = true,
    LOCKS_THE_HOOK = true,
    LEAVES_THE_END_TO_THE_WATCHER = true,
    COUNTS_THE_ENDS_THAT_WAIT = true,
    LOOKS_FOR_THE_PROCESS = false,
    TELLS_A_SECOND_END = true,
    COUNTS_THE_CALLS = true,
    COUNTS_THE_QUESTIONS_THAT_ENDED = true
  ).*

  run aHookThatOutlivesTheWatcherLeavesItsQuestionOpenTest =
    sessionEndedAtAQuestion
      .then(endTheWatcher)
      .then(endTheHook(FIRST))
      .expect(not(leavesNoQuestionOpen))
}

module tellsOneEndAlone {
  import questioning(
    INPUTS = ["whole"],
    LEAVES_A_CUT_INPUT_UNDECIDED = true,
    READS_THE_SETTINGS_BEFORE_A_REQUEST = true,
    READS_THE_SETTINGS_AFTER_AN_ANSWER = true,
    MAKES_A_NEW_IDENTIFIER = true,
    LOCKS_THE_HOOK = true,
    LEAVES_THE_END_TO_THE_WATCHER = true,
    COUNTS_THE_ENDS_THAT_WAIT = true,
    LOOKS_FOR_THE_PROCESS = true,
    TELLS_A_SECOND_END = false,
    COUNTS_THE_CALLS = true,
    COUNTS_THE_QUESTIONS_THAT_ENDED = true
  ).*

  run aCallThatRanStaysDeniedOnTheWebTest =
    deniedWhileItRan.expect(not(showsNoDenialOfACallThatRan))
}

module endsEachEqualQuestionAtOnce {
  import questioning(
    INPUTS = ["whole", "whole"],
    LEAVES_A_CUT_INPUT_UNDECIDED = true,
    READS_THE_SETTINGS_BEFORE_A_REQUEST = true,
    READS_THE_SETTINGS_AFTER_AN_ANSWER = true,
    MAKES_A_NEW_IDENTIFIER = true,
    LOCKS_THE_HOOK = true,
    LEAVES_THE_END_TO_THE_WATCHER = true,
    COUNTS_THE_ENDS_THAT_WAIT = true,
    LOOKS_FOR_THE_PROCESS = true,
    TELLS_A_SECOND_END = true,
    COUNTS_THE_CALLS = false,
    COUNTS_THE_QUESTIONS_THAT_ENDED = true
  ).*

  run oneCallEndsTwoQuestionsTest =
    bothAsked
      .then(ranAfterAYes(FIRST))
      .then(settle(FIRST, NONE))
      .expect(isIn(SECOND, "waits") and not(keepsAnEqualQuestionOnTheWeb))
}

module countsTheOpenQuestionsAlone {
  import questioning(
    INPUTS = ["whole", "whole"],
    LEAVES_A_CUT_INPUT_UNDECIDED = true,
    READS_THE_SETTINGS_BEFORE_A_REQUEST = true,
    READS_THE_SETTINGS_AFTER_AN_ANSWER = true,
    MAKES_A_NEW_IDENTIFIER = true,
    LOCKS_THE_HOOK = true,
    LEAVES_THE_END_TO_THE_WATCHER = true,
    COUNTS_THE_ENDS_THAT_WAIT = true,
    LOOKS_FOR_THE_PROCESS = true,
    TELLS_A_SECOND_END = true,
    COUNTS_THE_CALLS = true,
    COUNTS_THE_QUESTIONS_THAT_ENDED = false
  ).*

  run theCallOfAQuestionWhoseHookEndedEndsTheOtherTest =
    oneOfTwoRanWithoutItsHook
      .expect(isIn(SECOND, "waits") and not(keepsAnEqualQuestionOnTheWeb))

  run theCallOfAnAnswerThatWasNotWrittenEndsTheOtherTest =
    oneOfTwoRanWithoutAWrittenAnswer
      .expect(isIn(SECOND, "waits") and not(keepsAnEqualQuestionOnTheWeb))
}
