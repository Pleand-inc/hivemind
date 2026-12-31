## Purpose

States what a computer and a server say to each other when the computer takes work, tells how far it is, tells a question at which a session waits, tells how a session is that a person attends, and writes and reads the record of works for a session: the requests of the computer, and the answers that it reads. A person who writes a server reads this spec and needs no other.

A work is one thing that is to be done. A person handed it over on a web, or a session wrote it into the record itself. One that was handed over has an identifier, a kind, and a text that says what it asks. A computer is one on which the program `hivemind` runs, and its key tells the server which computer it is. A hold is the time for which a work that was handed over belongs to one computer. A session is one of Claude Code or of another agent, which does what a work asks. The computer started it for a work that was handed over, or a person opened it. A session lives as long as its process on the computer. A step is what the computer tells of a work that it took: how the start of its session ended, which pull request the session opened, that the session ended, and how the work ended. A heartbeat is a request that says that the session of a work lives. A question is one call of a tool that waits until somebody allows or denies it. It ended when nobody can answer it on the web any more.

The record is what the server keeps of all works. In it each work has a name, and a work is `held` by one session, `open` when no session holds it, or `done`. The session that holds a work is its holder. The request of a work is what a person asked for with it, a text in the words of that person. It can have parts, one text for each thing that it asks for, and each part is done or not done. The number of a part is its place in the list of the parts, and the first has the number 1. In this spec "the request of a work" always means that text, and every other request is one that the computer sends. A command is one of `start`, `open`, `claim`, `request`, `tick`, `untick`, `note`, `release` and `complete`, with which a session writes the record. The computer sends one request for a command, or two, and the requirement "The computer writes the record at `/works/<name>`" gives them. A leaving is the request with which the computer tells that the person left a session that a person had opened, by ending it at its prompt. A following is the request with which the computer tells that a session goes on in the window of earlier ones after a person cleared these with `/clear`. A sign of a session is what tells the server that the session is there. A command, a heartbeat and a following are signs beside what else they do, and a sign request does nothing but tell how a session is: that it works, asks something or waits for its person, or that its process is gone.

When a computer asks for a work:

- It asks when a person gives the command for it, and by itself while a person has a session of Claude Code open there, about every 30 seconds. After requests that failed it waits longer, up to 5 minutes. The server can name another time with `Retry-After`.
- It asks for one work at a time, and by itself for none while as many sessions are at work there as its person allows.
- A computer that does not ask can be turned off, have no open session, or have enough to do. The server cannot tell which.

What a server does with a key:

- It answers each request whose key it does not know, and each one that has no key, with 401. It does so at every address of this spec, whatever else would speak against the request, and changes nothing.
- It gives 401 for nothing else. What the person of a known key may not do has another status. So the computer can take 401 at each address as word that the key is to be set anew.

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

What a server reads from a request on the record, on a session or on a question:

- It finds the session of a request in the path, or else in the query under `session`, and the organization in the query under `organization`. Neither stands in a body. An empty text as `organization` says that the work is of no organization, and a query without that word says nothing of it.
- It tells the requests that have one method and one path apart by the body. A `PUT /works/<name>` with the state `held` is `start`, and with `open` it is `open`. A `PATCH /works/<name>` holds the values of one kind: the request, its parts or both, or one or more of `progress`, `waits` and `next`, or the state `done` alone. A `PATCH /sessions/<session>` with `earlier` is a following, with the state `left` it is a leaving, and with each other text as `state` it is a sign request.
- It answers a request that is not of the form of this spec with 400 and changes nothing. A `PATCH` without a value is one, and so is a `DELETE` with a body.
- When it knows no leavings, it answers the state `left` with 404. It does not take it for the word of a sign request that it does not know: the computer counts each status from 200 to 299 as word that the works were let go of.
- It gives a refused command a code, which is a word for the program, and a message, which is one sentence for a person who reads the answer. The computer prints nothing of the message.

What a server does with a question:

- It takes a question of a work that the computer holds, also before `session-started` and after `work-completed`, and answers one of a work that the computer lost or whose session ended with 404 or 409.
- It answers a question or an end that is not of the form of this spec with 400. The computer sends neither again.
- It counts a question that arrives twice once, and takes the second one also after the session ended. A question belongs to the work in its path, and its identifier is the one there. A session can have several open questions, and two of them can ask the same.
- It counts a question as open until its end arrives, while the heartbeats of its session come. An end can be missing for good, such as after the computer was turned off.
- It decides who may answer. The computer cannot tell who did.
- It gives a question one answer, and gives that answer to each `GET` until the end of the question arrives, and `null` after that. It can answer a `GET` for a question that it does not know with 404.
- It names with `Retry-After` when the next `GET` comes, such as a few seconds later, so that an answer reaches the session soon.
- It shows an answer as handed over when the end says so, and not when the answer was given. Somebody can have answered at the terminal of the computer before.
- It shows an end that says `deny` as a no that the session got, and not as a command that did not run. When the session ends while a command runs that was allowed at the terminal before, no second end comes.
- It takes the end of a question that it does not know with a status from 200 to 299, and a question that arrives after its end is not open.
- It takes a second end. The one with the answer `null` counts, whichever of the two arrives first.
- It keeps what a question asks no longer than it needs it. A command and the text of a file can hold a password.

What a server does with the record:

- When it keeps no record of works, it answers `GET /works` and each command with 404 and the body `{"error":{"code":"no-record","message":"<text>"}}`, and with 401 where it does not know the key. To a computer, a 404 to `GET /works` without that code says that the address is wrong.
- It decides who holds a work, and gives a work one holder at a time. The computer keeps no rule on that and no copy of the record.
- It knows from the key whose computer asks. It can keep works apart by organization: each organization of a person is a place, and works without an organization are one more. Two works in two places can have one name. The server has one place for each key, which is the default of its computer.
- It takes `start`, `open` and `claim` to the place that the command names, and to the default when it names none.
- It takes `request`, `tick`, `untick`, `note`, `release` and `complete` to the place that the command names. When the command names none, they mean the work of that name that the session holds, in whatever place it is, and are refused with `held-twice` when it holds two. When it holds none, `complete` means the one that this session completed, and else each of the six is answered for a work of that name in the default or, when there is none, in another place. So `missing` says then that no place of the person has such a work.
- It decides whether the person of the key belongs to an organization, also to the one of the default. It refuses one to which the person does not belong as it refuses one that does not exist, and never takes the command to another place instead.
- It gives in `GET /works` the works of every place of the person. When it cannot read some of them, it gives the works of the others and names in `notRead` each place that is missing, because a list that lacks a place without a word looks like one in which nobody works there. When it cannot read any place, or cannot say which places the person has, it answers with another status than 200.
- When it keeps no works by organization, it names none in its answers. It refuses a command that names one with `unknown-organization`, and takes a command that asks for none as one that says nothing of it.
- It can tie a session to the computer whose key came with its first command, or that got the work for which it was started. It then refuses each command that names this session with the key of another computer, of the same person or of somebody else, with `session-of-another-computer`, and gives such a session nothing as `yours`. So nobody holds a work in the name of a session of another computer.
- It counts a session that is named by the identifier of a work as the one that was started for that work. That session holds this work from `session-started` on, and the others that it starts or claims under the same name.
- It counts each command as a sign that its session was there at that moment, other than one that it refuses with `session-of-another-computer`. The heartbeats of a work are signs of the session that was started for it until that work ended with `work-completed`, `work-failed` or `session-ended`, and the server can count them in the place of that work alone. A session that a person attends gives sign requests beside its commands, unless the program on its computer is older than they are or its person turned them off. One that was started for a work gives no sign but its commands after the end of that work and in another place. So a session can be at work long after its last sign.
- It answers a request of a command that arrives again as it answered it the first time, when nothing of the work changed in between: `start` and `claim` of a work that the session holds, `request`, `tick`, `untick` and `note` with the same values, a branch that the work has, `release`, and `complete` of a work that the session completed. A second `open` is refused with `exists`. The computer cannot tell a request that was lost from an answer that was lost, and the session gives its command once more. A `release` with what comes next begins with the text, which the server refuses with `not-held` when the first `release` took effect.
- It answers `release` with 204 when the session held the work, and also when another session holds it, when nobody does and when it is done. In the last three cases it changes nothing. What the session asked for, that it holds the work no longer, is so in each of the four. A work that does not exist is refused with `missing`.
- It refuses `release` and `complete` of a work that was handed over and is held by the session that was started for it with `handed-over`, because its end comes as a step.
- It answers a command so soon after its arrival that the answer comes within the 10 seconds after which the computer gives the request up, also after a pause in which nobody asked. The 10 seconds begin before the request arrives, so the server gives a command up some seconds earlier, such as 8 seconds after its arrival. It undoes then what it had begun, and does nothing of it later. A `release` that takes effect late can take a work from a session that has claimed it again.
- It changes nothing of a work when it refuses a request of a command.
- It writes the values of a `note` and leaves each one as it was that the body does not name. An empty text takes the place of the value before like each other text, and the server can give it back as an empty text. It cannot tell the `next` of a `note` from that of a `release`, and treats both alike. A branch is added to those of the work. One that the work has already is kept once, and keeps its number when the request gives none.
- It gets a `GET /works` that names the session also without a command of that session: a computer asks at each start of a session which works it holds, such as when it is opened, when it is resumed and after its conversation was shortened. The computer gives that one up after 5 seconds, because the person waits for the session meanwhile. The server counts it as no sign of the session and ties the session to no computer for it.
- It gives a work that is done in none of the three lists of `GET /works`, and gives nothing as `yours` when the request names no session. It gives no session the whole name of another one, because whoever has that name could act for it.
- It gives of the holder of a work the first eight characters of the session, also when that session never gave a sign, and nothing else of such a session.
- It keeps the answer to `GET /works` below 1,000,000 bytes. For that it can shorten `what`, `progress`, `waits`, `next`, `request` and the text of a part in the list, each with `…` at its end, while the answer to a command gives them whole. It leaves out no part of a request that it gives, because the number of a part is its place.

What a server does with the request of a work:

- It writes the request and the parts that `start` and `open` give in one act with the new work, each part as not done. `start` of a work that the session holds already changes neither, and the answer gives what the work has.
- It takes `request`, `tick` and `untick` from the holder of the work alone. `request` puts each of the two values that the body names in the place of the one before, and leaves the other as it was. The texts are kept as they were given.
- It writes a part of a new list as done when the list before it had a part of the same text that was done, and else as not done. So a list in which one part was forgotten can be given again without a mark being lost.
- It marks with `tick` and `untick` the one part whose number the path names, and leaves the others as they are.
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
- It answers the commands of the holder before from then on like those of each other session that does not hold the work, `request`, `tick`, `untick`, `note` and `complete` with `not-holder`, and `release` with 204. Nothing else tells that session of the change.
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

What a server does with a sign request:

- It gets one within some seconds after a session begins, after each change of its state and after its process ended, and else one about every 5 minutes. It gets them for each session that a person attends, also for one that holds nothing, because the computer does not know what a session holds. It gets none for a session that is named by the identifier of a work, and can refuse one that comes with 409.
- It keeps the last state of a session with the time at which that request arrived, and none of those before. Whoever kept each of them would have a list of the hours at which a person worked. It can answer the request of a session that holds no work with 204 and keep nothing of it, not even the computer.
- It shows `working` as a session at which a turn goes on or something runs in the background that the session started, `asking` as one that shows its person something which waits for an answer, and `idle` as one that waits for the next prompt. It can show `asking` and `idle` with one word where its reader does the same for both. `unknown`, and each word that it does not know, says that the session lives and nothing of what it does.
- It shows `working`, `asking` and `idle` only while the last sign request is not older than some of them would take, such as 15 minutes. After that it says when it last heard of the session, and nothing of what the session does or whether it lives. The computer can sleep, be turned off or have no network, and its person can have turned the requests off. The session goes on giving them when that is over.
- It takes `gone` alone as word that no process of the session is there. It is a sign after which the session is not there, until the next one comes: a person can resume a session under the same name.
- It takes no work from a session because of `gone` or because no sign came, and gives none of its works to another. Whoever closes a window did not give up the work, and goes on with it after resuming the session. A leaving and the commands say who gives a work back or takes one over.
- It goes on counting a command and a following as signs, and changes no state for them. A session gives commands in the middle of a turn.
- It goes by the order in which the requests of a session arrive. A state that arrives after a leaving says that the session is there again. When its process is just ending, `gone` follows within a minute.
- It ties a session to a computer with a sign request as with a first command, and answers one with the key of another computer with 409 and changes nothing.
- It answers a request that it took with a status from 200 to 299, and one that is not of the form of this spec with 400. When it knows no sign requests, the computer gets another status, sends one a minute, and nothing else changes.

In the scenarios the server is one that the test starts, its address is `https://work.example/hivemind`, the key of the computer is `k-3f9a`, W is the work `0b7c1f0e-5d0a-4c39-9a55-2f6f1c0a7e11`, Q is the identifier of a question, and P is the address `https://code.example/ada/engine/pull/12`. The commands with which a session tells a step are those of the spec `steps-of-a-session`, the watcher, which sends the heartbeats, is that of the spec `watching-a-session`, the companion of an open session, which asks by itself, is that of the spec `asking-while-a-session-is-open`, the spec `leaving-a-session` says when the computer tells a leaving, the spec `following-a-cleared-session` says when it tells a following, the spec `telling-whether-a-session-works` says when it sends a sign request, and the spec `questions-of-a-session` says when a session has a question, when it is told with what it asks, and when it ended. In the scenarios on a question it asks for the call of `Bash` with the input `{"command":"uname -s"}`, and `answers` is `true` in the settings of the computer, unless a scenario says otherwise. The spec `holding-work` says how a session gives the commands and what they print. In the scenarios on the record S is the session `f06b9564-ce5c-4a33-83f4-94fa9bf3be6f`, which a person opened, and the work has the name `move-the-button`. In those on a following R is the session `1c9d2e7a-40b8-4f5e-9a61-7d3b0c2f8e15`, which begins after `/clear` in the window of S. A refusal with a word is an answer with that word as `code`, with a message, and with the status that the requirement "The server refuses a command with 400, 404 or 409 and a word" gives the word, unless a scenario names another one.

## ADDED Requirements

### Requirement: The code `no-record` says that the server keeps no record of works

When the server answers `GET /works` with 404 and the code `no-record`, the computer reads that the server keeps no record of works, at the start of a session and for `hivemind work list`, and says so in place of the status. It reads it from no other status and from no other code, and prints nothing of `message`.

#### Scenario: The code

- **WHEN** the server answers `GET /works` with 404 and `{"error":{"code":"no-record","message":"This server keeps no works."}}`, and in another case with 404 and `{"error":{"code":"no-record"}}`, and the hook runs for S, and `hivemind work list` runs
- **THEN** the notice, the reminder and the standard error of the command say that the server keeps no record of works, and none of them holds `404` or `This server keeps no works`

#### Scenario: Another answer

- **WHEN** the server answers `GET /works` with 404 and `{"error":{"code":"missing"}}`, in other cases with 404 and `{"error":"no-record"}`, with 404 and `no-record`, and with 307, 403, 409 and 500 and `{"error":{"code":"no-record"}}`, and the hook runs for S, and `hivemind work list` runs
- **THEN** the person is told after 404 and 307 that no record of works stands at the address, and nothing after the other three, and the standard error of the command names the status in each case and does not say that the server keeps no record

## MODIFIED Requirements

### Requirement: The status of an answer to the hook says what a person can mend

When the server answers the `GET /works` of the hook with 401, the computer reads that the server does not take the key with which the request came. After 404 without the code `no-record`, and after each status from 300 to 399, it reads that no record of works stands at the address to which the request went. The person has to mend either one on the computer, and is told so as the spec `telling-a-person-what-to-mend` says. After any other answer that gives no list, and after none, the computer reads neither of the two, and the person is told nothing of them. An answer that is not whole within the 5 seconds counts as none, and one above 1,000,000 bytes as another one, whatever their status is. Else the computer goes by the status alone, and reads neither the headers nor, but for that code, the body for it.

#### Scenario: Each status

- **WHEN** the server answers the `GET /works` of the hook for S with 401, with 404, with 300, 304 and 399, with 301, 302, 303, 307 and 308 and an address, and with 400, 403, 408, 429, 500 and 503, each in a case of its own and each with the body `{"error":"unknown key"}` where the status can have one
- **THEN** the person is told that the server does not take the key after 401, that no record of works stands at the address after 404 and after each of the eight from 300 to 399, and nothing after the other six

#### Scenario: A header that speaks of the key

- **WHEN** the server answers the hook for S with 403 and `WWW-Authenticate: Bearer error="invalid_token"`, and in another case with 404 and the same header
- **THEN** the person is told nothing in the first case, and in the second that no record of works stands at the address

#### Scenario: An answer that is not there

- **WHEN** the server closes the connection of the hook for S, in other cases answers with 200 and `{}`, with 401 and with 404 and one byte of the body in each second, with 401, 404 and 307 and 1,000,001 bytes, and with 404 and more than 1,000,000 bytes that begin with `{"error":{"code":"no-record"}}`
- **THEN** the person is told nothing in any of them
