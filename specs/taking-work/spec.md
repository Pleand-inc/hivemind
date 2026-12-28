# taking-work

## Purpose

States what `hivemind work take` does: when it asks the server for a work, in which order it records the work, starts the session and tells the server, and what it does after a run that was stopped.

A run is one start of `hivemind work take`. The requests, the work, its identifier, its hold and its steps are those of the spec `requests-to-the-server`, the agent and its session those of `sessions-of-a-work`, and the settings and the key those of `settings-of-a-computer`. A record is what the computer keeps of one work, in `~/.hivemind/works/`.

In the scenarios the settings are complete and turn the taking on, a key is set, the server and the agent are ones that the test starts, the agent starts a session whose process goes on and is found, and ends with 0, nothing is said of what the watcher of the spec `watching-a-session` sends, and W is the work `0b7c1f0e-5d0a-4c39-9a55-2f6f1c0a7e11`, which the server gives with a hold of 300 seconds, unless a scenario says otherwise.

## Requirements

### Requirement: `hivemind work take` takes one work and starts a session for it

A run asks the server for one work, starts one session for it, tells the server the step, and ends. It asks nothing at the keyboard.

#### Scenario: The server has two works

- **WHEN** the server has W and a second work, and `hivemind work take` runs once without a terminal and with a closed standard input, and in another case at a terminal at which nobody types
- **THEN** the agent was started once, for W, the server got one `POST /holds` and after it the step `session-started` of W, and the run ended

### Requirement: A run says how it ended

A run ends with 0 when it started a session and the server took the step, or when the server had no work, and in both cases each watcher that the run had to start was started. It ends with 1 otherwise. It prints the identifier of the work for which it started a session as one line on its standard output, and nothing else there. For each other end, for a step that the server did not take and for a watcher that was not started, it writes a line to its standard error that says what happened. A watcher that ended before it watched its session was not started. No line holds the key.

#### Scenario: A session was started

- **WHEN** a run starts a session for W, and the server takes the step
- **THEN** the run ends with 0, and its standard output is the identifier of W and a line end

#### Scenario: No work

- **WHEN** the server has no work
- **THEN** the run ends with 0, its standard output is empty, and its standard error says that the server has no work for this computer and does not hold the key

#### Scenario: The start failed

- **WHEN** the agent ends with 1
- **THEN** the run ends with 1, its standard output is empty, and its standard error holds the identifier of W and `agent-failed`, and not the key

#### Scenario: The server did not take the step

- **WHEN** the session of W was started, and the server answers its step with 500
- **THEN** the run ends with 1, its standard output is the identifier of W and a line end, and its standard error says that `hivemind` tells the step later, and does not hold the key

#### Scenario: The server gave the work to another computer

- **WHEN** the session of W was started, and the server answers its step with 409, and in another case with 404
- **THEN** the run ends with 1, its standard output is the identifier of W and a line end, and its standard error says that the server does not count W as a work of this computer, and neither says that the step is told later nor holds the key

#### Scenario: The watcher was not started

- **WHEN** the agent removes the file of the program `hivemind` that the run is, in another case `~/.hivemind/sessions` cannot be written, and the agent starts its session and ends with 0
- **THEN** the server gets `session-started` of W and the session goes on, the run ends with 1, its standard output is the identifier of W and a line end, and its standard error says that nothing watches the session of W, and does not hold the key

#### Scenario: The server gave no work that can be read

- **WHEN** the server cannot be reached, answers `POST /holds` with 401, with 500, or with a body that is no JSON, each in a run of its own
- **THEN** each run ends with 1, its standard output is empty, and its standard error tells the four apart and does not hold the key

### Requirement: A computer takes work only after its person turned the taking on

While the settings do not hold `take` with the value `true`, a run sends no request and starts no session, and ends with 1 and a line that names `take` and the settings file.

#### Scenario: The taking was never turned on

- **WHEN** the settings hold no `take`, and in another run `take` is `false`
- **THEN** each run ends with 1, its standard error names `take` and `~/.hivemind/settings.json`, the server gets no request, and the agent is not started

#### Scenario: The taking was turned off after a step was not told

- **WHEN** the server did not take the step of W, the person sets `take` to `false`, and `hivemind work take` runs
- **THEN** the server gets no request

### Requirement: A run asks only when the computer is ready for a session

Before its first request a run looks whether the settings can be used, whether the folder for sessions is a folder, whether a key is set, and whether each record can be read. When one of them fails, the run sends no request, ends with 1, and names in its standard error the file or the folder at fault.

#### Scenario: Something is missing

- **WHEN** there is no settings file, the folder of the settings does not exist, the folder of the settings is a file, no key is set, or the record of an earlier work is a file that holds `{`, each in a run of its own
- **THEN** each run ends with 1 and names that file or folder, and the server gets no request

### Requirement: One run at a time

While one run works, a second run of the same person sends no request, starts no session, and ends with 1 and a line that says that another run is at work. A run that was stopped, in whatever way, holds no other run back, also while the agent that it started still runs.

#### Scenario: Two runs at once

- **WHEN** the agent takes 5 seconds to end, and a second run starts while the first waits for it
- **THEN** the second run ends with 1 before the first ends, its standard error says that another run is at work, the server gets no request of it, and the agent was started once

#### Scenario: Two persons at once

- **WHEN** a run waits for its agent, and a run with another `HOME` starts, whose folder holds settings and a key of its own
- **THEN** the second run takes a work and starts its session before the first ends

#### Scenario: A run after one that was killed

- **WHEN** a run is killed with the signal 9 while the agent that it started still runs, and another run starts
- **THEN** the second run sends its requests

#### Scenario: A run that was stopped while it wrote a record

- **WHEN** `~/.hivemind/works` holds the half of a record under the name that a run gives a record before it is whole, and a run starts
- **THEN** the run takes W and starts its session

### Requirement: A work is on the disk before its session is started

A run writes the record of a work, with its identifier and what it asks, to the disk before it starts the agent. When it cannot write the record, it starts no agent, tells no step, and ends with 1.

#### Scenario: The agent looks for the record

- **WHEN** the agent is started for W and runs `hivemind work show` with the identifier of W at once
- **THEN** the command prints what W asks

#### Scenario: The record cannot be written

- **WHEN** `~/.hivemind/works` cannot be written, and the server gives W
- **THEN** the run ends with 1 and names that folder, the agent was not started, and the server got no step of W

#### Scenario: The next run after a record that was not written

- **WHEN** the run before could not write the record of W, the folder can be written again, and the server gives W once more
- **THEN** the agent is started for W

### Requirement: One identifier is started once on a computer

A computer that holds a record of a work starts no agent for that identifier again, whatever became of the first start. When the server gives such a work once more, the run tells each step that the record holds, in the order of the spec `requests-to-the-server`, says in its standard error that the work was started before, and ends with 1.

#### Scenario: The server gives a work twice

- **WHEN** a run started the session of W, the server took the step, and gives W to the next run again
- **THEN** the agent was started once, the server gets `session-started` of W a second time, and the next run ends with 1 and says in its standard error that W was started before

#### Scenario: The server gives a work whose start failed

- **WHEN** the start of W failed with `agent-failed`, `agent-not-started`, `hold-too-short` or `outcome-unknown`, each in a case of its own, the server took the step, and gives W with a hold of 300 seconds to the next run again, for which the agent would end with 0
- **THEN** the agent is not started again, and the server gets `start-failed` with the same reason of W a second time

#### Scenario: The answer with the work was lost

- **WHEN** the connection breaks before the answer that gives W arrived, and the server gives W to the next run again
- **THEN** the agent is started once, in the second run

#### Scenario: The server gives a work that ended

- **WHEN** the server took `session-started`, a pull request and `work-completed` of W, and gives W to the next run again
- **THEN** the server gets the same three steps of W a second time in the same order, the agent was started once, and the next run ends with 1 and says in its standard error that W was started before

#### Scenario: The server gives a work that ended and does not take its first step

- **WHEN** the server took `session-started` and `work-completed` of W, gives W to the next run again, and answers `session-started` with 500
- **THEN** that run sends no `work-completed`, and the run after it tells `session-started` and then `work-completed` before it asks for a work

### Requirement: The text of a work stays as it was when the computer took it

When the server gives a work once more with another text, the record keeps the first one.

#### Scenario: The text was changed on the web

- **WHEN** a run started the session of W, which asks `Move the button to the left`, and the server gives W to the next run with `Move the button to the right`
- **THEN** `hivemind work show` with the identifier of W prints `Move the button to the left`

### Requirement: A start that was interrupted is told as unknown

When a run finds a record that does not say how the start ended, it starts no agent for that work and tells `start-failed` with `outcome-unknown`, also when the agent was never started.

#### Scenario: The run was killed while the agent started

- **WHEN** a run is killed with the signal 9 after the agent was started for W and before the agent ended, and another run starts
- **THEN** the server gets `start-failed` with `outcome-unknown` of W, and no second agent is started for W

#### Scenario: The run was killed before the agent started

- **WHEN** the record of W is on the disk as a run leaves it that was killed right before the start of the agent, and another run starts
- **THEN** the server gets `start-failed` with `outcome-unknown` of W, and no agent is started for W

### Requirement: A step that waits is told before a new work is asked for

A step waits while the spec `requests-to-the-server` has the computer send it again. A run first tells each step that waits, of every work and those of one work in their order. When a step still waits after the answer, the run ends with 1 at once: it tells no further step, of no work, and asks for no work.

#### Scenario: The server is back

- **WHEN** the server did not take the step of W, answers again, and has a second work
- **THEN** the next run tells the step of W, then asks for a work, and starts the session of the second

#### Scenario: The server is still away

- **WHEN** the server did not take the step of W, and answers the step in the next run with 500 again, and in another case not at all
- **THEN** the next run ends with 1, the server gets no `POST /holds` of it, and no agent is started

#### Scenario: The work went to another computer meanwhile

- **WHEN** the server did not take the step of W, answers it in the next run with 409, and has a second work
- **THEN** the next run asks for a work, and starts the session of the second

#### Scenario: The run was killed before the server answered the step

- **WHEN** the session of W was started, and the run is killed with the signal 9 while the server holds its answer to the step back
- **THEN** the next run tells `session-started` of W, and the agent was started once

#### Scenario: Steps of two works wait

- **WHEN** a pull request and `work-completed` of W wait, `work-failed` of a second work waits, the server answers again and has a third work
- **THEN** the next run tells the three steps, the pull request of W before `work-completed` of W, then asks for a work, and starts the session of the third

#### Scenario: Steps of two works wait and the server is still away

- **WHEN** a step of W and a step of a second work wait, and the server answers each step with 500
- **THEN** the next run ends with 1 after one request, which is one of the two steps

### Requirement: A session is started only while 30 seconds of the hold are left

A run starts the agent only when at least 30 seconds of the hold are left, counted from the moment at which it sent the request. It counts with two clocks, one that is never set back and the time of the day, and the one that counted more decides. A second that has begun counts as a whole one. Otherwise it starts no agent and the start failed with `hold-too-short`.

#### Scenario: The edge of the hold

- **WHEN** the hold is 40 seconds and 10 of them are gone, and in other cases 10.5 and 11
- **THEN** the agent is started in the first case and in neither of the others

#### Scenario: The computer slept

- **WHEN** the hold is 300 seconds, the clock that is never set back counted 3 seconds since the request, and the time of the day went on by 7,200
- **THEN** the agent is not started, and the start failed with `hold-too-short`

#### Scenario: The time of the day was set back

- **WHEN** the hold is 300 seconds, the clock that is never set back counted 280 seconds since the request, and the time of the day went back by 3,600
- **THEN** the agent is not started

#### Scenario: The answer came late

- **WHEN** the hold is 33 seconds, and the server sends its answer 5 seconds after it got the request
- **THEN** the agent is not started, and the server gets `start-failed` with `hold-too-short`

### Requirement: A run waits while a session tells a step

While a command of the spec `steps-of-a-session` is at work, a run waits before its first request, for at most 60 seconds. When the command is still at work then, the run sends no request, ends with 1, and says in its standard error that the step of a session is being told. A command that waits itself is not at work.

#### Scenario: A command is at work

- **WHEN** the server holds its answer to `hivemind work complete` of W back for 5 seconds, has a second work, and a run starts meanwhile
- **THEN** the server gets the first request of the run after it answered the command, and the run starts the session of the second work and ends with 0

#### Scenario: A run and a command wait for one command

- **WHEN** the server holds its answer to `hivemind work link` of W back for 5 seconds, and a run and `hivemind work link` for W with another address start meanwhile
- **THEN** the run and both commands end with 0 within 20 seconds, and the server got both addresses

#### Scenario: A command that stays at work

- **WHEN** a command is at work for 70 seconds, and a run starts in its first second
- **THEN** the run ends with 1 between 60 and 63 seconds after it began, the server got no request of it, and its standard error says that the step of a session is being told
