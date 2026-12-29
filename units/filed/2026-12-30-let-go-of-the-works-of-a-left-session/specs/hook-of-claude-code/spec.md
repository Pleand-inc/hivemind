# hook-of-claude-code

## Purpose

States how a person has the sessions of Claude Code on a computer take work, be told the works that they hold, and have these let go of when their person leaves them: the commands that put the hook of `hivemind` into the settings of Claude Code and take it out, what the hook does when a session begins, and what `hivemind hook show` tells. What the hook tells a session of its works is in the spec `telling-a-session-its-works`, and what it does when a session ends is in the spec `leaving-a-session`. Where a requirement of this spec says that the hook runs and names no event, it runs at a start of a session.

A hook is a command that Claude Code runs at an event of a session. Its settings file is the file `settings.json` in the folder that `CLAUDE_CONFIG_DIR` names, and without that variable in `~/.claude`. The event `SessionStart` comes when a session begins, when it is resumed, when it is branched off another one, and after `/clear` and a compaction. The event `SessionEnd` comes when a session ends, and before the start that `/clear` brings. Claude Code writes the input of a hook to its standard input, an object in JSON whose field `hook_event_name` names the event. A companion and a round are those of the spec `asking-while-a-session-is-open`.

Claude Code gives a hook the variable `CLAUDE_PID` with the number of the process of the session, and `CLAUDE_CODE_SESSION_ATTENDED` with `1` for a session at a terminal and with `0` for others. A session with which a person talks through a bridge, such as an app on another device, gets `0` too, and its process has the argument `--sdk-url`.

What a hook prints to its standard output as an object in JSON is read by Claude Code when the hook ends with 0. It shows the text in the field `systemMessage` to the person, and gives the one in `additionalContext` to the session. Of a hook that ends with another status it shows the standard error to the person.

In the scenarios `/opt/hivemind` is the program, `CLAUDE_CONFIG_DIR` is not set, F is the settings file of Claude Code `~/.claude/settings.json`, the hook of `hivemind` is the object

```json
{ "type": "command", "command": "/opt/hivemind", "args": ["hook", "run"], "timeout": 10 }
```

the settings of `hivemind` are complete and turn the taking on, a key is set, the server is one that the test starts, has no work and answers `GET /works` with three empty lists, `CLAUDE_CODE_SESSION_ID` is the id of a session that no record names, and the process of a session is one of the test that goes on, unless a scenario says otherwise.

## ADDED Requirements

### Requirement: The input says which event brought the hook

When `hook_event_name` in the input is `SessionEnd`, `hivemind hook run` does what the spec `leaving-a-session` says. With each other input, and without one, it does what it does at a start of a session. A terminal as the standard input is none, so that the command does not wait for somebody who types.

#### Scenario: An end and a start

- **WHEN** the hook runs for a session at a terminal that has no companion, with `{"hook_event_name":"SessionEnd","reason":"prompt_input_exit"}` as its input, and in another case with `{"hook_event_name":"SessionStart","source":"startup"}`
- **THEN** the server gets a leaving and no `GET /works` in the first case, and the session has no companion after it, and in the second the server gets one `GET /works` and no leaving, and the session has a companion

#### Scenario: An input that names no event

- **WHEN** the standard input of the hook is closed, in other cases is empty, is `[]`, is no JSON, is `{"reason":"prompt_input_exit"}`, is `{"hook_event_name":7}`, is `{"hook_event_name":"Stop","reason":"prompt_input_exit"}`, and is a terminal at which nobody types, and the hook runs for a session at a terminal
- **THEN** each ends with 0 within 3 seconds, the session has a companion, and the server gets one `GET /works` and no leaving

## MODIFIED Requirements

### Requirement: `hivemind hook add` puts one hook into the settings of Claude Code

The command adds an entry without a matcher to each of the lists `SessionStart` and `SessionEnd` of `hooks`, with the hook of `hivemind` alone. The hook is the same in both. It names the full path at which the program was found when the command was given, and a link there as the link, so that an update that changes the link reaches the hook. The command makes the settings file, and its folder, when it is not there. It ends with 0, and prints the path of the file, that sessions which begin from then on take work and are told the works that they hold, and that the works of a session which its person leaves at the prompt are let go of.

#### Scenario: No settings file

- **WHEN** `~/.claude` does not exist, and in another case holds no `settings.json`, and `hivemind hook add` runs
- **THEN** it ends with 0, F is `{"hooks":{"SessionStart":[{"hooks":[H]}],"SessionEnd":[{"hooks":[H]}]}}` with the hook of `hivemind` in the place of each H, and the standard output holds the path of F and says that sessions which begin from then on take work and are told the works that they hold, and that the works of a session which its person leaves at the prompt are let go of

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

### Requirement: `hivemind hook show` tells whether this computer asks for work

The command prints five lines, each with a name, a tab and what holds:

| Name | What follows |
| --- | --- |
| `hook` | The program that the hook under `SessionStart` names, or `none` |
| `leaving` | The program that the hook under `SessionEnd` names. `none` when there is no such hook, and when the one under `SessionStart` is there, a tab and that `hivemind hook add` puts it in |
| `companions` | The number of the companions of the person that run |
| `round` | The time in UTC at which the last round ended, in the form `2026-12-29T03:46:12Z`, a tab and what the round met, or `none` when there was no round |
| `questions` | What the requirement "`hivemind hook show` tells whether the sessions of works tell their questions" gives |

It ends with 0. It reads the computer alone: it sends no request, starts no program, changes no file, and hinders no companion. When it cannot read the settings file of Claude Code, it prints the other three lines, names the file in its standard error, and ends with 1.

#### Scenario: A computer that asks

- **WHEN** the hook is there, two sessions have a companion, the last round got no work, and `hivemind hook show` runs while the settings and the key of `hivemind` are gone
- **THEN** it ends with 0, its standard output is five lines, which are `hook` and `leaving` with `/opt/hivemind`, `companions` with `2`, `round` with the time of that round in UTC in the form `2026-12-29T03:46:12Z` and a text that says that the server has no work, and `questions`, with one tab between two parts, the server gets no request of it, no program is started, each file is as it was, and both companions are still there 12 seconds later

#### Scenario: A computer without the hook

- **WHEN** neither `~/.claude` nor `~/.hivemind` exists, and `hivemind hook show` runs
- **THEN** it ends with 0, its standard output is the lines `hook` with `none`, `leaving` with `none` and nothing after it, `companions` with `0`, `round` with `none` and `questions`, and neither folder exists after it

#### Scenario: The hook of an earlier version is there

- **WHEN** F has the hook of `hivemind` under `SessionStart` alone, and `hivemind hook show` runs
- **THEN** it ends with 0, and its first two lines are `hook` with `/opt/hivemind`, and `leaving` with `none`, a tab and a text that holds `hivemind hook add`

#### Scenario: Two programs, and an end without a start

- **WHEN** F has the hook with the command `/opt/hivemind` under `SessionStart` and with `/usr/old/hivemind` under `SessionEnd`, in another case the second alone, and `hivemind hook show` runs
- **THEN** the line `hook` holds `/opt/hivemind` in the first case and `none` in the other, and the line `leaving` holds `/usr/old/hivemind` in both

#### Scenario: Settings that cannot be read

- **WHEN** F is `[]`, one session has a companion, and `hivemind hook show` runs
- **THEN** it ends with 1, its standard output is the lines `companions` with `1`, `round` and `questions`, and its standard error holds the path of F

