# Spec Delta

## MODIFIED Requirements

### Requirement: The watcher tells the steps that wait before a heartbeat

When a heartbeat is due, the watcher first tells each step of its work that waits, in the order of the spec `requests-to-the-server`, and begins no further one when a step still waits. It sends the heartbeat when the server answered the step of the start, whatever became of the later ones. When a run, a command or another watcher is at work, it tells no step then and does not wait for it.

#### Scenario: Steps wait

- **WHEN** the server gives no answer to `hivemind work link` with W and P, `hivemind work complete` runs for W with the same result, and the server answers again
- **THEN** the server gets the pull request, `work-completed` and a heartbeat of W, in this order, within 75 seconds

#### Scenario: A later step still waits

- **WHEN** the server answers each `pull-request-opened` of W with 500, and the session tells P and that the work is completed
- **THEN** the server gets `pull-request-opened` once before each heartbeat, no `work-completed`, and the heartbeats between 60 and 85 seconds apart

#### Scenario: A run is at work

- **WHEN** a pull request of W waits, and a run is at work for 40 seconds, in which a heartbeat is due
- **THEN** the server gets the heartbeat in that time, and the pull request once

#### Scenario: A command is at work

- **WHEN** three pull requests of W wait, the server answers each step after 9 seconds, `hivemind work complete` runs for W, and a heartbeat is due while it is at work
- **THEN** the server gets the heartbeat before the command ended, and each of the four steps once

#### Scenario: The heartbeats of two works are due at one moment

- **WHEN** the sessions of W and of a second work live, no run and no command is at work, no step of W waits, the server answered a step of the second work with 500 once, and the heartbeats of both are due at one moment
- **THEN** the server gets that step again before that heartbeat of the second work, and within 75 seconds after the 500

### Requirement: The watcher counts as at work while it tells a step

While the watcher tells the steps of its work, a run and each command that tells a step wait for it as they wait for such a command, and the watcher of another work tells no step. While it looks, waits or sends a heartbeat, and while its record holds no step that waits, it holds none of them back, but for a moment: when it writes the process that replaced the last one into the record, when another process told the last step that waited right after it read the record, and when the session is gone.

#### Scenario: A command while the watcher tells a step

- **WHEN** the server holds its answer to a step that the watcher of W tells back for 5 seconds, and `hivemind work link` runs meanwhile with W and P, and in other cases `hivemind work complete` and `hivemind work fail` for W
- **THEN** the server gets the step of the command after it answered the step before, once, and the command ends with 0

#### Scenario: A run while the watcher tells a step

- **WHEN** the server holds its answer to a step that the watcher of W tells back for 5 seconds, and a run starts meanwhile
- **THEN** the server gets the first request of the run after it answered the step, and that step once

#### Scenario: A command and a run while the watcher sends a heartbeat

- **WHEN** the server holds its answer to a heartbeat of W back for 9 seconds, and `hivemind work link` runs meanwhile with W and P, and in another case a run
- **THEN** the command ends with 0 before the server answered the heartbeat, and the server gets `POST /holds` of the run before that

#### Scenario: A command while the watcher asks for the list

- **WHEN** the process of the session is gone, the program of the list takes 9 seconds, and `hivemind work link` runs meanwhile with W and P
- **THEN** the command ends with 0 before that program ended

#### Scenario: The watcher of another work while the watcher tells a step

- **WHEN** the server holds its answer to a step that the watcher of W tells back for 5 seconds, a step of a second work waits, and the heartbeat of the second work is due meanwhile
- **THEN** the server gets the step of the second work after it answered that of W, and each of the two once

#### Scenario: A command and a run while the watcher waits for the next look

- **WHEN** the watcher of W sent a heartbeat 5 seconds ago, no step waits, and `hivemind work link` runs with W and P, and in another case a run
- **THEN** the server gets P, and in the other case `POST /holds`, within 2 seconds

#### Scenario: The watcher of another work while the watcher tries again

- **WHEN** the watcher of W passed a step over because `hivemind work complete` was at work for W, that command told the step, and the watcher of W tries again at the moment at which a heartbeat of a second work, of which a step waits, is due
- **THEN** the server gets the step of the second work before that heartbeat of the second work

## ADDED Requirements

### Requirement: The watcher tells the steps that it passed over as soon as nobody else is at work

When the watcher told no step before a heartbeat because a run, a command or another watcher was at work, it tries again every second. As soon as none of them is at work, it tells the steps of its work that still wait, in the same order, and begins no further one when a step still waits. It does so once. No heartbeat goes with it, and what waits after it is told before the next heartbeat. A heartbeat that is due while it tells such a step goes after it.

#### Scenario: Another watcher tells a step

- **WHEN** a pull request of W and one of a second work wait, the heartbeats of both are due at one moment, and the server answers each step after 3 seconds
- **THEN** the server gets one of the two steps before the heartbeat of its work, the heartbeat of the other work before it answered that step, and the step of the other work within 2 seconds after that answer

#### Scenario: Another watcher writes the process of its session down

- **WHEN** a pull request of W waits, the process of the session of a second work was replaced, and the watcher of the second work writes the new one into the record at the moment at which a heartbeat of W is due
- **THEN** the server gets the pull request at the latest 2 seconds after that heartbeat

#### Scenario: A command of another work is at work

- **WHEN** a pull request of W waits, the server holds its answer to `hivemind work complete` of a second work back for 9 seconds, and a heartbeat of W is due meanwhile
- **THEN** the server gets that heartbeat before its answer, the pull request within 2 seconds after the answer, and the next heartbeat of W between 60 and 75 seconds after the first

#### Scenario: A run ends at a step of another work

- **WHEN** a pull request of W waits, a run tells a step of a second work before it, the server answers that step with 500 after 9 seconds, and a heartbeat of W is due meanwhile
- **THEN** the server gets that heartbeat before its answer, and the pull request within 2 seconds after the run ended

#### Scenario: The other one told the step

- **WHEN** a pull request of W waits, the server takes each step after 9 seconds, `hivemind work complete` runs for W, and a heartbeat of W is due meanwhile
- **THEN** the server gets the pull request and `work-completed` once each in the 75 seconds after that heartbeat

#### Scenario: The server does not take the step from the other one

- **WHEN** a pull request of W waits, a run tells it, the server answers that with 500 after 9 seconds and each step after it with 204, and a heartbeat of W is due meanwhile
- **THEN** the server gets that heartbeat before its answer, the pull request a second time within 2 seconds after the run ended, and no third time

#### Scenario: Several steps were passed over

- **WHEN** a pull request of W and `work-completed` wait, and the watcher passed both over because a command of a second work was at work
- **THEN** the server gets the pull request and then `work-completed`, both within 3 seconds after that command ended

#### Scenario: The server does not take the step that was passed over

- **WHEN** two pull requests of W wait, the watcher passed both over because a command of a second work was at work, and the server answers the first of them with 500 and each step after it with 204
- **THEN** the server gets the first one once after that command ended, and then nothing of W until it gets both, the first one before the second, before the next heartbeat of W

#### Scenario: The next heartbeat is due while the step is told

- **WHEN** a pull request of W and five of a second work wait, `hivemind work complete` begins for the second work right before a heartbeat of W is due, and the server answers each step of the second work after 9 seconds and never the pull request of W
- **THEN** the server gets the pull request of W twice after that command ended and before the next heartbeat of W, and that heartbeat between 60 and 95 seconds after the one before

#### Scenario: The step of the start was passed over

- **WHEN** the server answered `session-started` of W with 500, and a heartbeat of W is due while a command of a second work is at work
- **THEN** the server gets `session-started` of W within 2 seconds after that command ended, and the first heartbeat of W not before the next one is due
