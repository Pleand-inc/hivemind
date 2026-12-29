# requests-to-the-server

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

## Requirements

### Requirement: A request goes to the address of the server followed by its path

The computer sends each request to the address that its settings hold, followed by the path that this spec gives. A path in the address stays, and a slash at its end counts for nothing.

#### Scenario: An address with a path

- **WHEN** the address is `https://work.example/hivemind`, and in another run `https://work.example/hivemind/`, and the computer takes W and tells a step of it
- **THEN** the server gets the requests at `/hivemind/holds` and at `/hivemind/works/0b7c1f0e-5d0a-4c39-9a55-2f6f1c0a7e11/steps` each time

#### Scenario: An address without a path

- **WHEN** the address is `https://work.example`, and in another run `https://work.example/`, and the computer takes W and tells a step of it
- **THEN** the server gets the requests at `/holds` and at `/works/0b7c1f0e-5d0a-4c39-9a55-2f6f1c0a7e11/steps` each time

### Requirement: The computer uses no proxy of its environment

The computer connects to the server itself, whatever proxy the variables of its environment name.

#### Scenario: A proxy in the environment

- **WHEN** one of `ALL_PROXY`, `HTTPS_PROXY`, `HTTP_PROXY`, `all_proxy`, `https_proxy` and `http_proxy` names the address of a second server, each in a run of its own and each with an address of the settings that starts with `http://` and with one that starts with `https://`, and the computer takes W and tells a step of it
- **THEN** the computer connects to the server for each request, and the second server gets nothing

### Requirement: Each request carries the key of the computer

Each request has the header `Authorization: Bearer <key>`, a body in JSON and the header `Content-Type: application/json`. The key stands in no other part of the request.

#### Scenario: The two requests

- **WHEN** the computer takes W and tells a step of it
- **THEN** both requests have the headers `Authorization: Bearer k-3f9a` and `Content-Type: application/json` and a body that is JSON, and `k-3f9a` stands in no other header, not in their paths and not in their bodies

### Requirement: The computer asks for a work with `POST /holds`

The body is `{"kinds":["session"]}`. `kinds` lists the kinds of work that this computer can do.

#### Scenario: A computer asks

- **WHEN** the computer asks for a work
- **THEN** the server gets one `POST` at `/holds` with the body `{"kinds":["session"]}`

### Requirement: The answer to `POST /holds` gives one work or none

The answer has the status 200 and a body in JSON with the field `work`. It is `null` when the server has no work for this computer, and otherwise an object with these fields:

| Field | Value |
| --- | --- |
| `id` | The identifier: a UUID in lower case with its four hyphens |
| `kind` | `"session"` |
| `heldForSeconds` | The seconds for which the computer holds the work, a whole number from 0 to 18446744073709551615. The computer counts them from the moment at which it sent the request |
| `asks` | What the work asks, a text that is not empty |

The computer passes over a field that this spec does not name.

#### Scenario: One work

- **WHEN** the answer is `{"work":{"id":"0b7c1f0e-5d0a-4c39-9a55-2f6f1c0a7e11","kind":"session","heldForSeconds":300,"asks":"Move the button to the left"}}`
- **THEN** the computer starts a session for W

#### Scenario: No work

- **WHEN** the answer is `{"work":null}`
- **THEN** the computer starts no session and sends no further request

#### Scenario: Fields that the spec does not name

- **WHEN** the answer has a field `queue` beside `work`, and the work a field `title` beside `asks`
- **THEN** the computer starts a session for the work

#### Scenario: The longest and the shortest hold

- **WHEN** `heldForSeconds` is 18446744073709551615, and in another run 0
- **THEN** the computer starts a session in the first run, and in the second it takes the work, starts no session and tells `hold-too-short`

### Requirement: An answer of another form gives no work

An answer to `POST /holds` that has another status than 200, that is larger than 1,000,000 bytes, or whose body is not of the form above, gives no work. The computer starts no session, keeps nothing of the answer and tells no step.

#### Scenario: Another status

- **WHEN** the server answers with 201, with 401, with 404 and with 500, each time with a body that gives W
- **THEN** the computer starts no session, tells no step, and holds no record of a work

#### Scenario: A body that is no answer

- **WHEN** the body is empty, is no JSON, has no `work`, or has a `work` that is `[]` or `"none"`, each in a run of its own
- **THEN** in each run the computer starts no session, tells no step, and holds no record of a work

#### Scenario: A work that is not of the form

- **WHEN** one field of the work is missing, `id` is `../../settings`, W in upper case or W without its hyphens, `kind` is `check`, `heldForSeconds` is `-1`, `1.5`, `"300"` or `18446744073709551616`, or `asks` is empty or `7`, each in a run of its own
- **THEN** in each run the computer starts no session, tells no step, and holds no record of a work

#### Scenario: A body that is too large

- **WHEN** the body gives W and has 1,000,000 bytes, and in another run 1,000,001 bytes
- **THEN** the computer starts a session in the first run, and in the second it starts none, tells no step and holds no record of a work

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

### Requirement: The computer follows no redirect

An answer with a status from 300 to 399 is one of another status. The computer sends no request to the address that it names.

#### Scenario: A redirect of the request for a work

- **WHEN** the server answers `POST /holds` with 301, 302, 303, 307 and 308, each in a run of its own, and names an address of a second server, and in one more run an address of its own
- **THEN** no request arrives at the address that was named, and the computer starts no session

#### Scenario: A redirect of a step

- **WHEN** the server answers the step of W with 302, and in another run with 307, and the address of a second server
- **THEN** the second server gets no request

### Requirement: The computer gives a request up after 10 seconds

A request whose answer has not arrived within 10 seconds has no answer. The 10 seconds begin before the computer looks up the name of the server and connects to it. The answer to `POST /holds` has arrived when it is whole, and the answer to a step when its status and its headers are there. After a request that failed, the computer does not try it a second time in the same run.

#### Scenario: The server does not answer

- **WHEN** the server gets `POST /holds`, and in another run the step of W, and sends nothing, and in one more run of each sends one byte of the answer in each second
- **THEN** the computer gives the request up between 9.9 and 12 seconds after it began it, and the server gets it once in each run

#### Scenario: The body of an answer does not come

- **WHEN** the server answers `POST /holds`, and in another run the step of W, with the status 200, the header `Content-Length: 100` and no body, and keeps the connection open, and in a third run answers `POST /holds` in that way and sends one byte of the body in each second
- **THEN** the computer gives `POST /holds` up between 9.9 and 12 seconds after it began it and starts no session, and the server has the step, of which it gets no second one when the computer runs again

#### Scenario: The server takes no connection

- **WHEN** nothing listens at the address, in another run the connection is never taken, and in a third it is taken and the server never answers the handshake of TLS
- **THEN** the run ends within 12 seconds, and the computer starts no session

#### Scenario: The server fails at once

- **WHEN** the server answers `POST /holds`, and in another run the step of W, with 500, and in one more run of each closes the connection without an answer
- **THEN** the server gets the request once in each run

### Requirement: The computer speaks only to a server whose certificate its system trusts

Over `https` the computer sends the header with its key only after the system of the computer trusted the certificate of the server for the host of the address.

#### Scenario: A certificate that the system trusts

- **WHEN** the server shows a certificate for its host whose authority the test made known to the system
- **THEN** the server gets the request with the key

#### Scenario: A certificate that the system does not trust

- **WHEN** the server shows a certificate that the test made and that the system does not trust
- **THEN** the server gets no request, and the computer starts no session

#### Scenario: A certificate of another host

- **WHEN** the server shows a certificate for `other.example` whose authority the test made known to the system
- **THEN** the server gets no request, and the computer starts no session

### Requirement: The computer takes no connection

`hivemind` waits on no address for a connection.

#### Scenario: A program that waits

- **WHEN** a run waits for the answer to `POST /holds`, for the end of the agent and for the answer to a step, `hivemind key set` waits for its input, `hivemind work complete` waits for a run and for the answer to its step, and the watcher of W waits for its next look and for the answer to a heartbeat, and the sockets of the process are read at each of these times
- **THEN** none of them listens

#### Scenario: A companion

- **WHEN** the companion of an open session waits for its next look, for the answer to `POST /holds`, for the end of the agent and for the answer to a step, and `hivemind hook run` waits for a companion to begin, and the sockets of the process are read at each of these times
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

### Requirement: Further steps come only when a session may run

After `session-started`, and after `start-failed` with `outcome-unknown`, the server can get further steps. After `start-failed` with another reason it gets none.

#### Scenario: A start whose end is not known

- **WHEN** the server got `start-failed` with `outcome-unknown` of W, and the session that runs all the same tells the pull request P
- **THEN** the server gets `pull-request-opened` with P, and no `session-started`

#### Scenario: A start that failed

- **WHEN** the start of W failed with `agent-not-started`, `agent-failed` and `hold-too-short`, each in a case of its own, and a step of its session is told for W
- **THEN** the server gets no further step of W

### Requirement: The address of a pull request has one form

An address is `https://<host>/<path>/<number>`. The computer sends no address of another form.

- `<host>` is a name of two parts or more with a dot between them. Its last part is no number, and neither `local` nor `localhost`. A port may follow it.
- `<path>` is one part or more, with a slash between them, and no part is empty.
- `<number>` is one digit or more, and the first is not 0.
- The address has no user, no query and no fragment, at most 2,000 characters, and only characters that RFC 3986 allows in an address.

The server gets the address as the session gave it. Which words the path holds is not looked at.

#### Scenario: Addresses that are sent

- **WHEN** the session tells `https://github.com/ada/engine/pull/12`, `https://gitlab.com/ada/notes/engine/-/merge_requests/1`, `https://bitbucket.org/ada/engine/pull-requests/907`, `https://code.example:8443/ada/engine/pulls/12`, `https://code.example/c/ada%2Fengine/+/12` and `https://code.example/engine/12`
- **THEN** the server gets each of them as it was given

#### Scenario: Addresses with a secret or a text

- **WHEN** the session tells `https://ada:s3cret@code.example/ada/engine/pull/12`, `https://s3cret@code.example/ada/engine/pull/12`, `https://code.example/ada/engine/pull/12?token=s3cret`, `https://code.example/ada/engine/pull/12#s3cret`, and P with a space, a line end, `é`, `<` or `"` in its path, each in a call of its own
- **THEN** the server gets no step for any of them

#### Scenario: Addresses of a computer

- **WHEN** the session tells `/Users/ada/engine/pull/12`, `file:///Users/ada/engine/pull/12`, and `https://<host>/ada/engine/pull/12` with the hosts `localhost`, `ada-laptop`, `ada-laptop.local`, `ada.localhost`, `192.168.0.7` and `[::1]`, each in a call of its own
- **THEN** the server gets no step for any of them

#### Scenario: Addresses of something else

- **WHEN** the session tells `http://code.example/ada/engine/pull/12`, `code.example/ada/engine/pull/12`, `https://code.example/ada/engine`, `https://code.example/ada/engine/pull/new/move-the-button`, `https://code.example/ada/engine/pull/12/files`, `https://code.example/ada/engine/pull/12/`, `https://code.example/ada/engine/pull/012`, `https://code.example/ada/engine/pull/0`, `https://code.example/12`, `https://code.example/ada//pull/12` and an empty word, each in a call of its own
- **THEN** the server gets no step for any of them

#### Scenario: The longest address

- **WHEN** the session tells an address of this form with 2,000 characters, and in another call one with 2,001
- **THEN** the server gets the first and not the second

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
