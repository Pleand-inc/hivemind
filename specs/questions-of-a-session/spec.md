# questions-of-a-session

## Purpose

States what `hivemind` does when a session that it started waits at a question for a permission: how the session gets the hooks that notice it, when the server hears what is asked, how an answer from the web decides the call, and how a question ends.

A question is one call of a tool for which Claude Code asks somebody for a permission. It is open while its hook runs. A hook is a command that Claude Code runs at an event of a session, and gives the event as JSON on the standard input:

| Event | When it comes | The hook |
| --- | --- | --- |
| `PermissionRequest` | Claude Code asks for a permission. The question stands at the terminal of the session at the same time, and the first answer counts | `hivemind question ask <identifier>`, which runs for as long as the question is open |
| `PostToolUse`, `PostToolUseFailure` | A call ran, with success or without | `hivemind question settle <identifier>`, which ends at once |

`<identifier>` is that of the work. Claude Code ends the first hook with the signal 15 when somebody says no at the terminal, when the session is stopped and when the time of the hook is over. After a yes at the terminal it lets the hook run on. `CLAUDE_PID` in the environment of a hook is the number of the process of its session.

Two questions of a session are equal when their prompts, their tools and their inputs are the same. The prompt is `prompt_id` of the event, the tool `tool_name`, and the input `tool_input`, compared as JSON, in which the order of keys counts for nothing. An event without `prompt_id` has the same prompt as each other one without it. For the tools `AskUserQuestion` and `ExitPlanMode` the input is not compared. A call and a question are equal in the same way.

The agent and the session are those of the spec `sessions-of-a-work`, a run and a record those of `taking-work`, the watcher that of `watching-a-session`, the settings those of `settings-of-a-computer`, and the requests, the identifier of a question and the bodies those of `requests-to-the-server`.

In the scenarios W is the work `0b7c1f0e-5d0a-4c39-9a55-2f6f1c0a7e11`, whose session a run started and told, `answers` is `true`, the server is one that the test starts and answers each request of a question with 204 or `{"answer":null}` and with `Retry-After: 1`, the watcher of W runs, the process of the session is one of the test that goes on, and the test runs the hooks as Claude Code does, with that process in `CLAUDE_PID`. A question is one of `Bash` with the input `{"command":"uname -s","description":"Print the kernel name"}` and the prompt `1f08d2b0-dd39-41b1-8a15-83abff2e3e87`. That a call ran means that `hivemind question settle` gets the event `PostToolUse` of the same prompt, tool and input. All this holds unless a scenario says otherwise.

## Requirements

### Requirement: A session of Claude Code is started with the hooks of `hivemind`

When the program of `agent` has the file name `claude`, a run gives it two arguments before the other words of `agent`: `--settings` and an object in JSON. The object holds the three hooks and nothing else. Each hook names the identifier of the work and the full path at which the running program was found when it was started, and a link there as the link, so that an update that changes the link reaches the sessions that live. The hook of `PermissionRequest` may run for 86,400 seconds and the others for 10. `hivemind` writes no settings file of Claude Code for it.

#### Scenario: No agent is named

- **WHEN** the settings have no `agent`, `claude` is a program of the test, and a run of `/opt/hivemind` starts the session of W
- **THEN** `claude` gets the arguments `--settings`, the JSON `{"hooks":{"PermissionRequest":[{"hooks":[{"type":"command","command":"/opt/hivemind","args":["question","ask","0b7c1f0e-5d0a-4c39-9a55-2f6f1c0a7e11"],"timeout":86400}]}],"PostToolUse":[{"hooks":[H]}],"PostToolUseFailure":[{"hooks":[H]}]}}` with `{"type":"command","command":"/opt/hivemind","args":["question","settle","0b7c1f0e-5d0a-4c39-9a55-2f6f1c0a7e11"],"timeout":10}` in the place of H, `--bg`, and the text of the start, in this order, and `~/.claude` is as it was

#### Scenario: A path, and words of the person

- **WHEN** `agent` is `["/opt/bin/claude", "--bg", "--model", "haiku", "--"]`, and `answers` is `false`
- **THEN** `/opt/bin/claude` gets `--settings`, the hooks, `--bg`, `--model`, `haiku`, `--` and the text of the start, in this order

#### Scenario: A link to the program

- **WHEN** `/usr/local/bin/hivemind` is a link to `/opt/hivemind-1.2/hivemind`, and `hivemind work take` starts the session of W with `/usr/local/bin` in `PATH`, and in another case as `/usr/local/bin/hivemind work take`
- **THEN** each of the three hooks names `/usr/local/bin/hivemind` each time

### Requirement: An agent that cannot be given the hooks is started as before

When the program of `agent` has another file name than `claude`, when one of its other words is `--settings` or begins with `--settings=`, and when the path that the hooks would name is no text in UTF-8, which JSON cannot hold, a run adds the text of the start alone. The session starts, and the server hears of no question of it.

#### Scenario: Settings of the person, and another program

- **WHEN** `agent` is `["claude", "--bg", "--settings", "/srv/s.json"]`, `["claude", "--settings={}", "--bg"]`, `["/opt/agent", "--in"]` and `["/opt/claude-work", "--bg"]`, each in a case of its own, and a run starts the session of W
- **THEN** the agent gets the words of `agent` and the text of the start alone, the server gets `session-started` and no question, and the run ends with 0

#### Scenario: A path that is no text

- **WHEN** `agent` is `["claude", "--bg"]`, and the path of `hivemind` holds the byte `0xFF`, on a system whose files can have such a name
- **THEN** the agent gets `--bg` and the text of the start alone, and the run ends with 0

### Requirement: The server hears of each question of a session

`hivemind question ask` makes a new identifier for its question and tells the question to the server at once. It does so whatever else of `hivemind` is at work, while `take` is `false`, and after the session told the end of its work.

#### Scenario: Two questions at once

- **WHEN** the session has two open questions, one of them of a subagent with `agent_id` in its event, and the web allows the second
- **THEN** the server got two questions with different identifiers within 5 seconds, the call of the second is allowed, and the first is still open

#### Scenario: Something else is at work, and the taking is off

- **WHEN** a run waits for its agent for 20 seconds, a command of the session or the watcher waits for the answer to a step for 9 seconds, `take` is `false`, or the session told that its work is completed or that it failed, each in a case of its own, and the session has a question
- **THEN** the server gets the question within 5 seconds each time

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

### Requirement: An answer from the web decides the one call that was asked

When the server answers `allow` or `deny`, `hivemind question ask` prints that decision for Claude Code and ends with 0. The decision holds no rule for later calls, no changed input and no change of the mode of the session.

#### Scenario: The call is allowed

- **WHEN** the web allows the call
- **THEN** the standard output of the hook is `{"hookSpecificOutput":{"hookEventName":"PermissionRequest","decision":{"behavior":"allow"}}}`, its standard error is empty, and it ends with 0

#### Scenario: The call is denied

- **WHEN** the web denies the call
- **THEN** the standard output of the hook is `{"hookSpecificOutput":{"hookEventName":"PermissionRequest","decision":{"behavior":"deny","message":"The person who handed the work over denied this on the web."}}}`, its standard error is empty, and it ends with 0

#### Scenario: The same call again

- **WHEN** the web allowed the call, the call ran, and the session has an equal question
- **THEN** the server gets a question with another identifier, and the second call is not allowed until the web allows it

### Requirement: Without an answer from the web `hivemind` decides nothing

While no `allow` or `deny` came, `hivemind question ask` prints nothing and goes on asking, and the question stays at the terminal. An `allow` for an input that was cut counts as no answer. While the settings cannot be used, no key is set, or the settings name another server than the one that took the question, the hook sends nothing, and it goes on when they are as before. When it ends without an answer, it prints nothing on its standard output.

#### Scenario: Nothing that is an answer

- **WHEN** the server cannot be reached, answers `{"answer":"yes"}`, and answers `{"answer":"allow"}` for an input with 65,537 bytes, each in a case of its own for 15 seconds
- **THEN** the hook still runs each time, its outputs are empty, and in the first two cases the call is allowed when the server then answers `{"answer":"allow"}`

#### Scenario: Another server is named

- **WHEN** the server took the question, `server` is changed to the address of a second server that answers each `GET` with `{"answer":"allow"}`, and 10 seconds later is changed back, and the web allows the call
- **THEN** the second server gets no request from the hook, the call is not allowed in that time, and it is allowed after it

#### Scenario: A no to an input that was cut

- **WHEN** the input has 65,537 bytes, and the web denies the call
- **THEN** the call is denied

#### Scenario: The settings and the key are away for a time

- **WHEN** the settings file is removed for 10 seconds while a question is open, in another case the key, and the web allows the call after that
- **THEN** the server gets no request of the question in that time, and the call is allowed after it

#### Scenario: The hook is ended

- **WHEN** the hook gets the signal 15 while it waits for the answer to a `GET`, and the server then answers `{"answer":"allow"}`
- **THEN** the standard output of the hook is empty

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

### Requirement: What a question asks is kept in no file and shown nowhere

The input of a call stands in the memory of `hivemind question ask` and in its request to the server, and nowhere else: in no file, in no argument, in no variable of the environment, and in no output of a command of `hivemind`. The same holds for what a call gave back, which is a part of the events `PostToolUse` and `PostToolUseFailure`.

#### Scenario: An input with a password

- **WHEN** the input of the question holds `s3cret-in`, and the result of its call, in another case the error with which it failed, `s3cret-out`, the server fails for a time, `hivemind session list`, `hivemind hook show` and `hivemind work take` run, the call ran, and each file in `~/.hivemind` and in the folder for temporary files, the arguments and the environment of each process of `hivemind` and the outputs of these commands and of both hooks are read before and after that
- **THEN** neither `s3cret-in` nor `s3cret-out` stands in any of them

### Requirement: What is kept of a question goes with the watcher

`hivemind` keeps in `~/.hivemind/questions` for each question of a session that lives its identifier, a digest of its prompt, tool and input, how it ended and what the server heard of it. When the watcher ends because the session is gone, it removes what was kept of the questions of its work.

#### Scenario: What the files hold

- **WHEN** the web denied one question of W, a second one with another input is open, and `~/.hivemind/questions` is read
- **THEN** it holds the identifiers of both, two different digests, that the first was denied and what the server heard of its end, and neither `Bash` nor `uname`

#### Scenario: The session ends

- **WHEN** two questions of W ended, a question of a second work is open, and the process of the session of W ends
- **THEN** nothing of the questions of W is left in `~/.hivemind/questions` 60 seconds later, and the web can still allow the call of the second work

### Requirement: A hook that cannot do its work leaves the call as it is

When the event cannot be read, `CLAUDE_PID` names no process that is there, the computer holds no record of the work, or `~/.hivemind/questions` cannot be written, `hivemind question ask` sends no request, prints nothing on its standard output, ends with 1, and says in one line of its standard error that this question is not told and why. The line holds nothing of the event. The question stays at the terminal.

#### Scenario: Something is missing

- **WHEN** the standard input is `{"tool_input":{"command":"s3cret"`, `CLAUDE_PID` is not set or is the number of a process that ended, the identifier is one that no run took, or `~/.hivemind/questions` is a file, each in a case of its own
- **THEN** the hook ends with 1 within 2 seconds, its standard output is empty, its standard error is one line that says that this question is not told, names the event, `CLAUDE_PID`, the identifier or the path as the cause, and does not hold `s3cret`, and the server gets no request of it

### Requirement: The hook of a call that ran holds nothing back

`hivemind question settle` sends no request, prints nothing on its standard output and ends with 0, whatever it met. For a call that is equal to no question it writes nothing. When it cannot write down that a call ran, the question of that call stays open as if the call had not run.

#### Scenario: A call without a question

- **WHEN** a call ran for which nobody was asked, while the server is away and a run is at work
- **THEN** the hook ends with 0 within 2 seconds, its outputs are empty, no file in `~/.hivemind` has changed, and the server gets no request of it

#### Scenario: An event that cannot be read

- **WHEN** the standard input of the hook is `{`, and in another case the identifier is one that no run took
- **THEN** it ends with 0, and its outputs are empty

#### Scenario: A call that cannot be written down

- **WHEN** a question is open, the files in `~/.hivemind/questions` can be read and not written, and its call ran
- **THEN** `hivemind question settle` ends with 0, its standard output is empty, and `hivemind question ask` still runs 5 seconds later
