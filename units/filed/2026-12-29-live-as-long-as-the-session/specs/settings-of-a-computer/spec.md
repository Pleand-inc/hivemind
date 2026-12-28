# Spec Delta

## Purpose

States what a person sets on a computer so that `hivemind` takes work there: the settings file and the key.

`~` is the folder that `HOME` names. `hivemind` keeps everything that it writes in `~/.hivemind`. A run is one start of `hivemind work take`, as in the spec `taking-work`.

## MODIFIED Requirements

### Requirement: The settings are in `~/.hivemind/settings.json`

The file is an object in JSON that a person writes, and `hivemind` does not change it. It holds these keys and no other:

| Key | Value | Without it |
| --- | --- | --- |
| `server` | The address of the server | The settings cannot be used |
| `folder` | The full path of the folder in which sessions are started | The settings cannot be used |
| `take` | `true` when this computer takes work, else `false` | `false` |
| `agent` | The program that starts a session, and its first arguments, as a list of texts with at least one | `["claude", "--bg"]` |
| `sessions` | The program that lists the sessions of the agent, and its arguments, as a list of texts with at least one | `["claude", "agents", "--json"]` |

#### Scenario: Every key

- **WHEN** the file is `{"server":"https://work.example/hivemind","folder":"/srv/projects","take":true,"agent":["/opt/agent","--in"],"sessions":["/opt/agent","list","a $HOME b"]}`, a key is set with `hivemind key set`, and a run takes a work
- **THEN** the request goes to that server, `/opt/agent` is started with `--in` in `/srv/projects` and then with the arguments `list` and `a $HOME b` alone, and the file has the bytes that it had

#### Scenario: No agent is named

- **WHEN** the file has no `agent` and no `sessions`, and a program `claude` of the test is the first of that name in `PATH`
- **THEN** a run that takes a work starts that program with `--bg` as its first argument, and then with the arguments `agents` and `--json` alone

#### Scenario: A list of sessions of another form

- **WHEN** `sessions` is `[]`, and in another run `"claude agents --json"`
- **THEN** each run ends with 1 and names the file and `sessions`, and the server gets no request
