# Design

## Context

`hivemind work take` asks the server for one work, starts a session for it, starts the watcher of that session, and ends. Nothing runs that command but a person. Three things go wrong without it: a work waits at the server, a step that the server did not take waits on the computer, and a session that a restart of the computer cut off is told to nobody.

After this unit a work gets to a computer in this way:

1. The person ran `hivemind hook add` once. The settings of Claude Code hold a hook for `SessionStart`.
2. The person opens a session. Claude Code runs `hivemind hook run`, which starts `hivemind session accompany <number>` for the process of the session and ends.
3. That companion looks every 10 seconds whether the process is there. When the pause after the last round is over, it makes a round: it does what `hivemind work take` does.
4. The server gives a work. The companion starts the agent, `claude --bg` without a setting, and the watcher of the new session. The hook runs in that session too, sees that no person opened it, and starts nothing.
5. The person closes the session. The companion ends at its next look, and those of other open sessions go on.

What holds from before and is not opened here: a computer receives work while Claude Code is open on it; nothing of `hivemind` stays up without a session; the server chooses which computer gets a work; the computer asks outward only, over HTTPS with its key, and only while `take` is `true`.

## Decisions

### The hook is one for `SessionStart` in the settings of the person

It stands in `settings.json` in the folder that `CLAUDE_CONFIG_DIR` names, else in `~/.claude`, without a matcher:

```json
{
  "hooks": {
    "SessionStart": [
      {
        "hooks": [
          { "type": "command", "command": "/opt/hivemind", "args": ["hook", "run"], "timeout": 10 }
        ]
      }
    ]
  }
}
```

Reason: this file holds for every project of the person, and Claude Code adds the hooks of its several files together ([hooks](https://code.claude.com/docs/en/hooks), read on 2026-12-29). With `args` the program is started without a shell, so a path with a space needs no quotes. Without a matcher the hook also runs after `/clear`, after a compaction and when a session is resumed. That costs little, since a session that has a companion gets no second one, and it brings a companion back that was killed. The timeout is 10 seconds in the place of the 600 that Claude Code gives, because Claude Code holds the first prompt back until the hook ends.

Rejected:

- A plugin of Claude Code. It needs a place from which it is installed and updated, and it could then differ in its version from the program.
- The settings of a project. A person would add the hook to each one, and the work has nothing to do with the project of the open session.
- A hook for `Stop` or `UserPromptSubmit` as well. It would reach a session that was open before the hook was there. It would run in every turn of every session, for a case that comes once for a computer.
- The companion as a hook with `async`. Claude Code starts one for each event and ends it with the session of `-p`, and nothing keeps two of them apart.

Cost: a session that was open before `hivemind hook add` has no companion until `SessionStart` comes again. The command says that the sessions which begin from then on take work.

### `hivemind hook add` writes the file, and changes nothing but its own hook

The command reads the file as JSON, puts the hook at the end of `SessionStart` or in the place of the one that is there, and writes the whole file. It keeps the order of the keys, and each number, each string, `true`, `false` and `null` with the characters that stood there, so that `1e2` stays `1e2`. It writes the new text beside the file, reads the file once more, and starts over when it changed since. Then it renames the new one onto it. Where the file is a link, it does so at the target.

Reason: the person should not have to edit JSON, and a file that is half written would take every setting from Claude Code. Claude Code writes this file as well, and its documentation names no lock.

A hook of `hivemind` is known by its `args` and by the file name of its `command`, which begins with `hivemind`, or by the path that the command would write. Reason: a program that was moved or built anew has another path, and a second hook would stay behind and fail at each start.

The hook names a link to the program as the link. Reason: programs that install others keep a link in one place and put each version into a folder of its own. The target would be gone with the next version. On Linux the operating system tells a program its path without the link, so the command finds itself by the word with which it was called and by `PATH`.

Rejected:

- To print the lines that a person puts in. A mistake breaks every setting.
- To write only the new lines into the text as it is. It keeps the form of the file, and needs a second reader of JSON that knows the places in the text.
- To keep a copy of the file from before. `hivemind hook remove` takes out what was put in, and the copy would lie there with whatever secrets the settings hold.

Cost: the indent of a file that was formatted in another way changes. Between the second reading and the rename lies a moment in which a change by Claude Code would be lost.

### The hook looks at one variable, and at the arguments of the process

| Session | `CLAUDE_CODE_SESSION_ATTENDED` | How it was found |
| --- | --- | --- |
| Opened at a terminal | `1` | Read in the shell of one, Claude Code 2.1.358 |
| `claude -p`, started new and resumed | `0` | Read in the hook, three runs, 2.1.358 |
| `claude --bg` | `0` | Read in the hook, one run, 2.1.358 |
| Through a bridge | `0`, and `--sdk-url` is an argument of the process | Read in the shell of one, 2.1.345 |
| A subagent | It has no process and no `SessionStart` of its own | One run with a subagent ran the hook once, 2.1.358 |

The runs of `claude -p` and of `claude --bg` were started from a shell in which the variable was `1`, and their hooks got `0`: Claude Code sets it for each session. So the hook takes `1` as a session that a person opened, and `0` with `--sdk-url` as one that a person talks to from another device.

Reason: this keeps a session that was started for a work from asking for work. The one documented way to list the sessions does not tell them apart: `claude agents --json` gave each of the runs of `claude -p` as `"kind": "interactive"`, and one call took between 1.5 and 2.8 seconds on a computer under load.

Neither the variable nor the option is named in the documentation. When the variable is missing or holds something else, the hook ends with 1, and Claude Code shows its line to the person. Reason: a companion for every session would have the sessions of works ask, and no companion without a word would look like a server that has no work.

Rejected:

- To leave out sessions through a bridge. A person works in them, and `claude` is open on that computer.
- `CLAUDE_CODE_BRIDGE_SESSION_ID`. It says that a connection is there now, also for a session that was opened at a terminal, and a program that the session starts gets it as well.
- `CLAUDE_CODE_ENTRYPOINT`. It is `cli` both at a terminal and in the background.

Not opened by a person, and so without a companion: a session in the background that the person started with `claude --bg`, and one of a program that uses `claude -p`.

### A record keeps the session of a work from asking

Before its first request a round looks whether a record names the process of its own session. When one does, the companion ends.

Reason: `agent` is a setting. A program that opens the session of a work in a terminal gives it the variable `1`, and then the hook starts a companion. That companion would go on asking after the person closed everything that the person opened, and each work would bring the next companion. The record is written by `hivemind` itself, while the run holds the lock that a round needs, so a round never sees the time between the start and the record.

A record that cannot be read names no process, so the round cannot know whose session it has. It then sends no request, ends as one that did not fail, and leaves the name of the file in what is kept of it. The companion stays and looks again at the next round. Reason: a round that asked could be one of the session of a work, and a companion that ended would leave the computer without one for a file that a person can put right.

The records are read once under the lock of the run and the turn of the steps, and that one reading decides both whether the session is one of a work and whether a request may go out. Reason: with two readings, a record that was put right between them would be unknown to the first and no hindrance to the second, and the session of a work would ask.

Cost: a start that ended with `outcome-unknown` leaves no process in the record. When such an agent opened a session in a terminal all the same, that session has a companion like one of a person.

Rejected: a variable that `hivemind` gives the agent. `claude --bg` hands the session to a service of Claude Code, and whether that one passes a variable on is not documented.

### A companion belongs to one process and is known by its lock

The companion takes the lock `~/.hivemind/companions/<number>-<beginning>.lock`, where the beginning is the moment at which the process began. It holds the lock as long as it runs and removes the file when it ends. The hook starts it detached, as a run starts a watcher, and waits up to 2 seconds until the lock is held. One that is later is ended, as a late watcher is, and the hook says that this session takes no work. Cost: on a very busy computer a session can stay without a companion until `SessionStart` comes again.

The hook makes the file of the lock, and the companion takes the lock of a file that is there and makes none. Without the file it ends with 0, as at a look that finds it gone, and the hook ends with 0. Reason: `hivemind hook remove` ends the companions by taking these files away, and a companion that a hook was just starting would put its own back and take work as long as its session lives. Cost: `hivemind session accompany` given by hand ends at once where no hook made the file.

| What happens | What the companion does |
| --- | --- |
| `/clear`, a compaction, another session resumed in the same window | The process stays, so the companion stays. The hook runs again and starts none |
| `claude --resume` in a new process | The new process gets its own |
| The session crashes or is killed | It ends at the next look, at most 10 seconds later |
| Two sessions open at the same moment | Each has its own. The lock of the run lets one of them ask |
| The computer sleeps | Nothing runs. The first look after it finds the pause over and asks once |
| The companion is killed | The next `SessionStart` of the session starts another one. Until then the companions of other sessions ask |

Reason: the operating system frees a lock when its process is gone, however it went. The number alone comes back for another process.

One look without the process is enough, other than for a watcher, which takes three. Reason: Claude Code starts the process of a session in the background anew, and not that of one that a person opened.

Rejected: one companion for all sessions of a computer. It would outlive the session that started it, or its end would leave the others without one.

### Whoever finds the pause over asks

No companion is chosen. Each one reads at its look when the last round ended and how long the pause is. When the pause is over, it takes the lock that a run takes, reads both again, and makes the round. A companion that does not get the lock tries at its next look.

They stand in `~/.hivemind/round.json`:

```json
{ "at": 1798515972418, "pause": 30, "failed": 0, "met": "The server has no work for this computer." }
```

`at` is in milliseconds since 1970, and `pause` in seconds. Reason: in whole seconds an `at` that was rounded down would let a round begin up to a second early, and one that was rounded up would lie after the time of the day and look like a clock that was set back.

A round writes `at` before its first request, with the pause and the failures of the round before it and with a `met` that says that the round did not end yet, and the whole file at its end, while it still holds the lock of the run. When the first writing fails, the round sends nothing. Reason: without it each companion would ask at each look. When the last one fails, the first one holds: the failure of that round is not counted, and the next round sends nothing while the file cannot be written. A file that cannot be read counts as none, and the round writes it anew.

Reason: when the session of the one that asked last is closed, nothing has to be handed over. The pause that the server named, and the one after failures, hold also for a person who opens and closes sessions one after the other.

Rejected:

- A lock that one companion holds as long as it lives. The others would have to notice its end, and its count of failures would be lost.
- A lock for the rounds alone, beside that of the run. A round and a run that a person started would then ask at the same time and start two sessions for one place.

The pause is counted by the time of the day, because the steady clock of one process says nothing to another one and can stand still while the computer sleeps. A clock that was set back ends the pause at once, which costs one request.

Cost: a run that a person starts during a round ends with "another run is at work". A round without a work lasts as long as one request, and one with a work as long as the start of its session.

### 30 seconds between two rounds, and up to 5 minutes after failures

| Number | Reason |
| --- | --- |
| 30 seconds between rounds | A person who hands a work over sees a session within 45 seconds. A computer sends two or fewer requests a minute, however many sessions are open |
| 60, 120, 240, 300 seconds after failed rounds | A server that is away is asked less and less, and is found again within 5 minutes and 10 seconds. A start that fails uses up a work, so an agent that cannot start uses up at most 12 in an hour once the pause has grown |
| 10 seconds between looks | The one of the watcher |

The numbers are a judgment and were not measured.

Nothing random is added to a pause. Clients that wait the same time after one outage come back at once, and a random part is the usual answer to that. Here a round begins at a look, and the looks of a computer begin when its person opened a session. That spreads the requests of several computers over 10 seconds.

A round that sent no request did not fail. Reason: the computer is not ready, and the person who puts that right should not wait for minutes.

Rejected: a request that the server holds open until it has a work. The computer gives a request up after 10 seconds, and a server that is made of short calls cannot hold one.

### The server can name the pause with `Retry-After`

The number holds for the next pause, within 1 to 3,600 seconds. After a start that failed it can lengthen the pause and not shorten it.

Reason: the server knows its load and whether it wants to be asked at all, and a computer that has this program already cannot be told so in another way later. RFC 9110 has the header for a server that is asked too early.

### One session of a work at a time, unless the person says more

The new key `concurrent` is a whole number from 1 to 100, and 1 without the key. A round asks for no work while that many sessions are at work: records that name a process and hold neither an end of the work nor `session-ended`. The word is the one of GitLab Runner for the number of its jobs.

Reason for the 1: every session starts in the same folder and with the same account, on a computer at which a person works. This number is a judgment.

Reason for counting records: the watcher of each session writes its end into the record, also when the session said nothing. A round starts the watchers that are missing also when it asks for no work, so a session that ended without a watcher stops counting too. No session is counted by a time that somebody guessed.

A start that ended with `outcome-unknown` does not count. Reason: no process is known, so nothing on the computer would ever say that it ended. Cost: when such a start did leave a session behind, one more than `concurrent` can be at work. The pause after failures holds that back.

`hivemind work take` asks however many are at work. Reason: a person asked for it.

### The person sees the session of the work, and asks for the rest

Nothing is written into the open session. The session of a work stands in `claude agents` and in `hivemind session list`, as after `hivemind work take`. `hivemind hook show` prints whether the hook is there, how many companions run, and when the last round was and what it met.

Reason: the companion has no terminal, and what a hook writes to its standard output goes to Claude as text. Without `hivemind hook show` a login that ran out or a wrong key would look like a server without work.

To stop:

- `take` to `false` in the settings: the next round sends nothing. The companions stay and go on when it is `true` again.
- `hivemind hook remove`: the hook goes, and each companion ends at its next look, because the file of its lock is gone. A round that waited for its turn looks for that file once more before its first request, and a companion that a hook is just starting does not find it. No signal is sent, so no process is ended by a number that another one took over. Two moments are left: a request that goes out right after the look, and a hook that Claude Code began before the command and that makes its file after it. The second is not told from a hook of a session that began later.
- Closing the sessions.

A session that was started for a work goes on in all three cases.

### The commands are `hivemind hook add`, `remove`, `show` and `run`

`add` and `remove` are the pair for a thing that is put into a container, and `show` is the word of `hivemind work show`. `run` is for Claude Code, and `hivemind session accompany` stands beside `hivemind session watch`: both live as long as a session. The help says of both that a person has no need of them.

## Details

### The modules

| Module | What it gets |
| --- | --- |
| The settings of Claude Code, new | The place of the file, its reading and its writing, and beside it the hook in it: put in, taken out, found. It knows no session |
| JSON as it was written, new | The objects and lists of a text in JSON, with each other value as the characters that stood there |
| The own path, new | The path of the program as it was called, for the hook and for the companion |
| The hook, new | Which session a person opened, and the start of its companion |
| The companion, new | The looks at the process and at its lock |
| The round, new | Whether a round is due, one run of the taking, and what came of it |
| The last round, new | The file on it, and the next pause |
| The records | Which works have a session at work. The start of the missing watchers and the count go by the same answer |
| The taking | Two callers: the run of a person, which always asks for a work, and the round, which asks for none while enough sessions are at work. It gives back what happened in place of printing it |
| The start of a watcher | Its first part, the detached start and the lock, is given to the companion as well |
| The requests | `Retry-After` of each answer |
| The process of a session | The arguments of a process, of which one is looked for: from `/proc` on Linux, and on macOS with the crate `sysinfo`, because `libproc` does not give them and the workspace forbids `unsafe` |
| What this computer asks, new | The three lines of `hivemind hook show` |

### What a round failed at

| What happened | The pause |
| --- | --- |
| No work, a session was started, a work that was started before, enough sessions were at work, no request was sent | 30 seconds, or `Retry-After` |
| No usable answer to `POST /holds`, a step that still waits | The one after failures, or `Retry-After` |
| No session was started for a work, or its record was not written | The longer of the two |

### The environment

The companion has the variables that Claude Code gave the hook, and hands them on to the agent, as a run hands on those of its shell. Among them are variables of the open session, such as its id. A session that was started with `claude --bg` from the shell of another session got values of its own for its process, its id and whether it is attended.

## What the model is to show

The unit brings a fourth model, `models/accompanying.qnt`: two sessions that a person can open and close, the session of the first work, a companion for each, one run of a person, a server with three works, `concurrent` as 1 and as 2, the file on the last round, and `hivemind hook remove` at any point. Each companion and the run can be killed at any point.

Reason: several companions, runs and watchers change the same files, and what the unit promises of them rests on the order of the steps.

| Promise | The safeguard whose absence breaks it |
| --- | --- |
| `asksOneAtATime`: of the rounds and the run of a person, no two are between their first request and their end | The lock of the run |
| `keepsThePause`: no round begins before the pause of the last one is over | The second reading of the file under the lock |
| `asksBesideASession`: a round begins only while the session of its companion is there | The look right before the round |
| `startsNoMoreThanAllowed`: a round starts no session while `concurrent` are at work | The count under the lock |
| `asksForNoWorkOfItsOwn`: the companion of the session of a work begins no round while the record of the work names that session, or while its start goes on | The reading of the records under the lock |
| `outlivesNoSession`: a companion ends at its first look without the process | The look |
| `asksNothingAfterTheRemoval`: after `hivemind hook remove` no companion begins a round that was there or was being started | The look right before the round, and the file of the lock that the hook alone makes |

Each safeguard is a constant, as in the models before, and a run for each ends in the broken state. Further runs show that the second companion asks after the session of the first was closed, and after the first was killed in the middle of a round.

The search of TLC ends after 1,201,860 states with `concurrent` as 1, and after 1,282,548 with 2.

What the model takes as one step, or leaves out:

- The look right before a round and the writing of its beginning are one step, and the first request is another. A session that ends or a hook that is removed between the look and the request is not seen.
- A start that was cut off, or whose outcome is not known, names no process in its record. The session that it left behind can get a companion that asks, as "A record keeps the session of a work from asking" says. No promise forbids it.
- The hook makes its file and starts the companion in one step. A hook that began before the removal and makes its file after it is one that runs after it.
- While a companion that is no longer wanted lives, the hook does not run again for its session.
- The pause is over at some time. Its length is left to the proof.

## What the proof is to show

Four functions of `crates/hivemind-rules` decide, made of numbers and booleans, of which none calls another:

```rust
pub fn is_time_for_a_round(ended: u64, pause: u64, now: u64) -> bool

pub fn pause_after_failures(failed_in_a_row: u64) -> u64

pub fn pause_with_the_server(own: u64, said: u64, start_failed: bool) -> u64

pub fn has_room(at_work: u64, concurrent: u64) -> bool
```

For every value of the arguments the proof with cargo-anneal shows of the compiled form that it returns, that it does not panic, and that

- `is_time_for_a_round` is true exactly when `now` lies before `ended` or at least `pause` after it,
- `pause_after_failures` is 30, 60, 120, 240 for 0 to 3, and 300 for every greater number,
- `pause_with_the_server` is `said` held between 1 and 3,600, and with `start_failed` never below `own`,
- `has_room` is true exactly when `at_work` is below `concurrent`, so also a number at work above it leaves no room.

From the first follows that the subtraction never goes below zero and that a clock that was set back does not stop the asking. `proof/Refused.lean` gets a wrong copy of each with one call:

| Function | What is wrong in the copy | The call | It answers | The rule asks for |
| --- | --- | --- | --- | --- |
| `is_time_for_a_round` | It waits when `now` lies before `ended` | `(100, 30, 50)` | `false` | `true` |
| `pause_after_failures` | It has no fourth step | `(3)` | `300` | `240` |
| `pause_with_the_server` | It leaves out `start_failed` | `(60, 1, true)` | `1` | `60` |
| `has_room` | It lets one too many through | `(1, 1)` | `true` | `false` |

Which session a person opened is no such function: it would say again what the table of its decision says. The scenarios hold it.

## How it is checked

- Each scenario gets a test in cargo, with a server, an agent, a list and processes of the tests, on `ubuntu-24.04` and `macos-26`. No test starts Claude Code, and none reads or writes the settings of a person: each has a `HOME` of its own and takes `CLAUDE_CONFIG_DIR` out of its environment.
- The clock of the companion comes from outside, as that of the watcher does, and tests hand in one that goes five times as fast. What a request and a start take goes at its true speed.
- A test that starts a companion ends it, the processes of its sessions and the watchers, also when it fails.
- The tests run in three parts at the same time, on each of the two systems. The modules of a part stand in `checks.yml`, and the first part fails when a test is in no part or in two. Reason: the tests of the unit are long and wait most of their time. Three and not more, because GitHub gives an organization five computers with macOS at once for all its repositories.
- A test for each safeguard is seen to fail without that safeguard before it counts.
- With Claude Code 2.1.358 on macOS and a server of the trial, once each. The hook stood in a settings file of the trial, which each session got with `--settings`, and the sessions ran in a terminal that a program held:

| What was done | What was seen |
| --- | --- |
| A session was opened | A companion, and a question about every 30 seconds |
| A work was handed over | Its session told `session-started` 12 seconds later and `work-completed` 16 seconds after that. It got no companion, and no question came while it worked |
| `/clear` in the first session, and a second one opened | Two companions |
| `/exit` in the first session | One companion after 4 seconds, and the questions went on |
| The terminal of the second session closed | No companion after 8 seconds |
| That session resumed | A companion after 2 seconds |
| `hivemind hook remove` while it was open | No companion, no further question while the session stayed open, and the session went on |
| `claude --bg` given by a person | No companion |
| A session while the program was gone, and one while `~/.hivemind` was a file | `SessionStart:startup hook failed` with the path that is missing, and with `This session takes no work.` and the reason |

## The questions of the design levels

This unit touches the levels code and architecture. The lines that the commands print are its only content.

| Level | Question | Answer | Where it is checked |
| --- | --- | --- | --- |
| Code | Is the responsibility clear? | The proven functions decide, the companion looks, the round takes work through the taking that a run uses | "A work is handed over while a session is open" |
| Code | Are different reasons to change kept apart? | What Claude Code writes and names is in the modules of its settings and of the hook, and none of them knows a work | "A session through a bridge", "Hooks of others" |
| Code | Are external values kept apart? | The settings of Claude Code, its variables, `Retry-After` and the file on the last round are each read once and checked | "A file of another form", "A variable that is missing", "Values of another form", "What is on the disk is broken" |
| Code | Does success also hold on the combined path? | The hook starts a companion, which takes a work, whose session tells its end, after which the next one is taken | "One session is at work" |
| Architecture | Who owns the data and the rules? | Claude Code owns its settings and which session is attended, the server which work a computer gets, the records which sessions are at work | "Hooks of others", "A session ends without a word" |
| Architecture | Do the dependencies point in the intended direction? | The companion knows the taking, and the taking knows no companion | "A person takes a work in a pause" |
| Architecture | What is compatible? | Settings without `concurrent` and records of the version before are read. A server without `Retry-After` is asked every 30 seconds. A program of the version before refuses settings with `concurrent` and names the key | "One session is at work", "A server that says nothing of the pause" |
| Architecture | How far does a failure reach? | A companion that ends takes no session with it, and another one goes on. A server that is away costs requests with a growing pause | "The companion is killed while it asks", "Six rounds fail" |
| Architecture | Does a later step put right in silence what the product itself sent unfinished? | A killed companion comes back at the next `SessionStart`, which is kept for a kill from outside. A companion that could not begin is told by the hook | "The companion was killed", "The companion cannot begin" |

## What the build can take from the branch `feat/keep-asking-for-work`

That branch holds a service that asked for work without a session, which this unit takes the place of. Of its code these parts fit: the pause and its count of failures, the reading of `Retry-After`, the outcome of a taking as a value, and the outputs of the agent that lead nowhere. What it has on launchd, on the log of the service and on counting a session for an hour does not.

## Risks

- Claude Code can change or drop the variable and the option. The hook then fails in the open for a missing variable. When background sessions got the value `1`, each would have a companion until its first round, in which the record ends it.
- `disableAllHooks`, or an organization that allows its own hooks alone, keeps the hook from running. `hivemind hook show` then prints the hook and 0 companions.
- A person who deletes the program without `hivemind hook remove` sees a hook that failed at the start of each session.
- A companion keeps the program that it began with until its session ends, which can be days. After an update two versions share the records and the file on the last round.
- A session that waits at a question for a permission holds the one place. The server sees that the computer does not ask, and not why.
- A process of the same person can write a record or the file on the last round, and so stop the asking.

## Not verified

| What is not known | What shows it |
| --- | --- |
| Which value the variable has in the app of Claude Code on a computer and in the extensions of editors | `hivemind hook show` after a session was opened there |
| Whether a hook of a session through a bridge gets the values that its shell has | The hook in such a session |
| Whether the companion asks after a Mac slept, while the network is not there yet | A Mac that sleeps for ten minutes |
| The hook in the settings file of a person, beside their other hooks. The trial read it from a file of its own | `hivemind hook add`, a session, and `hivemind hook remove` there |
| A session of Claude Code on Linux | The steps of the trial on Linux |
| Whether the 30 seconds and the one session are what a person wants | Use |

## Scenario review

38 requirements with 97 scenarios were searched by one run, by reading. It returned 137 clauses, 41 of them not shown or shown in part, and 11 behaviors. It also named two scenarios that could not hold, because a session of a run took the one place.

Ended: 2026-12-29T00:08:06Z

Cut:

- "`hivemind hook remove` takes the hook out and ends the companions" was split into "`hivemind hook remove` takes the hook out" and "`hivemind hook remove` ends the companions": the file and the processes are two behaviors, and the second holds also without a hook in the file. "The hook stands alone" was written for the first. "A session of a work goes on" was put into "Two sessions are open" of the second.
- "A companion is refused for a process that is not there" was split from "A session has one companion": its scenario showed a behavior that no sentence held.
- "A computer without an open session asks for nothing" got its sentences: it had a scenario alone.
- "A `Retry-After` of another form counts as none" was split from "The server can say when the computer asks again".

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| No round begins without a look right before, and a process that was not collected is gone | | "The session ends right before a round", "The session ends" |
| Nobody asks while sessions of works live, and what was handed over is kept | | "The last session was closed", with a work that told its end |
| The companion leads a session of the operating system | | "What the companion has" |
| A round tells each step that waits | | "Steps wait" |
| The rules of the requests, of the hold, of the agent that does not end and of the wait for a command hold for a round | | "The requests of a round", "The start in a round" |
| Each kind of failure lets the pause grow, and a record that cannot be written holds the longer pause | | "What counts as failed", "The agent fails and the server wants to be asked soon" |
| A round writes before its first request | | "A round that was cut off" |
| A round tells the steps that wait while enough sessions are at work | | "A step waits while enough sessions are at work", with a work that no watcher has |
| More sessions are at work than `concurrent` says, and a round asks | "or more" | "More sessions than the number" |
| Each start that failed gives no session that counts | | "A start that failed" |
| Every setting and the records are read anew, for each companion | | "Another key, server, agent and folder", "Another number, and a record of a run" |
| An agent that does not exist or does not end, and folders that cannot be written, end no companion | | "A start that failed", "What cannot be written or started" |
| The companion of the session of a work tells no step either | | "An agent that opens its session at a terminal" |
| Each command goes on in a pause | | "A session tells a step in a pause" |
| A program with another name puts in a hook that it does not find again | "or is the path that the command would write" | "Another name and two hooks" |
| Of two hooks of `hivemind` one stays | "takes the others out" | "Another name and two hooks", "The hook stands alone" |
| A setting that Claude Code writes meanwhile is lost | "they read it anew" | "The file changes meanwhile" |
| The indent, other modes, and the link after `hivemind hook remove` | | "The indent", "A link and a mode" |
| A file that cannot be read or written, and what is wrong with it | | "A file that cannot be read or written", "A file of another form" |
| The companions end also when the settings of Claude Code cannot be used | "or could not be read or written" | "Two sessions are open" |
| A companion of a session after `hivemind hook remove` and `hivemind hook add` ends at once | "gets a companion as before" | "The hook is put in again" |
| A cloud session with `--sdk-url` | | "A cloud session" |
| The hook waits for no other program | | "A work that waits already" |
| `hivemind hook show` starts no program and hinders no companion | | "A computer that asks" |
| A step that was refused is not named beside `concurrent` | "it names the work and the answer as well" | "Two sessions and a step that waits" |
| `Retry-After` in an answer outside a round | "changes nothing of the pause" | "An answer outside a round" |
| A header of another form after a round that failed | | "Values of another form" |
| The watcher and a run send while a companion waits | | "A run, a command and the watcher" |
| The hook, and a companion that waits for the answer to a step, listen on nothing | | "A companion" |

"A person takes a work in a pause" and "A run is at work when a round is due" got `concurrent` 2. That the server took an end or not was left out of "A session is at work until its end is in the record": a round asks for no work while a step waits, so it could never be seen.

Asked:

- None. Nothing written spoke of three behaviors, and they were settled as matters of construction:
  - The program changes while a session is open: the companion goes on with the old one, as a watcher does. "A companion keeps the program that it began with" says it.
  - The program is a link: the hook names the link. "A link to the program" shows it.
  - The companion begins after the 2 seconds: it is ended, as a late watcher is. "The companion is slow to begin" shows it.

Dropped:

- The companion looks when it begins: "A process that is not there".
- A session that a start with `outcome-unknown` left behind has a companion: a sentence of "The session of a work asks for no work" names it as a limit.
- `hivemind hook run` starts a companion after `hivemind hook remove`: a sentence of "`hivemind hook remove` ends the companions" allows it. Claude Code runs the hook only where a settings file still names it.
- `hivemind hook show` shows an older round when the last one could not be written: a round that cannot write sends nothing, as "Nothing can be written" shows.
- The keys of the settings and what holds without them: "A key that does not exist", "A key that is missing" and the scenarios of `taking-work`, and for `concurrent` "One session is at work".

Not searched: what the review itself added, "A companion keeps the program that it began with" among it.

While the pause for all companions was built, five requirements got a sentence or a scenario and were read again against their scenarios, by the one who built it. No other run searched them.

Ended: 2026-12-29T01:23:48Z

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| A round whose session is one of a work asks, because the record of that work cannot be read, or could not be read a moment before | "a round cannot know whether its session is one of a work: it sends no request" | "Its record cannot be read for a time", "Its record can be read again while a round begins" |
| A round that waited for its turn asks after its session ended | | "The session ends while a round waits for its turn" |
| Two rounds that wait for the same command both ask when it ends | | "Two rounds are due while a command tells a step" |
| The end of a round cannot be written, and each companion asks at each look | "what it wrote before its first request holds" | "The end of a round cannot be written" |
| `hivemind hook show` says nothing of a round that did not end and of a program that is gone | "that no file stands at the path of the program of the companion, that the round did not end yet" | "A round that did not end, and a program that is gone" |

While the hook was built, "`hivemind hook remove` ends the companions" got a scenario and was read again against its scenarios, by the one who built it. No other run searched it.

Ended: 2026-12-29T02:38:19Z

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| A round that waited for its turn asks after `hivemind hook remove` | "begins no further round" | "A round waits for its turn" |

While the model was built, the same requirement got a sentence and a scenario and was read again, by the one who built it. No other run searched it.

Ended: 2026-12-29T03:58:49Z

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| A companion that a hook is starting while `hivemind hook remove` runs takes work until its session ends | "A companion that a hook is starting at that moment ends too, and begins no round" | "A hook is starting a companion" |

## Domains read

Of the notes of the team that are kept outside this repository: `claude-code`, `command-line-interfaces`, `distributed-architecture`, `cargo-anneal` and `quint`. `claude-code` holds nothing on the variables of a session, so the pages of Claude Code on hooks, settings, variables of the environment, background sessions, headless runs and Remote Control were read, on 2026-12-29.
