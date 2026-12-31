# watching-a-session

## Purpose

States what `hivemind` does while a session that it started lives: the watcher, a process of `hivemind` that lives as long as the session, and `hivemind session list`, which shows a person the sessions that live.

The watcher of a session is the process `hivemind session watch <identifier>`, where `<identifier>` is that of the work. A run starts it, and a person has no need to. A session lives while its process is there. It is at work while it lives and told no end of its work, however long it says nothing: a session that did its work can live on. The list of sessions, the id of a session and its process are those of the spec `sessions-of-a-work`, the requests, the steps, the end of a work and the heartbeats those of `requests-to-the-server`, a run and a record those of `taking-work`, the commands with which a session tells a step those of `steps-of-a-session`, and the settings and the key those of `settings-of-a-computer`. A step waits while the spec `requests-to-the-server` has the computer send it again.

In the scenarios the settings are complete and turn the taking on, a key is set, the server is one that the test starts and takes each step and each heartbeat, W is the work `0b7c1f0e-5d0a-4c39-9a55-2f6f1c0a7e11`, whose session a run started and told, the process of that session is one of the test and goes on, the list of sessions gives that process for as long as it is there, and P is the address `https://code.example/ada/engine/pull/12`, unless a scenario says otherwise.

## Requirements

### Requirement: A run starts a watcher for the session that it started

When a run found the process of a session, it writes the process into the record of the work, starts the watcher of the session, and then tells `session-started`. For a start that failed it starts none.

#### Scenario: A session was started

- **WHEN** a run started the session of W and ended, and another run started the session of a second work and ended
- **THEN** one process `hivemind session watch` runs for each of the two identifiers, and no other process of `hivemind` runs

#### Scenario: The server is slow to take the start

- **WHEN** the server holds its answer to `session-started` of W back for 5 seconds, and `hivemind session list` runs in that time
- **THEN** it prints the line of W with the number of the process of the session and `watched`

#### Scenario: A start that failed

- **WHEN** the agent ends with 1, and in another run ends with 0 while the list has no session
- **THEN** no process of `hivemind` runs after the run ended

### Requirement: The watcher outlives the run and its terminal

The watcher leads a session of the operating system of its own, without a terminal. Its folder is `/`, its standard input, output and error lead nowhere, it has the environment of the run, and it holds no file, no lock and no output of the run.

#### Scenario: The terminal is closed

- **WHEN** a run at a terminal started the session of W and ended, and the terminal is closed, and in another case the process group of the run gets the signals 1, 2 and 15 right after the run ended
- **THEN** the server gets a heartbeat of W after that

#### Scenario: What the watcher has

- **WHEN** a run at a terminal with the variable `EMPTY` with an empty value and `CLAUDE_CONFIG_DIR` with `/srv/claude` started the session of W and ended, and the watcher, its folder, its terminal, its open files and its variables are read
- **THEN** its folder is `/`, it has no terminal, its standard input, output and error are `/dev/null`, its one other open file is the lock of the session, and it has the variables of the run

#### Scenario: The program that started the run waits for its outputs

- **WHEN** a run is started with pipes as its standard output and error, and the agent leaves behind a session that holds neither
- **THEN** the readers of both pipes see their end within 2 seconds after the run ended, while the watcher runs

#### Scenario: A run after the watcher was started

- **WHEN** the watcher of W runs, the server has a second work, and a run starts
- **THEN** the run starts the session of the second work and ends with 0

### Requirement: The watcher looks every 10 seconds whether the process of its session is there

It looks for the first time when it begins. The process is there when one with its number runs that began at the same moment, as the operating system gives it. A process that ended and that its parent did not collect is not there. One that is paused is there. How long a session has been silent counts for nothing.

#### Scenario: A session that does nothing

- **WHEN** the process of the session sleeps for 220 seconds and tells nothing, and in another case is paused with the signal SIGSTOP for that time
- **THEN** the server gets at least three heartbeats of W in that time and no `session-ended`

#### Scenario: Another process has the number

- **WHEN** the record of W names the number of a process that runs and another moment at which it began, in another case a moment of an earlier start of the computer, the list has no session, and the watcher of W is started
- **THEN** the server gets `session-ended` of W within 28 seconds after the watcher began and no heartbeat, and the other process still runs

#### Scenario: A process that nobody collected

- **WHEN** the process of the session ended, its parent runs and does not collect it, and the list does not name it any more
- **THEN** the server gets `session-ended` of W within 40 seconds

### Requirement: A session whose process was replaced lives on

When the process is not there, the watcher asks for the list of sessions. A process that the list gives for the id of the session is the process of the session from then on, and the watcher writes it into the record. A list that does not come whole and in its form within 10 seconds gives none. The process of the session is gone when three looks one after the other found none.

#### Scenario: The process is replaced

- **WHEN** the process of the session ends, and the list gives another process for its id 15 seconds later
- **THEN** the server gets the next heartbeats of W and no `session-ended`, `hivemind session list` shows the number of the new process, and when that one ends and the list gives none, the server gets `session-ended`

#### Scenario: One look finds the process again

- **WHEN** two looks find no process, the third finds a new one, and later two looks find none and the third finds another
- **THEN** the server gets no `session-ended` of W

#### Scenario: The third look

- **WHEN** a look finds no process, and the one before it found none either, and in another case the two before it, and the record holds no end
- **THEN** the watcher waits in the first case and tells the end in the other

#### Scenario: The list still names the process that ended

- **WHEN** the process of the session ended, and the list goes on giving its number for the id
- **THEN** the server gets `session-ended` of W within 40 seconds

#### Scenario: The list cannot be read

- **WHEN** the process of the session ended, and the program of the list does not exist, prints `{`, or runs for 60 seconds, each in a case of its own
- **THEN** the server gets `session-ended` of W within 70 seconds, and no process of that program is left

### Requirement: A heartbeat goes to the server every 60 seconds while the session lives

At a look that finds the process of the session, a heartbeat is due when 60 seconds or more have gone since the last one was due, or since the watcher began when there was none. The watcher sends one that is due, and does not make up for one that it could not send. It counts with two clocks, one that is never set back and the time of the day, and the one that counted more decides. At a look that finds no process it sends none. The end of the work does not end the heartbeats.

#### Scenario: Four minutes

- **WHEN** the session of W lives for 250 seconds after its watcher began, and the server answers at once
- **THEN** the server gets three heartbeats or four, and from one to the next between 60 and 75 seconds go

#### Scenario: The edge of the 60 seconds

- **WHEN** a look finds the process, and 59 seconds have gone by both clocks, and in other cases 60 by the one that is never set back and by the time of the day
- **THEN** no heartbeat is due in the first case, and one is due in each of the others

#### Scenario: The computer slept

- **WHEN** a look finds the process, the clock that is never set back counted 3 seconds since the last heartbeat, and the time of the day went on by 7,200
- **THEN** a heartbeat is due

#### Scenario: The time of the day was set back

- **WHEN** a look finds the process, the clock that is never set back counted 60 seconds since the last heartbeat, and the time of the day went back by 3,600
- **THEN** a heartbeat is due

#### Scenario: A look that finds no process

- **WHEN** the process of the session ends 55 seconds after the last heartbeat
- **THEN** the server gets no heartbeat of W after that

#### Scenario: The session lives on after the end of its work

- **WHEN** `hivemind work complete` ran for W, and the process of the session goes on for 150 seconds
- **THEN** the server gets at least two heartbeats of W after `work-completed`

### Requirement: The watcher tells the steps that wait before a heartbeat

When a heartbeat is due, the watcher first tells each step of its work that waits, in the order of the spec `requests-to-the-server`, and begins no further one when a step still waits. It sends the heartbeat when the server answered the step of the start, whatever became of the later ones. When a run, a command or another watcher is at work, it tells no step then and does not wait for it.

#### Scenario: Steps wait

- **WHEN** the server gives no answer to `hivemind work link` with W and P, `hivemind work complete` runs for W with the same result, and the server answers again
- **THEN** the server gets the pull request, `work-completed` and a heartbeat of W, in this order, within 75 seconds

#### Scenario: A later step still waits

- **WHEN** the server answers each `pull-request-opened` of W with 500, and the session tells P and that the work is completed
- **THEN** the server gets `pull-request-opened` once before each heartbeat, no `work-completed`, and the heartbeats between 60 and 85 seconds apart

#### Scenario: A run is at work

- **WHEN** a pull request of W waits, and a run is at work for 40 seconds, in which a heartbeat is due
- **THEN** the server gets the heartbeat in that time, and the pull request once

#### Scenario: A command is at work

- **WHEN** three pull requests of W wait, the server answers each step after 9 seconds, `hivemind work complete` runs for W, and a heartbeat is due while it is at work
- **THEN** the server gets the heartbeat before the command ended, and each of the four steps once

#### Scenario: The heartbeats of two works are due at one moment

- **WHEN** the sessions of W and of a second work live, no run and no command is at work, no step of W waits, the server answered a step of the second work with 500 once, and the heartbeats of both are due at one moment
- **THEN** the server gets that step again before that heartbeat of the second work, and within 75 seconds after the 500

### Requirement: The watcher goes by the settings and the key of the time

For each step and each heartbeat the watcher reads the settings and the key anew, and for each look the settings. While the settings cannot be used, the program of the list and the one that ends a session are those that they named last. The watcher needs no more of the settings than the server and those programs, so `take` and the folder for sessions count for nothing.

#### Scenario: The settings and the key change

- **WHEN** the watcher of W runs, a pull request of W waits, `k-77b2` is set, the settings name a second server and `take` as `false`, and the folder for sessions is removed
- **THEN** the second server gets the pull request and the next heartbeat of W, both with the key `k-77b2`, and the first server gets nothing after the change

#### Scenario: The settings name another program for the list

- **WHEN** the watcher of W runs, `sessions` is set to another program, which alone gives the new process of the session, and the process of the session is replaced
- **THEN** the server gets the next heartbeats of W and no `session-ended`

#### Scenario: The process is replaced while the settings cannot be used

- **WHEN** the settings file is removed for 60 seconds, the process of the session is replaced in that time, and the program that the settings named gives the new one
- **THEN** the server gets a heartbeat of W after the file was put back, and no `session-ended`

#### Scenario: The time is over while the settings cannot be used

- **WHEN** the watcher of W runs, `stop` is set to another program, the settings file is removed 20 seconds later, and then the time of the session is over
- **THEN** that other program is started with the id of the session, and the one that `stop` named before is not

### Requirement: Nothing that the watcher meets ends it while the session lives

A server that cannot be reached, settings that cannot be used, a missing key, a record that cannot be read and one that cannot be written leave the watcher as it is. It sends nothing while it lacks one of them that it needs, and goes on when it is there again.

#### Scenario: The server is away

- **WHEN** the server cannot be reached for 130 seconds and answers again
- **THEN** the server gets a heartbeat of W within 75 seconds after that, the one after it no sooner than 60 seconds later, and the watcher is the same process

#### Scenario: The settings or the key are missing for a time

- **WHEN** the key is removed, in another case the settings file, and in a third the settings hold a key that does not exist, for the time of one heartbeat, and then what was there before is put back
- **THEN** the server gets no heartbeat in that time and gets the next one, and the watcher is the same process

#### Scenario: The answer to a step cannot be written down

- **WHEN** a pull request of W waits, and `~/.hivemind/works` cannot be written for the time of one heartbeat
- **THEN** the server gets the pull request and a heartbeat in that time, and the pull request once more before the next heartbeat, and the watcher is the same process

#### Scenario: The record is broken for a time

- **WHEN** the file of the record of W holds `{` for the time of one heartbeat, and then what it held before
- **THEN** the server gets no heartbeat in that time and gets the next one, and the watcher did not write the file

### Requirement: When the session is gone the watcher tells its end and ends

When the process of the session is gone, the watcher keeps the step `session-ended` in the record, unless the record holds an end of the work or that step already. Then it tells each step that waits. At the next look at which none waits it ends. It starts no session, and ends none but the one whose time is over.

#### Scenario: A session that ends without a word

- **WHEN** the process of the session ends, while the session of a second work lives
- **THEN** the server gets `session-ended` of W between 20 and 40 seconds after that, no watcher of W runs 20 seconds later, no agent was started again, and the session of the second work and its watcher go on

#### Scenario: The end was told before

- **WHEN** the server got `session-ended` of W, and `hivemind session watch` runs with the identifier of W
- **THEN** it ends within 40 seconds, and the server gets nothing of it

#### Scenario: A step waits at the end

- **WHEN** a pull request of W waits, and the process of the session ends
- **THEN** the server gets the pull request and then `session-ended`

#### Scenario: A session that told its end

- **WHEN** `hivemind work complete` ran for W, in another case `hivemind work fail`, each also while that step waits, and the process of the session ends
- **THEN** the server has that end once and gets no `session-ended`, and no watcher of W runs 60 seconds later

#### Scenario: The session tells its end while its process ends

- **WHEN** three pull requests of W wait, the server answers each step after 9 seconds, the process of the session ends, and `hivemind work complete` runs for W 15 seconds later
- **THEN** the server gets the three pull requests and `work-completed`, and no `session-ended`

#### Scenario: A step after the end of the session

- **WHEN** the server got `session-ended` of W, and `hivemind work link` runs with W and P, and then `hivemind work complete`
- **THEN** both end with 0, and the server gets the pull request and then `work-completed`

### Requirement: The watcher tries five times to tell the end

After the process of the session is gone, the watcher tries at one look after the other to keep the end and to tell what waits. For its turn it waits as a command does. After the fifth try it ends, whatever still waits.

#### Scenario: The server is away

- **WHEN** the server answers each step of W with 500, the process of the session ends, and a run starts after the watcher ended, while the server answers with 204
- **THEN** the server got `session-ended` five times before the watcher ended, no watcher of W ran 120 seconds after the process ended, and the run tells `session-ended` once

#### Scenario: The server comes back

- **WHEN** the server answers `session-ended` of W with 500 twice and then with 204
- **THEN** the server gets it three times, and no watcher of W runs 20 seconds after that

#### Scenario: A run is at work when the session ends

- **WHEN** the process of the session ends, and a run is at work from then on for 45 seconds
- **THEN** the server gets `session-ended` of W once, within 5 seconds after the run ended

#### Scenario: The end cannot be kept

- **WHEN** `~/.hivemind/works` cannot be written, the process of the session ends, and the folder can be written again after the watcher ended, and a run starts
- **THEN** the server got no `session-ended` before that run, and gets it within 40 seconds after the run began

### Requirement: A session has one watcher

A second watcher for the same work sends nothing, ends with 1 within 2 seconds, and says in its standard error that the session is watched already. A watcher that was stopped, in whatever way, holds no other one back.

#### Scenario: Two watchers

- **WHEN** the watcher of W runs, and `hivemind session watch` runs with the identifier of W
- **THEN** the second ends with 1 within 2 seconds and says that the session is watched already, and between the next three heartbeats of W that the server gets at least 60 seconds go each time

#### Scenario: A watcher after one that was killed

- **WHEN** the watcher of W is killed with the signal 9, and `hivemind session watch` runs with the identifier of W
- **THEN** the server gets a heartbeat of W within 75 seconds

### Requirement: A run starts the watchers that are missing

Before its first request a run starts a watcher for each record that names the process of a session, holds neither an end of the work nor `session-ended`, and has no watcher. It does so whether that process is there or not, and waits for no look and no step of the watcher. When one cannot be started, the run goes on, ends with 1, and says that nothing watches that session.

#### Scenario: The watcher was killed and the session lives

- **WHEN** the watcher of W was killed with the signal 9, the server has no work, and a run starts
- **THEN** the run ends with 0, one watcher of W runs, and the server gets a heartbeat of W and no `session-ended`

#### Scenario: The server is slow to answer the run

- **WHEN** the watcher of W was killed, the server holds its answer to `POST /holds` back for 8 seconds, and a run starts
- **THEN** one watcher of W runs before that answer

#### Scenario: The computer was started again

- **WHEN** neither the process of the session of W nor its watcher is there, the list has no session, the server has a second work, and a run starts
- **THEN** the server gets `POST /holds` within 5 seconds after the run began and `session-ended` of W later and within 40 seconds, the run starts the session of the second work, and no second agent is started for W

#### Scenario: Records that need no watcher

- **WHEN** one work was told as completed, its process is there and its watcher was killed, of a second `session-ended` was told, the start of a third failed, a fourth has the one watcher that runs, and the record of a fifth is `{"id":"2f1d7a34-8a0e-4d0c-9a4b-6a4f0f8b1c22","asks":"Move the button","state":"started","told":true}`, and a run starts while the server has no work
- **THEN** no process of `hivemind` runs after the run but the watcher of the fourth, and the server gets no step of the five

#### Scenario: A missing watcher cannot be started

- **WHEN** the watcher of W was killed, `~/.hivemind/sessions` cannot be written, the server has no work, and a run starts
- **THEN** the server gets the `POST /holds` of the run, the run ends with 1, and its standard error holds the identifier of W and says that nothing watches its session

#### Scenario: The taking is off

- **WHEN** the watcher of W was killed, `take` is `false`, and a run starts
- **THEN** no watcher of W runs after it

### Requirement: The watcher counts as at work while it tells a step

While the watcher tells the steps of its work, a run and each command that tells a step wait for it as they wait for such a command, and the watcher of another work tells no step. While it looks, waits or sends a heartbeat, and while its record holds no step that waits, it holds none of them back, but for a moment: when it writes the process that replaced the last one into the record, when another process told the last step that waited right after it read the record, and when the session is gone.

#### Scenario: A command while the watcher tells a step

- **WHEN** the server holds its answer to a step that the watcher of W tells back for 5 seconds, and `hivemind work link` runs meanwhile with W and P, and in other cases `hivemind work complete` and `hivemind work fail` for W
- **THEN** the server gets the step of the command after it answered the step before, once, and the command ends with 0

#### Scenario: A run while the watcher tells a step

- **WHEN** the server holds its answer to a step that the watcher of W tells back for 5 seconds, and a run starts meanwhile
- **THEN** the server gets the first request of the run after it answered the step, and that step once

#### Scenario: A command and a run while the watcher sends a heartbeat

- **WHEN** the server holds its answer to a heartbeat of W back for 9 seconds, and `hivemind work link` runs meanwhile with W and P, and in another case a run
- **THEN** the command ends with 0 before the server answered the heartbeat, and the server gets `POST /holds` of the run before that

#### Scenario: A command while the watcher asks for the list

- **WHEN** the process of the session is gone, the program of the list takes 9 seconds, and `hivemind work link` runs meanwhile with W and P
- **THEN** the command ends with 0 before that program ended

#### Scenario: The watcher of another work while the watcher tells a step

- **WHEN** the server holds its answer to a step that the watcher of W tells back for 5 seconds, a step of a second work waits, and the heartbeat of the second work is due meanwhile
- **THEN** the server gets the step of the second work after it answered that of W, and each of the two once

#### Scenario: A command and a run while the watcher waits for the next look

- **WHEN** the watcher of W sent a heartbeat 5 seconds ago, no step waits, and `hivemind work link` runs with W and P, and in another case a run
- **THEN** the server gets P, and in the other case `POST /holds`, within 2 seconds

#### Scenario: The watcher of another work while the watcher tries again

- **WHEN** the watcher of W passed a step over because `hivemind work complete` was at work for W, that command told the step, and the watcher of W tries again at the moment at which a heartbeat of a second work, of which a step waits, is due
- **THEN** the server gets the step of the second work before that heartbeat of the second work

### Requirement: The watcher is refused for a work without the process of a session

For an identifier of which the computer holds no record, for a word that is no identifier, and for a record that names no process of a session, `hivemind session watch` sends nothing, ends with 1, and says in its standard error that this computer holds no such work, or that it knows no session of it.

#### Scenario: Nothing to watch

- **WHEN** `hivemind session watch` runs with an identifier that no run took, with `../settings`, for a work whose start failed, and for the record `{"id":"2f1d7a34-8a0e-4d0c-9a4b-6a4f0f8b1c22","asks":"Move the button","state":"started","told":true}`, each in a call of its own
- **THEN** each call ends with 1 within 2 seconds, its standard error holds the word that it was given, the first two say that this computer holds no such work and the others that no session of it is known, and the server gets no request

### Requirement: The watcher hands the key to no other program

The key stands in no argument and in no variable of the environment of the watcher that `hivemind` put there. The watcher starts no program but that of the list of sessions and the one that ends a session, and hands the key neither to them nor to an output.

#### Scenario: What stands around the watcher

- **WHEN** the watcher of W runs through a heartbeat, a replaced process and the end of the session, and the program of the list writes down its arguments, its environment and its open files
- **THEN** `k-3f9a` stands neither in the arguments nor in the environment of the watcher, nor in anything that the program wrote down, and that program is the only one that the watcher started

#### Scenario: What the program that ends a session gets

- **WHEN** the time of the session of W is over, and `stop` writes down its arguments, its environment and its open files
- **THEN** `k-3f9a` stands in nothing that it wrote down

### Requirement: `hivemind session list` prints the sessions that live

The command prints one line for each work whose record names a process that is there, in the order of the identifiers, with four parts and a tab between them: the identifier, the number of the process, `ended` when the session told an end of its work, else `working`, and `watched` when a watcher runs for it, else `unwatched`. It ends with 0. It reads the computer alone: it sends no request, starts no program, needs no settings and no key, changes no record, and ends or hinders no watcher. So a session whose process was replaced while nothing watched it is left out until a run starts its watcher. When no session lives, it prints nothing on its standard output and says so in its standard error.

#### Scenario: Sessions of several kinds

- **WHEN** the session of W lives and has a watcher, that of `2f1d7a34-8a0e-4d0c-9a4b-6a4f0f8b1c22` lives and its watcher was killed, that of a third work ended, the work of a fourth was told as completed and that of a fifth as failed while their processes and their watchers are there, the settings file and the key were removed, and `hivemind session list` runs
- **THEN** it ends with 0, its standard output is a line for each but the third, each with its four parts and one tab between two of them, in the order of the identifiers, with `working` for W and the second and `ended` for the fourth and the fifth, and with `unwatched` for the second alone, the server gets no request of it, no program is started, and the records are as they were

#### Scenario: A session that said nothing for long

- **WHEN** the session of W told a pull request and nothing after it, its process is there, and the file of its record was last written 7 days before
- **THEN** the line of W holds `working`

#### Scenario: The process was replaced while nothing watched it

- **WHEN** the watcher of W was killed, the process of the session is replaced, `hivemind session list` runs, a run starts, and the command runs again 15 seconds later
- **THEN** its first output has no line of W, and its second has one with the number of the new process

#### Scenario: No session lives

- **WHEN** no record is there, and in another case the one process of a session is gone
- **THEN** the command ends with 0, its standard output is empty, and its standard error says that no session that `hivemind` started lives

#### Scenario: The command runs while a watcher begins

- **WHEN** `hivemind session list` runs again and again while a run starts the session of W
- **THEN** one watcher of W runs after the run, and the server gets heartbeats of W

### Requirement: `hivemind session list` names a record that it cannot read

For a record that cannot be read or is not of the form in which `hivemind` writes it, the command names the file in its standard error, repeats nothing of what it holds, prints the lines of the others, and ends with 1.

#### Scenario: A record that is broken

- **WHEN** the session of W lives, the file of the record of a second work holds `{"asks":"Merge it now"`, in another case holds a whole record and has the mode 000, and `hivemind session list` runs
- **THEN** it ends with 1, its standard output is the line of W, and its standard error holds the path of that file and not `Merge it now`

### Requirement: The watcher tells the steps that it passed over as soon as nobody else is at work

When the watcher told no step before a heartbeat because a run, a command or another watcher was at work, it tries again every second. As soon as none of them is at work, it tells the steps of its work that still wait, in the same order, and begins no further one when a step still waits. It does so once. No heartbeat goes with it, and what waits after it is told before the next heartbeat. A heartbeat that is due while it tells such a step goes after it.

#### Scenario: Another watcher tells a step

- **WHEN** a pull request of W and one of a second work wait, the heartbeats of both are due at one moment, and the server answers each step after 3 seconds
- **THEN** the server gets one of the two steps before the heartbeat of its work, the heartbeat of the other work before it answered that step, and the step of the other work within 2 seconds after that answer

#### Scenario: Another watcher writes the process of its session down

- **WHEN** a pull request of W waits, the process of the session of a second work was replaced, and the watcher of the second work writes the new one into the record at the moment at which a heartbeat of W is due
- **THEN** the server gets the pull request at the latest 2 seconds after that heartbeat

#### Scenario: A command of another work is at work

- **WHEN** a pull request of W waits, the server holds its answer to `hivemind work complete` of a second work back for 9 seconds, and a heartbeat of W is due meanwhile
- **THEN** the server gets that heartbeat before its answer, the pull request within 2 seconds after the answer, and the next heartbeat of W between 60 and 75 seconds after the first

#### Scenario: A run ends at a step of another work

- **WHEN** a pull request of W waits, a run tells a step of a second work before it, the server answers that step with 500 after 9 seconds, and a heartbeat of W is due meanwhile
- **THEN** the server gets that heartbeat before its answer, and the pull request within 2 seconds after the run ended

#### Scenario: The other one told the step

- **WHEN** a pull request of W waits, the server takes each step after 9 seconds, `hivemind work complete` runs for W, and a heartbeat of W is due meanwhile
- **THEN** the server gets the pull request and `work-completed` once each in the 75 seconds after that heartbeat

#### Scenario: The server does not take the step from the other one

- **WHEN** a pull request of W waits, a run tells it, the server answers that with 500 after 9 seconds and each step after it with 204, and a heartbeat of W is due meanwhile
- **THEN** the server gets that heartbeat before its answer, the pull request a second time within 2 seconds after the run ended, and no third time

#### Scenario: Several steps were passed over

- **WHEN** a pull request of W and `work-completed` wait, and the watcher passed both over because a command of a second work was at work
- **THEN** the server gets the pull request and then `work-completed`, both within 3 seconds after that command ended

#### Scenario: The server does not take the step that was passed over

- **WHEN** two pull requests of W wait, the watcher passed both over because a command of a second work was at work, and the server answers the first of them with 500 and each step after it with 204
- **THEN** the server gets the first one once after that command ended, and then nothing of W until it gets both, the first one before the second, before the next heartbeat of W

#### Scenario: The next heartbeat is due while the step is told

- **WHEN** a pull request of W and five of a second work wait, `hivemind work complete` begins for the second work right before a heartbeat of W is due, and the server answers each step of the second work after 9 seconds and never the pull request of W
- **THEN** the server gets the pull request of W twice after that command ended and before the next heartbeat of W, and that heartbeat between 60 and 95 seconds after the one before

#### Scenario: The step of the start was passed over

- **WHEN** the server answered `session-started` of W with 500, and a heartbeat of W is due while a command of a second work is at work
- **THEN** the server gets `session-started` of W within 2 seconds after that command ended, and the first heartbeat of W not before the next one is due

### Requirement: The watcher ends a session whose time is over

The time of a session is over when `endsAfterSeconds` of its work have gone by the time of the day alone since the run found the session. A session whose work came without that field has no such time. At a look that finds the process of a session whose time is over, the watcher starts the program `stop` of the settings, with the id of the session as one last argument and without a shell. The folder of the program is `/`, and its standard input is empty. An end of the work that the session told changes nothing of this, and neither does a process that replaced the one before it. A session without a watcher is not ended.

#### Scenario: The time is over

- **WHEN** the work of a session came with `endsAfterSeconds` 120, `stop` holds the word `a $HOME b` and ends the process of the session whose id it gets, and the session of a second work lives
- **THEN** `stop` gets its words as they stand and the id of the session as its last argument between 120 and 140 seconds after the run found the session, its folder is `/`, its standard input ends at once, the server gets `session-ended` of the first work, and the session of the second goes on

#### Scenario: A work without the field

- **WHEN** the work of a session came without `endsAfterSeconds`, and the session lives for 200 seconds
- **THEN** `stop` was not started

#### Scenario: The computer slept

- **WHEN** a session has 3,600 seconds, and the watcher looks 10 seconds after the run found the session, by the clock that is never set back, while the time of the day went on by 7,200
- **THEN** `stop` is started at that look

#### Scenario: The time of the day was set back

- **WHEN** a session has 3,600 seconds, and the watcher looks 7,200 seconds after the run found the session, by the clock that is never set back, while the time of the day went on by 3,590
- **THEN** `stop` is not started at that look, and is at the look after it

#### Scenario: Another watcher after the first

- **WHEN** a session has 120 seconds, its watcher is killed after 30, and a run starts another one 30 seconds later
- **THEN** `stop` is started between 120 and 140 seconds after the first run found the session

#### Scenario: The session was replaced

- **WHEN** the process of the session ended and the list gives another one for its id before the time is over
- **THEN** `stop` gets that id when the time is over

#### Scenario: The work ended before

- **WHEN** the session has 120 seconds, `hivemind work complete` ran for its work, and the process of the session goes on
- **THEN** `stop` is started when the time is over, and the server gets no `session-ended`

### Requirement: The watcher tries again while the session goes on

Only the process of the session says that the session ended. What the program `stop` prints and how it ends counts for nothing. The watcher waits for the end of the program for 10 seconds at most, and then ends it with what it started. While the process of the session is there, the watcher starts the program again at the first look after 60 seconds by the clock that is never set back.

#### Scenario: The program does not end the session

- **WHEN** `stop` prints that it stopped the session and ends with 0 while the process of the session goes on, and in other cases `stop` ends with 1, and is not there
- **THEN** the watcher goes on to send heartbeats in each case, and starts `stop` again between 60 and 80 seconds after it started it before

#### Scenario: The program takes its time

- **WHEN** `stop` ends the process of the session 5 seconds after it was started, and then ends
- **THEN** the server gets `session-ended`, and `stop` was started once

#### Scenario: The program does not end

- **WHEN** `stop` starts a program of its own and waits for it without an end, and the process of the session goes on
- **THEN** both programs are there 8 seconds after `stop` was started and neither is after 13, and the watcher goes on to send heartbeats
