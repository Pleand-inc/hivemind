# Design

## Context

A session writes the record of works with nine commands and reads it with `hivemind work list`. Nothing tells it to. The hook of `hivemind`, `hivemind hook run`, runs at each start of a session of Claude Code, starts the companion of a session that a person opened, and prints nothing.

After this unit a session learns its works in this way:

1. Claude Code runs the hook: the session was opened, resumed or branched, its person gave `/clear`, or its conversation was shortened.
2. The hook starts the companion as before.
3. It asks the server with `GET /works` for the works of this session, and waits 5 seconds at most.
4. It prints a text, the reminder. Claude Code puts it into the conversation, and then sends the prompt of the person.

What holds from before and is not opened here: the server decides who holds a work, and the computer keeps no copy of the record; the computer asks outward only; no program of `hivemind` stays up when no session lives; the hook starts a companion only for a session that a person opened.

An earlier set of commands told a session its works in the same place, with a hook of its own. "The earlier commands" are these. "The filed design of the hook" is `units/filed/2026-12-29-take-work-while-a-session-is-open/design.md`, and "the filed design of the commands" is `units/filed/2026-12-29-hold-a-work-from-a-session/design.md`.

The levels are the architecture level, for what the hook and the server are to each other and for older programs, the code level, and the content level, for the lines that a session reads.

## Decisions

### The event is `SessionStart`, whatever brought it

The hook does not look at what brought the start.

| What brings it | The id of the session | What it knows without the reminder |
| --- | --- | --- |
| `startup` | A new one | Nothing |
| `resume` | The same | What stood in the conversation, which can be days old |
| `compact` | The same | A summary that the model wrote |
| `clear` | A new one | Nothing. The session before still holds its works |
| `fork` | A new one | The conversation of the other session, with works that this one does not hold |

Reason: each of them leaves the session with less than the record has or with something else. In the trials the id was the same in the input of the hook and in `CLAUDE_CODE_SESSION_ID` for all five, and a command after `/clear` got the new one. So the hook asks for the id under which the commands of the session act, and reads no input. One rule for all also holds for a value that a later version adds.

At `startup` nothing is held as a rule, and the answer is known without a request. The session is told all the same. Reason: the two numbers say that there is a record and that others are at work, which a session needs before it begins something. The earlier commands told each start for that.

Rejected:

- To leave out `startup`. It would save the request at the start that comes most often. A new session that is told to go on with what is left is the one that took the work of another one for its own before the earlier commands told it.
- `UserPromptSubmit`, which comes at each prompt. It would tell a session at once that its work was taken over, for a request at each prompt and a text that repeats itself all the time.
- `PreCompact`, to have the summary name the works. The summary is written by the model, and a resume and `/clear` need the start anyway.

Cost: the reminders of earlier starts stay in the conversation. In a trial a session that had been resumed and shortened several times named the works of six of them. The first line of each therefore gives its time and says that it replaces the earlier ones.

### One hook does both, and the settings of Claude Code stay as they are

`hivemind hook run` starts the companion and tells the works. The entry in the settings does not change.

Reason: whoever has the hook gets the telling with the new version, and gives no command. An installation replaces the program at its place, and a hook that names it stays as it is. The entry has no matcher already, so it runs at each of the five.

Rejected: a second hook, such as `hivemind hook tell`. Claude Code runs hooks side by side, so the two would not wait for each other, and one that fails would leave the other alone. Against it: each person who has the hook would have to give `hivemind hook add` again and would not know it, the settings would hold two entries that have to be added, moved and removed together, and `hivemind hook show` would have to say which of them is there. The two waits are short enough for one after the other.

Cost: the telling is on for a person who added the hook for the taking of work alone. `hivemind hook add` says it from now on, the `README.md` does, and `remind` turns it off.

### `remind` turns the telling off, and stands beside `take`

It is a key of `~/.hivemind/settings.json`, and `true` without it.

Reason: the hook has two effects, and a person can want one of them. `take` turns off the one already. A person whose server keeps no record, or who takes work and never uses the record, would else have two lines in each session. Without the key the telling is on, as with the earlier commands, which had no way to turn it off: a session that is not told looks like one that holds nothing, and nobody would look for a key.

The name is a verb like `take`. `tell` is not used, because this repository says that word of the steps that a session tells the server.

Rejected:

- An option of `hivemind hook add`. It would write another `args` into the settings of Claude Code, and a person who changes their mind would have to add the hook again.
- To say nothing where the server answers 404. An address with a mistake in it looks the same, and the works would then be missing without a word.
- `false` without the key. Those who have the hook today would not learn that there is something to turn on.

Cost: a program from before this unit refuses settings that hold the key, and names it. The same held for `concurrent` and `answers`. While the settings cannot be used, the key is not read either, and the session is told that its works were not read.

### Told are sessions that a person opened, and those that a record names

| Session | How the hook knows it | Told |
| --- | --- | --- |
| At a terminal, or through a bridge | The two variables and the option by which it starts a companion | Yes |
| Started by `hivemind` for a work that was handed over | The record of that work on the computer names its id | Yes, with the work and its commands first |
| `claude -p`, another session in the background, the copy that `/fork` puts into the background | Neither | No |
| A cloud session | `CLAUDE_CODE_REMOTE` | No |
| A subagent inside a session | It has no start of its own | No |

Reason for the first two: the first is the rule that the hook has. Nothing new is read, and nothing of the process or of its state is kept. The second is found by the same reading with which each command of a session finds the name that it has at the server. It is a session in the background, so the first rule alone would leave it out. It works for a long time while nobody sits in front of it, and when its conversation is shortened, it can lose the text with which it was started. That text alone has the four commands with which it reads and ends its work, so the reminder gives them again.

After the end of its work was told or kept, the line says which end it was and gives `work show` alone. A work ends once, by the spec `steps-of-a-session`, and a line that still offered the commands for the end would send a resumed session to do the work again. The record on the computer has the end, so nothing is asked for it. The session keeps the name of the work at the server after the end, so its works are still told.

At its first start the record does not name it yet as a rule, because the id is written after the agent ended. The hook then takes it for any session in the background and prints nothing. The text of its start says what it is to do. When the record is there already, the session reads the same thing twice.

Reason for the others: the runs of `claude -p` are started by programs, often by the dozen. They would send as many requests, and a text that they did not ask for changes what they do. In a trial a session that started a subagent ran the hook once, and the subagent said that no text in its context names a work.

Rejected:

- To tell only sessions that a person opened. The session of a work holds what it claims in the record like each other one, and the server gives its works under the name that the computer has for it.
- To tell every session. See above.
- To give a subagent the works with `SubagentStart`. It gets its task from the session, and the commands that it gives act for that session anyway.

Cost:

- A session of a work that got `/clear` has an id that no record names, and is told nothing.
- A session of a work whose agent opens it at a terminal is told at its first start that it holds nothing, because its own id is not the name that the server knows. From the next start on it is told right.
- When the records cannot be listed, a session in the background is not known as one of a work, and is told nothing.

What else the earlier commands did for a session that a person attends, a file for each process with its session and its state, is left to the unit of the sign of life. This unit needs none of it.

### The works of others are two numbers

The line gives the lengths of `others` and `free`, and says that none of them is a work of this session.

Reason: a session that reads what is left of the work of another one takes it up. The earlier commands count for the same reason. The session that has `/clear` behind it finds the works that it held before among the numbers, and `hivemind work list` names them.

Rejected:

- Their names. A name such as `move-the-button` is enough for a session that was told to go on with the button.
- No line on them. The session would not learn that there are others, and that the list has them.

Cost: the server sends the whole list, up to 1,000,000 bytes, for two numbers and the works of one session. A parameter that asks for less can come later without a break, and nothing of today needs it.

### What a session let go of is not told

The earlier commands also named the works that nobody holds and that this session had let go of when its person left it. This unit does not.

Reason: the server does not give it. Its function for the earlier commands knows the last event of each work, but `GET /works` gives an open work without the session that held it last. And nothing lets go of the works of a session that uses `hivemind`: a hold of the record ends by `release`, by `complete`, and by a taking over. No time ends it, and `hivemind` tells the server of no leaving. This was read in the functions and in the code of the one server that is built.

It belongs to the unit in which a session lets go of its works when its person left it. That unit needs from the server:

1. a request with which the computer tells that the person left the session
2. in the answer to `GET /works`, the open works whose last event is that leaving, for the session that asks

Until then the works of a session stay held, and a session that is resumed is told all of them.

### The reminder says what the list says, in the same form

The entry of a work is the one of `hivemind work list`, with the request and the parts before the rest.

Reason: a session meets one form in every output, and the numbers of the parts are those that `tick` takes. The request comes first because a first step passes for the whole otherwise.

The sentences state what is, and give no order. Reason: the documentation of Claude Code asks for facts in such a text, because one that reads like a command of the system can set off the defences of the model against foreign instructions. In the trials the model named the works and left the request alone that stood there, because the person had not asked for it. That a word to go on means only these works is no fact of the record, and stays with the instructions that a person gives.

| Where | Text |
| --- | --- |
| First line | `The record of works, as hivemind read it at 2026-12-30T03:12:05Z for this session. It replaces what an earlier text of this kind in this conversation says.` |
| Under the works | ``Held by other sessions: 3. Held by no session: 1. None of these is a work of this session, and `hivemind work list` prints them.`` |
| Before both, for the session of a work | ``hivemind started this session for the work <identifier>. `'/opt/hivemind' work show <identifier>` prints what it asks. In the place of `show`, `link` with the address of a pull request behind the identifier tells the server of that pull request, and `complete` or `fail` tells it how the work ended.`` |
| The same, after the end of that work was told or kept | ``hivemind started this session for the work <identifier>, which ended as completed. Nothing more is told of it. `'/opt/hivemind' work show <identifier>` prints what it asked.`` |
| The works are shortened | ``The works are shortened here, and `hivemind work list` prints them as the server gives them.`` |
| Names are left out too | ``The works are shortened here, 151 more names are left out, and `hivemind work list` prints them as the server gives them.`` |
| A place was not read | `The server could not read each place. The works of these are missing here: Acme. It is not known who holds them, this session among them.` |
| No list | ``The works that this session holds were not read, so it is not known which they are, also not from an earlier text of this kind in this conversation. The server gave no answer within 5 seconds. `hivemind work list` reads them again.`` |
| No key | The same with the sentence that a command has for it, which names the file |

Rejected:

- A form without the parts that are done, as the earlier commands had it. It would save characters, and the session would have two forms and numbers with gaps.
- To say nothing when the session holds nothing. A session that lost its work to another one, and one that was branched, would go on with what the conversation says.

### A record that was not read is told to the session, and stops nothing

Each cause has one line: no answer, another status, an answer of another form, settings or a key that are missing, and an id that is not known. The hook ends with 0.

Reason: a session that reads nothing takes it for "I hold nothing". The line also says that an earlier reminder does not answer it, because another session can have taken the work over since. The filed design of the commands has the same rule for the list. The start goes on, because a computer without a network is one at which a person still works.

The person is not told on the screen. That is a unit of its own, which has to say which of the causes a person can do something about, and when not to repeat it. The place for it is there: `systemMessage` in the object that the hook prints.

Rejected: a second request after a failure. The person waits, and the session can run the list itself.

Cost: a computer on which the hook was added before the settings and the key gets that line in each session until they are there or the hook is removed.

### 5 seconds for the answer

They count from the moment before the name of the server is looked up. The companion has its 2 seconds before that.

Reason: Claude Code lets a person type while the hook runs and holds the prompt back until it ends. In a trial with a hook of 6 seconds the prompt could be typed after 0.8 seconds and left 6 seconds after the hook began. A hook that ran longer than the 10 seconds of its entry was ended, the prompt then went out without its text, and nothing on the screen said so. So the hook has to end by itself before that, also with the wait for the companion: 7 seconds, and the start of a process.

5 seconds are above the slowest first answer after a rest that was measured for the earlier commands with a database of the same kind, 3.6 seconds. The first start of a day is one after a rest.

Rejected:

- The 10 seconds of the other requests. The hook would be ended by Claude Code, and nobody would be told.
- 3 seconds. The first start of a day would often be told that the works were not read.
- A hook with `async`. It holds nothing back, and the first prompt would be answered before the session knows what it holds. The documentation does not say when the text of such a hook arrives.
- Both waits at the same time. It saves 2 seconds at most, on a computer that is so busy that the companion does not begin.

Cost: a server that takes connections and never answers costs each start 5 seconds. `remind` turns that off, and so does a server that is put right.

### A reminder that is too long is shortened, and never cut off

Up to 10,000 characters a text goes into the conversation whole. A longer one is put into a file by Claude Code, and the session gets the path and the first 2,000 characters. That is what the documentation says, and one with 16,500 characters was treated so in a trial.

So the hook shortens the long texts of the works itself, to 300 characters, then to 60, then to 20, then gives the names alone, and at last only as many names as fit, with the count of the others. The first three steps are those with which the one server that is built keeps its list below its limit.

Reason: of several works the last ones would be missing from the 2,000 characters, and the session would not know that it holds them. One step for all works is a rule that a reader of the reminder can see in it.

Rejected:

- To give the first works whole and the rest as names. Which work comes first is the order of the server, and not what the session is at.
- To leave it to Claude Code. The session does not have to read the file.

Cost: the names of the places that were not read are given whole. When these alone have thousands of characters, the reminder passes the limit, and Claude Code then does as above. The name of the first work is given also then, because `Held by this session:` without a name would say that the session holds nothing.

The units of UTF-16 are counted because the documentation does not say how it counts. They are never fewer than the characters that a person counts, so the limit holds either way.

### The hook ends with 0 when the companion did not begin

It then prints the line on the companion as `systemMessage` beside the reminder. Until now it ended with 1 and wrote the line to its standard error.

Reason: the documentation applies an object in JSON only when the hook ends with 0. A session whose companion did not begin on a busy computer would not learn its works for a reason that has nothing to do with them. A trial showed the line on the screen in this form: `SessionStart:startup says: This session takes no work.` With 1 and a plain text the session got nothing. With 1 and an object it got the text all the same, in this one version, which nobody promises.

When `CLAUDE_PID` or `CLAUDE_CODE_SESSION_ATTENDED` cannot be read, the hook ends with 1 as before. It does not know whose session it is, and asks for nothing. Without `HOME` it knows that. The companion then does not begin and the works cannot be read, so it ends with 0, and the person and the session each get their line with that cause.

Cost: the line is no longer shown under "hook failed". A person who looks for hooks that failed does not find it there.

### A server and a program of different ages

| Program | Server | What happens |
| --- | --- | --- |
| Before this unit | Any | The hook tells nothing, as before |
| With this unit | Keeps a record | The session is told its works |
| With this unit | Keeps none and answers 404 | The session is told that its works were not read, with the status, until `remind` is `false` |

The server needs nothing new. The request is the one of `hivemind work list`. The one server that is built counts a list as no sign of the session and ties the session to no computer for it, by its code, so a session that never uses the record leaves nothing there.

### No model and no proof

The hook sends one request that changes nothing, and keeps nothing. The start of the companion, which `models/accompanying.qnt` has, stays as it is. The shortening is a comparison of lengths in five steps, and the scenarios break each of them.

## What later units need

| Unit | What it needs from the server | What is ready after this one |
| --- | --- | --- |
| The works of a session that its person left are let go | The two things under "What a session let go of is not told" | The place in the reminder |
| The session after `/clear` takes on the works of the one before | A request that passes the works of an earlier session on to a later one, for two sessions of one computer | The hook runs in the same process with the new id. It keeps no id of the session before |
| The notice on the screen when the record cannot be reached | Nothing: it answers 401 for a key that it does not know | The causes apart from each other, and `systemMessage` |
| The sign of life of a session that a person opened | A request that is a sign and no command | Nothing. The list is no sign |

## Details

### The modules

| Module | What it gets |
| --- | --- |
| `reminder` | New. Which session is told, the text from a list or from a failure, and the steps of its shortening |
| `answer_of_a_hook` | New. The object that a hook prints at a start, with the text for the session and the line for the person |
| `hook` | Which session a person opened, as today, and apart from the others which one runs in the cloud |
| `session_of_a_command` | The work whose record names the session, with its end, beside the name at the server |
| `printed_work` | The entries of one group and the names of the places, for the list and for the reminder |
| `record_of_works`, `requests` | The limit of the time of one request, which the caller gives. The line on a missing answer gives that number |
| `record_of_works` | A work with each of its long texts changed, for the shortening |
| `moment` | The text of a time in UTC, for the last round and for the reminder |
| `tell` | The server for settings that were read before |
| `settings` | `remind` |
| `main` | `hivemind hook run`: the companion, then the reminder, then the object |

`printed_work` knows no hook, and `reminder` no `GET`. The hook reads the settings once, for `remind` and for the server.

### The `README.md`

- The section "While Claude Code is open" says what a session is told, which sessions are, and `remind`.
- The section on the record of works says today that nothing tells a session the commands by itself. It then says that a session is told what it holds and `hivemind work list`, and that the other commands are still to be named in the instructions.
- The row of `hivemind hook run` in the table of the commands.
- What leaves the computer: the id of each session that a person opens, at each start.

## How it is to be checked

- The scenarios, with a server, records and processes of the test. No test starts Claude Code.
- With Claude Code at a terminal and a server of the trial that keeps a work: a session that starts one, then `/compact`, `/exit` and `claude --resume`, `/clear`, and a branch with `--fork-session`. After each the session is asked, without a tool, which works it holds.
- The same once for a session that `hivemind work take` started, after `/compact` in it.
- The time from the start of the hook to its end with the server that is built, once after a rest of 10 minutes and once right after.
- `hivemind hook run` with the settings of a person who had the hook before the new version, without a further command.

## What the trials showed

Claude Code 2.1.358 on macOS, on 2026-12-29, with a hook of the trial in a folder of settings of its own and the model Haiku. The hook wrote its variables and printed a text that names a work. No part of `hivemind` took part, and each case ran once unless a number stands there.

| What was done | What was seen |
| --- | --- |
| The text in `additionalContext`, and as plain output, with the status 0 | The model repeated it |
| The text in the object with the status 1 | The model repeated it, and at a terminal the screen showed `systemMessage` |
| The text as plain output with the status 1 | The model had none, and the screen said that the hook failed, with the standard error |
| `systemMessage` with the status 0 at a terminal | The screen said `SessionStart:startup says:` with the line |
| A text of 16,500 characters | The conversation got the path of a file and the first part of the text |
| `--resume`, `--continue`, `--fork-session` and `/compact` with `claude -p`, `/clear` at a terminal | `resume`, `resume`, `fork`, `compact` and `clear`. The id in the input and the one in the variable were the same each time. `fork` and `clear` brought a new id, and the others kept it |
| A command that a person ran with `!` after `/clear` | It had the new id |
| A session with a subagent | One run of the hook. The subagent said that no text in its context names a work |
| A hook of 6 seconds, and one of 16 with 10 as its `timeout` | The prompt could be typed at once, and went out when the hook ended, after 6.1 seconds. The second hook was ended after 10.0 seconds, and the screen did not say so |

## The questions of the design levels

| Level | Question | Answer | Where it is checked |
| --- | --- | --- | --- |
| Code | Is the responsibility clear? | `reminder` gets a list or a failure and gives one text of at most 10,000 characters. It asks nothing and prints nothing | "A session that holds two works", "Texts that do not fit" |
| Code | Are different reasons to change kept apart? | What Claude Code reads of a hook is in `answer_of_a_hook`, the form of an entry in `printed_work`, and the limits of the text in `reminder` | "What Claude Code gets" |
| Code | Are external values kept apart? | The answer of the server is read by the reader that the list has, and `remind` is checked with the other settings | "The server gives no list", "A reminder of another form" |
| Code | Does success also hold on the combined path? | The companion, the request and the print run one after the other in the hook, and the limits of the two waits together stay below its `timeout` | "Both waits are long", "The companion is slow to begin" |
| Architecture | Who owns the data and the rules? | The server owns who holds a work, and the records of the computer own which session is one of a work. The reminder is a copy with its time | "The session after `/clear`", "What a telling leaves" |
| Architecture | Do the dependencies point in the intended direction? | The hook knows the record. The companion and the commands do not know the hook | "The telling is off" |
| Architecture | What is compatible? | The entry in the settings of Claude Code is the one from before, and the request is the one of the list. The table under "A server and a program of different ages" has the rest | "Each thing that brings a start" |
| Architecture | How far does a partial failure reach? | A companion that did not begin leaves the telling whole, and a record that was not read leaves the companion whole. Neither stops the start | "The companion cannot begin", "A server that does not answer" |
| Architecture | Is something of its own put right in silence? | No. A text that is shortened says so, and a place that is missing is named | "Texts that do not fit", "Two places are missing" |
| Content | Which words does the text use? | Those of the commands of the record. The lines are in English like the others of the program, for a session and not for a screen, so the time is one in UTC | "A session that holds two works" |

## Risks

- The two variables and the option by which a session of a person is known are in no documentation. The filed design of the hook has that risk, and the telling now hangs on it too.
- `CLAUDE_CODE_SESSION_ID` is not documented for hooks. The commands of a session need it as well.
- A session can take the request of a work in the reminder for an order of its person. The line says that it is the record, and the texts are those of works that the session holds.
- A text of another person can reach a session in this way, when that person opened the work which the session claimed. The answer to the claim has shown it before.

## Not verified

- No request was sent to a real server for this unit, and how long `GET /works` takes there was not measured. The 3.6 seconds are of another program and another address. What stands here of the server was read in its specs, its functions and its code.
- Whether a model goes on rightly with a work after a real reminder was not tried: the texts of the trials named one work without parts.
- An automatic compaction was not tried, only `/compact`. The documentation gives both the same value.
- `/compact` at a terminal was given and ended with an error of the account before it was done. It was seen with `claude -p` alone.
- `/branch`, `/fork`, `/resume` inside a session, `claude --continue` at a terminal and a session through a bridge were not tried.
- Whether the first start of a session that `hivemind` started comes before its id is in the record was not timed. It follows from the order in which a run writes.
- How Claude Code counts the 10,000 characters was not tried near the limit.
- Nothing was tried on Linux.

## Scenario review

19 requirements with 59 scenarios were searched by one run, which read them and ran nothing. It returned 90 clauses, 23 of them not shown or shown in part, and 4 behaviors.

Ended: 2026-12-29T18:56:47Z

Cut:

- "The text goes to the session alone" of `telling-a-session-its-works`: the sentence on the key is split off into "The key stands in no output of the hook", because where the text goes and what no output holds are two behaviors
- "What Claude Code gets": the tab is taken out of its request, because "No text of the record looks like a line of `hivemind`" puts a space in its place
- "Nothing is said of it": renamed "The telling is on"
- "More works, and parts without end": the second case has 20 works and no longer 25, because 25 come near the limit
- The requirements of `hook-of-claude-code`, `settings-of-a-computer` and `requests-to-the-server` stayed whole, with each scenario of the main specs under its name

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| The time of the reminder is the one before the request | | "An answer that takes its time" |
| The lines of a branch and of a work without an organisation | | "Works with branches and without an organisation" |
| The whole id in a record, a record that cannot be read, and two records that name a session which no person opened | | "Other records of the computer" |
| A session whose work ended is still given the commands that end it | "When the end of that work was told or kept, the line says which end it was", new, from "A work ends once" of `steps-of-a-session` | "The work of the session ended" |
| Settings that cannot be used and hold `"remind": false` | "Settings that cannot be used are such a cause also when they hold `remind`", new, from "Settings that cannot be used are named" of `settings-of-a-computer` | "The telling is off in settings that cannot be used" |
| The line on works that were not read leaves open whether an earlier reminder counts | "also not from an earlier text of this kind in the conversation", new, from the proposal, by which it is not known which works the session holds | "An earlier reminder in the conversation" |
| `what`, `progress`, `waits` and `next` at 300 characters, and what the line on the shortening says of the list | | "Texts that do not fit" |
| Names that alone have more than 10,000 characters | "only as many of the first ones as fit", new, from the limit that the requirement states | "More names than fit" |
| The standard error is empty when the works were read | | "What Claude Code gets" |
| The key in the line for the person and in the standard error | | "Works, a refusal and no server" |
| The other values of the record in one line | | "A text that looks like a line of the text" |
| Nothing of the telling is kept on the computer | | "What a telling leaves" |
| `hivemind hook remove` with a settings file that cannot be written | | "Two sessions are open" |
| The 5 seconds of the hook for its answer | | "A server that does not answer" |
| `take` without a value, while no session of a work is at work | | "Nothing is said of the taking" |
| The proxy, a redirect, the certificate and the key for the request of the hook | | "The hook on the way to the server" |
| The 5 seconds count from before the connection stands | | "An answer to the hook that does not come" |

Asked:

- none

Dropped:

- The numbers stand after the works, and also when the session holds none: shown by "A session that holds two works" and "A session that holds nothing".
- The 2 seconds for the companion: shown by "The companion is slow to begin".
- The settings are an object and hold no other key, and `folder` and `agent` of another form: shown by the scenarios of "Settings that cannot be used are named" in the main spec.
- What `remind` does with each value: shown under "A person turns the telling off with `remind`". What `answers` does: shown in the main spec `questions-of-a-session`.
- The key at a `GET /works` of a command: shown by "A session asks" in the main spec.

Not searched: the 9 scenarios and the sentences that this sorting added, the scenarios that it reworded, and the first sentence of "The reminder has at most 10,000 characters".
