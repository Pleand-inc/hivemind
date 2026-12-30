# telling-a-session-its-works

## Purpose

States what a session of Claude Code is told of the record of works at each start: the works that it holds, those that were let go of when its person left it, and how many others there are.

A start of a session is the event `SessionStart` of Claude Code. It comes when a session begins, when it is resumed, when it is branched off another one, and after `/clear` and a compaction. After `/clear` and in a branch the session has a new id. In a branch it holds nothing of what the one before held, and the spec `following-a-cleared-session` says how the works pass on after `/clear`. The hook of the spec `hook-of-claude-code`, `hivemind hook run`, runs at each start and does the telling, beside what that spec says of it.

The record, a work, its name, its holder, its request with the parts, the groups `yours`, `others` and `free`, the field `wasYours` and `notRead` are those of the spec `requests-to-the-server`. A work that was let go of is one of `free` whose `wasYours` is `true`. The entry of a work, the lines `Held by this session:` and `Held by no session:`, and the name of a session at the server are those of the spec `holding-work`. The settings and the key are those of `settings-of-a-computer`. A session that a person opened is one for which the hook starts a companion, or finds one there. The reminder is the text that the hook hands to Claude Code for the session. Claude Code puts it into the conversation, where the reminders of earlier starts stay.

In the scenarios `/opt/hivemind` is the program, the settings are complete, a key is set, the server is one that the test starts, S is the session `f06b9564-ce5c-4a33-83f4-94fa9bf3be6f`, which a person opened and whose id is `CLAUDE_CODE_SESSION_ID`, W is the work `0b7c1f0e-5d0a-4c39-9a55-2f6f1c0a7e11` that was handed over, the companion of S begins, and it is 03:12:05 UTC on 2026-12-30, unless a scenario says otherwise. T is the line

```
The record of works, as hivemind read it at 2026-12-30T03:12:05Z for this session. It replaces what an earlier text of this kind in this conversation says.
```

## MODIFIED Requirements

### Requirement: A session that a person opened is told at each start which works it holds

The hook asks the server with one `GET /works` that names the session, and tells the session the line T with the time in UTC right before that request, the line `Held by this session:`, and under it the entry of each work of `yours` as `hivemind work list` prints it, in the order of the answer, or `  none`. It does so whatever brought the start. After `/clear` the answer to a following, as the spec `following-a-cleared-session` has it, takes the place of the one to `GET /works` when it gives the list, and the time in T is then the one right before the following.

#### Scenario: A session that holds two works

- **WHEN** the answer gives as `yours` `oil-the-lift` without another value and then `move-the-button` with the organisation `Acme`, the request `Move it, and look at the phone`, the parts `Move it`, which is done, and `Look at the phone`, which is not, and `a`, `b`, `c` and `d` as `what`, `progress`, `waits` and `next`, three works as `others` and one as `free`, and the hook runs
- **THEN** it ends with 0, and the reminder is T and

```
Held by this session:
  oil-the-lift
  move-the-button
    organisation: Acme
    request: Move it, and look at the phone
    part 1, done: Move it
    part 2, not done: Look at the phone
    what: a
    progress: b
    waits: c
    next: d
Held by other sessions: 3. Held by no session: 1. None of these is a work of this session, and `hivemind work list` prints them.
```

#### Scenario: A session that holds nothing

- **WHEN** the answer gives nothing as `yours`, two works as `others` and nothing as `free`
- **THEN** the reminder is T, `Held by this session:`, `  none` and the line on the others with 2 and 0

#### Scenario: Works with branches and without an organisation

- **WHEN** the answer gives as `yours` a work with `null` as `organisation`, and with the branch `feat/move` of `engine` and the pull request 12
- **THEN** the lines under its name are `    without an organisation` and `    branch: engine:feat/move #12`, as `hivemind work list` prints them for the same answer

#### Scenario: An answer that takes its time

- **WHEN** the server answers 4 seconds after the request arrived
- **THEN** the time in T is at most 1 second after the one at which the hook began, when the companion began at once

#### Scenario: Each thing that brings a start

- **WHEN** the hook runs with `startup`, `resume`, `clear`, `compact`, `fork` and a word that no documentation names as `source` in its input, and in another case with a closed standard input, while S holds `move-the-button`
- **THEN** the server gets one `GET /hivemind/works` with S as the session each time, and each reminder holds the entry of `move-the-button`

#### Scenario: The session after `/clear`

- **WHEN** S held `move-the-button` and was cleared, the hook runs for the same process with `clear` as `source` and another id in `CLAUDE_CODE_SESSION_ID`, and the server answers the following of that id with `paint-the-door` as `yours`
- **THEN** the server gets no `GET /works`, the time in T is the one right before the following, and the reminder has the entry of `paint-the-door` under `Held by this session:` and does not hold `move-the-button`

#### Scenario: A session through a bridge

- **WHEN** the hook runs with `CLAUDE_CODE_SESSION_ATTENDED=0` for a process with the argument `--sdk-url`, and S holds `move-the-button`
- **THEN** the reminder holds the entry of `move-the-button`

#### Scenario: A computer that takes no work

- **WHEN** `take` is `false`, in another case the companion of S is there already, and in a third the folder of the settings does not exist
- **THEN** the reminder says each time which works S holds

