# Design

## Context

The hook of `hivemind` starts a companion for each session of Claude Code that a person attends. The companion lives beside the process of the session, looks every 10 seconds whether it is there, and takes work in rounds. It tells the server nothing of its own session. The server hears of such a session only by its commands on the record of works.

After this unit a sign goes this way:

1. The companion looks and finds the process there. When a round is due, it makes the round.
2. It reads the list of the sessions, `claude agents --json`, or what another companion read of it within the last 5 seconds.
3. It finds its process in the list, and with it the id of the session and its state.
4. When the state or the session is another than in the last sign, or 5 minutes went by, it sends `POST /sessions/<session>/sign` with one word.
5. When a look finds the process gone and the list names the session with no other process, the companion sends the word `gone` and ends.

What holds from before and is not opened here: nothing of `hivemind` stays up without a session; whether a session lives is told by a process that lives beside it, and not guessed from the time that went by; the computer asks outward only; the server owns the rules and the record; the watcher of a session that was started for a work sends its heartbeats.

An earlier set of commands had such signs already. "The earlier commands" are these. "The filed design of the hook" is `units/filed/2026-12-29-take-work-while-a-session-is-open/design.md`, "the filed design of the leaving" is `units/filed/2026-12-30-let-go-of-the-works-of-a-left-session/design.md`, and "the filed design of the commands" is `units/filed/2026-12-29-hold-a-work-from-a-session/design.md`.

## Decisions

### The state comes from the list of the sessions, and from no further hook

`claude agents --json` prints for each session with a process its `pid`, its `sessionId` and its `status`. The documentation of Claude Code calls this the supported way to read the state of a session from outside, and says to ask again and again ([agent view](https://code.claude.com/docs/en/agent-view), read on 2026-12-30). `hivemind` reads this list already to find the process of a session that it started, and its settings name the program.

Reason: the list and the hooks were compared in one trial, with the hooks `UserPromptSubmit`, `Stop`, `StopFailure` and `Interrupt`. The list followed each begin and each end of a turn within 0.7 seconds, and it knows what these hooks do not say:

| What happens | The four hooks | The list |
| --- | --- | --- |
| Claude asks for a permission, or gives a choice, in the middle of a turn | Nothing. The turn goes on | `waiting` |
| Claude ended its turn, and a helper or a command that it started runs in the background | The turn ended | `busy` |
| A hook for `Stop` sends Claude back to work | The turn ended, and nothing says that it goes on | `busy` |
| A prompt is given while a turn goes on | A begin in the middle, and two ends | `busy` until the last end |
| The process is killed | Nothing, so the turn goes on for good | No entry |
| The person interrupts while Claude Code is exiting | By the documentation, nothing | No entry |

It also needs no change of the settings of Claude Code. Whoever has the hook gets the signs with the new version, and gives no `hivemind hook add` again. Nothing is written at a turn, and nobody waits at the prompt.

Rejected:

- The four hooks, which write the begin and the end of a turn into a file that the companion reads. That is how the earlier commands did it. Besides the table, a person waits for two of them: with a hook of 3 seconds the model got the prompt 3 seconds later, and a prompt that was given after an answer began 3 seconds later. An end that no hook told leaves a turn that goes on until the next prompt.
- `Notification` with `permission_prompt` as a fifth. In a terminal it comes after about 6 seconds without a key, and nothing says that the question was answered.
- The files under `~/.claude/sessions`. They hold the state and the time of its last change, and could be read without a program. The documentation does not name them.
- The transcript of the session. Its form is not documented either, and it says nothing of a question on the screen.

Cost: a program is started again and again, which the decision on the shared reading bounds. `busy` also stands for a program that Claude started in the background and that goes on without an end, such as a server for development. Such a session is told as working while it waits for its person. The list says nothing by which the two can be told apart. In one minute on a computer with 15 open sessions, whose turns were also noted by hooks, the two agreed in 168 of 180 looks. In the other 12 a turn had ended and work of the background went on.

### The companion sends the signs

Reason: it is there for each session that a person attends and for no other, it lives as long as the process, and it sees that the process is gone. So the three things that a sign needs are there without a further process: which sessions are attended, that the session lives, and that it ended. The same rule as for the taking of work keeps out a run of `claude -p`, a session in the background and one in the cloud, and lets in one through a bridge. The list cannot do that, because it gives a run of `claude -p` the same `kind` as a session at a terminal.

A session that `hivemind` started for a work gives no sign. Its watcher sends a heartbeat every minute, and at the server it has the name of its work. A companion whose process or session stands in a record is silent. Cost: a person can resume such a session at a terminal after its work ended. It has no watcher then, and the server hears of it by its commands alone, as today. Its commands name it by the identifier of its ended work, and not by its id, so a sign would have to do so as well. That belongs to the unit that tells the state of the sessions of works.

Rejected:

- One process for the signs of all sessions. It would outlive the session that started it, or its end would leave the others without one, as the filed design of the hook says.
- The hook, which sends the sign itself. A person would wait for the server at each turn, or the requests of two hooks could arrive in the wrong order.
- The state in the heartbeats of a watcher as well. Nobody attends such a session, and none of the three things that this unit is for needs it. A server passes over a field of a heartbeat that it does not know, so it can come later.

### The sign comes after the round, in the one thread that the companion has

Reason: a round is due at most every 30 seconds and mostly costs one request. The companion stays a loop that does one thing after the other, and no two parts of it can meet. The promises on the time of a round are measured from the round before, and the sign after it does not delay a round that is answered.

Rejected: a second thread for the signs. It would tell a change also while a round starts a session. That happens once for each work, and the thread would bring an order of two requests that nobody controls.

Cost: a change that falls into a round is told after it. A round takes up to 30 seconds for an agent that starts slowly, 10 for each request that gets no answer, and up to a minute when it waits for a command of a session. With a server or a list that does not answer, a look lasts up to 20 seconds longer, and the next round of this companion begins later by as much.

### Four words, of which one is the end

| Word | What it means | From the list |
| --- | --- | --- |
| `working` | A turn goes on, or something runs in the background that Claude started | `busy` |
| `asking` | Something on the screen waits for the person | `waiting` |
| `idle` | Claude waits for the next prompt | `idle` |
| `gone` | No process of this session is there | None: the companion saw it |
| None | The session lives, and what it does is not known | Another word |

Reason: `asking` and `idle` both wait for the person, and the difference decides whether somebody has to look now. A question holds up work that is half done. The words are those of `hivemind` and not those of the list, because `sessions` can name the program of another agent, and because `waiting` would be read as waiting for a prompt. A word that a later version of Claude Code adds makes no session silent.

Rejected:

- The times at which the last turn began and ended, from which the server concludes the state. The earlier commands sent them, because the hooks give times. The list gives a state, and a state needs no comparison and no clock of the computer.
- What is waited for, such as a permission. The list says it, and no one asked for it.

### The end is told

Reason: the companion sees within 10 seconds that the process is gone. Without a word on it the server would learn it by silence, and would show the last state until then: a window that was closed in the middle of a turn would work for 15 minutes more. With it, silence has one meaning left: the computer is not heard.

The companion asks the list before it says so, and leaves out each process in it that is not there, because a list can still name one that has just ended. The session can go on in another process, when it was resumed in another window before this one was closed. The sign is sent once. When it is lost, silence is what remains.

The companion lives at most 20 seconds longer for it, 10 for the list and 10 for the request. Nothing of `hivemind` stays up without a session but for this one word.

It is a word on the process and not on the works. What a server does with it is in the contract: nothing of the works changes.

Rejected: to send the end from the hook at `SessionEnd`. It does not run after the signal 9, and Claude Code waits for it.

### A change at the next look, and every 5 minutes without one

| Number | Reason |
| --- | --- |
| 10 seconds between looks | The one of the companion |
| 5 seconds as the age of a shared reading | With the look it makes 15 seconds, the time that the earlier commands took |
| 300 seconds between two signs without a change | A change and an end are told by themselves. So this one only keeps the silence of a computer apart from a session that stays as it is, and puts right a sign that arrived late. With 15 minutes as the silence of the server one of them can get lost |
| 60 seconds after a sign that was not taken | A server that is away for a moment has the state a minute later. One that is away for long, or does not know the request, gets one request a minute for each open session |

The numbers are a judgment and were not measured. The 300 seconds are counted by the time of the day with `is_time_for_a_round` of `hivemind-rules`, which has a proof, for the reasons that the filed design of the hook gives for a pause.

Rejected:

- A sign every minute, like a heartbeat. A heartbeat renews a hold that ends, and there is none here.
- A pause that grows while the server fails, as between rounds. It would be one more state for each companion, and the requests of a person with ten sessions are ten a minute.
- `Retry-After`. The server can answer a sign that it does not want with 200 and keep nothing.

### The open sessions share one reading of the list

Each companion could start the program itself. One run took 0.08 seconds of a processor and 110 megabytes, on a computer whose owner had 15 sessions open. That would be 90 runs a minute, 12 percent of one processor, for nothing that changes. So a companion that reads the list keeps what it read in `~/.hivemind/listed.json`, and another one goes by it when it is at most 5 seconds old:

```json
{ "at": 1798590682000, "sessions": [{ "process": 70370, "session": "f06b9564-ce5c-4a33-83f4-94fa9bf3be6f", "state": "working" }] }
```

`at` is the time of the day in milliseconds at which the program was started. The file is written beside its place and renamed onto it. It needs no lock: two companions that look at the same moment both start the program, and each of the two readings is true. A companion looks every 10 seconds and takes nothing older than 5, so it never goes back behind a reading that it used.

A reading that does not name the process of the companion is not used. Two sessions with two folders of Claude Code, `CLAUDE_CONFIG_DIR`, are in two lists, and each of them then starts the program for itself. So does each session while the program fails, because a failure is not shared: it would keep a session silent for a fault of another folder.

Rejected:

- No sharing. It is one file less, and costs what the paragraph above says on the computers for which these signs are made.
- One companion at a time that reads and tells for all. A lock would have to say which one, a slow server would hold up every session, and the end of that companion would have to be noticed.
- A longer time between two readings. A person who looks at the web would see a state that ended half a minute ago.

### Without the list nothing is told, not even that the process lives

Reason: the process alone does not say which session is in the window. After `/clear` a sign for the session before would say that it lives, which nobody saw. What failed stands in `hivemind hook show`.

Rejected: the id that the hook had at the start, as a second source. The two would differ after `/clear`, and then one of them has to win.

### It is on, and one key turns it off

`signs` is `true` without a word in the settings.

Reason: the earlier commands, whose signs these replace, sent them without a setting, and `remind` is on without a word in the same way. A person who set a server, a key and the hook did so to have the works of the computer seen there. The server gets the id of each session already, at its start, at its end and with each command, and the hook has told the first three of these without a key of the settings. The sign adds one word and nothing of what was written. With the setting off by itself, most sessions would show nothing, and somebody who looks at the web could not tell a computer that is off from one whose person never heard of the setting.

Rejected: `false` without a word in the settings. It is what `answers` has, which sends what a session asks and lets the web allow it. What speaks for it here is that the hours of a person's work are told to a server by a new version, without a question. The release has to say it, `hivemind hook add` says it, and the contract asks a server to keep the last state alone.

Rejected as well: no key at all, with `hivemind hook remove` as the only way. It would take the reminder and the taking of work away too.

Cost: a program of an earlier version refuses settings with `signs` and names the key.

### What the server may conclude

The rules are the server's, and the contract says what the computer means:

- `gone` and silence take no work from a session. Reason: a closed window, a killed process and a computer that was started again do not say that a work was given up. The session comes back under the same id. The filed design of the leaving decided this for the end of a session, and a restart of a computer would otherwise let go of all its works at once. A person who wants the work asks for it by its name.
- After about 15 minutes without a sign the server says when it last heard of the session, and no longer that it works, asks or is idle. Reason: the state is as old as the sign, and a computer that sleeps cannot say so. `gone` holds until the next sign comes, because nothing follows it by itself.
- It keeps as little as it shows. A server on whose page only the holder of a work is seen needs nothing of a session without one, and one whose reader does the same for a question and for the end of a turn needs one word for both. The computer sends all of it, because it does not know what a server shows.

### Orders that can meet

| What meets | What becomes of it |
| --- | --- |
| The person leaves with `/exit` while the companion sends a state | The leaving lets go of the works. The state arrives after it and says that the session is there. The process ends, and `gone` follows within 17 seconds. The works stay free |
| `/clear`, and the works pass on to the new session | The signs change no holder. `gone` of the session before and the first sign of the new one come at the next look, before or after the request that passes the works on |
| A session is resumed in another window while the companion of the first one says `gone` | When the list named it already, no `gone` is sent. When it was resumed after that reading and its first sign overtakes `gone`, the server shows it as gone until the next change, or for 5 minutes |
| A sign was given up after 10 seconds and arrives late | The server shows the older state until the next sign, a minute later |
| Two windows on one session | Both companions read the state from all processes of the session, and send the same |

None of them lasts: each is put right by the next sign or ends with the silence. None of them touches a work.

### No change of a model, and none new

`models/accompanying.qnt` shows what several companions and a run do with the locks, the pause and the records. A sign takes no lock, writes none of these files, and comes after the round. So no order of the model changes. What the signs share is one file that each writer replaces whole, and what can go wrong between their requests is the table above, which ends by itself in each row. The filed design of the leaving decided so for its request on the same ground.

### What becomes of the special cases

| What happens | What the server gets |
| --- | --- |
| A message in the queue, a finished task in the background, a wakeup, `/loop` | `working` as long as the list says `busy`. These turns have no person who begins them, and the list shows them like the others |
| A turn that is shorter than the time between two looks | Often nothing |
| `/clear`, `/resume`, `/branch` in a window | The signs of the session that the window then has |
| `/background` | `gone` of the session, whose work goes on under a new id in the background, where nobody attends it |
| A computer that slept | At the first look after it a sign, when 5 minutes went by or the state changed |
| A session whose process was paused with SIGSTOP | The state that it had. The list goes on giving it |
| The companion was killed | Nothing, until the hook runs again at the next start, `/clear` or compaction of the session |

### A server and a program of different ages

| Program | Server | What happens |
| --- | --- | --- |
| With signs | Without | Each open session sends one request a minute, which is refused. `hivemind hook show` says with which status. Nothing else changes |
| Without signs | With | The server hears of the session by its commands alone, as today, and shows no state |
| An open session during the update | Either | Its companion is the one of the version before until the session ends or is resumed in a new process |

So the two can come in either order. The server first is better, because no request is then sent in vain.

## What the server has to build

For a person who builds a server. The spec `requests-to-the-server` has the form, and its Purpose what a server does with a sign request. This is what stands behind it, and what was found lacking in the one server that is built, by reading its code:

| What | What it does today | What it needs |
| --- | --- | --- |
| The request | It answers an address that it does not know with 403 | `POST /sessions/<session>/sign` with the four words, `{}` and a word that it does not know |
| The state of a session | It keeps when the last turn began and when the session last worked, and concludes whether a turn goes on | The last state as it was told, with the time of its arrival. `asking` and `gone` have no place in two times |
| A command of a session | It counts as the time at which the session last worked, which ends a turn | It changes no state. A session gives its commands in the middle of a turn, so each would turn `working` into its opposite until the next sign, up to 5 minutes later |
| A heartbeat | It is a sign with no word on the turn | Nothing |
| A leaving | It makes the session one that its person left, and the next sign makes it one that is there | The same, but `gone` does not make it one that is there |
| The tie to a computer | The first command ties the session, and another computer is refused with 409 | The same for a sign request of a session that holds a work. For one that holds none it can keep nothing, not even the computer. A session that is named by the identifier of a work gives none, and one that comes can be refused with 409 |
| The page | It shows a session as stopped when its last sign is older than 15 minutes | The states in words that a person reads, with one word or two for `asking` and `idle`, `gone` at once and until the next sign, and for the others after 15 minutes when it was last heard of |
| The state of a holder in `GET /works` | `alive`, `silent` or `left` | Nothing. A session needs no more to know whether somebody is at a work. Another word is allowed there already |

A session that a person opens and that holds nothing gives signs too. The server keeps one row for it, with the id, the computer, the last state and its time, or answers with 204 and keeps nothing until the session has a work. The contract allows both. The second shows a state 5 minutes late for a session that takes a work and stays as it is.

## What later units need

| Unit | What is ready after this one |
| --- | --- |
| The state of a session that was started for a work | The reading of the list, and the words. The watcher would read the list as a companion does, and put the word into its heartbeat. For one that a person resumed after the end of its work, the companion would send the sign under the identifier of the work |
| What a session asks, on the web | The state `asking`. For sessions of works the questions are there already |
| Signs of a session of another agent | A list in the form of the one of Claude Code, from the program that `sessions` names |

Two open units meet this one:

- `pass-on-the-works-after-a-clear` changes the Purpose of `requests-to-the-server`, as this one does, and adds `POST /sessions/<session>/follow` beside the sign request. The one that is filed later writes its delta on the text that stands then. A sign request and a following do not depend on each other.
- `tell-the-terminal-the-work-of-its-session` shares no requirement with this unit and sends no request. Both change `hivemind hook run` or what it starts, at different places.

## Details

### The modules

| Module | What it gets |
| --- | --- |
| `companion` | After each look of the rounds the look for a sign, and at the end of the process the word on it |
| `signs`, new | Whether a sign is due, which one, and what became of it. It keeps the last sign in memory |
| `list_of_sessions` | From the same run of the program also the id and the state of each process. The watcher and the start of a session go on reading `id` and `pid` |
| `shared_reading`, new | `~/.hivemind/listed.json`: used, or read anew and written |
| `last_sign`, new | `~/.hivemind/sign.json`: the time and what the sign met, for `hivemind hook show` |
| `requests` | `POST /sessions/<session>/sign`, whose status alone is read |
| `settings` | The key `signs` |
| `asking` | The line `signs` of `hivemind hook show`, beside the one on the last round |

Whether a record names the process or the session is asked of `record` and `session_of_a_command`, which have it for the rounds and for the commands.

### The `README.md`

- "While Claude Code is open": that the server learns whether each session works, asks, waits or is gone, with `"signs": false` beside it, and the line `signs` of `hivemind hook show`.
- What is kept on the computer: `listed.json` and `sign.json`. What leaves it: the id of the session and one word, about every 5 minutes and at each change, also for a session without a work.
- The table of the commands: `hivemind session accompany` also tells how its session is.

## How it is to be checked

- The scenarios, with a server, a program of the list, settings and processes of the test, and the clock of the companion that goes faster, as the tests of the companion have it. No test starts Claude Code.
- A test for "The companions of a computer read the list together" is seen to fail with a companion that never uses the reading of another one.
- With Claude Code at a terminal, a server of the trial and the built program: a turn, a question for a permission, an error of the API, Escape, `/clear`, a second window on the same session, a closed window and a killed process, each with the signs that arrived and their delay.
- A session through a bridge, with an app on another device: its signs while it works and after the app was closed.
- The processor time of the companions of several open sessions over some minutes.

## What the trials showed

Claude Code 2.1.358 on macOS, on 2026-12-30, at a terminal that a program held, with a folder of settings of its own and a program in the place of the model, which answered as each prompt told it. A hook of the trial wrote the time of each event. Beside it the list was read about every 0.25 seconds. No part of `hivemind` took part, and each case ran once.

| What was done | What the hooks gave | What the list gave |
| --- | --- | --- |
| A turn of 5 seconds | `UserPromptSubmit`, then `Stop` | `busy`, then `idle` |
| A second prompt in the middle of a turn | `UserPromptSubmit` at once, a `Stop` for each of the two | `busy` until the second end |
| Escape in a turn | `Interrupt`, no `Stop` | `idle` |
| The API answers with an error | `StopFailure` | `idle` |
| A question for a permission, answered with yes | `Notification` after 6.6 seconds, `Stop` at the end | `waiting` with `permission prompt`, `busy`, `idle` |
| The same, answered with Escape | `Interrupt` | `waiting`, `idle` |
| A choice between two options | The same as for a permission | `waiting` with `input needed`, `busy`, `idle` |
| A command of the person after `!` | `Stop` alone | `busy`, `idle` |
| A command, and a helper, in the background | `Stop` at once with one task in `background_tasks`. At the end of the task `UserPromptSubmit` and `Stop` | `busy` from the prompt until the turn after the end of the task |
| A command of 45 seconds in the background, with a turn beside it | A begin and an end for each turn | `busy` for the whole time |
| A wakeup in 60 seconds | `Stop` with one entry in `session_crons`, and after the time `UserPromptSubmit` and `Stop` | `idle` until the wakeup, then `busy` and `idle` |
| A hook for `Stop` that sends Claude back to work | `Stop` twice, 6 seconds apart | `busy` until the second |
| A menu, `/model` | Nothing | `waiting` with `dialog open` |
| `/clear`, `/resume` with another id, and `/branch` | An end and a start with the new id | The same `pid` with the new id |
| `/background` | An end with `prompt_input_exit`, and a start of a session with another id | The entry goes, and another one with `kind` `background` comes |
| `--resume` of an open session in a second terminal | A start `resume` | Two entries with one `sessionId`, each with its own `status` |
| SIGSTOP in a turn, for 3 seconds | Nothing | `busy` as before |
| The signal 9 in a turn | Nothing | No entry one second later |
| The terminal was closed | `SessionEnd` with `other` | No entry |
| `claude -p` | `CLAUDE_CODE_SESSION_ATTENDED` was `0`, else the same events | `busy`, with the `kind` `interactive` |
| Hooks of 3 seconds | The model got the prompt 3 seconds after it was given. The next turn began after the hook of `Stop` had ended. After Escape it began while the hook of `Interrupt` ran | `busy` until the hook of `Stop` had ended |

One run of `claude agents --json` took 0.05 to 0.06 seconds, 0.08 seconds of a processor and 110 megabytes at its highest, three times, on a computer with 10 processors and 15 open sessions. An earlier measurement under load took 1.5 to 2.8 seconds, as the filed design of the hook says.

The built program with the same version of Claude Code, in the same surroundings and with a server of the trial, each case once where nothing else is said:

| What was done | The signs that arrived, with the time after it |
| --- | --- |
| A session was opened, ten times | The first after 0.2 to 0.6 seconds, `idle` in eight cases. In two it was `{}`, because the list gave no `status` yet, and `idle` came 10 seconds later |
| A turn of 25 seconds | `working` after 10.3 seconds, `idle` 5.5 seconds after its end |
| A question for a permission, answered with yes | `asking` after 5.3 seconds, `idle` 1.0 second after the answer |
| An API that answers with an error at once | None, because the turn was over between two looks |
| Escape in a turn | `idle` after 1.1 seconds |
| `/clear`, twice | `gone` of the session before and `idle` of the new one, after 2.1 and 10.1 seconds |
| `--resume` of the open session in a second window, with a turn there | `working` from both companions after 1.9 and 3.6 seconds, `idle` from both 2.1 and 3.6 seconds after its end |
| One of the two windows was closed | None |
| The terminal was closed, six times | `gone` after 2.8 to 7.2 seconds |
| The signal 9, in a turn and at the prompt | `gone` after 4.3 and 5.0 seconds |
| Five sessions open for 5 minutes | One more sign of each, 300 to 302 seconds after the one before. The program of the list ran 50 times, with 0.06 seconds of a processor each. With the companions that is 1.1 per cent of one processor for all five |

## The questions of the design levels

| Level | Question | Answer | Where it is checked |
| --- | --- | --- | --- |
| Code | Is the responsibility clear? | `signs` decides what is told, `shared_reading` gives what the list says, `requests` sends it | "A turn begins, asks and ends" |
| Code | Are different reasons to change kept apart? | What Claude Code calls a state is in the module of the list, and what the server calls it in the request | "Each word" |
| Code | Are external values kept apart? | An entry of another form is passed over, another word gives no state, and a file that was broken is read anew | "Other entries of the list", "What was read cannot be used" |
| Code | Does success also hold on the combined path? | A round and a sign run one after the other in one look | "A round is due at the same look" |
| Architecture | Who owns the data and the rules? | Claude Code owns the state, the companion that the process is there, the server what is shown and who holds a work. When the state of the list and the process differ, the process wins at the end | "The session goes on in another process" |
| Architecture | Do the dependencies point in the intended direction? | The companion knows the signs. The rounds, the watcher and the commands know none | "The signs do not hang on the taking of work" |
| Architecture | What is compatible? | The table under "A server and a program of different ages" | "A server that takes no signs", "Nothing is said of the signs" |
| Architecture | How far does a partial failure reach? | A list or a server that fails costs the state of the session on the web, and no work, no round for longer than 20 seconds and no session | "Each fault of the list", "The end is not taken" |
| Architecture | Is something of its own put right in silence? | The sign every 5 minutes puts right one that arrived late. It is kept for the silence of a computer, and `hivemind hook show` names the last sign that was not taken | "The server takes signs again" |
| Content | Does a message say what happened, what it means and what to do? | The line `signs` gives the time and the cause, in the words that a run has for it | "What the signs met" |

## Risks

- The word `busy` of a session with a program in the background can be changed by a later version of Claude Code, in either direction. The signs follow it.
- The signs hang on the variables by which the hook knows an attended session. They are in no documentation. The filed design of the hook has that risk.
- The documentation says that a running session can be missing in the list when several computers or containers share the folder of Claude Code. Its companion then sends nothing, and `hivemind hook show` says that the list does not name the session.

## Not verified

- A session through a bridge was not tried. The hook starts a companion for it by the filed design of the hook. Whether the list names it, and what state it gives while the app is closed, was not seen.
- A computer that slept, `/compact`, `/loop`, a wait for the limit of an account and a question of an MCP server were not tried.
- No request was sent to a real server. What stands here of one was read in its code.
- Nothing was tried on Linux.
- How long a program in the background keeps `busy` was seen for 45 seconds.

## Scenario review

24 requirements with 68 scenarios were searched by one run, which read them and ran nothing. It returned 108 clauses, 33 of them not shown or shown in part, and 6 behaviors.

Ended: 2026-12-30T00:45:17Z

Cut:

- "Only a session that a person attends gives signs" of `telling-whether-a-session-works`: split. "The session of a work gives no signs" got the two scenarios on records, because which sessions the hook gives a companion and which companion stays silent are two behaviors
- "What became of the last sign is kept" of `telling-whether-a-session-works`: "The settings and the key are read anew at each look" is split off, with "A computer that is not set up", which it showed. "Another server, key and list" was written for it
- "A sign that was not taken is followed by one a minute later": "The end comes right after a sign that was not taken" was written, with the sentence on `gone`, because no scenario treated that end
- "The server takes signs again" got its second case, and its requirement the words "neither for a change nor for another session in the window", because "The first sign of a session comes at the first look at which the list names it" let another session in the window come before the minute was over
- The modified requirements of `hook-of-claude-code`, `settings-of-a-computer` and `asking-while-a-session-is-open` stayed whole, with each scenario of the main specs under its name. "Every key", "No settings file", "A computer that asks", "A computer without the hook" and "Settings that cannot be read" were reworded, because what they show is what changes
- The added requirements of `requests-to-the-server` stayed as they were written

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| The first sign of a session comes only after a change or 300 seconds | "The first sign of a session comes at the first look at which the list names it", new, from the proposal, by which the server learns how a session is while it is open | "A session is opened" |
| A change in a long round is told after it, without a time | "A change that falls into a round is told when the round ended", new, from the order that the requirement asks for. The proposal names the exception now | "A round is due at the same look" |
| Two windows are killed at once, the list still names both, and neither companion tells the end | "with no other process that is there", reworded, from the proposal, by which a killed process is told as gone | "Both windows of a session are killed at once" |
| Eight sessions with a good list start the program 18 times a minute | "The program runs about every 5 seconds at most", which was there | "Eight open sessions" |
| A state between two looks is told to nobody | | "A state between two looks" |
| The end is told only of a session that gave a sign | | "A session that gave no sign" |
| `working` goes before `asking` with two windows | | "One of two windows works" |
| A record that comes to name the session while its companion runs | | "A record that comes later" |
| No time, version or system in a sign | | "A list that says more" |
| `concurrent` and `remind` change nothing of the signs | | "A computer that takes no work" |
| With the signs off no companion starts the program of the list | | "The setting" |
| `gone` begins no time to wait | | "An end that is not taken, and another session in the window" |
| Nothing of the session waits for a sign | | "Nobody waits for a sign" |
| What a program of the list started is ended with it | | "Each fault of the list" |
| A reading is used for 5 seconds only | | "A reading that is too old" |
| The reading at the end is one of its own | | "The reading at the end" |
| Nothing else of the list is kept | | "What is kept" |
| The file on the last sign holds neither the key nor a word of the server or the list | | "What the file holds" |
| That file is one for all companions, and the line is about the last sign of any session | | "Two sessions" of `hook-of-claude-code` |
| The settings kept the companion from sending, and no word of the list stands in the line | | "What the signs met" of `hook-of-claude-code` |
| `asking` in a request | | "A session begins and works" of `requests-to-the-server` |
| The companion tells the end before it ends | | "The session ends while the signs are on" of `asking-while-a-session-is-open` |
| A session that gave a sign goes on giving signs by its process alone while the list names none | "It does not say of a session that it lives when it knows this of the process alone", which was there. No test noticed this fault in the code | "A fault after a sign" |
| The session before is not told as gone when another one came while the signs were off | "When the list names the one before with no process that is there, a sign with `{"state":"gone"}` for that one comes first", which was there. No test noticed this fault in the code | "Another session while the signs are off" |

Asked:

- none

Dropped:

- The session of a work is resumed at a terminal after its work ended, and gives no sign: allowed by "When a record names the process of the companion or its session, the companion sends no sign". The requirement and the proposal say it now, "The session of a work that ended is resumed" shows it, and "The companion sends the signs" of this design has its cost
- Each companion starts the program at each look while the program fails, or while the sessions are in two folders of Claude Code: allowed by "Else it starts the program itself". The requirement, the proposal and the design now say that the 5 seconds hold while one list names all sessions
- The time and what a sign met are kept after each sign and after each look without one: shown by "What the signs met" of `hook-of-claude-code`
- The rule of the key for a sign request: shown by "A session begins and works" of `requests-to-the-server`
- `none` in the line `signs`: shown by "A computer without the hook" of `hook-of-claude-code`
- No other key in the settings, and the forms of `folder`, `take` and `agent`: shown by "A key that does not exist" and "A value of another form" of the main spec `settings-of-a-computer`
- What `answers` and `remind` do: shown in the main specs that own them. What `signs` does: shown by "The setting"

Not searched: the 12 scenarios and the 3 sentences that this sorting added, the two scenarios of the faults in the code, and the scenarios and sentences that were reworded. The 12 and the 3 were read against the shape of a requirement and of a scenario before the code was written.
