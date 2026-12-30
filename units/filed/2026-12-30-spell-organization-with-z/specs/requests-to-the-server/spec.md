# requests-to-the-server

## Purpose

States what a computer and a server say to each other when the computer takes work, tells how far it is, tells a question at which a session waits, tells how a session is that a person attends, and writes and reads the record of works for a session: the requests of the computer, and the answers that it reads. A person who writes a server reads this spec and needs no other.

A work is one thing that is to be done. A person handed it over on a web, or a session wrote it into the record itself. One that was handed over has an identifier, a kind, and a text that says what it asks. A computer is one on which the program `hivemind` runs, and its key tells the server which computer it is. A hold is the time for which a work that was handed over belongs to one computer. A session is one of Claude Code or of another agent, which does what a work asks. The computer started it for a work that was handed over, or a person opened it. A session lives as long as its process on the computer. A step is what the computer tells of a work that it took: how the start of its session ended, which pull request the session opened, that the session ended, and how the work ended. A heartbeat is a request that says that the session of a work lives. A question is one call of a tool that waits until somebody allows or denies it. It ended when nobody can answer it on the web any more.

The record is what the server keeps of all works. In it each work has a name, and a work is `held` by one session, `open` when no session holds it, or `done`. The session that holds a work is its holder. The request of a work is what a person asked for with it, a text in the words of that person. It can have parts, one text for each thing that it asks for, and each part is done or not done. The number of a part is its place in the list of the parts, and the first has the number 1. In this spec "the request of a work" always means that text, and every other request is one that the computer sends. A command is one of `start`, `open`, `claim`, `request`, `tick`, `untick`, `note`, `release` and `complete`, with which a session writes the record. A leaving is the request with which the computer tells that the person left a session that a person had opened, by ending it at its prompt. A following is the request with which the computer tells that a session goes on in the window of earlier ones after a person cleared these with `/clear`. A sign of a session is what tells the server that the session is there. A command, a heartbeat and a following are signs beside what else they do, and a sign request does nothing but tell how a session is: that it works, asks something or waits for its person, or that its process is gone.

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
- It knows from the key whose computer asks. It can keep works apart by organization: each organization of a person is a place, and works without an organization are one more. Two works in two places can have one name. The server has one place for each key, which is the default of its computer.
- It takes `start`, `open` and `claim` to the place that the command names, and to the default when it names none.
- It takes `request`, `tick`, `untick`, `note`, `release` and `complete` to the place that the command names. When the command names none, they mean the work of that name that the session holds, in whatever place it is, and are refused with `held-twice` when it holds two. When it holds none, `complete` means the one that this session completed, and else each of the six is answered for a work of that name in the default or, when there is none, in another place. So `missing` says then that no place of the person has such a work.
- It decides whether the person of the key belongs to an organization, also to the one of the default. It refuses one to which the person does not belong as it refuses one that does not exist, and never takes the command to another place instead.
- It gives in `GET /works` the works of every place of the person. When it cannot read some of them, it gives the works of the others and names in `notRead` each place that is missing, because a list that lacks a place without a word looks like one in which nobody works there. When it cannot read any place, or cannot say which places the person has, it answers with another status than 200.
- When it keeps no works by organization, it names none in its answers. It refuses a command that names one with `unknown-organization`, and takes a command that asks for none as one that says nothing of it.
- It can tie a session to the computer whose key came with its first command, or that got the work for which it was started. It then refuses each command that names this session with the key of another computer, of the same person or of somebody else, with `session-of-another-computer`, and gives such a session nothing as `yours`. So nobody holds a work in the name of a session of another computer.
- It counts a session that is named by the identifier of a work as the one that was started for that work. That session holds this work from `session-started` on, and the others that it starts or claims under the same name.
- It counts each command as a sign that its session was there at that moment, other than one that it refuses with `session-of-another-computer`. The heartbeats of a work are signs of the session that was started for it until that work ended with `work-completed`, `work-failed` or `session-ended`, and the server can count them in the place of that work alone. A session that a person attends gives sign requests beside its commands, unless the program on its computer is older than they are or its person turned them off. One that was started for a work gives no sign but its commands after the end of that work and in another place. So a session can be at work long after its last sign.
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

What a server does with a sign request:

- It gets one within some seconds after a session begins, after each change of its state and after its process ended, and else one about every 5 minutes. It gets them for each session that a person attends, also for one that holds nothing, because the computer does not know what a session holds. It gets none for a session that is named by the identifier of a work, and can refuse one that comes with 409.
- It keeps the last state of a session with the time at which that request arrived, and none of those before. Whoever kept each of them would have a list of the hours at which a person worked. It can answer the request of a session that holds no work with 204 and keep nothing of it, not even the computer.
- It shows `working` as a session at which a turn goes on or something runs in the background that the session started, `asking` as one that shows its person something which waits for an answer, and `idle` as one that waits for the next prompt. It can show `asking` and `idle` with one word where its reader does the same for both. A request without `state`, and one with a word that it does not know, says that the session lives and nothing of what it does.
- It shows `working`, `asking` and `idle` only while the last sign request is not older than some of them would take, such as 15 minutes. After that it says when it last heard of the session, and nothing of what the session does or whether it lives. The computer can sleep, be turned off or have no network, and its person can have turned the requests off. The session goes on giving them when that is over.
- It takes `gone` alone as word that no process of the session is there. It is a sign after which the session is not there, until the next one comes: a person can resume a session under the same name.
- It takes no work from a session because of `gone` or because no sign came, and gives none of its works to another. Whoever closes a window did not give up the work, and goes on with it after resuming the session. A leaving and the commands say who gives a work back or takes one over.
- It goes on counting a command and a following as signs, and changes no state for them. A session gives commands in the middle of a turn.
- It goes by the order in which the requests of a session arrive. A state that arrives after a leaving says that the session is there again. When its process is just ending, `gone` follows within a minute.
- It ties a session to a computer with a sign request as with a first command, and answers one with the key of another computer with 409 and changes nothing.
- It answers a request that it took with a status from 200 to 299, and one that is not of the form of this spec with 400. When it knows no sign requests, the computer gets another status, sends one a minute, and nothing else changes.

In the scenarios the server is one that the test starts, its address is `https://work.example/hivemind`, the key of the computer is `k-3f9a`, W is the work `0b7c1f0e-5d0a-4c39-9a55-2f6f1c0a7e11`, Q is the identifier of a question, and P is the address `https://code.example/ada/engine/pull/12`. The commands with which a session tells a step are those of the spec `steps-of-a-session`, the watcher, which sends the heartbeats, is that of the spec `watching-a-session`, the companion of an open session, which asks by itself, is that of the spec `asking-while-a-session-is-open`, the spec `leaving-a-session` says when the computer tells a leaving, the spec `following-a-cleared-session` says when it tells a following, the spec `telling-whether-a-session-works` says when it sends a sign request, and the spec `questions-of-a-session` says when a session has a question, when it is told with what it asks, and when it ended. In the scenarios on a question it asks for the call of `Bash` with the input `{"command":"uname -s"}`, and `answers` is `true` in the settings of the computer, unless a scenario says otherwise. The spec `holding-work` says how a session gives the commands and what they print. In the scenarios on the record S is the session `f06b9564-ce5c-4a33-83f4-94fa9bf3be6f`, which a person opened, and the work has the name `move-the-button`. In those on a following R is the session `1c9d2e7a-40b8-4f5e-9a61-7d3b0c2f8e15`, which begins after `/clear` in the window of S.

## RENAMED Requirements

- FROM: `### Requirement: A command says of which organisation a work is`
- TO: `### Requirement: A command says of which organization a work is`

## MODIFIED Requirements

### Requirement: The computer writes the record with `POST /works/<name>/<command>`

`<name>` is the name of the work, one or more lower-case letters from `a` to `z`, digits and hyphens, and never of the form of an identifier. The body is the one of the command, where `<session>` is the session that gives it:

| Path | Body | What the session asks for |
| --- | --- | --- |
| `/works/<name>/start` | `{"session":"<session>","what":"<text>"}`, with `"request":"<text>"` beside it when the session gave a request, and `"parts":["<text>"]` when it gave parts | A new work that it holds |
| `/works/<name>/open` | The same as for `start` | A new work that nobody holds |
| `/works/<name>/claim` | `{"session":"<session>"}`, with `"said":"<text>"` beside it when the session gave the words of a person | To hold a work that nobody holds, and with `said` also one that another session holds |
| `/works/<name>/request` | `{"session":"<session>"}` with `"request":"<text>"`, with `"parts":["<text>"]`, or with both, as the session gave them | To write the request of the work that it holds, its list of parts, or both |
| `/works/<name>/tick` | `{"session":"<session>","part":<number>}` | To mark a part of the work that it holds as done |
| `/works/<name>/untick` | `{"session":"<session>","part":<number>}` | To mark a part of the work that it holds as not done |
| `/works/<name>/note` | `{"session":"<session>"}` with one or more of the fields of the requirement "A note holds the values that the session gave" | To write how the work that it holds stands |
| `/works/<name>/release` | `{"session":"<session>"}`, with `"next":"<text>"` beside it when the session gave one, also an empty one | To hold the work no longer |
| `/works/<name>/complete` | `{"session":"<session>"}` | To end the work that it holds as done |

`parts` holds one text for each part that the session gave, in their order, and is never an empty list. `<number>` is the number of the part, a whole number from 1 to 4294967295. `said` holds the words as the session gave them, and is never empty.

#### Scenario: Each command

- **WHEN** S gives `start` and `open` with `Move the button to the left`, `claim`, `release` without what comes next and with `Look at the phone`, and `complete`
- **THEN** the server gets one `POST` for each, at `/hivemind/works/move-the-button/` followed by the word of the command, with the bodies `{"session":"f06b9564-ce5c-4a33-83f4-94fa9bf3be6f","what":"Move the button to the left"}` for the first two, `{"session":"f06b9564-ce5c-4a33-83f4-94fa9bf3be6f"}` for `claim`, the first `release` and `complete`, and `{"session":"f06b9564-ce5c-4a33-83f4-94fa9bf3be6f","next":"Look at the phone"}` for the second `release`

#### Scenario: A note and an empty text

- **WHEN** S gives `note` with the progress `Half of it`, and `release` with an empty text as what comes next
- **THEN** the server gets one `POST` at `/hivemind/works/move-the-button/note`, and one at `/hivemind/works/move-the-button/release` with the body `{"session":"f06b9564-ce5c-4a33-83f4-94fa9bf3be6f","next":""}`

#### Scenario: A new work with its request

- **WHEN** S gives `start` and `open`, each with `Move it` as what the work is and the request `Move it, please`, once without a part and once with the parts `b` and `a`
- **THEN** each body has beside `session` and `what` the field `"request":"Move it, please"`, in the first case no field `parts`, and in the second `"parts":["b","a"]`

#### Scenario: The commands on a request

- **WHEN** S gives `request` with the request `Move it` and the parts `b` and `a`, with the request alone and with the part `b` alone, `tick` with 2 and `untick` with 4294967295
- **THEN** the server gets one `POST` for each, at `/hivemind/works/move-the-button/` followed by the word of the command, whose bodies hold beside `session` only `"request":"Move it"` and `"parts":["b","a"]`, `"request":"Move it"`, `"parts":["b"]`, `"part":2` and `"part":4294967295`

#### Scenario: Words of every kind

- **WHEN** S gives `request` with a request and a part that each are a text with a space at its begin and at its end, `"`, `\`, two line feeds, a tab, `é` and an emoji
- **THEN** the body is JSON, and its field `request` and the one entry of `parts` hold exactly that text

#### Scenario: The words of a person

- **WHEN** S gives `claim` with words that a person wrote, which are a text with a space at its begin and at its end, `"`, `\`, two line feeds, a tab, `é`, an emoji and `move-the-button`, and in another case with these words for the organization `Acme`
- **THEN** the server gets one `POST` at `/hivemind/works/move-the-button/claim` whose body holds beside `session` only the field `said` with exactly that text, and in the other case `"organization":"Acme"` too

### Requirement: A command says of which organization a work is

The body of each command has the field `organization` when the session said of which organization the work is, with the text that the session gave, or with `null` when the session said that it is of none. The text is the name of the organization or the identifier that the server has for it. When the session said nothing of it, the body has no such field.

#### Scenario: An organization, none, and nothing said

- **WHEN** S gives each of the nine commands for the organization `Lifts & Sons`, for the one with the identifier `org-1`, for no organization, and without a word on it
- **THEN** the body of each has beside its other fields `"organization":"Lifts & Sons"`, `"organization":"org-1"`, `"organization":null`, and no field `organization`

### Requirement: The answer to a command gives the work as the record then holds it

When the server did what the command asks, the answer has the status 200 and a body in JSON with the field `work`, an object with these fields:

| Field | Value |
| --- | --- |
| `name` | The name of the work |
| `state` | `"held"` after `start`, `claim`, `request`, `tick`, `untick` and `note`, `"open"` after `open` and `release`, `"done"` after `complete` |
| `session` | The session of the request after `start`, `claim`, `request`, `tick`, `untick`, `note` and `complete`, and `null` after `open` and `release` |
| `request`, `what`, `progress`, `waits`, `next` | A text. `null`, an empty text and a field that is not there say that the record holds none |
| `parts` | A list of the parts of the request of the work in their order, each an object with the text `text` and with `done`, which is `true` or `false`. A field that is not there is an empty list |
| `branches` | A list of objects with the texts `repository` and `name`, and `pullRequest` as a whole number, as `null` or not there. A field that is not there is an empty list |
| `organization` | The organization of the work: the text of the request when it named one, and else the text with which a command names it. `null` for a work of no organization. Not there when the server keeps no works by organization |

An answer says that the command did what it asks only when its status is 200, its body has this form, and `name`, `state` and `session` have the values that belong to the request, and `organization` too: the text of a request that named one, and `null` or not there for a request with `null`. For a request without the field it can have each value. The answer to `request`, `tick` and `untick` has to hold also what the requirement "The answer to `request`, `tick` and `untick` holds what the command wrote" asks for. The computer passes over a field that this spec does not name.

#### Scenario: An answer to each command

- **WHEN** the server answers each command of S with 200 and `{"work":{"name":"move-the-button","state":"<state>","session":<session>}}`, with the state and the session that belong to the command, and for `request`, `tick` and `untick` with the request and the parts that the command leads to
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

- **WHEN** the server answers `start`, `note`, `request`, `tick`, `untick` and `complete` with the state `open` and no session, `open` with the state `held` and S, `release` with the state `held` and S, and `complete` with the state `held` and S, each with the status 200, the name of the work, and the request and the parts that the command leads to
- **THEN** the computer counts none of them as done or as refused

#### Scenario: One wrong value at each command

- **WHEN** the server answers each of the nine commands with 200 and the work as it belongs to the command but for one value: the name `move-the-door`, the state `done` at each but `complete`, or the session `0a1b2c3d-ce5c-4a33-83f4-94fa9bf3be6f`, each in a case of its own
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

- **WHEN** the server answers each command that names `Acme` with the work and `"organization":"Acme"`, each command with `null` with the work and `null` and in another case without the field, and each command without the field with the work and `"Acme"`, `null` and no field, each in a case of its own
- **THEN** the computer counts each command as done

#### Scenario: Another organization than that of the request

- **WHEN** the answer to `start` for `Acme` has the work with `"organization":"Lifts & Sons"`, with `"acme"`, with `null` or without the field, the one to `start` with `null` has `"Acme"`, and the one to `start` without the field has `7`, each in a case of its own
- **THEN** the computer counts the command in none of them as done or as refused

### Requirement: The server refuses a command with 409 and a word

When the server does not do what the command asks, the answer has the status 409 and a body in JSON with the field `refused`, one of these words:

| `refused` | Answers | Why |
| --- | --- | --- |
| `exists` | `start`, `open` | A work has this name already. For `start`, one that this session holds is no reason to refuse |
| `held` | `claim` | Another session holds the work, and the request has no `said`, or the server knows no taking over |
| `no-words` | `claim` | Another session holds the work, and `said` is white space alone |
| `name-not-said` | `claim` | Another session holds the work, and its name does not stand in `said`, or only inside a longer name |
| `not-holder` | `request`, `tick`, `untick`, `note`, `release`, `complete` | Another session holds the work |
| `not-held` | `request`, `tick`, `untick`, `note`, `release`, `complete` | No session holds the work |
| `done` | each but `start` and `open` | The work is done |
| `missing` | each but `start` and `open` | No work has this name in the place that the command goes to |
| `bad-request` | `start`, `open`, `request` | The request or a part is white space alone, a part stands twice, or the work would have parts without a request |
| `no-part` | `tick`, `untick` | The work has no part with this number |
| `branch-taken` | `note` | Another work that is not done has this branch. The field `work` beside `refused` gives its name |
| `handed-over` | `release`, `complete` | The work was handed over to this session, and its end comes as a step |
| `unknown-organization` | each | The server has no such organization, or the person does not belong to it. Without an organization in the request it speaks of the default |
| `ambiguous-organization` | each | The person belongs to more than one organization of this name |
| `held-twice` | each but `start`, `open` and `claim` | The request named no place, and the session holds a work of this name in more than one |
| `session-of-another-computer` | each | The record ties the session of the request to another computer |

Beside `ambiguous-organization` and `held-twice` the body can have the field `organizations`, a list of the texts with which a command names each of the organizations, and of `null` for no organization. For `ambiguous-organization` these are the identifiers. Beside `exists`, `held` and `not-holder` the body can have the field `holder`, with the form that the requirement "The answer to `GET /works` gives the works in three groups" gives it. Another word of lower-case letters, digits and hyphens, with at most 50 characters, is a refusal too, whose reason the computer does not know. A word of the table is a refusal also when its row does not name the command. The word alone decides: when `holder`, `work` or `organizations` has another form, the answer counts as one without that field.

#### Scenario: Each word

- **WHEN** the server answers each command with 409 and each word of its rows, once with a `holder` and once without where the word can have one, with `"work":"move-the-door"` beside `branch-taken`, and with `"organizations":["org-1","org-2"]` beside `ambiguous-organization` and `"organizations":["Acme",null]` beside `held-twice`, and in another case without that field
- **THEN** the computer counts each command as refused

#### Scenario: A word that the spec does not name

- **WHEN** the server answers `start` with 409 and `{"refused":"no-place-for-works"}`, and in other cases with `limit-500` and with a word of 50 letters
- **THEN** the computer counts the command as refused

#### Scenario: A field of another form beside the word

- **WHEN** the server refuses `claim` with `held` and the `holder` `{}` and `7`, `note` with `branch-taken` and `7` as `work`, and `complete` with `held-twice` and `"Acme"` and `[7]` as `organizations`, each in a case of its own
- **THEN** the computer counts each command as refused, and reads no holder, no other work and no organization

#### Scenario: A word of another command

- **WHEN** the server answers `start` with 409 and `held`, and in another case `claim` with 409 and `exists`
- **THEN** the computer counts the command as refused

### Requirement: The answer to `GET /works` gives the works in three groups

The answer has the status 200 and a body in JSON with three lists: `yours`, the works that the session of the request holds, `others`, the works that other sessions hold, and `free`, the works that nobody holds.

Each entry is an object with `name`, which is one or more lower-case letters from `a` to `z`, digits and hyphens, and with `request`, `parts`, `what`, `progress`, `waits`, `next`, `branches` and `organization` as in the answer to a command. The text of `organization` is the one with which a command names it: the name, and the identifier when the person belongs to two of that name. The server decides which of the others it gives. An entry of `others` also has the object `holder`:

| Field of `holder` | Value |
| --- | --- |
| `session` | The first eight characters of the name of the session |
| `computer` | A text that a person knows the computer by, `null` or not there |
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

- **WHEN** `holder` is `{"session":"0a1b2c3d"}`, in another case the other three are `null`, and in a third `state` is `asleep` and a field `mood` stands beside it
- **THEN** the computer reads the list each time

#### Scenario: Another form

- **WHEN** the answer has the status 201, 401, 404, 409 or 500 with a body of the form above, or the status 200 and a body that is no JSON, that lacks one of the three lists, in which one of them is `null`, in which an entry has no `name` or the name `  next: Buy oil`, in which an entry of `others` has no `holder`, in which a part of an entry has no `done`, or that has 1,000,001 bytes, each in a case of its own
- **THEN** the computer has no list in any of them
