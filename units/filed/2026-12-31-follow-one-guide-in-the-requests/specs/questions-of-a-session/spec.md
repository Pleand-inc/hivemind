# questions-of-a-session

## MODIFIED Requirements

### Requirement: What is asked leaves the computer only when its person turned the answers on

While the settings do not hold `answers` with the value `true`, the server gets the identifier of a question alone, and the computer asks for no answer to it. Nothing that the server sends changes this. An answer that arrives while `answers` is not `true` counts as none. A question that was sent in this way once stays without what it asks.

#### Scenario: The answers are off

- **WHEN** `answers` is `false`, in another case is missing, the server answers `POST /holds`, a step, a heartbeat and the question with 200 and a body that holds `"answer":"allow"` and `"answers":true`, and the session waits for 15 seconds
- **THEN** the body of the question is `{}`, the server gets no `GET`, and the hook still runs and has printed nothing

#### Scenario: The answers are turned off while a question is open

- **WHEN** the server took a question with what it asks, `answers` is set to `false`, the web allows the call, and 10 seconds later `answers` is set to `true` again
- **THEN** the server gets no `GET` while `answers` is `false`, the call is not allowed in that time, and it is allowed after that

#### Scenario: The answers are turned off while an answer is on its way

- **WHEN** the server holds its answer to the `GET` back, `answers` is set to `false`, and the server then answers `{"answer":"allow"}`
- **THEN** the call is not allowed, and the hook still runs

#### Scenario: The answers are turned off before the server took a question

- **WHEN** the server answers a question with what it asks with 500, `answers` is set to `false`, and the server takes the question
- **THEN** the server took the body `{}` at the path with the same identifier, and gets no `GET` for it, also after `answers` is `true` again

#### Scenario: The answers are turned on while a question is open

- **WHEN** the server took a question while `answers` was `false`, and `answers` is set to `true`
- **THEN** the server gets neither what this question asks nor a `GET` for it, and what the next question asks

### Requirement: A choice and a plan are told without what they ask

A question of the tool `AskUserQuestion` and one of the tool `ExitPlanMode` are told with the identifier alone, whatever `answers` says, and the computer asks for no answer to them.

#### Scenario: The answers are on

- **WHEN** the session has a question of `AskUserQuestion`, and in another case one of `ExitPlanMode`
- **THEN** the body of the question is `{}`, the server gets no `GET`, and the hook still runs

### Requirement: A question ends when its call ran

After a yes at the terminal, `hivemind question ask` ends within 3 seconds after the call ran, with 0 and without a decision, also when an answer of the web arrives at that moment. A call that is not equal to the question does not end it, and neither does one of the session of another work.

#### Scenario: A yes at the terminal

- **WHEN** a question is open and its call ran, and in another case failed, which is told by the event `PostToolUseFailure`
- **THEN** the hook ends within 3 seconds with 0 and empty outputs, and the server gets the end with the answer `null`

#### Scenario: An answer that comes too late

- **WHEN** the server holds its answer to the `GET` back, the call ran, and the server then answers `{"answer":"deny"}`
- **THEN** the outputs of the hook are empty, and the server gets the end with the answer `null` and no other one

#### Scenario: Other calls

- **WHEN** a question is open, and a call ran with another prompt, with another tool, with another input, without a prompt, and one that is equal in the session of a second work
- **THEN** the hook still runs 5 seconds after each

#### Scenario: Keys in another order, and a session that Claude Code started anew

- **WHEN** the event of the call has the keys of the input in another order, and in another case neither the event of the question nor that of the call has a `prompt_id`
- **THEN** the hook ends within 3 seconds each time

#### Scenario: A choice

- **WHEN** a question of `AskUserQuestion` is open, and its call ran with the keys `answers` and `annotations` in its input beside those of the question, and in another case one of `ExitPlanMode` whose call ran with another input
- **THEN** the hook ends within 3 seconds each time

### Requirement: Equal questions are kept apart by the number of the calls that ran

A call that ran counts for one equal question that the web allowed and for which none counted yet. When there is none, it counts for the equal questions without an answer, which are those that are open and those whose hook ended without a decision that it wrote down. The open ones end when as many calls counted for these as they are together. When none is open, the call counts for one that the web denied, and for those whose hook ended when the web denied none. When the web allows or denies one of several questions without an answer, a call that counted for them counts for that one from then on. A call counts for no question that was asked after it ran.

#### Scenario: Two equal questions, one allowed on the web

- **WHEN** two equal questions are open, the web allows the first, and its call ran
- **THEN** the second is still open 5 seconds later, and ends when a second equal call ran

#### Scenario: Two equal questions, one answered at the terminal

- **WHEN** two equal questions are open, and one equal call ran
- **THEN** both are open 5 seconds later, the web can still allow or deny each, and both end when a second equal call ran

#### Scenario: One of two is allowed after a call ran

- **WHEN** two equal questions are open, one equal call ran, the web allows the first, and a second equal call ran
- **THEN** the second is open until the second call ran, and ends then

#### Scenario: One of two is denied

- **WHEN** two equal questions are open, the web denies the first, and one equal call ran
- **THEN** the second ends within 3 seconds, and the server gets no second end of the first

#### Scenario: One of two is denied after a call ran

- **WHEN** two equal questions are open, one equal call ran, and the web denies the first
- **THEN** the second is still open 5 seconds later, the last end of the first has the answer `null`, and the second ends when a second equal call ran

#### Scenario: One after the other

- **WHEN** a question ended because its call ran, and the session has an equal question after that
- **THEN** the second is open until a second equal call ran

#### Scenario: The hook of one of two ended

- **WHEN** two equal questions are open, the hook of the first gets the signal 9, in another case the server answers the first with 409, and one equal call ran
- **THEN** the second is still open 5 seconds later each time, the web can still allow it, and in a third case, in which the web does not answer, it ends when a second equal call ran

#### Scenario: A call after the hook of its question ended

- **WHEN** the hook of a question gets the signal 9, its call ran, the session has an equal question after that, and the call of that one ran
- **THEN** the hook of the second ends within 3 seconds

### Requirement: A question ends with the process of its session

`hivemind question ask` looks every second whether the process is there that `CLAUDE_PID` named when it began. When it is gone, the hook ends within 3 seconds, without a decision. Claude Code can start the process of a session anew and ask the question again, which is then another question.

#### Scenario: The process is killed and replaced

- **WHEN** the process of the session is killed with the signal 9 while a question is open, and the process that replaces it has an equal question
- **THEN** the hook of the first question ends within 3 seconds with an empty standard output, and the server gets its end with the answer `null` and the second question with another identifier

#### Scenario: Another process has the number

- **WHEN** at a look another process has the number of the process of the session
- **THEN** the hook ends as when no process has it

### Requirement: The watcher tells the end of a question

The watcher looks every second for a question of its work whose hook runs no more, however the hook ended, and tells its end. It says `allow` or `deny` when the hook handed that to Claude Code, and `null` otherwise, also when the hook could not write down what it handed over. It needs no turn for it, so a run or a command that is at work holds no end back. While the watcher waits for an answer or for the list of sessions, it tells the end after that. After an end that is not taken the others wait until the next heartbeat is due, and the end whose last try is the longest ago goes first. A watcher that is started later tells the ends that wait. No run starts one after the session told the end of its work, and the ends that waited for it are then missing.

#### Scenario: The hook is ended

- **WHEN** the hook of a question gets the signal 15, and in another case the signal 9
- **THEN** the server gets the end with the answer `null` once, within 5 seconds

#### Scenario: A run or a command is at work

- **WHEN** a run waits for its agent for 20 seconds, and in another case a command of the session waits for the answer to a step for 9 seconds, and the hook of a question ends
- **THEN** the server gets the end within 5 seconds each time

#### Scenario: The watcher waits for an answer

- **WHEN** the server answers a heartbeat of W after 8 seconds, and the hook of a question ends in that time
- **THEN** the server gets the end within 5 seconds after that answer

#### Scenario: The watcher waits for the list of sessions

- **WHEN** the process of the session is gone, the program of the list gives another process for the session after 6 seconds, and the hook of a question ends in that time
- **THEN** the server gets the end within 5 seconds after the list came

#### Scenario: What was handed over cannot be written down

- **WHEN** the server took the question, the files in `~/.hivemind/questions` can then be read and not written, and the web allows the call
- **THEN** the call is allowed, and the server gets the end with the answer `null`

#### Scenario: Nothing watches the session for a time

- **WHEN** the watcher of W was killed, the hook of a question gets the signal 15, and a run starts later, and in another case the session had told `work-completed` before
- **THEN** the server gets the end after the run started the watcher and not before, and in the other case gets no end

#### Scenario: The end is not taken

- **WHEN** the server gives no answer to the ends of two questions that ended at the same moment, and the session lives on
- **THEN** the server gets one of the two, no end after it until the next heartbeat is due, and the heartbeats of W go on between 60 and 85 seconds apart

#### Scenario: One end is never taken

- **WHEN** the server answers the end of one question with 500 each time and that of a second with 204, both ended at the same moment, and the session lives on
- **THEN** the server gets the end of the second within 90 seconds

### Requirement: The ends of the last questions are told before the watcher ends

When the session is gone, an end of a question that waits counts for the watcher as a step that waits: it tells it at its tries, and ends when nothing waits or after the fifth try. An end that was not taken by then is told no more.

#### Scenario: The server stays away

- **WHEN** a question is open, the server answers each request with 500 from then on, the hook and the process of the session end, and after the watcher ended the server answers with 204 and a run starts
- **THEN** the server got the end five times or more before the watcher ended, and gets it no more

#### Scenario: The session is stopped at a question

- **WHEN** a question is open, the server answers its end with 500 twice and then with 204, and the hook and the process of the session end at the same moment
- **THEN** the server gets the end with the answer `null` three times and `session-ended`, and no watcher of W runs 60 seconds later
