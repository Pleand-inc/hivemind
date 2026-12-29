# hook-of-claude-code

## Purpose

States how a person has the sessions of Claude Code on a computer take work, be told the works that they hold, and have these let go of when their person leaves them: the commands that put the hook of `hivemind` into the settings of Claude Code and take it out, what the hook does when a session begins, and what `hivemind hook show` tells. What the hook tells a session of its works is in the spec `telling-a-session-its-works`, what it tells the person when the works could not be read is in the spec `telling-a-person-what-to-mend`, and what it does when a session ends is in the spec `leaving-a-session`. Where a requirement of this spec says that the hook runs and names no event, it runs at a start of a session.

A hook is a command that Claude Code runs at an event of a session. Its settings file is the file `settings.json` in the folder that `CLAUDE_CONFIG_DIR` names, and without that variable in `~/.claude`. The event `SessionStart` comes when a session begins, when it is resumed, when it is branched off another one, and after `/clear` and a compaction. The event `SessionEnd` comes when a session ends, and before the start that `/clear` brings. Claude Code writes the input of a hook to its standard input, an object in JSON whose field `hook_event_name` names the event. A companion and a round are those of the spec `asking-while-a-session-is-open`.

Claude Code gives a hook the variable `CLAUDE_PID` with the number of the process of the session, and `CLAUDE_CODE_SESSION_ATTENDED` with `1` for a session at a terminal and with `0` for others. A session with which a person talks through a bridge, such as an app on another device, gets `0` too, and its process has the argument `--sdk-url`.

What a hook prints to its standard output as an object in JSON is read by Claude Code when the hook ends with 0. It shows the text in the field `systemMessage` to the person, and gives the one in `additionalContext` to the session. Of a hook that ends with another status it shows the standard error to the person.

In the scenarios `/opt/hivemind` is the program, `CLAUDE_CONFIG_DIR` is not set, F is the settings file of Claude Code `~/.claude/settings.json`, the hook of `hivemind` is the object

```json
{ "type": "command", "command": "/opt/hivemind", "args": ["hook", "run"], "timeout": 10 }
```

the settings of `hivemind` are complete and turn the taking on, a key is set, the server is one that the test starts, has no work and answers `GET /works` with three empty lists, `CLAUDE_CODE_SESSION_ID` is the id of a session that no record names, and the process of a session is one of the test that goes on, unless a scenario says otherwise.

## MODIFIED Requirements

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
- **THEN** it ends with 0, its standard error is empty, and its standard output does not say that this session takes no work

#### Scenario: Both waits are long

- **WHEN** the companion takes 5 seconds until it holds its lock, the server never answers, and the hook runs with `CLAUDE_CODE_SESSION_ATTENDED=1`
- **THEN** the hook ends with 0 within 9 seconds

### Requirement: A hook that cannot do its work says so

When `CLAUDE_PID` names no process that is there, and when `CLAUDE_CODE_SESSION_ATTENDED` is neither `0` nor `1`, `hivemind hook run` cannot know whether a person opened the session. It then starts nothing, sends no request, prints nothing to its standard output, ends with 1, and says in one line of its standard error that this session takes no work and is not told its works, and why.

When the companion did not begin, the hook goes on and tells the session its works. It ends with 0, its standard error is empty, and the first line in the field `systemMessage` of what it prints says that this session takes no work and why. A second line stands under it only when the spec `telling-a-person-what-to-mend` gives one. A companion that did not begin within the 2 seconds is ended, so that the line is true. Claude Code shows either line to the person and goes on with the session.

#### Scenario: A variable that is missing

- **WHEN** the hook runs without `CLAUDE_CODE_SESSION_ATTENDED`, with `CLAUDE_CODE_SESSION_ATTENDED=yes`, without `CLAUDE_PID`, with `CLAUDE_PID=x`, or with the number of no process in it, each in a case of its own
- **THEN** each ends with 1, its standard output is empty, its standard error is one line that holds the name of that variable and says that this session takes no work and is not told its works, no process of `hivemind` runs after it, and the server gets no request

#### Scenario: The companion cannot begin

- **WHEN** `~/.hivemind` is a file, and the hook runs with `CLAUDE_CODE_SESSION_ATTENDED=1`
- **THEN** it ends with 0, its standard error is empty, `systemMessage` of its output is two lines, of which the first holds the path `~/.hivemind` in full and says that this session takes no work, and the second is the notice of the spec `telling-a-person-what-to-mend` on a folder of the records that cannot be read, and `additionalContext` says that the works were not read

#### Scenario: The companion is slow to begin

- **WHEN** the companion takes 5 seconds until it holds its lock, and the hook runs with `CLAUDE_CODE_SESSION_ATTENDED=1`
- **THEN** the hook ends with 0 between 2 and 3 seconds after it began, `systemMessage` of its output is one line that says that this session takes no work, `additionalContext` says which works the session holds, and no process of `hivemind` runs after it

#### Scenario: The companion begins

- **WHEN** the hook runs with `CLAUDE_CODE_SESSION_ATTENDED=1`, and the companion begins
- **THEN** the output of the hook holds no `systemMessage`
