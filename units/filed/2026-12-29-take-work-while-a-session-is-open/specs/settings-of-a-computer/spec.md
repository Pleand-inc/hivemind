# Spec Delta

## Purpose

States what a person sets on a computer so that `hivemind` takes work there: the settings file and the key.

`~` is the folder that `HOME` names. `hivemind` keeps everything that it writes in `~/.hivemind`, but for its hook, which stands in the settings of Claude Code as the spec `hook-of-claude-code` says. A run is one start of `hivemind work take`, as in the spec `taking-work`.

## MODIFIED Requirements

### Requirement: The settings are in `~/.hivemind/settings.json`

The file is an object in JSON that a person writes, and `hivemind` does not change it. It holds these keys and no other:

| Key | Value | Without it |
| --- | --- | --- |
| `server` | The address of the server | The settings cannot be used |
| `folder` | The full path of the folder in which sessions are started | The settings cannot be used |
| `take` | `true` when this computer takes work, else `false` | `false` |
| `concurrent` | How many sessions of works may be at work before an open session asks for no more, as a whole number from 1 to 100 | `1` |
| `agent` | The program that starts a session, and its first arguments, as a list of texts with at least one | `["claude", "--bg"]` |
| `sessions` | The program that lists the sessions of the agent, and its arguments, as a list of texts with at least one | `["claude", "agents", "--json"]` |

#### Scenario: Every key

- **WHEN** the file is `{"server":"https://work.example/hivemind","folder":"/srv/projects","take":true,"concurrent":100,"agent":["/opt/agent","--in"],"sessions":["/opt/agent","list","a $HOME b"]}`, a key is set with `hivemind key set`, and a run takes a work
- **THEN** the request goes to that server, `/opt/agent` is started with `--in` in `/srv/projects` and then with the arguments `list` and `a $HOME b` alone, and the file has the bytes that it had

#### Scenario: No agent is named

- **WHEN** the file has no `agent` and no `sessions`, and a program `claude` of the test is the first of that name in `PATH`
- **THEN** a run that takes a work starts that program with `--bg` as its first argument, and then with the arguments `agents` and `--json` alone

#### Scenario: A list of sessions of another form

- **WHEN** `sessions` is `[]`, and in another run `"claude agents --json"`
- **THEN** each run ends with 1 and names the file and `sessions`, and the server gets no request

#### Scenario: A number of another form

- **WHEN** `concurrent` is `0`, `101`, `-1`, `1.5` or `"2"`, each in a run of its own
- **THEN** each run ends with 1 and names the file and `concurrent`, and the server gets no request

### Requirement: Only the person can read what `hivemind` keeps

`hivemind` makes `~/.hivemind` and each folder in it with the mode 700, and each file that it writes there with the mode 600, whatever the umask is. It gives a folder `~/.hivemind` that is there already the mode 700 when it writes into it.

#### Scenario: A computer without the folder

- **WHEN** the umask is 000, and in another case 777, no `~/.hivemind` exists, a key is set, the settings file is written by the person, and a run takes a work
- **THEN** `~/.hivemind` and each folder in it have the mode 700, and each file that `hivemind` wrote has the mode 600

#### Scenario: A folder that the person made

- **WHEN** the person made `~/.hivemind` with the mode 755 and a key is set, and in another case the folder with its key was given the mode 755 and a run takes a work
- **THEN** the folder has the mode 700 each time

#### Scenario: What an open session leaves

- **WHEN** the umask is 000, no `~/.hivemind` exists but for the settings file and the key, a session is opened, and its companion made a round
- **THEN** each folder in `~/.hivemind` has the mode 700, and each file that `hivemind` wrote there the mode 600
