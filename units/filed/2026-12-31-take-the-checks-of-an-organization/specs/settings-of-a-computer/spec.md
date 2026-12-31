## MODIFIED Requirements

### Requirement: The settings are in `~/.hivemind/settings.json`

The file is an object in JSON that a person writes, and `hivemind` does not change it. It holds these keys and no other:

| Key | Value | Without it |
| --- | --- | --- |
| `server` | The address of the server | The settings cannot be used |
| `folder` | The full path of the folder in which sessions are started | The settings cannot be used |
| `take` | `true` when this computer takes work, else `false` | `false` |
| `concurrent` | How many sessions of works may be at work before an open session asks for no more, as a whole number from 1 to 100 | `1` |
| `load` | The load of the last minute for each processor from which an open session asks for no work, as the spec `asking-while-a-session-is-open` says, as a whole number from 1 to 1000 | `2` |
| `answers` | `true` when the server gets what a session asks a permission for, and an answer given on the web allows or denies it, else `false` | `false` |
| `remind` | `true` when a session is told at each start which works it holds, as the spec `telling-a-session-its-works` says, else `false` | `true` |
| `signs` | `true` when the server learns whether the sessions that a person attends work or wait, as the spec `telling-whether-a-session-works` says, else `false` | `true` |
| `checks` | The repositories whose checks this computer runs, as the spec `checks-of-an-organization` says: a list of at most 100 objects with `organization`, the UUID of an organization in lower case, `repository`, a name of 1 to 100 letters, digits, dots, hyphens and underscores, `folder`, the full path of a checkout of it, and, where the person opens folders to its checks, `reads`, a list of full paths. No other key stands in such an object, and no two objects name one repository of one organization | `[]` |
| `agent` | The program that starts a session, and its first arguments, as a list of texts with at least one | `["claude", "--bg"]` |
| `sessions` | The program that lists the sessions of the agent, and its arguments, as a list of texts with at least one | `["claude", "agents", "--json"]` |
| `stop` | The program that ends a session whose time is over, as the spec `watching-a-session` says, and its first arguments, as a list of texts with at least one | `["claude", "stop"]` |

#### Scenario: Every key

- **WHEN** the file is `{"server":"https://work.example/hivemind","folder":"/srv/projects","take":true,"concurrent":100,"load":1000,"answers":true,"remind":false,"signs":false,"agent":["/opt/agent","--in"],"sessions":["/opt/agent","list","a $HOME b"],"stop":["/opt/agent","end"]}`, a key is set with `hivemind key set`, and a run takes a work
- **THEN** the request goes to that server, `/opt/agent` is started with `--in` in `/srv/projects` and then with the arguments `list` and `a $HOME b` alone, and the file has the bytes that it had

#### Scenario: No agent is named

- **WHEN** the file has no `agent` and no `sessions`, and a program `claude` of the test is the first of that name in `PATH`
- **THEN** a run that takes a work starts that program with the arguments of the spec `questions-of-a-session`, `--bg` and the text of the start, and then with the arguments `agents` and `--json` alone

#### Scenario: No program that ends a session is named

- **WHEN** the file has no `stop`, a program `claude` of the test is the first of that name in `PATH`, and the time of a session is over
- **THEN** its watcher starts that program with the arguments `stop` and the id of the session alone

#### Scenario: Other keys are missing

- **WHEN** the file has no `server`, in another case no `folder`, and in a third `server` and `folder` alone, a person has a session open, one session of a work is at work, and `hivemind work take` runs in the first two cases
- **THEN** each of the two runs ends with 1 and names the file and the key, and in the third case the companion asks for no work, also after `take` is set to `true`

#### Scenario: Nothing is said of the taking

- **WHEN** the file has `server` and `folder` alone, the server has a work, no session of a work is there, and a person opens a session, which gets a companion
- **THEN** the server gets no `POST /holds` in 45 seconds

#### Scenario: No load is named

- **WHEN** the file has no `load`, the computer has 10 processors, the server has a work, and the load of the last minute is 19.9 when a round begins, and in another case 20
- **THEN** the server gets `POST /holds` in the first case and not in the second

#### Scenario: The lowest load

- **WHEN** `load` is `1`, the computer has 10 processors, the server has a work, and the load of the last minute is 9.9 when a round begins, and in another case 10
- **THEN** the server gets `POST /holds` in the first case and not in the second

#### Scenario: A list of sessions of another form

- **WHEN** `sessions` is `[]`, and in another run `"claude agents --json"`
- **THEN** each run ends with 1 and names the file and `sessions`, and the server gets no request

#### Scenario: A program that ends a session of another form

- **WHEN** `stop` is `[]`, and in another run `"claude stop"`
- **THEN** each run ends with 1 and names the file and `stop`, and the server gets no request

#### Scenario: A number of another form

- **WHEN** `concurrent` is `0`, `101`, `-1`, `1.5` or `"2"`, each in a run of its own
- **THEN** each run ends with 1 and names the file and `concurrent`, and the server gets no request

#### Scenario: A load of another form

- **WHEN** `load` is `0`, `1001`, `-1`, `1.5`, `"2"` or `null`, each in a run of its own
- **THEN** each run ends with 1 and names the file and `load`, and the server gets no request

#### Scenario: Answers of another form

- **WHEN** `answers` is `"true"`, `1` or `null`, each in a run of its own
- **THEN** each run ends with 1 and names the file and `answers`, and the server gets no request

#### Scenario: A reminder of another form

- **WHEN** `remind` is `"false"`, `0` or `null`, each in a run of its own
- **THEN** each run ends with 1 and names the file and `remind`, and the server gets no request

#### Scenario: Nothing is said of the signs

- **WHEN** the file has `server` and `folder` alone, a person opens a session, and the program of the list, a `claude` of the test in `PATH`, names it with `idle`
- **THEN** the server gets a sign of that session

#### Scenario: Signs of another form

- **WHEN** `signs` is `"false"`, `0` or `null`, each in a case of its own, a run takes work, and a session with a companion is open
- **THEN** the run ends with 1 and names the file and `signs`, and the server gets no request, neither of the run nor of the companion

#### Scenario: The most checks

- **WHEN** `checks` holds 100 entries, of which one has a repository with a name of 100 letters, digits, dots, hyphens and underscores, and two name one repository of two organizations
- **THEN** `hivemind check take` asks the server for checks of these 100

#### Scenario: Checks of another form

- **WHEN** `checks` is `{}`, holds 101 entries, one without `organization`, one without `repository`, one without `folder`, one with the organization `dd` or a UUID in upper case, with the repository `a/b`, an empty one or one of 101 letters, with the folder `engine`, with `reads` as `"/opt"` or `["store"]`, with a further key, or two of one repository of one organization, each in a run of its own
- **THEN** each run ends with 1 and names the file and `checks`, and the server gets no request
