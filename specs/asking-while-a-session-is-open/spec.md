# asking-while-a-session-is-open

## Purpose

States how a computer takes work while a person has a session of Claude Code open: the companion of that session, the rounds in which the companions ask the server, the pause between two rounds, and how many sessions they start.

An open session is one that a person opened and whose process is there. Its companion is the process `hivemind session accompany <number>`, where `<number>` is that of the process of the session. The hook of the spec `hook-of-claude-code` starts it, and a person has no need to. A round is what a companion does in the place of one run of `hivemind work take`. A run and a record are those of the spec `taking-work`, the requests, the steps and the header `Retry-After` those of `requests-to-the-server`, the agent and the session of a work those of `sessions-of-a-work`, the watcher that of `watching-a-session`, the commands of a session those of `steps-of-a-session`, and the settings and the key those of `settings-of-a-computer`. What a companion tells the server of its own session is in the spec `telling-whether-a-session-works`.

In the scenarios the settings are complete, turn the taking on and the signs of that spec off, a key is set, no round was before, the server and the agent are ones that the test starts, the server has no work, takes each step and each heartbeat and gives no header `Retry-After`, the agent ends with 0 and leaves a session behind that goes on, the process of an open session is one of the test that goes on, one session is open and has a companion, and W is the work `0b7c1f0e-5d0a-4c39-9a55-2f6f1c0a7e11`, which the server gives with a hold of 300 seconds, unless a scenario says otherwise.

## Requirements

### Requirement: A companion lives as long as the process of its session

A companion looks when it begins, and then every 10 seconds, whether the process of its session is there, as the watcher of the spec `watching-a-session` knows a process. At the first look that does not find it the companion ends, and with the signs on it first tells the end of the session, as the spec `telling-whether-a-session-works` says. That takes 20 seconds at most. When a note of the end of that process is there, as the spec `leaving-a-session` has it, the companion looks once more 10 seconds after that, does what that spec says, and ends then. It begins no round without a look that found the process right before, and it finishes the round that it is in.

#### Scenario: The session ends

- **WHEN** the process of the session ends, in another case is killed with the signal 9, and in a third ends and its parent does not collect it
- **THEN** the companion is gone within 12 seconds, and the server gets no request after that

#### Scenario: The session ends right before a round

- **WHEN** the pause is over 5 seconds after a look, and the process of the session ends in these 5 seconds
- **THEN** the companion ends at its next look, and the server gets no request

#### Scenario: The session ends while a round waits for its turn

- **WHEN** `hivemind work complete` of W waits for an answer that the server holds back for 8 seconds, a round that is due waits for the end of that command, and the process of the session ends meanwhile
- **THEN** the companion ends, and the server gets no request of it

#### Scenario: Another process has the number

- **WHEN** at a look another process has the number of the process of the session
- **THEN** the companion ends, and the other process goes on

#### Scenario: A session that is paused

- **WHEN** the process of the session gets SIGSTOP for 30 seconds
- **THEN** the companion is still there

#### Scenario: The session ends in the middle of a round

- **WHEN** the agent takes 5 seconds to end for W, and the process of the open session ends in the first of them
- **THEN** the server gets `session-started` of W, the companion is gone within 12 seconds after that, the session of W goes on, and its watcher sends heartbeats

#### Scenario: The session ends while the signs are on

- **WHEN** `signs` is `true`, a sign of the session was taken, the process of the session ends, and the program of the list runs on, in another case names no session and the server does not answer the sign of the end
- **THEN** the companion is gone within 34 seconds, the server gets the sign of the end in the second case alone, and it gets no `POST /holds` after the end of the process

#### Scenario: The session ends with a note of its end

- **WHEN** the taking is on, a note of the end of the process is there, the process of the session ends, the process that started it goes on, and the pause between two rounds is over 9 seconds after that end
- **THEN** the server gets the leaving of the session not before 10 seconds after the end of the process, the companion is gone within 22 seconds after that end, and the server gets no `POST /holds` after it

### Requirement: A computer without an open session asks for nothing

When no session is open, no process of `hivemind` asks for a work, also while sessions of works and their watchers live. The server keeps what was handed over until somebody opens a session or runs `hivemind work take`.

#### Scenario: The last session was closed

- **WHEN** two sessions are open, both are closed, and the server then has W, while the session of an earlier work, which told its end, lives with its watcher, and a session is opened 90 seconds later
- **THEN** the server gets no `POST /holds` in these 90 seconds, and then the agent is started for W

### Requirement: The companion outlives the hook and holds nothing of it

The companion leads a session of the operating system of its own, without a terminal. Its folder is `/`, its standard input, output and error lead nowhere, it has the environment of the hook, and it holds no open file of the hook. In a pause its one other open file is its own lock.

#### Scenario: What the companion has

- **WHEN** a hook with the variable `EMPTY` with an empty value, `MARK` with `7` and the writing end of a pipe open under the number 200 started the companion and ended, and the companion, its folder, its terminal, its open files and its variables are read in a pause
- **THEN** it leads a session of the operating system, its folder is `/`, it has no terminal, its standard input, output and error are `/dev/null`, its one other open file is its lock, and it has the variables of the hook

### Requirement: A session has one companion

A second companion for the same process sends nothing, ends with 1 within 2 seconds, and says in its standard error that the session has a companion already. A companion that was stopped, in whatever way, holds no other one back.

#### Scenario: Two companions at once

- **WHEN** `hivemind session accompany` runs for a process that has a companion
- **THEN** it ends with 1 within 2 seconds, its standard error says that the session has a companion already, and the server gets no request of it

#### Scenario: A companion after one that was killed

- **WHEN** the companion is killed with the signal 9, and another one is started for the same process
- **THEN** the second one goes on

### Requirement: A companion is refused for a process that is not there

For the number of no process `hivemind session accompany` sends nothing, ends with 1, and says in its standard error that no such process is there. For a word that is no number it ends with 2.

#### Scenario: A process that is not there

- **WHEN** `hivemind session accompany` runs with the number of no process, and in another case with `x`
- **THEN** it ends with 1 in the first case and says that no such process is there, ends with 2 in the second, and the server gets no request

### Requirement: The companions take work round after round

While a session is open, one of the companions begins a round when the pause after the last one is over, and at once when there was none. A round tells each step that waits, then asks for one work, and starts a session for it.

#### Scenario: A work is handed over while a session is open

- **WHEN** a session is opened, two rounds got no work, and the server then has W
- **THEN** the first `POST /holds` arrived within 3 seconds after the companion began, the agent is started once, for W, and the server gets `session-started` of W

#### Scenario: Two works wait

- **WHEN** `concurrent` is 2, and the server has W and a second work
- **THEN** the agent is started once for each of them, and the server gets one `POST /holds` for each start

#### Scenario: Steps wait

- **WHEN** the server did not take the steps `pull-request-opened` and `work-completed` of W and `work-failed` of a second work, whose sessions and watchers are gone, takes steps again, and has a third work
- **THEN** the next round tells these three steps, then asks for a work, and starts the session of the third

### Requirement: What holds for a run holds for a round

Each rule of the specs `requests-to-the-server`, `taking-work`, `sessions-of-a-work`, `watching-a-session`, `steps-of-a-session` and `settings-of-a-computer` on a run holds for a round, other than the rules on how a run ends, on what it prints and on the open files that it was started with, and other than what this spec says of a round.

#### Scenario: The taking is off

- **WHEN** `take` is `false`, and in another case is not in the settings, while a step of W waits and the server has a second work
- **THEN** the server gets no request, and no agent is started

#### Scenario: The server gives a work twice

- **WHEN** `concurrent` is 2, and the server gives W in one round and again in the next
- **THEN** the agent is started once, and the server gets `session-started` of W twice

#### Scenario: The companion was killed while the agent started

- **WHEN** the companion is killed with the signal 9 after the agent was started for W and before the agent ended, and the session gets another companion
- **THEN** the server gets `start-failed` with `outcome-unknown` of W before the next `POST /holds`, and no second agent is started for W

#### Scenario: The computer was started again

- **WHEN** neither the process of the session of W nor its watcher is there, and a session is opened
- **THEN** the server gets `session-ended` of W within 60 seconds

#### Scenario: The requests of a round

- **WHEN** the server answers `POST /holds` of a round with a redirect to a second server, in another case has a certificate that the system does not trust, and in a third the hook had the variable `ALL_PROXY` with the address of the second server
- **THEN** the second server gets no request, the server without a trusted certificate gets no key, and in the third case the server itself gets the request

#### Scenario: The start in a round

- **WHEN** the server gives W with a hold of 29 seconds, in another case the agent runs for 40 seconds, and in a third `hivemind work complete` of another work waits for an answer that the server holds back for 5 seconds when a round is due
- **THEN** the server gets `start-failed` with `hold-too-short` of W and no agent is started, in the second case the agent is ended after 30 seconds and the server gets `start-failed` with `outcome-unknown`, and in the third the round sends its first request after the command ended

#### Scenario: What the agent gets

- **WHEN** the hook had the variable `MARK` with the value `7` and the umask 027, and a round starts the agent for W
- **THEN** the agent gets the text of the start for W as its last argument, the folder for sessions as its working folder, `MARK` with `7`, the umask 027, no variable and no argument with the key, and no open file but its standard input, output and error

### Requirement: The companions of a computer ask one at a time

The companions of one person do not divide the works or the time among them. No two rounds go on at once, and the pause after a round holds for each companion.

#### Scenario: Two sessions open at the same moment

- **WHEN** two sessions are opened at the same moment
- **THEN** the server gets one `POST /holds` in the first 28 seconds, and one more between 30 and 43 seconds after its answer to the first

#### Scenario: Two rounds are due while a command tells a step

- **WHEN** `hivemind work complete` of W waits for an answer that the server holds back for 8 seconds, and two sessions are opened meanwhile
- **THEN** the server gets one `POST /holds` after the command ended, and the next one between 30 and 43 seconds after its answer to the first

#### Scenario: The session of the one that asked is closed

- **WHEN** two sessions are open, the first `POST /holds` was answered, and the session whose companion sent it is closed
- **THEN** the next `POST /holds` arrives between 30 and 43 seconds after that answer

#### Scenario: The companion is killed while it asks

- **WHEN** two sessions are open, the server holds its answer to `POST /holds` back, and the companion that asked is killed with the signal 9
- **THEN** the next `POST /holds` arrives between 30 and 43 seconds after that request

#### Scenario: Two persons at once

- **WHEN** a second companion runs with another `HOME`, whose folder holds settings and a key of its own
- **THEN** both ask for work, each with its own key

### Requirement: The next round comes 30 seconds after the last

The pause begins at the end of a round and lasts 30 seconds, unless the round failed or the server named another one. A companion sees at its next look that the pause is over, so the round begins up to 10 seconds after that. The pause is counted by the time of the day. A time of the day that lies before the end of the last round ends the pause.

#### Scenario: A server that says nothing of the pause

- **WHEN** the server answers `{"work":null}`
- **THEN** the next `POST /holds` arrives between 30 and 43 seconds after that answer

#### Scenario: A round that lasts

- **WHEN** `concurrent` is 2, and a round starts the session of W with an agent that takes 8 seconds to end
- **THEN** the next `POST /holds` arrives between 30 and 43 seconds after the answer to `session-started` of W

#### Scenario: The computer slept

- **WHEN** the time of the day is 3,600 seconds later at a look than at the look before
- **THEN** a round begins at that look, and one round for the whole time

#### Scenario: The time of the day was set back

- **WHEN** a round ended, and the time of the day is then set 3,600 seconds back
- **THEN** a round begins at the next look

### Requirement: The pause grows while rounds fail

A round failed when the server did not answer a step with 200 to 299, 404 or 409, when `POST /holds` got no answer that gives a work or none, when the record of a work could not be written, or when the start of a session failed. After one failed round the pause lasts 60 seconds, after the second in a row 120, after the third 240, and after each further one 300. After a round that did not fail it lasts 30 seconds again. A round that sent no request did not fail.

#### Scenario: Six rounds fail

- **WHEN** six rounds in a row failed, and the seventh did not
- **THEN** the pauses after them last 60, 120, 240, 300, 300, 300 and 30 seconds

#### Scenario: What counts as failed

- **WHEN** a round gets 500 for a step, no answer to a step within 10 seconds, no connection for `POST /holds`, no answer to it within 10 seconds, 401 for it, a body that is no JSON, a work whose record cannot be written, a work with a hold of 29 seconds, or an agent that does not exist, that ends with 1 or that is ended after 30 seconds, each in a case of its own
- **THEN** the next request of a round arrives between 60 and 73 seconds after the end of that round

#### Scenario: What does not count as failed

- **WHEN** a round gets 404 for a step and then no work, in another case 409, in a third gets a work that was started before, and in a fourth finds no key, which is set 5 seconds later
- **THEN** the next request of a round arrives between 30 and 43 seconds after the end of that round

### Requirement: The server does not shorten the pause after a start that failed

After a round in which the start of a session failed, or the record of a work could not be written, the pause is the longer of two: that of the requirement "The pause grows while rounds fail", and that of `Retry-After`. The server does not know how the computer is, and each such round costs a work.

#### Scenario: The agent fails and the server wants to be asked soon

- **WHEN** the server gives each answer the header `Retry-After: 1`, and the agent ends with 1 for each work, and in another case the record of no work can be written
- **THEN** the pauses after the first two rounds last 60 and 120 seconds

#### Scenario: The agent fails and the server wants to be asked late

- **WHEN** the agent ends with 1, and the server answers that step with `Retry-After: 600`
- **THEN** the pause lasts 600 seconds

### Requirement: The pause outlives the companion

The end of the last round, its pause and the number of the rounds that failed in a row are on the disk, and a companion that begins later goes on with them. A round writes there before its first request. When it cannot, it sends none. When it cannot write there at its end, what it wrote before its first request holds.

#### Scenario: Every session is closed and one is opened

- **WHEN** three rounds in a row failed, the session is closed, and another one is opened 20 seconds after the third round
- **THEN** the first request of the new companion arrives between 240 and 253 seconds after the end of the third round, and when that round fails too, the pause after it lasts 300 seconds

#### Scenario: A server that wants to be asked late

- **WHEN** the server answers `{"work":null}` with `Retry-After: 600`, the session is closed, and three others are opened one after the other
- **THEN** the server gets no request in the 600 seconds after that answer

#### Scenario: A round that was cut off

- **WHEN** the server holds its answer to `POST /holds` back, the companion is killed with the signal 9 meanwhile, and another session is opened at once
- **THEN** the next `POST /holds` arrives between 30 and 43 seconds after that request

#### Scenario: Nothing can be written

- **WHEN** `~/.hivemind` cannot be written while two sessions have a companion, and can be written again 40 seconds later
- **THEN** the server gets no request before that, and one `POST /holds` within 12 seconds after it

#### Scenario: The end of a round cannot be written

- **WHEN** the file on the last round can no longer be written while a round waits for its agent, which then ends with 1, and can be written again after 60 seconds
- **THEN** the companion is still there, the server gets no `POST /holds` in these 60 seconds, and one within 12 seconds after them

#### Scenario: What is on the disk is broken

- **WHEN** the file on the last round holds `{`, and a session is opened
- **THEN** a round begins within 3 seconds, and the next one between 30 and 43 seconds after it

### Requirement: The companions ask for no work while enough sessions are at work

While as many sessions are at work as `concurrent` says, or more, a round tells each step that waits and asks for no work. A session that a run started counts as one that a round started. A run asks for a work however many sessions are at work.

#### Scenario: One session is at work

- **WHEN** the settings hold no `concurrent`, a round started the session of W, and the server has a second work
- **THEN** the server gets no `POST /holds` in the next 90 seconds, and after `hivemind work complete` with W, in another case after `hivemind work fail`, the agent is started for the second work within 43 seconds

#### Scenario: Two of three works

- **WHEN** `concurrent` is 2, and the server has three works
- **THEN** the agent is started for two of them, and the server gets no third `POST /holds` until one of the two sessions told an end

#### Scenario: A step waits while enough sessions are at work

- **WHEN** the session of W is at work, the server did not take `work-completed` of a second work, whose session and watcher are gone, and takes steps again
- **THEN** the next round tells `work-completed` of the second work, and the server gets no `POST /holds`

#### Scenario: More sessions than the number

- **WHEN** `concurrent` is 2, the sessions of W and of a second work are at work, the person sets `concurrent` to 1, and one of the two tells its end 60 seconds later, while the server has a third work
- **THEN** the server gets no `POST /holds` until the other one told its end too

#### Scenario: A session of a run

- **WHEN** `hivemind work take` started the session of W, the server has a second work, a session is opened, and then `hivemind work take` runs
- **THEN** the companion asks for no work, and the run starts the session of the second work

### Requirement: A session is at work until its end is in the record

A session is at work when the record of its work names its process and holds neither an end of the work nor `session-ended`. How long it has been silent counts for nothing. A start that failed gives no session that counts.

#### Scenario: A session ends without a word

- **WHEN** the session of W is at work, the server has a second work, and the process of the session of W ends
- **THEN** the agent is started for the second work within 90 seconds after that, and the server got `session-ended` of W before

#### Scenario: A session that said nothing for long

- **WHEN** the session of W told nothing after its start, its process is there, and the file of its record was last written 7 days before
- **THEN** the companion asks for no work

#### Scenario: An end that the server did not take

- **WHEN** the server answers `work-completed` of W with 500 and then takes steps again, and has a second work
- **THEN** the agent is started for the second work

#### Scenario: A start that failed

- **WHEN** the start of W failed with `agent-not-started`, `agent-failed`, `hold-too-short` or `outcome-unknown`, each in a case of its own, and the server has a second work
- **THEN** the agent is started for the second work

### Requirement: A round goes by what the computer holds at that time

Each round reads the settings, the key and the records anew. A change of them holds from the next round on, for each companion, and no session is opened again for it.

#### Scenario: The taking is turned off and on

- **WHEN** a session is open, a step of W waits, the person sets `take` to `false`, and after 60 seconds to `true` again
- **THEN** the server gets no request of a round that began while `take` was `false`, and within 43 seconds after that the step of W and then `POST /holds`

#### Scenario: Another key, server, agent and folder

- **WHEN** two sessions made rounds, the settings get another `server`, `agent`, `sessions` and `folder`, `hivemind key set` gets `k-77b2`, the new server has W, and the session whose companion asked last is closed
- **THEN** the new server gets the requests of the next round with `k-77b2`, that agent is started for W in that folder, its process is found with the new list, and the old server gets no request of that round

#### Scenario: Another number, and a record of a run

- **WHEN** two sessions made rounds, `hivemind work take` started the session of W, the server has a second work, and the person sets `concurrent` to 2 after 60 seconds
- **THEN** the server gets no `POST /holds` of a companion in these 60 seconds, and then the agent is started for the second work

### Requirement: Nothing that a round meets ends the companion

Whatever a round meets, the companion goes on until its session ends. A fault that was put right is gone with the next round.

#### Scenario: A fault of the computer

- **WHEN** a session is opened while there is no settings file, the settings hold a key that does not exist, the folder for sessions does not exist, no key is set, or the record of an earlier work holds `{`, each in a case of its own, and the fault is put right after two rounds while the server has W
- **THEN** the server gets no request before that, and then the agent is started for W

#### Scenario: A fault of the server

- **WHEN** the server cannot be reached, answers `POST /holds` with 500, with 401 or with a body that is no JSON, each in a case of its own, and then has W
- **THEN** the companion is still there, and the agent is started for W

#### Scenario: A start that failed

- **WHEN** the agent ends with 1 for W, in another case does not exist, and in a third runs for 40 seconds, and then the server has a second work and the agent ends with 0 for it
- **THEN** the server gets `start-failed` of W and `session-started` of the second work

#### Scenario: What cannot be written or started

- **WHEN** `~/.hivemind/works` cannot be written while the server has W, in another case `~/.hivemind/sessions` cannot be written while an earlier work lacks its watcher, and the fault is put right after two rounds
- **THEN** the companion is still there, and a later round starts the agent for W, and in the other case the watcher

### Requirement: The session of a work asks for no work

A companion whose process is one that a record names as the process of the session of a work sends nothing and ends. That holds whatever Claude Code said of the session, and also after the work ended. A start whose end is not known leaves no process in the record, so a session that it left behind is not known as one of a work. While a record, or the folder of the records, cannot be read, a round cannot know whether its session is one of a work: it sends no request, what is kept of it names the file, and the companion goes on.

#### Scenario: An agent that opens its session at a terminal

- **WHEN** the session that the agent leaves behind for W gets a companion as a session that a person opened does, W is told as completed, a step of an earlier work waits, whose session and watcher are gone, the session that the person opened is closed, and the server has a second work
- **THEN** the companion of the session of W is gone within 43 seconds, and the server gets no request of it

#### Scenario: Its record cannot be read for a time

- **WHEN** the record of W holds `{`, the session of W gets a companion, the server has a second work, and after two rounds the record is put right
- **THEN** the companion is there after the two rounds, what is kept of the last round names the file of that record, and after the record was put right the companion is gone within 43 seconds, and the server got no request of it

#### Scenario: Its record can be read again while a round begins

- **WHEN** the record of W holds `{`, `hivemind work complete` of a second work waits for an answer that the server holds back for 8 seconds, the session of W gets a companion whose round waits for the end of that command, and the record is put right meanwhile
- **THEN** the companion is gone within 12 seconds, and the server got no request of it

### Requirement: A round takes no work while the program is gone

A session tells its steps with the program that started it. While no file stands at the path from which the companion was started, a round sends no request.

#### Scenario: The program was deleted and is there again

- **WHEN** the program of the companion is deleted, the server has W, and after 60 seconds the program stands at that path again
- **THEN** the server gets no request of a round that began while the program was gone, and after that the agent is started for W

### Requirement: A companion keeps the program that it began with

When another version of `hivemind` is put at the path of the program, a companion goes on with the one that it began with until its session ends. A session that is opened after that gets the new one.

#### Scenario: An update while a session is open

- **WHEN** another file is put at the path of the program while a session is open, and a second session is opened
- **THEN** the companion of the first is the process that it was and still runs, and that of the second runs the new file

### Requirement: Runs and commands go on beside the companions

In a pause a companion holds back no run and no command, and a run changes nothing of the pause. A companion that meets a run at work when a round is due sends nothing, and tries again at its next look.

#### Scenario: A person takes a work in a pause

- **WHEN** `concurrent` is 2, a round got no work, the server then has W, and `hivemind work take` runs
- **THEN** the run starts the session of W and ends with 0 within 5 seconds, and the next request of a round arrives between 30 and 43 seconds after the end of the last round

#### Scenario: A session tells a step in a pause

- **WHEN** a round started the session of W, and `hivemind work show`, `hivemind work link` with an address of a pull request, `hivemind session list` and `hivemind work complete` run for W one after the other, and for another work `hivemind work fail`
- **THEN** each command ends with 0 within 5 seconds, and the server has the three steps

#### Scenario: A run is at work when a round is due

- **WHEN** `concurrent` is 2, a run waits 5 seconds for its agent, and a session is opened meanwhile
- **THEN** the server gets no request of the companion before the run ended, and the first one within 12 seconds after its end

### Requirement: In a round the outputs of the agent lead nowhere

What the agent and what it leaves behind write to their standard output and standard error stands in no file, and writing to them ends no process. What is kept of a round whose agent failed names the program of the agent and the folder in which it was started, so that a person can start it there and read what it prints.

#### Scenario: An agent that fails

- **WHEN** the agent prints `session 7c1f` to its standard output and `no login at /srv/ada` to its standard error and ends with 1
- **THEN** neither text stands in a file of `~/.hivemind` or in what `hivemind hook show` prints, which holds the program of the agent and the folder for sessions

#### Scenario: What the agent left behind writes later

- **WHEN** the agent starts a process that writes `still here` to its standard output and to its standard error after 3 seconds and then waits, and ends with 0
- **THEN** that process still runs 5 seconds later, and `still here` stands in no file of `~/.hivemind` and of the folder for sessions

### Requirement: The companions ask for no work while the computer is busy

A computer is busy when its load of the last minute, divided by the number of its processors, is as high as `load` of the settings says, or higher. The load is the one that the operating system gives. While the computer is busy, a round tells each step that waits and asks for no work, and what is kept of it names the load of a processor and the value of `load`. A round does not fail because the computer is busy. A run asks for a work however busy the computer is.

#### Scenario: The edge of the load

- **WHEN** `load` is 3, the computer has 10 processors, the server has W, and the load of the last minute is 29.9 when a round begins, and in other cases 30 and 90
- **THEN** the agent is started for W in the first case, and in the others the server gets no `POST /holds` of that round, and what is kept of it names 3.0 and 9.0 as the load of a processor, and 3 as `load`

#### Scenario: The load that the operating system gives

- **WHEN** Linux gives the loads 0.10, 90.00 and 95.00 for the last minute, the last five and the last fifteen, and in another case macOS is asked for its load
- **THEN** the load is 0.10 in the first case, and in the other it lies between the loads of the last minute that `sysctl` gives right before and right after

#### Scenario: The computer gets free

- **WHEN** the computer was busy in three rounds, the server has W, and the load is below the limit when the pause after the third is over
- **THEN** the pause after each of the three lasts 30 seconds, and the next round starts the agent for W

#### Scenario: Steps wait while the computer is busy

- **WHEN** the computer is busy, and the server did not take a pull request and `work-completed` of W and `work-failed` of a second work, whose sessions and watchers are gone, and takes steps again
- **THEN** the next round tells the three steps, and the server gets no `POST /holds`

#### Scenario: The server is away while the computer is busy

- **WHEN** the computer is busy, a step of W waits, and the server answers it with 500 in two rounds
- **THEN** the pauses after them last 60 and 120 seconds

#### Scenario: A person takes a work on a busy computer

- **WHEN** the computer is busy, the server has W, and `hivemind work take` runs
- **THEN** the run starts the session of W and ends with 0

#### Scenario: The operating system gives no load

- **WHEN** the load of the last minute cannot be read when a round begins, and the server has W
- **THEN** the agent is started for W
