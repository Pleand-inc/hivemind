# Spec Delta

## MODIFIED Requirements

### Requirement: The status of the answer says what becomes of a step

The computer reads the status of the answer to a step and nothing of its body.

| Status | What the computer does |
| --- | --- |
| 200 to 299 | The server has the step. The computer does not send it again unless the server gives the work once more |
| 404, 409 | The server does not count the work as one of this computer. The computer gives the step up and does not send it again unless the server gives the work once more |
| Any other, or no answer | The computer sends the same step again: before its next heartbeat for that work, when the session tells a further step or ends, or at its next run, whichever comes first. When another process of `hivemind` is at work at the time of that heartbeat, such as one that tells a step of another work, the heartbeat goes first, unless `session-started` waits, and the step follows as soon as that process is done, if it still waits |

#### Scenario: The server has the step

- **WHEN** the server answers the step of W with 200, with 204 and with 299, each in a case of its own and the first with the body `{"error":"no"}`, and the computer runs again
- **THEN** the server gets no second step of W

#### Scenario: The work belongs to another computer

- **WHEN** the server answers the step of W with 409, in another case with 404, and the computer runs again
- **THEN** the server gets no second step of W

#### Scenario: The server gives the work once more after 409

- **WHEN** the server answered the step of W with 409, and in another case with 404, and gives W to a later run
- **THEN** the server gets the same step of W again

#### Scenario: The server fails

- **WHEN** the server answers the step `session-started` of W with 500, 503, 400, 401 or 302, or closes the connection without an answer, each in a case of its own, and the computer runs again
- **THEN** the server gets the body `{"step":"session-started"}` for W a second time, before it gets a `POST /holds`

#### Scenario: The server fails at a start that failed

- **WHEN** the server answers the step `start-failed` with `agent-failed` of W with 500, and the computer runs again
- **THEN** the server gets that step with that reason a second time

#### Scenario: The server fails at a step of the session

- **WHEN** the server answers `pull-request-opened` with P with 500, and in other cases `work-completed` and `work-failed`, and the computer runs again
- **THEN** the server gets the same body a second time, before it gets a `POST /holds`

#### Scenario: The work belongs to another computer when its session tells a step

- **WHEN** the server answers `pull-request-opened` with P with 409, and in another case with 404, the session then tells that the work is completed, and the computer runs again
- **THEN** the server gets `pull-request-opened` once and then `work-completed` once

#### Scenario: The server fails and no run follows

- **WHEN** the server answers `pull-request-opened` with P with 500 once, the session tells nothing more and lives on, no step of another work waits, and nobody runs a command
- **THEN** the server gets the same body a second time within 75 seconds, and no third time

#### Scenario: The server fails, and a step of another work is told at the next heartbeat

- **WHEN** the server answers `pull-request-opened` with P with 500 once, the session tells nothing more and lives on, and the next heartbeat of W is due while the server holds its answer to a step of a second work back for 9 seconds
- **THEN** the server gets that heartbeat before that answer, the same body a second time within 2 seconds after that answer, and no third time
