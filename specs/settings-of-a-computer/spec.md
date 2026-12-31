# settings-of-a-computer

## Purpose

States what a person sets on a computer so that `hivemind` takes work there: the settings file and the key.

`~` is the folder that `HOME` names. `hivemind` keeps everything that it writes in `~/.hivemind`, but for its hook, which stands in the settings of Claude Code as the spec `hook-of-claude-code` says. A run is one start of `hivemind work take`, as in the spec `taking-work`.

## Requirements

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

### Requirement: Settings that cannot be used are named

When the file is no object in JSON, lacks a key that it needs, holds a key that is not in the table or a value of another form, a run sends no request, ends with 1, and names in its standard error the file and, where one is at fault, the key.

#### Scenario: A key that does not exist

- **WHEN** the file has `"takes":true` beside the other keys
- **THEN** the run ends with 1 and names the file and `takes`

#### Scenario: A key that is missing

- **WHEN** the file has no `server`, and in another run no `folder`
- **THEN** each run ends with 1 and names the file and that key

#### Scenario: A value of another form

- **WHEN** `take` is `"true"`, `agent` is `[]`, `agent` is `"claude"`, or `folder` is `projects`, each in a run of its own
- **THEN** each run ends with 1 and names the file and that key

#### Scenario: A file that is no object

- **WHEN** the file is empty, and in another run holds `[]`
- **THEN** each run ends with 1 and names the file, and the server gets no request

### Requirement: The address of the server uses HTTPS

`server` is an address with the scheme `https` and a host, and may have a port and a path. The scheme `http` is taken for the hosts `localhost`, `127.0.0.1` and `[::1]` alone. An address with a user, a query or a fragment is a value of another form.

#### Scenario: Addresses that are taken

- **WHEN** `server` is `https://work.example`, `https://work.example:8443/hivemind`, `http://localhost:4000`, `http://127.0.0.1:4000` or `http://[::1]:4000`
- **THEN** the settings can be used

#### Scenario: Addresses that are not taken

- **WHEN** `server` is `http://work.example`, `http://localhost.work.example`, `ftp://localhost`, `work.example`, `https:///hivemind`, `https://ada@work.example`, `https://work.example/?a=1` or `https://work.example/#a`
- **THEN** a run ends with 1, names the file and `server`, and sends no request

### Requirement: `hivemind key set` keeps the key that it reads

`hivemind key set` reads the key from its standard input until the end of it, leaves out one line end at the end, and keeps the key in the place of the one before. The next request carries it. A key is 1 to 4,096 characters from `!` to `~` of ASCII. The command prints the key nowhere.

#### Scenario: A first key and a second

- **WHEN** `k-3f9a` with a line end is given to `hivemind key set`, a run takes a work, then `k-77b2` is given, and a run takes a work
- **THEN** each command ends with 0 with no output that holds the key, the requests of the first run carry `k-3f9a`, and those of the second `k-77b2`

#### Scenario: The shortest and the longest key

- **WHEN** the input is `!`, and in another case `~` 4,096 times, and a run takes a work
- **THEN** each command ends with 0, and the requests carry that key

### Requirement: An input that is no key changes nothing

For an input that is no key `hivemind key set` keeps the key before, ends with 1, and says what a key is made of. It does not repeat the input, which may be a key with a mistake in it.

#### Scenario: An input that is no key

- **WHEN** the key `k-3f9a` is set, and the input is empty, one line end, `a b`, `a` and `b` on two lines, `é`, or 4,097 letters, each in a call of its own
- **THEN** each call ends with 1 and says that a key is 1 to 4,096 characters of ASCII without a space, and the next request carries `k-3f9a`

#### Scenario: A key with a mistake in it

- **WHEN** the input is `k-77b2 k-91c4`
- **THEN** neither `k-77b2` nor `k-91c4` stands in an output of the command

### Requirement: The key is typed at no terminal

When its standard input is a terminal, `hivemind key set` reads nothing, keeps the key before, ends with 1, and says that the key is to be piped in.

#### Scenario: A terminal

- **WHEN** the key `k-3f9a` is set, and `hivemind key set` runs with a terminal as its standard input
- **THEN** it ends with 1 without waiting for a key, its standard error holds `hivemind key set` with a pipe before it, and the next request carries `k-3f9a`

### Requirement: The key is given in no argument

`hivemind key set` takes no argument. With one it keeps the key before, ends with 2, and does not repeat the argument.

#### Scenario: A key as an argument

- **WHEN** the key `k-3f9a` is set, and `hivemind key set k-77b2` runs
- **THEN** it ends with 2, none of its outputs holds `k-77b2`, and the next request carries `k-3f9a`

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
