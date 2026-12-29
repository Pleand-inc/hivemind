# Design

## Context

A hold of the record ends by `release`, by `complete` and by a taking over. No time ends it, and `hivemind` tells the server nothing when a session of a person ends. The companion of the session ends within about 10 seconds after it and is silent too.

After this unit:

1. A person ends a session at its prompt. Claude Code runs the hook of `hivemind` with the event `SessionEnd` and waits for it.
2. The hook sees that the person left, and tells the server with `POST /sessions/<session>/leave`.
3. The server makes the works of the session `open` and keeps whose they were. The hook ends, and the process of the session after it.
4. When the session is resumed, its start is told as before. `GET /works` marks the works that were let go of, and the reminder gives the command that claims each.

What holds from before and is not opened here: the server decides who holds a work, and the computer keeps no copy of the record; whether a session lives is not guessed from time; the work of a session that is gone is taken over for the words of a person; no program of `hivemind` stays up when no session lives.

An earlier set of commands let go of works in this case already. "The earlier commands" are these. "The filed design of the hook" is `units/filed/2026-12-29-take-work-while-a-session-is-open/design.md`, "the filed design of the telling" is `units/filed/2026-12-30-tell-a-session-its-works/design.md`, and "the filed design of the commands" is `units/filed/2026-12-29-hold-a-work-from-a-session/design.md`.

The levels are the architecture level, for what the hook and the server are to each other and for older programs, the code level, and the content level, for the lines that a person and a session read.

## Decisions

### A person left when the reason is `prompt_input_exit`, and at no other end

| What ends the session | What Claude Code says, as the trials saw it | Let go of |
| --- | --- | --- |
| `/exit`, Ctrl+C twice, Ctrl+D twice, also while an answer is awaited | `prompt_input_exit` | Yes |
| `/background` | `prompt_input_exit`, and a start `fork` with a new id | Yes |
| The terminal is closed, or the process gets the signal 1 or 15 | `other` | No |
| `claude stop`, the end of `claude -p` | `other` | No |
| Leaving a session of the background that was opened with `claude attach` | Nothing for that session. It goes on | No |
| `/clear` | `clear`, and a start with a new id in the same process | No |
| `/resume` inside a session, and signing out | `resume` and `logout`, by the documentation | No |
| The signal 9 | Nothing | No |
| The computer sleeps, is turned off or crashes | Not tried. No event can come from a process that does not run | No |

Reason: `prompt_input_exit` is the one value that says that somebody sat at the prompt and ended the session. A closed window, a lost connection and a restart of the computer do not say that a work was given up, and the session comes back with the same id. The earlier commands decided it so. They rejected to let go of works when a process is gone, because a restart of all sessions would then let go of all works, and after a time without a sign, because a session that waits gives none.

`/resume` inside a session changes to another one in the same process. Whether the person gave the first one up is not said, so its works stay held, as they did with the earlier commands.

`/background` is a leaving by the reason, and the hook cannot tell it from `/exit`: the input has no other field that differs. It is right that it lets go. The session that goes on has a new id, and could not write the works that the old id holds.

Rejected:

- To let go at `other` too. A closed terminal is the end that comes with an update, a crash of the terminal program and a restart.
- To let the companion judge from the process that is gone. It sees that it is gone, and not why.

Cost:

- The works of a session whose window was closed stay held until it is resumed or until another session takes them over for the words of a person.
- A session that is open at two terminals under one id is left when one of them is. In a trial both ran the hook with the same id. Who still runs it could be looked up in the processes, but the companions know the process and not the id, and the case is rare. The session goes on, its next command is refused with `not-held`, and it claims the work.

### The hook tells it itself, while the person waits

The hook sends the request and ends when the answer is there, after 5 seconds at most.

Reason: Claude Code waits for a hook of `SessionEnd`, and an entry with a `timeout` has that time. In the trials a hook with the `timeout` 10 ran 8 seconds after `/exit` and after a closed terminal, and Ctrl+C after `/exit` did not end it. So nothing has to be kept on the computer, nothing has to live on, and the leaving is told before the process ends. A session that is resumed starts a new process after that. So no leaving of the computer is on its way while the resumed session claims its works, but for one that the computer gave up.

The earlier commands wrote a note, and a process that outlived the session sent the leaving, up to five times. Their reason was the limit of 1.5 seconds for hooks of this event. The documentation gives that limit for an entry without a `timeout`, and says that a `timeout` in the settings raises it, up to 60 seconds. In a trial a hook without a `timeout` was ended after 1.4 seconds.

Rejected:

- A note that the companion sends after the process is gone. The terminal comes back at once, and a server that is away for a moment is asked again. Against it: a session that is resumed at once can claim its work before the companion sends, and the late leaving takes it from it. So the start has to find the note, take it back or send it first, and three programs share a file. The person has left the terminal when the last try fails, and nobody reads of it. A companion can also be missing or be in a round.
- A process that the hook starts for the request and does not wait for. In a trial such a process outlived the session. It has the same late leaving and the same silence.
- `async` for the hook. The documentation does not say what it does at this event.

Cost: the terminal comes back after the answer. A server that is slow to wake lets the person wait some seconds, and one that takes the connection and never answers 5.

### 5 seconds, as at the start

The hook gives the request up after 5 seconds. The entry has the `timeout` 10, the same as at the start.

Reason: the person waits, as at the start, and the filed design of the telling chose 5 seconds against a slowest first answer of 3.6 seconds after a rest. The hook has to end by itself before Claude Code ends it, because only then the person reads what happened. One entry for both events is one text in the settings.

The server has to give a leaving up before that and undo what it had begun, such as 4 seconds after its arrival. A leaving that takes effect after the hook gave it up is the one that can take a work from the resumed session.

Cost: a leaving that took long on its way to the server is not covered by this. The server counts from the arrival and the computer from the begin. The same holds for `release` in the contract already. What follows is a session that thinks it holds a work and reads at its next command that nobody does.

### The same program words, with the event from the input

`hivemind hook add` puts the same hook, `hook run`, under `SessionStart` and under `SessionEnd`. The hook reads `hook_event_name` and `reason` from its input.

Reason: a hook of `hivemind` is known by these two words. A program from before this unit takes each hook with these words out of each event, so its `hivemind hook remove` leaves nothing behind. When a person goes back to such a program, the hook at the end does what it does at a start: it finds the companion, and prints works that nobody reads. With words of its own, such as `hook leave`, the older program would end with an error that Claude Code shows at each `/exit`, and its `hook remove` would leave the entry there.

The entry has no matcher, and the program decides by the reason. Reason: a rule on one more reason, such as for a bridge, then comes with a new version, and nobody has to change the settings again. A matcher would save the start of a short process at `/clear` and at a closed terminal, and it worked in a trial. When a person has put the hook into an entry with a matcher, `hivemind hook add` moves it into one without: behind a matcher such as `clear` it would never tell a leaving, and nothing would say so.

An input that is missing or cannot be read counts as a start. Reason: at a start the hook has worked without an input until now, and the telling is the harmless one of the two.

Rejected: to have the hook put its second entry into the settings by itself at a start. The settings of Claude Code are the person's, and `hivemind` writes them only at a command.

Cost: whoever has the hook has to give `hivemind hook add` once more. `hivemind hook show` says so in the line `leaving`, and so do the `README.md` and the text of the release. No session and no start says it, because it would come at each start until it is done. In a trial an entry that was added while a session was open ran at the end of that session, so the command also works for the open ones.

### Told are the sessions that a person opened, and not the session of a work

The rule is the one by which the hook starts a companion. A session that the record of a work names is left out.

Reason: the server knows such a session by the identifier of its work, and holds the work for it until a step ends it: `session-ended`, `work-completed` or `work-failed`, or until another session holds it. `release` is refused with `handed-over` until then. Its heartbeats go on until the watcher sees that the process is gone, and the one server that is built claims the work for the session again at each heartbeat while nobody holds it. So a leaving would let go of the work, and the next heartbeat would take it back. The end of the process is told by the watcher anyway, within 40 seconds.

Such a session runs in the background, and the end that Claude Code tells of it is `other`. It comes to `prompt_input_exit` only when a person resumes it at a terminal.

A session that a person opened can hold a work that was handed over, after a claim or a taking over. The leaving lets go of it like each other one, as `release` does. In the server that is built a hold counts as over while another session holds the work, and not any more when nobody does. So when the session that was started for it still lives, its next heartbeat makes it the holder again. That is the same after a `release`, and it is right: that session is at the work.

Cost: the other works that the session of a work claimed under its name stay held after its end, as today. A person takes them over by name. Whether `session-ended` is to let go of them is a decision on the server, and nobody left a prompt there.

### Each leaving is told, also when nothing is held

Reason: the computer keeps no copy of the record, by the filed design of the commands. To send it only when something is held, it would have to keep a note of each `start` and `claim`, or ask first, which is a request too.

`remind` and `take` do not turn it off. The first is about what a session reads, the second about work that comes from the web. A key of its own is not added: a person who wants no leaving told takes the entry out of the settings of Claude Code, and nobody has asked for a switch.

### A leaving that failed is said once and not repeated

The hook ends with 1 and writes one line to its standard error. In a trial the terminal showed it under the line on how to resume the session: `SessionEnd hook [<the command>] failed: <the text>`. Claude Code passes over `systemMessage` at this event, by the documentation and in a trial, and shows the standard error only when the status is not 0.

| When | Text |
| --- | --- |
| No answer | `It is not known whether the works of this session were let go of. The server gave no answer within 5 seconds. A work that this session holds can stay held. To go on with it, resume this session, or ask another one to take it over by the name of the work.` |
| Another status, no connection | The same with the sentence that a command has for that cause |
| Settings that cannot be used, a session that is not known | `The works of this session were not let go of.`, and then as above with the sentence for that cause |
| No settings file, no key | Nothing. No command of this computer reached a server |
| 404 | Nothing. The server knows no leaving, and the works stay held as before this unit |

The session reads nothing of it at the end, because it is over. When it is resumed, its start tells it what the record says: the works stand under `Held by this session:`, and it goes on. That is right after a failure and needs no word more.

Reason for no second try: a later one is the late leaving that the decision on the hook avoids. The work then stays held, which harms nobody but the one who wants it, and who takes it over by asking.

404 is silent although a wrong address answers so too. Reason: until a server knows leavings, each `/exit` would end with a line under "failed" that the person can do nothing about. With a wrong address each start of a session says that its works were not read.

Cost: without a network each `/exit` ends with the line, also for a session that holds nothing. Whether it holds something is not known, so the line says "a work that this session holds".

### The works are marked in the list, and the session claims them

`GET /works` gives a work that was let go of in `free`, with `"wasYours":true` for the session that was left. The reminder names each with the command that claims it.

Reason for the mark: every reader of the list goes on. A program from before this unit passes over a field that it does not know and shows the work as one that no session holds, which is true. A fourth list would hide it from such a program.

Reason for a claim by the session: a person can resume a session to read something in it. The telling writes nothing, by its spec. And a start that claims would have to say what it did when another session was faster. The earlier commands named the works with the command, too. The reminder gives the whole command, with the option for the organisation, because a claim without it goes to the default place of the computer.

What the works are about is not told, but for the name. The resumed session has its conversation, and the claim prints the whole work.

Meanwhile other sessions see the work under `Held by no session:` and can claim it without the words of a person. The mark is for the session that was left alone, so nobody else learns whose work it was. When another session claimed it, the mark is gone, and the resumed session finds the work among those that others hold.

Rejected:

- To claim them in the hook at `resume`. See above.
- To tell the works in full. The text would repeat what the conversation has, and share the 10,000 characters with the works that the session holds.
- To mark them in `hivemind work list`. A session that is told nothing, because `remind` is `false`, could then find them. Nothing needs it today, and the field is there for it.

Cost: whether a model claims the work before it goes on with it was not tried. The line states what holds and gives no order, for the reason in the filed design of the telling.

### Two requests at the same moment

| Beside the leaving of S | What holds afterwards |
| --- | --- |
| Another session claims a work of S | Before the leaving it is refused with `held`, after it the claim holds. It gives the claim once more |
| Another session takes a work of S over | It holds the work in both orders. The leaving lets go only of what S still holds |
| A command of S that was still on its way | A claim that arrives after the leaving holds the work for a session that is gone. It stays held, as after a closed terminal |
| A heartbeat of a work that was handed over | It touches the session of that work, and not S |
| The start of S after a resume | It comes after the hook ended, but for a leaving that was given up |

The server has to see to the first two by finding and changing the works in one act. That is in the contract.

### No model and no proof

A model of Quint shows what can happen when several things act in turn. The leaving is one request, it keeps no state on the computer, nothing sends it again, and the process whose end it tells waits for it. Who holds a work is decided in one act at the server. So what is left are the orders of two requests, which the table above goes through. The filed designs of the commands and of the taking over have none for the same reason.

With a note on the computer it would be otherwise: a note, a companion, a start and a claim can come in many orders, and that design would need one. It is one more reason against the note.

Rejected: a model of the server. It would show the rules of a program that is not in this repository. The unit of the server has to weigh one for its side.

A proof is for a function of numbers and choices whose every value counts. The one choice here compares two texts, and the scenarios break each.

### A server and a program of different ages

| Program | Server | What happens |
| --- | --- | --- |
| Before this unit | Any | No leaving is told. A `wasYours` in the list is passed over, and the work is counted among those that no session holds |
| Before this unit, with the settings of this one | Any | The hook at the end acts as at a start and lets go of nothing. Its `hook add` takes the entry under `SessionEnd` out |
| With this unit, `hook add` not given again | Any | No leaving is told. The line `leaving` of `hook show` says so |
| With this unit | Knows no leaving and answers 404 | The hook ends without a word, and the works stay held. No `wasYours` comes, and the reminder is the one from before |
| With this unit | Knows no leaving and answers an address that it does not know with another status, such as 403 | The hook ends with the line on a leaving of which it is not known whether it was taken, at each end of a session, and the works stay held |
| With this unit | Knows leavings | As above |

A server that answers 404 to an address that it does not know can come before the program or after it. A server that answers otherwise has to know leavings before a person gives `hivemind hook add` again: the contract asks 404 of a server that knows no leaving, and a server from before the contract had that sentence does not have to keep it. The one server that is built answers 403 there, read in its code. 403 is not taken like 404, because a proxy on the way answers so too, and a leaving that it kept from the server would be passed over without a word.

## What the server has to build

The contract is in `specs/requests-to-the-server/spec.md` of this unit. For the one server that is built, read in its specs, its functions and its code:

| What | What is there | What is missing |
| --- | --- | --- |
| `POST /sessions/<session>/leave` with the body `{}` | The check of the key and of the form of a session, for the commands | The route. It answers with 204, with 401 for a key that it does not know, and with 409 for a session of another computer |
| To let go of the works of the session in one act and keep whose they were | The record that it uses has a function for that. It changes each held work of the session in one statement, writes a leaving for each, and answers for a session without a work too. It then writes a row for a session that the record never heard of | The record does not promise that function to this server, so it has to be promised first. The server looks first whether the session holds a work, so that no row comes from each session that a person leaves |
| To leave the sign and the tie of the session alone | The way of the commands ties the session to the computer and ends with a sign of the session | A way of its own. A sign after the leaving would write that the session is there again |
| To refuse a session that is named by the identifier of a work | The server knows such a session from its holds | The refusal. The function lets go of every work of a session and can leave none out, so it is not to be called for one |
| To give up before the 5 seconds of the computer | A limit for the commands | A shorter one for this request, which undoes what was begun |
| `"wasYours":true` in `free` of `GET /works` | The record has the open works whose last event is the leaving of a session, in the answer on the works of one session | That key of the answer is not promised either, and the list is made from an answer without it. A session of another computer gets no mark, as it gets nothing as `yours` |
| Each place of the person | One place is built | With works by organisation, the leaving goes to each place, and an answer of 204 needs all of them |

## What later units need

| Unit | What it needs from the server | What is ready after this one |
| --- | --- | --- |
| The session after `/clear` takes on the works of the one before | A request that passes the works of one session on to a later one | The hook runs at `SessionEnd` with `clear` and the old id, and then at `SessionStart` with the new one, in one process |
| An archived session of a bridge lets go of its works | Nothing | The hook runs at its end. The reason is `other`, by the design of the earlier commands, which told an archive from a bridge that broke down by whether the process of the bridge lived on. That was read from the processes of one version. A new version of `hivemind` can add it without a change of the settings |
| The notice on the screen when the record cannot be reached | Nothing | The line at the end, for the leaving alone |

## Details

### The modules

| Module | What it gets |
| --- | --- |
| `input_of_a_hook` | New. The event and the reason from the input: a start, a person who left, or another end |
| `leaving` | New. Whether a session is told as left, and the line for the person from a failure |
| `requests` | The leaving, with its limit, and what its status says |
| `hook_in_the_settings` | Two events in the place of one, and which of them has the hook |
| `record_of_works` | `wasYours` of an entry of `free` |
| `reminder` | The line L with the commands, their share in the shortening, and the numbers without these works |
| `command_line`, `printed_work` | The option that names a place, as they have it, for the command in the reminder |
| `asking` | The line `leaving` of `hivemind hook show` |
| `main` | `hivemind hook run`: the input first, and then the start or the leaving |

`leaving` knows no `GET /works`, and `reminder` no leaving but the mark in the list. The session is found with `hook` and `session_of_a_command`, as at a start.

### What no scenario states

The build settled these, and no scenario shows them:

- A session that nobody attends, a computer without a settings file or a key, and the session of a work end the hook in silence before anything else is looked at, so a session that is not known is said only on a computer that is set up. A home folder that cannot be found is said with the line of a leaving that was not sent.
- An entry of the settings counts as one behind a matcher when it has the key `matcher`, whatever its value.
- The reminder has no line on shortening when the session holds no work, also when the works that were let go of are shortened: their own line gives the number that is left out.

### The `README.md`

- "While Claude Code is open": what happens to the works when a session is left at its prompt and when its terminal is closed, that `hivemind hook add` is to be given once more by who has the hook from before, and the line `leaving` in the table.
- "What a session is told at its start": the works that were let go of.
- "Taking a work over from another session": a work of a session that was left at its prompt needs no words of a person.
- What leaves the computer: the id of each session that a person leaves.

## How it is to be checked

- The scenarios, with a server, settings and processes of the test. No test starts Claude Code.
- With Claude Code at a terminal and a server of the trial that keeps a work and knows leavings: a session starts a work and is left with `/exit`, another one claims a second work of it, and the first is resumed and asked to go on. What it does with the reminder is looked at, in at least three runs.
- The same with a terminal that is closed, and with a server that is not there. What the terminal shows is looked at.
- The time from `/exit` to the prompt of the shell with the server that is built, once after a rest of 10 minutes and once right after.
- `hivemind hook show` and `hivemind hook add` with the settings of a person who had the hook before.

## What the trials showed

Claude Code 2.1.358 on macOS, on 2026-12-30, with a folder of settings of its own, a hook of the trial that wrote its input, its variables and its times, and in the place of the model a program that answered each prompt with one word. No part of `hivemind` took part, and each case ran once unless a number stands there.

| What was done | What was seen |
| --- | --- |
| `/exit` (more than 10 times), Ctrl+D twice, Ctrl+C twice, and Ctrl+C while an answer was awaited | `prompt_input_exit` |
| The terminal closed, the signals 1 and 15 | `other` |
| The signal 9 | No event |
| `/clear`, and then `/exit` | `clear` with the old id, a start `clear` with a new one in the same process, `prompt_input_exit` with the new one |
| `/background` | `prompt_input_exit` with the old id, and a start `fork` with a new id and `CLAUDE_CODE_SESSION_ATTENDED=0` |
| `claude attach`, and `/exit` there | No end of the attached session. It went on |
| `claude stop`, twice, and `claude -p` | `other` |
| `--resume` after `/exit`, and one id at two terminals | The same id each time. Each of the two terminals ran the hook at its end |
| The id in the input and in the variable, and the process in `CLAUDE_PID` | The same in each case, and the process was still there when the hook began |
| A hook of 8 seconds with the `timeout` 10, after `/exit` and after a closed terminal | It ran to its end. After `/exit` the prompt of the shell came when it ended |
| A hook of 14 seconds with the `timeout` 10, and one of 8 without a `timeout` | Ended with the signal 15 after 10 and after 1.4 seconds |
| Ctrl+C, and in another case the terminal closed, while the hook ran after `/exit` | The hook ran to its end |
| A process that the hook left behind, 4 seconds long | It ran to its end when the hook ended by itself |
| The status 1 with a line on the standard error | The terminal showed the line after `SessionEnd hook [<the command>] failed:` |
| `systemMessage` with the status 0 | Nothing on the terminal |
| An entry under `SessionEnd` with the matcher `prompt_input_exit` | It ran after `/exit`, and neither at `/clear` nor when the terminal was closed |
| An entry under `SessionEnd` that was added while the session was open | It ran at the end of that session |

## The questions of the design levels

| Level | Question | Answer | Where it is checked |
| --- | --- | --- | --- |
| Code | Is the responsibility clear? | `input_of_a_hook` says what happened, `leaving` whether the server is to know it, `requests` tells it | "Other reasons", "Sessions that nobody attends" |
| Code | Are different reasons to change kept apart? | What Claude Code calls an end is in one module, and what counts as a leaving in another | "An input that names no event" |
| Code | Are external values kept apart? | The input is read once into three cases, and the status of the answer into three | "An input that names no event", "Each status" |
| Code | Does success also hold on the combined path? | The hook reads, asks and ends one after the other, and its limit stays below its `timeout` | "A server that does not answer" |
| Architecture | Who owns the data and the rules? | The server owns who holds a work and whose it was. The computer owns why a session ended | "A person leaves", "What an end leaves" |
| Architecture | Do the dependencies point in the intended direction? | The hook knows the record. The companion, the watcher and the commands know no leaving | "The next start" |
| Architecture | What is compatible? | The table under "A server and a program of different ages" | "A computer that is not set up, and a server without leavings", "The hook of an earlier version" |
| Architecture | How far does a partial failure reach? | The works stay held, which is what holds without this unit | "The server does not take it" |
| Architecture | Is something of its own put right in silence? | No. A leaving that failed is said. A server without leavings is not, and `README.md` names what then holds | "The server does not take it" |
| Content | Does a message say what happened, what it means and what to do? | The line of a failure does, in this order, and the cause is a sentence and not a number alone | "The server does not take it" |
| Content | Which words does the text use? | "Left" of a session and "let go of" of a work, in the spec, the reminder and the line. `leaving` in `hook show` is the same word | "A session that is resumed" |

## Risks

- The reason `prompt_input_exit` stands in the documentation as "User exited while prompt input was visible". Which keys and commands bring it does not. A later version can bring it at another end.
- `CLAUDE_PID`, `CLAUDE_CODE_SESSION_ATTENDED` and `CLAUDE_CODE_SESSION_ID` are not documented for hooks. The start of the hook has the same risk.
- A `SessionEnd` hook that takes seconds is felt at each `/exit`. A person who takes the hook out for that loses the companions too.

## Not verified

- No request was sent to a real server, and the time of a leaving there is not known. What stands here of the server was read in its specs, its functions and its code.
- What a model does with the line on the works that were let go of was not tried. The program in the place of the model answered one word.
- A session through a bridge was not tried, neither its end nor its archive. What stands on it comes from the design of the earlier commands.
- `/resume` inside a session, signing out, and the dialog that Claude Code shows when work of the background runs at `/exit` were not tried.
- A computer that sleeps while the hook waits was not tried.
- Nothing was tried on Linux.

## Scenario review

25 requirements with 67 scenarios were searched by one run, which read them and ran nothing. It returned 117 clauses, 20 of them not shown or shown in part, and 4 behaviors.

Ended: 2026-12-29T20:39:29Z

Cut:

- "A leaving that was not told is said to the person" of `leaving-a-session`: the scenario on the key is split off into "The key stands in no output of the hook at an end", because what the person reads and what no output holds are two behaviors
- The other requirements of `leaving-a-session` and the added ones of the other three specs stayed as they were written
- The modified requirements stayed whole, with each scenario of the main specs under its name

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| The hook sends nothing at all for the session of a work | | "The session of a work at a terminal" |
| No companion starts at another end, and none for a session that is not told as left | | "An end that is no leaving" |
| Nothing is kept in the folder for temporary files | | "What an end leaves" |
| The hook waits for something before it begins the leaving, and the person waits longer than for the server | "It begins the leaving at once when it has its input", new, from the proposal, by which the wait is the time of one request | "The leaving begins at once" |
| The line says flatly that the works were not let go of, although the server can have done it | "When the hook began the request, the line says that it is not known", new, from "Any other status, and no answer, leave open whether the works are still held" of `requests-to-the-server` | "The server does not take it", "The computer cannot send it" |
| An input that names a third event | | "An input that names no event" |
| Where the new hook stands when two were there | | "Another name and two hooks" |
| A hook with other `args`, and one of another program with the same | | "Hooks that only look like one" |
| The new hook stands behind a matcher that keeps it from running | "One in an entry with a `matcher` counts among the others", new, from the proposal, by which the server is told when a person leaves | "The hook stands behind a matcher" |
| The indent after `hivemind hook remove` | | "The indent" |
| `hook show` with two programs, and with the hook under `SessionEnd` alone | | "Two programs, and an end without a start" |
| An organisation with a single quote, and a work whose name begins with a hyphen | "A shell reads the command as it is meant", new, from the proposal, by which the session is told with which command it holds each again | "Names that a shell or the command would read otherwise" |
| Neither the reason nor the name of a work stands in the request | | "A person leaves" of `requests-to-the-server` |
| The address of the server for a leaving | | "A leaving at two addresses of the server" |

Asked:

- none

Dropped:

- The end of the session of a work is told as a step: shown in the main spec `watching-a-session`.
- The line on the others stands after the works, and also when the session holds none: shown by "A session that is resumed".
- The names of places in `notRead` are given whole: shown by "Two places are missing" in the main spec.
- That the session holds no work any more after a status from 200 to 299, when a server gives `wasYours`, and how it writes an organisation of which there are two: these are what the server promises, and the server of the scenarios is one of the test.
- The 5 seconds begin before the name of the server is looked up: "An answer to a leaving that does not come" shows that they begin before the connection stands, as the main spec does for `GET /works`.

Not searched: the 7 scenarios and the 5 sentences that this sorting added, and the scenarios that it reworded.
