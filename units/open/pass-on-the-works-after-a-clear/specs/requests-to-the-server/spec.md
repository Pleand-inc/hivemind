# requests-to-the-server

## Purpose

States what a computer and a server say to each other when the computer takes work, tells how far it is, tells a question at which a session waits, and writes and reads the record of works for a session: the requests of the computer, and the answers that it reads. A person who writes a server reads this spec and needs no other.

A work is one thing that is to be done. A person handed it over on a web, or a session wrote it into the record itself. One that was handed over has an identifier, a kind, and a text that says what it asks. A computer is one on which the program `hivemind` runs, and its key tells the server which computer it is. A hold is the time for which a work that was handed over belongs to one computer. A session is one of Claude Code or of another agent, which does what a work asks. The computer started it for a work that was handed over, or a person opened it. A session lives as long as its process on the computer. A step is what the computer tells of a work that it took: how the start of its session ended, which pull request the session opened, that the session ended, and how the work ended. A heartbeat is a request that says that the session of a work lives. A question is one call of a tool that waits until somebody allows or denies it. It ended when nobody can answer it on the web any more.

The record is what the server keeps of all works. In it each work has a name, and a work is `held` by one session, `open` when no session holds it, or `done`. The session that holds a work is its holder. The request of a work is what a person asked for with it, a text in the words of that person. It can have parts, one text for each thing that it asks for, and each part is done or not done. The number of a part is its place in the list of the parts, and the first has the number 1. In this spec "the request of a work" always means that text, and every other request is one that the computer sends. A command is one of `start`, `open`, `claim`, `request`, `tick`, `untick`, `note`, `release` and `complete`, with which a session writes the record. A leaving is the request with which the computer tells that the person left a session that a person had opened, by ending it at its prompt. A following is the request with which the computer tells that a session goes on in the window of earlier ones after a person cleared these with `/clear`.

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
- It takes `request`, `tick`, `untick`, `note`, `release` and `complete` to the place that the command names. When the command names none, they mean the work of that name that the session holds, in whatever place it is, and are refused with `held-twice` when it holds two. When it holds none, `complete` means the one that this session completed, and else each of the six is answered for a work of that name in the default or, when there is none, in another place. So `missing` says then that no place of the person has such a work.
- It decides whether the person of the key belongs to an organisation, also to the one of the default. It refuses one to which the person does not belong as it refuses one that does not exist, and never takes the command to another place instead.
- It gives in `GET /works` the works of every place of the person. When it cannot read some of them, it gives the works of the others and names in `notRead` each place that is missing, because a list that lacks a place without a word looks like one in which nobody works there. When it cannot read any place, or cannot say which places the person has, it answers with another status than 200.
- When it keeps no works by organisation, it names none in its answers. It refuses a command that names one with `unknown-organisation`, and takes a command that asks for none as one that says nothing of it.
- It can tie a session to the computer whose key came with its first command, or that got the work for which it was started. It then refuses each command that names this session with the key of another computer, of the same person or of somebody else, with `session-of-another-computer`, and gives such a session nothing as `yours`. So nobody holds a work in the name of a session of another computer.
- It counts a session that is named by the identifier of a work as the one that was started for that work. That session holds this work from `session-started` on, and the others that it starts or claims under the same name.
- It counts each command as a sign that its session was there at that moment, other than one that it refuses with `session-of-another-computer`. The heartbeats of a work are signs of the session that was started for it until that work ended with `work-completed`, `work-failed` or `session-ended`, and the server can count them in the place of that work alone. A session that a person opened gives no sign but its commands, and one that was started for a work gives none but its commands after the end of that work and in another place. So a session can be at work long after its last sign.
- It answers a command that arrives again as it answered it the first time, when nothing of the work changed in between: `start` and `claim` of a work that the session holds, `request`, `tick`, `untick` and `note` with the same values, and `complete` of a work that the session completed. A second `open` is refused with `exists`, and a second `release` with `not-held`. The computer cannot tell a request that was lost from an answer that was lost, and the session gives its command once more.
- It answers `release` and `complete` of a work that was handed over and is held by the session that was started for it with `handed-over`, because its end comes as a step.
- It answers a command so soon after its arrival that the answer comes within the 10 seconds after which the computer gives the request up, also after a pause in which nobody asked. The 10 seconds begin before the request arrives, so the server gives a command up some seconds earlier, such as 8 seconds after its arrival. It undoes then what it had begun, and does nothing of it later. A `release` that takes effect late can take a work from a session that has claimed it again.
- It changes nothing of a work when it refuses a command.
- It writes the values of a `note` and leaves each one as it was that the body does not name. An empty text takes the place of the value before like each other text, also as `next` of a `release`, and the server can give it back as an empty text. A branch is added to those of the work. One that the work has already is kept once, and keeps its number when the note gives none.
- It gets a `GET /works` that names the session also without a command of that session: a computer asks at each start of a session which works it holds, such as when it is opened, when it is resumed and after its conversation was shortened. The computer gives that one up after 5 seconds, because the person waits for the session meanwhile. The server counts it as no sign of the session and ties the session to no computer for it.
- It gives a work that is done in none of the three lists of `GET /works`, and gives nothing as `yours` when the request names no session. It gives no session the whole name of another one, because whoever has that name could act for it.
- It gives of the holder of a work the first eight characters of the session, also when that session never gave a sign, and nothing else of such a session.
- It keeps the answer to `GET /works` below 1,000,000 bytes. For that it can shorten `what`, `progress`, `waits`, `next`, `request` and the text of a part in the list, each with `…` at its end, while the answer to a command gives them whole. It leaves out no part of a request that it gives, because the number of a part is its place.

What a server does with the request of a work:

- It writes the request and the parts that `start` and `open` give in one act with the new work, each part as not done. `start` of a work that the session holds already changes neither, and the answer gives what the work has.
- It takes `request`, `tick` and `untick` from the holder of the work alone. `request` puts each of the two values that the body names in the place of the one before, and leaves the other as it was. The texts are kept as they were given.
- It writes a part of a new list as done when the list before it had a part of the same text that was done, and else as not done. So a list in which one part was forgotten can be given again without a mark being lost.
- It marks with `tick` and `untick` the one part whose number the body names, and leaves the others as they are.
- It changes the request of a work and its parts with no other command, and takes `complete` also while parts are not done.
- It refuses with `bad-request` a request or a part that is white space alone, a part that stands twice in a list, and parts for a work that has no request and gets none. It refuses with another word first when the session, the place, the name, the state or the holder of the work is a reason too, and so it does before `no-part`.
- It decides whose works it gives with their request. Without the request and the parts in an entry of `others`, a session does not take what was asked of another one for its own.
- When it keeps no request of works, it passes over the two fields of `start` and `open`, gives neither in its answers, and answers `request`, `tick` and `untick` with 404.

What a server does with a work that a session takes over:

- A `claim` can hold in `said` the words in which a person asked the session to take the work over. The computer found them in a message that a person wrote in the conversation of that session, and sends none that it did not find. The server cannot check that, and learns of the person no more than the key says.
- It answers a `claim` with `said` like one without it when no other session holds the work: when nobody holds it, when the session holds it already, when it is done and when it is missing. The words then count for nothing.
- When another session holds the work, it makes the session of the request the holder, in one act with the look at who holds it. It does so also when that other session is one of another person, in a place to which both belong. It leaves the request, the parts, the notes and the branches as they are.
- Whether it does that also for a work that was handed over while the heartbeats of its session come is its own decision. When it refuses, it does so with a word of its own.
- It refuses a taking over with `no-words` when the words are white space alone, and with `name-not-said` when the name of the work does not stand in them as it is written. A name inside a longer one, such as `move-the-button` in `move-the-button-again`, does not stand there. Without the name nobody can tell later which work the person meant.
- It keeps with the change the words as they came, the holder before and the time, so that a person can see who took a work from whom, and for which words.
- It answers the commands of the holder before from then on like those of each other session that does not hold the work, `request`, `tick`, `untick`, `note`, `release` and `complete` with `not-holder`. Nothing else tells that session of the change.
- When it knows no taking over, it passes over `said` and refuses the `claim` with `held`.

What a server does when a person left a session:

- It makes each work that the session holds `open`, in every place of the person, and leaves the request, the parts, the notes and the branches as they are. It does so also with a work that was handed over and that this session claimed or took over. Works that other sessions hold stay as they are.
- It decides in one act for each place which works the session holds and that nobody holds them any more. So a session that takes one of them over at the same moment holds it afterwards, whichever of the two came first.
- It keeps with each of these works that this session held it until its person left. It gives the work in `free` with `"wasYours":true` to that session, until a session claims the work or anything else changes it. It says to no other session whose work it was.
- It takes the leaving of a session that holds nothing, and of one that it never heard of, with a status from 200 to 299 and changes nothing. The computer does not know what a session holds, and tells the leaving of each session that a person opened.
- It takes a second leaving like the first. A session can be resumed under the same name and be left again.
- It counts a leaving as no sign that the session is there, and ties the session to no computer for it. When it tied the session to another computer before, it changes nothing and answers with 409.
- It answers so soon after the arrival that the answer comes within the 5 seconds after which the computer gives the leaving up, because the person waits at the terminal for it. So it gives a leaving up some seconds earlier than a command, such as 4 seconds after its arrival, undoes what it had begun, and does nothing of it later. A leaving that takes effect late can take the works from the same session, which its person has resumed.
- When it could not let go of the works of each place, it answers with another status than 200 to 299 and 404. What it did in the other places can stay.
- It gets no leaving for a session that is named by the identifier of a work. That session ends with the step `session-ended`, and what the server does with the other works that it holds is its own decision.
- It gets no leaving when the terminal was closed, when the process was killed, when the computer was turned off, sleeps or has no network, and when the person has no hook for it. The works then stay held. That no leaving came says nothing of the session, and neither does the time since its last sign.
- When it knows no leaving, it answers with 404, and gives no `wasYours`.

What a server does when a session follows a cleared one:

- It gets a following when a person gave `/clear` in a session. The session after it has a new name and goes on in the same window. The following names the later session in its path and 1 to 50 earlier ones in its body: the one that was cleared last, and those of the same window that no following named before which the server took or refused with 409. When these are more than 50, it names the 50 that were cleared last, and one that comes after it the others.
- It makes the later session the holder of each work that one of the earlier ones holds, in every place of the person, and leaves the request, the parts, the notes and the branches as they are. It does so also with a work that was handed over and that an earlier session claimed or took over. Works that are open, done or held by a session that the following does not name stay as they are.
- It decides in one act for each place which works the earlier sessions hold, all of them together, and that the later one holds them. The computer can have given an earlier following up that arrives after this one. With one act that one finds nothing to pass on. With an act for each earlier session, it can move a work from one of them to another that was dealt with already.
- It takes a following that arrives again like the first, and passes on what is still held then. It takes one whose earlier sessions hold nothing, or that it never heard of, and changes nothing. The computer does not know what a session holds.
- It answers with what `GET /works` gives for the later session after that. A place in which it could not pass the works on, or that it could not read, stands in `notRead`, and its works are left out. When it could do both in no place, it answers with another status than 200, 404 and 409.
- It keeps with each work the earlier session, the later one and the time, as a change of its own kind. So a person can tell it from a taking over, which has the words of a person.
- It passes works on within one computer alone. When it ties sessions to computers, it changes nothing and answers with 409 when the later session or an earlier one is tied to another computer than that of the key, and when an earlier one holds a work and is tied to none. It ties the later session to the computer of the key as the first command of a session does, because that session can hold works from then on.
- It cannot check that the later session follows the earlier ones after `/clear`. It has the word of the computer for it, as it has it for the name of the session in each command. What it can hold a computer to is that both sessions are its own.
- It changes nothing and answers with 409 when the later session or an earlier one is named by the identifier of a work. The computer sends no such following. The work of such a session ends with a step.
- It answers with 409 only what it would refuse again. Once the later session was told of a 409, the computer names the earlier sessions of that following no more, and their works stay with them until a person has them taken over. For what can pass, such as a record that it does not reach, it answers with another status than 404 and 409, and the next following of that window names these sessions again.
- It counts a following as a sign that the later session is there, and as none of an earlier one.
- It answers so soon after the arrival that the answer comes within the 5 seconds after which the computer gives the following up, such as 4 seconds after its arrival. It undoes then what it had begun, and does nothing of it later. The later session works meanwhile, and its person can have cleared it too.
- It gives the mark `wasYours` to no later session. A work that was let go of when the person left the earlier session is open, and stays so.
- It says to the earlier session nothing of it. When a person resumes that one, `GET /works` gives it the works under `others`, and it gets them back with the words of a person.
- When it knows no following, it answers with 404.

In the scenarios the server is one that the test starts, its address is `https://work.example/hivemind`, the key of the computer is `k-3f9a`, W is the work `0b7c1f0e-5d0a-4c39-9a55-2f6f1c0a7e11`, Q is the identifier of a question, and P is the address `https://code.example/ada/engine/pull/12`. The commands with which a session tells a step are those of the spec `steps-of-a-session`, the watcher, which sends the heartbeats, is that of the spec `watching-a-session`, the companion of an open session, which asks by itself, is that of the spec `asking-while-a-session-is-open`, the spec `leaving-a-session` says when the computer tells a leaving, the spec `following-a-cleared-session` says when it tells a following, and the spec `questions-of-a-session` says when a session has a question, when it is told with what it asks, and when it ended. In the scenarios on a question it asks for the call of `Bash` with the input `{"command":"uname -s"}`, and `answers` is `true` in the settings of the computer, unless a scenario says otherwise. The spec `holding-work` says how a session gives the commands and what they print. In the scenarios on the record S is the session `f06b9564-ce5c-4a33-83f4-94fa9bf3be6f`, which a person opened, and the work has the name `move-the-button`. In those on a following R is the session `1c9d2e7a-40b8-4f5e-9a61-7d3b0c2f8e15`, which begins after `/clear` in the window of S.

## ADDED Requirements

### Requirement: The computer tells a following with `POST /sessions/<session>/follow`

`<session>` is the later session. The body is an object with the one field `earlier`, a list of 1 to 50 whole names of sessions, each once and none of them the later one. Their order says nothing. The request has the headers of a command, and holds beside these names and the key nothing of the computer or of the sessions: no reason, no folder, no process and no name of a work.

#### Scenario: One session was cleared

- **WHEN** S runs in the folder `/Users/ada/engine`, holds `move-the-button` and is cleared, and R begins after it
- **THEN** the server gets one `POST` at `/hivemind/sessions/1c9d2e7a-40b8-4f5e-9a61-7d3b0c2f8e15/follow` with the body `{"earlier":["f06b9564-ce5c-4a33-83f4-94fa9bf3be6f"]}` and the headers `Authorization: Bearer k-3f9a` and `Content-Type: application/json`, and `k-3f9a` in no other part of it, and `/Users/ada`, `move-the-button`, `clear`, the name of the computer, the number of the process of the session and the name of the person's account in none

#### Scenario: Two sessions were cleared

- **WHEN** the server does not answer the following of R that names S, R is cleared, and a further session begins after it
- **THEN** `earlier` of the following of that session holds the whole names of S and of R, each once, and nothing else

#### Scenario: More sessions were cleared than a following names

- **WHEN** 60 sessions were cleared in one window while the server answered each following with 500, and R begins after the last of them
- **THEN** `earlier` of the following of R holds 50 whole names, each once, among them the one that was cleared last

#### Scenario: The later session is cleared before its following

- **WHEN** S is cleared, R begins after it, and R is cleared before the hook of its start sent the following
- **THEN** `earlier` of the following of R holds the name of S and not that of R, and that of the following of the session after R holds the name of R alone

### Requirement: The answer to a following says whether the works were passed on

The status 200 with a body of the form of the answer to `GET /works` gives the works as they are after the following, with `yours` of the later session. When every place was read, it says that the works of the earlier sessions were passed on. When `notRead` names a place, it leaves open whether those of that place were. 404 says that the server knows no followings, and 409 that it refuses this one and would refuse it again, and both that no work was passed on. The computer reads the body of neither. After a 409 of which the later session was told, and after a list for which every place was read, no later following names the earlier sessions of this one again, unless they are cleared once more. Any other answer, and none, leave open whether the works were passed on.

#### Scenario: A list

- **WHEN** the server answers the following of R with 200 and `{"yours":[{"name":"move-the-button"}],"others":[],"free":[]}`, in another case with `"notRead":["Acme"]` beside the three lists, and in a third with `"notRead":[]`
- **THEN** the computer has the list with `move-the-button` as a work of R each time, counts the works as passed on in the first case and the third, and in the second leaves it open

#### Scenario: Refusals

- **WHEN** the server answers the following of R with 404, and in another case with 409, each once with an empty body and once with the body of the answer to `GET /works`
- **THEN** the computer has no list, and counts the works as not passed on

#### Scenario: An earlier session is cleared once more

- **WHEN** the server answered the following of R that names S with 409, in another case with a list, S is resumed in the same window and cleared again, and a further session begins after it
- **THEN** the following of that session names S

#### Scenario: Other answers

- **WHEN** the server answers the following of R with 201, 204, 307, 400, 401, 403, 500 and 503, with 200 and a body that is no JSON, that lacks one of the three lists or that has 1,000,001 bytes, and in a further case closes the connection, each in a case of its own
- **THEN** the computer has no list, and leaves open whether the works were passed on

## MODIFIED Requirements

### Requirement: The rules on a request hold for the record

The rules of this spec on the address, the proxy, the key, redirects, the 10 seconds and the certificate hold for the request of a command, for `GET /works`, for a leaving and for a following. An answer of each has arrived when it is whole. The `GET /works` that the hook of the spec `telling-a-session-its-works` sends, a leaving, and a following have 5 seconds in the place of the 10, which begin at the same moment. A `GET /works` that the hook sends after a following has what is left of the 5 seconds of that one.

#### Scenario: An answer that does not come

- **WHEN** S gives `start`, and in another case asks for the works, and the server sends nothing, in another case the status 200, the header `Content-Length: 100` and no body, and in a third one byte of the body in each second
- **THEN** the computer gives the request up between 9.9 and 12 seconds after it began it, and has no answer

#### Scenario: An answer to the hook that does not come

- **WHEN** the hook runs for S, and the server sends nothing, in another case the status 200, the header `Content-Length: 100` and no body, in a third one byte of the body in each second, and in a fourth the connection is never taken
- **THEN** the computer gives the request up between 4.9 and 7 seconds after it began it, has no answer, and sends the request no second time

#### Scenario: The hook on the way to the server

- **WHEN** the hook runs for S while `ALL_PROXY` names a second server, in another case while the server answers with 307 and the address of a second server, and in a third while it shows a certificate that the system does not trust
- **THEN** the second server gets nothing, in the first two cases the server gets one `GET /hivemind/works` with the header `Authorization: Bearer k-3f9a`, and in the third no request

#### Scenario: An answer to a leaving that does not come

- **WHEN** a person leaves S, and the server sends nothing, in another case the status 200, the header `Content-Length: 100` and no body, in a third one byte of the body in each second, and in a fourth the connection is never taken
- **THEN** the computer gives the request up between 4.9 and 7 seconds after it began it, has no answer, and sends the request no second time

#### Scenario: A leaving on the way to the server

- **WHEN** a person leaves S while `ALL_PROXY` names a second server, in another case while the server answers with 307 and the address of a second server, and in a third while it shows a certificate that the system does not trust
- **THEN** the second server gets nothing, in the first two cases the server gets one leaving, and in the third no request

#### Scenario: A leaving at two addresses of the server

- **WHEN** the address is `https://work.example`, and in another case `https://work.example/hivemind/`, and a person leaves S
- **THEN** the leaving arrives at `/sessions/f06b9564-ce5c-4a33-83f4-94fa9bf3be6f/leave`, and in the other case at `/hivemind/sessions/f06b9564-ce5c-4a33-83f4-94fa9bf3be6f/leave`

#### Scenario: An answer to a following that does not come

- **WHEN** R follows S, and the server sends nothing, in another case the status 200, the header `Content-Length: 100` and no body, in a third one byte of the body in each second, and in a fourth the connection is never taken
- **THEN** the computer gives the request up between 4.9 and 7 seconds after it began it, has no answer, sends the request no second time, and sends no `GET /works`

#### Scenario: A following on the way to the server

- **WHEN** R follows S while `ALL_PROXY` names a second server, in another case while the server answers with 307 and the address of a second server, and in a third while it shows a certificate that the system does not trust
- **THEN** the second server gets nothing, in the first two cases the server gets one following, and in the third no request

#### Scenario: A following at two addresses of the server

- **WHEN** the address is `https://work.example`, and in another case `https://work.example/hivemind/`, and R follows S
- **THEN** the following arrives at `/sessions/1c9d2e7a-40b8-4f5e-9a61-7d3b0c2f8e15/follow`, and in the other case at `/hivemind/sessions/1c9d2e7a-40b8-4f5e-9a61-7d3b0c2f8e15/follow`

#### Scenario: The key

- **WHEN** S gives each of the nine commands
- **THEN** each request has the headers `Authorization: Bearer k-3f9a` and `Content-Type: application/json`, and `k-3f9a` stands in no other part of it

#### Scenario: A proxy, a redirect and a certificate

- **WHEN** `ALL_PROXY` names a second server, in another case the server answers with 307 and the address of a second server, and in a third it shows a certificate that the system does not trust, and S gives `start` and asks for the works
- **THEN** the second server gets nothing, and in the third case the server gets no request

#### Scenario: Two addresses of the server

- **WHEN** the address is `https://work.example`, and in another case `https://work.example/hivemind/`, and S gives `start` and asks for the works
- **THEN** the requests arrive at `/works/move-the-button/start` and `/works`, and in the other case at `/hivemind/works/move-the-button/start` and `/hivemind/works`

### Requirement: `Retry-After` of the record changes no pause

The header `Retry-After` in an answer to a command, to `GET /works`, to a leaving or to a following changes nothing on the computer.

#### Scenario: A pause that is named to a following

- **WHEN** a second session is open whose companion ended a round, and in the pause after it the server answers the following of R with 503 and `Retry-After: 600`
- **THEN** the next request of a round arrives between 30 and 43 seconds after the end of the last one, the server gets the `GET /works` of R at once, and no second following of R in that time, and when R is cleared in that time, the following of the session after it comes at once

#### Scenario: A pause that is named to a leaving

- **WHEN** a second session is open whose companion ended a round, and in the pause after it the server answers the leaving of S with 503 and `Retry-After: 600`
- **THEN** the next request of a round arrives between 30 and 43 seconds after the end of the last one, and the server gets no second leaving in that time

#### Scenario: A pause that is named to a session

- **WHEN** a session is open whose companion ended a round, and in the pause after it the server answers `claim` and `GET /works` of S with `Retry-After: 600`
- **THEN** the next request of a round arrives between 30 and 43 seconds after the end of the last one, and the next command of S sends its request at once

