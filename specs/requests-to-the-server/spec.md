# requests-to-the-server

## Purpose

States what a computer and a server say to each other when the computer takes work, tells how far it is, tells a question at which a session waits, tells how a session is that a person attends, writes and reads the record of works for a session, and reads the newest commit of a branch: the requests of the computer, and the answers that it reads. A person who writes a server reads this spec and needs no other.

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

Each request has the header `Authorization: Bearer <key>`. A `POST`, a `PUT` and a `PATCH` have a body in JSON. The header `Content-Type` is `application/json` with a `POST` and a `PUT`, and `application/merge-patch+json` with a `PATCH`. A `GET` and a `DELETE` have neither a body nor that header. The key stands in no other part of the request.

#### Scenario: The two requests

- **WHEN** the computer takes W and tells a step of it
- **THEN** both requests have the headers `Authorization: Bearer k-3f9a` and `Content-Type: application/json` and a body that is JSON, and `k-3f9a` stands in no other header, not in their paths and not in their bodies

#### Scenario: The requests of a question

- **WHEN** the computer tells a question of W, asks for its answer and tells its end
- **THEN** each of the three requests has the header `Authorization: Bearer k-3f9a`, the `PUT` has the header `Content-Type: application/json` and the `PATCH` the header `Content-Type: application/merge-patch+json`, both have a body that is JSON, the `GET` has neither that header nor a body, and `k-3f9a` stands in no other part of the three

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
| `endsAfterSeconds` | The seconds after which the computer ends the session of the work, as the spec `watching-a-session` says, a whole number from 1 to 18446744073709551615. The field is missing when the session has no such time |

The computer passes over a field that this spec does not name. Of a work that the server gives once more, the time of its session stays the one that came with it first.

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

#### Scenario: The longest and the shortest time of a session

- **WHEN** `endsAfterSeconds` is 18446744073709551615, and in another run 1
- **THEN** the computer starts a session in each run

#### Scenario: A work that is given once more with another time

- **WHEN** a work came with `endsAfterSeconds` 3600, its session lives, and the server gives it once more with 60, and in another run without the field
- **THEN** the record of the work holds the time that it held before

#### Scenario: A time of a session of another form

- **WHEN** `endsAfterSeconds` is `0`, `-1`, `1.5`, `"3600"`, `null` or `18446744073709551616`, each in a run of its own
- **THEN** in each run the computer starts no session, tells no step, and holds no record of a work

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
| Any other, or no answer | The computer sends the same step again: before its next heartbeat for that work, when the session tells a further step or ends, or at its next run, whichever comes first. When another process of `hivemind` is at work at the time of that heartbeat, such as one that tells a step of another work, the heartbeat goes first, unless `session-started` waits, and the step follows as soon as that process is done, if it still waits |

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

- **WHEN** the server answers `pull-request-opened` with P with 500 once, the session tells nothing more and lives on, no step of another work waits, and nobody runs a command
- **THEN** the server gets the same body a second time within 75 seconds, and no third time

#### Scenario: The server fails, and a step of another work is told at the next heartbeat

- **WHEN** the server answers `pull-request-opened` with P with 500 once, the session tells nothing more and lives on, and the next heartbeat of W is due while the server holds its answer to a step of a second work back for 9 seconds
- **THEN** the server gets that heartbeat before that answer, the same body a second time within 2 seconds after that answer, and no third time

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

### Requirement: `Retry-After` of a work or of a step holds back the open sessions alone

`hivemind work take`, the commands with which a session tells a step and the watcher send their requests when they are due, whatever `Retry-After` said before.

#### Scenario: A run, a command and the watcher

- **WHEN** a session is open, the server gives each answer the header `Retry-After: 3600`, a round got no work, and `hivemind work take` runs, then `hivemind work link` and `hivemind work complete` for the work that it took, then `hivemind work take` again, and `hivemind work fail` for the second work, whose step the server answers with 500 once
- **THEN** each of them sends its request at once, the heartbeats of both sessions arrive about once a minute, and the watcher of the second tells `work-failed` again within 75 seconds

### Requirement: The computer tells a question with `PUT /works/<identifier>/questions/<question>`

`<question>` is the identifier of the question, a UUID in lower case with its four hyphens that the computer made for it. The body is one of these two:

| Body | When |
| --- | --- |
| `{}` | The computer tells that its session waits, and takes no answer |
| `{"tool":"<tool>","input":"<input>","cut":<cut>}` | The computer tells what is asked as well, and takes an answer |

`tool` is the name of the tool, `input` the input of the call as JSON, written as a text, and `cut` is `true` when a part of the input is left out and `false` otherwise. The three come together or not at all. The request holds nothing else of the computer or of the session.

#### Scenario: A question with what it asks

- **WHEN** a session of W, whose id is `7c5dcf5d` and whose folder is `/srv/projects`, waits at the question
- **THEN** the server gets one `PUT` at `/hivemind/works/0b7c1f0e-5d0a-4c39-9a55-2f6f1c0a7e11/questions/<Q>`, where Q is a UUID in lower case with four hyphens, whose body has the three keys `tool` with `Bash`, `input` with a text that is `{"command":"uname -s"}` when it is read as JSON, and `cut` with `false`, and no other key, and neither the path, the body nor a header holds `7c5dcf5d`, `/srv/projects`, the number of the process of the session, the name of the person's account on the computer or the name of the computer

#### Scenario: A question alone

- **WHEN** `answers` is `false`, and a session of W waits at the question
- **THEN** the server gets one `PUT` at the path with a UUID as `<question>`, the body is `{}`, and neither the path nor a header holds what the scenario before names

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
- **THEN** the server gets the name and the input in the first case, and in the others the body `{}`, and no `GET`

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
- **THEN** the server gets the question once, no `GET` for it, and its end with the answer `null`

#### Scenario: The server fails

- **WHEN** the server answers the question with 500, 401, 302 and not at all, one after the other, and then with 204
- **THEN** it gets the same body at the same path five times and no sixth time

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
- **THEN** the call is neither allowed nor denied, and the server gets no further `GET` for it and its end with the answer `null`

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

### Requirement: The computer tells the end of a question with `PATCH /works/<identifier>/questions/<question>`

The body has two keys, which are always there: `state` with `ended`, and `answer`. `answer` says what `hivemind` handed to the session: `"allow"`, `"deny"`, or `null` when it handed over nothing. `null` says nothing of why the question ended: the computer cannot tell a no at the terminal from the end of the session.

#### Scenario: An answer of the web

- **WHEN** the web allowed the call, and in another case denied it
- **THEN** the server gets one `PATCH` at `/hivemind/works/0b7c1f0e-5d0a-4c39-9a55-2f6f1c0a7e11/questions/<Q>` with the body `{"state":"ended","answer":"allow"}`, and in the other case `{"state":"ended","answer":"deny"}`

#### Scenario: An answer at the terminal

- **WHEN** somebody answers yes at the terminal while the question is open, and in another case no
- **THEN** the server gets the body `{"state":"ended","answer":null}` each time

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
- **THEN** the server gets the end with the answer `null`, and neither the question nor a `GET` after it

#### Scenario: The question was taken

- **WHEN** the server took the question and got a `GET` for it, somebody answers no at the terminal, and the session lives on for 15 seconds after the end arrived
- **THEN** the server gets neither the question nor a `GET` after the end

### Requirement: `null` takes back an end that said `deny`

When the computer told an end with the answer `deny` and then a call ran that counts for that question by the spec `questions-of-a-session`, such as because somebody had answered yes at the terminal before, it tells a second end with the answer `null`. It tells no third one, and none that says `allow` or `deny` after one that said `null`.

#### Scenario: A yes at the terminal and then a no on the web

- **WHEN** somebody answers yes at the terminal, the web denies the call while the command runs, the server gets the end with the answer `deny`, and then the command ends
- **THEN** the server gets the end of the same question with the answer `null`, and no third end

#### Scenario: The first end was not taken

- **WHEN** the server gives no answer to the end with the answer `deny`, the command ends that ran all the same, and the server answers again
- **THEN** the server gets the end with the answer `null`, and none with `deny` or `allow` after it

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

### Requirement: A command says of which organization a work is

The query of each request of a command has `organization=<text>` when the session said of which organization the work is, with the text that the session gave, and `organization=` with nothing behind it when the session said that it is of none. The text is the name of the organization or the identifier that the server has for it. When the session said nothing of it, the query has no such word. The word stands behind `session`, and a request that would have neither has no query.

#### Scenario: An organization, none, and nothing said

- **WHEN** S gives each of the nine commands for the organization `Lifts & Sons`, for the one with the identifier `org-1`, for no organization, and without a word on it, `note` with a branch and a progress and `release` with what comes next
- **THEN** the query of each request is, behind `session=f06b9564-ce5c-4a33-83f4-94fa9bf3be6f&` where the path does not hold S, `organization=Lifts%20%26%20Sons`, `organization=org-1` and `organization=`, and in the last case `session=f06b9564-ce5c-4a33-83f4-94fa9bf3be6f` alone or no query, and no body holds `organization` or `session`

### Requirement: A note holds the values that the session gave

The requests of `note` hold a field for each value that the session gave, and no field for another one. The request with the texts has these:

| Field | Value |
| --- | --- |
| `progress` | How far the work is, a text |
| `waits` | What the work waits for, a text |
| `next` | What comes next, a text |

An empty text is a value that the session gave. The request with the branch has the texts `repository` and `name`, and the whole number `pullRequest` when the session gave one.

#### Scenario: A note with every field

- **WHEN** S notes the progress `The button moved`, that the work waits for `a review`, `Look at the phone` as what comes next, and the branch `feat/move:it` of the repository `engine` with the pull request 12
- **THEN** the server gets a `POST` at `/hivemind/works/move-the-button/branches?session=f06b9564-ce5c-4a33-83f4-94fa9bf3be6f` with the body `{"repository":"engine","name":"feat/move:it","pullRequest":12}`, and then a `PATCH` at `/hivemind/works/move-the-button?session=f06b9564-ce5c-4a33-83f4-94fa9bf3be6f` with `{"progress":"The button moved","waits":"a review","next":"Look at the phone"}`

#### Scenario: A note with one field

- **WHEN** S notes an empty text as what the work waits for, in another case the progress alone, and in a third the branch `feat/move` of `engine` without a pull request
- **THEN** the server gets one request each time, whose body holds only `"waits":""`, in the second case only `progress`, and in the third only `"repository":"engine"` and `"name":"feat/move"`

#### Scenario: Texts of every kind

- **WHEN** S notes as its progress a text with `"`, `\`, a line feed, a tab and `é`
- **THEN** the body is JSON, and its field `progress` holds exactly that text

### Requirement: A request on the record names the session and nothing else of the computer

A request that writes or reads the record holds the session and what the session gave with the command, and beside the key nothing else of the computer or of the session: not the name of the computer, not the folder of the session, not its process.

#### Scenario: What the server learns

- **WHEN** S gives each of the nine commands from the folder `/Users/ada/engine`, with `s3cret` on the standard input, and asks for the works
- **THEN** no path, header or body of a request holds `/Users/ada`, `s3cret`, the name of the computer, the number of the process of the session, the name of the person's account on the computer or that of its operating system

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

### Requirement: Any other answer leaves open what the record holds

After an answer to a request of a command that says neither that it did what it asks nor that it was refused, and after none, the computer does not know whether the record was written. It counts the request neither as done nor as refused.

#### Scenario: Another status

- **WHEN** the server answers `start` with 201, 204, 302, 400, 401, 404 and 500, each in a case of its own and each with the body that belongs to 200, and with 200, 401, 403, 413, 500 and 503 and `{"error":{"code":"exists","message":"The work is there."}}`
- **THEN** the computer counts the command in none of them as done or as refused

#### Scenario: A body of another form

- **WHEN** the answer to `claim` has the status 200 and a body that is empty, that is no JSON, that has no `work`, in which `work` lacks `name`, `state` or `session`, in which `what`, `progress`, `waits` or `next` is `7`, or in which `branches` holds `{"repository":"engine"}`, and in further cases the status 400, 404 and 409 and a body that is empty, that is `<html>`, that is `{"refused":"held"}`, in which `error` is `"held"`, or in which `code` is not there, is empty, is `Held`, is `held now` or has 51 letters, each in a case of its own
- **THEN** the computer counts the command in none of them as done or as refused

#### Scenario: A body that is too large

- **WHEN** the answer to `claim` belongs to 200 and has 1,000,000 bytes, and in another case 1,000,001 bytes
- **THEN** the computer counts the command in the first case as done, and in the second neither as done nor as refused

### Requirement: The computer sends a command once

The computer sends each request of a command once. Whatever the answer is, and also without one, it sends the request no second time, neither at once nor later.

#### Scenario: No answer

- **WHEN** the server gets `start` and closes the connection, in another case sends nothing, and in a third answers with 500, and then the session gives another command, `hivemind work take` runs, and 75 seconds pass
- **THEN** the server got `start` once each time

#### Scenario: No answer to the second request

- **WHEN** S gives `release` with what comes next, the server does what the `PATCH` asks and closes the connection at the `DELETE`, in another case answers it with 500, and then 75 seconds pass
- **THEN** the server got the `PATCH` once and the `DELETE` once

### Requirement: The rules on a request hold for the record

The rules of this spec on the address, the proxy, the key, redirects, the 10 seconds and the certificate hold for each request of a command, for `GET /works`, for a leaving and for a following. Each of the two requests of a command has 10 seconds of its own. An answer of each has arrived when it is whole. The `GET /works` that the hook of the spec `telling-a-session-its-works` sends, a leaving, and a following have 5 seconds in the place of the 10, which begin at the same moment. A `GET /works` that the hook sends after a following has what is left of the 5 seconds of that one.

#### Scenario: An answer that does not come

- **WHEN** S gives `start`, and in another case asks for the works, and the server sends nothing, in another case the status 200, the header `Content-Length: 100` and no body, and in a third one byte of the body in each second
- **THEN** the computer gives the request up between 9.9 and 12 seconds after it began it, and has no answer

#### Scenario: An answer to the second request that does not come

- **WHEN** S notes a branch and a progress, and the server does what the `POST` asks 8 seconds after it came and sends nothing after the `PATCH`
- **THEN** the computer gives the `PATCH` up between 9.9 and 12 seconds after it began it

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
- **THEN** the leaving arrives at `/sessions/f06b9564-ce5c-4a33-83f4-94fa9bf3be6f`, and in the other case at `/hivemind/sessions/f06b9564-ce5c-4a33-83f4-94fa9bf3be6f`

#### Scenario: An answer to a following that does not come

- **WHEN** R follows S, and the server sends nothing, in another case the status 200, the header `Content-Length: 100` and no body, in a third one byte of the body in each second, and in a fourth the connection is never taken
- **THEN** the computer gives the request up between 4.9 and 7 seconds after it began it, has no answer, sends the request no second time, and sends no `GET /works`

#### Scenario: What a following leaves of the 5 seconds

- **WHEN** R follows S, and the server answers the following with 500 after 3 seconds and sends nothing after the `GET /works`
- **THEN** the computer gives the `GET /works` up between 4.9 and 7 seconds after it began the following

#### Scenario: A following on the way to the server

- **WHEN** R follows S while `ALL_PROXY` names a second server, in another case while the server answers with 307 and the address of a second server, and in a third while it shows a certificate that the system does not trust
- **THEN** the second server gets nothing, in the first two cases the server gets one following, and in the third no request

#### Scenario: A following at two addresses of the server

- **WHEN** the address is `https://work.example`, and in another case `https://work.example/hivemind/`, and R follows S
- **THEN** the following arrives at `/sessions/1c9d2e7a-40b8-4f5e-9a61-7d3b0c2f8e15`, and in the other case at `/hivemind/sessions/1c9d2e7a-40b8-4f5e-9a61-7d3b0c2f8e15`

#### Scenario: The key

- **WHEN** S gives each of the nine commands
- **THEN** each request has the header `Authorization: Bearer k-3f9a`, each `PUT` has the header `Content-Type: application/json` and each `PATCH` the header `Content-Type: application/merge-patch+json`, the `DELETE` has neither that header nor a body, and `k-3f9a` stands in no other part of any

#### Scenario: A proxy, a redirect and a certificate

- **WHEN** `ALL_PROXY` names a second server, in another case the server answers with 307 and the address of a second server, and in a third it shows a certificate that the system does not trust, and S gives `start`, `complete` and `release` and asks for the works
- **THEN** the second server gets nothing, and in the third case the server gets no request

#### Scenario: Two addresses of the server

- **WHEN** the address is `https://work.example`, and in another case `https://work.example/hivemind/`, and S gives `start` and asks for the works
- **THEN** the requests arrive at `/works/move-the-button` and `/works`, and in the other case at `/hivemind/works/move-the-button` and `/hivemind/works`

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

### Requirement: The answer to `request`, `tick` and `untick` holds what the command wrote

The computer counts `request` as done only when the work in the answer has as `request` the text that the command sent, and as the texts of its `parts` those that the command sent, in their order. What the command did not send is not compared, and neither is whether a part is done. It counts `tick` as done only when the part with the number of the command is in the answer and is done, and `untick` only when that part is in the answer and is not done. In the answer to each other command the request of the work and its parts decide nothing.

#### Scenario: A request that was written

- **WHEN** S gives `request` with the request `Move it` and the parts `a` and `b`, and the answer has both with `a` done, in another case S gives the request alone and the answer has it with the part `c`, and in a third S gives the part `a` alone and the answer has it and the request `Move it`
- **THEN** the computer counts the command as done each time

#### Scenario: Another request or other parts

- **WHEN** S gives `request` with the request `Move it` and the parts `a` and `b`, and the answer has the request `Move it.`, no request, the parts `b` and `a`, the part `a` alone, the parts `a`, `b` and `c`, or no parts, each in a case of its own and each with the other value as it was sent
- **THEN** the computer counts the command in none of them as done or as refused

#### Scenario: A part that was marked

- **WHEN** S gives `tick` with 2 and the answer has two parts of which the second alone is done, and in another case `untick` with 2 and the answer has two parts of which the first alone is done
- **THEN** the computer counts the command as done each time

#### Scenario: A mark that is not there

- **WHEN** S gives `tick` with 2 and the answer has two parts of which the first alone is done, `untick` with 2 and the answer has two parts of which the second alone is done, and each of the two with 3 and the answer has two parts, both done for `tick` and both not done for `untick`, and with 1 and the answer has no parts
- **THEN** the computer counts the command in none of them as done or as refused

#### Scenario: Another request after another command

- **WHEN** S gives `start` and `open` with the request `Move it` and the part `a`, and the answer has the request `Push it` and the part `b`, in another case neither, and `claim`, `note`, `complete` and the text of a `release` are answered with a request and parts that are not done
- **THEN** the computer counts each of these requests as done

### Requirement: The computer tells a leaving with `PATCH /sessions/<session>` and the state `left`

`<session>` is the session that the person left, or one that was cleared before it in the same window and whose works did not pass on. Each is told with a request of its own. The body is `{"state":"left"}`. The request has the headers of a `PATCH`, and holds beside the session and the key nothing of the computer or of the session: no reason, no folder, no process and no name of a work.

#### Scenario: A person leaves

- **WHEN** a person leaves S, which runs in the folder `/Users/ada/engine` and holds `move-the-button`
- **THEN** the server gets one `PATCH` at `/hivemind/sessions/f06b9564-ce5c-4a33-83f4-94fa9bf3be6f` with the body `{"state":"left"}` and the headers `Authorization: Bearer k-3f9a` and `Content-Type: application/merge-patch+json`, and `k-3f9a` in no other part of it, and `/Users/ada`, `move-the-button`, `prompt_input_exit`, the name of the computer, the number of the process of the session and the name of the person's account in none

#### Scenario: A person leaves after a `/clear` that passed nothing on

- **WHEN** S is cleared, R begins after it while the server answers the following with 500, and the person leaves R
- **THEN** the server gets a `PATCH` at `/hivemind/sessions/1c9d2e7a-40b8-4f5e-9a61-7d3b0c2f8e15` and then one at `/hivemind/sessions/f06b9564-ce5c-4a33-83f4-94fa9bf3be6f`, and the two are the same in everything but the session in the path

### Requirement: The status of the answer says whether the server took a leaving

A status from 200 to 299 says that the server took the leaving, and that the session holds no work any more. 404 says that the server knows no leavings. Any other status, and no answer, leave open whether the works are still held. The computer does not read the body.

#### Scenario: Each status

- **WHEN** the server answers the leaving of S with 200 and a body that is no JSON, with 204, 404, 307, 400, 401, 409, 500 and 503, and in a further case closes the connection, each in a case of its own
- **THEN** the computer counts the leaving as taken after 200 and 204, takes the server for one that knows no leavings after 404, and in every other case counts it as neither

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

### Requirement: The computer tells a following with `PATCH /sessions/<session>` and the earlier sessions

`<session>` is the later session. The body is an object with the one field `earlier`, a list of 1 to 50 whole names of sessions, each once and none of them the later one. Their order says nothing. The request has the headers of a `PATCH`, and holds beside these names and the key nothing of the computer or of the sessions: no reason, no folder, no process and no name of a work.

#### Scenario: One session was cleared

- **WHEN** S runs in the folder `/Users/ada/engine`, holds `move-the-button` and is cleared, and R begins after it
- **THEN** the server gets one `PATCH` at `/hivemind/sessions/1c9d2e7a-40b8-4f5e-9a61-7d3b0c2f8e15` with the body `{"earlier":["f06b9564-ce5c-4a33-83f4-94fa9bf3be6f"]}` and the headers `Authorization: Bearer k-3f9a` and `Content-Type: application/merge-patch+json`, and `k-3f9a` in no other part of it, and `/Users/ada`, `move-the-button`, `clear`, the name of the computer, the number of the process of the session and the name of the person's account in none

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

### Requirement: The computer tells how a session is with `PATCH /sessions/<session>` and a state

`<session>` is the id of the session. The body is an object in JSON with the one field `state`, which is `working`, `asking`, `idle` or `gone`, or `unknown` when the computer knows that the session lives and not what it does. The request has the headers of a `PATCH`.

#### Scenario: A session begins and works

- **WHEN** S has a companion, the list names it with `idle`, later with `busy`, then with `waiting` and then with a word that the computer does not know, and its process then ends
- **THEN** the server gets five requests `PATCH` at `/hivemind/sessions/f06b9564-ce5c-4a33-83f4-94fa9bf3be6f`, with the bodies `{"state":"idle"}`, `{"state":"working"}`, `{"state":"asking"}`, `{"state":"unknown"}` and `{"state":"gone"}` in this order, each with the headers `Authorization: Bearer k-3f9a` and `Content-Type: application/merge-patch+json`, and `k-3f9a` in no other part of any

### Requirement: The computer reads the status of the answer to a sign request alone

A status from 200 to 299 says that the server took the request. Any other status, and no answer, say that it did not. The computer reads neither the body nor the headers, and sends the same request no second time.

#### Scenario: Each status

- **WHEN** the server answers a sign request of S with 200 and a body that is no JSON, with 204 and `{"state":"gone","stop":true}`, with 302, 400, 401, 403, 404, 409, 429, 500 and 503, and in a further case closes the connection, each in a case of its own, and the state of S does not change
- **THEN** the server gets the next one between 300 and 317 seconds later after 200 and 204, and between 60 and 77 seconds later in every other case, and the companion is still there

#### Scenario: A pause that is named to a sign request

- **WHEN** `take` is `true`, the companion of S ended a round, and in the pause after it the server answers a sign request with 503 and `Retry-After: 600`
- **THEN** the next request of a round arrives between 30 and 43 seconds after the end of the last one, and the next sign request between 60 and 77 seconds after the first

### Requirement: The rules on a request hold for a sign request

The rules of this spec on the address, the proxy, the key, redirects, the 10 seconds and the certificate hold for a sign request. Its answer has arrived when its status and its headers are there.

#### Scenario: A sign request on the way to the server

- **WHEN** a sign of S is due while `ALL_PROXY` names a second server, in another case while the server answers with 307 and the address of a second server, and in a third while it shows a certificate that the system does not trust
- **THEN** the second server gets nothing, in the first two cases the server gets one sign request in the first 50 seconds, and in the third none

#### Scenario: An answer that does not come

- **WHEN** the server gets a sign request of S and sends nothing, in another case the connection is never taken, and in a third the address of the server is `https://work.example/hivemind/` and it answers with 200, `Content-Length: 100` and no body
- **THEN** the computer gives the request up between 9.9 and 12 seconds after it began it in the first two cases, and in the third counts it as taken, and it came at `/hivemind/sessions/f06b9564-ce5c-4a33-83f4-94fa9bf3be6f`

### Requirement: The text of an organization is percent-encoded in the query

Each byte of the UTF-8 of the text that is neither an ASCII letter, an ASCII digit nor one of `-`, `.`, `_` and `~` stands in the query as `%` and two hexadecimal digits in upper case. So a space is `%20` and a plus sign `%2B`.

#### Scenario: Characters that a query would read otherwise

- **WHEN** S gives `claim` for the organization `a+b=c&d?e#f/g%20h é`, and in another case for `Az09-._~`
- **THEN** the query is `organization=a%2Bb%3Dc%26d%3Fe%23f%2Fg%2520h%20%C3%A9`, and in the other case `organization=Az09-._~`

#### Scenario: Characters that some encoders leave as they are

- **WHEN** S gives `claim` for the organization `!'()*:;@,$`
- **THEN** the query is `organization=%21%27%28%29%2A%3A%3B%40%2C%24`

### Requirement: A note with a branch and a text is two requests, the branch first

When a session gives `note` a branch and one or more of `progress`, `waits` and `next`, the computer sends the request with the branch, and then the one with the texts. It sends the second only after an answer that says that the first did what it asks, and goes for each of the two by the answer to that one.

#### Scenario: The server does both

- **WHEN** S notes the progress `The button moved` and the branch `feat/move` of `engine`, and the server does what each request asks
- **THEN** the server gets the `POST` with the branch, and after its answer the `PATCH` with the progress, and the computer counts the command as done

#### Scenario: A branch beside another text

- **WHEN** S notes the branch `feat/move` of `engine` and that the work waits for `a review`, in another case that branch and `Look at the phone` as what comes next
- **THEN** the server gets the `POST` with the branch, and after its answer a `PATCH` whose body holds only `waits`, in the other case only `next`

#### Scenario: The branch is not written

- **WHEN** S notes a progress and a branch, and the server refuses the `POST` with `branch-taken`, in further cases with `bad-branch` and 400, answers it with 500 or with 200 and the work with the name `move-the-door`, or closes the connection
- **THEN** the server gets no `PATCH`, and the computer counts the command as refused in the first two cases, and in the others neither as done nor as refused

#### Scenario: The texts are not written

- **WHEN** S notes a progress and a branch, the server does what the `POST` asks, and it refuses the `PATCH` with `not-holder`, in another case answers it with 500
- **THEN** the computer counts the branch as written, and the texts as refused, and in the other case neither as written nor as refused

### Requirement: A release with what comes next is two requests, the text first

When a session gives `release` what comes next, the computer sends the request that writes the text, and then the one that takes the session from the holders of the work. It sends the second only after an answer that says that the first did what it asks, and goes for each of the two by the answer to that one.

#### Scenario: The server does both

- **WHEN** S gives `release` with `Look at the phone`, in another case with an empty text, and the server does what each request asks
- **THEN** the server gets the `PATCH` with that text as `next`, and after its answer the `DELETE`, and the computer counts the command as done

#### Scenario: The text is not written

- **WHEN** S gives `release` with a text, and the server refuses the `PATCH` with `not-holder`, in further cases with `not-held`, answers it with 500 or with 200 and the work with the name `move-the-door`, or closes the connection
- **THEN** the server gets no `DELETE`, and the computer counts the command as refused in the first two cases, and in the others neither as done nor as refused

#### Scenario: The work is not given back

- **WHEN** S gives `release` with a text, the server does what the `PATCH` asks, and it refuses the `DELETE` with `handed-over`, in another case answers it with 500
- **THEN** the computer counts the text as written, and the giving back as refused, and in the other case neither as done nor as refused

### Requirement: The answer to the `DELETE` of a release is the status 204

204 says that the session does not hold the work. It does not say whether the session held it before, or whether another one holds it now. The computer reads nothing else of that answer.

#### Scenario: The status 204

- **WHEN** the server answers `release` of S with 204, and in another case with 204 and the header `X-Work: held`
- **THEN** the computer counts the command as done

#### Scenario: Another status that is no refusal

- **WHEN** the server answers `release` of S with 200 and the work with the state `open` and no session, in further cases with 200 and no body, and with 202
- **THEN** the computer counts the command in none of them as done or as refused

### Requirement: The code `no-record` says that the server keeps no record of works

When the server answers `GET /works` with 404 and the code `no-record`, the computer reads that the server keeps no record of works, at the start of a session and for `hivemind work list`, and says so in place of the status. It reads it from no other status and from no other code, and prints nothing of `message`.

#### Scenario: The code

- **WHEN** the server answers `GET /works` with 404 and `{"error":{"code":"no-record","message":"This server keeps no works."}}`, and in another case with 404 and `{"error":{"code":"no-record"}}`, and the hook runs for S, and `hivemind work list` runs
- **THEN** the notice, the reminder and the standard error of the command say that the server keeps no record of works, and none of them holds `404` or `This server keeps no works`

#### Scenario: Another answer

- **WHEN** the server answers `GET /works` with 404 and `{"error":{"code":"missing"}}`, in other cases with 404 and `{"error":"no-record"}`, with 404 and `no-record`, and with 307, 403, 409 and 500 and `{"error":{"code":"no-record"}}`, and the hook runs for S, and `hivemind work list` runs
- **THEN** the person is told after 404 and 307 that no record of works stands at the address, and nothing after the other three, and the standard error of the command names the status in each case and does not say that the server keeps no record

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

### Requirement: The computer reads a branch with `GET /repositories/<owner>/<repository>/branches/<branch>`

The request has no query. In the name of the branch each byte of its UTF-8 is percent-encoded that is no letter of ASCII, no digit and none of `-`, `.`, `_` and `~`. The names of the owner and of the repository hold nothing to encode.

#### Scenario: A branch

- **WHEN** `hivemind branch show ada/engine develop` runs, and in another case `hivemind branch show Ada-1/engine_2.js 'release/1 ü%?#'`
- **THEN** the server gets one `GET` at `/hivemind/repositories/ada/engine/branches/develop`, and in the other case at `/hivemind/repositories/Ada-1/engine_2.js/branches/release%2F1%20%C3%BC%25%3F%23`, each with the header `Authorization: Bearer k-3f9a`, without a query, without a body and without the header `Content-Type`, and `k-3f9a` stands in no other part of it

### Requirement: The rules on a request hold for the `GET` of a branch

What this spec says of the proxy of the environment, of a redirect, of the certificate and of the 10 seconds holds for the `GET` of a branch. Its answer has arrived when it is whole. The computer sends the request once.

#### Scenario: A redirect and a proxy

- **WHEN** the server answers the request with 302 and the address of a second server, and in another case `ALL_PROXY` names that second server
- **THEN** the second server gets no request in either case, and the command ends with 1 in the first and prints the commit in the second

#### Scenario: A certificate that the system does not trust

- **WHEN** the server shows a certificate that the test made and that the system does not trust
- **THEN** the server gets no request, and the command ends with 1

#### Scenario: A body that does not end

- **WHEN** the server answers with 200 and its headers and then sends one byte of the body in each second
- **THEN** the command ends with 1 between 9.9 and 12 seconds after it began, and the server got one request

### Requirement: The answer to the `GET` of a branch gives its newest commit

The answer has the status 200 and an object in JSON with `commit`, 40 or 64 hexadecimal digits in lower case. The computer passes over each other key. The status 404 says that the server knows no commit of the branch. An answer with another status, one of more than 1,000,000 bytes, one that is no JSON, and one whose `commit` is missing or has another form gives no commit.

#### Scenario: An answer with more than the commit

- **WHEN** the server answers with 200 and an object that holds a commit of 40 digits and `mergedAt`, and in another case one of 64 digits alone
- **THEN** the computer reads the commit in both cases

#### Scenario: Answers that give no commit

- **WHEN** the server answers with 200 and `{}`, with a `commit` that is `null`, that has 39 digits, 41, 63 and 65, that is 40 letters `g`, that has 40 digits in upper case and that is `--upload-pack=x`, with a list, with a text that is no JSON and with a commit in an object of 1,000,001 bytes, and with 201, 404 and 500 and a commit that fits
- **THEN** the computer reads no commit in any case

### Requirement: An `append` is a `GET /works` and then the requests of a `claim`, a `request` and a `release`

A session can have the computer append parts to a work. That is no command of its own at the server. The computer sends these requests, each after the answer to the one before:

| Request | When it is sent |
| --- | --- |
| `GET /works` of the session | First |
| The `PUT` of a `claim` without `said` | After a list that tells whether the session holds the work, as the spec `holding-work` says, also when it does. The answer gives the parts of the work whole, which an entry of a list does not have to |
| The `PATCH` of a `request` with `parts` alone | After a claim that did what it asks, when there is a part to write. `parts` holds the text of each part in the answer to the claim, in their order and as it stands there, and the new ones behind them |
| The `DELETE` of a `release` | Only when the list did not give the work as one of `yours`. After the answer to the `PATCH`, whatever that answer is and also without one, and after the claim when there is no part to write |

The rules on a request of a command hold for each of them, and each has 10 seconds of its own.

#### Scenario: A work that nobody holds

- **WHEN** S appends `Oil it` to `move-the-button`, the list gives that work as `free`, and the answer to the claim has the parts `Left`, which is not done, and `Right`, which is done
- **THEN** the server gets a `GET` at `/hivemind/works?session=f06b9564-ce5c-4a33-83f4-94fa9bf3be6f`, a `PUT` at `/hivemind/works/move-the-button/holders/f06b9564-ce5c-4a33-83f4-94fa9bf3be6f` with the body `{}`, a `PATCH` at `/hivemind/works/move-the-button?session=f06b9564-ce5c-4a33-83f4-94fa9bf3be6f` with the body `{"parts":["Left","Right","Oil it"]}`, and a `DELETE` at the path of the `PUT` without a body, in this order and nothing else

#### Scenario: A work that the session holds

- **WHEN** the list gives the work as one of `yours`, and S appends `Oil it`
- **THEN** the server gets the `GET`, the `PUT` and the `PATCH`, and no `DELETE`

#### Scenario: No part to write

- **WHEN** S appends `Left` to a work that has the part `Left`, once while nobody holds it and once while S holds it
- **THEN** the server gets the `GET`, the `PUT` and the `DELETE`, and in the other case the `GET` and the `PUT`

#### Scenario: Texts of every kind

- **WHEN** the answer to the claim has a part that is a text with a space at its begin and at its end, `"`, `\`, two line feeds, a tab, `é` and an emoji, and S appends another such text
- **THEN** the body of the `PATCH` is JSON, and `parts` holds exactly these two texts

#### Scenario: A text that the list shortens

- **WHEN** the list gives the work with the part `Le…`, once as `free` and once as one of `yours`, and the answer to the claim has the part `Left`
- **THEN** the `PATCH` has `Left` and not `Le…`

#### Scenario: A list or a claim that did not do what it asks

- **WHEN** the server answers the `GET` with 500, in another case closes the connection there, and in further cases gives a list without the work and refuses the `PUT` with `held`, answers it with 500, or closes the connection there
- **THEN** the server gets the `GET` alone in the first two cases, and in the others the `GET` and the `PUT` alone

#### Scenario: A list that does not tell whether the session holds the work

- **WHEN** the list has `["Acme"]` as `notRead` and gives no work, and S appends without a word on an organization
- **THEN** the server gets the `GET` alone

#### Scenario: Silence at each request

- **WHEN** the server sends nothing after the `GET`, in another case after the `PUT`, and in a third after the `PATCH` and after the `DELETE`
- **THEN** the computer gives up each of these 10 seconds after it was sent, the server gets the `GET` alone, in the other cases the `GET` and the `PUT` alone and the four requests, each once

#### Scenario: The key and another address

- **WHEN** S appends `Oil it` to a work that nobody holds, and in another case the server answers the `PUT` with 307 and the address of another server as `Location`
- **THEN** each request has the header `Authorization` with `Bearer`, a space and the key, and in the other case the server gets the `GET` and the `PUT` alone, and the other server nothing

#### Scenario: Parts that were not written

- **WHEN** nobody held the work, and the server refuses the `PATCH` with `bad-request`, in further cases answers it with 500, closes the connection there or sends nothing for 10 seconds
- **THEN** the server gets the `DELETE` after it each time, and each request once

#### Scenario: An organization

- **WHEN** S appends to a work that nobody holds, for the organization `Lifts & Sons`, for no organization, and without a word on it
- **THEN** the query of the `PUT`, the `PATCH` and the `DELETE` has `organization=Lifts%20%26%20Sons`, `organization=`, and no word on an organization, and that of the `GET` has none in any case

#### Scenario: A work that the session holds in an organization

- **WHEN** S appends without a word on an organization, and the list gives the work as one of `yours` with `"organization":"Lifts & Sons"`, in another case with `null` there
- **THEN** the query of the `PUT` and of the `PATCH` has `organization=Lifts%20%26%20Sons`, and in the other case `organization=`
