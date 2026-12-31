# telling-whether-a-session-works

## Purpose

States how a server learns that a session of Claude Code which a person attends lives, whether it works, asks something or waits for its person, and that its process is gone: when the companion of the session sends a sign, what the sign says, where the companion knows it from, and how a person turns the signs off.

A person attends a session that they opened at a terminal, and one with which they talk through a bridge, such as an app on another device. The companion is that of the spec `asking-while-a-session-is-open`, which has the round and the look every 10 seconds, and the hook of the spec `hook-of-claude-code` decides which sessions get one. A sign is the request `PATCH /sessions/<session>` with a state of the spec `requests-to-the-server`, which says what a server does with it. A sign was taken when the server answered it with a status from 200 to 299. The settings and the key are those of `settings-of-a-computer`, the record of a work is that of `taking-work`, and the hold of a work by a session is that of `holding-work`.

The list is what the program prints that `sessions` in the settings names, `claude agents --json` without it. For Claude Code it is a list in JSON with an object for each session, in which `pid` is the number of its process, `sessionId` the id of the session and `status` one of three words. `busy` says that a turn goes on or that something runs in the background that Claude started, `waiting` that something on the screen waits for the person, such as a question for a permission, and `idle` that the session waits for the next prompt.

In the scenarios the settings are complete, `take` is `false`, a key is set, the server and the program of the list are ones of the test, the server answers each sign with 204, S is the session `f06b9564-ce5c-4a33-83f4-94fa9bf3be6f`, R is the session `3a9c51de-7b1f-4a86-9d0e-5c2b8f7e6a14`, S is open with a companion, its process is one of the test that goes on, the list names that process with S and `idle`, and no record names either, unless a scenario says otherwise. A scenario of another spec that counts the requests of a companion, or that says the server gets none, holds with `"signs": false`.

## Requirements

### Requirement: The companion tells what the list says of its session

The companion sends a sign for the session that the list names with the process of the companion. The word of the list gives the state of the sign:

| `status` in the list | `state` in the sign |
| --- | --- |
| `busy` | `working` |
| `waiting` | `asking` |
| `idle` | `idle` |
| Another word, or none | `unknown` |

#### Scenario: Each word

- **WHEN** the list names the process of S with `busy`, `waiting`, `idle`, `resting`, `7` and without `status`, each in a case of its own
- **THEN** the first sign of S has the body `{"state":"working"}`, `{"state":"asking"}` and `{"state":"idle"}` in the first three cases, and `{"state":"unknown"}` in the others

#### Scenario: Other entries of the list

- **WHEN** the list names R with `busy` and another process before S, an entry with a `state` and no `pid`, one with a `pid` and no `sessionId`, and `7`
- **THEN** the server gets a sign of S with `{"state":"idle"}` and none of R

### Requirement: A change is told at the next look

At each look at which the process is there, the companion learns from the list how its session is, after the round when one is due. The first sign of a session comes at the first look at which the list names it. When the state is another than that of the last sign, the companion sends a sign at once. A change that falls into a round is told when the round ended. A state that came and went between two looks is told to nobody.

#### Scenario: A session is opened

- **WHEN** a companion begins, and the list names S from the start on, in another case from 5 seconds later on
- **THEN** the server gets the first sign of S within 5 seconds after the companion began, and in the other case within 17 seconds

#### Scenario: A turn begins, asks and ends

- **WHEN** a sign with `idle` was taken, and the list gives S `busy` from then on, `waiting` 30 seconds later, `busy` after 30 more and `idle` after another 30
- **THEN** the server gets the signs `working`, `asking`, `working` and `idle` of S in this order, each within 17 seconds after the change

#### Scenario: Nothing changes

- **WHEN** a sign with `working` was taken, and the list gives S `busy` for 200 seconds more
- **THEN** the server gets no sign in these 200 seconds

#### Scenario: A state between two looks

- **WHEN** a sign with `idle` was taken, and the list gives S `busy` for 4 seconds between two looks and `idle` again
- **THEN** the server gets no sign with `working`

#### Scenario: A round is due at the same look

- **WHEN** `take` is `true`, a round is due, the server has a work and the agent takes 8 seconds to end, and the state of S changed before the look, in another case while the agent runs
- **THEN** the server gets `session-started` of the work, and the sign of S with the new state within 5 seconds after it

### Requirement: A session that lives gives a sign every 5 minutes

When 300 seconds went by after a sign that was taken, the companion sends the next one at its next look, also when nothing changed. They are counted by the time of the day, and a time of the day that lies before the last sign ends them. So a computer that slept gives a sign at the first look after its sleep, when that lasted for as long.

#### Scenario: A session that stays as it is

- **WHEN** the list gives S `idle` for 700 seconds
- **THEN** the server gets three signs of S in this time, each with `{"state":"idle"}`, and between 300 and 317 seconds lie between two of them

#### Scenario: The computer slept

- **WHEN** a sign was taken, and at a look the time of the day is 3,600 seconds later than at the look before, in another case 3,600 seconds earlier
- **THEN** the server gets one sign of S at that look

### Requirement: The end of the process is told and not guessed

When a look finds that the process of the session is gone, the companion starts the program of the list once more. When the list names the session with no other process that is there, the companion sends a sign with `{"state":"gone"}`, once, whatever the server answers. It sends no sign after that look, and ends as the spec `asking-while-a-session-is-open` says. It tells the end only of a session for which it sent a sign before. How long a session has been silent never makes the computer send this sign.

#### Scenario: The process ends in the middle of a turn

- **WHEN** a sign with `working` was taken, and the process of S is killed with the signal 9, in another case ends by itself, and the list names it no more
- **THEN** the server gets one sign of S with `{"state":"gone"}` within 17 seconds, and nothing of S after it, and the companion is gone

#### Scenario: The session goes on in another process

- **WHEN** the process of S ends, and the list names S with another process, in another case with the process that ended alone
- **THEN** the server gets no `gone` of S in the first case and one in the other, and the companion is gone

#### Scenario: Both windows of a session are killed at once

- **WHEN** S is open in two processes with a companion each, both are killed between two looks, and the list still names both
- **THEN** the server gets `gone` of S, and both companions are gone

#### Scenario: A session that gave no sign

- **WHEN** the list never named the process of S, and the process ends
- **THEN** the server gets no request

#### Scenario: A list that does not come

- **WHEN** the process of S ends, and the program of the list ends with 1
- **THEN** the server gets no sign after that, and the companion is gone

#### Scenario: A session that says nothing for long

- **WHEN** the list gives S `busy` for 7,200 seconds, and the process is there
- **THEN** the server gets no `gone` of S

#### Scenario: The end is not taken

- **WHEN** the process of S ends, and the server answers the sign `gone` with 500, in another case not at all
- **THEN** the server got that sign once, and the companion is gone

#### Scenario: The end of a process that has a note

- **WHEN** a sign of S was taken, a note of the end of its process is there, as the spec `leaving-a-session` has it, the process ends, the one that started it goes on, and the server answers the sign `gone` with 500
- **THEN** the server gets that sign once and the leaving of S after it, and no other sign, and the companion is gone

### Requirement: The signs follow the session of the window

`/clear`, `/resume` and `/branch` put another session into the same process. At the next look the companion sends the sign of the session that the list then names. When the list names the one before with no process that is there, a sign with `{"state":"gone"}` for that one comes first.

#### Scenario: Another session in the window

- **WHEN** a sign of S was taken, and the list then names the process with R and `idle` and no longer names S
- **THEN** within 17 seconds the server gets `{"state":"gone"}` of S and then `{"state":"idle"}` of R, and no sign of S after that

#### Scenario: The earlier session goes on in another window

- **WHEN** a sign of S was taken, and the list then names the process with R, and S with another process
- **THEN** the server gets the sign of R, and no `gone` of S

### Requirement: Two windows on one session tell one state

A session can be open in two processes, each with a companion. The state of a sign is then `working` when the list gives `busy` for one of the processes of the session, else `asking` when it gives `waiting` for one, and else `idle` when it gives `idle` for one.

#### Scenario: One of two windows works

- **WHEN** the list names S with a second process, which has a companion too, and gives `idle` for the first and `busy` for the second, in another case `waiting` for the second, in a third a word that the companion does not know, and in a fourth `waiting` for the first and `busy` for the second
- **THEN** each sign of S from both companions has `working` in the first case, `asking` in the second, `idle` in the third, and `working` in the fourth

#### Scenario: One of two windows is closed

- **WHEN** S is open in two processes with a companion each, and one of them ends
- **THEN** the server gets no `gone` of S until the other one ends too

### Requirement: Only a session that a person attends gives signs

A session at a terminal and one through a bridge give signs. A run of `claude -p`, a session in the background and one in the cloud give none, because the hook starts no companion for them, although the list names them like the others.

#### Scenario: Which sessions give a sign

- **WHEN** the hook runs for a session at a terminal, for one with `--sdk-url` among the arguments of its process, for one of `claude -p`, for one in the background and for one with `CLAUDE_CODE_REMOTE=true`, and the list names each of them
- **THEN** the server gets signs of the first two, and none of the other three

### Requirement: The session of a work gives no signs

When a record names the process of the companion or its session, the companion sends no sign, because the watcher of the spec `watching-a-session` tells the server that this session lives. That holds also when a person resumes the session at a terminal after its work ended, for which no heartbeat comes. A record that cannot be read holds no sign back. An agent that opens the session of a work at a terminal can give it a companion before the record names it, and that companion can send signs until then.

#### Scenario: The session of a work with a companion

- **WHEN** the record of a work names the process of S, in another case its id, in both the companion begins after that, and the list names S with `busy`
- **THEN** the server gets no sign of S

#### Scenario: A record that comes later

- **WHEN** a sign of S was taken, the record of a work then names S, and the state changes, in another case the process of S ends
- **THEN** the server gets no sign after the record named S

#### Scenario: The session of a work that ended is resumed

- **WHEN** the record of a work names S and holds `session-ended`, and a person resumes S at a terminal, where it gets a companion
- **THEN** the server gets no sign of S

#### Scenario: A record that cannot be read

- **WHEN** a record of another work holds `{`
- **THEN** the server gets the sign of S

### Requirement: A sign says nothing but the session and its state

A sign holds beside the key the id of the session and its state. It has no word that a person or Claude wrote, no name of a work, no folder, no process, no time and nothing on what a session asks.

#### Scenario: A list that says more

- **WHEN** the list names S with `"name":"Move the button"`, `"cwd":"/Users/ada/engine"`, `"status":"waiting"` and `"waitingFor":"permission prompt"`, and S holds the work `move-the-button`
- **THEN** the body of the sign is `{"state":"asking"}`, and neither its path nor its headers hold any of these texts, the number of the process, a time, the version of `hivemind` or of the system, the name of the computer or the name of the account of the person

### Requirement: The signs do not hang on the taking of work

`take`, `concurrent`, `remind` and the pause between two rounds change nothing of the signs.

#### Scenario: A computer that takes no work

- **WHEN** `take` is `false`, in another case is `true` while the server named a pause of 600 seconds with `Retry-After` for the rounds, in a third is `true` while as many sessions are at work as `concurrent` says, and in a fourth `remind` is `false`, and the state of S changes
- **THEN** the server gets the sign within 17 seconds after the change

### Requirement: A person turns the signs off

While `signs` in the settings is `false`, no companion sends a sign and none starts the program of the list for one. A change of the setting holds from the next look on. After `hivemind hook remove` no sign is sent, and the end of a session is not told either.

#### Scenario: The setting

- **WHEN** a sign of S was taken, the person sets `signs` to `false`, the state changes and the process then ends, in another case the person sets `signs` to `true` again 60 seconds later while the process is there
- **THEN** from the first look after the setting was `false` on the server gets no sign and the program of the list is not started, and in the other case the server gets one within 12 seconds after it was `true`

#### Scenario: Another session while the signs are off

- **WHEN** a sign of S was taken, the person sets `signs` to `false`, the list then names the process with R and `idle` and no longer names S, and the person sets `signs` to `true` again
- **THEN** at the next look the server gets `{"state":"gone"}` of S and then `{"state":"idle"}` of R

#### Scenario: The hook is removed

- **WHEN** a sign of S was taken, `hivemind hook remove` runs, and the process of S ends 5 seconds later
- **THEN** the server gets no sign after the command ended, but one whose sending had begun before

### Requirement: A sign that was not taken is followed by one a minute later

When the server answers with another status than 200 to 299 or not at all, the next sign comes at the first look 60 seconds after it, with the state of that time, and none comes before it, neither for a change nor for another session in the window. The sign `gone` neither waits for that time nor begins one. The companion goes on whatever the server answers, and nothing of the session waits for a sign.

#### Scenario: A server that takes no signs

- **WHEN** the server answers each sign of S with 404, in other cases with 403, 409, 500, 302 and the address of a second server, or not at all, and the state changes every 20 seconds for 3 minutes
- **THEN** the companion is still there, between 60 and 90 seconds lie between two signs, and the second server gets nothing

#### Scenario: The server takes signs again

- **WHEN** the server answers a sign of S with 500 and then takes signs, and 5 seconds after that answer the state changes, in another case the list names the process with R, and S with another process
- **THEN** the next sign comes between 60 and 90 seconds after the first and has the new state, in the other case it is the one of R

#### Scenario: The end comes right after a sign that was not taken

- **WHEN** the server answers a sign of S with 500, and the process of S ends 5 seconds later
- **THEN** the server gets `{"state":"gone"}` of S within 17 seconds after the end

#### Scenario: An end that is not taken, and another session in the window

- **WHEN** a sign of S was taken, the list then names the process with R, and the server answers `gone` of S with 500
- **THEN** the server gets the sign of R within 5 seconds after that answer

#### Scenario: Nobody waits for a sign

- **WHEN** the server answers no sign, and the hook runs for S at a start and at an end of the session
- **THEN** each hook ends in the time in which it ends with `"signs": false`, give or take 1 second

### Requirement: Without a usable list nothing is told

When the program of the list cannot be started, ends with another status than 0, still runs after 10 seconds, prints no list in JSON, or names no session with the process of the companion, the companion sends no sign and looks at the list again at its next look. It does not say of a session that it lives when it knows this of the process alone, because the window can hold another session by then. A program that still runs after the 10 seconds is ended, with what it started.

#### Scenario: Each fault of the list

- **WHEN** the program of the list does not exist, ends with 1, starts a second program and runs on with it, prints `{`, prints `[]`, and names the process without a `sessionId`, each in a case of its own, and does as it should after 60 seconds
- **THEN** the server gets no sign of S in these 60 seconds and one within 22 seconds after them, the companion is the one that it was, and neither the program nor the second one is left

#### Scenario: A fault after a sign

- **WHEN** a sign of S was taken, and the program of the list then ends with 1 for 400 seconds, in another case prints `[]`, while the process of S is there
- **THEN** the server gets no sign of S in these 400 seconds

### Requirement: The companions of a computer read the list together

A companion goes by what another companion read when the program of that reading was started at most 5 seconds before and the reading names the process of the companion. Else it starts the program itself. So while one list names them all, the program runs about every 5 seconds at most, and not once in 10 seconds for each open session. What was read is kept in a file of `~/.hivemind` that this person alone can read. It holds the number of the process, the id and the state of each session, and nothing else of the list. The reading at the end of a process is always one of its own.

#### Scenario: Eight open sessions

- **WHEN** eight sessions are open with a companion each, whose first looks lie 1 second apart, the list names them all, and a minute goes by
- **THEN** the program of the list was started between 6 and 13 times in that minute, and the server has a sign of each of the eight

#### Scenario: A reading that is too old

- **WHEN** the file of the reading was read 9 seconds before a look and gives S `idle`, and the list gives S `busy` at the look
- **THEN** the server gets `working` of S

#### Scenario: The reading at the end

- **WHEN** a sign of S was taken, the process of S ends, the file of the reading was read 1 second before the next look and names S with a second process that is there, and the list names that process with R
- **THEN** the server gets `gone` of S

#### Scenario: A person with two folders of Claude Code

- **WHEN** two sessions are open, and the program of the list names for each of the two companions the session of that one alone
- **THEN** the server gets the signs of both

#### Scenario: What was read cannot be used

- **WHEN** the file of the reading holds `{`, in other cases says that it was read 1 hour later than now, or cannot be written
- **THEN** the server gets the sign of S within 12 seconds

#### Scenario: What is kept

- **WHEN** the list names S with `"name":"Move the button"`, `"cwd":"/Users/ada/engine"`, `"kind":"interactive"`, `"startedAt":1798589931781`, `"status":"waiting"` and `"waitingFor":"permission prompt"`
- **THEN** no file of `~/.hivemind` holds the name, the folder, `interactive`, `1798589931781` or `permission prompt` after the sign, and the file of the reading can be read and written by its owner alone

### Requirement: What became of the last sign is kept

After each sign, and after each look at which it could send none for want of the settings, the key or the list, the companion writes the time and what it met into a file of `~/.hivemind`, which all companions of the computer share. It holds neither the key nor a word that the server or the list gave. When it cannot be written, the signs go on. The spec `hook-of-claude-code` says how a person reads it.

#### Scenario: The file cannot be written

- **WHEN** no file of `~/.hivemind` can be written from the first sign on, and the state changes
- **THEN** the server gets the sign of the change

#### Scenario: What the file holds

- **WHEN** the server answers a sign of S with 500 and the body `{"error":"unknown path"}`, in another case the program of the list ends with 1 after it printed `Move the button`
- **THEN** the files of `~/.hivemind` but that of the key hold neither `k-3f9a`, which is the key, nor `unknown path` nor `Move the button`

### Requirement: The settings and the key are read anew at each look

A change of them holds from the next look on, for each companion, and no session is opened again for it. While the settings or the key are missing or cannot be used, the companion sends no sign, starts no program for one, and goes on.

#### Scenario: A computer that is not set up

- **WHEN** there is no settings file, in other cases the settings hold a key that does not exist, and no key is set, and the person puts that right after 60 seconds
- **THEN** the server gets no request before that, the program of the list is not started before it, and the server gets a sign of S within 12 seconds after it

#### Scenario: Another server, key and list

- **WHEN** a sign of S was taken, the settings get another `server` and another `sessions`, `hivemind key set` gets `k-77b2`, and the state that the new list gives is another one
- **THEN** the next sign goes to the new server with `k-77b2` and has the state of the new list, and the server before gets no sign of it
