# Spec Delta

## Purpose

States what a computer and a server say to each other when the computer takes work, tells how far it is, tells a question at which a session waits, and writes and reads the record of works for a session: the requests of the computer, and the answers that it reads. A person who writes a server reads this spec and needs no other.

A work is one thing that is to be done. A person handed it over on a web, or a session wrote it into the record itself. One that was handed over has an identifier, a kind, and a text that says what it asks. A computer is one on which the program `hivemind` runs, and its key tells the server which computer it is. A hold is the time for which a work that was handed over belongs to one computer. A session is one of Claude Code or of another agent, which does what a work asks. The computer started it for a work that was handed over, or a person opened it. A session lives as long as its process on the computer. A step is what the computer tells of a work that it took: how the start of its session ended, which pull request the session opened, that the session ended, and how the work ended. A heartbeat is a request that says that the session of a work lives. A question is one call of a tool that waits until somebody allows or denies it. It ended when nobody can answer it on the web any more.

The record is what the server keeps of all works. In it each work has a name, and a work is `held` by one session, `open` when no session holds it, or `done`. The session that holds a work is its holder. A command is one of `start`, `open`, `claim`, `note`, `release` and `complete`, with which a session writes the record.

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

What a server does with the record:

- It decides who holds a work, and gives a work one holder at a time. The computer keeps no rule on that and no copy of the record.
- It knows from the key whose computer asks. It can keep works apart by organisation: each organisation of a person is a place, and works without an organisation are one more. Two works in two places can have one name. The server has one place for each key, which is the default of its computer.
- It takes `start`, `open` and `claim` to the place that the command names, and to the default when it names none.
- It takes `note`, `release` and `complete` to the place that the command names. When the command names none, they mean the work of that name that the session holds, in whatever place it is, and are refused with `held-twice` when it holds two. When it holds none, `complete` means the one that this session completed, and else each of the three is answered for a work of that name in the default or, when there is none, in another place. So `missing` says then that no place of the person has such a work.
- It decides whether the person of the key belongs to an organisation, also to the one of the default. It refuses one to which the person does not belong as it refuses one that does not exist, and never takes the command to another place instead.
- It gives in `GET /works` the works of every place of the person. When it cannot read some of them, it gives the works of the others and names in `notRead` each place that is missing, because a list that lacks a place without a word looks like one in which nobody works there. When it cannot read any place, or cannot say which places the person has, it answers with another status than 200.
- When it keeps no works by organisation, it names none in its answers. It refuses a command that names one with `unknown-organisation`, and takes a command that asks for none as one that says nothing of it.
- It can tie a session to the computer whose key came with its first command, or that got the work for which it was started. It then refuses each command that names this session with the key of another computer, of the same person or of somebody else, with `session-of-another-computer`, and gives such a session nothing as `yours`. So nobody holds a work in the name of a session of another computer.
- It counts a session that is named by the identifier of a work as the one that was started for that work. That session holds this work from `session-started` on, and the others that it starts or claims under the same name.
- It counts each command as a sign that its session was there at that moment, other than one that it refuses with `session-of-another-computer`. The heartbeats of a work are signs of the session that was started for it until that work ended with `work-completed`, `work-failed` or `session-ended`, and the server can count them in the place of that work alone. A session that a person opened gives no sign but its commands, and one that was started for a work gives none but its commands after the end of that work and in another place. So a session can be at work long after its last sign.
- It answers a command that arrives again as it answered it the first time, when nothing of the work changed in between: `start` and `claim` of a work that the session holds, `note` with the same values, and `complete` of a work that the session completed. A second `open` is refused with `exists`, and a second `release` with `not-held`. The computer cannot tell a request that was lost from an answer that was lost, and the session gives its command once more.
- It answers `release` and `complete` of a work that was handed over and is held by the session that was started for it with `handed-over`, because its end comes as a step.
- It answers a command so soon after its arrival that the answer comes within the 10 seconds after which the computer gives the request up, also after a pause in which nobody asked. The 10 seconds begin before the request arrives, so the server gives a command up some seconds earlier, such as 8 seconds after its arrival. It undoes then what it had begun, and does nothing of it later. A `release` that takes effect late can take a work from a session that has claimed it again.
- It changes nothing of a work when it refuses a command.
- It writes the values of a `note` and leaves each one as it was that the body does not name. An empty text takes the place of the value before like each other text, also as `next` of a `release`, and the server can give it back as an empty text. A branch is added to those of the work. One that the work has already is kept once, and keeps its number when the note gives none.
- It gives a work that is done in none of the three lists of `GET /works`, and gives nothing as `yours` when the request names no session. It gives no session the whole name of another one, because whoever has that name could act for it.
- It gives of the holder of a work the first eight characters of the session, also when that session never gave a sign, and nothing else of such a session.
- It keeps the answer to `GET /works` below 1,000,000 bytes. For that it can shorten `what`, `progress`, `waits` and `next` in the list, each with `…` at its end, while the answer to a `claim` gives them whole.

In the scenarios the server is one that the test starts, its address is `https://work.example/hivemind`, the key of the computer is `k-3f9a`, W is the work `0b7c1f0e-5d0a-4c39-9a55-2f6f1c0a7e11`, Q is the identifier of a question, and P is the address `https://code.example/ada/engine/pull/12`. The commands with which a session tells a step are those of the spec `steps-of-a-session`, the watcher, which sends the heartbeats, is that of the spec `watching-a-session`, the companion of an open session, which asks by itself, is that of the spec `asking-while-a-session-is-open`, and the spec `questions-of-a-session` says when a session has a question, when it is told with what it asks, and when it ended. In the scenarios on a question it asks for the call of `Bash` with the input `{"command":"uname -s"}`, and `answers` is `true` in the settings of the computer, unless a scenario says otherwise. The spec `holding-work` says how a session gives the commands and what they print. In the scenarios on the record S is the session `f06b9564-ce5c-4a33-83f4-94fa9bf3be6f`, which a person opened, and the work has the name `move-the-button`.

## ADDED Requirements

### Requirement: The computer writes the record with `POST /works/<name>/<command>`

`<name>` is the name of the work, one or more lower-case letters from `a` to `z`, digits and hyphens, and never of the form of an identifier. The body is the one of the command, where `<session>` is the session that gives it:

| Path | Body | What the session asks for |
| --- | --- | --- |
| `/works/<name>/start` | `{"session":"<session>","what":"<text>"}` | A new work that it holds |
| `/works/<name>/open` | `{"session":"<session>","what":"<text>"}` | A new work that nobody holds |
| `/works/<name>/claim` | `{"session":"<session>"}` | To hold a work that nobody holds |
| `/works/<name>/note` | `{"session":"<session>"}` with one or more of the fields of the requirement "A note holds the values that the session gave" | To write how the work that it holds stands |
| `/works/<name>/release` | `{"session":"<session>"}`, with `"next":"<text>"` beside it when the session gave one, also an empty one | To hold the work no longer |
| `/works/<name>/complete` | `{"session":"<session>"}` | To end the work that it holds as done |

#### Scenario: Each command

- **WHEN** S gives `start` and `open` with `Move the button to the left`, `claim`, `release` without what comes next and with `Look at the phone`, and `complete`
- **THEN** the server gets one `POST` for each, at `/hivemind/works/move-the-button/` followed by the word of the command, with the bodies `{"session":"f06b9564-ce5c-4a33-83f4-94fa9bf3be6f","what":"Move the button to the left"}` for the first two, `{"session":"f06b9564-ce5c-4a33-83f4-94fa9bf3be6f"}` for `claim`, the first `release` and `complete`, and `{"session":"f06b9564-ce5c-4a33-83f4-94fa9bf3be6f","next":"Look at the phone"}` for the second `release`

#### Scenario: A note and an empty text

- **WHEN** S gives `note` with the progress `Half of it`, and `release` with an empty text as what comes next
- **THEN** the server gets one `POST` at `/hivemind/works/move-the-button/note`, and one at `/hivemind/works/move-the-button/release` with the body `{"session":"f06b9564-ce5c-4a33-83f4-94fa9bf3be6f","next":""}`

### Requirement: A command says of which organisation a work is

The body of each of the six commands has the field `organisation` when the session said of which organisation the work is, with the text that the session gave, or with `null` when the session said that it is of none. The text is the name of the organisation or the identifier that the server has for it. When the session said nothing of it, the body has no such field.

#### Scenario: An organisation, none, and nothing said

- **WHEN** S gives each of the six commands for the organisation `Lifts & Sons`, for the one with the identifier `org-1`, for no organisation, and without a word on it
- **THEN** the body of each has beside its other fields `"organisation":"Lifts & Sons"`, `"organisation":"org-1"`, `"organisation":null`, and no field `organisation`

### Requirement: A note holds the values that the session gave

The body of `note` holds a field for each value that the session gave, and no field for another one:

| Field | Value |
| --- | --- |
| `progress` | How far the work is, a text |
| `waits` | What the work waits for, a text |
| `next` | What comes next, a text |
| `branch` | An object with the texts `repository` and `name`, and with the whole number `pullRequest` when the session gave one |

An empty text is a value that the session gave.

#### Scenario: A note with every field

- **WHEN** S notes the progress `The button moved`, that the work waits for `a review`, `Look at the phone` as what comes next, and the branch `feat/move:it` of the repository `engine` with the pull request 12
- **THEN** the body is an object with `session`, `"progress":"The button moved"`, `"waits":"a review"`, `"next":"Look at the phone"` and `"branch":{"repository":"engine","name":"feat/move:it","pullRequest":12}`, and no other field

#### Scenario: A note with one field

- **WHEN** S notes an empty text as what the work waits for, in another case the progress alone, and in a third the branch `feat/move` of `engine` without a pull request
- **THEN** the body holds beside `session` only `"waits":""`, in the second case only `progress`, and in the third only `"branch":{"repository":"engine","name":"feat/move"}`

#### Scenario: Texts of every kind

- **WHEN** S notes as its progress a text with `"`, `\`, a line feed, a tab and `é`
- **THEN** the body is JSON, and its field `progress` holds exactly that text

### Requirement: A request on the record names the session and nothing else of the computer

A request that writes or reads the record holds the session and what the session gave with the command, and beside the key nothing else of the computer or of the session: not the name of the computer, not the folder of the session, not its process.

#### Scenario: What the server learns

- **WHEN** S gives each of the six commands from the folder `/Users/ada/engine`, with `s3cret` on the standard input, and asks for the works
- **THEN** no path, header or body of a request holds `/Users/ada`, `s3cret`, the name of the computer, the number of the process of the session, the name of the person's account on the computer or that of its operating system

### Requirement: The answer to a command gives the work as the record then holds it

When the server did what the command asks, the answer has the status 200 and a body in JSON with the field `work`, an object with these fields:

| Field | Value |
| --- | --- |
| `name` | The name of the work |
| `state` | `"held"` after `start`, `claim` and `note`, `"open"` after `open` and `release`, `"done"` after `complete` |
| `session` | The session of the request after `start`, `claim`, `note` and `complete`, and `null` after `open` and `release` |
| `what`, `progress`, `waits`, `next` | A text. `null`, an empty text and a field that is not there say that the record holds none |
| `branches` | A list of objects with the texts `repository` and `name`, and `pullRequest` as a whole number, as `null` or not there. A field that is not there is an empty list |
| `organisation` | The organisation of the work: the text of the request when it named one, and else the text with which a command names it. `null` for a work of no organisation. Not there when the server keeps no works by organisation |

An answer says that the command did what it asks only when its status is 200, its body has this form, and `name`, `state` and `session` have the values that belong to the request, and `organisation` too: the text of a request that named one, and `null` or not there for a request with `null`. For a request without the field it can have each value. The computer passes over a field that this spec does not name.

#### Scenario: An answer to each command

- **WHEN** the server answers each command of S with 200 and `{"work":{"name":"move-the-button","state":"<state>","session":<session>}}`, with the state and the session that belong to the command
- **THEN** the computer counts each command as done

#### Scenario: Values that the record does not hold

- **WHEN** the work in the answer to `claim` has `null` as `what` and as `progress`, an empty text as `waits`, no `next`, and the branches `feat/a` of `engine` with `"pullRequest":null` and `feat/b` of `engine` without that field
- **THEN** the computer counts the command as done, reads none of the four texts, and reads two branches without a number

#### Scenario: Fields that the spec does not name

- **WHEN** the answer to `claim` has a field `queue` beside `work`, and the work a field `color` beside `name`
- **THEN** the computer counts the command as done

#### Scenario: Another work, another state or another session

- **WHEN** the answer to `claim` has the status 200 and the form above, with the name `move-the-door`, with the state `open`, with the state `done`, with the session `0a1b2c3d-ce5c-4a33-83f4-94fa9bf3be6f` or with `null` as the session, each in a case of its own
- **THEN** in none of them does the computer count the command as done or as refused

#### Scenario: A session that nobody asked for

- **WHEN** the answer to `release` has the status 200 and the state `open`, and S as the session
- **THEN** the computer counts the command neither as done nor as refused

#### Scenario: The state of another command

- **WHEN** the server answers `start`, `note` and `complete` with the state `open` and no session, `open` with the state `held` and S, `release` with the state `held` and S, and `complete` with the state `held` and S, each with the status 200 and the name of the work
- **THEN** the computer counts none of them as done or as refused

#### Scenario: One wrong value at each command

- **WHEN** the server answers each of the six commands with 200 and the work as it belongs to the command but for one value: the name `move-the-door`, the state `done` at each but `complete`, or the session `0a1b2c3d-ce5c-4a33-83f4-94fa9bf3be6f`, each in a case of its own
- **THEN** the computer counts none of them as done or as refused

#### Scenario: Values that the record holds

- **WHEN** the work in the answer to `claim` has the texts `a`, `b`, `c` and `d` as `what`, `progress`, `waits` and `next`, and the branch `feat/a` of `engine` with `"pullRequest":12`
- **THEN** the computer counts the command as done, and reads the four texts and the branch with the number 12

#### Scenario: The organisation of the request

- **WHEN** the server answers each command that names `Acme` with the work and `"organisation":"Acme"`, each command with `null` with the work and `null` and in another case without the field, and each command without the field with the work and `"Acme"`, `null` and no field, each in a case of its own
- **THEN** the computer counts each command as done

#### Scenario: Another organisation than that of the request

- **WHEN** the answer to `start` for `Acme` has the work with `"organisation":"Lifts & Sons"`, with `"acme"`, with `null` or without the field, the one to `start` with `null` has `"Acme"`, and the one to `start` without the field has `7`, each in a case of its own
- **THEN** the computer counts the command in none of them as done or as refused

### Requirement: The server refuses a command with 409 and a word

When the server does not do what the command asks, the answer has the status 409 and a body in JSON with the field `refused`, one of these words:

| `refused` | Answers | Why |
| --- | --- | --- |
| `exists` | `start`, `open` | A work has this name already. For `start`, one that this session holds is no reason to refuse |
| `held` | `claim` | Another session holds the work |
| `not-holder` | `note`, `release`, `complete` | Another session holds the work |
| `not-held` | `note`, `release`, `complete` | No session holds the work |
| `done` | `claim`, `note`, `release`, `complete` | The work is done |
| `missing` | `claim`, `note`, `release`, `complete` | No work has this name in the place that the command goes to |
| `branch-taken` | `note` | Another work that is not done has this branch. The field `work` beside `refused` gives its name |
| `handed-over` | `release`, `complete` | The work was handed over to this session, and its end comes as a step |
| `unknown-organisation` | each | The server has no such organisation, or the person does not belong to it. Without an organisation in the request it speaks of the default |
| `ambiguous-organisation` | each | The person belongs to more than one organisation of this name |
| `held-twice` | `note`, `release`, `complete` | The request named no place, and the session holds a work of this name in more than one |
| `session-of-another-computer` | each | The record ties the session of the request to another computer |

Beside `ambiguous-organisation` and `held-twice` the body can have the field `organisations`, a list of the texts with which a command names each of the organisations, and of `null` for no organisation. For `ambiguous-organisation` these are the identifiers. Beside `exists`, `held` and `not-holder` the body can have the field `holder`, with the form that the requirement "The answer to `GET /works` gives the works in three groups" gives it. Another word of lower-case letters, digits and hyphens, with at most 50 characters, is a refusal too, whose reason the computer does not know. A word of the table is a refusal also when its row does not name the command. The word alone decides: when `holder`, `work` or `organisations` has another form, the answer counts as one without that field.

#### Scenario: Each word

- **WHEN** the server answers each command with 409 and each word of its rows, once with a `holder` and once without where the word can have one, with `"work":"move-the-door"` beside `branch-taken`, and with `"organisations":["org-1","org-2"]` beside `ambiguous-organisation` and `"organisations":["Acme",null]` beside `held-twice`, and in another case without that field
- **THEN** the computer counts each command as refused

#### Scenario: A word that the spec does not name

- **WHEN** the server answers `start` with 409 and `{"refused":"no-place-for-works"}`, and in other cases with `limit-500` and with a word of 50 letters
- **THEN** the computer counts the command as refused

#### Scenario: A field of another form beside the word

- **WHEN** the server refuses `claim` with `held` and the `holder` `{}` and `7`, `note` with `branch-taken` and `7` as `work`, and `complete` with `held-twice` and `"Acme"` and `[7]` as `organisations`, each in a case of its own
- **THEN** the computer counts each command as refused, and reads no holder, no other work and no organisation

#### Scenario: A word of another command

- **WHEN** the server answers `start` with 409 and `held`, and in another case `claim` with 409 and `exists`
- **THEN** the computer counts the command as refused

### Requirement: Any other answer leaves open what the record holds

After an answer that is neither of the two above, and after none, the computer does not know whether the record was written. It counts the command neither as done nor as refused.

#### Scenario: Another status

- **WHEN** the server answers `start` with 201, 204, 302, 400, 401, 404 and 500, each in a case of its own and each with the body that belongs to 200, and with 200 and `{"refused":"exists"}`
- **THEN** the computer counts the command in none of them as done or as refused

#### Scenario: A body of another form

- **WHEN** the answer to `claim` has the status 200 and a body that is empty, that is no JSON, that has no `work`, in which `work` lacks `name`, `state` or `session`, in which `progress` is `7`, or in which `branches` holds `{"repository":"engine"}`, and in further cases the status 409 and a body that is empty, or in which `refused` is not there, is empty, is `Held`, is `held now` or has 51 letters, each in a case of its own
- **THEN** the computer counts the command in none of them as done or as refused

#### Scenario: A body that is too large

- **WHEN** the answer to `claim` belongs to 200 and has 1,000,000 bytes, and in another case 1,000,001 bytes
- **THEN** the computer counts the command in the first case as done, and in the second neither as done nor as refused

### Requirement: The computer sends a command once

One command is one request. Whatever the answer is, and also without one, the computer sends the request of a command no second time, neither at once nor later.

#### Scenario: No answer

- **WHEN** the server gets `start` and closes the connection, in another case sends nothing, and in a third answers with 500, and then the session gives another command, `hivemind work take` runs, and 75 seconds pass
- **THEN** the server got `start` once each time

### Requirement: The rules on a request hold for the record

The rules of this spec on the address, the proxy, the key, redirects, the 10 seconds and the certificate hold for the request of a command and for `GET /works`. An answer of either has arrived when it is whole.

#### Scenario: An answer that does not come

- **WHEN** S gives `start`, and in another case asks for the works, and the server sends nothing, in another case the status 200, the header `Content-Length: 100` and no body, and in a third one byte of the body in each second
- **THEN** the computer gives the request up between 9.9 and 12 seconds after it began it, and has no answer

#### Scenario: The key

- **WHEN** S gives each of the six commands
- **THEN** each request has the headers `Authorization: Bearer k-3f9a` and `Content-Type: application/json`, and `k-3f9a` stands in no other part of it

#### Scenario: A proxy, a redirect and a certificate

- **WHEN** `ALL_PROXY` names a second server, in another case the server answers with 307 and the address of a second server, and in a third it shows a certificate that the system does not trust, and S gives `start` and asks for the works
- **THEN** the second server gets nothing, and in the third case the server gets no request

#### Scenario: Two addresses of the server

- **WHEN** the address is `https://work.example`, and in another case `https://work.example/hivemind/`, and S gives `start` and asks for the works
- **THEN** the requests arrive at `/works/move-the-button/start` and `/works`, and in the other case at `/hivemind/works/move-the-button/start` and `/hivemind/works`

### Requirement: `Retry-After` of the record changes no pause

The header `Retry-After` in an answer to a command or to `GET /works` changes nothing on the computer.

#### Scenario: A pause that is named to a session

- **WHEN** a session is open whose companion ended a round, and in the pause after it the server answers `claim` and `GET /works` of S with `Retry-After: 600`
- **THEN** the next request of a round arrives between 30 and 43 seconds after the end of the last one, and the next command of S sends its request at once

### Requirement: The computer reads the record with `GET /works`

The request is a `GET` at `/works?session=<session>`, and at `/works` when no session asks. It has the header `Authorization: Bearer <key>`, no body and no header `Content-Type`.

#### Scenario: A session asks

- **WHEN** S asks for the works
- **THEN** the server gets one `GET` at `/hivemind/works?session=f06b9564-ce5c-4a33-83f4-94fa9bf3be6f` with the header `Authorization: Bearer k-3f9a`, no body and no header `Content-Type`, and `k-3f9a` stands in no other part of it

#### Scenario: No session asks

- **WHEN** a person asks for the works at a terminal that is in no session
- **THEN** the server gets one `GET` at `/hivemind/works`, without a query

### Requirement: The answer to `GET /works` gives the works in three groups

The answer has the status 200 and a body in JSON with three lists: `yours`, the works that the session of the request holds, `others`, the works that other sessions hold, and `free`, the works that nobody holds.

Each entry is an object with `name`, which is one or more lower-case letters from `a` to `z`, digits and hyphens, and with `what`, `progress`, `waits`, `next`, `branches` and `organisation` as in the answer to a command. The text of `organisation` is the one with which a command names it: the name, and the identifier when the person belongs to two of that name. The server decides which of the others it gives. An entry of `others` also has the object `holder`:

| Field of `holder` | Value |
| --- | --- |
| `session` | The first eight characters of the name of the session |
| `computer` | A text that a person knows the computer by, `null` or not there |
| `state` | A word for how the session is: `alive`, `silent` when its last sign is long ago, `left` when its person left it. `null`, not there, or another word are allowed |
| `workedAt` | When the session last worked, a text in the form of RFC 3339 in UTC, `null` or not there |

Beside the three lists the body can have `notRead`, a list of the places whose works the server could not read: for each the text with which a command names the organisation, and `null` for the works without one. When the field is not there, is `null` or is empty, every place was read.

The computer takes each text of a holder as it is, and does not look at its length or its form. An answer of another status, of another form or above 1,000,000 bytes gives no list.

#### Scenario: One work in each group

- **WHEN** the answer is `{"yours":[{"name":"move-the-button"}],"others":[{"name":"paint-the-door","holder":{"session":"0a1b2c3d","computer":"ada-laptop","state":"alive","workedAt":"2026-12-29T10:15:00Z"}}],"free":[{"name":"oil-the-lift","next":"Buy oil"}]}`
- **THEN** the computer reads one work in each group

#### Scenario: A work with every value

- **WHEN** an entry of `yours`, one of `others` and one of `free` each have `what`, `progress`, `waits`, `next` and a branch with a pull request
- **THEN** the computer reads each of these values in each of the three

#### Scenario: Works of several organisations

- **WHEN** each of the three lists has the work `move-the-button` with `"organisation":"Acme"`, with `"organisation":"org-1"`, with `"organisation":null` and without the field, and in another case one of them has `7` as `organisation`
- **THEN** the computer reads four works in each list with the organisation `Acme`, with `org-1`, with none and with nothing said of it, and in the other case it has no list

#### Scenario: Places that were not read

- **WHEN** `notRead` is `["Acme","org-1",null]`, in other cases is not there, `null` and `[]`, and in others `"Acme"` and `[7]`, each beside three lists with one work in each
- **THEN** the computer reads the three works in the first four cases, with `Acme`, `org-1` and no organisation as places that were not read in the first and none in the other three, and has no list in the last two

#### Scenario: Texts of a holder that are of another form, and the largest answer

- **WHEN** `holder` is `{"session":"0a1b2c3d-ce5c","workedAt":"yesterday"}`, and in another case the answer has 1,000,000 bytes
- **THEN** the computer reads the list, in the first case with these two texts

#### Scenario: A holder of which little is known

- **WHEN** `holder` is `{"session":"0a1b2c3d"}`, in another case the other three are `null`, and in a third `state` is `asleep` and a field `mood` stands beside it
- **THEN** the computer reads the list each time

#### Scenario: Another form

- **WHEN** the answer has the status 201, 401, 404, 409 or 500 with a body of the form above, or the status 200 and a body that is no JSON, that lacks one of the three lists, in which one of them is `null`, in which an entry has no `name` or the name `  next: Buy oil`, in which an entry of `others` has no `holder`, or that has 1,000,001 bytes, each in a case of its own
- **THEN** the computer has no list in any of them
