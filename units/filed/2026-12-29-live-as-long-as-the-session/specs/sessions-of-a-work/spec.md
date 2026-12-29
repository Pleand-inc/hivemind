# Spec Delta

## Purpose

States how `hivemind` starts the agent for a work, how it finds the session that the agent started, what the agent is told and what it is not given, and how its session reads what the work asks with `hivemind work show`.

The agent is the program with its first arguments that the settings name as `agent`, which is `claude --bg` unless they name another. It is a program that starts a session, prints the id of that session, lets it go on by itself, and ends. The text of the start is the one argument that `hivemind` adds. The list of sessions is what the program prints that the settings name as `sessions`, which is `claude agents --json` unless they name another. The work, its identifier and what it asks are those of the spec `requests-to-the-server`, a run and a record those of `taking-work`, and the settings and the key those of `settings-of-a-computer`.

In the scenarios the agent is a program of the test that writes down what it gets, prints the id `7c5dcf5d` and leaves a session behind whose process goes on, the list of sessions gives that id with the number of that process, the folder for sessions is `/srv/projects`, the key is `k-3f9a`, and W is the work `0b7c1f0e-5d0a-4c39-9a55-2f6f1c0a7e11`, which asks `Move the button to the left`, unless a scenario says otherwise.

## ADDED Requirements

### Requirement: The list of sessions gives the process of the session

The list is an array in JSON. An entry with the text `id` and the number `pid` says that the session with that id has the process with that number. The session of the agent is the one entry whose `id` stands on the standard output of the agent as a word of its own, with no letter, digit, `-` or `_` right before or after it. An entry that lacks `id` or `pid`, or whose `pid` is the number of no process that is there, is passed over, and so is each other field.

#### Scenario: What Claude Code prints

- **WHEN** the agent prints `Starting background service…`, `backgrounded · 7c5dcf5d`, `  claude attach 7c5dcf5d    open in this terminal` and `0a1b2c3d-1 0a1b2c3d_2 0a1b2c3d3 0a1b2c3dx 1-0a1b2c3d 2_0a1b2c3d 30a1b2c3d x0a1b2c3d` on four lines of its standard output and `0a1b2c3d` on its standard error, and the list holds an entry with the `id` `open` and no `pid`, an entry with `"pid"` and `"kind":"interactive"` and no `id`, one with the `id` `7c5dcf5` and a `pid`, one with the `id` `0a1b2c3d` and a `pid`, and one with the `id` `7c5dcf5d`, the number of the process of the session as `pid`, and `"state":"working"`
- **THEN** the record of W holds that id and that number, and the server gets `session-started`

#### Scenario: Two sessions stand in the output

- **WHEN** the agent prints `7c5dcf5d after 0a1b2c3d`, and the list gives each of the two ids with a process
- **THEN** the server gets `start-failed` with `outcome-unknown` of W

#### Scenario: A number without a process

- **WHEN** the list gives for the id of the session a number under which no process runs, and in another case that of a process that ended and that its parent did not collect
- **THEN** the server gets `start-failed` with `outcome-unknown` of W

### Requirement: The list is asked until the 30 seconds of the start are over

After the agent ended with 0, a run asks for the list again and again until it finds the session or 30 seconds have gone since the start of the agent. A list that does not come whole and in its form before then is one that does not have the session. When the run finds no session, the start failed with `outcome-unknown`, the run says in its standard error that no session was found in the list, and names the program of the list.

#### Scenario: The process comes later

- **WHEN** the list has the session without a `pid` for 5 seconds after the agent ended, and then with it
- **THEN** the server gets `session-started` of W within 10 seconds after the agent ended

#### Scenario: The list has no session

- **WHEN** the program of the list does not exist, ends with 1, prints `{`, prints `{"id":"7c5dcf5d"}`, prints `[]`, or runs for 60 seconds, each in a run of its own
- **THEN** each run ends with 1 between 30 and 35 seconds after the agent was started, the server gets `start-failed` with `outcome-unknown`, the standard error says that no session was found in the list and names that program, and no process of it is left

### Requirement: The program of the list gets no more than the agent

The program is started without a shell, in the folder `/`, with an empty standard input and the environment of the run, also when the watcher of the spec `watching-a-session` starts it. It is given neither the key nor the text of the start nor what a work asks.

#### Scenario: What the program of the list gets

- **WHEN** a run that was started in `/srv/projects` starts the session of W, in another case the watcher of W asks for the list, and the program of the list writes down its arguments, its folder, its environment, its open files and what it reads from its standard input
- **THEN** each time its arguments are those of `sessions`, its folder is `/`, its environment is that of the run, its standard input ends at once, it has no open file but its standard input, output and error, and neither `k-3f9a` nor `Move the button to the left` stands in any of them

## MODIFIED Requirements

### Requirement: The agent gets no open file that the run was started with

A run closes each open file that it was started with but its standard input, output and error, before it sends its first request. So neither the agent nor what the agent leaves behind holds a file of the program that started the run. When the run was started without a standard error, what the agent writes goes into no file of `hivemind`.

#### Scenario: A run that was started with an open file

- **WHEN** a run is started with a file open for reading under the number 9 and the writing end of a pipe under the number 200, the server holds its answer to `POST /holds` back until the reader of the pipe saw its end, and the agent writes down its open files
- **THEN** the reader of the pipe sees its end while the run waits for that answer, and the agent has no open file but its standard input, output and error

#### Scenario: A run without a standard error

- **WHEN** a run is started with its standard error closed, and the agent prints `session 7c5dcf5d` to its standard output and `no login` to its standard error and ends with 0
- **THEN** the run ends with 0, and neither text stands in a file of `~/.hivemind`, but the id in the record of W

### Requirement: The end of the agent and the list say whether its session was started

When the agent ended with 0 and the process of its session was found, both within 30 seconds after the start of the agent, its session was started. A run waits for the end of the agent and not for the end of its outputs. The standard error of the agent is the standard error of the run itself, so what the agent leaves behind can write to it after the run ended. What the agent wrote to its standard output until its end, the run writes to its own standard error. What is written there later goes nowhere and harms nobody who writes it. How much the agent writes counts for nothing.

#### Scenario: An agent that writes much

- **WHEN** the agent writes 4 MiB to its standard output, then the id of its session, and ends with 0 at once
- **THEN** the server gets `session-started` of W

#### Scenario: What the agent left behind writes later

- **WHEN** the standard error of the run is a file, and the agent starts a process that writes `still here` to its standard error and `and here` to its standard output 5 seconds after the run ended, and ends with 0
- **THEN** the file holds `still here` and not `and here`, that process was ended by no signal, and `and here` stands in no file of `~/.hivemind`

#### Scenario: The agent leaves a session behind

- **WHEN** the agent prints `session 7c5dcf5d`, starts a process that keeps its outputs open for 60 seconds, and ends with 0
- **THEN** the run tells `session-started` within 5 seconds, that process still runs after the run ended, and `session 7c5dcf5d` stands in the standard error of the run and not in its standard output

## RENAMED Requirements

- FROM: `### Requirement: The end of the agent says whether its session was started`
- TO: `### Requirement: The end of the agent and the list say whether its session was started`
