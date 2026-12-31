## MODIFIED Requirements

### Requirement: A companion lives as long as the process of its session

A companion looks when it begins, and then every 10 seconds, whether the process of its session is there, as the watcher of the spec `watching-a-session` knows a process. At the first look that does not find it the companion ends, and with the signs on it first tells the end of the session, as the spec `telling-whether-a-session-works` says. That takes 20 seconds at most. When a note of the end of that process is there, as the spec `leaving-a-session` has it, the companion looks once more 10 seconds after that, does what that spec says, and ends then. It begins no round without a look that found the process right before, and it finishes the round that it is in.

#### Scenario: The session ends

- **WHEN** the process of the session ends, in another case is killed with the signal 9, and in a third ends and its parent does not collect it
- **THEN** the companion is gone within 12 seconds, and the server gets no request after that

#### Scenario: The session ends right before a round

- **WHEN** the pause is over 5 seconds after a look, and the process of the session ends in these 5 seconds
- **THEN** the companion ends at its next look, and the server gets no request

#### Scenario: The session ends while a round waits for its turn

- **WHEN** `hivemind work complete` of W waits for an answer that the server holds back for 8 seconds, a round that is due waits for the end of that command, and the process of the session ends meanwhile
- **THEN** the companion ends, and the server gets no request of it

#### Scenario: Another process has the number

- **WHEN** at a look another process has the number of the process of the session
- **THEN** the companion ends, and the other process goes on

#### Scenario: A session that is paused

- **WHEN** the process of the session gets SIGSTOP for 30 seconds
- **THEN** the companion is still there

#### Scenario: The session ends in the middle of a round

- **WHEN** the agent takes 5 seconds to end for W, and the process of the open session ends in the first of them
- **THEN** the server gets `session-started` of W, the companion is gone within 12 seconds after that, the session of W goes on, and its watcher sends heartbeats

#### Scenario: The session ends while the signs are on

- **WHEN** `signs` is `true`, a sign of the session was taken, the process of the session ends, and the program of the list runs on, in another case names no session and the server does not answer the sign of the end
- **THEN** the companion is gone within 34 seconds, the server gets the sign of the end in the second case alone, and it gets no `POST /holds` after the end of the process

#### Scenario: The session ends with a note of its end

- **WHEN** the taking is on, a note of the end of the process is there, the process of the session ends, the process that started it goes on, and the pause between two rounds is over 9 seconds after that end
- **THEN** the server gets the leaving of the session not before 10 seconds after the end of the process, the companion is gone within 22 seconds after that end, and the server gets no `POST /holds` after it
