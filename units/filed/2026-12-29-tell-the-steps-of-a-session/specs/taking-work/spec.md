# Spec Delta

## MODIFIED Requirements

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

## ADDED Requirements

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
