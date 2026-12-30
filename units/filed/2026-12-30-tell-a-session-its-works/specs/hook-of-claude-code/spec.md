# hook-of-claude-code

## Purpose

States how a person has the sessions of Claude Code on a computer take work and be told the works that they hold: the commands that put the hook of `hivemind` into the settings of Claude Code and take it out, what the hook does when a session begins, and what `hivemind hook show` tells. What the hook tells a session of its works is in the spec `telling-a-session-its-works`.

A hook is a command that Claude Code runs at an event of a session. Its settings file is the file `settings.json` in the folder that `CLAUDE_CONFIG_DIR` names, and without that variable in `~/.claude`. The event `SessionStart` comes when a session begins, when it is resumed, when it is branched off another one, and after `/clear` and a compaction. A companion and a round are those of the spec `asking-while-a-session-is-open`.

Claude Code gives a hook the variable `CLAUDE_PID` with the number of the process of the session, and `CLAUDE_CODE_SESSION_ATTENDED` with `1` for a session at a terminal and with `0` for others. A session with which a person talks through a bridge, such as an app on another device, gets `0` too, and its process has the argument `--sdk-url`.

What a hook prints to its standard output as an object in JSON is read by Claude Code when the hook ends with 0. It shows the text in the field `systemMessage` to the person, and gives the one in `additionalContext` to the session. Of a hook that ends with another status it shows the standard error to the person.

In the scenarios `/opt/hivemind` is the program, `CLAUDE_CONFIG_DIR` is not set, F is the settings file of Claude Code `~/.claude/settings.json`, the hook of `hivemind` is the object

```json
{ "type": "command", "command": "/opt/hivemind", "args": ["hook", "run"], "timeout": 10 }
```

the settings of `hivemind` are complete and turn the taking on, a key is set, the server is one that the test starts, has no work and answers `GET /works` with three empty lists, `CLAUDE_CODE_SESSION_ID` is the id of a session that no record names, and the process of a session is one of the test that goes on, unless a scenario says otherwise.

## MODIFIED Requirements

### Requirement: `hivemind hook add` puts one hook into the settings of Claude Code

The command adds an entry without a matcher to the list `SessionStart` of `hooks`, with the hook of `hivemind` alone. The hook names the full path at which the program was found when the command was given, and a link there as the link, so that an update that changes the link reaches the hook. The command makes the settings file, and its folder, when it is not there. It ends with 0, and prints the path of the file and that sessions which begin from then on take work and are told the works that they hold.

#### Scenario: No settings file

- **WHEN** `~/.claude` does not exist, and in another case holds no `settings.json`, and `hivemind hook add` runs
- **THEN** it ends with 0, F is `{"hooks":{"SessionStart":[{"hooks":[H]}]}}` with the hook of `hivemind` in the place of H, and the standard output holds the path of F and says that sessions which begin from then on take work and are told the works that they hold

#### Scenario: Another folder of Claude Code

- **WHEN** `CLAUDE_CONFIG_DIR` is `/srv/claude`, and `hivemind hook add` runs
- **THEN** `/srv/claude/settings.json` has the hook, F does not exist, and the standard output holds `/srv/claude/settings.json`

#### Scenario: A program that was named without its path

- **WHEN** `hivemind hook add` runs as `./hivemind` in `/opt`, and in another case as `hivemind` with `/opt` in `PATH`
- **THEN** `command` of the hook is `/opt/hivemind`

#### Scenario: A link to the program

- **WHEN** `/usr/local/bin/hivemind` is a link to `/opt/hivemind-1.2/hivemind`, and `hivemind hook add` runs with `/usr/local/bin` in `PATH`, and in another case as `/usr/local/bin/hivemind hook add`
- **THEN** `command` of the hook is `/usr/local/bin/hivemind`

### Requirement: `hivemind hook remove` ends the companions

Each companion of the person ends at its next look and begins no further round, also when the settings file held no hook or could not be read or written. A companion that a hook is starting at that moment ends too, and begins no round. The open sessions, the sessions of works and their watchers go on. A session for which Claude Code runs the hook after that gets a companion as before.

#### Scenario: Two sessions are open

- **WHEN** two sessions have a companion, a round started the session of a work, and `hivemind hook remove` runs, in another case while F holds no hook, in a third while F is `[]`, and in a fourth while F and its folder cannot be written
- **THEN** both companions are gone within 12 seconds, the server gets no `POST /holds` after that, the processes of the three sessions go on, and the server gets heartbeats of the work

#### Scenario: A round waits for its turn

- **WHEN** `hivemind work complete` waits 8 seconds for its answer, a session is opened and gets a companion, whose first round waits for that command, and `hivemind hook remove` runs meanwhile
- **THEN** the companion ends when the command has ended, the server gets no request of it, and the process of the session goes on

#### Scenario: A hook is starting a companion

- **WHEN** the hook runs for a session, and `hivemind hook remove` runs after the hook started the companion and before the companion looked for its lock
- **THEN** the hook ends with 0, no companion runs after it, the server gets no request but the `GET /works` of the hook, and the process of the session goes on

#### Scenario: The hook is put in again

- **WHEN** `hivemind hook remove` and then `hivemind hook add` ran, and the hook runs for a new session, and in another case for one whose companion ended by the first command
- **THEN** that session has a companion, which is still there 30 seconds later

### Requirement: Other sessions get no companion

When `CLAUDE_CODE_SESSION_ATTENDED` is `0` and the process has no argument `--sdk-url`, and when `CLAUDE_CODE_REMOTE` is `true`, `hivemind hook run` starts nothing and ends with 0. It prints nothing either, but for what the spec `telling-a-session-its-works` has it tell a session that `hivemind` started.

#### Scenario: A headless run and a session in the background

- **WHEN** the hook runs with `CLAUDE_CODE_SESSION_ATTENDED=0` for a process with the arguments `-p` and `Say what --sdk-url does`, and in another case for one without arguments
- **THEN** it ends with 0 without an output, and no process of `hivemind` runs after it

#### Scenario: A cloud session

- **WHEN** the hook runs with `CLAUDE_CODE_REMOTE=true` and `CLAUDE_CODE_SESSION_ATTENDED=1`, and in another case with `0` for a process with the argument `--sdk-url`
- **THEN** it ends with 0 without an output, and no process of `hivemind` runs after it

#### Scenario: The session of a work

- **WHEN** the hook runs with `CLAUDE_CODE_SESSION_ATTENDED=0` for a session that the record of a work names
- **THEN** it ends with 0, and no process of `hivemind` runs after it

### Requirement: The hook does not hold the session back

`hivemind hook run` waits for the companion to begin, for 2 seconds at most, and for the answer to its one `GET /works`, for 5 seconds at most. It waits for no round, no other request and no other program. So it ends before the 10 seconds are over after which Claude Code ends it and passes over what it printed.

#### Scenario: A server that does not answer

- **WHEN** the server takes each connection and never answers, and the hook runs with pipes as its outputs
- **THEN** it ends with 0 between 4.9 and 7 seconds after it began, and the readers of both pipes see their end while the companion runs

#### Scenario: A work that waits already

- **WHEN** the server has a work, the agent takes 8 seconds to end, and the hook runs
- **THEN** it ends with 0 before the agent ends

#### Scenario: The computer is not ready

- **WHEN** no settings of `hivemind` are there, and in another case `take` is `false`, and the hook runs
- **THEN** it ends with 0, its standard error is empty, and its standard output holds no `systemMessage`

#### Scenario: Both waits are long

- **WHEN** the companion takes 5 seconds until it holds its lock, the server never answers, and the hook runs with `CLAUDE_CODE_SESSION_ATTENDED=1`
- **THEN** the hook ends with 0 within 9 seconds

### Requirement: A hook that cannot do its work says so

When `CLAUDE_PID` names no process that is there, and when `CLAUDE_CODE_SESSION_ATTENDED` is neither `0` nor `1`, `hivemind hook run` cannot know whether a person opened the session. It then starts nothing, sends no request, prints nothing to its standard output, ends with 1, and says in one line of its standard error that this session takes no work and is not told its works, and why.

When the companion did not begin, the hook goes on and tells the session its works. It ends with 0, its standard error is empty, and one line in the field `systemMessage` of what it prints says that this session takes no work and why. A companion that did not begin within the 2 seconds is ended, so that the line is true. Claude Code shows either line to the person and goes on with the session.

#### Scenario: A variable that is missing

- **WHEN** the hook runs without `CLAUDE_CODE_SESSION_ATTENDED`, with `CLAUDE_CODE_SESSION_ATTENDED=yes`, without `CLAUDE_PID`, with `CLAUDE_PID=x`, or with the number of no process in it, each in a case of its own
- **THEN** each ends with 1, its standard output is empty, its standard error is one line that holds the name of that variable and says that this session takes no work and is not told its works, no process of `hivemind` runs after it, and the server gets no request

#### Scenario: The companion cannot begin

- **WHEN** `~/.hivemind` is a file, and the hook runs with `CLAUDE_CODE_SESSION_ATTENDED=1`
- **THEN** it ends with 0, its standard error is empty, `systemMessage` of its output is one line that holds the path `~/.hivemind` in full and says that this session takes no work, and `additionalContext` says that the works were not read

#### Scenario: The companion is slow to begin

- **WHEN** the companion takes 5 seconds until it holds its lock, and the hook runs with `CLAUDE_CODE_SESSION_ATTENDED=1`
- **THEN** the hook ends with 0 between 2 and 3 seconds after it began, `systemMessage` of its output is one line that says that this session takes no work, `additionalContext` says which works the session holds, and no process of `hivemind` runs after it

#### Scenario: The companion begins

- **WHEN** the hook runs with `CLAUDE_CODE_SESSION_ATTENDED=1`, and the companion begins
- **THEN** the output of the hook holds no `systemMessage`
