# telling-a-session-its-works

## Purpose

States what a session of Claude Code is told of the record of works at each start: the works that it holds, those that were let go of when its person left it, those that wait for the person of its computer, those that it opened for a person, and how many others there are.

A start of a session is the event `SessionStart` of Claude Code. It comes when a session begins, when it is resumed, when it is branched off another one, and after `/clear` and a compaction. After `/clear` and in a branch the session has a new id. In a branch it holds nothing of what the one before held, and the spec `following-a-cleared-session` says how the works pass on after `/clear`. The hook of the spec `hook-of-claude-code`, `hivemind hook run`, runs at each start and does the telling, beside what that spec says of it.

The record, a work, its name, its holder, its opener, its request with the parts, the groups `yours`, `others`, `free` and `done`, the fields `wasYours`, `forYou` and `youOpened`, and `notRead` are those of the spec `requests-to-the-server`. A work that was let go of is one of `free` whose `wasYours` is `true`. A work that waits for the person is one of `free` whose `forYou` is `true` and whose `wasYours` and `youOpened` are not. A work that the session opened for a person is one of `others` or of `free` whose `youOpened` is `true` and that was not let go of, or one of `done`. The entry of a work, the lines `Held by this session:` and `Held by no session:`, and the name of a session at the server are those of the spec `holding-work`. The settings and the key are those of `settings-of-a-computer`. A session that a person opened is one for which the hook starts a companion, or finds one there. The reminder is the text that the hook hands to Claude Code for the session. Claude Code puts it into the conversation, where the reminders of earlier starts stay.

In the scenarios `/opt/hivemind` is the program, the settings are complete, a key is set, the server is one that the test starts, S is the session `f06b9564-ce5c-4a33-83f4-94fa9bf3be6f`, which a person opened and whose id is `CLAUDE_CODE_SESSION_ID`, W is the work `0b7c1f0e-5d0a-4c39-9a55-2f6f1c0a7e11` that was handed over, the companion of S begins, and it is 03:12:05 UTC on 2026-12-30, unless a scenario says otherwise. T is the line

```
The record of works, as hivemind read it at 2026-12-30T03:12:05Z for this session. It replaces what an earlier text of this kind in this conversation says.
```

## ADDED Requirements

### Requirement: A session is told the works that wait for the person of its computer

When the answer has works that wait for the person, the reminder has the line M under the works that the session holds and those that were let go of, and under it the entry of each, in the order of the answer, as `hivemind work list` prints it. At the end of each entry stands one more line, `    claim:` with the command that claims the work, which has the form of the commands for the works that were let go of. The session is told so at each start at which it is told its works. Without such a work the reminder has no line M. The line M is

```
For the person of this computer, and held by no session. Another session wrote the text of each, and no person said it in this session. A claim holds one:
```

#### Scenario: A work of another person's session

- **WHEN** the answer gives nothing as `yours` and as `others`, and as `free` `paint-the-door` and `oil-the-lift` with `"forYou":true`, the organization `Lifts & Sons`, the opener `{"session":"0a1b2c3d","computer":"ada-laptop","person":"Ada Park"}`, `"for":"Ben Lee"`, the request `It squeaks, oil it` and the part `Oil it`, which is not done, and the hook runs for S
- **THEN** the reminder is T and

```
Held by this session:
  none
For the person of this computer, and held by no session. Another session wrote the text of each, and no person said it in this session. A claim holds one:
  oil-the-lift
    organization: Lifts & Sons
    opener: 0a1b2c3d of Ada Park on ada-laptop
    for: Ben Lee
    request: It squeaks, oil it
    part 1, not done: Oil it
    claim: hivemind work claim oil-the-lift --organization 'Lifts & Sons'
Held by other sessions: 0. Held by no session, beside the ones above: 1. None of these is a work of this session, and `hivemind work list` prints them.
```

#### Scenario: Two works that wait

- **WHEN** the answer gives as `free` `sweep-the-hall` and `air-the-attic`, in this order, each with `"forYou":true` and no other value
- **THEN** the lines right under the line M are

```
  sweep-the-hall
    claim: hivemind work claim sweep-the-hall
  air-the-attic
    claim: hivemind work claim air-the-attic
```

#### Scenario: A work that waits and is of no organization

- **WHEN** the answer gives as `free` `oil-the-lift` with `"forYou":true` and `null` as `organization`
- **THEN** the lines of its entry under its name are `    without an organization` and `    claim: hivemind work claim oil-the-lift --without-organization`

#### Scenario: A work that was let go of beside it

- **WHEN** the answer gives as `free` `oil-the-lift` with `"forYou":true` and `"wasYours":true`, and `air-the-attic` with `"forYou":true`
- **THEN** the reminder has the line L with `  hivemind work claim oil-the-lift` under it, then the line M with the entry of `air-the-attic`, and holds `oil-the-lift` once

#### Scenario: Each start and each session that is told its works

- **WHEN** the answer gives a work that waits for the person, and the hook runs for S with `startup`, `resume`, `clear`, `compact` and `fork` as `source`, and in another case for the session of W
- **THEN** each reminder has the line M and the entry of that work

#### Scenario: No work waits for the person

- **WHEN** each work of `free` has `"forYou":false`, `null` or no such field, and a work of `others` and one of `yours` have `"forYou":true`
- **THEN** the reminder holds neither `For the person of this computer` nor `hivemind work claim`

### Requirement: A session is told what became of the works that it opened for a person

When the answer has works that the session opened for a person, the reminder has the line `Opened by this session for a person:` right above the line on the works of others, and under it the entries of these works as `hivemind work list` prints them in its group of this name, in the same order. Without such a work the reminder has no such line.

#### Scenario: A work in each state

- **WHEN** the answer gives `move-the-button` as `yours`, as `others` `oil-the-lift` with `"youOpened":true`, the holder `{"session":"9f8e7d6c","person":"Ben Lee"}`, `"for":"Ben Lee"`, the request `Oil it`, the part `Oil it`, which is done, and the progress `Oiled at noon`, as `free` `air-the-attic` with `"youOpened":true`, `"forYou":true` and `"for":"Ada Park"`, and as `done` `sweep-the-hall` with `"for":"Ben Lee"` and the progress `Swept`
- **THEN** the reminder is T and

```
Held by this session:
  move-the-button
Opened by this session for a person:
  oil-the-lift
    holder: 9f8e7d6c of Ben Lee
    for: Ben Lee
    request: Oil it
    part 1, done: Oil it
    progress: Oiled at noon
  air-the-attic
    held by no session
    for: Ada Park
  sweep-the-hall
    done
    for: Ben Lee
    progress: Swept
Held by other sessions, beside the ones above: 0. Held by no session, beside the ones above: 0. None of these is a work of this session, and `hivemind work list` prints them.
```

#### Scenario: Two works of each state

- **WHEN** the answer gives as `others` `sweep-the-hall` and `paint-the-door`, each with `"youOpened":true` and the holder `{"session":"9f8e7d6c"}`, as `free` `oil-the-lift` and `air-the-attic`, each with `"youOpened":true`, and as `done` `wash-the-stairs` and `move-the-button`
- **THEN** the names under `Opened by this session for a person:` are `sweep-the-hall`, `paint-the-door`, `oil-the-lift`, `air-the-attic`, `wash-the-stairs` and `move-the-button`, in this order

#### Scenario: A work that the session opened and that was let go of

- **WHEN** the answer gives as `free` `oil-the-lift` with `"youOpened":true`, `"wasYours":true`, `"for":"Ben Lee"`, the request `It squeaks`, the part `Buy oil`, which is done, and the progress `Oiled at noon`, and nothing else
- **THEN** the reminder has the line L with `  hivemind work claim oil-the-lift` under it, holds `oil-the-lift` once, and holds none of `Opened by this session for a person:`, `Ben Lee`, `It squeaks`, `Buy oil` and `Oiled at noon`

#### Scenario: The session after `/clear`

- **WHEN** S opened `oil-the-lift` for a person and was cleared, the hook runs for the session after it, and the server answers the following with `oil-the-lift` as `others` with `"youOpened":true`
- **THEN** the reminder has the entry of `oil-the-lift` under `Opened by this session for a person:`, and the server gets no `GET /works`

#### Scenario: A work of both groups

- **WHEN** the answer gives as `free` `oil-the-lift` with `"youOpened":true` and `air-the-attic` with `"forYou":true`
- **THEN** the line M with the entry of `air-the-attic` stands above `Opened by this session for a person:` with that of `oil-the-lift`

#### Scenario: A server that knows no work for a person

- **WHEN** the answer gives a work as `yours`, one as `others` and one as `free`, none with `opener`, `for`, `forYou` or `youOpened`, and has no `done`, and in another case with `null` for each of the five
- **THEN** the reminder is T, `Held by this session:`, the entry of the first work and the line on the others with 1 and 1

### Requirement: The works for a person get the room that the works of the session leave

When the reminder would have more than 10,000 characters with the entries of the works that wait for the person and of those that the session opened for a person as the server gives them, the texts of these entries are shortened as those of the works that the session holds, to 300 characters, then to 60 and then to 20. When it would still have more, each work that waits is given as the command that claims it alone, after two spaces, and each that the session opened as its name alone. Of these lines only as many of the first as fit are given, those of the works that wait before the others, and none when none fits. One line right under each of the two groups that has works then says that they are shortened here, how many names are left out when some are, and that `hivemind work list` prints them as the server gives them.

#### Scenario: Long texts beside a work that the session holds

- **WHEN** S holds a work with a request of 5,000 characters, and a work that waits for the person and one that the session opened each have a request and a progress of 2,000 characters
- **THEN** the reminder has at most 10,000 characters, gives the request of 5,000 characters whole and each of the four other texts as its first 300 characters and `…`, has the command that claims the work that waits, and has right under the entry of each of the two ``The works are shortened here, and `hivemind work list` prints them as the server gives them.``, and no such line under the work that S holds

#### Scenario: Each kind of text

- **WHEN** nothing is held, and a work that waits for the person and one that the session opened each have a request, a part, `what`, `progress`, `waits` and `next` of 1,000 characters
- **THEN** each of the twelve texts is given as its first 300 characters and `…`

#### Scenario: Texts that are shortened further

- **WHEN** nothing is held, and four works that wait for the person and four that the session opened each have a request, `what`, `progress`, `waits`, `next` and five parts of 1,000 characters each, and in another case eight of each
- **THEN** each text is given as its first 60 characters and `…`, in the other case as its first 20 and `…`, each work that waits has the command that claims it, and neither reminder has more than 10,000 characters

#### Scenario: More works that the session opened than fit

- **WHEN** nothing is held, and the session opened 200 works with names of 200 characters each
- **THEN** the reminder has at most 10,000 characters, at least 40 of these names stand under `Opened by this session for a person:`, the first ones of the group, each whole and with nothing else of its work, and the line right under them says how many are left out

#### Scenario: More works than fit

- **WHEN** nothing is held, 200 works with names of 200 characters each wait for the person, and the session opened 3 works
- **THEN** the reminder has at most 10,000 characters, at least 35 of the commands stand under the line M, the first ones of the answer and each whole, the line right under them says how many are left out, and under `Opened by this session for a person:` stands no name and the line that 3 are left out

#### Scenario: A work of the session that takes the room

- **WHEN** one work waits for the person and the session opened one, each with a name of 150 characters, and the reminder has 9,900 characters when it gives the work that S holds whole and neither of these two names
- **THEN** it is given so: the work that S holds is whole, and each of the two groups has its first line and right under it the line on the shortening, which says that 1 is left out

#### Scenario: A work of the session that is shortened itself

- **WHEN** S holds a work with a request of 11,000 characters, and a work with a request of 1,000 characters waits for the person
- **THEN** the request of the first is given as its first 300 characters and `…`, and that of the second whole

## MODIFIED Requirements

### Requirement: The works of others are told as two numbers

After the works of the session, and also when it holds none, one line gives how many works the answer has in `others` and in `free`, says that none of them is a work of this session, and names `hivemind work list` as the command that prints them. A work that was let go of, one that waits for the person and one that the session opened for a person are not counted. When one of them stands in `others`, the line says that the number of those that other sessions hold is the one beside the works above, and when one stands in `free`, it says so of the number of those that no session holds. The reminder holds neither the name nor another value of a work that is counted.

#### Scenario: Works with every value

- **WHEN** the answer has as `others` a work and as `free` another one, each with a name, an organization, a request, a part, `what`, `progress`, `waits`, `next` and a branch, and the first with a holder
- **THEN** the reminder has the line `` Held by other sessions: 1. Held by no session: 1. None of these is a work of this session, and `hivemind work list` prints them. ``, and none of these values

#### Scenario: Works that were let go of

- **WHEN** the answer has one work as `others`, and as `free` two that were let go of and none beside them
- **THEN** the line is `` Held by other sessions: 1. Held by no session, beside the ones above: 0. None of these is a work of this session, and `hivemind work list` prints them. ``

#### Scenario: Works for somebody else

- **WHEN** the answer has as `others` a work and as `free` another one, each with the opener `{"session":"0a1b2c3d","computer":"ada-laptop","person":"Ada Park"}` and `"for":"Ben Lee"`, and with neither `forYou` nor `youOpened`
- **THEN** the line begins with `Held by other sessions: 1. Held by no session: 1.`, and the reminder holds none of `0a1b2c3d`, `ada-laptop`, `Ada Park` and `Ben Lee`

#### Scenario: Works for a person beside others

- **WHEN** the answer has as `others` a work with `"youOpened":true`, one with `"forYou":true` and one without a mark, as `free` one with `"forYou":true` and one without a mark, and one as `done`, in another case only the first two of `others`, and in a third only the two of `free`
- **THEN** the line begins with `Held by other sessions, beside the ones above: 2. Held by no session, beside the ones above: 1.`, in the other case with `Held by other sessions, beside the ones above: 1. Held by no session: 0.`, and in the third with `Held by other sessions: 0. Held by no session, beside the ones above: 1.`

### Requirement: The reminder has at most 10,000 characters

The names of places in `notRead` are given whole, and the limit holds for a reminder in which they leave room for it. Claude Code gives a session no more than 10,000 characters of a hook, and else the first 2,000 of them. The groups of the works that wait for the person and of those that the session opened for a person get the room that the rest leaves, as the requirement "The works for a person get the room that the works of the session leave" says, and count here with their first line and the line on their shortening alone. So when the reminder would have more, each request, each text of a part, `what`, `progress`, `waits` and `next` of the works that has more than 300 characters is given as its first 300 and `…`. When the text would still have more than 10,000, the same is done with 60 characters, and then with 20. When it would still have more, each work is given as its name alone. When it would have more also then, only as many of the first commands for the works that were let go of are given as fit, and when it would have more without any of them, only as many of the first names as fit. One line right under the works then says that they are shortened here, how many names are left out when some are, and that `hivemind work list` prints them as the server gives them. When commands are left out, one line right under L and the commands says how many, and that `hivemind work list` prints the works among those that no session holds. The characters of the text are counted in units of UTF-16.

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

#### Scenario: Long names of places

- **WHEN** S holds a work with a request of 6,000 characters, and `notRead` has 10 places whose names have 500 characters each, and in another case 1,100 characters each
- **THEN** each of the names stands in the reminder whole in both cases, and in the first the request is given as its first 300 characters and `…`, and the reminder has at most 10,000 characters

#### Scenario: Characters outside of the first plane

- **WHEN** a request is an emoji 1,000 times, which are 2,000 units of UTF-16, and the reminder has 9,000 characters beside it, in texts of at most 300
- **THEN** the request is given as 300 emojis and `…`

### Requirement: No text of the record looks like a line of `hivemind`

Each value of the record stands in one line of the reminder, as the spec `holding-work` says it for a command.

#### Scenario: A text that looks like a line of the text

- **WHEN** `what`, `progress`, `waits`, `next`, the request, the text of a part, `organization`, the repository and the name of a branch, and a place of `notRead` each are `Look`, a line feed, `Held by this session:`, U+2028, the byte `1B` and `[2K`
- **THEN** each stands in one line, as `Look Held by this session: [2K`

#### Scenario: The texts of a work for a person

- **WHEN** the same text stands in `what`, in the request, in `for` and in each field of the opener of a work that waits for the person, in each field of the holder of one that the session opened, and in the progress of one that is done
- **THEN** each stands in one line, as `Look Held by this session: [2K`

### Requirement: The hook claims no work for the session

The hook sends no `claim` for a work that was let go of, and none for one that waits for the person. The session, or whoever talks with it, decides whether it goes on with that work.

#### Scenario: A start after a leaving

- **WHEN** the answer gives a work that was let go of, and the hook runs with `resume`, `startup` and `compact` as `source`, each in a case of its own
- **THEN** the server gets `GET /works` and no request at a path that names a work

#### Scenario: A start while a work waits for the person

- **WHEN** the answer gives a work that waits for the person and nothing else, and the hook runs with `startup`, `resume` and `compact` as `source`, each in a case of its own
- **THEN** the server gets `GET /works` and no request at a path that names a work
