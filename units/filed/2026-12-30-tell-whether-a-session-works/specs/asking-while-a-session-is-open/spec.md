# asking-while-a-session-is-open

## Purpose

States how a computer takes work while a person has a session of Claude Code open: the companion of that session, the rounds in which the companions ask the server, the pause between two rounds, and how many sessions they start.

An open session is one that a person opened and whose process is there. Its companion is the process `hivemind session accompany <number>`, where `<number>` is that of the process of the session. The hook of the spec `hook-of-claude-code` starts it, and a person has no need to. A round is what a companion does in the place of one run of `hivemind work take`. A run and a record are those of the spec `taking-work`, the requests, the steps and the header `Retry-After` those of `requests-to-the-server`, the agent and the session of a work those of `sessions-of-a-work`, the watcher that of `watching-a-session`, the commands of a session those of `steps-of-a-session`, and the settings and the key those of `settings-of-a-computer`. What a companion tells the server of its own session is in the spec `telling-whether-a-session-works`.

In the scenarios the settings are complete, turn the taking on and the signs of that spec off, a key is set, no round was before, the server and the agent are ones that the test starts, the server has no work, takes each step and each heartbeat and gives no header `Retry-After`, the agent ends with 0 and leaves a session behind that goes on, the process of an open session is one of the test that goes on, one session is open and has a companion, and W is the work `0b7c1f0e-5d0a-4c39-9a55-2f6f1c0a7e11`, which the server gives with a hold of 300 seconds, unless a scenario says otherwise.

## MODIFIED Requirements

### Requirement: A companion lives as long as the process of its session

A companion looks when it begins, and then every 10 seconds, whether the process of its session is there, as the watcher of the spec `watching-a-session` knows a process. At the first look that does not find it the companion ends, and with the signs on it first tells the end of the session, as the spec `telling-whether-a-session-works` says. That takes 20 seconds at most. It begins no round without a look that found the process right before, and it finishes the round that it is in.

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
