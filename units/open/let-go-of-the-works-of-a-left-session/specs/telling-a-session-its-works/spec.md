# telling-a-session-its-works

## Purpose

States what a session of Claude Code is told of the record of works at each start: the works that it holds, those that were let go of when its person left it, and how many others there are.

A start of a session is the event `SessionStart` of Claude Code. It comes when a session begins, when it is resumed, when it is branched off another one, and after `/clear` and a compaction. After `/clear` and in a branch the session has a new id, and holds nothing of what the one before held. The hook of the spec `hook-of-claude-code`, `hivemind hook run`, runs at each start and does the telling, beside what that spec says of it.

The record, a work, its name, its holder, its request with the parts, the groups `yours`, `others` and `free`, the field `wasYours` and `notRead` are those of the spec `requests-to-the-server`. A work that was let go of is one of `free` whose `wasYours` is `true`. The entry of a work, the lines `Held by this session:` and `Held by no session:`, and the name of a session at the server are those of the spec `holding-work`. The settings and the key are those of `settings-of-a-computer`. A session that a person opened is one for which the hook starts a companion, or finds one there. The reminder is the text that the hook hands to Claude Code for the session. Claude Code puts it into the conversation, where the reminders of earlier starts stay.

In the scenarios `/opt/hivemind` is the program, the settings are complete, a key is set, the server is one that the test starts, S is the session `f06b9564-ce5c-4a33-83f4-94fa9bf3be6f`, which a person opened and whose id is `CLAUDE_CODE_SESSION_ID`, W is the work `0b7c1f0e-5d0a-4c39-9a55-2f6f1c0a7e11` that was handed over, the companion of S begins, and it is 03:12:05 UTC on 2026-12-30, unless a scenario says otherwise. T is the line

```
The record of works, as hivemind read it at 2026-12-30T03:12:05Z for this session. It replaces what an earlier text of this kind in this conversation says.
```

## ADDED Requirements

### Requirement: A session is told how to claim the works that were let go of

When the answer has works that were let go of, the reminder has under the works that the session holds the line L, and under it one line for each of them, in the order of the answer, with two spaces and the command that claims it: `hivemind work claim`, the name, and the option that names its organisation when the answer says of which one the work is. A shell reads the command as it is meant: the name of an organisation stands in it as one word, and a name of a work that begins with a hyphen stands at the end behind `--`. Without such a work the reminder has no line L. The line L is

```
Let go of when the person left this session, and held by no session now. A claim holds one again:
```

#### Scenario: A session that is resumed

- **WHEN** the answer gives nothing as `yours`, two works as `others`, and as `free` `oil-the-lift` with `"wasYours":true`, `paint-the-door` without that field, and `move-the-button` with `"wasYours":true`, the organisation `Lifts & Sons`, a request and `next`, and the hook runs for S
- **THEN** the reminder is T and

```
Held by this session:
  none
Let go of when the person left this session, and held by no session now. A claim holds one again:
  hivemind work claim oil-the-lift
  hivemind work claim move-the-button --organisation 'Lifts & Sons'
Held by other sessions: 2. Held by no session, beside the ones above: 1. None of these is a work of this session, and `hivemind work list` prints them.
```

#### Scenario: A work without an organisation beside one that the session holds

- **WHEN** the answer gives `paint-the-door` as `yours`, and as `free` `oil-the-lift` with `"wasYours":true` and `null` as `organisation`
- **THEN** the entry of `paint-the-door` stands under `Held by this session:`, and under it L and `  hivemind work claim oil-the-lift --without-organisation`

#### Scenario: Names that a shell or the command would read otherwise

- **WHEN** the answer gives as `free` with `"wasYours":true` `oil-the-lift` with the organisation `Ada's $HOME`, and `-a` with the organisation `Acme`
- **THEN** the lines are `  hivemind work claim oil-the-lift --organisation 'Ada'\''s $HOME'` and `  hivemind work claim --organisation Acme -- -a`, and each of the two commands, given to a shell in S, sends a `claim` for that name and that organisation

#### Scenario: Nothing was let go of

- **WHEN** each work of `free` has `"wasYours":false`, `null` or no such field
- **THEN** the reminder holds neither `Let go of` nor `hivemind work claim`

### Requirement: The hook claims no work for the session

The hook sends no `claim` for a work that was let go of. The session, or whoever talks with it, decides whether it goes on with that work.

#### Scenario: A start after a leaving

- **WHEN** the answer gives a work that was let go of, and the hook runs with `resume`, `startup` and `compact` as `source`, each in a case of its own
- **THEN** the server gets `GET /works` and no `POST` that names a work

## MODIFIED Requirements

### Requirement: The works of others are told as two numbers

After the works of the session, and also when it holds none, one line gives how many works the answer has in `others` and in `free`, says that none of them is a work of this session, and names `hivemind work list` as the command that prints them. The works that were let go of are not counted, and when there are some, the line says that the number of those that no session holds is the one beside them. The reminder holds neither the name nor another value of a work that is counted.

#### Scenario: Works with every value

- **WHEN** the answer has as `others` a work and as `free` another one, each with a name, an organisation, a request, a part, `what`, `progress`, `waits`, `next` and a branch, and the first with a holder
- **THEN** the reminder has the line `` Held by other sessions: 1. Held by no session: 1. None of these is a work of this session, and `hivemind work list` prints them. ``, and none of these values

#### Scenario: Works that were let go of

- **WHEN** the answer has one work as `others`, and as `free` two that were let go of and none beside them
- **THEN** the line is `` Held by other sessions: 1. Held by no session, beside the ones above: 0. None of these is a work of this session, and `hivemind work list` prints them. ``

### Requirement: The reminder has at most 10,000 characters

The names of places in `notRead` are given whole, and the limit holds for a reminder in which they leave room for it. Claude Code gives a session no more than 10,000 characters of a hook, and else the first 2,000 of them. So when the reminder would have more, each request, each text of a part, `what`, `progress`, `waits` and `next` of the works that has more than 300 characters is given as its first 300 and `…`. When the text would still have more than 10,000, the same is done with 60 characters, and then with 20. When it would still have more, each work is given as its name alone. When it would have more also then, only as many of the first commands for the works that were let go of are given as fit, and when it would have more without any of them, only as many of the first names as fit. One line right under the works then says that they are shortened here, how many names are left out when some are, and that `hivemind work list` prints them as the server gives them. When commands are left out, one line right under L and the commands says how many, and that `hivemind work list` prints the works among those that no session holds. The characters of the text are counted in units of UTF-16.

#### Scenario: Texts that fit

- **WHEN** S holds a work of which each of the six kinds of text has 1,000 characters, with four parts, and in another case one whose reminder has exactly 10,000 characters
- **THEN** each text stands in the reminder whole, and no line says that something is shortened

#### Scenario: Texts that do not fit

- **WHEN** the reminder would have 10,001 characters, with `what`, `progress`, `waits`, `next` and a request of 1,000 characters each, one part of 300 and one of 301
- **THEN** the second part and each of the other five are given as their first 300 characters and `…`, the first part whole, and the line right under the works is ``The works are shortened here, and `hivemind work list` prints them as the server gives them.``

#### Scenario: More works, and parts without end

- **WHEN** S holds eight works with a request, `what`, `progress`, `waits`, `next` and five parts of 1,000 characters each, in another case 20 of them, and in a third one work with 1,000 parts
- **THEN** each text is given as its first 60 characters and `…` in the first case and as its first 20 and `…` in the second, the parts keep their numbers and whether they are done, in the third case the work is given as its name alone, no reminder has more than 10,000 characters, and in each case the line right under the works says that they are shortened here

#### Scenario: More names than fit

- **WHEN** S holds 200 works whose names have 200 characters each
- **THEN** the reminder has at most 10,000 characters and at least 40 of these names, the first ones of the answer, each whole, and the line right under them says how many are left out

#### Scenario: More works that were let go of than fit

- **WHEN** the answer gives as `yours` one work with a request of 1,000 characters, and as `free` 200 works that were let go of, whose names have 200 characters each, and in another case 200 such works in each of the two groups
- **THEN** no reminder has more than 10,000 characters, in the first case the held work is given as its name alone, at least 35 of the commands follow, the first ones of the answer, each whole, and the line right under them says how many are left out and holds `hivemind work list`, and in the second case at least 40 names and no command are given, and a line under L says that 200 are left out

#### Scenario: Characters outside of the first plane

- **WHEN** a request is an emoji 1,000 times, which are 2,000 units of UTF-16, and the reminder has 9,000 characters beside it, in texts of at most 300
- **THEN** the request is given as 300 emojis and `…`

