## ADDED Requirements

### Requirement: The companions ask for no work while the computer is busy

A computer is busy when its load of the last minute, divided by the number of its processors, is as high as `load` of the settings says, or higher. The load is the one that the operating system gives. While the computer is busy, a round tells each step that waits and asks for no work, and what is kept of it names the load of a processor and the value of `load`. A round does not fail because the computer is busy. A run asks for a work however busy the computer is.

#### Scenario: The edge of the load

- **WHEN** `load` is 3, the computer has 10 processors, the server has W, and the load of the last minute is 29.9 when a round begins, and in other cases 30 and 90
- **THEN** the agent is started for W in the first case, and in the others the server gets no `POST /holds` of that round, and what is kept of it names 3.0 and 9.0 as the load of a processor, and 3 as `load`

#### Scenario: The load that the operating system gives

- **WHEN** Linux gives the loads 0.10, 90.00 and 95.00 for the last minute, the last five and the last fifteen, and in another case macOS is asked for its load
- **THEN** the load is 0.10 in the first case, and in the other it lies between the loads of the last minute that `sysctl` gives right before and right after

#### Scenario: The computer gets free

- **WHEN** the computer was busy in three rounds, the server has W, and the load is below the limit when the pause after the third is over
- **THEN** the pause after each of the three lasts 30 seconds, and the next round starts the agent for W

#### Scenario: Steps wait while the computer is busy

- **WHEN** the computer is busy, and the server did not take a pull request and `work-completed` of W and `work-failed` of a second work, whose sessions and watchers are gone, and takes steps again
- **THEN** the next round tells the three steps, and the server gets no `POST /holds`

#### Scenario: The server is away while the computer is busy

- **WHEN** the computer is busy, a step of W waits, and the server answers it with 500 in two rounds
- **THEN** the pauses after them last 60 and 120 seconds

#### Scenario: A person takes a work on a busy computer

- **WHEN** the computer is busy, the server has W, and `hivemind work take` runs
- **THEN** the run starts the session of W and ends with 0

#### Scenario: The operating system gives no load

- **WHEN** the load of the last minute cannot be read when a round begins, and the server has W
- **THEN** the agent is started for W
