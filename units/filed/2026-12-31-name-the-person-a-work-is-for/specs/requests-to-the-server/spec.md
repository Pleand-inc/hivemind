# requests-to-the-server

## Purpose

States what a computer and a server say to each other when the computer takes work, tells how far it is, tells a question at which a session waits, tells how a session is that a person attends, and writes and reads the record of works for a session: the requests of the computer, and the answers that it reads. A person who writes a server reads this spec and needs no other.

A work is one thing that is to be done. A person handed it over on a web, or a session wrote it into the record itself. One that was handed over has an identifier, a kind, and a text that says what it asks. A computer is one on which the program `hivemind` runs, and its key tells the server which computer it is. A hold is the time for which a work that was handed over belongs to one computer. A session is one of Claude Code or of another agent, which does what a work asks. The computer started it for a work that was handed over, or a person opened it. A session lives as long as its process on the computer. A step is what the computer tells of a work that it took: how the start of its session ended, which pull request the session opened, that the session ended, and how the work ended. A heartbeat is a request that says that the session of a work lives. A question is one call of a tool that waits until somebody allows or denies it. It ended when nobody can answer it on the web any more.

The record is what the server keeps of all works. In it each work has a name, and a work is `held` by one session, `open` when no session holds it, or `done`. The session that holds a work is its holder. The request of a work is what a person asked for with it, a text in the words of that person. It can have parts, one text for each thing that it asks for, and each part is done or not done. The number of a part is its place in the list of the parts, and the first has the number 1. In this spec "the request of a work" always means that text, and every other request is one that the computer sends. A command is one of `start`, `open`, `claim`, `request`, `tick`, `untick`, `note`, `release` and `complete`, with which a session writes the record. The computer sends one request for a command, or two, and the requirement "The computer writes the record at `/works/<name>`" gives them. The opener of a work is the session that gave the command `open` that made it. A work for a person is one whose `open` named a person. A leaving is the request with which the computer tells that the person left a session that a person had opened, by ending it at its prompt. A following is the request with which the computer tells that a session goes on in the window of earlier ones after a person cleared these with `/clear`. A sign of a session is what tells the server that the session is there. A command, a heartbeat and a following are signs beside what else they do, and a sign request does nothing but tell how a session is: that it works, asks something or waits for its person, or that its process is gone.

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

What a server does with a work for a person:

- It looks for the person that the text in `for` names in the place that the command goes to, and keeps with the new work, in one act, for whom it is and which session is its opener. By which texts it knows a person is its own decision.
- It refuses the `open` with `unknown-person` when the text names no person that it knows there, and with `ambiguous-person` when it names more than one. A server that knows no persons refuses each `open` with `for` with `unknown-person`. It never writes the work without its person: no session would be told of that work, and after an answer that names no person the computer does not know what the record holds.
- It names the person that the work is for in the answer to that `open`, and in the entry of the work in each list, whichever session asks. So a session of a third person reads that the work is for somebody else. By which of its texts it names the person is its own decision, and the text can differ from the one of the request.
- It gives the opener of the work in its entry in each list too, and gives neither `opener` nor `for` with a work that is for no person.
- It names a person, as the one that a work is for, as that of a holder and as that of an opener, with a text that it takes as `for`. It can refuse such a text later, when it knows that person no longer in the place.
- It refuses a `start` with `for` with 400, as it refuses each request that is not of the form of this spec.
- It treats the work in all else as it treats each other one. The person has no right to the work that another person does not have, and no computer gets it with `POST /holds`.
- It gives the work with `"forYou":true` to each request that comes with the key of a computer of that person, whichever session it names, and also when it names none.
- It gives the opener an entry of `others` with the request, the parts, `progress`, `waits` and `next`, as an entry of `yours` has them, whatever it gives other sessions of that work.
- It gives the opener in `done` the works for a person that are done, and decides for how long. It gives nothing in `done` and no `youOpened` when the request names no session.
- When it keeps no works for a person, it gives none of the fields `opener`, `for`, `forYou`, `youOpened` and `done`.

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
- It makes the later session the opener of each work for a person that one of the earlier ones opened, whoever holds that work and also when it is done.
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

### Requirement: An entry of the list gives the opener of a work for a person

An entry of each list of the answer to `GET /works` can have `opener`, an object with `session`, `computer` and `person` as `holder` has them, which the computer takes for the opener of the work. `null` and a field that is not there say that the server gives no opener.

#### Scenario: The opener in each list

- **WHEN** an entry of `yours`, one of `others`, one of `free` and one of `done` each have `"opener":{"session":"0a1b2c3d","computer":"ada-laptop","person":"Ada Park"}`
- **THEN** the computer reads these three texts as the opener of each of the four works

#### Scenario: An opener of which little is known, and none

- **WHEN** `opener` is `{"session":"0a1b2c3d"}`, `{"session":"0a1b2c3d","computer":null,"person":null,"mood":"good"}`, `null` and not there, each in a case of its own
- **THEN** the computer reads the list each time, with the session alone as the opener in the first two cases and with no opener in the other two

#### Scenario: An opener of another form

- **WHEN** `opener` is `"0a1b2c3d"`, `{}`, `{"session":"0a1b2c3d","computer":7}` or `{"session":"0a1b2c3d","person":7}`, each in a case of its own
- **THEN** the computer has no list

### Requirement: An entry of the list names the person that a work is for

An entry of each list of the answer to `GET /works`, and one of `done`, can have `for`, a text, which the computer takes for the person that the work is for. `null`, an empty text and a field that is not there say that the server names nobody.

#### Scenario: The person in each list

- **WHEN** an entry of `yours`, one of `others`, one of `free` and one of `done` each have `"for":"Ada Park"`
- **THEN** the computer reads `Ada Park` as the person that each of the four works is for

#### Scenario: Nobody is named

- **WHEN** an entry of `free` has `null`, an empty text and no field as `for`, each in a case of its own
- **THEN** the computer reads the list each time, with nobody as the person that the work is for

#### Scenario: A person of another form

- **WHEN** an entry of `free` has `7` as `for`, and in another case `{"person":"Ada Park"}`
- **THEN** the computer has no list

### Requirement: The answer to an `open` for a person names that person

The computer counts an `open` that named a person as done only when the work in the answer has a text as `for` that is not empty. It takes that text for the person that the work is for, also when it is another one than that of the request. In the answer to every other command, one to an `open` that named nobody among them, `for` decides nothing, and the computer does not look at it.

#### Scenario: A person in the answer

- **WHEN** S gives `open` for the person `ada`, and the work in the answer has `"for":"ada"`, and in another case `"for":"Ada Park"`
- **THEN** the computer counts the command as done each time, and reads the text of the answer as the person that the work is for

#### Scenario: No person in the answer

- **WHEN** S gives `open` for the person `Ada Park`, and the answer belongs to it but for `for`, which is `null`, an empty text, `7` or not there, each in a case of its own
- **THEN** the computer counts the command in none of them as done or as refused

#### Scenario: A person in the answer to another command

- **WHEN** S gives `open` without a person, `release` with what comes next, and each other command, and the work in the answer, for the `release` in that to its text, has `"Ada Park"`, `null` and `7` as `for` beside what belongs to the command, each in a case of its own
- **THEN** the computer counts each command as done, and reads no person that the work is for

### Requirement: An entry of the list says that the work is for the person of the computer

An entry of each list can have `forYou`. It is `true` when the work is for the person of the computer of the request. `false`, `null` and a field that is not there say nothing of the kind.

#### Scenario: A work for the person of the computer

- **WHEN** `free` has four works with an opener, with `"forYou":true`, `false`, `null` and without the field, and in another case one with `"forYou":"yes"`
- **THEN** the computer reads the first as a work for its person and the other three as works that nobody holds, and in the other case it has no list

#### Scenario: A work for the person of the computer in each other list

- **WHEN** an entry of `yours`, one of `others` and one of `done` each have `"forYou":true`, and in further cases one of the three has `"forYou":"yes"`
- **THEN** the computer reads each of the three as a work for its person, and in each further case it has no list

### Requirement: An entry of the list says that the session of the request opened the work

An entry of each list can have `youOpened`. It is `true` when the session of the request is the opener of the work. `false`, `null` and a field that is not there say nothing of the kind.

#### Scenario: A work that the session opened

- **WHEN** `others` has four works with an opener, with `"youOpened":true`, `false`, `null` and without the field, and in another case one with `"youOpened":"yes"`
- **THEN** the computer reads the first as a work that the session opened and the other three as works of other sessions, and in the other case it has no list

#### Scenario: A work that the session opened in each other list

- **WHEN** an entry of `yours`, one of `free` and one of `done` each have `"youOpened":true`, and in further cases one of the three has `"youOpened":"yes"`
- **THEN** the computer reads each of the three as a work that the session opened, and in each further case it has no list

### Requirement: The answer to `GET /works` can give the works for a person that are done

The body can have the list `done` beside its three lists. It holds works for a person that are done and whose opener is the session of the request, each with the fields of an entry of `yours`. The computer takes each entry of it for such a work, whatever its `youOpened` says. When the field is not there, is `null` or is empty, there is none.

#### Scenario: Works that are done

- **WHEN** `done` has two works, one with `request`, two `parts`, `what`, `progress`, `waits`, `next`, a branch, `organization` and `"youOpened":true`, and one with a name alone
- **THEN** the computer reads both as works for a person that this session opened and that are done, the first with each of these values

#### Scenario: A work that is done without the mark of the session that opened it

- **WHEN** `done` has a work with `"youOpened":false` and one with `"youOpened":null`
- **THEN** the computer reads both as works for a person that this session opened and that are done

#### Scenario: None that is done

- **WHEN** `done` is not there, is `null` and is `[]`, each in a case of its own and each beside one work in each of the three lists
- **THEN** the computer reads the three works and none that is done

#### Scenario: A list of another form

- **WHEN** `done` is `{}`, and in another case has an entry without a `name`
- **THEN** the computer has no list

## MODIFIED Requirements

### Requirement: The computer writes the record at `/works/<name>`

`<name>` is the name of the work, one or more lower-case letters from `a` to `z`, digits and hyphens, and never of the form of an identifier. `<session>` is the session that gives the command. `<query>` is `?session=<session>` and the organization, and `<place>` the organization alone, both as the requirement "A command says of which organization a work is" gives it. The session and the organization stand in no body.

| Command | Request | Body | What the session asks for |
| --- | --- | --- | --- |
| `start` | `PUT /works/<name><query>` | `{"state":"held","what":"<text>"}`, with `"request":"<text>"` beside it when the session gave a request, and `"parts":["<text>"]` when it gave parts | A new work that it holds |
| `open` | `PUT /works/<name><query>` | The same with `"state":"open"`, and with `"for":"<text>"` beside it when the session named a person | A new work that nobody holds, and with `for` one for that person |
| `claim` | `PUT /works/<name>/holders/<session><place>` | `{}`, or `{"said":"<text>"}` when the session gave the words of a person | To hold a work that nobody holds, and with `said` also one that another session holds |
| `request` | `PATCH /works/<name><query>` | `"request":"<text>"`, `"parts":["<text>"]`, or both, as the session gave them | To write the request of the work that it holds, its list of parts, or both |
| `tick` | `PATCH /works/<name>/parts/<number><query>` | `{"done":true}` | To mark a part of the work that it holds as done |
| `untick` | `PATCH /works/<name>/parts/<number><query>` | `{"done":false}` | To mark a part of the work that it holds as not done |
| `note` with texts | `PATCH /works/<name><query>` | One or more of `progress`, `waits` and `next` | To write how the work that it holds stands |
| `note` with a branch | `POST /works/<name>/branches<query>` | The branch | To add a branch to the work that it holds |
| `release` | `DELETE /works/<name>/holders/<session><place>` | None | To hold the work no longer |
| `release` with what comes next | `PATCH /works/<name><query>`, and then the `DELETE` | `{"next":"<text>"}`, also with an empty text, and then none | To write what comes next, and to hold the work no longer |
| `complete` | `PATCH /works/<name><query>` | `{"state":"done"}` | To end the work that it holds as done |

`parts` holds one text for each part that the session gave, in their order, and is never an empty list. `<number>` is the number of the part, a whole number from 1 to 4294967295. `said` holds the words as the session gave them, and is never empty. `for` holds a text by which the server knows a person, as the session gave it, and is never empty. A body holds nothing that its row does not name.

#### Scenario: Each command

- **WHEN** S gives `start` and `open` with `Move the button to the left`, `claim`, `release` without what comes next and with `Look at the phone`, and `complete`
- **THEN** the server gets at `/hivemind/works/move-the-button?session=f06b9564-ce5c-4a33-83f4-94fa9bf3be6f` a `PUT` with the body `{"state":"held","what":"Move the button to the left"}` and one with `{"state":"open","what":"Move the button to the left"}`, then at `/hivemind/works/move-the-button/holders/f06b9564-ce5c-4a33-83f4-94fa9bf3be6f` without a query a `PUT` with the body `{}` and a `DELETE` without a body, then for the second `release` a `PATCH` at the first path and query with the body `{"next":"Look at the phone"}` and the same `DELETE`, and at last a `PATCH` at the first path and query with the body `{"state":"done"}`

#### Scenario: A note and an empty text

- **WHEN** S gives `note` with the progress `Half of it`, and `release` with an empty text as what comes next
- **THEN** the server gets a `PATCH` with the body `{"progress":"Half of it"}` and one with `{"next":""}`, both at `/hivemind/works/move-the-button?session=f06b9564-ce5c-4a33-83f4-94fa9bf3be6f`, and then the `DELETE` of the `release`

#### Scenario: A new work with its request

- **WHEN** S gives `start` and `open`, each with `Move it` as what the work is and the request `Move it, please`, once without a part and once with the parts `b` and `a`
- **THEN** each body has beside `state` and `what` the field `"request":"Move it, please"`, in the first case no field `parts`, and in the second `"parts":["b","a"]`

#### Scenario: The commands on a request

- **WHEN** S gives `request` with the request `Move it` and the parts `b` and `a`, with the request alone and with the part `b` alone, `tick` with 2 and `untick` with 4294967295
- **THEN** the server gets three `PATCH` at `/hivemind/works/move-the-button`, with the bodies `{"request":"Move it","parts":["b","a"]}`, `{"request":"Move it"}` and `{"parts":["b"]}`, one at `/hivemind/works/move-the-button/parts/2` with `{"done":true}`, and one at `/hivemind/works/move-the-button/parts/4294967295` with `{"done":false}`, each with `session=f06b9564-ce5c-4a33-83f4-94fa9bf3be6f` as its query

#### Scenario: Words of every kind

- **WHEN** S gives `request` with a request and a part that each are a text with a space at its begin and at its end, `"`, `\`, two line feeds, a tab, `é` and an emoji
- **THEN** the body is JSON, and its field `request` and the one entry of `parts` hold exactly that text

#### Scenario: The words of a person

- **WHEN** S gives `claim` with words that a person wrote, which are a text with a space at its begin and at its end, `"`, `\`, two line feeds, a tab, `é`, an emoji and `move-the-button`, and in another case with these words for the organization `Acme`
- **THEN** the server gets one `PUT` at `/hivemind/works/move-the-button/holders/f06b9564-ce5c-4a33-83f4-94fa9bf3be6f` whose body holds only the field `said` with exactly that text, without a query, and in the other case with the query `organization=Acme`

#### Scenario: A work for a person

- **WHEN** S gives `open` with `Push it` as what the work is, for the person ` Ada "A" Park é `, with a space at its begin and at its end, in another case for `Ada` with the request `Push the branch` and the part `Push` and for the organization `Acme`
- **THEN** the server gets a `PUT` with the body `{"state":"open","what":"Push it","for":" Ada \"A\" Park é "}`, and in the other case one with the query `session=f06b9564-ce5c-4a33-83f4-94fa9bf3be6f&organization=Acme` whose body has `"for":"Ada"` beside `state`, `what`, `request` and `parts` and nothing else

### Requirement: The answer to a command gives the work as the record then holds it

When the server did what a request of a command asks, the answer has the status 200 and a body in JSON with the field `work`, an object with these fields. The `DELETE` of a `release` has an answer of its own.

| Field | Value |
| --- | --- |
| `name` | The name of the work |
| `state` | `"held"` after `start`, `claim`, `request`, `tick`, `untick`, each request of a `note` and the text of a `release`, `"open"` after `open`, `"done"` after `complete` |
| `session` | The session of the request, and `null` after `open` |
| `for` | After an `open` that named a person, a text that names the person that the work is for, and with which `open` can name that person |
| `request`, `what`, `progress`, `waits`, `next` | A text. `null`, an empty text and a field that is not there say that the record holds none |
| `parts` | A list of the parts of the request of the work in their order, each an object with the text `text` and with `done`, which is `true` or `false`. A field that is not there is an empty list |
| `branches` | A list of objects with the texts `repository` and `name`, and `pullRequest` as a whole number, as `null` or not there. A field that is not there is an empty list |
| `organization` | The organization of the work: the text of the request when it named one, and else the text with which a command names it. `null` for a work of no organization. Not there when the server keeps no works by organization |

An answer says that the request did what it asks only when its status is 200, its body has this form, and `name`, `state` and `session` have the values that belong to the request, and `organization` too: the text of a request that named one, and `null` or not there for a request with an empty one. For a request without the word it can have each value. The answer to `request`, `tick` and `untick` has to hold also what the requirement "The answer to `request`, `tick` and `untick` holds what the command wrote" asks for, and the one to an `open` that named a person what the requirement "The answer to an `open` for a person names that person" asks for. The computer passes over a field that this spec does not name. A command is done when each of its requests is.

#### Scenario: An answer to each command

- **WHEN** the server answers each command of S but `release` with 200 and `{"work":{"name":"move-the-button","state":"<state>","session":<session>}}`, with the state and the session that belong to the command, and for `request`, `tick` and `untick` with the request and the parts that the command leads to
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

- **WHEN** the answer to `open` has the status 200 and the state `open`, and S as the session
- **THEN** the computer counts the command neither as done nor as refused

#### Scenario: The state of another command

- **WHEN** the server answers `start`, `note`, `request`, `tick`, `untick` and `complete` with the state `open` and no session, the text of a `release` in the same way, `open` with the state `held` and S, and `complete` with the state `held` and S, each with the status 200, the name of the work, and the request and the parts that the command leads to
- **THEN** the computer counts none of them as done or as refused

#### Scenario: One wrong value at each command

- **WHEN** the server answers each of the nine commands, `release` with what comes next and each other one with one request, with 200 and the work as it belongs to that request but for one value: the name `move-the-door`, the state `done` at each but `complete`, or the session `0a1b2c3d-ce5c-4a33-83f4-94fa9bf3be6f`, each in a case of its own
- **THEN** the computer counts none of them as done or as refused

#### Scenario: Values that the record holds

- **WHEN** the work in the answer to `claim` has the texts `a`, `b`, `c` and `d` as `what`, `progress`, `waits` and `next`, and the branch `feat/a` of `engine` with `"pullRequest":12`
- **THEN** the computer counts the command as done, and reads the four texts and the branch with the number 12

#### Scenario: A request and its parts

- **WHEN** the work in the answer to `claim` has `"request":"Move it"` and `"parts":[{"text":"b","done":true},{"text":"a","done":false,"color":"red"}]`, in further cases the request with an empty list and without the field `parts`, and in further ones `null`, an empty text and no field as `request` without `parts`
- **THEN** the computer counts the command as done each time, and reads the request with the part `b`, which is done, and then `a`, which is not, in the next two cases the request without parts, and in the last three no request

#### Scenario: Parts of another form

- **WHEN** the answer to `claim` belongs to 200 but for `7` as `request`, or for `parts` that is `null`, a text, or a list that holds `"a"`, `{"text":"a"}`, `{"done":true}`, `{"text":7,"done":true}` or `{"text":"a","done":"yes"}`, each in a case of its own
- **THEN** the computer counts the command in none of them as done or as refused

#### Scenario: The organization of the request

- **WHEN** the server answers each command but `release` that names `Acme` with the work and `"organization":"Acme"`, each of them with an empty organization with the work and `null` and in another case without the field, and each of them without a word on it with the work and `"Acme"`, `null` and no field, each in a case of its own
- **THEN** the computer counts each command as done

#### Scenario: Another organization than that of the request

- **WHEN** the answer to `start` for `Acme` has the work with `"organization":"Lifts & Sons"`, with `"acme"`, with `null` or without the field, the one to `start` with an empty organization has `"Acme"`, and the one to `start` without a word on it has `7`, each in a case of its own
- **THEN** the computer counts the command in none of them as done or as refused

### Requirement: The server refuses a command with 400, 404 or 409 and a word

When the server does not do what a request of a command asks, the answer has the status 400, 404 or 409 and the body `{"error":{"code":"<word>","message":"<text>"}}`. `code` is one of these words:

| `code` | Status | Answers | Why |
| --- | --- | --- | --- |
| `exists` | 409 | `start`, `open` | A work has this name already. For `start`, one that this session holds is no reason to refuse |
| `held` | 409 | `claim` | Another session holds the work, and the request has no `said`, or the server knows no taking over |
| `no-words` | 409 | `claim` | Another session holds the work, and `said` is white space alone |
| `name-not-said` | 409 | `claim` | Another session holds the work, and its name does not stand in `said`, or only inside a longer name |
| `not-holder` | 409 | `request`, `tick`, `untick`, `note`, `complete`, and the text of a `release` | Another session holds the work |
| `not-held` | 409 | `request`, `tick`, `untick`, `note`, `complete`, and the text of a `release` | No session holds the work |
| `done` | 409 | each but `start`, `open` and the `DELETE` of a `release` | The work is done |
| `missing` | 404 | each but `start` and `open` | No work has this name in the place that the command goes to |
| `bad-request` | 400 | `start`, `open`, `request` | The request or a part is white space alone, a part stands twice, the work would have parts without a request, or `for` is white space alone |
| `no-part` | 404 | `tick`, `untick` | The work has no part with this number |
| `branch-taken` | 409 | `note` with a branch | Another work that is not done has this branch. The field `work` beside `code` gives its name |
| `handed-over` | 409 | `complete`, and the `DELETE` of a `release` | The work was handed over to this session, and its end comes as a step |
| `unknown-organization` | 409 | each | The server has no such organization, or the person does not belong to it. Without an organization in the request it speaks of the default |
| `ambiguous-organization` | 409 | each | The person belongs to more than one organization of this name |
| `unknown-person` | 409 | `open` with `for` | The text names no person that the server knows in the place that the command goes to |
| `ambiguous-person` | 409 | `open` with `for` | The text names more than one person there |
| `held-twice` | 409 | each but `start`, `open` and `claim` | The request named no place, and the session holds a work of this name in more than one |
| `session-of-another-computer` | 409 | each | The record ties the session of the request to another computer |

Beside `ambiguous-organization` and `held-twice` the object `error` can have the field `organizations`, a list of the texts with which a command names each of the organizations, and of `null` for no organization. For `ambiguous-organization` these are the identifiers. Beside `ambiguous-person` it can have the field `persons`, a list of the texts with which `open` names each of these persons. Beside `exists`, `held` and `not-holder` it can have the field `holder`, with the form that the requirement "The answer to `GET /works` gives the works in three groups" gives it. Another word of lower-case letters, digits and hyphens, with at most 50 characters, is a refusal too, whose reason the computer does not know, such as `no-form` with 400 for a request that is not of the form of this spec, and `bad-branch` with 400 for a branch that the record does not take. A word of the table is a refusal also when its row does not name the command, and with each of the three statuses. The word alone decides: when `message`, `holder`, `work`, `organizations` or `persons` is not there or has another form, the answer counts as one without that field, and the computer passes over a field that this spec does not name.

#### Scenario: Each word

- **WHEN** the server refuses each command with each word of its rows, once with a `holder` and once without where the word can have one, with `"work":"move-the-door"` beside `branch-taken`, and with `"organizations":["org-1","org-2"]` beside `ambiguous-organization` and `"organizations":["Acme",null]` beside `held-twice`, and in another case without that field
- **THEN** the computer counts each command as refused

#### Scenario: A word that the spec does not name

- **WHEN** the server answers `start` with 409 and `{"error":{"code":"no-place-for-works","message":"There is no place for works."}}`, and in other cases with 409 and `limit-500`, with 404 and a word of 50 letters, and with 400 and `no-form`
- **THEN** the computer counts the command as refused

#### Scenario: A field of another form beside the word

- **WHEN** the server refuses `claim` with `held` and the `holder` `{}` and `7`, `note` with `branch-taken` and `7` as `work`, `complete` with `held-twice` and `"Acme"` and `[7]` as `organizations`, and `start` with `exists` without `message` and with `7` as `message`, each in a case of its own
- **THEN** the computer counts each command as refused, and reads no holder, no other work and no organization

#### Scenario: A field beside the word that the spec does not name

- **WHEN** the server refuses `start` with `exists`, and the object `error` has `target`, `details` and `innererror` too, in another case the body has `queue` beside `error`
- **THEN** the computer counts the command as refused

#### Scenario: A word of another command

- **WHEN** the server answers `start` with 409 and `held`, and in another case `claim` with 409 and `exists`
- **THEN** the computer counts the command as refused

#### Scenario: A word with the status of another one

- **WHEN** the server answers `claim` with 409 and `missing`, in another case with 404 and `held`, and in a third with 400 and `done`
- **THEN** the computer counts the command as refused, for the reason that the word gives

#### Scenario: The words on a person

- **WHEN** the server refuses `open` for `Ada` with `unknown-person`, and with `ambiguous-person` and `["Ada Park","Ada Lee"]`, no field, `"Ada Park"` and `[7]` as `persons`, each in a case of its own
- **THEN** the computer counts the command as refused each time, reads the two texts in the second case, and reads no person in the three after it

### Requirement: The answer to `GET /works` gives the works in three groups

The answer has the status 200 and a body in JSON with three lists: `yours`, the works that the session of the request holds, `others`, the works that other sessions hold, and `free`, the works that nobody holds.

Each entry is an object with `name`, which is one or more lower-case letters from `a` to `z`, digits and hyphens, and with `request`, `parts`, `what`, `progress`, `waits`, `next`, `branches` and `organization` as in the answer to a command. The text of `organization` is the one with which a command names it: the name, and the identifier when the person belongs to two of that name. The server decides which of the others it gives. An entry of `others` also has the object `holder`:

| Field of `holder` | Value |
| --- | --- |
| `session` | The first eight characters of the name of the session |
| `computer` | A text that a person knows the computer by, `null` or not there |
| `person` | A text that names the person of the session, and with which `open` can name that person as `for`. `null` or not there when the server gives none |
| `state` | A word for how the session is: `alive`, `silent` when its last sign is long ago, `left` when its person left it. `null`, not there, or another word are allowed |
| `workedAt` | When the session last worked, a text in the form of RFC 3339 in UTC, `null` or not there |

An entry of `free` can have `wasYours`. It is `true` when the session of the request held the work, and the last thing that happened to the work is that it was let go of because the person left that session. `false`, `null` and a field that is not there say nothing of the kind.

Beside the three lists the body can have `notRead`, a list of the places whose works the server could not read: for each the text with which a command names the organization, and `null` for the works without one. When the field is not there, is `null` or is empty, every place was read.

The computer takes each text of a holder as it is, and does not look at its length or its form. An answer of another status, of another form or above 1,000,000 bytes gives no list.

#### Scenario: One work in each group

- **WHEN** the answer is `{"yours":[{"name":"move-the-button"}],"others":[{"name":"paint-the-door","holder":{"session":"0a1b2c3d","computer":"ada-laptop","state":"alive","workedAt":"2026-12-29T10:15:00Z"}}],"free":[{"name":"oil-the-lift","next":"Buy oil"}]}`
- **THEN** the computer reads one work in each group

#### Scenario: A work with every value

- **WHEN** an entry of `yours`, one of `others` and one of `free` each have `request`, two `parts` of which one is done, `what`, `progress`, `waits`, `next` and a branch with a pull request
- **THEN** the computer reads each of these values in each of the three

#### Scenario: Works that were let go of

- **WHEN** `free` has four works, with `"wasYours":true`, `false`, `null` and without the field, and in another case one with `"wasYours":"yes"`
- **THEN** the computer reads the four works, the first as one that was let go of when the person left the session and the other three as works that nobody holds, and in the other case it has no list

#### Scenario: Works of several organizations

- **WHEN** each of the three lists has the work `move-the-button` with `"organization":"Acme"`, with `"organization":"org-1"`, with `"organization":null` and without the field, and in another case one of them has `7` as `organization`
- **THEN** the computer reads four works in each list with the organization `Acme`, with `org-1`, with none and with nothing said of it, and in the other case it has no list

#### Scenario: Places that were not read

- **WHEN** `notRead` is `["Acme","org-1",null]`, in other cases is not there, `null` and `[]`, and in others `"Acme"` and `[7]`, each beside three lists with one work in each
- **THEN** the computer reads the three works in the first four cases, with `Acme`, `org-1` and no organization as places that were not read in the first and none in the other three, and has no list in the last two

#### Scenario: Texts of a holder that are of another form, and the largest answer

- **WHEN** `holder` is `{"session":"0a1b2c3d-ce5c","workedAt":"yesterday"}`, and in another case the answer has 1,000,000 bytes
- **THEN** the computer reads the list, in the first case with these two texts

#### Scenario: A holder of which little is known

- **WHEN** `holder` is `{"session":"0a1b2c3d"}`, in another case the other four are `null`, and in a third `state` is `asleep` and a field `mood` stands beside it
- **THEN** the computer reads the list each time

#### Scenario: The person of a holder

- **WHEN** `holder` is `{"session":"0a1b2c3d","person":"Ada Park"}`, and in another case has `7` as `person`
- **THEN** the computer reads the list with `Ada Park` as the person of the holder, and in the other case has no list

#### Scenario: A holder of another form

- **WHEN** `holder` is `{}`, `{"session":7}`, or `{"session":"0a1b2c3d"}` with `7` as `computer`, as `state` or as `workedAt` beside it, each in a case of its own
- **THEN** the computer has no list

#### Scenario: Another form

- **WHEN** the answer has the status 201, 401, 404, 409 or 500 with a body of the form above, or the status 200 and a body that is no JSON, that lacks one of the three lists, in which one of them is `null`, in which an entry has no `name` or the name `  next: Buy oil`, in which an entry of `others` has no `holder`, in which a part of an entry has no `done`, or that has 1,000,001 bytes, each in a case of its own
- **THEN** the computer has no list in any of them
