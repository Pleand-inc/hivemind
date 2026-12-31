## Purpose

States when `hivemind` tells the server that a person left a session of Claude Code, so that the server lets go of the works that the session holds, and what the person reads when that could not be told.

A person leaves a session by ending it at its prompt, such as with `/exit`, with Ctrl+C or Ctrl+D pressed twice, or with `/background`, which goes on under a new id. Claude Code then runs its hooks of the event `SessionEnd` with `"reason":"prompt_input_exit"` in their input, and waits for them before its process ends. A closed terminal, a signal, `claude stop` and the end of `claude -p` bring the reason `other`, `/clear` brings `clear`, and `/resume` inside a session brings `resume`. A process that is killed with the signal 9, and a computer that is turned off or sleeps, bring no event. After a leaving the session can be resumed, and has the same id then.

A person also leaves a session by archiving it, when they talk with it through a bridge. The bridge is the process that started the one of the session, whose arguments hold `--sdk-url`. An archive ends the process of that session with the reason `other`, and the bridge goes on. When the bridge is stopped, each of its sessions ends with it, and can come back.

The hook is `hivemind hook run`, as the spec `hook-of-claude-code` has it in the settings of Claude Code. Claude Code shows the standard error of a hook of this event to the person at the terminal when the hook ends with another status than 0, and passes over everything else that it prints. The leaving is the request `PATCH /sessions/<session>` with the state `left` of the spec `requests-to-the-server`, which says what the server does with it. A session that a person opened is one for which the hook starts a companion at its start. The companion and its looks are those of the spec `asking-while-a-session-is-open`. The record of a work names a session as the spec `holding-work` says it. The settings and the key are those of `settings-of-a-computer`.

A note of an end is a file in the folder `~/.hivemind/ended`. It stands for one process of a session through a bridge that ended with the reason `other`.

In the scenarios the settings are complete, a key is set, the server is one that the test starts and answers a leaving with 204, S is the session `f06b9564-ce5c-4a33-83f4-94fa9bf3be6f`, which a person opened at a terminal, whose id is `CLAUDE_CODE_SESSION_ID` and which no record names, and the input of the hook is `{"hook_event_name":"SessionEnd","reason":"prompt_input_exit"}` with the other fields that Claude Code gives, unless a scenario says otherwise. T is the session `7d20c4b9-1f3e-4b7a-8c55-e2a9604d13fb`, which a person opened through the bridge B: B started its process with `--sdk-url`, `CLAUDE_CODE_SESSION_ATTENDED` is `0`, and it has a companion. "T ends with `other`" means that the hook runs for T with `other` as `reason`, and that the process of T ends after it. "The first look" is the one of the companion that finds the process of T gone, and "the second look" the one after it.

## ADDED Requirements

### Requirement: The works of a session that was archived through its bridge are let go of

When the second look finds the note of the end of the session and the bridge still there, the companion sends one leaving for the session that the note names. After it the companion sends one for each session before a `/clear` that stayed behind, as the hook does at an end at the prompt. Then it ends. It sends each once, whatever the server answers, and keeps nothing on the computer of what became of it. The bridge is the process that was the parent of the one of the session when the companion began.

#### Scenario: A session is archived

- **WHEN** T ends with `other`, and B goes on
- **THEN** the hook ends with 0 without an output, the server gets one leaving, for T, not before 10 seconds and within 22 seconds after the end of the process, the companion is gone after it, and no note of an end is there

#### Scenario: An archive after a `/clear`

- **WHEN** the companion began while the process had S, S was cleared, T began after `/clear` and got the works of S, T ends with `other`, and B goes on
- **THEN** the server gets one leaving, for T

#### Scenario: An archive after two `/clear` that did not go through

- **WHEN** notes of S and of R, which was cleared after S, are there for the process of T, T ends with `other`, B goes on, and the server answers the first leaving with 500
- **THEN** the server gets a leaving for T, then one for R and then one for S, and the notes of S and of R are there

#### Scenario: The leaving of an archived session is not taken

- **WHEN** T ends with `other`, B goes on, and the server answers the leaving with 500, in another case not at all, and in a third no key is set
- **THEN** the server got one leaving in the first two cases and none in the third, the companion is gone, and `~/.hivemind` holds the files that it held before the end, but for the lock of the companion

#### Scenario: An archive while everything is off

- **WHEN** `take`, `remind` and `signs` are `false`, T ends with `other`, and B goes on
- **THEN** the server gets one leaving, for T, and nothing else

#### Scenario: An archive while the signs are on

- **WHEN** `signs` is `true`, a sign of T was taken, T ends with `other`, and B goes on
- **THEN** the server gets the sign `gone` of T, and then one leaving for T

### Requirement: A session whose bridge was stopped keeps its works

When the bridge is not there at the second look, the companion sends no leaving, takes the note of the end away and ends. Another process that has the number of the bridge is not the bridge.

#### Scenario: The bridge ends right after its session

- **WHEN** `signs` is `true`, a sign of T was taken, T ends with `other`, and B ends after the server got the sign `gone` of T
- **THEN** the server gets no leaving, the companion is gone, and no note of an end is there

#### Scenario: The bridge ends before its session

- **WHEN** B ends, and T then ends with `other`
- **THEN** the server gets no leaving, and the companion is gone

#### Scenario: Another process has the number of the bridge

- **WHEN** T ends with `other`, and at the second look a process that began at another moment has the number of B
- **THEN** the server gets no leaving

### Requirement: Only an end that the hook noted is taken for an archive

Without a note of its end the companion sends no leaving for a session, whatever became of its bridge.

#### Scenario: A process that is killed

- **WHEN** the process of T is killed with the signal 9 without a run of the hook, and B goes on
- **THEN** the server gets no leaving, and the companion is gone within 12 seconds

#### Scenario: A session through a bridge that is left at its prompt

- **WHEN** the hook runs for T with `prompt_input_exit`, the process of T ends, and B goes on
- **THEN** the server got one leaving, that of the hook

### Requirement: The hook notes that a session through a bridge ended

When the reason is `other`, the process of the session has the argument `--sdk-url`, a person opened the session and no record of a work names it, the hook writes a note of the end. The note gives the id of the session and which process it is, and nothing else. It is readable for the person alone. The hook sends no request, prints nothing and ends with 0, also when it could not write the note.

#### Scenario: What a note of an end holds

- **WHEN** T holds `move-the-button`, runs in the folder `/Users/ada/engine`, and the hook runs for T with `other`
- **THEN** the hook ends with 0 without an output, the server gets no request, `~/.hivemind/ended` has the mode 700 and holds one file with the mode 600, that file and its name give the id of T and the number and the begin of its process, and hold nothing beside these, such as `move-the-button`, `/Users/ada`, `other`, the key or the address of the server

#### Scenario: Ends without a note

- **WHEN** the hook runs with `other` for S, whose process does not have the argument, in other cases for T with `prompt_input_exit`, `clear`, `resume`, `logout`, `7` and a word that no documentation names as `reason` and without that field, for T with `CLAUDE_CODE_REMOTE=true`, and for T while the record of a work names it
- **THEN** each ends with 0 without an output, and no note of an end is there

#### Scenario: A note of an end that cannot be written

- **WHEN** `~/.hivemind/ended` is a file, and the hook runs for T with `other`
- **THEN** the hook ends with 0 without an output, and the server gets no request

### Requirement: A session that begins again takes the note of its end away

At each start of a session the hook takes each note of an end of that session away before it asks the server for anything, and no note of another session. So a session that comes back before the second look keeps its works.

#### Scenario: A session that comes back at once

- **WHEN** T ends with `other`, B goes on, and the hook runs for another process at a start of T before the second look, while the server does not answer `GET /works`
- **THEN** the server gets no leaving, and the companion of the process that ended is gone

#### Scenario: Whatever brought the start

- **WHEN** notes of the ends of two processes of T are there, and the hook runs at a start of T with `startup`, `resume`, `clear`, `compact`, `fork` and a word that no documentation names as `source`, and without that field, each in a case of its own
- **THEN** no note of an end is there

#### Scenario: Another session begins

- **WHEN** T ends with `other`, B goes on, and the hook runs at a start of S before the second look
- **THEN** the server gets one leaving, for T

## MODIFIED Requirements

### Requirement: Any other end of a session is no leaving

When the reason is another one, or is not there, the hook sends no request, prints nothing and ends with 0. So the works of a session that ended in such a way stay held, but for those of a session that was archived through its bridge, for which the companion sends the leaving.

#### Scenario: Other reasons

- **WHEN** the hook runs for S with `clear`, `resume`, `logout`, `other`, a word that no documentation names and `7` as `reason`, and without that field, each in a case of its own
- **THEN** each ends with 0 without an output, and the server gets no request

#### Scenario: A terminal that was closed

- **WHEN** S has a companion, the hook runs for S with `other`, the process of S ends, and the process that started it goes on
- **THEN** the companion is gone within 12 seconds, and the server gets no leaving

### Requirement: The hook does nothing else at the end of a session

At a `SessionEnd` the hook starts no companion and ends none, asks for no works, and keeps nothing on the computer, neither of the leaving nor of its failure. What it does at an end with `clear` is in the spec `following-a-cleared-session`, and is a note of the session and nothing else. At an end of a session through a bridge with `other` it writes the note of that end and nothing else.

#### Scenario: What an end leaves

- **WHEN** S has no companion, in another case has one, and the hook runs for S, each once while the server takes the leaving and once while it answers with 500
- **THEN** no process of `hivemind` runs after it that did not run before, the companion that was there is there, the server got no `GET /works`, and the folder that `HOME` names and the one for temporary files hold the files that they held, with their bytes

#### Scenario: An end by `/clear`

- **WHEN** S has a companion, in another case has none, and the hook runs for S with `clear` as `reason`
- **THEN** the companion that was there is there and no other process of `hivemind` runs after it, the server got no request of the hook, and the folder that `HOME` names holds the note of S in `~/.hivemind/cleared` beside the files that it held, and the one for temporary files the files that it held

#### Scenario: An end that is no leaving

- **WHEN** S has no companion, and the hook runs for S with `clear` as `reason`, and in another case with `prompt_input_exit` for a session that the record of a work names
- **THEN** no process of `hivemind` runs after it that did not run before

#### Scenario: An end through a bridge

- **WHEN** T has a companion, in another case has none, and the hook runs for T with `other` as `reason`
- **THEN** the companion that was there is there and no other process of `hivemind` runs after it, the server got no request of the hook, and the folder that `HOME` names holds the note of the end in `~/.hivemind/ended` beside the files that it held, and the one for temporary files the files that it held
