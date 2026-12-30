# hook-of-claude-code

## MODIFIED Requirements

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

## ADDED Requirements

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

