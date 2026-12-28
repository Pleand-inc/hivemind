# Spec Delta

## Purpose

States what a computer and a server say to each other when the computer takes work and tells how far it is: the three requests of the computer, and the answers that it reads. A person who writes a server reads this spec and needs no other.

A work is one thing that a person handed over on a web. It has an identifier, a kind, and a text that says what it asks. A computer is one on which the program `hivemind` runs, and its key tells the server which computer it is. A hold is the time for which a work belongs to one computer. A session is what the computer starts for a work, and it does what the work asks. A session lives as long as its process on the computer. A step is what the computer tells of a work that it took: how the start of its session ended, which pull request the session opened, that the session ended, and how the work ended. A heartbeat is a request that says that the session of a work lives.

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

In the scenarios the server is one that the test starts, its address is `https://work.example/hivemind`, the key of the computer is `k-3f9a`, W is the work `0b7c1f0e-5d0a-4c39-9a55-2f6f1c0a7e11`, and P is the address `https://code.example/ada/engine/pull/12`. The commands with which a session tells a step are those of the spec `steps-of-a-session`, and the watcher, which sends the heartbeats, is that of the spec `watching-a-session`.

## ADDED Requirements

### Requirement: The computer tells that a session lives with `POST /works/<identifier>/heartbeats`

While the session of a work lives, the server gets a heartbeat about once a minute, each with the body `{}`. The first one comes after the server answered `session-started` with 200 to 299, 404 or 409.

#### Scenario: A session lives

- **WHEN** the session of W was started and told, and lives for 150 seconds
- **THEN** the server gets two requests `POST` at `/hivemind/works/0b7c1f0e-5d0a-4c39-9a55-2f6f1c0a7e11/heartbeats` after `session-started`, each with the body `{}` and the headers `Authorization: Bearer k-3f9a` and `Content-Type: application/json`, and neither `k-3f9a` in another part of them nor the folder for sessions or the name of the computer in any

#### Scenario: The start is not told yet

- **WHEN** the server answers `session-started` of W with 500 until the session has lived for 100 seconds, and then with 204, and in other cases with 404 and with 409
- **THEN** the server gets no heartbeat before that answer, and gets heartbeats after it

### Requirement: The answer to a heartbeat changes nothing on the computer

Whatever the server answers, and also when it does not answer, the computer sends that heartbeat once, reads nothing of the answer, and sends the next one about a minute later. The other rules of this spec on a request hold for a heartbeat.

#### Scenario: Answers of every kind

- **WHEN** the server answers the first heartbeat of W with 200 and a body that is no JSON, with 200 and `{"work":null,"stop":true,"heldForSeconds":0}`, with 404, with 409, with 401, with 500, closes the connection, or sends nothing, each in a case of its own
- **THEN** each time the server gets that heartbeat once and a second one between 60 and 75 seconds after it, and the session of W still runs

#### Scenario: No answer and a slash at the end of the address

- **WHEN** the settings name the server as `https://work.example/hivemind/`, and it sends nothing after it got a heartbeat of W
- **THEN** the heartbeat came at `/hivemind/works/0b7c1f0e-5d0a-4c39-9a55-2f6f1c0a7e11/heartbeats`, and the computer closes its connection between 10 and 12 seconds after it

#### Scenario: A proxy, a redirect and a certificate

- **WHEN** a heartbeat is due while `ALL_PROXY` named a second server for the run, in another case while the server answers with 302 and the address of a second server, and in a third while it shows a certificate that the system does not trust
- **THEN** the second server gets nothing, and in the third case the server gets no request

### Requirement: The computer tells the end of a session that told no end of its work

After `session-started`, when the process of the session is gone and the session told neither `work-completed` nor `work-failed`, the server gets the step `session-ended`. The computer finds one end of a session for a work, and sends the step again only as it sends each other step again.

#### Scenario: A session that ends without a word

- **WHEN** the server has `session-started` of W, whose agent printed the id `7c5dcf5d`, and the process of the session ends
- **THEN** the server gets one step of W with the body `{"step":"session-ended"}`, and no header of the request holds `7c5dcf5d`, the folder for sessions or the name of the computer

#### Scenario: The start waits when the session ends

- **WHEN** the server answers each `session-started` of W with 500 until the process of the session is gone, and then with 204
- **THEN** the server gets `session-started` and then `session-ended`

#### Scenario: The server gives the work once more

- **WHEN** the server took `session-ended` of W, and gives W to the next run again
- **THEN** the server gets `session-started` and `session-ended` of W a second time, in this order, and no agent is started

#### Scenario: A session that told an end

- **WHEN** the session of W told that the work is completed, and in another case that it failed, and its process ends then
- **THEN** the server gets no `session-ended` of W

## MODIFIED Requirements

### Requirement: The computer tells a step with `POST /works/<identifier>/steps`

The body is one of these six, where `<reason>` is a word of the requirement "A failed start has one of four reasons" and `<address>` has the form of the requirement "The address of a pull request has one form":

| Body | What it says |
| --- | --- |
| `{"step":"session-started"}` | The agent was started for the work, and the computer found the process of its session |
| `{"step":"start-failed","reason":"<reason>"}` | No session is known to run for the work, and the computer does not try again |
| `{"step":"pull-request-opened","address":"<address>"}` | The session says that it opened the pull request at this address |
| `{"step":"session-ended"}` | The computer found that the process of the session is gone. The session had told no end of the work |
| `{"step":"work-completed"}` | The session says that it did what the work asks. The work ended |
| `{"step":"work-failed"}` | The session says that it did not do what the work asks. The work ended |

The request holds nothing else of the computer or of the session: not the name of the computer, not its folder, not what the agent printed and not what the session wrote.

#### Scenario: A session was started

- **WHEN** the computer took W and the agent started its session and printed its id `7c5dcf5d`
- **THEN** the server gets one `POST` at `/works/0b7c1f0e-5d0a-4c39-9a55-2f6f1c0a7e11/steps` with the body `{"step":"session-started"}`, and no header of the request holds `7c5dcf5d`, the folder for sessions or the name of the computer

#### Scenario: A session could not be started

- **WHEN** the computer took W, and the agent printed `no login at /Users/ada` and ended with 1
- **THEN** the server gets one step of W with the body `{"step":"start-failed","reason":"agent-failed"}`, and no header of the request holds `/Users/ada`, the folder for sessions or the name of the computer

#### Scenario: A session tells its steps

- **WHEN** the session of W was started, and tells the pull request P and then that the work is completed, and in another case that it failed, each from the folder `/Users/ada/engine` and with `The button moved` on the standard input of the command
- **THEN** the server gets at `/works/0b7c1f0e-5d0a-4c39-9a55-2f6f1c0a7e11/steps` the body `{"step":"pull-request-opened","address":"https://code.example/ada/engine/pull/12"}` and then `{"step":"work-completed"}`, in the other case `{"step":"work-failed"}`, and no header of these requests holds `/Users/ada`, the folder for sessions, the name of the computer or `The button moved`

### Requirement: A failed start has one of four reasons

| Reason | When |
| --- | --- |
| `agent-not-started` | The computer could not start the program of the agent. No session runs |
| `agent-failed` | The program ended with another status than 0, or by a signal, within 30 seconds |
| `hold-too-short` | Too little of the hold was left for a start. No session runs |
| `outcome-unknown` | The computer does not know how the start ended, and a session may run. The program did not end within 30 seconds, it ended with 0 and the computer found no process of its session within these 30 seconds, or the computer or `hivemind` stopped before it had found that process |

A start whose session was found did not fail, also when `hivemind` stopped before it told the server.

#### Scenario: `hivemind` stops after the session was found

- **WHEN** the record of W is on the disk as a run leaves it that found the process of the session and was killed right after that, and another run starts
- **THEN** the server gets `session-started` of W and no `start-failed`

#### Scenario: The program of the agent cannot be started

- **WHEN** the computer took W, and the program that its settings name does not exist, and in another run is a file that may not be run
- **THEN** the reason is `agent-not-started` each time

#### Scenario: The program of the agent fails

- **WHEN** the program ends with 3, and in another run by the signal 9 that another process sent
- **THEN** the reason is `agent-failed` each time

#### Scenario: The hold is too short

- **WHEN** `heldForSeconds` is 29
- **THEN** the reason is `hold-too-short`, and the program of the agent was not started

#### Scenario: The program of the agent does not end

- **WHEN** the program still runs 30 seconds after it was started
- **THEN** the reason is `outcome-unknown`

#### Scenario: The session is not found

- **WHEN** the program prints nothing and ends with 0 at once
- **THEN** the reason is `outcome-unknown`, and the server gets it between 30 and 35 seconds after the program was started

### Requirement: The status of the answer says what becomes of a step

The computer reads the status of the answer to a step and nothing of its body.

| Status | What the computer does |
| --- | --- |
| 200 to 299 | The server has the step. The computer does not send it again unless the server gives the work once more |
| 404, 409 | The server does not count the work as one of this computer. The computer gives the step up and does not send it again unless the server gives the work once more |
| Any other, or no answer | The computer sends the same step again: before its next heartbeat for that work, when the session tells a further step or ends, or at its next run, whichever comes first |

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

- **WHEN** the server answers `pull-request-opened` with P with 500 once, the session tells nothing more and lives on, and nobody runs a command
- **THEN** the server gets the same body a second time within 75 seconds, and no third time

### Requirement: The computer takes no connection

`hivemind` waits on no address for a connection.

#### Scenario: A program that waits

- **WHEN** a run waits for the answer to `POST /holds`, for the end of the agent and for the answer to a step, `hivemind key set` waits for its input, `hivemind work complete` waits for a run and for the answer to its step, and the watcher of W waits for its next look and for the answer to a heartbeat, and the sockets of the process are read at each of these times
- **THEN** none of them listens

### Requirement: The steps of a work come in one order

The computer tells how the start ended, then each pull request in the order in which the session told them, and then the end of the work, which is `work-completed` or `work-failed`. It sends a step only after the server answered each step before it with 200 to 299, 404 or 409, and no step comes after the end of the work. `session-ended` comes after each step that the session told before the computer found its process gone, and before each that is told later.

#### Scenario: A step before it waits

- **WHEN** the server answered `session-started` of W with 500, answers with 204 again, and the session tells the pull request P
- **THEN** the server gets `session-started` and then `pull-request-opened`

#### Scenario: A step before it still waits

- **WHEN** the server answers each `pull-request-opened` of W with 500, and the session tells the pull request P and then that the work is completed
- **THEN** the server gets `pull-request-opened` twice and no `work-completed`

#### Scenario: Two pull requests and an end wait

- **WHEN** the server gives no answer while the session tells the pull request P, the pull request `https://code.example/ada/engine/pull/9` and that the work failed, answers again, and the computer runs
- **THEN** the run tells the pull request with 12, the one with 9 and `work-failed`, in this order

#### Scenario: A step after the end

- **WHEN** the server has `work-completed` of W, and the session tells the pull request P
- **THEN** the server gets no further step of W

#### Scenario: The end of the session between two steps

- **WHEN** the server gives no answer while the session tells the pull request P and its process ends, answers again, and `hivemind work complete` runs for W after the server got `session-ended`
- **THEN** the server gets the pull request with P, `session-ended` and `work-completed`, in this order
