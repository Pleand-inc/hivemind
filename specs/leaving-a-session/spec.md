# leaving-a-session

## Purpose

States when `hivemind` tells the server that a person left a session of Claude Code, so that the server lets go of the works that the session holds, and what the person reads when that could not be told.

A person leaves a session by ending it at its prompt, such as with `/exit`, with Ctrl+C or Ctrl+D pressed twice, or with `/background`, which goes on under a new id. Claude Code then runs its hooks of the event `SessionEnd` with `"reason":"prompt_input_exit"` in their input, and waits for them before its process ends. A closed terminal, a signal, `claude stop` and the end of `claude -p` bring the reason `other`, `/clear` brings `clear`, and `/resume` inside a session brings `resume`. A process that is killed with the signal 9, and a computer that is turned off or sleeps, bring no event. After a leaving the session can be resumed, and has the same id then.

The hook is `hivemind hook run`, as the spec `hook-of-claude-code` has it in the settings of Claude Code. Claude Code shows the standard error of a hook of this event to the person at the terminal when the hook ends with another status than 0, and passes over everything else that it prints. The leaving is the request `PATCH /sessions/<session>` with the state `left` of the spec `requests-to-the-server`, which says what the server does with it. A session that a person opened is one for which the hook starts a companion at its start. The record of a work names a session as the spec `holding-work` says it. The settings and the key are those of `settings-of-a-computer`.

In the scenarios the settings are complete, a key is set, the server is one that the test starts and answers a leaving with 204, S is the session `f06b9564-ce5c-4a33-83f4-94fa9bf3be6f`, which a person opened at a terminal, whose id is `CLAUDE_CODE_SESSION_ID` and which no record names, and the input of the hook is `{"hook_event_name":"SessionEnd","reason":"prompt_input_exit"}` with the other fields that Claude Code gives, unless a scenario says otherwise.

## Requirements

### Requirement: The server is told when a person leaves a session

When the input of the hook says `SessionEnd` and `prompt_input_exit`, the hook sends one leaving for the session that `CLAUDE_CODE_SESSION_ID` names. It does so for each session that a person opened, because the computer does not know whether the session holds a work. When the server took the leaving, the hook ends with 0 and prints nothing.

#### Scenario: A person leaves

- **WHEN** the hook runs for S, once while the server gives S a work as `yours` and once while it gives none
- **THEN** the server gets each time one `PATCH` at `/hivemind/sessions/f06b9564-ce5c-4a33-83f4-94fa9bf3be6f` with the body `{"state":"left"}`, and the hook ends with 0, with an empty standard output and an empty standard error

#### Scenario: A session that had `/clear`

- **WHEN** the hook runs for the process of S with another id in `CLAUDE_CODE_SESSION_ID`
- **THEN** the server gets one leaving, for that id, and none for S

#### Scenario: A session through a bridge

- **WHEN** the hook runs with `CLAUDE_CODE_SESSION_ATTENDED=0` for a process with the argument `--sdk-url`
- **THEN** the server gets one leaving for S

### Requirement: Any other end of a session is no leaving

When the reason is another one, or is not there, the hook sends no request, prints nothing and ends with 0. So the works of a session that ended in such a way stay held.

#### Scenario: Other reasons

- **WHEN** the hook runs for S with `clear`, `resume`, `logout`, `other`, a word that no documentation names and `7` as `reason`, and without that field, each in a case of its own
- **THEN** each ends with 0 without an output, and the server gets no request

### Requirement: Only a session that a person opened is told as left

The hook sends no request, prints nothing and ends with 0 for a session that no person opened, for one with `CLAUDE_CODE_REMOTE` as `true`, and for one that the record of a work names. The end of the last one is told as a step of its work.

#### Scenario: Sessions that nobody attends

- **WHEN** the hook runs with `CLAUDE_CODE_SESSION_ATTENDED=0` for a process without the argument `--sdk-url`, and in another case with `CLAUDE_CODE_REMOTE=true` and `CLAUDE_CODE_SESSION_ATTENDED=1`
- **THEN** each ends with 0 without an output, and the server gets no request

#### Scenario: The session of a work at a terminal

- **WHEN** the record of a work names S, in another case that record holds the end of the work, and the hook runs with `CLAUDE_CODE_SESSION_ATTENDED=1`
- **THEN** each ends with 0 without an output, and the server gets no request of the hook

### Requirement: The hook does nothing else at the end of a session

At a `SessionEnd` the hook starts no companion and ends none, asks for no works, and keeps nothing on the computer, neither of the leaving nor of its failure. What it does at an end with `clear` is in the spec `following-a-cleared-session`, and is a note of the session and nothing else.

#### Scenario: What an end leaves

- **WHEN** S has no companion, in another case has one, and the hook runs for S, each once while the server takes the leaving and once while it answers with 500
- **THEN** no process of `hivemind` runs after it that did not run before, the companion that was there is there, the server got no `GET /works`, and the folder that `HOME` names and the one for temporary files hold the files that they held, with their bytes

#### Scenario: An end by `/clear`

- **WHEN** S has a companion, in another case has none, and the hook runs for S with `clear` as `reason`
- **THEN** the companion that was there is there and no other process of `hivemind` runs after it, the server got no request of the hook, and the folder that `HOME` names holds the note of S in `~/.hivemind/cleared` beside the files that it held, and the one for temporary files the files that it held

#### Scenario: An end that is no leaving

- **WHEN** S has no companion, and the hook runs for S with `clear` as `reason`, and in another case with `prompt_input_exit` for a session that the record of a work names
- **THEN** no process of `hivemind` runs after it that did not run before

### Requirement: The person waits for the server at most 5 seconds

The hook gives the leavings up 5 seconds after it began the first one, all of them together, and ends. It begins the first one at once when it has its input, which Claude Code gives it whole at its start, and waits for nothing else. So it ends before the 10 seconds are over after which Claude Code ends it.

#### Scenario: The leaving begins at once

- **WHEN** the hook runs for S, whose companion waits for the answer to `POST /holds` in a round
- **THEN** the server gets the leaving within 1 second after the hook began

#### Scenario: A server that does not answer

- **WHEN** the server takes the connection and never answers, and in another case never takes it, and the hook runs for S
- **THEN** it ends between 4.9 and 7 seconds after it began

#### Scenario: Earlier sessions while the server does not answer

- **WHEN** notes of two sessions are there, the server takes the leaving of R at once, and in another case after 2 seconds, and does not answer the one after it, and the hook runs for R
- **THEN** it ends between 4.9 and 7 seconds after it began, the server got no leaving for the session that was cleared first, and the line of the hook names both earlier sessions and says that no answer came within 5 seconds

### Requirement: A leaving that was not told is said to the person

When the server did not say that it took each leaving, and when the hook could not send any, the hook ends with 1, its standard output is empty, and its standard error is one line. When the hook began a request, the line says that it is not known whether the works were let go of, and when it did not, that they were not. When it began none, the line speaks of this session alone. Else it speaks of each session whose leaving the server did not say it took: of this session, and of each earlier one by the first eight characters of its id. It then says why, with the first cause that it met, that a work which such a session holds can stay held, and that the session goes on with such a work when it is resumed, and another one takes it over when the person asks there for it by its name.

#### Scenario: The server does not take it

- **WHEN** nothing listens at the address, in other cases the server sends nothing, answers with 401, with 409 and with 500, and answers with 307 and an address, and the hook runs for S
- **THEN** it ends each time with 1, its standard output is empty, and its standard error is one line that says that it is not known whether the works were let go of, what happened, that a work which this session holds can stay held, that resuming the session goes on with it, and that another session takes it over when it is asked for by its name

#### Scenario: The computer cannot send it

- **WHEN** the settings hold a key that does not exist, in other cases the settings file cannot be read, `CLAUDE_CODE_SESSION_ID` is not set or is `x`, `CLAUDE_CODE_SESSION_ATTENDED` is `yes`, `CLAUDE_PID` names no process that is there, the records of two works name S, and `~/.hivemind` is a file, and the hook runs for S
- **THEN** it ends each time with 1, its standard output is empty, its standard error is one such line, which says that the works were not let go of and names the file, the key, the variable or the two identifiers that are at fault, and the server gets no request

#### Scenario: The computer cannot send it after a `/clear`

- **WHEN** a note of S is there, the settings hold a key that does not exist, and the hook runs for R
- **THEN** its standard error is one line that says that the works of this session were not let go of, and does not hold `f06b9564`

#### Scenario: This session alone

- **WHEN** a note of S is there, the server answers the leaving of R with 500 and takes the one of S, and the hook runs for R
- **THEN** its standard error is the line

```
It is not known whether the works of this session were let go of. The server answered with the status 500. A work that this session holds can stay held. To go on with it, resume this session, or ask another one to take it over by the name of the work.
```

#### Scenario: An earlier session alone

- **WHEN** notes of S and of a further session are there, the server answers the leaving of S with 500 and takes the two others, and the hook runs for R
- **THEN** it ends with 1, its standard output is empty, and its standard error is the line

```
It is not known whether the works of f06b9564, before `/clear`, were let go of. The server answered with the status 500. A work that such a session holds can stay held. To go on with it, resume that session, or ask another one to take it over by the name of the work.
```

#### Scenario: This session and earlier ones

- **WHEN** notes of S and of a further session are there, the server answers the leaving of R with 409 and the two others with 500, and the hook runs for R
- **THEN** its standard error is one line that begins with ``It is not known whether the works of this session and of``, names both earlier sessions by the first eight characters of their ids, and holds `409` and not `500`

### Requirement: The key stands in no output of the hook at an end

Neither the standard output nor the standard error of the hook holds the key at the end of a session.

#### Scenario: A refusal and no server

- **WHEN** the key is `k-3f9a`, and the hook runs while the server answers with 401 and `k-3f9a` in its body, and while it cannot be reached
- **THEN** `k-3f9a` stands neither in the standard output nor in the standard error of the hook

### Requirement: Nothing is said where no work can be held

When there is no settings file, when no key is set, and when the server answers with 404, the hook prints nothing and ends with 0. Without the first two no command of this computer reaches a server, and a server that answers 404 knows no leaving. A 404 to one leaving says nothing of the others: the hook sends them, and a line on one of them neither names the session that got the 404 nor gives it as the cause.

#### Scenario: A computer that is not set up, and a server without leavings

- **WHEN** there is no settings file, in another case no key is set, and in a third the server answers with 404, and the hook runs for S
- **THEN** each ends with 0 without an output, and the server gets no request in the first two cases and one in the third

#### Scenario: A server without leavings after a `/clear`

- **WHEN** a note of S is there, the server answers each leaving with 404, and the hook runs for R
- **THEN** it ends with 0 without an output

#### Scenario: One leaving that gets a 404

- **WHEN** a note of S is there, the server answers the leaving of R with 404 and the one of S with 500, and the hook runs for R
- **THEN** its standard error is the line of the scenario "An earlier session alone"

### Requirement: A leaving that was not told is told no more

The hook sends a leaving once. No later run of the hook, no companion and no command sends it.

#### Scenario: The next start

- **WHEN** the server answers the leaving of S with 500, in another case nothing listens at the address until the hook has ended, and then the companion of S goes on for 45 seconds, the hook runs at a start of S, and `hivemind work list` runs
- **THEN** the server got one leaving in the first case and none in the second

### Requirement: The settings of the telling and of the taking change nothing of a leaving

The hook sends the leaving also while `remind` is `false` and while `take` is `false`.

#### Scenario: Both are off

- **WHEN** `remind` and `take` are `false`, and the hook runs for S
- **THEN** the server gets one leaving for S

### Requirement: The sessions before a `/clear` that stayed behind are told as left too

When the hook tells the leaving of a session, it also sends one leaving for each session of which a note of the same process is there, as the spec `following-a-cleared-session` keeps them. It sends the leaving of the session that the person left first, and then those of the notes, from the one that was cleared last to the one that was cleared first, and at most 50 of them. It sends each also when the one before was not taken. A session whose works passed on has no note, and gets no leaving. The notes stay as they are. Of a session whose note cannot be read, and of those beyond the 50, the hook sends and says nothing: their works stay held, as they do without this requirement.

#### Scenario: Works that did not pass on

- **WHEN** S is cleared, a session R begins after `/clear` while the server answers the following with 500, R is cleared, a session U begins after `/clear` while the server answers with 500 too, and the hook then runs for U at the end of the process, while the server takes each leaving
- **THEN** the server gets a leaving for U, then one for R and then one for S, the hook ends with 0 without an output, and the notes of S and of R are there

#### Scenario: Works that passed on

- **WHEN** S is cleared, R begins after `/clear` while the server answers the following with a list, and the hook runs for R at the end of the process
- **THEN** the server gets one leaving, for R

#### Scenario: A note of another window

- **WHEN** S is cleared in one process, and the hook runs for R at the end of another one
- **THEN** the server gets one leaving, for R

#### Scenario: More notes than 50

- **WHEN** 51 sessions were cleared one after the other in the process and each has its note, and the hook runs for R at the end of the process
- **THEN** the server gets 51 leavings, the first for R and none for the session that was cleared first, and the hook ends with 0 without an output

#### Scenario: Leavings that are not taken

- **WHEN** notes of two sessions are there, and the hook runs for R at the end of the process while the server answers each leaving with 500
- **THEN** the server gets a leaving for R and one for each of the two, and both notes are there with the bytes that they had

#### Scenario: Notes that cannot be read

- **WHEN** a note of S is there, the folder of the notes cannot be read, and the hook runs for R at the end of the process
- **THEN** the server gets one leaving, for R, and the hook ends with 0 without an output
