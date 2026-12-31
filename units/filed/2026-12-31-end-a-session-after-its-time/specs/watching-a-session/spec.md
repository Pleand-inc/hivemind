## ADDED Requirements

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

## MODIFIED Requirements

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

### Requirement: The watcher hands the key to no other program

The key stands in no argument and in no variable of the environment of the watcher that `hivemind` put there. The watcher starts no program but that of the list of sessions and the one that ends a session, and hands the key neither to them nor to an output.

#### Scenario: What stands around the watcher

- **WHEN** the watcher of W runs through a heartbeat, a replaced process and the end of the session, and the program of the list writes down its arguments, its environment and its open files
- **THEN** `k-3f9a` stands neither in the arguments nor in the environment of the watcher, nor in anything that the program wrote down, and that program is the only one that the watcher started

#### Scenario: What the program that ends a session gets

- **WHEN** the time of the session of W is over, and `stop` writes down its arguments, its environment and its open files
- **THEN** `k-3f9a` stands in nothing that it wrote down
