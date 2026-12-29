# Design

## Context

At each start of a session the hook of `hivemind` asks the server which works the session holds, and hands Claude Code a text for the session, the reminder. When the works were not read, the reminder says that and why. The person at the screen sees nothing of the reminder.

The hook gives the person a line in one case today: the companion of the session did not begin. That line stands in the field `systemMessage` of the object that the hook prints.

After this unit the same field also holds the notice, a line on a record that could not be read because of something that the person has to mend.

What holds from before and is not opened here: the start of a session goes on whatever happens to the record; the hook asks once and does not try again; the computer keeps no copy of the record; no program of `hivemind` stays up when no session lives.

An earlier set of commands had such a line already. "The earlier commands" are these. "The filed design of the telling" is `units/filed/2026-12-30-tell-a-session-its-works/design.md`, and "the filed design of the leaving" is `units/filed/2026-12-30-let-go-of-the-works-of-a-left-session/design.md`. The first left to this unit to say which of the causes a person can do something about, and when not to repeat the line.

The levels are the architecture level, for what the hook, the server and Claude Code are to each other, the code level, and the content level, for the line that a person reads.

## Decisions

### The person is told what does not pass by itself

One rule decides: the person gets the notice when the cause stays until somebody mends it on this computer. The rest is told to the session alone, as today.

| Cause | Does it pass by itself | What the person can do | Who is told |
| --- | --- | --- | --- |
| No settings file | No | Write it, or take the hook out | Session and person |
| Settings that cannot be read or used | No | Correct the file | Session and person |
| No key, or a file of the key that cannot be used | No | Set the key | Session and person |
| 401 | No | Set the key that the server gave | Session and person |
| 404 | No | Correct the address, or set `remind` to `false` | Session and person |
| A status from 300 to 399 | No. `hivemind` follows no redirect | Correct the address | Session and person |
| No id of the session in the variable | No. It comes with the version of Claude Code | Install the newest release of `hivemind` | Session and person |
| The records of two works name the session | No | Begin a new session | Session and person |
| The records on the computer cannot be listed | No | Mend the folder | Session and person |
| No answer within 5 seconds | Yes | Nothing | Session |
| No connection, no such name, a certificate that is not trusted | As a rule | Nothing that this line could name. See below | Session |
| 403, 429, 5xx and each other status | As a rule | Nothing that this line could name | Session |
| 200 with an answer that is no list | Not known | Nothing that this line could name | Session |
| A place that the server could not read | Yes | Nothing | Session |

Reason: a line that asks for an act is read as long as each of its kind asks for one. The earlier commands gave the line for a missing address and a refused key alone, and rejected it for every failure, because failures of the service behind their record had lasted for hours, with 5xx and 403, and the line would have come at each start of those hours.

Without a network the person knows it anyway: Claude Code reaches its model over the same network, and no session gets an answer.

A server name that is not known can be a mistake in the address, and a certificate can be missing on the computer for good. The hook cannot tell the first from a computer without a network, and the second also comes from a network that puts itself in between until somebody signs in. A person meets both at the first `hivemind work take` after the settings were written, which the `README.md` has them run.

403 is left out although a server can answer it to a key that has no right, or to an address that it does not know. A proxy on the way answers it too, which is why the filed design of the leaving does not take it for 404.

Rejected:

- Each cause. See the reason above.
- The causes on the computer alone, without the answers of the server. A key that was taken back is the case that nobody on the computer did anything for, so nobody looks there.
- A line on a server that gave no answer for a long time. It needs a note of the last answer on the computer, and still names nothing to mend. `hivemind hook show` says what the last round met.

Cost:

- A server that is away for a day is not said to the person by `hivemind`.
- A mistake in the name of the server, or an address of a web page that answers 200 to everything, is told to the session alone. So is a mistake in the path at the one server that is built, which answers 403 to an address that it does not know, read in its code.
- A 404 while a server is being replaced brings one line that is not true a minute later.

### 401 is read as HTTP has it, and the contract promises nothing new

The contract of `requests-to-the-server` names no status for a key that a server does not know. It counts 401 as one of the other statuses. HTTP gives 401 the meaning that the credentials of the request are missing or not valid. The computer reads it so for the `GET /works` of the hook, and the contract says that it does.

Reason: the person has to mend the key in that case and in no other, and a server that follows HTTP answers so already. The one server that is built does, for a missing key and for one that it does not know, read in its code. A server that answers a key that it does not know with another status loses nothing: the session is told, as today.

Rejected: a sentence that has the server answer 401 at each request with a key that it does not know. It is right, and it is a change of the contract for each route, with no use on the computer beyond this one. It is a unit of its own.

Cost: something else on the way that answers 401 has the person look at the key without need. The status stands in the line.

### The notice comes at each start until the cause is gone, and nothing is kept

The hook keeps no note that the person was told. It gives the notice at each start but one after a compaction.

Reason: the causes that pass by themselves are out, so the line never comes for something that the person can do nothing about. What is left ends by one act, and `"remind": false` is an act too. Until then each new session is one more that works beside the record, so the line is as true and as needed as the first time.

A note of what was said would have to know who read it. A person has several terminals, and the first of them can be one at which nobody looks. A second terminal without the line would look as if the cause were mended. The note would also have to go when the cause goes, be shared by hooks that run at the same moment, and be written on a computer whose folder can be the very thing that is broken.

Rejected:

- Once for each cause, with a note in `~/.hivemind`. See above.
- Once a day. The same note, and a line that comes at a start that has nothing to do with it.
- Starts with `startup` and `resume` alone, as the earlier commands had it. After `/clear` a session with a new id begins, and a person can go on with `/clear` in one terminal for days. In a trial `/clear` emptied the screen, with the line of the start before, and the new line came. It costs one line for each conversation.

The compaction is left out because it is no beginning: the same session goes on, often without its person asking for it, and its last notice stands above. The cause could be new at that moment. The next start says it then.

An input that says no source counts as a start that gets the notice, as the filed design of the leaving has an input that cannot be read count as a start.

Cost: a person who knows the cause reads the line at each start. In a terminal of 110 columns the one on a key that is not taken has four rows.

### The line has its time, because the screen shows old ones again

Reason: Claude Code keeps the text of `systemMessage` in the conversation. In the trials a session that was resumed showed the lines of its earlier starts above its messages, and showed them also when the hook gave none any more. Without a time the person cannot tell whether the cause is still there.

The time is in UTC and has the form of `hivemind hook show` and of the reminder. Reason: one program writes a time in one form.

Rejected: the time of the place where the person is. It reads more easily, but Claude Code does not hand it over, and the program would have to read the time zones of the system for one line while its other outputs stay in UTC.

Cost: a person has to count the hours.

### The words of the notice

It says what happened, what that means, why, and what to do, in this order. The parts:

| Part | Text |
| --- | --- |
| What happened and what it means | `At 2026-12-30T03:12:05Z hivemind did not reach the record of works. This session does not know its works, and others do not see what it begins.` |
| No settings file | ``There is no /home/ada/.hivemind/settings.json. Write it as the README.md of hivemind says, or take the hook out: hivemind hook remove`` |
| Settings that cannot be used | The sentence that a command has for it, such as `/home/ada/.hivemind/settings.json lacks the key "server". Its value is <the form>.`, and `Correct that file.` |
| No key | `No key is set: there is no /home/ada/.hivemind/key. Pipe one in: <a command that prints the key> \| hivemind key set`, which is the sentence of a command |
| A file of the key that cannot be used | The sentence of a command for it, and `Set the key again: <a command that prints the key> \| hivemind key set` |
| 401 | `The server does not take the key of this computer (status 401). Set the one that the server gave it: <a command that prints the key> \| hivemind key set` |
| 404 and 3xx | `No record of works stands at the address in /home/ada/.hivemind/settings.json (status 404). Correct "server" there, or write "remind": false into it when your server keeps no record.` |
| No id of the session | `CLAUDE_CODE_SESSION_ID holds no id of a session of Claude Code. The newest release of hivemind may know this version of Claude Code.` |
| Two records | The sentence of a command for it, and `Begin a new session.` |
| Records that cannot be listed | The sentence of a command for it, and `Make it a folder that you can read.` |

"Others do not see what it begins" is true in each case of the table: a command of the session needs the same settings, key, id and records, and goes to the same server.

One cause is named, and it is the one of the reminder, also when two are there. The person and the session then speak of the same thing. Without settings and without a key that is the settings file, and the section of the `README.md` that the line sends to has the person set the key too. The earlier commands named both. Rejected here: the reader of the settings and that of the key would both have to run before either is told, for one case that the first start after a new computer brings.

The line is in English, like every other output of the program and its `README.md`, and like the two lines that a person reads from the hook today. One program speaks one language.

Rejected:

- The path of the program in the place of `hivemind`, as the reminder has it for the session of a work. The commands of the person have the short name everywhere, and the `README.md` puts the program into a folder of the `PATH`.
- The address in the line. It would help to see a mistake in it. An address can hold a path that is a secret of its server, and the line stands in the conversation from then on. The file is named.

### No value of the settings stands in the line

The notice names files and keys of the settings and no values, neither the key by which the computer speaks nor the address, and nothing that the server sent but its status.

The sentence that a command has for a settings file that is no object repeats a part of that file today: for a file that holds a text alone, `hivemind` prints `invalid type: string "k-3f9a", expected an object at line 1 column 8`. That was seen with the program as it is. Somebody who wrote the key into the wrong file would find it on the screen, and the reminder has it in the conversation. The sentence gets the line and the column alone, as the one on an answer of the server has them. It changes in its one place, so the commands, the runs and the reminder lose the value too.

### The notice stands under the line on the companion

When both are there, `systemMessage` has two lines. A trial showed them one under the other.

Reason: each says something else that does not work, and the cause of the two can differ. Rejected: one line for both. It would need a sentence for each pair of causes.

Cost: when one cause keeps both from working, such as a file in the place of `~/.hivemind`, the person reads of it twice.

### At other events nothing changes

| Event | What the person sees today | Why nothing is added |
| --- | --- | --- |
| A command of the session fails | In a trial `Ran 1 shell command · 1 failed`, without its text. The session reads the text and can say it | A cause that does not pass was there at the start already, and stands on the screen since then. A new one is said at the next start. A line for each failed command needs a hook at each call of a tool, which runs for every command of every session |
| The end of a session | The line of a leaving that was not told | It says what becomes of the works, and the filed design of the leaving decided for which causes. A missing key says nothing there, because no command could have held a work |

### Who gets it

The person who opened the session, by the rule with which the hook starts a companion. The session of a work in the background is told in its reminder, and nobody sits at its screen. When a person opened it at a terminal, that person gets the notice.

Whether a bridge shows `systemMessage` on another device is not known. The field is given there too, and nothing is lost when it is passed over.

### `remind` turns it off, and `take` does not

`remind` is about what a start says of the record. A person who turned the telling off reads nothing of the record in any session, so a record that is out of reach is no news either. A key of its own is not added: nobody has asked for the reminder without the notice.

With `take` as `true` the same settings and the same key also keep the computer from taking work. The notice does not say that, because `hivemind hook show` does, and with `take` as `false` it would not be true.

### A server and a program of different ages

| Program | Server | What happens |
| --- | --- | --- |
| Before this unit | Any | The person reads nothing, as before |
| With this unit | Answers 401 to a key that it does not know | The person reads that the key is not taken |
| With this unit | Answers such a key with another status | The session alone is told, as before |
| With this unit | Keeps no record and answers 404 | The person reads it at each start until `remind` is `false` or the server has one |
| With this unit | Keeps no record and answers another status, such as 403 | The session alone is told, as before |
| A program that knows fewer keys of the settings than the file has | Any | The person reads which key it does not know |

A person who added the hook for the taking of work alone, with a server without a record, meets the line with the new version. It names `"remind": false`, and that stops the two lines that each of their sessions gets today as well.

### No model and no proof

The hook reads a cause and prints a line. It keeps nothing, sends nothing more, and no order of two processes changes the line. The choice of the causes is a list, and the scenarios break each row of it.

## What later units need

| Unit | What it needs from the server | What is ready after this one |
| --- | --- | --- |
| A server says at each request that it does not know the key | The promise in the contract: 401 to a key that it does not know, at each route, and to nothing else | The computer reads 401 so at `GET /works` |
| A server says that it keeps no record, apart from an address that is wrong | A status or a word of its own for the first, and 404 to an address that it does not know, where the one server that is built answers 403 | The line on 404 names both |
| A line on a server that has given no answer for long | Nothing | Nothing. It needs a time on the computer, and a reason why the person is to know it |

## Details

### The modules

| Module | What it gets |
| --- | --- |
| `notice_for_a_person` | New. Which causes a person is told, and the line for each |
| `input_of_a_hook` | Whether a start came with a compaction, beside the event and the reason |
| `settings` | The sentence on a file that is no object, without a part of the file |
| `answer_of_a_hook` | Two lines for the person, one under the other |
| `main` | The cause goes to the reminder and to the notice. Until now it is made into a text for the reminder at once |
| `leaving` | Its way to end a cause with a full stop moves to `one_line`, where the notice can use it |
| `own_folder`, `own_path` | The sentences on a `HOME` that names no folder and on a path of the program that cannot be read. `main` had them, and now the commands, the reminder and the notice share them |
| `key` | The command that sets a key stands once, for its own sentences and for the notice |
| `tell` | It reads the settings and the key by itself again. The hook reads each apart, since the notice says another thing for each |

`reminder` does not know the notice, and `notice_for_a_person` knows neither the hook nor its output.

### What no scenario states

The build settles these:

- When `HOME` names no folder, the companion did not begin and the record was not reached for the same reason. Both lines come, each with the sentence on `HOME`.
- When the path of the program itself cannot be read, the reminder of the session of a work is not made. It counts as a cause on the computer.
- A name of a key in the settings that is very long is given whole.
- A line feed in a path stands as a space in the notice, and other control characters are left out.
- A key that stands twice in the settings is told by its line and column, and not by its name. The sentence on a file that is no object covers this case too, and it holds no part of the file.

### The `README.md`

- "What a session is told at its start": when a line on the screen comes, that it comes until the cause is gone, that a resumed session shows old lines again with their time, and that `"remind": false` turns it off.
- "Setting a computer up" stays the place that the line for a missing settings file means.

## How it is to be checked

- The scenarios, with a server, settings and processes of the test. No test starts Claude Code.
- With Claude Code at a terminal and the program as it was built: a session without a key, the same after `hivemind key set` and `claude --resume`, one with a server of the trial that answers 401, and one with `"remind": false`. What the screen shows is looked at, and the old line after the resume.
- `hivemind hook run` with a key that the server that is built does not know, once.

## What the trials showed

Claude Code 2.1.358 on macOS, on 2026-12-30, with a folder of settings of its own, a hook of the trial that printed `systemMessage` beside a text for the session, a terminal of 110 columns whose output was recorded, and in the place of the model a program that answered each prompt with one word. Each case ran once.

| What was done | What was seen |
| --- | --- |
| A new session, `--resume`, `--continue`, `--fork-session`, `/clear` and `/compact` | The line on the screen each time, after `SessionStart:<source> says:` |
| A line of 180 characters | Three rows for the first case and two for others, broken between words |
| `--resume` of a session that had been resumed before | The lines of its two earlier starts too, each where it stood in the conversation |
| `--resume` after the hook stopped giving the line | The old lines, and no new one |
| A line feed in `systemMessage` | Two lines, one under the other |
| What the program in the place of the model got | The text for the session, and in no request the line for the person |
| A command that the session ran and that ended with 1 and one line on its standard error | `Ran 1 shell command · 1 failed`, and not the line |

With the program of the commit before this unit, a server of the trial and one run for each cause: the reminder named each cause of the first table that was tried, and `systemMessage` was there only when `~/.hivemind` was a file. Tried were no settings file, a key that does not exist, a file that is no JSON, one that is a text, one that cannot be read, an address with a user, no key, a file of the key that holds none, no connection, a name that is not known, 401, 403, 404, 307, 500, 200 with a web page, an id of another form, and a file in the place of `~/.hivemind`.

In an earlier trial of others with Claude Code 2.1.346 the line did not come on the screen after `--continue`. With 2.1.358 it did.

With the program as this unit built it, in the same setting and once for each case. Each request to the program in the place of the model was searched for the notice, and none held it.

| What was done | What was seen |
| --- | --- |
| A session without a key | The notice, in four rows, after `SessionStart:startup says:` |
| `--resume` of that session after `hivemind key set` | The old notice with its time above the first message, and no new one. The server got the `GET /works` of the start |
| A session while the server answers 401 | The notice, in four rows, with the status and `hivemind key set` |
| A session with `"remind": false` while the server answers 401 | No line, and no `GET /works` |

## The questions of the design levels

| Level | Question | Answer | Where it is checked |
| --- | --- | --- | --- |
| Code | Is the responsibility clear? | `notice_for_a_person` gets a cause and a time and gives a line or none. It asks nothing and prints nothing | "The key is not taken", "A server that is not well" |
| Code | Are different reasons to change kept apart? | What Claude Code calls a start is in `input_of_a_hook`, which causes a person mends in the notice, and the words of a cause where the cause is found | "Each thing that brings a start" |
| Code | Are external values kept apart? | The source of the input is read once into two cases, and the status of the answer into three | "Each thing that brings a start", "Each status" |
| Code | Does success also hold on the combined path? | One cause goes to the session and to the person | "The reminder beside the notice" |
| Architecture | Who owns the data and the rules? | The server owns whether it takes a key, the computer whether its settings can be used | "Each status", "Settings that cannot be used" |
| Architecture | Do the dependencies point in the intended direction? | The notice knows the causes, and the settings, the key and the requests do not know the notice | "What a notice leaves" |
| Architecture | What is compatible? | The table under "A server and a program of different ages" | "No record at the address" |
| Architecture | How far does a partial failure reach? | The notice changes neither the start, nor the reminder, nor the companion | "The reminder beside the notice", "Both are there" |
| Architecture | Is something of its own put right in silence? | No. The notice says it | "The computer cannot ask" |
| Content | Does the message say what happened and what the user can do? | Yes, in this order, and a status stands behind its sentence | "The key is not taken" |
| Content | Which words does the text use? | "The record of works", "session", "key" and "holds" as in the reminder and the `README.md` | "The key is not taken" |

## Risks

- A later version of Claude Code can stop showing `systemMessage` at a start. The documentation calls it a message that is shown to the user, and names no list of the events at which it is.
- The variables and the option by which a session of a person is known are in no documentation, as the filed design of the telling says.

## Not verified

- No request was sent to a real server. What stands here of the one that is built was read in its code.
- A session through a bridge, an extension of an editor and the app were not tried, so it is not known whether they show the line.
- `/resume` inside a session, `/branch` and an automatic compaction were not tried.
- What the line does in a terminal narrower than 110 columns was not tried.
- That the newest release of `hivemind` helps when Claude Code no longer gives its id is a guess about a later release. The line says "may".
- Nothing was tried on Linux.

## Scenario review

13 requirements with 37 scenarios were searched by one run, which read them and ran nothing. It returned 77 clauses, 13 of them not shown or shown in part, and 4 behaviors.

Ended: 2026-12-29T22:14:37Z

Cut:

- "The notice stands under the line on the companion" of `telling-a-person-what-to-mend`: the scenario on a compaction joins two requirements and stays, because the compaction takes one of the two lines away. It is renamed "A compaction leaves the line on the companion alone", and its condition is written out
- The other requirements of `telling-a-person-what-to-mend` and the added one of `requests-to-the-server` stayed as they were written
- The modified requirements stayed whole, with each scenario of the main specs under its name

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| The time and the first two sentences for each other cause than 401 | | "How each notice begins" |
| What the cause is, without a key, without an id and with two records | | "No key", "A session that is not known" |
| Two more statuses of a redirect | | "No record at the address" |
| The folder is to be one that the person can read | | "A session that is not known" |
| Without settings and without a key the notice names the key first, and the settings at the next start | "The cause is the one that the reminder names", new, from the proposal, by which the line names the cause and one thing to do | "Neither settings nor a key" |
| A file that cannot be read is told as one that is to be corrected, without the cause of the system | The table names that cause for the settings and for the key too, new, from the same sentence | "Settings that cannot be used", "No key" |
| Other words of a body, the body of a 404, and other headers | | "Words of the server" |
| A key that stands as the name of a key in the settings | "As a value" is added to the sentence, because the notice names the key of the settings that is at fault | "Values in files that cannot be used" |
| The output with a line for the person, and the same reminder with it and without it | | "A line for the person beside it" of `telling-a-session-its-works` |
| With a file in the place of `~/.hivemind`, the second line sends the person to a settings file that cannot be written there | "On a folder of the records that cannot be read", from the cause of the reminder in this case | "The companion cannot begin" |
| 300, 304 and 399, no answer, and 200 without a list | | "Each status", "An answer that is not there" of `requests-to-the-server` |
| Headers that speak of the key | | "A header that speaks of the key" |
| 401 with an answer that does not end or is too large brings no notice, and nothing says so | "An answer that is not whole within the 5 seconds counts as none, and one above 1,000,000 bytes as another one", new, from "The rules on a request hold for the record" of the main spec, by which an answer has arrived when it is whole | "An answer that is not there" |

Asked:

- none

Dropped:

- The hook waits for the companion for 2 seconds at most: shown by "The companion is slow to begin".

Not searched: the 6 scenarios and the sentences that this sorting added, and the scenarios that it reworded. After the search the first two sentences of the notice were made shorter with the same meaning.
