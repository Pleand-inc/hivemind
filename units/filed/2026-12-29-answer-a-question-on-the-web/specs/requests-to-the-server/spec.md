# Spec Delta

## Purpose

States what a computer and a server say to each other when the computer takes work, tells how far it is, and tells a question at which a session waits: the requests of the computer, and the answers that it reads. A person who writes a server reads this spec and needs no other.

A work is one thing that a person handed over on a web. It has an identifier, a kind, and a text that says what it asks. A computer is one on which the program `hivemind` runs, and its key tells the server which computer it is. A hold is the time for which a work belongs to one computer. A session is what the computer starts for a work, and it does what the work asks. A session lives as long as its process on the computer. A step is what the computer tells of a work that it took: how the start of its session ended, which pull request the session opened, that the session ended, and how the work ended. A heartbeat is a request that says that the session of a work lives. A question is one call of a tool that waits until somebody allows or denies it. It ended when nobody can answer it on the web any more.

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

What a server does with a question:

- It takes a question of a work that the computer holds, also before `session-started` and after `work-completed`, and answers one of a work that the computer lost or whose session ended with 404 or 409.
- It answers a question or an end that is not of the form of this spec with 400. The computer sends neither again.
- It counts a question that arrives twice once, and takes the second one also after the session ended. A question belongs to the work in its path. A session can have several open questions, and two of them can ask the same.
- It counts a question as open until its end arrives, while the heartbeats of its session come. An end can be missing for good, such as after the computer was turned off.
- It decides who may answer. The computer cannot tell who did.
- It gives a question one answer, and gives that answer to each `GET` until the end of the question arrives, and `null` after that. It can answer a `GET` for a question that it does not know with 404.
- It names with `Retry-After` when the next `GET` comes, such as a few seconds later, so that an answer reaches the session soon.
- It shows an answer as handed over when the end says so, and not when the answer was given. Somebody can have answered at the terminal of the computer before.
- It shows an end that says `deny` as a no that the session got, and not as a command that did not run. When the session ends while a command runs that was allowed at the terminal before, no second end comes.
- It takes the end of a question that it does not know with a status from 200 to 299, and a question that arrives after its end is not open.
- It takes a second end. `{"answer":null}` counts, whichever of the two arrives first.
- It keeps what a question asks no longer than it needs it. A command and the text of a file can hold a password.

In the scenarios the server is one that the test starts, its address is `https://work.example/hivemind`, the key of the computer is `k-3f9a`, W is the work `0b7c1f0e-5d0a-4c39-9a55-2f6f1c0a7e11`, Q is the identifier of a question, and P is the address `https://code.example/ada/engine/pull/12`. The commands with which a session tells a step are those of the spec `steps-of-a-session`, the watcher, which sends the heartbeats, is that of the spec `watching-a-session`, the companion of an open session, which asks by itself, is that of the spec `asking-while-a-session-is-open`, and the spec `questions-of-a-session` says when a session has a question, when it is told with what it asks, and when it ended. In the scenarios on a question it asks for the call of `Bash` with the input `{"command":"uname -s"}`, and `answers` is `true` in the settings of the computer, unless a scenario says otherwise.

## MODIFIED Requirements

### Requirement: Each request carries the key of the computer

Each request has the header `Authorization: Bearer <key>`. A `POST` has a body in JSON and the header `Content-Type: application/json`, and a `GET` has neither. The key stands in no other part of the request.

#### Scenario: The two requests

- **WHEN** the computer takes W and tells a step of it
- **THEN** both requests have the headers `Authorization: Bearer k-3f9a` and `Content-Type: application/json` and a body that is JSON, and `k-3f9a` stands in no other header, not in their paths and not in their bodies

#### Scenario: The requests of a question

- **WHEN** the computer tells a question of W, asks for its answer and tells its end
- **THEN** each of the three requests has the header `Authorization: Bearer k-3f9a`, the two `POST` have the header `Content-Type: application/json` and a body that is JSON, the `GET` has neither that header nor a body, and `k-3f9a` stands in no other part of the three

## RENAMED Requirements

- FROM: `### Requirement: `Retry-After` holds back the open sessions alone`
- TO: `### Requirement: `Retry-After` of a work or of a step holds back the open sessions alone`

## ADDED Requirements

### Requirement: The computer tells a question with `POST /works/<identifier>/questions`

The body is one of these two, where `<question>` is the identifier of the question, a UUID in lower case with its four hyphens that the computer made for it:

| Body | When |
| --- | --- |
| `{"question":"<question>"}` | The computer tells that its session waits, and takes no answer |
| `{"question":"<question>","tool":"<tool>","input":"<input>","cut":<cut>}` | The computer tells what is asked as well, and takes an answer |

`tool` is the name of the tool, `input` the input of the call as JSON, written as a text, and `cut` is `true` when a part of the input is left out and `false` otherwise. The three come together or not at all. The request holds nothing else of the computer or of the session.

#### Scenario: A question with what it asks

- **WHEN** a session of W, whose id is `7c5dcf5d` and whose folder is `/srv/projects`, waits at the question
- **THEN** the server gets one `POST` at `/hivemind/works/0b7c1f0e-5d0a-4c39-9a55-2f6f1c0a7e11/questions` whose body has the four keys `question` with a UUID in lower case with four hyphens, `tool` with `Bash`, `input` with a text that is `{"command":"uname -s"}` when it is read as JSON, and `cut` with `false`, and neither the body nor a header holds `7c5dcf5d`, `/srv/projects` or the name of the computer

#### Scenario: A question alone

- **WHEN** `answers` is `false`, and a session of W waits at the question
- **THEN** the body has the one key `question` with a UUID

### Requirement: The input of a question has at most 65,536 bytes

Of a longer input the computer sends as many whole characters from its beginning as fit into 65,536 bytes of UTF-8, and `cut` is `true`. The bytes are those of the text in `input`, before it is written into the body.

#### Scenario: The edge

- **WHEN** the input of the call has 65,536 bytes as JSON, and in another case 65,537
- **THEN** `input` is the whole input and `cut` is `false` in the first case, and in the second `input` has 65,536 bytes, the beginning of the input, and `cut` is `true`

#### Scenario: A character at the edge

- **WHEN** the input has more than 65,536 bytes, and the bytes 65,535 to 65,537 of it are one `한`
- **THEN** `input` has the 65,534 bytes before that character, and `cut` is `true`

### Requirement: The name of a tool has 1 to 200 characters

A question of a tool whose name is empty or has more than 200 characters is told with its identifier alone, and the computer takes no answer to it.

#### Scenario: The edge

- **WHEN** the name of the tool has 200 characters, in another case 201, and in a third none, and the session waits for 15 seconds
- **THEN** the server gets the name and the input in the first case, and in the others a body with the one key `question`, and no `GET`

### Requirement: The status of the answer says what becomes of a question

The computer reads the status of the answer to a question that it told, and nothing of its body.

| Status | What the computer does |
| --- | --- |
| 200 to 299 | The server has the question. The computer does not send it again |
| 400, 404, 409 | The computer sends the question no more and takes no answer to it, and the question ended |
| Any other, or no answer | The computer sends the same question again, with the same identifier, while it is open |

#### Scenario: The server has the question

- **WHEN** the server answers the question with 200 and the body `{"answer":"allow"}`, in another case with 204, and in a third with 299, and the session waits for 15 seconds more
- **THEN** the server gets the question once each time, and the call is not allowed

#### Scenario: The server refuses the question

- **WHEN** the server answers the question with 409, and in other cases with 404 and with 400
- **THEN** the server gets the question once, no `GET` for it, and the end `{"answer":null}`

#### Scenario: The server fails

- **WHEN** the server answers the question with 500, 401, 302 and not at all, one after the other, and then with 204
- **THEN** it gets the same body five times and no sixth time

### Requirement: The computer asks for an answer with `GET /works/<identifier>/questions/<question>`

The computer asks after the server took a question with what it asks, and again and again while the question is open. The answer has the status 200 and a body in JSON with the field `answer`, which is `"allow"`, `"deny"`, or `null` while nobody answered. The computer passes over a field that this spec does not name. The answer has arrived when it is whole.

#### Scenario: Somebody allows the call

- **WHEN** the server answers the first `GET` at `/hivemind/works/0b7c1f0e-5d0a-4c39-9a55-2f6f1c0a7e11/questions/<Q>` with `{"answer":null}` and the second with `{"answer":"allow","by":"ada"}`
- **THEN** the call is allowed, and the server gets no third `GET`

#### Scenario: Somebody denies the call

- **WHEN** the server answers with `{"answer":"deny"}`
- **THEN** the call is denied, and the server gets no further `GET`

#### Scenario: A question alone

- **WHEN** the server took a question that was told without what it asks, and the session waits for 15 seconds more
- **THEN** the server gets no `GET` for it

#### Scenario: An answer that breaks off

- **WHEN** the answer to the `GET` names a length of 40 bytes, and the connection closes after `{"answer":"allow"}`
- **THEN** the call is neither allowed nor denied, and the server gets another `GET`

### Requirement: An answer of another form answers nothing

An answer to the `GET` that has another status than 200, that is larger than 1,000,000 bytes, or whose body is not of the form above, counts as `null`, and so does no answer.

#### Scenario: Another body

- **WHEN** the body is empty, `{`, `[]`, `"allow"`, `{}`, `{"answer":"ALLOW"}`, `{"answer":"always"}`, `{"answer":true}`, `{"answer":["allow"]}`, or `{"answer":"allow"}` with spaces after it up to 1,000,001 bytes, each in a case of its own
- **THEN** each time the call is neither allowed nor denied, and the server gets another `GET`

#### Scenario: Another status

- **WHEN** the server answers with 201, 302, 401 and 500, each with the body `{"answer":"allow"}`, and in one more case not at all
- **THEN** each time the call is neither allowed nor denied, and the server gets another `GET`

### Requirement: 404 and 409 to a `GET` end the question

When the server answers the `GET` with 404 or 409, the computer asks no more for an answer to this question, and the question ended.

#### Scenario: The work was lost while the question was open

- **WHEN** the server took the question, and answers the `GET` with 409 and the body `{"answer":"allow"}`, and in another case with 404
- **THEN** the call is neither allowed nor denied, and the server gets no further `GET` for it and the end `{"answer":null}`

### Requirement: The server can say when the computer sends the next request of a question

Between two requests of one question, the telling and the asking, the computer waits 5 seconds after the answer to the first, or after it gave that request up. When that answer holds the header `Retry-After` with a number of seconds, it waits that many. A number below 1 counts as 1, one above 3,600 as 3,600, and a value that is made of anything but digits as none. The header changes nothing for another question, for an end, or for the pause of the open sessions.

#### Scenario: No header

- **WHEN** the server took the question and answers each `GET` with `{"answer":null}`
- **THEN** the first `GET` arrives between 5 and 7 seconds after the question was answered, and each other one between 5 and 7 seconds after the answer before it

#### Scenario: A request without an answer

- **WHEN** the server gives no answer to a `GET`
- **THEN** the next one arrives between 15 and 18 seconds after it

#### Scenario: A longer and a shorter time

- **WHEN** the server answers a `GET` with `{"answer":null}` and `Retry-After: 12`, the next one with `Retry-After: 1`, and in another case the question with 503 and `Retry-After: 12`
- **THEN** the next request of the question arrives between 12 and 14 seconds after the first of these answers, between 1 and 3 after the second, and in the other case between 12 and 14

#### Scenario: The bounds and other forms

- **WHEN** the header is `0`, `3600`, `3601`, `-5`, `1.5` and `Fri, 31 Dec 2027 23:59:59 GMT`, each in a case of its own
- **THEN** the computer waits 1, 3,600, 3,600, 5, 5 and 5 seconds

#### Scenario: Two questions and an open session

- **WHEN** the server answers the `GET` of one question with `Retry-After: 600`, a second question of W is open, and a person has a session open whose companion asks for work
- **THEN** the requests of the second question and the rounds of the companion go on as before, and the end of the first is told as soon as it ended

### Requirement: The computer tells the end of a question with `POST /works/<identifier>/questions/<question>/end`

The body has the one key `answer`, which is always there. It says what `hivemind` handed to the session: `{"answer":"allow"}`, `{"answer":"deny"}`, or `{"answer":null}` when it handed over nothing. `null` says nothing of why the question ended: the computer cannot tell a no at the terminal from the end of the session.

#### Scenario: An answer of the web

- **WHEN** the web allowed the call, and in another case denied it
- **THEN** the server gets one `POST` at `/hivemind/works/0b7c1f0e-5d0a-4c39-9a55-2f6f1c0a7e11/questions/<Q>/end` with the body `{"answer":"allow"}`, and in the other case `{"answer":"deny"}`

#### Scenario: An answer at the terminal

- **WHEN** somebody answers yes at the terminal while the question is open, and in another case no
- **THEN** the server gets the end `{"answer":null}` each time

### Requirement: The status of the answer says what becomes of an end

The computer reads the status of the answer to an end, and neither its body nor `Retry-After`. After 200 to 299, 400, 404 and 409 it does not send that end again. After any other status and without an answer it sends the end again before its next heartbeat for that work, and when the session is gone.

#### Scenario: The server has the end

- **WHEN** the server answers the end with 204, in other cases with 400, with 404 and with 409, and the session lives on for 75 seconds
- **THEN** the server gets the end once

#### Scenario: An answer that holds more

- **WHEN** a person has a session open whose companion asks for work, and the server answers the end with 200, `Retry-After: 3600` and the body `{"answer":null,"again":true}`
- **THEN** the server gets the end once, and the rounds of the companion go on as before

#### Scenario: The server fails

- **WHEN** the server answers the end with 500, and in another case not at all, and then with 204
- **THEN** it gets the same end a second time within 90 seconds, and no third time

### Requirement: A question that ended is told no more

After the first end of a question the server gets neither the question nor a `GET` for it. When the question was not taken before it ended, the server gets the end alone.

#### Scenario: The question was never taken

- **WHEN** the server gives no answer to a question, somebody answers no at the terminal, and the server answers again
- **THEN** the server gets the end `{"answer":null}`, and neither the question nor a `GET` after it

#### Scenario: The question was taken

- **WHEN** the server took the question and got a `GET` for it, somebody answers no at the terminal, and the session lives on for 15 seconds after the end arrived
- **THEN** the server gets neither the question nor a `GET` after the end

### Requirement: `null` takes back an end that said `deny`

When the computer told `{"answer":"deny"}` and then a call ran that counts for that question by the spec `questions-of-a-session`, such as because somebody had answered yes at the terminal before, it tells `{"answer":null}` as a second end. It tells no third one, and none that says `allow` or `deny` after one that said `null`.

#### Scenario: A yes at the terminal and then a no on the web

- **WHEN** somebody answers yes at the terminal, the web denies the call while the command runs, the server gets the end `{"answer":"deny"}`, and then the command ends
- **THEN** the server gets the end `{"answer":null}` of the same question, and no third end

#### Scenario: The first end was not taken

- **WHEN** the server gives no answer to the end `{"answer":"deny"}`, the command ends that ran all the same, and the server answers again
- **THEN** the server gets the end `{"answer":null}`, and no `{"answer":"deny"}` after it
