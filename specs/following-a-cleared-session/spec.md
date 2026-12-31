# following-a-cleared-session

## Purpose

States how the works that a session of Claude Code holds pass on to the one that follows it after `/clear`, and what the later session is told of it.

A person gives `/clear` at the prompt, or `/new` or `/reset`, which are other names of it. Claude Code ends the session, and begins another one with a new id and an empty conversation in the same process. It runs its hooks of the event `SessionEnd` with `"reason":"clear"` in their input and the id of the earlier session, waits for them, and then runs those of the event `SessionStart` with `"source":"clear"` and the id of the later one. Nothing in the input of the second names the earlier session. When a second `/clear` is given while the hook of the first start still runs, Claude Code runs the hook of the end for the session in between and ends the one that runs. The earlier conversation stays, and a person can resume it under its id, at the same terminal or at another one.

The hook is `hivemind hook run`, as the spec `hook-of-claude-code` has it in the settings of Claude Code for both events. A session that a person opened is one for which the hook starts a companion, or finds one there. The record of a work names a session as the spec `holding-work` says it. A following is the request `PATCH /sessions/<session>` with the earlier sessions of the spec `requests-to-the-server`, which says what the server does with it. The reminder, its line T and its line for works that were not read are those of the spec `telling-a-session-its-works`. The settings and the key are those of `settings-of-a-computer`.

A note is a file in the folder `~/.hivemind/cleared`. It stands for one session that was cleared, and for the process in which that was.

In the scenarios the settings are complete, a key is set, and the server is one that the test starts. S is the session `f06b9564-ce5c-4a33-83f4-94fa9bf3be6f`, R is `1c9d2e7a-40b8-4f5e-9a61-7d3b0c2f8e15` and U is `5e8a3b1d-72c4-4d09-b6f3-0a9c8d7e6f21`. A person opened S at a terminal, and no record names one of the three. "S is cleared" means that the hook runs with S in `CLAUDE_CODE_SESSION_ID` and with `{"hook_event_name":"SessionEnd","reason":"clear"}`, and "R begins after `/clear`" that it runs with R there and with `{"hook_event_name":"SessionStart","source":"clear"}`, both with the other fields that Claude Code gives and for the same process, unless a scenario says otherwise.

## Requirements

### Requirement: The server is told which session follows a cleared one

When a session begins after `/clear`, the hook sends one following for it that names the sessions of which a note of its process is there. It does so for each session that was cleared, because the computer does not know whether one holds a work. When the answer gives the list of works, the reminder tells the works of that list, the terminal is told from it as the spec `telling-a-terminal-the-work` says, and the hook asks for none with `GET /works`.

#### Scenario: A session after `/clear`

- **WHEN** S is cleared, and R begins after `/clear`, once while the server answers the following with `move-the-button` as `yours` and once with nothing in the three lists
- **THEN** the server gets each time one following of R that names S, and no `GET /works`, the hook ends with 0, and the reminder has under `Held by this session:` the entry of `move-the-button` in the first case and `  none` in the second

#### Scenario: A session through a bridge

- **WHEN** both runs of the hook have `CLAUDE_CODE_SESSION_ATTENDED=0` and are for a process with the argument `--sdk-url`
- **THEN** the server gets one following of R that names S

#### Scenario: One `/clear` after the other

- **WHEN** S is cleared, R begins after `/clear`, R is cleared, and U begins after `/clear`, and the server answers each following with a list
- **THEN** the server gets a following of R that names S alone, and then one of U that names R alone

#### Scenario: The terminal shows the work that passed on

- **WHEN** `HANJI_HOLDER` is the path of a program that writes down its standard input, S is cleared, and R begins after `/clear`, once while the server answers the following with `move-the-button` and the request `Move it` as `yours`, and once with nothing in the three lists
- **THEN** the program ran at no `/clear` and once at each start, and got `Move it` as `asked` and `move-the-button` as `place` in the first case and two empty texts in the second

### Requirement: A following names at most 50 sessions

When more than 50 notes of its process are there, the following names the 50 sessions that were cleared last, and the reminder speaks of these alone. The notes of the others stay as they are, whatever the answer is. So the next session that begins after `/clear` in that process names them, once the notes of later ones are gone.

#### Scenario: 51 notes

- **WHEN** 51 sessions were cleared one after the other in the process and each has its note, R begins after `/clear`, the server answers with a list, in another case with 409 and in a third with 500, and then R is cleared and U begins after `/clear`
- **THEN** the following of R names each time the last 50 of the 51, its reminder does not hold the first eight characters of the first one, the note of the first one is there after it, the following of U names that first one and R in the first two cases, and in the third R and the last 49 of the 51

#### Scenario: 50 notes

- **WHEN** 50 sessions were cleared one after the other in the process, and R begins after `/clear`
- **THEN** the following of R names each of them

### Requirement: A session is told where the works come from that passed on to it

When the answer to the following gives works that the later session holds, and every place was read, the reminder begins with one line that names each earlier session by the first eight characters of its id and says that the later one holds the works that these held. When the later session holds nothing, the line is not there.

#### Scenario: A session that held a work

- **WHEN** S is cleared, R begins after `/clear`, and the answer to the following gives `move-the-button` as `yours`, one work as `others` and none as `free`
- **THEN** the reminder is the line `` This session follows f06b9564 after `/clear`, and holds the works that f06b9564 held. ``, T with the time right before the following, `Held by this session:`, the entry of `move-the-button`, and the line on the others with 1 and 0

#### Scenario: Two sessions of which one held a work

- **WHEN** notes of S and of R are there for the process, U begins after `/clear`, and the answer gives `move-the-button` as `yours`
- **THEN** the first line of the reminder is `` This session follows f06b9564 and 1c9d2e7a after `/clear`, and holds the works that they held. ``

#### Scenario: A session that held nothing

- **WHEN** S is cleared, R begins after `/clear`, and the answer gives nothing as `yours`
- **THEN** the reminder begins with T and does not hold `f06b9564`

### Requirement: The hook keeps a note of a session that a person cleared

When the input of the hook says `SessionEnd` and `clear`, the hook writes a note of the session that `CLAUDE_CODE_SESSION_ID` names. The note holds the id of the session and which process it is, and nothing else. It is readable for the person alone. The hook then ends with 0, prints nothing, and sends no request. It does so also when it could not write the note.

#### Scenario: What a note holds

- **WHEN** S holds `move-the-button`, runs in the folder `/Users/ada/engine`, and is cleared
- **THEN** the hook ends with 0 without an output, the server gets no request, `~/.hivemind/cleared` has the mode 700 and holds one file with the mode 600, that file and its name give the id of S, the number and the begin of the process and the boot of the computer, and hold nothing beside these, such as `move-the-button`, `/Users/ada`, `clear`, the key or the address of the server

#### Scenario: A server that does not answer

- **WHEN** the server takes each connection and never answers, and S is cleared
- **THEN** the hook ends within 1 second

#### Scenario: A note that cannot be written

- **WHEN** `~/.hivemind/cleared` is a file, and S is cleared
- **THEN** the hook ends with 0 without an output, and the server gets no request

### Requirement: Only a session that a person opened is followed

The hook keeps no note of a session that no person opened, of one with `CLAUDE_CODE_REMOTE` as `true`, and of one that the record of a work names. It sends no following for a later session that is one of these.

#### Scenario: Ends that leave no note

- **WHEN** S is cleared with `CLAUDE_CODE_SESSION_ATTENDED=0` for a process without the argument `--sdk-url`, in another case with `CLAUDE_CODE_REMOTE=true`, and in a third while the record of a work names S
- **THEN** each ends with 0 without an output, and no note is there

#### Scenario: Later sessions that follow none

- **WHEN** S is cleared, and R begins after `/clear` with `CLAUDE_CODE_SESSION_ATTENDED=0` for a process without the argument `--sdk-url`, in another case with `CLAUDE_CODE_REMOTE=true`, and in a third while the record of a work names R
- **THEN** the server gets no following

### Requirement: Nothing but `/clear` makes one session follow another

The hook keeps no note at an end with another reason than `clear`, and sends no following at a start with another source than `clear` or without one, also while a note is there.

#### Scenario: Other ends

- **WHEN** the hook runs for S at an end with `prompt_input_exit`, `resume`, `logout` and `other` as `reason`, and without that field, each in a case of its own
- **THEN** no note is there

#### Scenario: Other starts

- **WHEN** S is cleared, and the hook runs for the same process with R and with `startup`, `resume`, `compact`, `fork` and a word that no documentation names as `source`, and without that field, each in a case of its own
- **THEN** the server gets one `GET /works` of R each time and no following, and the note of S is there after it

### Requirement: A note stays until the server took or refused the following

The hook takes the notes of the sessions that a following named away when the answer gives a list for which every place was read, and also after an answer with 409, and those notes alone. After a 409 it does so only when it has read the works, or could not. So a hook that is ended before leaves the notes, and the next session is told what this one was not. A note that was written anew since the hook read it, because its session was resumed and cleared once more, stays. After every other end of a following they stay, and the next session that begins after `/clear` in that process names their sessions too, beside the one that was cleared last. A later session is never among those that its own following names.

#### Scenario: A following that was taken

- **WHEN** S is cleared, R begins after `/clear`, and the server answers with a list without `notRead`
- **THEN** no note is there

#### Scenario: A following that was refused

- **WHEN** notes of S and of R are there for the process, U begins after `/clear` while the server answers with 409, and then U is cleared, and a further session begins after `/clear` while the server answers with `move-the-button` as `yours`
- **THEN** the following of U names S and R, no note is there after it, the following of the further session names U alone, and the reminder of that session holds neither `f06b9564` nor `1c9d2e7a`

#### Scenario: Followings that were neither taken nor refused

- **WHEN** S is cleared, R begins after `/clear` while the server answers the following with 500, in other cases with 401, 403 and 404, with 307 and an address, with 200 and `{}`, with a list that has `["Acme"]` as `notRead`, by closing the connection, and not at all, and in a last one while the settings hold a key that does not exist and are put right after it, and then R is cleared and U begins after `/clear`
- **THEN** the following of U names S and R

#### Scenario: A second `/clear` while the first start waits

- **WHEN** S is cleared, R begins after `/clear`, and while its hook waits for the server R is cleared, that hook is ended with the signal 15, and U begins after `/clear`
- **THEN** the following of U names S and R

#### Scenario: An answer after the second `/clear`

- **WHEN** S is cleared, R begins after `/clear`, R is cleared while its hook waits for the server, and the server then answers that hook with a list
- **THEN** the note of S is gone, that of R is there, and the following of U, which begins after `/clear`, names R alone

#### Scenario: A refusal after the second `/clear`

- **WHEN** S is cleared, R begins after `/clear`, R is cleared while its hook waits for the server, and the server then answers that hook with 409
- **THEN** the note of S is gone, and that of R is there

#### Scenario: The hook is ended after a refusal

- **WHEN** S is cleared, R begins after `/clear`, the server answers its following with 409 and the `GET /works` after it not at all, and that hook is ended with the signal 15 while it waits for the works, and then R is cleared and U begins after `/clear` while the server answers with 409
- **THEN** the following of U names S and R, and the first line of its reminder holds `f06b9564` and `1c9d2e7a`

#### Scenario: The earlier session is cleared once more meanwhile

- **WHEN** S is cleared, R begins after `/clear`, and while its hook waits for the server S is resumed and cleared again in the same process, and the server then answers that hook with a list, in another case with 409, and U begins after `/clear`
- **THEN** the following of U names S

#### Scenario: A second `/clear` before the first start looked for notes

- **WHEN** S is cleared, R begins after `/clear`, R is cleared before the hook of its start looked for notes, that hook goes on and gets a list from the server, and U begins after `/clear`
- **THEN** the following of R names S alone, the note of R is there after it, and the following of U names R alone

### Requirement: A cleared session that starts again is followed no more

At each start of a session with another source than `clear` or without one, the hook takes the notes of that session away before it does anything else, whichever process they name and whoever opened the session. It does so not in the cloud. So a session that goes on keeps what it holds. After `/clear` it leaves a note of the session itself, which can only come from a `/clear` after that start.

#### Scenario: The earlier conversation is resumed

- **WHEN** S is cleared, R begins after `/clear` while nothing listens at the address, S starts with `resume` in another process, in other cases with `startup`, with `compact` and without a source there, in one more with `resume` in the same process, and in a last one with `CLAUDE_CODE_SESSION_ATTENDED=0` in another process without the argument `--sdk-url`, and then R is cleared and U begins after `/clear` in the first process
- **THEN** the following of U names R alone each time

### Requirement: A note counts for its own process alone

A following names the sessions of notes that stand for the process of the later session. A process that got the number of an earlier one is another process. A file in the folder that is no note counts as none and stays.

#### Scenario: Two terminals

- **WHEN** S is cleared in one process and R in another one, and then U begins after `/clear` in the first, and a further session in the second
- **THEN** the following of U names S alone, and that of the further session R alone

#### Scenario: The number of a process that is gone

- **WHEN** the one note that is there names S, the number of the process of R and another begin, in another case that number, that begin and another boot of the computer, and R begins after `/clear`
- **THEN** the server gets no following, and that note is gone

#### Scenario: Another file in the folder

- **WHEN** `~/.hivemind/cleared` holds a file `readme` with the text `x` beside the note of S, and R begins after `/clear`
- **THEN** the following names S alone, and that file is there after it

### Requirement: The notes of a process that is gone are taken away

At a start after `/clear` the hook takes away each note whose process is gone, also when it sends no following, and also a note that was not written whole, whose name says which process it is for. It leaves the notes of other processes that are there.

#### Scenario: A note that was not written whole

- **WHEN** an empty file has the name of a note of a process that is gone, and R begins after `/clear`
- **THEN** that file is gone

#### Scenario: Notes that were left behind

- **WHEN** a note stands for a process that is gone, one for another process that is there, and one for the process of R, and R begins after `/clear` while the server answers with 500
- **THEN** the first note is gone, and the other two are there

#### Scenario: Nothing to follow

- **WHEN** the one note that is there stands for a process that is gone, and R begins after `/clear`
- **THEN** no note is there, and the server gets no following

### Requirement: The works are read also when the following gave no list

When the answer to the following gives no list, the hook asks with one `GET /works` in what is left of the 5 seconds, and the reminder tells the works of that answer, or that they were not read. A following that got no answer within the 5 seconds leaves nothing, and no `GET /works` is sent then. What the person has to mend is told from the answer to `GET /works` alone, as the spec `telling-a-person-what-to-mend` says.

#### Scenario: A key that the server does not take

- **WHEN** S is cleared, and R begins after `/clear` while the server answers each request with 401, in other cases the following with 401, with 404 and with 307 and an address and `GET /works` with a list, and in a last one while it never answers
- **THEN** the output of the hook holds the notice for the person once in the first case, which says that the server does not take the key, and none in the others

#### Scenario: An answer without a list

- **WHEN** S is cleared, and R begins after `/clear` while the server answers the following with 404, in other cases with 401, 403, 409 and 500, with 200 and `{}`, with 307 and an address, and by closing the connection, and answers `GET /works` with `paint-the-door` as `yours`
- **THEN** the hook ends each time with 0, the server gets one following and then one `GET /works` of R, and the reminder has T with the time right before the `GET /works` and the entry of `paint-the-door`

#### Scenario: No answer

- **WHEN** S is cleared, and R begins after `/clear` while the server never answers
- **THEN** the server gets one following and no `GET /works`, and the reminder ends with the line for works that were not read, which says that the server gave no answer within 5 seconds

#### Scenario: Neither answer gives a list

- **WHEN** S is cleared, and R begins after `/clear` while the server answers each request with 500
- **THEN** the server gets one following and one `GET /works`, and the reminder ends with the line for works that were not read, which holds `500`

### Requirement: Works that were not passed on are told as such

When the server did not say that it passed the works on, the reminder begins with one line. The line names each earlier session by the first eight characters of its id. It says that its works were not passed on after an answer with 404 or 409 and when the hook could send no request, and that it is not known whether they were in every other case, one in which places were not read among them. It then says why, and that a work which `hivemind work list` gives to one of these sessions is taken over with `hivemind work claim` and `--said` when the person asks for it by its name. When there is no settings file, when no key is set, and when the hook does not know for which session it runs, the line is not there.

#### Scenario: The server does not take it

- **WHEN** S is cleared, and R begins after `/clear` while the server answers the following with 404, in other cases with 401, 403, 409 and 500, with 200 and `{}`, with 307 and an address, and by closing the connection
- **THEN** the first line of the reminder holds each time `f06b9564`, what happened, `hivemind work list`, `hivemind work claim` and `--said`, says that a work is taken over when the person asks for it by its name, and says that the works were not passed on after 404 and 409, and that it is not known in the other cases

#### Scenario: A server that cannot be reached

- **WHEN** S is cleared, and R begins after `/clear` while nothing listens at the address, in another case while the server never answers, and in a third while the settings hold a key that does not exist
- **THEN** the hook ends with 0, and the reminder is that line, which says in the first two cases that it is not known whether the works were passed on and in the third that they were not, and the line for works that were not read

#### Scenario: Places that were not read

- **WHEN** the answer to the following gives `move-the-button` as `yours` and `["Acme"]` as `notRead`
- **THEN** the server gets no `GET /works`, and the reminder is that line, which says that it is not known whether the works were passed on, and then T, the entry of `move-the-button`, the line on the others and the one on the places that are missing

#### Scenario: Two earlier sessions

- **WHEN** notes of S and of R are there for the process, and U begins after `/clear` while the server answers with 404
- **THEN** the first line of the reminder holds `f06b9564` and `1c9d2e7a`

#### Scenario: A computer that is not set up

- **WHEN** there is no settings file, in another case no key is set, S is cleared, and R begins after `/clear`
- **THEN** the reminder is the line for works that were not read alone, and the server gets no request

#### Scenario: A session that is not known

- **WHEN** S is cleared, the hook runs with `7` in `CLAUDE_CODE_SESSION_ID` and with `clear` as `source`, and R begins after `/clear` after it
- **THEN** the first of the two reminders is the line for works that were not read alone, the server gets no request at the first start, and the following of R names S

### Requirement: A session whose earlier one is not known is told so

When a session begins after `/clear` and no note of its process is there, the hook sends no following and asks with one `GET /works`. The reminder begins with one line that says that `hivemind` has no note of the session before `/clear`, that the works of that one were not passed on, that `hivemind hook add` puts the hook in that keeps one, that none is kept of a session that `hivemind` started for a work, and that a work is taken over when the person asks for it by its name. When there is no settings file, and when no key is set, the line is not there.

#### Scenario: No note

- **WHEN** R begins after `/clear` while `~/.hivemind/cleared` is not there, in another case is a file, and in a third holds the note of another process that is there
- **THEN** the hook ends each time with 0, the server gets one `GET /works` of R and no following, and the reminder is one line and then T and the works that the answer gives, and that line says that there is no note of the session before, that its works were not passed on, that `hivemind hook add` puts the hook in that keeps one, that none is kept of a session that `hivemind` started for a work, and that `hivemind work claim` with `--said` takes a work over when the person asks for it by its name

#### Scenario: No note on a computer that is not set up

- **WHEN** there is no settings file, in another case no key is set, and R begins after `/clear` without a note
- **THEN** the reminder is the line for works that were not read alone

### Requirement: The settings of the telling and of the taking change nothing of a following

The hook keeps the note and sends the following also while `remind` is `false` and while `take` is `false`. While `remind` is `false` it gives the session no text, whatever the answer to the following is.

#### Scenario: Both are off

- **WHEN** `remind` and `take` are `false`, S is cleared, and R begins after `/clear` while the server answers the following with a list, in other cases with 404, 409 and 500, and in a last one not at all
- **THEN** the server gets one following of R that names S and no `GET /works`, the hook ends with 0 without an output, and a program that `HANJI_HOLDER` names does not run

### Requirement: No command passes works on

`hivemind` sends a following from its hook alone, at a start after `/clear`. No command of `hivemind work`, no companion and no watcher sends one. The hook takes the event, the source, the session and the process from its input and its environment, and cannot tell a program of the same person that hands it these from Claude Code.

#### Scenario: Commands and a companion while a note is there

- **WHEN** S is cleared, and in R each command of `hivemind work` is given, `hivemind hook show`, `hivemind hook add` and `hivemind hook remove` run, and in another case the companion of the process goes on for 45 seconds
- **THEN** the server gets no following

### Requirement: The key stands in no output of the hook after a `/clear`

Neither the standard output nor the standard error of the hook holds the key at a start after `/clear`.

#### Scenario: A refusal and no server

- **WHEN** the key is `k-3f9a`, S is cleared, and R begins after `/clear` while the server answers with 401 and `k-3f9a` in its body, and in another case while it cannot be reached
- **THEN** `k-3f9a` stands neither in the standard output nor in the standard error of the hook
