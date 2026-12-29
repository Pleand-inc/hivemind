# Design

## Context

`hivemind work take` starts the agent, waits for its end, tells the server how the start ended, and ends itself. `claude --bg` is such an agent: it hands the session to a background service of Claude Code and ends within a second. The session is a process below that service, and no child of `hivemind`. The record of the work holds what was asked, how the start ended and the steps, and nothing of the session.

After this unit one work goes on in this way:

1. The run starts the agent. The agent prints the id of its session and ends with 0.
2. The run asks the list of sessions for the process with that id, and writes the id, the number of the process and the moment at which it began into the record.
3. The run starts `hivemind session watch <identifier>`, waits until that process holds the lock of the session, tells `session-started`, and ends.
4. The watcher looks every 10 seconds whether the process is there. Once a minute it tells the steps that wait and sends a heartbeat.
5. The process of the session is gone. After the third look that finds none, the watcher keeps `session-ended`, when the session told no end, tells what waits, and ends.

## Decisions

### A session lives as long as its process, and a watcher as long as the session

Reason: the process is the one thing on the computer that tells a session that thinks for an hour from one that is dead. A watcher for each session needs nobody to keep it up: it begins with a session and ends with it, and a fault of one reaches no other session.

Rejected:

- To count a session as working for some time after its start or its last step. Each number is too short for one session and too long for another.
- One program that stays up and watches all sessions. It would run without a session, the operating system would have to start it, and its end would leave every session unwatched.
- A hook of Claude Code at the end of a session. A process that is killed runs none, and another agent has none.

Cost: the process says that the session is there, and not that it gets on. Claude Code can stop the process of a session that finished its turn and that nobody opened for an hour, and starts it again when a person opens the session ([Claude Code, agent view](https://code.claude.com/docs/en/agent-view.md)). For `hivemind` such a session ended.

### A session that told the end of its work still lives, and is no longer at work

A session of Claude Code whose turn ended stays as a process: tried with Claude Code 2.1.358 on macOS, where the list gave `"status":"idle"` and `"state":"done"` beside its `pid`, until `claude stop` ended it. So two things are kept apart:

| What | It rests on | Who uses it |
| --- | --- | --- |
| The session lives | Its process | The heartbeats, and the life of the watcher |
| The session is at work | It lives, and its record holds neither `work-completed` nor `work-failed` | `hivemind session list`, and whoever counts sessions at work later |

After `work-completed` and `work-failed` the watcher goes on: it looks, sends heartbeats, and ends when the process is gone, without `session-ended`. A run starts none again for such a session when it was killed.

Reason: neither of the two is guessed from a time. The process and the record are both on the computer, so a count of the sessions at work needs no request. The watcher that goes on keeps the one rule that it lives as long as its session, and the server can show that a session is still there for a person to open. A missing watcher has nothing left to tell once the work ended, and the record of each ended work would otherwise get a watcher in every run for ever.

Rejected:

- The watcher ends with the end of the work. The life of the watcher would then depend on two things, and the web could not tell a session that is there from one that is gone.
- The `state` of the list says whether a session is at work. It says `done` after each turn, also when the session told no end and a person goes on with it, and another agent has other words.

Cost: a session that finished its turn and forgot to tell the end counts as at work until its process is gone. `hivemind` itself counts no sessions in this unit and sets no limit.

### The agent prints an id, and a second program gives the process of that id

The setting `sessions` names the program of the list. The run looks which id of the list stands in what the agent printed.

Reason: this is how Claude Code shows its background sessions to a script. `claude --bg` prints a short id, and `claude agents --json` gives for each session `id` and, while its process is there, `pid`. Tried with Claude Code 2.1.358 on macOS: the id is the `id` of the list, and `pid` is the process that a hook of that session names as its own. The words around the id are not read, so a change of them breaks nothing. The list also gives the new process when that of a session was replaced.

The program of the list is started in the folder `/`, by the run and by the watcher. Reason: the watcher has that folder, and a list that depended on the folder would give the one a session and the other none. A program without a full path is looked for in `PATH`. While the settings cannot be used, the watcher asks the program that they named last, because a fault of the settings says nothing of a session.

A `pid` under which no process runs counts as none. Reason: a list that is behind would otherwise keep an ended session alive.

The program of the list leads a process group of its own. One that is still at work when its time is over is ended with what it started. Reason: it is started again and again, and what it left would add up. Its standard error goes nowhere, for the same reason. When the run gives up, it tells the last fault of the list itself.

Rejected:

- A hook of Claude Code at the start of a session, which gets the process in `CLAUDE_PID`. It ran within a second in a session that `claude --bg` started. Only Claude Code has it, `hivemind` would have to add an argument for it to the program of the person, and after a replaced process it would have to run again. For a session that a person opened it is the way, because there no program of `hivemind` starts the agent.
- A name that `hivemind` gives the session with `claude --bg --name`, to find it by the name. Each person who sets `agent` would have to put a mark for the name into it, and a person can rename a session.
- An id that `hivemind` chooses, with `--session-id`. The help of Claude Code has the option, and its page on background sessions does not say that it holds for `--bg`.
- The newest session in the folder of the start. Two sessions that start at once would be taken for each other.
- The parents of a command that the session runs, such as `hivemind work show`. The session is among them, and so are a shell and the service around it, and nothing says which is which. A session that never runs the command would stay unknown.
- A mark in the environment. The session is started by a service that was there before, so the environment of the agent does not reach it.
- An open file that the agent hands on, whose end says that the session ended. It does not reach the session for the same reason.
- A rule for the program `claude` alone, in the code. `hivemind` names no agent but in the default values of the settings.

Cost: an agent of another kind needs a small program for the list. `claude agents --json` took 0.2 seconds, and it is asked at a start and when a process is gone, not at each look.

### A session counts as started when its process was found

The time for it is the rest of the 30 seconds that a start has, in which the run asks for the list twice a second. When the process was not found, the start is told as `outcome-unknown`.

Tried once with Claude Code 2.1.358 on macOS: `claude --bg` ended 2.3 seconds after its start. The list gave the session without a `pid` 1 second after that end, and with one 3.3 seconds after it. So the first answer can lack the process of a session that was started, and one question is not enough.

Reason: a work that is told as started and gets no heartbeat would look dead to a server, and it could give the work to another computer while the session works. `outcome-unknown` says what is known: a session may run. The time lies within the 30 seconds, so a run is at work for no longer than before, and the 60 seconds for which a command waits stay enough.

Rejected: `session-started` without a watcher. The server could not tell such a session from one that died.

Cost: a session that ends within the moment before the first look at the list is told as unknown. Its own steps are taken all the same.

### The process is known by its number and the moment at which it began

Reason: the operating system gives the number of an ended process to a new one. Two processes with one number did not begin at the same moment.

On macOS the moment is `pbi_start_tvsec` and `pbi_start_tvusec` of `proc_pidinfo`, read with the crate `libproc`. Tried on macOS 27.2.1: a process that ended and was not collected is answered with `ESRCH`, and one that is paused with the same moment as before. On Linux it is the field `starttime` of `/proc/<pid>/stat`, in ticks since the computer started, kept with `/proc/sys/kernel/random/boot_id`, because the ticks begin anew with the computer. A process in the state `Z` there is one that ended.

Rejected: `ps`, which is on both systems. It would be a program started every 10 seconds, it gives whole seconds, and it prints them in the language and the time zone of the caller.

### A process that is gone is looked for in the list, three times

Reason: Claude Code can start the process of a session anew under another number, after a crash, after an update of itself and with `claude respawn`. The first look that finds no process would tell an end that is none. Three looks, 20 to 30 seconds after the end, give the new process time to come. The number of looks says how often nothing was found, and nothing is concluded from a silence.

Rejected:

- One look. A crash that Claude Code mends by itself would end the session on the web.
- To look until the list says that the session is done. The state `blocked` stands in the list for days without a process.

Tried with Claude Code 2.1.358 on macOS, one run of each case, with the signal 9:

| The session when its process was killed | What the list gave |
| --- | --- |
| In the middle of a turn | No process at the look 10 seconds after the kill, and another one under the same id at the look 16 seconds after it |
| After its turn had ended | No process for 91 seconds |

Cost: the web learns of an end up to 40 seconds late. The three looks conclude at the earliest 20 seconds after the end, and the new process was there 4 seconds before that in the run of the table that had one. In another run, with the watcher, the new process was followed within 20 seconds after the kill, as "How it is checked" says. A computer under more load can take longer.

### A look every 10 seconds, a heartbeat every 60

Reason: the look is a call of the operating system and costs next to nothing, and its interval is what the end of a session waits for. A heartbeat is a request to a server that somebody pays for. [Temporal](https://docs.temporal.io/encyclopedia/detecting-activity-failures) holds back the heartbeats of an activity that come too often, and never for longer than 60 seconds.

Rejected:

- `kqueue` on macOS and `pidfd_open` on Linux, which tell the end of a process at once. They are two mechanisms for one question, the watcher wakes for its heartbeats in any case, and the three looks take longer than what they save.
- An interval that the server gives. No server asked for one. The answer to a heartbeat can carry it later, since nothing of it is read today.

### The time between heartbeats is counted with two clocks

Reason: the clock that is never set back stands still while a Mac sleeps, and the time of the day can be set back. The one that counted more decides, as for the hold. After the computer wakes, the first look sends a heartbeat.

### The request is a heartbeat, and it is the renewal of the hold

`POST /works/<identifier>/heartbeats` with the body `{}`.

Reason: heartbeat is the word of Temporal for the ping with which a worker says that it still has an activity. The second unit left a further path for the renewal of a hold. A computer that says that the session lives says that it still has the work, so one request serves both, and the server need not weigh two against each other. The body is an object, so that a later unit can put in a field that the server of today passes over.

What a server does with a work whose heartbeats stopped is its decision. A computer that sleeps, has no network or started again is silent too, and the first two go on later. The spec says so to the person who writes the server, and says that a computer that lost its work gets 409.

Rejected:

- A step `session-lives`. Steps are kept on the disk, sent in order and sent again. An old heartbeat is worth nothing.
- `PUT` or `PATCH` on the hold. The hold has no address, and the other requests are `POST` too.
- To end the session when the server answers 409. The session can be about to open its pull request, and a person can sit in front of it.

Cost: when the server gave the work to another computer, two sessions work on it, and nothing on the first computer says so. The server avoids it by how long it waits after the last heartbeat.

### Nothing of the answer to a heartbeat is read

Reason: whatever it says, the session lives, and the next heartbeat says so again. 404 and 409 can change: the server alone knows whether the work is one of this computer again. A server that does not know the path yet answers 404, and the steps still work.

### `session-ended` is a step, and it does not end the work

The step stands in the list of the record like those of the session. After `work-completed` and `work-failed` it is not told. After it, the commands of the session are taken as before.

Reason: it has the form of `session-started`, and it says what the computer saw. What the session says of its work is another thing, and it can still come: from a command that was at work when the process ended, and from a session that a person opened again. The server hears both in their order and decides what counts.

Rejected:

- `session-ended` as a third end of the work, after which nothing comes. The end that a session told a moment too late, and the pull request of a session that was opened again, would be refused on the computer.
- `work-failed` in the name of the session. The session did not say it, and its pull request may be open and good.
- A reason beside it, such as a crash or a stop by a person. The watcher is not the parent of the process and does not learn how it ended.

Cost: a session that was opened again gets no watcher, so the web shows it as ended until it tells a step, and hears no second end of it.

### The watcher tells the steps that wait

Before each heartbeat that is due it tells what waits, with the function that the run and the commands call.

Reason: the watcher is the one process that is there when the network comes back. Without it a `work-completed` that failed once would wait until somebody runs `hivemind work take`. A heartbeat can come only after `session-started`, so a start that waits has to be told by somebody first. And the end of the session is told in the same way.

Rejected: a watcher that sends heartbeats alone until the session ends. It is less, and it leaves a step on the disk while the program that could send it runs.

While another process holds the lock for telling, the watcher tells nothing and sends its heartbeat, for which it needs no lock. Reason: the steps are being told then, and a heartbeat that waits up to 60 seconds would come late.

### Five tries for the end, and then the watcher is gone

Reason: a computer that wakes finds its session gone and its network not there yet, and a server that starts anew is away for a moment. Five looks are 40 seconds. A watcher that tried until the server is back would be a program that stays up without a session. The step is on the disk by then, and the next run or the next command of that work tells it.

When the end could not even be kept, the record still names the process, and the next run starts a watcher for it.

### The run starts the watcher, and the watcher detaches itself

The run starts its own program with the arguments `session watch <identifier>`, the folder `/`, and `/dev/null` for the three standard files. The watcher first calls `setsid`, then takes the lock of the session. The run waits until the lock is held, for at most 2 seconds. Otherwise it ends the process that it started and counts the watcher as not started, so that what it says of an unwatched session is true.

Before the start the run makes the folder and the file of the lock, and looks whether the lock is held. So both have their modes before two processes use them, and a session that is watched gets no second process.

Reason: a process that leads a session of the operating system without a terminal gets no signal when a terminal is closed or when the process group of the run is ended. The wait closes the moment between the start and `setsid`, in which such a signal could still reach it, and it shows that the watcher runs. The folder `/` keeps no disk in use. The three standard files are not those of the run, so a program that reads the output of the run sees its end.

A watcher that a person types at a terminal leads a process group already, and the operating system refuses it `setsid`. It then watches all the same and ends with that terminal.

Rejected:

- A watcher that is the run itself, which stays instead of ending. The lock of the run would be held for as long as a session lives, and the terminal of the person too.
- launchd and systemd. They keep up what should end, and the unit would need one way for each system.
- A log. Its lines would say what the web shows by the silence of the heartbeats, and it would grow without a bound. Cost: why a heartbeat was not sent stands nowhere.

### One watcher for a session, by a lock of the operating system

The watcher holds a lock on `~/.hivemind/sessions/<identifier>.lock` for as long as it runs. A second one tries it for 1 second and ends with 1.

Reason: the lock is gone with the process, however it ended. A second watcher would double the heartbeats, and in the same second it could keep the end twice.

`hivemind session list` and a run look whether the lock is held by taking it shared for a moment, and the watcher holds it for itself alone. Reason: two that look at the same time do not take each other for a watcher. If each took it for itself alone, a run that looks beside `hivemind session list` would take that look for a watcher and leave the session unwatched. The second of patience is for these looks. `hivemind session list` makes no file: a lock without a file is held by nobody.

Rejected: the number of the watcher in the record. It would have to be compared with the moment of its beginning, and the record would be written for something that is no part of the work.

Cost: an empty file is left for each work. The unit that removes the text of an ended work can remove it too.

### The next run puts right what a kill or a start of the computer left

Before its first request a run starts a watcher for each record that names a process, holds neither an end of the work nor `session-ended`, and has none. The run does not look at the process itself.

Reason: whether a session lives is decided in one place, the watcher. For a session that lives, the heartbeats come back. For one that is gone, the watcher finds it out with its three looks and tells the end. The run does not wait for it, and the watcher takes its turn when the run has ended.

A record that cannot be read holds back no watcher of another work. The run starts those first, and then ends with 1 before its first request.

Rejected:

- The run tells the end of a session that is gone itself. The rule of the three looks would stand twice.
- The commands of a session start a missing watcher too. A session whose watcher was killed is rare, and a command that a session waits for would do more than it says.

Cost: until that run the web hears nothing. After a start of the computer that can be a day. While `take` is not `true`, a run does nothing, and no watcher is started.

This holds whatever comes to start a run in a later unit.

### `hivemind session list` and `hivemind session watch`

`session` stands beside `work` and `key` as the thing, and the act comes after it. `list` is the word of Claude Code, of the GitHub CLI and of Docker for it. `watch` is the word for a process that looks at another thing until it ends. The help says of `watch` that `hivemind` starts it itself.

The lines have no head and a tab between their parts, so that a program can read them, as the GitHub CLI prints into a pipe.

The third part of a line says `working` or `ended`. Reason: a session that did its work can stay for an hour and more, and a person who looks which sessions still work would count it.

A lock that cannot be read is named like a record that cannot be read: the session gets no line, and the command ends with 1. Reason: a line would have to guess whether the session is watched. When something could not be read, the command does not say that no session lives, because it does not know it.

A session whose process was replaced while it had no watcher is not in the list. Reason: the command would have to start the program of the list and write the record, and it would no longer only read. The next run starts a watcher, which finds the new process.

Rejected: a column with the steps or with what the work asks. The one is on the web, and the other is what `hivemind work show` prints.

### The interface has a place for the later units

| Later unit | Its place |
| --- | --- |
| The web learns that a session waits at a question | A field in the body of a heartbeat. The list of Claude Code gives `waitingFor` for it, and the watcher can ask for the list before a heartbeat |
| The answer to that question | The body of the answer to a heartbeat, of which nothing is read today |
| The server gives a work to another computer | The heartbeats that stopped, and 409 to those of the first computer. The server decides it, and `hivemind` holds no value that ranks computers |
| Somebody or something else than a person runs `hivemind work take` | Nothing: a run starts the watcher, whoever started the run |
| A process of `hivemind` lives as long as a session that a person opened | The parts of the watcher that know no work, below |

A session that a person opened has no work, no record and no identifier, and a hook gives its process. So the watcher is made of two parts. One gets a process, an optional way to find the one that replaced it, and an interval, and it has the looks, the proven functions, the lock and the detached start. The other says what is done when something is due and when the session is gone, and it alone knows the record, the steps and the heartbeat of a work. A later unit starts the first part with another second one, under an argument of `hivemind session watch` of its own. This unit has no such argument, and no code for it.

## Details

### The record

The record gets the field `session`:

```json
{
  "id": "0b7c1f0e-5d0a-4c39-9a55-2f6f1c0a7e11",
  "asks": "Move the button to the left",
  "state": "started",
  "told": true,
  "session": { "id": "7c5dcf5d", "process": 4711, "began": 1798486059274294, "boot": null },
  "steps": [
    { "step": "session-ended", "told": false }
  ]
}
```

- `id` of `session` is the one that the agent printed. `began` is in microseconds since 1970 on macOS and in ticks on Linux, where `boot` is the text of `boot_id`.
- A record without `session` is one of a start that failed or of the version before. Nothing watches it.
- The watcher writes `session` when the process was replaced, and `steps`. It reads the record again under the lock for telling before each of the two, as the commands do.
- A program of the version before passes over `session` and leaves it out when it writes the record. It refuses a record that holds `session-ended`.

### The outputs of the agent

The standard output of the agent is a file of the system without a name, which the run reads after the end of the agent and writes to its own standard error. Reason: the run has to read the id. A pipe would end what writes into it after the run ended, and it holds so little that an agent that writes much would stand still until its 30 seconds are over. A file with a name would keep the output on the disk. The standard error stays that of the run.

A standard error of the run that takes nothing any more changes nothing of the start. Reason: the session goes on, and its process is found in the same way.

Cost: what the agent prints appears when it ended, and no longer line by line.

### The modules

| Module | What it gets |
| --- | --- |
| The list of sessions, new | The program of `sessions`, its time, the form of its output, and which entry is meant |
| The process of a session, new | Its number and its beginning on macOS and on Linux, and whether it is there |
| The watch of a process, new | The count of the looks and of the tries, the two clocks and the calls of the proven functions. It knows no work |
| The watched work, new | What each act does: the steps, the heartbeat and the record |
| The watcher, new | The two above, one look after the other |
| The start of a watcher, new | The detached start, the lock, and which records lack a watcher. The run calls it |
| `hivemind session list`, new | The lines |
| The requests | The heartbeat |
| The steps of a work | `session-ended`, which is no end of the work and which is not kept after one |
| The agent | The outputs, and the search for the process within the 30 seconds |

### What the watcher does at a look

| Act | What it does |
| --- | --- |
| `Wait` | Nothing |
| `SendAHeartbeat` | Tells what waits, unless another process is telling. Sends the heartbeat when the step of the start was answered |
| `TellTheEnd` | Waits for its turn, keeps `session-ended` when no end stands in the record, tells what waits, and counts one try |
| `End` | Ends |

Before the act, each look

- reads the settings and remembers the program of the list. Reason: "the program that they named last" is the one that stood there before the settings could not be used, and it is known only to a watcher that read them while they could.
- writes the process that replaced the last one into the record, when the lock for telling is free, and otherwise at a later look. Reason: a command or a run that is telling writes the record it read before, and the new process would be lost. The watcher does not wait for the lock, because a heartbeat may be due.

After the first try to tell the end, the watcher looks for no process any more. Reason: the server was told that the session ended, and heartbeats of it after that would say the opposite. Cost: a process that comes while the watcher still tries is not followed.

What an act could not do is told to nobody, because the outputs of the watcher lead nowhere. The next look or the next heartbeat tries again.

## What the model shows

The unit brings a third model, `models/watching.qnt`: one work whose session was started and told, a session whose process can end, be replaced and tell an end of its work, two watchers that are started one after the other or at once, a run that starts one, a server, and one record. Each watcher can be killed at any point.

Reason: the watcher, the commands of the session and the run change one record, and the order in which the server hears of the two kinds of end depends on it. The models before end where a session was started, or have no process that watches it.

| Promise | The safeguard whose absence breaks it |
| --- | --- |
| `endsOnlyWhatIsGone`: when `session-ended` is kept, the session has no process, and none that replaces it comes later | The three looks |
| `saysNothingAfterTheEnd`: the server never hears `session-ended` for the first time after `work-completed` or `work-failed` | The reading of the record under the lock for telling |
| `namesTheLastProcess`: the record names the process that a watcher wrote last | The free lock for telling, without which the watcher does not write the process |
| `isWatchedOnce`: no two watchers of the session look at the same time | The lock of the session |
| `outlivesNoSession`: a watcher ends at most three looks and five tries after the process is gone | The count of the tries |
| `leavesNoSessionBehind`: when nothing runs any more and a run has started its watcher and that one ended, the record holds an end | The run that starts the missing watchers |

Each safeguard is a constant, as in the two models before, and a run for each ends in the broken state. Further runs go to the told end, to a replaced process that is followed, and to the end that is told after a kill.

`endsOnlyWhatIsGone` holds in the model because a process is replaced there within two looks. That Claude Code does so rests on one run, as "A process that is gone is looked for in the list, three times" says.

What it leaves out: the time between two looks, the heartbeats that a server gets, a session that a person opens again after its end was told, and several works.

## What the proof is to show

Three functions of `crates/hivemind-rules` decide, without input or output of their own:

```rust
pub const WAIT: u8 = 0;
pub const SEND_A_HEARTBEAT: u8 = 1;
pub const TELL_THE_END: u8 = 2;
pub const END: u8 = 3;

pub fn is_the_process(runs: bool, began_then: u64, began_now: u64) -> bool

pub fn act_beside_the_process(gone: u64, gone_by_the_day: u64) -> u8

pub fn act_without_the_process(looks_without_it: u64, has_to_tell: bool, tries: u64) -> u8
```

The watch reads the number into its `enum` `Act`, with the variants `Wait`, `SendAHeartbeat`, `TellTheEnd` and `End`.

`has_to_tell` says that a step waits, or that the record holds no end and no `session-ended`. For every value of the arguments the proof with cargo-anneal shows of the compiled form that it returns, that it does not panic, and that

- `is_the_process` is true exactly when a process runs and the two moments are equal,
- `act_beside_the_process` is `SEND_A_HEARTBEAT` exactly when `gone` or `gone_by_the_day` is at least 60, and `WAIT` in every other case,
- `act_without_the_process` is `TELL_THE_END` exactly when at least 3 looks were without a process, there is something to tell and fewer than 5 tries were made,
- it is `END` exactly when at least 3 looks were without a process, and there is nothing to tell or 5 tries were made,
- and it is `WAIT` in every other case.

The watch asks the first of the two about the act when the last look found the process, and the second when it did not. From this follows what the unit promises: while the process is there, the watcher neither ends nor tells an end; it sends no heartbeat without a process; and once the process is gone it does not wait beyond the third look.

Rejected: one function that gets the looks, both clocks, what is to be told and the tries. The lint of the repository allows three arguments, and with a process there the last two would say nothing, without one the clocks.

The functions are made of numbers and booleans, and none calls another. This is what the settled profile (v1) of cargo-anneal reads.

Rejected: functions that return the `enum`. cargo-anneal 0.2.0-alpha.18 captures such a function in its experimental profile (v2) and refuses the statement of the settled one with "MIR profile mismatch" ([the run](https://github.com/Pleand-inc/hivemind/actions/runs/52396399055)).

Cost: the compiler does not hold the watch to the four numbers. A number that is none of the last three is read as `Wait`, and the proof shows that the functions give no fifth one.

A second proof shows that no rule lets every function through. In a copy of the crate each function is wrong in one place, and the statement is turned round: `Keeps` becomes `Breaks`, which asks for the same function with the same arguments, and that it does not answer by its rule. `proof/Refused.lean` proves it with one call for each function:

| Function | What is wrong in the copy | The call | It answers | The rule asks for |
| --- | --- | --- | --- | --- |
| `is_time_for_a_start` | It leaves out the time of the day | `(30, 0, 1)` | `true` | `false` |
| `act_beside_the_process` | It leaves out the time of the day | `(0, 60)` | `WAIT` | `SEND_A_HEARTBEAT` |
| `act_without_the_process` | It counts to 1 look and not to 3 | `(1, true, 0)` | `TELL_THE_END` | `WAIT` |
| `is_the_process` | It leaves out the comparison of the moments | `(true, 1, 2)` | `true` | `false` |

Each row shows that this rule refuses this function. That a rule refuses each other wrong function, and says what stands above, was read and is shown by no run.

Rejected: a copy with a wrong function that `Proof.lean` has to refuse. `Proof.lean` states the paths of each function before it asks for the rule, and refused such copies at the paths ([the run](https://github.com/Pleand-inc/hivemind/actions/runs/52399063117)). It would refuse a right function of another form in the same way, so it says nothing of the rule. A function that is proven to break its rule cannot be proven to keep it, so the second proof takes the place of these copies.

What the proof leaves out: the reading of the number into the `enum`, the reading of the processes and of the clocks, the counting of looks and tries, which of the two functions is asked, and what an act does. The scenarios and the model hold them. That a boot of the computer lies between two moments on Linux is compared before `is_the_process` is asked, since it is a text.

## How it is checked

- Each scenario gets a test in cargo, with a server, an agent, a list and a process of the tests, on `ubuntu-24.04` and `macos-26`. No test starts Claude Code.
- A test that starts a watcher ends the watcher and the process of the session when it ends, also when it fails. The end of the session alone would leave the watcher for three looks more. Each test gives the watcher a `HOME` of its own and never one of the person.
- The watcher gets its clock from outside: how it reads the two clocks, and how it waits for the next look. `main` hands in those of the computer. A test hands in ones that go five times as fast, in a process of the program of the tests that runs the same function as `hivemind session watch`. So the 60 seconds of a scenario take 12 there, and nothing of what the program does for a person changes. No setting, argument or variable of `hivemind` makes the time short, because it would be a way to have a server flooded.
- What the watcher waits for beside its clock goes at its true speed in these tests too: 10 seconds for an answer and for the list, 60 seconds for its turn. A scenario whose time is made of one of these runs the program itself: "The list cannot be read", "Answers of every kind", "Another process has the number". So do those on what the program is started with and ends with: "The terminal is closed", "A session lives", "A session that ends without a word". They take up to two and a half minutes and run at the same time as the others.
- The scenarios with a reading of the clocks call the function with the readings.
- That a process was not collected is shown by a parent of the test that does not collect it.
- The reading of a process on Linux gets a folder in the place of `/proc`, so its rules are tested on both systems.
- That the watcher outlives its terminal is shown by a run at a terminal of `script`, which is ended with the signal 9, and by the signals 1, 2 and 15 to the process group of the run.
- The job `model` of `checks.yml` makes the runs and the searches of the three models. It makes the runs with the backend `typescript` of Quint. Reason: the other one is fetched from GitHub at its first use, and a runner whose request GitHub refused failed all runs.
- The job `proofs` proves the four functions, the one on the hold included, and then that the wrong ones of "What the proof is to show" break their rules.
- By hand, with real sessions of Claude Code 2.1.358 on a Mac under a load of about 40, one run of each case, with `["claude", "--bg", "--model", "haiku"]` as the agent:

| What was done | What came of it |
| --- | --- |
| Two runs of `hivemind work take`, and the shell that gave the command ended | Both runs ended with 0. One watcher for each session lived on, with the process 1 as its parent and without a terminal |
| The two sessions lived on | The first heartbeats came 60.0 and 60.4 seconds after `session-started` |
| The process of a session was killed with the signal 9 in the middle of its turn | Within 20 seconds the record held the process that Claude Code started anew. The server got no `session-ended`, and then the end that the session told, and heartbeats |
| A session was stopped with `claude stop` in the middle of its turn, and had told no end | The server got `session-ended` 31 seconds after the stop, and the watcher was gone at a later look |
| Two sessions that had told `work-completed` were stopped | The server got nothing more of them, and their watchers were gone |

## The questions of the design levels

This unit touches the levels code and architecture. The lines that the commands print are its only content.

| Level | Question | Answer | Where it is checked |
| --- | --- | --- | --- |
| Code | Is the responsibility clear? | The proven functions decide, the watcher reads and acts, and one function tells steps for the run, the commands and the watcher | "The edge of the 60 seconds", "A step waits at the end" |
| Code | Are different reasons to change kept apart? | The form of the list, the processes of each system and the rule of the looks are each in one module | "What Claude Code prints", "Another process has the number" |
| Code | Are external values kept apart? | The list is read once into a type of its own. One of another form gives no session | "The list has no session", "The list cannot be read" |
| Code | Does success also hold on the combined path? | A run starts a session, its watcher sends heartbeats, and the end of the process is told | "A session was started", "A session that ends without a word" |
| Architecture | Who owns the data and the rules? | The operating system owns whether a process is there, the agent which process a session has, the record what was told, and the server whose work it is | "The process is replaced", "Answers of every kind" |
| Architecture | Do the dependencies point in the intended direction? | The run knows the watcher, and the watcher knows no run. `hivemind` names Claude Code in the default values of the settings alone | "Every key" |
| Architecture | What is compatible? | A record of the version before is read and gets no watcher. A server without the path of the heartbeats still gets the steps | "Records that need no watcher", "Answers of every kind" |
| Architecture | How far does a failure reach? | A watcher that ends takes no session and no other watcher with it, and the next run starts it again. A server that is away costs the heartbeats of that time | "The watcher was killed and the session lives", "The server is away" |
| Architecture | Does a later step put right in silence what the product itself sent unfinished? | No. The watchers that a run starts are for a kill and for a start of the computer. A run that cannot start one says so and ends with 1 | "The watcher was not started" |

## Risks

- A process that replaces that of a session later than the third look is not followed. The web then shows an end while the session works. The steps of the session still arrive.
- Between the list and the reading of the moment, the process could end and its number go to another one. The watcher would then watch a stranger until that one ends.
- A person, or a program that cleans up, can end a watcher. The heartbeats stop, and the server can take the session for dead.
- Each session has its own watcher, so many sessions after an outage send their heartbeats whenever each began. Nothing spreads them.
- The watcher keeps the program that it began with. After an update of `hivemind`, an old watcher and a new command write one record for as long as the session lives. A unit that changes the record has to read what the version before writes, and to keep in mind that the version before can write last.
- A process of the same person can write a record, and so have a watcher look at any process of that person.

## Not verified

| What is not known | What shows it |
| --- | --- |
| Whether and how soon Claude Code replaces the process of a session that it moves to a new version, and whether the id stays | A version that comes out while a session lives |
| Whether macOS ends the watcher when the app of the terminal is quit. A process belongs to the app that started it, also after `setsid`. The tests close a terminal and send signals, and have no app around them | `hivemind work take` in the window of a terminal app, the app quit, and `hivemind session list` in another app, which shows whether the session is `watched` |
| Whether the heartbeats go on after a Mac slept. The tests give the watch the readings of the clocks after a sleep, and no Mac slept | A Mac that sleeps for ten minutes while a session lives, and the times of the heartbeats at the server |
| Whether the id that Claude Code prints, its list and its processes are on Linux as they are on macOS | `hivemind work take` with Claude Code on Linux, and `hivemind session list` |
| Whether a watcher outlives the end of a login over SSH on Linux, where systemd can be set to end what a login left behind | A run on a computer with that setting |
| Whether the moment that macOS gives for a process stays when the clock is set | A trial that sets the clock |

## Scenario review

34 requirements with 102 scenarios were searched by one run, by reading. It returned 149 clauses, 43 of them not shown or shown in part, and 10 behaviors.

Ended: 2026-12-28T19:41:59Z

Cut:

- "Nothing that the watcher meets ends it while the session lives" was split. That the watcher reads the settings and the key anew is another behavior, which "The watcher goes by the settings and the key of the time" holds. "The settings or the key are missing for a time" and "The answer to a step cannot be written down" were written for the first.
- "What the watcher has" was written for "The watcher outlives the run and its terminal": no scenario showed the folder, the terminal, the open files and the environment.
- "A missing watcher cannot be started" was written for the last sentence of "A run starts the watchers that are missing".
- "A run says how it ended" was reworded. A run without work that could not start a missing watcher ended with 0 by one sentence and with 1 by another.
- "The start is not told yet" was reworded. It names the answers 404 and 409 too.
- "What Claude Code prints" was reworded. It shows an id with `-` and with `_` after it.

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| Nothing of the answer to a heartbeat is read | | "Answers of every kind", with a body in JSON |
| The other rules on a request hold for a heartbeat | | "No answer and a slash at the end of the address" |
| `session-ended` comes after `session-started` | | "The start waits when the session ends" |
| A step holds nothing else of the computer or of the session | | "A session was started", "A session that ends without a word" |
| The id stands as a word on the standard output, and an entry without `pid` is passed over | | "What Claude Code prints" |
| The run says that no session was found | | "The list has no session" |
| No line of a run holds the key | | "The server gave the work to another computer", "The watcher was not started" |
| The watcher is started before the step is told | | "The server is slow to take the start" |
| The first look comes when the watcher begins | | "Another process has the number" |
| The looks are 10 seconds apart, and the third one is enough | | "A session that ends without a word", "The third look" |
| A heartbeat that could not be sent is not made up for | | "The server is away" |
| The watcher tells no step while a command is at work | | "A command is at work" |
| The settings are read anew for a step | | "The settings and the key change" |
| No second `session-ended`, and no session is ended or started | | "The end was told before", "A session that ends without a word" |
| The watcher waits for its turn | | "A run is at work when the session ends" |
| Missing watchers are started before the first request, and the run waits for none of their looks | | "The server is slow to answer the run", "The computer was started again" |
| A run waits for a step of the watcher and not for its heartbeat, and nobody waits for its looks | | "A run while the watcher tells a step", "A command and a run while the watcher sends a heartbeat", "A command while the watcher asks for the list" |
| The parts of a line have a tab between them, and the command starts no program and changes no record | | "Sessions of several kinds" |
| A record that cannot be read | | "A record that is broken" |
| A run that was killed after it found the session has its start told as failed | "A start whose session was found did not fail" | "`hivemind` stops after the session was found" |
| A number under which no process runs counts as a session | The entry "is passed over" | "A number without a process", "The list still names the process that ended" |
| The watcher ends before it watches, and the run says nothing | "A watcher that ended before it watched its session was not started" | "The watcher was not started" |
| Settings that cannot be used while the process is replaced end the session | "the program of the list is the one that they named last" | "The process is replaced while the settings cannot be used" |

Asked:

- None. Nothing written spoke of three behaviors: the folder of the program of the list, an agent that writes more than a pipe holds, and `sessions` that changes while a watcher runs. They are matters of construction, and "The agent prints an id, and a second program gives the process of that id" and "The outputs of the agent" settle them. "What the program of the list gets", "An agent that writes much" and "The settings name another program for the list" show them.

Dropped:

- The rows of `session-ended` and of `session-started` in the table of the steps: "A session that ends without a word", "The session is not found".
- The computer does not try a failed start again: "The server gives a work whose start failed" of `taking-work`.
- `outcome-unknown` when `hivemind` stopped: "The run was killed while the agent started" of `taking-work`.
- A step that was taken is sent again when the server gives the work once more: "The server gives a work twice" of `taking-work`.
- A step that waits is sent with a further step and with the end of the session: "A step before it waits", "A step waits at the end".
- No step after `work-failed`: "A pull request after the end" of `steps-of-a-session`.
- The keys of the settings, five clauses: the scenarios of "Settings that cannot be used are named" of `settings-of-a-computer`, and "The taking was never turned on" of `taking-work`.
- A waiting step is told by the next command: "The step waits" of `steps-of-a-session`.
- A missing watcher in a run without work: "A missing watcher cannot be started".
- The process stands in the record: "What Claude Code prints".
- No heartbeat while the start waits: "The start is not told yet".
- The watcher keeps `session-ended` in the record: "The server is away" of the five tries, where the next run tells it.
- The watcher hands the key to no output: "What the watcher has".
- No new watcher for a session that lives after the end of its work: the sentence of "A run starts the watchers that are missing" allows it. The proposal said it otherwise and was corrected.
- `hivemind session list` leaves out a session whose process was replaced while nothing watched it: allowed by a sentence that was added, with "The process was replaced while nothing watched it".

Not searched: the scenarios and the sentences above, and what came in after the search from the trial of a session that lives on after its turn. That is the third part of a line of `hivemind session list` with "A session that said nothing for long", and the sentences of the two purposes on a session that is at work. The writer read these against their scenarios, and no run did.

## Domains read

Of the notes of the team that are kept outside this repository: `process-memory` (listing processes, ending a tree, crates), `pty` (outliving a process, the end of a child), `cargo-anneal`, `quint`, `distributed-architecture`, `command-line-interfaces`, `claude-code`, and the overview of `https-clients-in-rust`. The unit brings no subject that they lack. `claude-code` holds nothing on background sessions, so the page of Claude Code on them was read, on 2026-12-29.
