# Design

## Context

A run, each command that tells a step, and each watcher change the records of the works, and take turns for it. The turn is one lock of the operating system for the computer, the file `~/.hivemind/telling.lock`. The filed unit `2026-12-29-tell-the-steps-of-a-session` brought it, because a step that two processes read, send and write down at the same time is lost or told out of its order. Who has the turn is "at work" in the words of the specs.

The filed unit `2026-12-29-live-as-long-as-the-session` let the watcher pass over its turn at a heartbeat while another process has it: "the steps are being told then, and a heartbeat that waits up to 60 seconds would come late". The second half holds. The first one does not:

| Who has the turn at the heartbeat of W | Whether it tells the step of W that waits |
| --- | --- |
| A command of W | Yes |
| A run | It tells each step that waits, and ends at the first one that the server does not take. What stands behind that one is not told |
| A command of another work | No, it tells the steps of its own work alone |
| The watcher of another work that tells a step | No |
| The watcher of another work at its heartbeat, with nothing to tell | No. It takes the turn to read its record |
| The watcher of another work that writes down the process that replaced the last one | No |

In the last five rows the step of W waited until the next heartbeat, 60 to 75 seconds later, and was passed over there again when the two met again.

Shown with a test that was not kept, at the commit ee5fa94 on macOS. It runs the function `watcher::watch` of the program with a clock of the test, which lets each watcher go one second further at the same moment. So the seconds below are those of that clock, and the server is the one of the tests.

| The trial | Before | With the change of this design in the same copy |
| --- | --- | --- |
| Two watchers are due at one moment, 400 times, and a step of the second work waits each time | 192 of 400 steps came after their heartbeat, by 60 to 360 seconds, and 1 did not come before the end of the trial | None of 400 |
| The same with a step of each work, 200 times | 198 of 400 steps came after their heartbeat, by 60 to 480 seconds, and 2 did not come | 100 of 400, each 2 seconds after it |
| A command of another work is at work at the heartbeat | The step came 59 seconds after the command | 2 seconds |
| A run ends at a step of another work that the server answers with 500 | The step came 59 seconds after the run | 2 seconds |

Why nothing held it:

- The spec `watching-a-session` excepts a run and a command, says nothing of a second watcher, and does not say when a step that was passed over is told. `requests-to-the-server` promises the step before the next heartbeat and names no exception.
- The tests of the watcher have one watcher. The one test with two starts them apart, and its two come to one moment only by a drift between them.
- `models/watching.qnt` has two watchers of one work. Its design names several works among what it leaves out.

The rule that was broken: what a process passes over because another one has the turn is done by the one that has it, or by itself as soon as the turn is free. Each place that asks for the turn was read against it:

| The place | What it does when another one has the turn | The rule |
| --- | --- | --- |
| A command, `tell.rs` | Waits up to 60 seconds. Then it keeps nothing, ends with 1 and says that it is to be run again | Held: the session knows |
| A run and the round of a companion, `take.rs` | Waits up to 60 seconds. Then the run ends with 1 and says so, and a companion makes another round after its pause | Held |
| The watcher that writes down a replaced process, `watched_work.rs` | Tries again at the next look | Held |
| The watcher at a heartbeat, `watched_work.rs` | Tells nothing until the next heartbeat | Broken |
| The watcher at the end of the session, `watched_work.rs` | Waits up to 60 seconds, at up to five looks. Then the next run tells it | Held |

The hooks, the questions, the leaving and the commands on the record of works take no turn.

## Decisions

### The watcher looks into its record before it asks for the turn

At a heartbeat the watcher reads the record of its work. When no step waits, it sends the heartbeat and takes no turn. When one waits, it asks for the turn, and reads the record again when it has it.

Reason: a watcher with nothing to tell has no reason to keep others from telling. The turn is there for a record that is changed, and the reading alone needs none: a record is put in its place whole, by a rename. A step that is kept right after that reading is told by the command that kept it, as a step that is kept right after the heartbeat is today.

This alone puts right the case that the test `a_run_a_command_and_the_watcher` meets by chance: when two heartbeats are due at one moment and one step waits, nobody stands in its way, and it is told before its heartbeat.

Rejected: a lock that readers share. The one that has to tell would still find it held.

Cost: at a heartbeat with a step that waits the record is read twice.

### A watcher that finds the turn taken sends its heartbeat, and tries again every second

It remembers that it passed its steps over. Each second, where it already looks at the questions of its session, it asks for the turn again. It forgets it when it had the turn or finds that no step waits any more.

Reason: each row of the first table but the first ends in the same way, whoever has the turn and for how long, so one way serves them all. The heartbeat stays on time, which is why the watcher did not wait before. The time after which the step comes is that of the other one and a second.

A telling that the server does not take is not tried again before the next heartbeat. Reason: the second is the pace for a free turn, and not for a server that is away.

Rejected:

- To wait for the turn before the heartbeat, as a command does. A run that starts an agent has the turn for 30 seconds and more, and a server takes a work whose heartbeats stop for one whose session is gone. While the watcher waits, it neither looks at the process nor tells the end of a question.
- To wait for a short time, such as 5 seconds, and then to pass over. The step would mostly come before its heartbeat. A run and a slow server hold the turn for longer, so the second way would be needed all the same, and with it the first one is one rule more for an order that no server reads anything from.
- To try again at the next look, 10 seconds later. It is as much code, and the step comes up to 9 seconds later.
- To leave the step to the one that has the turn, which would tell the steps of all works. A session waits for its command, and each step of another work can cost it 10 seconds. That a command reads no record but its own is a promise of `steps-of-a-session`.
- A lock for each work. A watcher would then find the turn taken only by one that tells its own steps. A watcher keeps the program with which it began for as long as its session lives, so one of the version before and a command of the new one would hold two different locks and write one record. A run would have to hold the locks of all works, and the unit that brought the lock rejected it for that. It is the change to come back to when works wait for each other for long.
- To spread the heartbeats of the works over the minute. Two would meet less often, and beside a command and a run nothing would change.
- To give the test more time. Its 75 seconds are those of the spec.

Cost:

- A server can get a heartbeat of a work and then a step that waited before it. Nothing in `requests-to-the-server` ties the two but for the start, and the start is told first here too: without the answer to it no heartbeat goes out.
- When a run told the step of this work and the server refused it, the watcher tells it once more right after the run.
- When the turn becomes free shortly before the next heartbeat and the server gives no answer, the step is told twice before that heartbeat, which comes up to 10 seconds later for it. A heartbeat waits for a step that is told before it in the same way today.
- While the watcher tells what it passed over, the ends of the questions of its session wait for up to 10 seconds a step, as at a heartbeat.
- A watcher asks once a second. Runs and commands that follow each other without a pause could keep the turn from it for longer. A run by itself comes at most every 30 seconds, and a command that waits asks 50 times a second, so the watcher takes no turn away from it for long.

### Another watcher is at work when it tells steps, and for three moments without one

The specs named a run and a command as what is at work, and said of the watcher only that a run and a command wait for it. Now they say that the watcher of another work passes over beside it too.

Reason: it is one lock, and a reader who meets a heartbeat before its step finds in the spec why. A watcher has the lock with no step to tell for a moment in three cases: it writes down a replaced process, another process told the last step between its reading of the record and its turn, or the session is gone and it looks whether an end is to be told. They are named with it, because a step of another work can be passed over then as well. The spec allows these moments and does not demand them: nobody can see from outside whether one held anyone back.

### A watcher of the version before stays as it is

It takes the turn at each of its heartbeats and passes over until its next one. Reason: a watcher keeps its program until its session ends, and nothing ends it for a new version. A new watcher that meets an old one passes over and comes back a second later, so the new one keeps its promise beside old ones.

### The model gets a second work

`models/passing.qnt` is new, and `models/watching.qnt` gets one act. The section "What the model shows" says which.

Rejected: a second work in `models/watching.qnt`. Its record holds the steps in their order, and it has 220,196 states with one work. The question here is only who tells a step that waits and when, and it needs neither the order nor the end of a session.

### No proof

The proven function `act_beside_the_process` says when a heartbeat is due, and stays. Whether a step was passed over is one more boolean of the watcher, and no function on numbers decides on it.

## Details

### The modules

| Module | What changes |
| --- | --- |
| `watched_work.rs` | The reading before the turn, the memory of what was passed over, and a function that tells it. Each telling of its steps, also the one at the end of the session, clears the memory |
| `watcher.rs` | The loop that looks at the questions every second calls that function |

The record, the requests, the settings and the outputs stay as they are. The `README.md` says that a watcher tells a step "within about a minute", and stays true.

### What stays as it is

- A run ends at the first step that the server did not take. The steps behind it are now told by their watchers right after the run.
- A watcher that finds a record that it cannot read sends nothing and tells nothing until the next heartbeat.
- The watcher at the end of a session waits for its turn as before.

## What the model shows

`models/passing.qnt` has two works with a watcher each, a run or a command, one turn, and a minute of six seconds at whose first second both heartbeats are due. In each second each watcher looks once, in any order. In the second of its heartbeat a watcher that passed over may look again, as the program does right after the heartbeat. A telling lasts up to one second more, and the run or the command, of which there is one in a minute, can tell the steps of any of the works or of none.

| Promise | The safeguard whose absence breaks it |
| --- | --- |
| `passesOnlyBesideATelling`: a watcher passes a step over only while the one that has the turn has something to tell | The look into the record before the turn |
| `triesEachStepInItsMinute`: a step that waited when its heartbeat was due was sent before the next one is due | The coming back for the turn |

The search visits 1,092 states and finds neither promise broken. Each of the two changed models breaks the promise of its row and keeps the other one. With both safeguards turned off, which is the program before this unit, both promises are broken: in a run in which both watchers look at one moment and only the second has a step, that step still waits at the end of the minute. That run was made with a module that is not in the file, because it describes no program that is built.

In `models/watching.qnt` the watcher gets the act `tellWhatWasPassedOver`: it can tell what waits whenever the turn is free, and not only at a look at which a heartbeat is due. That is more than the program does, which comes back only after it passed over. The search visits 220,196 states, 201,404 before, and `safe` holds. Each of its six changed models still breaks its promise. A run goes to a step that a command left and that is told in this way.

What the new model leaves out:

- The order of the steps of a work, the time that a server takes, a process that is killed, the end of a session, and a second run or command in the same minute. `models/telling.qnt` and `models/watching.qnt` hold the order, the kill and the end.
- The moment between the reading of the record and the turn. In the model a watcher reads and asks at once. In the program a command or a run can tell the last step that waits after the watcher read the record and before the watcher has the turn. The watcher then has the turn for the moment in which it reads the record again, with nothing to tell, and a watcher of another work that meets that moment passes over and tries again.

## How it is to be checked

- Each new scenario gets a test in cargo. A test of two watchers starts them in one process, with a clock that lets both go one second further at the same moment, so that their heartbeats are due together each time. Where the other watcher would have the turn only while it reads its record, the test repeats the moment 40 times, because about half of the meetings go well by chance.
- The clock of the test also lets one watcher go on while another one, a command or a run has the turn. So each scenario in which the turn is held for seconds is shown once, with the second in which each request comes.
- The scenarios beside a command and beside a run start `hivemind` itself for the command and the run, with a server that holds its answer back. The watcher is the function `watcher::watch` with the clock of the test. "The next heartbeat is due while the step is told" starts `hivemind session watch`, because the 10 seconds after which a request is given up are those of the computer.
- The tests of today stay as they are, but "A command while the watcher tells a step" also runs `complete` and `fail`. `requests_to_the_server::retry_after::a_run_a_command_and_the_watcher` gets no more time.
- The job `model` makes the runs and the searches of `models/passing.qnt` as those of the others.

## The questions of the design levels

This unit touches the levels code and architecture. It changes no text that a person reads.

| Level | Question | Answer | Where it is checked |
| --- | --- | --- | --- |
| Code | Is the responsibility clear? | The watched work knows what it passed over, and the watcher knows only when to ask | "A command of another work is at work" |
| Code | Are different reasons to change kept apart? | How often a heartbeat goes and how often the turn is asked for are two numbers. The first one stays | "A command of another work is at work", with the time to the next heartbeat |
| Code | Does success also hold on the combined path? | Two watchers, a server and a step go through the function that the program runs | "The heartbeats of two works are due at one moment" |
| Architecture | Who owns the data and the rules? | The record says what waits. The memory of the watcher says only that it is to ask again, and the record is read anew each time | "The other one told the step" |
| Architecture | What is compatible? | An old watcher and a new one use the same lock and the same record | None: a test would need the program of the version before |
| Architecture | How far does a failure reach? | A server that does not take a step holds back the later steps of that work alone. A watcher that is killed forgets what it passed over, and the next one tells it at its first heartbeat | "The server does not take the step that was passed over" |
| Architecture | Does a later step put right in silence what the product itself sent unfinished? | No. Nothing is sent twice for it but the step that a run told and the server refused | "The other one told the step", "The server does not take the step from the other one" |

## Risks

- A watcher whose steps wait asks for the turn once a second while a run is at work. Each time it opens the file of the lock, and it writes nothing into it.
- Three and more watchers with steps that wait at one moment are served one after the other. With a server that gives no answer each of them takes 10 seconds, and the last one comes later by the sum.

## Not verified

| What is not known | What shows it |
| --- | --- |
| How often two watchers meet on the computer of a person | The times of the heartbeats at a server |
| How often the meeting of two watchers goes wrong on Linux without the change. The trial was made on macOS, and "The heartbeats of two works are due at one moment" was seen failing there alone, in 20 of 20 runs and at the latest at the fourth of its 40 moments | That test on Linux with the code of the commit ee5fa94 |
| An old watcher beside a new one, which was read and not run | A watcher of the version before and one of the new one in one `HOME` |
| The longest time to the next heartbeat in "The next heartbeat is due while the step is told". A run of its test gave 70 seconds. Counted are 91: a look right before the 60 seconds are over, 10 seconds until the turn is free, 10 for the first request, a second of pause, and 10 for the second request | A test in which the turn becomes free right before that look |

The tests of the watcher, of the steps of a session and of `Retry-After` were run once on macOS with the finished code: 172 passed and none failed.

## Scenario review

4 requirements with 27 scenarios were searched by one run, by reading. It returned 29 clauses, 9 of them not shown or shown in part, and 2 behaviors.

Ended: 2026-12-29T22:13:37Z

Cut:

- "The server fails and no run follows" of `requests-to-the-server` was reworded: its WHEN says now that no step of another work waits. With one that waits, the step can come later than 75 seconds, which "The server fails, and a step of another work is told at the next heartbeat" shows.
- What a watcher does after it passed its steps over was not put into "The watcher tells the steps that wait before a heartbeat". It is another behavior and has a requirement of its own.
- "The other one told the step" was written for the words "that still wait" of "The watcher tells the steps that it passed over as soon as nobody else is at work".
- "Another watcher writes the process of its session down" was written for the sentence that such a watcher counts as at work.

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| Each command that tells a step waits for the watcher | | "A command while the watcher tells a step", with `complete` and `fail` |
| The watcher holds nobody back while it waits | | "A command and a run while the watcher waits for the next look" |
| The watcher holds nobody back when no step of its work waits | | "The watcher of another work while the watcher tries again" |
| A watcher that tries again after its step was told by the other one counts as at work, and a step of a second work comes after its heartbeat | "while its record holds no step that waits, it holds none of them back" | "The watcher of another work while the watcher tries again" |
| A step that was passed over is told right before the next heartbeat is due, gets no answer, and is told again before that heartbeat, which comes later | None forbids it: "A heartbeat that is due while it tells such a step goes after it" allows it, as each heartbeat waits for the steps before it. The proposal said that the time between heartbeats stays, and names the delay now | "The next heartbeat is due while the step is told", which bounds it |

Asked:

- none

Dropped:

- "It sends the heartbeat when the server answered the step of the start": "The step of the start was passed over", and "The start is not told yet" of `requests-to-the-server`.
- Another watcher at work, at which the watcher tells no step and does not wait: "The watcher of another work while the watcher tells a step" and "Another watcher tells a step".
- That a watcher counts as at work while it writes a replaced process down: the sentence allows it now and no longer states it, since nobody can see it from outside.
- That a step is sent again after 200 to 299 when the server gives the work once more: "The server gives the work once more" of `requests-to-the-server`.
- That a step is sent again when the session tells a further step or ends: "A step before it waits" and "The end of the session between two steps" of `requests-to-the-server`.

Beside the form the run named a conflict: the table of `requests-to-the-server` let the heartbeat go first beside another work only, and "A command is at work" of `watching-a-session` shows it beside a command of the same work. The table now says "another process of `hivemind`".

Not searched: the two scenarios that were added to "The watcher counts as at work while it tells a step", and "The next heartbeat is due while the step is told" with its sentence.

After the build two texts were narrowed to what the program does, the paragraph of "The watcher counts as at work while it tells a step" and the last row of the table of `requests-to-the-server`, and were searched again by one run, by reading.

Ended: 2026-12-29T23:39:00Z

Added:

- "The server does not take the step from the other one": every scenario let a watcher through that waits for the next heartbeat after a run told the step of its own work and the server refused it. "in the same order" and "that still wait" of "The watcher tells the steps that it passed over as soon as nobody else is at work" forbid it.
- The moment after the session is gone, to the paragraph of the first text.

Dropped:

- That a watcher has its turn for a moment when a step waits and the settings or the key cannot be read: a step waits then, so the sentence does not speak of it.

Not searched: the scenario that this added, and the wording that the two texts got from this search.
