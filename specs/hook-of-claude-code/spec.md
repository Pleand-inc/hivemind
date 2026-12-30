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

## Requirements

### Requirement: `hivemind hook add` puts one hook into the settings of Claude Code

The command adds an entry without a matcher to each of the lists `SessionStart` and `SessionEnd` of `hooks`, with the hook of `hivemind` alone. The hook is the same in both. It names the full path at which the program was found when the command was given, and a link there as the link, so that an update that changes the link reaches the hook. The command makes the settings file, and its folder, when it is not there. It ends with 0, and prints the path of the file, that sessions which begin from then on take work and are told the works that they hold, that the server learns of each whether it works or waits, and that the works of a session which its person leaves at the prompt are let go of.

#### Scenario: No settings file

- **WHEN** `~/.claude` does not exist, and in another case holds no `settings.json`, and `hivemind hook add` runs
- **THEN** it ends with 0, F is `{"hooks":{"SessionStart":[{"hooks":[H]}],"SessionEnd":[{"hooks":[H]}]}}` with the hook of `hivemind` in the place of each H, and the standard output holds the path of F and says that sessions which begin from then on take work and are told the works that they hold, that the server learns of each whether it works or waits, and that the works of a session which its person leaves at the prompt are let go of

#### Scenario: The hook of an earlier version

- **WHEN** F has the hook of `hivemind` under `SessionStart` alone, between two entries of others, and `hivemind hook add` runs
- **THEN** F has the hook under `SessionStart` where it was, and one entry with it under `SessionEnd`

#### Scenario: Another folder of Claude Code

- **WHEN** `CLAUDE_CONFIG_DIR` is `/srv/claude`, and `hivemind hook add` runs
- **THEN** `/srv/claude/settings.json` has the hook, F does not exist, and the standard output holds `/srv/claude/settings.json`

#### Scenario: A program that was named without its path

- **WHEN** `hivemind hook add` runs as `./hivemind` in `/opt`, and in another case as `hivemind` with `/opt` in `PATH`
- **THEN** `command` of the hook is `/opt/hivemind` under both events

#### Scenario: A link to the program

- **WHEN** `/usr/local/bin/hivemind` is a link to `/opt/hivemind-1.2/hivemind`, and `hivemind hook add` runs with `/usr/local/bin` in `PATH`, and in another case as `/usr/local/bin/hivemind hook add`
- **THEN** `command` of the hook is `/usr/local/bin/hivemind` under both events

### Requirement: The settings of Claude Code hold the hook once

When hooks of `hivemind` are there already, `hivemind hook add` puts the new one in the place of the first under `SessionStart` and of the first under `SessionEnd`, and takes the others out, those under another event too. One in an entry with a `matcher` counts among the others, because the new hook has to run whatever brought the event. When no other place is left, the new hook gets an entry of its own at the end. A hook of `hivemind` is one whose `args` are `hook` and `run`, and whose `command` has a file name that begins with `hivemind` or is the path that the command would write.

#### Scenario: The command runs twice

- **WHEN** `hivemind hook add` runs two times
- **THEN** each ends with 0, and F has the bytes that the first one wrote

#### Scenario: The program was moved

- **WHEN** F has under each of the two events the hook with the command `/usr/old/hivemind` between two entries of others, and `/opt/hivemind hook add` runs
- **THEN** F has under each of them one hook of `hivemind`, with the command `/opt/hivemind`, between these two entries

#### Scenario: Another name and two hooks

- **WHEN** F has under each of the two events the hook with the command `/usr/old/hivemind-1.1`, an entry of others, and the hook once more with `/usr/old/hivemind`, and `/opt/hm`, a copy of the program, runs `hook add` two times
- **THEN** F has under each of them one hook of `hivemind`, with the command `/opt/hm`, before the entry of others, and none after `/opt/hm hook remove`

#### Scenario: The hook stands behind a matcher

- **WHEN** F has under each of the two events an entry with the matcher `clear`, which holds a command of others and the hook of `hivemind`, and `hivemind hook add` runs
- **THEN** under each of them that entry has its matcher and the command of others alone, and the hook of `hivemind` stands once, in an entry without a matcher at the end

#### Scenario: Hooks that only look like one

- **WHEN** F has under `SessionEnd` a hook with the command `/opt/other` and the `args` `hook` and `run`, and one with the command `/opt/hivemind` and the `args` `hook` and `show`, and `hivemind hook add` and then `hivemind hook remove` run
- **THEN** F has both of them after each of the two

#### Scenario: The hook stands under another event

- **WHEN** F has the hook of `hivemind` under `Stop`, and `hivemind hook add` runs
- **THEN** F has it once under `SessionStart` and once under `SessionEnd`, and nowhere else

### Requirement: What the settings of Claude Code held stays

`hivemind hook add` and `hivemind hook remove` keep every other key and value, every hook of others and their order. When the file changed after they read it and before they write it, they read it anew. They write the file with an indent of two spaces. They leave the mode of the file as it was, and a link in the place of the file stays a link.

#### Scenario: Hooks of others

- **WHEN** F holds `model`, two entries of `SessionStart` and one of `SessionEnd` with a matcher and with commands of others, a hook of `Stop` with a command that is also named `hivemind` and has other arguments, the number `12345678901234567890.10` and a key that no documentation names, and `hivemind hook add` and then `hivemind hook remove` run
- **THEN** after the first F differs from before, read as JSON, in one new entry at the end of `SessionStart` and one at the end of `SessionEnd` alone, with its keys in the order that they had, and after the second F holds what it held at first

#### Scenario: A link and a mode

- **WHEN** F is a link to `/srv/dotfiles/claude.json`, which has the mode 644, in another case 600 and in a third 640, the umask is 022, and `hivemind hook add` and then `hivemind hook remove` run
- **THEN** after each of the two F is still that link, and `/srv/dotfiles/claude.json` has its mode, and the hook after the first alone

#### Scenario: The indent

- **WHEN** F is `{"model":"opus"}` on one line, and `hivemind hook add` runs, and in another case F holds `"model":"opus","theme":"dark"` and the hook on one line, and `hivemind hook remove` runs
- **THEN** F is JSON with one key or value a line, and `  "model": "opus",` is a line of it

#### Scenario: The file changes meanwhile

- **WHEN** another program writes the key `theme` into F after the command read F and before it writes, once for `hivemind hook add` and once for `hivemind hook remove`
- **THEN** F holds `theme` after the command, and the hook after the first alone

### Requirement: Settings of Claude Code that cannot be read are left as they are

When the settings file is no object in JSON, when `hooks` in it is no object or `SessionStart` or `SessionEnd` no list, and when the file cannot be read or written, `hivemind hook add` and `hivemind hook remove` change nothing of it, end with 1, and name the file and what is wrong with it.

#### Scenario: A file of another form

- **WHEN** F is `[]`, `{"hooks":[]}`, `{"hooks":{"SessionStart":{}}}`, `{"hooks":{"SessionEnd":{}}}`, `{"model":"opus",}` or empty, each in a case of its own, and `hivemind hook add` runs, and in as many more cases `hivemind hook remove`
- **THEN** each ends with 1, its standard error holds the path of F and says that it is no object, that `hooks` is no object, that `SessionStart` or `SessionEnd` is no list, or that it is no JSON, and F has the bytes that it had

#### Scenario: A file that cannot be read or written

- **WHEN** `~/.claude` has the mode 500 and holds F with the hook of an older path, in another case F has the mode 000, and `hivemind hook add` runs, and in two more cases `hivemind hook remove`
- **THEN** each ends with 1, its standard error holds the path of F and the cause that the system gives, and F has the bytes that it had

### Requirement: `hivemind hook remove` takes the hook out

The command takes each hook of `hivemind` out of the settings file, and with it an entry, a list and an object `hooks` that hold nothing after that. It ends with 0, also when no hook was there.

#### Scenario: The hook stands alone

- **WHEN** F holds the hook of `hivemind` alone, in another case two of them, and in a third one with a command of somebody else in the same entry, and `hivemind hook remove` runs
- **THEN** it ends with 0, F is `{}` in the first two cases, and in the third holds that entry with the other command alone

#### Scenario: No hook is there

- **WHEN** F does not exist, and in another case holds `{"model":"opus"}`, and `hivemind hook remove` runs
- **THEN** it ends with 0, and F is as it was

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

### Requirement: The hook starts a companion for a session that a person opened

`hivemind hook run`, which Claude Code runs, starts a companion for the process that `CLAUDE_PID` names when `CLAUDE_CODE_SESSION_ATTENDED` is `1`, and also when it is `0` and that process has an argument `--sdk-url`. When the session has a companion already, it starts none. It ends with 0.

#### Scenario: A session at a terminal

- **WHEN** the hook runs with `CLAUDE_CODE_SESSION_ATTENDED=1`
- **THEN** it ends with 0, and the session has a companion

#### Scenario: A session through a bridge

- **WHEN** the hook runs with `CLAUDE_CODE_SESSION_ATTENDED=0` for a process with the arguments `--print --sdk-url https://bridge.example/s/1`, and in another case with `--sdk-url=https://bridge.example/s/1`
- **THEN** it ends with 0, and the session has a companion

#### Scenario: The event comes again

- **WHEN** the hook runs three times for the same process, two of them at the same moment
- **THEN** each ends with 0, and the session has one companion

#### Scenario: The companion was killed

- **WHEN** the companion of a session is killed with the signal 9, and the hook runs again for that session
- **THEN** the session has a companion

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

`hivemind hook run` waits for the companion to begin, for 2 seconds at most, for the answer to its one `GET /works`, for 5 seconds at most, and after that answer for the program of the terminal, as the spec `telling-a-terminal-the-work` says it, for 1 second at most. After `/clear` the 5 seconds begin with the following of the spec `following-a-cleared-session`, a `GET /works` after it has what is left of them, and the program of the terminal comes after the answer that gives the works. It waits for no round, no other request and no other program. So it ends before the 10 seconds are over after which Claude Code ends it and passes over what it printed.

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

#### Scenario: Each of the three waits is long

- **WHEN** the companion takes 5 seconds until it holds its lock, the server answers `GET /works` 4 seconds after the request arrived with one work as `yours`, `HANJI_HOLDER` names a program that never ends, and the hook runs with `CLAUDE_CODE_SESSION_ATTENDED=1`
- **THEN** the hook ends with 0 between 7 and 9 seconds after it began, and its output holds that work

#### Scenario: A following that does not come back

- **WHEN** a session was cleared, the server never answers a following, and the hook runs for the session after `/clear`
- **THEN** it ends with 0 between 4.9 and 7 seconds after it began, and the server gets no `GET /works`

#### Scenario: A following that is refused late

- **WHEN** a session was cleared, the server answers a following after 3 seconds with 500 and a `GET /works` never, and the hook runs for the session after `/clear`
- **THEN** the server gets both, and the hook ends with 0 between 4.9 and 7 seconds after it began

#### Scenario: Each wait after `/clear` is long

- **WHEN** a session was cleared, the companion takes 5 seconds until it holds its lock, the server answers a following after 3 seconds with 500 and the `GET /works` after it 1 second after that request arrived with one work as `yours`, in another case the following itself after 4 seconds with that work, `HANJI_HOLDER` names a program that never ends, and the hook runs for the session after `/clear`
- **THEN** the hook ends with 0 between 7 and 9 seconds after it began, and its output holds that work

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

### Requirement: `hivemind hook show` tells whether this computer asks for work

The command prints six lines, each with a name, a tab and what holds:

| Name | What follows |
| --- | --- |
| `hook` | The program that the hook under `SessionStart` names, or `none` |
| `leaving` | The program that the hook under `SessionEnd` names. `none` when there is no such hook, and when the one under `SessionStart` is there, a tab and that `hivemind hook add` puts it in |
| `companions` | The number of the companions of the person that run |
| `round` | The time in UTC at which the last round ended, in the form `2026-12-29T03:46:12Z`, a tab and what the round met, or `none` when there was no round |
| `signs` | What the requirement "`hivemind hook show` tells what became of the last sign" gives |
| `questions` | What the requirement "`hivemind hook show` tells whether the sessions of works tell their questions" gives |

It ends with 0. It reads the computer alone: it sends no request, starts no program, changes no file, and hinders no companion. When it cannot read the settings file of Claude Code, it prints the other four lines, names the file in its standard error, and ends with 1.

#### Scenario: A computer that asks

- **WHEN** the hook is there, two sessions have a companion, the last round got no work, and `hivemind hook show` runs while the settings and the key of `hivemind` are gone
- **THEN** it ends with 0, its standard output is six lines, which are `hook` and `leaving` with `/opt/hivemind`, `companions` with `2`, `round` with the time of that round in UTC in the form `2026-12-29T03:46:12Z` and a text that says that the server has no work, `signs` and `questions`, with one tab between two parts, the server gets no request of it, no program is started, each file is as it was, and both companions are still there 12 seconds later

#### Scenario: A computer without the hook

- **WHEN** neither `~/.claude` nor `~/.hivemind` exists, and `hivemind hook show` runs
- **THEN** it ends with 0, its standard output is the lines `hook` with `none`, `leaving` with `none` and nothing after it, `companions` with `0`, `round` with `none`, `signs` with `none` and `questions`, and neither folder exists after it

#### Scenario: The hook of an earlier version is there

- **WHEN** F has the hook of `hivemind` under `SessionStart` alone, and `hivemind hook show` runs
- **THEN** it ends with 0, and its first two lines are `hook` with `/opt/hivemind`, and `leaving` with `none`, a tab and a text that holds `hivemind hook add`

#### Scenario: Two programs, and an end without a start

- **WHEN** F has the hook with the command `/opt/hivemind` under `SessionStart` and with `/usr/old/hivemind` under `SessionEnd`, in another case the second alone, and `hivemind hook show` runs
- **THEN** the line `hook` holds `/opt/hivemind` in the first case and `none` in the other, and the line `leaving` holds `/usr/old/hivemind` in both

#### Scenario: Settings that cannot be read

- **WHEN** F is `[]`, one session has a companion, and `hivemind hook show` runs
- **THEN** it ends with 1, its standard output is the lines `companions` with `1`, `round`, `signs` and `questions`, and its standard error holds the path of F

### Requirement: `hivemind hook show` names what keeps the computer from taking work

What a round met is one line: the identifier of the work whose session it started, that the server has no work, that no file stands at the path of the program of the companion, that the round did not end yet, or what the line of a run says that ended with 1. When enough sessions are at work, it names `concurrent` and the identifier of each of them. For each step that the server did not take in the round, it names the work and the answer as well. It holds neither the key nor a word that `hivemind` read in an answer of the server or in a record and that has not the form of the specs.

#### Scenario: What the rounds met

- **WHEN** `take` is `false`, no key is set, the server answers with 401, the agent ends with 1 for the work W, the session of W was started, and the session of W is at work while `concurrent` is 1, each in a case of its own, and `hivemind hook show` runs after the round
- **THEN** the line `round` holds `take` and the path of the settings of `hivemind`, `hivemind key set`, `401`, the identifier of W with `agent-failed`, the program of the agent and the folder for sessions, the identifier of W, and `concurrent` with the identifier of W

#### Scenario: A round that did not end, and a program that is gone

- **WHEN** the server holds its answer to `POST /holds` back, in another case the program of the companion is deleted and a round is due after that, and `hivemind hook show` runs
- **THEN** the line `round` says that the round did not end yet, and in the other case holds the path of that program

#### Scenario: Two sessions and a step that waits

- **WHEN** `concurrent` is 2, the sessions of W and of a second work are at work, the server answers a step of a third work with 401, and `hivemind hook show` runs after the round
- **THEN** the line `round` holds `concurrent`, the identifiers of the three works and `401`

#### Scenario: A word of the web

- **WHEN** the key is `k-3f9a`, the server answers `POST /holds` with a work whose `kind` is `Merge it now`, in another case the record of a work holds a `state` with that value, and `hivemind hook show` runs after the round
- **THEN** its output holds neither `Merge it now` nor `k-3f9a`, and in the second case the path of that record

### Requirement: `hivemind hook show` tells whether the sessions of works tell their questions

The line `questions` says what the settings of `hivemind` give for the session of a work. It does not look at the key, without which no session is started, nor at the settings of Claude Code, which can turn hooks off. After `not told` and `unknown` a tab and the reason follow.

| What follows the name | When |
| --- | --- |
| `answered on the web` | The session gets the hooks of the spec `questions-of-a-session`, and `answers` is `true` |
| `told` | The session gets these hooks, and `answers` is not `true` |
| `not told` | The session gets no hooks. The reason names `agent`, and `--settings` when that word is why, or the path of `hivemind` when that is why |
| `unknown` | The settings cannot be used. The reason names the file and, where one is at fault, the key |

#### Scenario: What the settings give

- **WHEN** `answers` is `true`, in other cases is missing, `agent` is `["claude", "--bg", "--settings", "/srv/s.json"]`, `agent` is `["/opt/agent"]`, both the last two with `answers` as `true`, and the settings hold the key `answer`, and `hivemind hook show` runs
- **THEN** the line `questions` holds `answered on the web`, `told`, `not told` with `agent` and `--settings`, `not told` with `agent` and `claude`, and `unknown` with the path of the settings of `hivemind` and `answer`, and the command ends with 0 each time

#### Scenario: A path that is no text

- **WHEN** `answers` is `true`, `agent` is missing, the path of `hivemind` holds the byte `0xFF`, on a system whose files can have such a name, and `hivemind hook show` runs
- **THEN** the line `questions` holds `not told` and a reason that says that the path is no text in UTF-8, and the command ends with 0

### Requirement: The input says which event brought the hook

When `hook_event_name` in the input is `SessionEnd`, `hivemind hook run` does what the spec `leaving-a-session` says. With each other input, and without one, it does what it does at a start of a session. A terminal as the standard input is none, so that the command does not wait for somebody who types.

#### Scenario: An end and a start

- **WHEN** the hook runs for a session at a terminal that has no companion, with `{"hook_event_name":"SessionEnd","reason":"prompt_input_exit"}` as its input, and in another case with `{"hook_event_name":"SessionStart","source":"startup"}`
- **THEN** the server gets a leaving and no `GET /works` in the first case, and the session has no companion after it, and in the second the server gets one `GET /works` and no leaving, and the session has a companion

#### Scenario: An input that names no event

- **WHEN** the standard input of the hook is closed, in other cases is empty, is `[]`, is no JSON, is `{"reason":"prompt_input_exit"}`, is `{"hook_event_name":7}`, is `{"hook_event_name":"Stop","reason":"prompt_input_exit"}`, and is a terminal at which nobody types, and the hook runs for a session at a terminal
- **THEN** each ends with 0 within 3 seconds, the session has a companion, and the server gets one `GET /works` and no leaving

### Requirement: `hivemind hook show` tells what became of the last sign

The line `signs` tells whether the server learns how the sessions are that a person attends, as the spec `telling-whether-a-session-works` has it. It is one line for all sessions of the computer, about the last sign of any of them.

| What follows the name | When |
| --- | --- |
| `off` | The settings of `hivemind` say `"signs": false` |
| `none` | No companion kept yet what became of a sign |
| The time in UTC, in the form `2026-12-29T03:46:12Z`, a tab and what the sign met | Else, also when the settings cannot be read |

What a sign met is that the server took it, the status that the server answered, that no answer came, or what kept the companion from sending one: the settings, the key, or the list of the sessions, each with the text that a run gives of it. It holds no id of a session, not the key, and no word of an answer or of the list.

#### Scenario: What the signs met

- **WHEN** the server took the last sign, in other cases answered it with 404 and the body `{"error":"unknown path"}`, closed the connection, no key was set at the last look, the settings held a key that does not exist at the last look and still do, the program of the list ended with 1, and it named another process alone, with `"name":"Move the button"`, and `hivemind hook show` runs
- **THEN** the line `signs` holds the time of that sign or of that look, a tab and one text, which says that the server took the sign, holds `404`, says that no answer came, holds `hivemind key set`, holds the path of the settings of `hivemind` and the name of what does not exist there, says that the program of the list failed, and says that the list does not name the session, and none holds `unknown path`, `Move the button`, the key of the computer or the id of the session

#### Scenario: Two sessions

- **WHEN** the server took a sign of one session, and answers a later one of a second session with 500, and `hivemind hook show` runs
- **THEN** its output has one line `signs`, with the time of the second sign and `500`

#### Scenario: The signs are off

- **WHEN** a sign was taken, the person then sets `signs` to `false`, and `hivemind hook show` runs
- **THEN** the line `signs` holds `off` alone
