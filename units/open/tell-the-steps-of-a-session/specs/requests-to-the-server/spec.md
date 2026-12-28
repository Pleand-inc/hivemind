# Spec Delta

## Purpose

States what a computer and a server say to each other when the computer takes work and tells how far it is: the two requests of the computer, and the answers that it reads. A person who writes a server reads this spec and needs no other.

A work is one thing that a person handed over on a web. It has an identifier, a kind, and a text that says what it asks. A computer is one on which the program `hivemind` runs, and its key tells the server which computer it is. A hold is the time for which a work belongs to one computer. A session is what the computer starts for a work, and it does what the work asks. A step is what the computer tells of a work that it took: how the start of its session ended, which pull request the session opened, and how the work ended.

What a server does:

- It decides which work a computer gets, and gives a work to one computer at a time. It gives a computer no work of a kind that the computer did not name.
- While a computer holds a work of which it told no step, the server answers each `POST /holds` of that computer with that work and with the seconds that are left. The answer before may not have arrived.
- It counts a step that arrives twice once, also when another step of the work arrived between the two. Two pull requests with different addresses are two steps.
- It takes a step also after the hold ended, as long as no other computer got the work. A session works for longer than a hold lasts.
- It takes a step whose name it does not know with a status from 200 to 299. After any other status but 404 and 409 the computer sends the step again and asks for no work until the server took it.
- It shows a step as what the session said. Nobody checked whether the address of a pull request leads to one, or whether a work that is told as completed is done.
- It gives a work that is to be started once more a new identifier, because a computer starts one identifier once.
- What it does with a work whose hold ended without a step is its own decision, and so is how a computer gets its key.

In the scenarios the server is one that the test starts, its address is `https://work.example/hivemind`, the key of the computer is `k-3f9a`, W is the work `0b7c1f0e-5d0a-4c39-9a55-2f6f1c0a7e11`, and P is the address `https://code.example/ada/engine/pull/12`. The commands with which a session tells a step are those of the spec `steps-of-a-session`.

## MODIFIED Requirements

### Requirement: The computer tells a step with `POST /works/<identifier>/steps`

The body is one of these five, where `<reason>` is a word of the requirement "A failed start has one of four reasons" and `<address>` has the form of the requirement "The address of a pull request has one form":

| Body | What it says |
| --- | --- |
| `{"step":"session-started"}` | The agent was started for the work and said that its session runs |
| `{"step":"start-failed","reason":"<reason>"}` | No session is known to run for the work, and the computer does not try again |
| `{"step":"pull-request-opened","address":"<address>"}` | The session says that it opened the pull request at this address |
| `{"step":"work-completed"}` | The session says that it did what the work asks. The work ended |
| `{"step":"work-failed"}` | The session says that it did not do what the work asks. The work ended |

The request holds nothing else of the computer or of the session: not the name of the computer, not its folder, not what the agent printed and not what the session wrote.

#### Scenario: A session was started

- **WHEN** the computer took W and the agent started its session
- **THEN** the server gets one `POST` at `/works/0b7c1f0e-5d0a-4c39-9a55-2f6f1c0a7e11/steps` with the body `{"step":"session-started"}`

#### Scenario: A session could not be started

- **WHEN** the computer took W, and the agent printed `no login at /Users/ada` and ended with 1
- **THEN** the server gets one step of W with the body `{"step":"start-failed","reason":"agent-failed"}`, and no header of the request holds `/Users/ada`, the folder for sessions or the name of the computer

#### Scenario: A session tells its steps

- **WHEN** the session of W was started, and tells the pull request P and then that the work is completed, and in another case that it failed, each from the folder `/Users/ada/engine` and with `The button moved` on the standard input of the command
- **THEN** the server gets at `/works/0b7c1f0e-5d0a-4c39-9a55-2f6f1c0a7e11/steps` the body `{"step":"pull-request-opened","address":"https://code.example/ada/engine/pull/12"}` and then `{"step":"work-completed"}`, in the other case `{"step":"work-failed"}`, and no header of these requests holds `/Users/ada`, the folder for sessions, the name of the computer or `The button moved`

### Requirement: The status of the answer says what becomes of a step

The computer reads the status of the answer to a step and nothing of its body.

| Status | What the computer does |
| --- | --- |
| 200 to 299 | The server has the step. The computer does not send it again unless the server gives the work once more |
| 404, 409 | The server does not count the work as one of this computer. The computer gives the step up and does not send it again unless the server gives the work once more |
| Any other, or no answer | The computer sends the same step again at its next run, or sooner, when the session tells a step of that work |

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

### Requirement: The computer takes no connection

`hivemind` waits on no address for a connection.

#### Scenario: A program that waits

- **WHEN** a run waits for the answer to `POST /holds`, for the end of the agent and for the answer to a step, `hivemind key set` waits for its input, and `hivemind work complete` waits for a run and for the answer to its step, and the sockets of the process are read at each of these times
- **THEN** none of them listens

## ADDED Requirements

### Requirement: The steps of a work come in one order

The computer tells how the start ended, then each pull request in the order in which the session told them, and then the end. It sends a step only after the server answered each step before it with 200 to 299, 404 or 409, and no step comes after the end.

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
