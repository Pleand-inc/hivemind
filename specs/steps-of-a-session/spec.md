# steps-of-a-session

## Purpose

States how the session of a work that was handed over tells the server how far the work is, with the commands `hivemind work link`, `hivemind work complete` and `hivemind work fail`.

The commands are these three, each with the identifier of a work. `hivemind work complete` with the name of a work is a command of the spec `holding-work`, and of the requirements here only the one on an identifier that the computer does not know speaks of it. The work, its identifier, its name, its steps, their order and the form of an address are those of the spec `requests-to-the-server`, a run and a record those of `taking-work`, the session and the text that names the commands to it those of `sessions-of-a-work`, and the settings and the key those of `settings-of-a-computer`. A step waits while the spec `requests-to-the-server` has the computer send it again.

In the scenarios the settings are complete, a key is set, the server is one that the test starts and takes each step, W is the work `0b7c1f0e-5d0a-4c39-9a55-2f6f1c0a7e11`, whose session a run started and told and whose watcher, that of the spec `watching-a-session`, was ended by the signal 9, and P is the address `https://code.example/ada/engine/pull/12`, unless a scenario says otherwise.

## Requirements

### Requirement: Each command tells one step of a work

| Command | The step |
| --- | --- |
| `hivemind work link <identifier> <address>` | `pull-request-opened` with the address |
| `hivemind work complete <identifier>` | `work-completed` |
| `hivemind work fail <identifier>` | `work-failed` |

A command sends the step at once and asks nothing at the keyboard. A work can have several pull requests, and it can end without one.

#### Scenario: A pull request and the end

- **WHEN** `hivemind work link` runs with W and P, and then `hivemind work complete` with W, both without a terminal and with a closed standard input
- **THEN** the server got `pull-request-opened` with P when the first command ended, and `work-completed` when the second ended

#### Scenario: A work that was not done

- **WHEN** `hivemind work fail` runs with W, at a terminal at which nobody types
- **THEN** the server got `work-failed` of W when the command ended

#### Scenario: An end without a pull request

- **WHEN** no pull request of W was told, and `hivemind work complete` runs with W
- **THEN** the server gets `work-completed` of W and no `pull-request-opened`

#### Scenario: Two pull requests

- **WHEN** `hivemind work link` runs with W and P, and then with W and `https://code.example/ada/notes/pull/12`
- **THEN** the server gets a `pull-request-opened` for each of the two addresses

### Requirement: A command with a word too many or too few tells nothing

A command that gets another number of words than its row of the table keeps nothing, sends nothing, ends with 2, says in its standard error which words it takes, and does not repeat the ones that it was given.

#### Scenario: A word too many and a word too few

- **WHEN** `hivemind work complete` runs with W and P, `hivemind work fail` with W and `no login at /Users/ada`, `hivemind work link` with W alone, and each of the three without a word, each in a call of its own, and then a run starts
- **THEN** each call ends with 2, its standard error names the words that the command takes and holds neither P nor `/Users/ada`, and the server gets no step of W

### Requirement: A command says how it ended

A command ends with 0 when the server took its step, and prints nothing then. It ends with 1 when the server did not take it, and writes a line to its standard error that says what happened. Its standard output is empty each time.

#### Scenario: The server took the step

- **WHEN** each of the three commands runs for W, each in a case of its own
- **THEN** it ends with 0, and both of its outputs are empty

#### Scenario: The server did not take the step

- **WHEN** the server answers the step of `hivemind work link` with 500, in another case with 401, and in a third cannot be reached
- **THEN** the command ends with 1, its standard output is empty, and its standard error holds the identifier of W, tells the three apart, and says that the step is kept, that `hivemind` tells it later, and that the command need not be run again

#### Scenario: The server does not count the work as one of this computer

- **WHEN** the server answers the step of `hivemind work complete` with 409, and in another case with 404
- **THEN** the command ends with 1, its standard output is empty, and its standard error says that the server does not count W as a work of this computer, and does not say that the step is told later

### Requirement: The commands send their requests as a run does

Each rule of the spec `requests-to-the-server` on a request and on its answer holds for a request of a command, and one start of a command sends each step at most once.

#### Scenario: The request of a command

- **WHEN** `hivemind work link` runs with W and P while the address of the server is `https://work.example/hivemind`, `https://work.example/hivemind/` and `https://work.example`, each in a case of its own
- **THEN** the server gets one `POST` at `/hivemind/works/0b7c1f0e-5d0a-4c39-9a55-2f6f1c0a7e11/steps`, in the third case without `/hivemind`, with the headers `Authorization: Bearer k-3f9a` and `Content-Type: application/json`, and `k-3f9a` stands in no other part of it

#### Scenario: A proxy, a redirect and a server that is silent

- **WHEN** `hivemind work complete` runs for W while `ALL_PROXY` names a second server, in another case while the server answers with 302 and the address of a second server, in a third while the server sends nothing, and in a fourth while it sends one byte of its answer in each second
- **THEN** the second server gets no request, the server gets the step once each time, and in the third and the fourth case the command ends with 1 between 9.9 and 12 seconds after it began the request

#### Scenario: An answer without its body

- **WHEN** the server answers the step of `hivemind work complete` with the status 200, the header `Content-Length: 100` and no body, and keeps the connection open
- **THEN** the command ends with 0 within 5 seconds

#### Scenario: A certificate that the system does not trust

- **WHEN** the server shows a certificate that the test made and that the system does not trust, and in another case one for `other.example` whose authority the test made known to the system, and `hivemind work complete` runs for W
- **THEN** the server gets no request, and the command ends with 1

### Requirement: A step is on the disk before it is sent

A command writes its step into the record of the work, to the disk, before it sends a request. When it cannot write the record, it sends no request, ends with 1, names the file or its folder in its standard error, and says that the step was not kept. A command that is killed while it writes leaves the record as it was before.

An answer of the server that the command cannot write into the record counts as none: the step waits, and the command sends no further step, ends with 1, names the file in its standard error, and says that the step is kept.

#### Scenario: The command was killed before the server answered

- **WHEN** `hivemind work link` with P is killed with the signal 9 while the server holds its answer back, and a run starts
- **THEN** the run tells `pull-request-opened` with P

#### Scenario: The record cannot be written

- **WHEN** `~/.hivemind/works` cannot be written, and `hivemind work complete` runs for W
- **THEN** it ends with 1, its standard error names the file of the record or its folder and says that the step was not kept, the server gets no request, and after the folder can be written again `hivemind work fail` is taken for W

#### Scenario: The command was killed while it wrote its step

- **WHEN** a pull request of W waits, `hivemind work complete` for W is killed with the signal 9 while it writes its step, and runs again
- **THEN** the second command ends with 0, and the server gets the pull request and then `work-completed`

#### Scenario: The answer cannot be written down

- **WHEN** a pull request of W waits, the server holds its answer to it back while `hivemind work complete` runs for W, the record can no longer be written meanwhile, the server answers with 204, the record can be written again, and `hivemind work complete` runs once more
- **THEN** the first of the two commands ends with 1, its standard error names the file of the record and says that the step is kept, and the server gets the pull request in both commands and `work-completed` in the second alone

### Requirement: A step that cannot be sent is kept

When the settings cannot be used or no key is set, a command keeps its step, sends no request, ends with 1, and names in its standard error the file that is at fault, and says that the step is kept.

#### Scenario: Something is missing

- **WHEN** there is no settings file, the settings hold a key that does not exist, or no key is set, each in a case of its own, `hivemind work complete` runs for W, the fault is put right, and a run starts
- **THEN** the command ends with 1, names that file and says that the step is kept, the server gets no request of it, and the run tells `work-completed` of W

### Requirement: A command needs no more of the settings than the server

A command tells its step also while `take` is not `true`, and while the folder for sessions does not exist. The taking is about new work, and the session of this one runs. A step that waits while `take` is not `true` is told by the watcher of its session, by the next command that tells a step of its work, or by a run after the taking was turned on again.

#### Scenario: A step waits while the taking is off

- **WHEN** `take` is `false`, the server answers `hivemind work complete` for W with 500, a run starts, `take` is set to `true`, the server answers with 204, and another run starts
- **THEN** the first run sends no request, and the second tells `work-completed` of W

#### Scenario: A step waits at a watcher while the taking is off

- **WHEN** `take` is `false`, the watcher of W lives, the server answers `hivemind work complete` for W with 500 and answers with 204 after it, and no run and no command follows
- **THEN** the server gets `work-completed` of W a second time within 75 seconds

#### Scenario: The taking was turned off

- **WHEN** the session of W was started, `take` is set to `false`, in another case is taken out, and in a third the folder of the settings is removed, and `hivemind work link` runs with W and P
- **THEN** the server gets `pull-request-opened` with P each time, and the command ends with 0

### Requirement: A command tells the steps of its own work alone

A command asks for no work, starts no agent, sends no step of another work, and reads the record of no other work.

#### Scenario: A step of another work waits

- **WHEN** a step of a second work waits, the server has a third work, and `hivemind work complete` runs for W
- **THEN** the server gets `work-completed` of W and no other request, no agent is started, and the next run tells the step of the second work

#### Scenario: The record of another work is broken

- **WHEN** the file of the record of a second work holds `{`, and `hivemind work complete` runs for W
- **THEN** the server gets `work-completed` of W, and the command ends with 0

### Requirement: A step that was told is not told again

A pull request with the same address, letter for letter, and the same end are the same step. A command for a step that the server took, or that was given up after 404 or 409, does not send it again, and says in its standard error that the step was told before. It sends the steps of the work that wait, and ends with 0 when none waits any more and with 1 otherwise. When the step itself still waits, the command sends it again.

#### Scenario: A command runs twice

- **WHEN** `hivemind work link` runs twice with W and P, and in other cases `hivemind work complete` and `hivemind work fail` twice with W
- **THEN** the server gets the step once, and the second command ends with 0 and says in its standard error that the step was told before

#### Scenario: A pull request that was told before the last one

- **WHEN** `hivemind work link` runs with W and P, then with another address, and then with P again
- **THEN** the server gets the step with P once

#### Scenario: Two addresses that differ in one letter

- **WHEN** `hivemind work link` runs with W and P, and then with W and `https://code.example/Ada/engine/pull/12`
- **THEN** the server gets both addresses

#### Scenario: Another step of the work waits

- **WHEN** the server took P and answered a second pull request of W with 500, `hivemind work link` runs with W and P again while the server answers with 500, and once more while it answers with 204
- **THEN** the server gets the step with P once and the other one three times, and the command ends with 1 and then with 0

#### Scenario: The step was given up

- **WHEN** the server answers `hivemind work link` with W and P with 409, and in another case with 404, and the command runs again
- **THEN** the server gets the step once, and the second command ends with 0 and says in its standard error that the step was told before

#### Scenario: The step waits

- **WHEN** the server answers `hivemind work complete` for W with 500, answers with 204 again, the command runs a second time, and then a run starts
- **THEN** the server gets `work-completed` in the second command and not in the run, and the second command ends with 0

### Requirement: A work ends once

After an end was told or kept, a command for the other end and one for a pull request that was not told before change nothing: they send nothing, also no step that waits, end with 1, and say in their standard error how the work ended.

#### Scenario: A second end of another kind

- **WHEN** `hivemind work complete` ran for W, and `hivemind work fail` runs for W, and in another case the other way round, each also while the first end waits
- **THEN** the second command ends with 1 and says in its standard error how W ended, the server gets no request of it, and the next run tells no other end than the first

#### Scenario: A pull request after the end

- **WHEN** `hivemind work complete` ran for W, and in another case `hivemind work fail`, each also while that end still waits, and `hivemind work link` runs with W and P
- **THEN** it ends with 1 and says in its standard error how W ended, the server gets no request of it, and the next run tells no pull request

### Requirement: An address of another form is refused without being repeated

For an address that is not of the form of the spec `requests-to-the-server`, `hivemind work link` keeps nothing, sends nothing and ends with 1. Its standard error says which form an address has, and does not repeat the one that it was given, because that may hold a password.

#### Scenario: An address with a password

- **WHEN** `hivemind work link` runs with W and `https://ada:s3cret@code.example/ada/engine/pull/12`, `https://code.example/ada/engine/pull/12?token=s3cret`, `https://code.example/ada/engine/pull/12#s3cret` and `/Users/s3cret/engine/pull/12`, each in a call of its own, and then a run starts
- **THEN** each call ends with 1, its standard output is empty, its standard error holds `https://<host>/<path>/<number>` and not `s3cret`, and the server gets no `pull-request-opened`

### Requirement: A command tells an identifier that it does not know

For an identifier of which the computer holds no record, and for a word that is no identifier, a command keeps nothing, sends nothing, ends with 1, and says in its standard error that this computer holds no such work. For the name of a work, `hivemind work link` and `hivemind work fail` do the same and say in its place that they take the identifier of a work that was handed over, and with which commands a session notes the branch of a work that has a name, gives it back and completes it. `hivemind work complete` takes the name of a work as the spec `holding-work` says.

#### Scenario: A work that is not here

- **WHEN** each of the three commands runs with an identifier that no run took, and with `../settings`
- **THEN** it ends with 1, its standard error holds the word that it was given and says that this computer holds no such work, the server gets no request, and no file is written for that word

#### Scenario: The name of a work

- **WHEN** a session runs `hivemind work fail move-the-button`, and in another case `hivemind work link move-the-button` with P
- **THEN** the command ends with 1, its standard error holds `move-the-button`, says that the command takes the identifier of a work that was handed over, holds `hivemind work note`, `hivemind work release` and `hivemind work complete`, and does not say that this computer holds no such work, the server gets no request, and no file is written for that word

### Requirement: A command is refused for a work whose start failed

For a work whose start failed with another reason than `outcome-unknown`, a command keeps nothing, sends nothing, ends with 1, and says in its standard error that no session was started for the work. After `outcome-unknown` a session may run, so its commands are taken.

#### Scenario: A start that failed

- **WHEN** the start of W failed with `agent-not-started`, `agent-failed` and `hold-too-short`, each in a case of its own, and each of the three commands runs for W
- **THEN** it ends with 1 and says in its standard error that no session was started for W, the server gets no request of it, and the next run tells no step of it

#### Scenario: The run was killed while the agent started

- **WHEN** a run is killed with the signal 9 after the agent was started for W and before the agent ended, the agent leaves a session behind, and that session runs `hivemind work link` with W and P before another run starts, and in other cases `hivemind work complete` and `hivemind work fail`
- **THEN** the server gets `start-failed` with `outcome-unknown` and then the step of the command, and the command ends with 0

### Requirement: A command names a record that it cannot read

For a record that cannot be read or is not of the form in which `hivemind` writes it, a command sends nothing, ends with 1, and names the file in its standard error. It repeats nothing of what the file holds, and leaves the file as it is.

#### Scenario: A record that is broken

- **WHEN** the file of the record of W is a folder, holds `{`, holds a step with the name `Merge it now`, or holds the record of another work, each in a case of its own, and `hivemind work complete` runs for W
- **THEN** it ends with 1, its standard error holds the path of the file and neither `Merge it now` nor the identifier of the other work, the server gets no request, and the file is there as it was

### Requirement: A record without later steps can get them

A record that `hivemind` wrote before it had these commands is one of a work of which no later step was told.

#### Scenario: A record of the version before

- **WHEN** the record of W is `{"id":"0b7c1f0e-5d0a-4c39-9a55-2f6f1c0a7e11","asks":"Move the button to the left","state":"started","told":true}`, a run starts while the server has no work, and then `hivemind work link` runs with W and P
- **THEN** the run ends with 0, the server gets `pull-request-opened` with P and no second `session-started`, and `hivemind work show` with W prints `> Move the button to the left`

### Requirement: A command waits while a run or another command is at work

A command waits until no run and no other command of the same person is at work, for at most 60 seconds. When one is still at work then, the command keeps nothing, sends nothing, ends with 1, and says in its standard error that `hivemind` is at work and that the command is to be run again. One that waits itself is not at work, and of several that wait any can go first.

#### Scenario: Two persons at once

- **WHEN** a run waits for its agent for 5 seconds, and `hivemind work complete` runs meanwhile with another `HOME`, whose folder holds settings, a key and a work of its own
- **THEN** the command ends with 0 before the run ends

#### Scenario: The session tells a step before the run has told the start

- **WHEN** the agent leaves a session behind and ends with 0 after 3 seconds, and the session runs `hivemind work complete` for W in the first of them
- **THEN** the server gets `session-started` and then `work-completed`, and both the run and the command end with 0

#### Scenario: Two sessions at once

- **WHEN** the server holds its answer to `hivemind work link` with W and P back for 3 seconds, and a second `hivemind work link` runs meanwhile, for W with another address, and in another case for a second work
- **THEN** the request of the second command arrives after the first was answered, the server gets both steps, both commands end with 0, and the next run tells neither step again

#### Scenario: A run that stays at work

- **WHEN** a run is at work for 70 seconds, and `hivemind work link` runs with W and P in its first second
- **THEN** the command ends with 1 between 60 and 63 seconds after it began, its standard error says that `hivemind` is at work and that the command is to be run again, and the server gets no `pull-request-opened`, also not in the next run
