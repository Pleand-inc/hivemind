# Spec Delta

## Purpose

States what a computer and a server say to each other when the computer takes work and tells how far it is: the three requests of the computer, and the answers that it reads. A person who writes a server reads this spec and needs no other.

A work is one thing that a person handed over on a web. It has an identifier, a kind, and a text that says what it asks. A computer is one on which the program `hivemind` runs, and its key tells the server which computer it is. A hold is the time for which a work belongs to one computer. A session is what the computer starts for a work, and it does what the work asks. A session lives as long as its process on the computer. A step is what the computer tells of a work that it took: how the start of its session ended, which pull request the session opened, that the session ended, and how the work ended. A heartbeat is a request that says that the session of a work lives.

When a computer asks for a work:

- It asks when a person gives the command for it, and by itself while a person has a session of Claude Code open there, about every 30 seconds. After requests that failed it waits longer, up to 5 minutes. The server can name another time with `Retry-After`.
- It asks for one work at a time, and by itself for none while as many sessions are at work there as its person allows.
- A computer that does not ask can be turned off, have no open session, or have enough to do. The server cannot tell which.

What a server does:

- It decides which work a computer gets, and gives a work to one computer at a time. It gives a computer no work of a kind that the computer did not name.
- While a computer holds a work of which it told no step, the server answers each `POST /holds` of that computer with that work and with the seconds that are left. The answer before may not have arrived.
- It counts a step that arrives twice once, also when another step of the work arrived between the two. Two pull requests with different addresses are two steps.
- It takes a step also after the hold ended, as long as no other computer got the work. A session works for longer than a hold lasts.
- It takes a step whose name it does not know with a status from 200 to 299. After any other status but 404 and 409 the computer sends the step again and asks for no work until the server took it.
- It shows a step as what the session said. Nobody checked whether the address of a pull request leads to one, or whether a work that is told as completed is done.
- It gives a work that is to be started once more a new identifier, because a computer starts one identifier once.
- It counts a heartbeat as the renewal of the hold. No other request renews one. From `session-started` on, a work belongs to the computer for as long as the server goes by its heartbeats.
- It passes over a field of a heartbeat that it does not know, and takes a heartbeat also after the end of the work. A session that did its work can stay for hours, with its process. So a heartbeat says that the session lives, and not that it is at work. A session is at work while it lives and told neither `work-completed` nor `work-failed`.
- It decides what becomes of a work whose heartbeats stopped, and whether another computer gets it. Heartbeats also stop while the computer sleeps, has no network, or starts again, and a session that was cut off in this way can go on. A computer whose program is older than the heartbeats sends none.
- It answers the heartbeats and the steps of a computer that lost its work with 409. The computer does not end the session for it.
- It takes a step that arrives after `session-ended`. The session told it before it ended, or a person opened the session again.
- What it does with a work whose hold ended without a step is its own decision, and so is how a computer gets its key.

In the scenarios the server is one that the test starts, its address is `https://work.example/hivemind`, the key of the computer is `k-3f9a`, W is the work `0b7c1f0e-5d0a-4c39-9a55-2f6f1c0a7e11`, and P is the address `https://code.example/ada/engine/pull/12`. The commands with which a session tells a step are those of the spec `steps-of-a-session`, the watcher, which sends the heartbeats, is that of the spec `watching-a-session`, and the companion of an open session, which asks by itself, is that of the spec `asking-while-a-session-is-open`.

## ADDED Requirements

### Requirement: The server can say when the computer asks again

An answer to `POST /holds` or to a step can hold the header `Retry-After` with a number of seconds, as RFC 9110 gives it. When a companion got the answer in a round, the pause of the open sessions of the computer then lasts that many seconds, whether their round failed or not, other than after a start that failed, for which the spec `asking-while-a-session-is-open` has a rule. A number below 1 counts as 1, and one above 3,600 as 3,600. Of several answers in one round the last one counts, also when it holds no such header. An answer that a run, a command or the watcher got changes nothing of the pause.

#### Scenario: A longer and a shorter pause

- **WHEN** a session is open, and the server answers `{"work":null}` with `Retry-After: 60`, and in another case with `Retry-After: 3`
- **THEN** the next `POST /holds` arrives between 60 and 73 seconds after that answer, and in the other case between 3 and 16

#### Scenario: A server that cannot answer now

- **WHEN** a session is open, and the server answers `POST /holds` with 503 and `Retry-After: 3`, and in another case a step of W with 429 and `Retry-After: 3`
- **THEN** the next request of a round arrives between 3 and 16 seconds after that answer

#### Scenario: A round that goes on after the answer

- **WHEN** a session is open, `concurrent` is 2, and the server gives W with `Retry-After: 3` and gives no answer to `session-started` of W, which the computer gives up after 10 seconds
- **THEN** the next request of a round arrives between 3 and 16 seconds after the computer gave the step up

#### Scenario: The bounds

- **WHEN** the header is `0`, `1`, `3600`, `3601` and `99999999999999999999`, each in a case of its own
- **THEN** the pause is 1, 1, 3,600, 3,600 and 3,600 seconds

#### Scenario: Several answers in one round

- **WHEN** a session is open, and in one round the server answers a step that waited with `Retry-After: 60` and `POST /holds` with `Retry-After: 3`, and in another case the step with `Retry-After: 3` and `POST /holds` without the header
- **THEN** the next `POST /holds` arrives between 3 and 16 seconds after the end of the round, and in the other case between 30 and 43

#### Scenario: An answer outside a round

- **WHEN** a session is open, `concurrent` is 3, a round ended, and in the pause after it the server answers `POST /holds` of `hivemind work take`, the step of `hivemind work link` and a step that the watcher tells with `Retry-After: 600`, each in a case of its own
- **THEN** the next request of a round arrives between 30 and 43 seconds after the end of the last one

### Requirement: A `Retry-After` of another form counts as none

A value that is made of anything but digits, such as a date, changes nothing of the pause.

#### Scenario: Values of another form

- **WHEN** the header is `Fri, 31 Dec 2027 23:59:59 GMT`, `-5`, `+5`, `1.5`, `5 s` or empty, each in a case of its own, in a round that did not fail, and in as many more cases in the second round in a row that failed
- **THEN** the pause is 30 seconds, and after the round that failed 120

### Requirement: `Retry-After` holds back the open sessions alone

`hivemind work take`, the commands with which a session tells a step and the watcher send their requests when they are due, whatever `Retry-After` said before.

#### Scenario: A run, a command and the watcher

- **WHEN** a session is open, the server gives each answer the header `Retry-After: 3600`, a round got no work, and `hivemind work take` runs, then `hivemind work link` and `hivemind work complete` for the work that it took, then `hivemind work take` again, and `hivemind work fail` for the second work, whose step the server answers with 500 once
- **THEN** each of them sends its request at once, the heartbeats of both sessions arrive about once a minute, and the watcher of the second tells `work-failed` again within 75 seconds

## MODIFIED Requirements

### Requirement: The computer takes no connection

`hivemind` waits on no address for a connection.

#### Scenario: A program that waits

- **WHEN** a run waits for the answer to `POST /holds`, for the end of the agent and for the answer to a step, `hivemind key set` waits for its input, `hivemind work complete` waits for a run and for the answer to its step, and the watcher of W waits for its next look and for the answer to a heartbeat, and the sockets of the process are read at each of these times
- **THEN** none of them listens

#### Scenario: A companion

- **WHEN** the companion of an open session waits for its next look, for the answer to `POST /holds`, for the end of the agent and for the answer to a step, and `hivemind hook run` waits for a companion to begin, and the sockets of the process are read at each of these times
- **THEN** none of them listens
