# Spec Delta

## MODIFIED Requirements

### Requirement: `hivemind hook show` tells whether this computer asks for work

The command prints four lines, each with a name, a tab and what holds:

| Name | What follows |
| --- | --- |
| `hook` | The program that the hook names, or `none` |
| `companions` | The number of the companions of the person that run |
| `round` | The time in UTC at which the last round ended, in the form `2026-12-29T03:46:12Z`, a tab and what the round met, or `none` when there was no round |
| `questions` | What the requirement "`hivemind hook show` tells whether the sessions of works tell their questions" gives |

It ends with 0. It reads the computer alone: it sends no request, starts no program, changes no file, and hinders no companion. When it cannot read the settings file of Claude Code, it prints the other three lines, names the file in its standard error, and ends with 1.

#### Scenario: A computer that asks

- **WHEN** the hook is there, two sessions have a companion, the last round got no work, and `hivemind hook show` runs while the settings and the key of `hivemind` are gone
- **THEN** it ends with 0, its standard output is four lines, which are `hook` with `/opt/hivemind`, `companions` with `2`, `round` with the time of that round in UTC in the form `2026-12-29T03:46:12Z` and a text that says that the server has no work, and `questions`, with one tab between two parts, the server gets no request of it, no program is started, each file is as it was, and both companions are still there 12 seconds later

#### Scenario: A computer without the hook

- **WHEN** neither `~/.claude` nor `~/.hivemind` exists, and `hivemind hook show` runs
- **THEN** it ends with 0, its standard output is the lines `hook` with `none`, `companions` with `0`, `round` with `none` and `questions`, and neither folder exists after it

#### Scenario: Settings that cannot be read

- **WHEN** F is `[]`, one session has a companion, and `hivemind hook show` runs
- **THEN** it ends with 1, its standard output is the lines `companions` with `1`, `round` and `questions`, and its standard error holds the path of F

## ADDED Requirements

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
