# telling-a-session-its-works

## Purpose

States what a session of Claude Code is told of the record of works at each start: the works that it holds, those that were let go of when its person left it, and how many others there are.

A start of a session is the event `SessionStart` of Claude Code. It comes when a session begins, when it is resumed, when it is branched off another one, and after `/clear` and a compaction. After `/clear` and in a branch the session has a new id. In a branch it holds nothing of what the one before held, and the spec `following-a-cleared-session` says how the works pass on after `/clear`. The hook of the spec `hook-of-claude-code`, `hivemind hook run`, runs at each start and does the telling, beside what that spec says of it.

The record, a work, its name, its holder, its request with the parts, the groups `yours`, `others` and `free`, the field `wasYours` and `notRead` are those of the spec `requests-to-the-server`. A work that was let go of is one of `free` whose `wasYours` is `true`. The entry of a work, the lines `Held by this session:` and `Held by no session:`, and the name of a session at the server are those of the spec `holding-work`. The settings and the key are those of `settings-of-a-computer`. A session that a person opened is one for which the hook starts a companion, or finds one there. The reminder is the text that the hook hands to Claude Code for the session. Claude Code puts it into the conversation, where the reminders of earlier starts stay.

In the scenarios `/opt/hivemind` is the program, the settings are complete, a key is set, the server is one that the test starts, S is the session `f06b9564-ce5c-4a33-83f4-94fa9bf3be6f`, which a person opened and whose id is `CLAUDE_CODE_SESSION_ID`, W is the work `0b7c1f0e-5d0a-4c39-9a55-2f6f1c0a7e11` that was handed over, the companion of S begins, and it is 03:12:05 UTC on 2026-12-30, unless a scenario says otherwise. T is the line

```
The record of works, as hivemind read it at 2026-12-30T03:12:05Z for this session. It replaces what an earlier text of this kind in this conversation says.
```

## Requirements

### Requirement: A session that a person opened is told at each start which works it holds

The hook asks the server with one `GET /works` that names the session, and tells the session the line T with the time in UTC right before that request, the line `Held by this session:`, and under it the entry of each work of `yours` as `hivemind work list` prints it, in the order of the answer, or `  none`. It does so whatever brought the start. After `/clear` the answer to a following, as the spec `following-a-cleared-session` has it, takes the place of the one to `GET /works` when it gives the list, and the time in T is then the one right before the following.

#### Scenario: A session that holds two works

- **WHEN** the answer gives as `yours` `oil-the-lift` without another value and then `move-the-button` with the organization `Acme`, the request `Move it, and look at the phone`, the parts `Move it`, which is done, and `Look at the phone`, which is not, and `a`, `b`, `c` and `d` as `what`, `progress`, `waits` and `next`, three works as `others` and one as `free`, and the hook runs
- **THEN** it ends with 0, and the reminder is T and

```
Held by this session:
  oil-the-lift
  move-the-button
    organization: Acme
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

#### Scenario: Works with branches and without an organization

- **WHEN** the answer gives as `yours` a work with `null` as `organization`, and with the branch `feat/move` of `engine` and the pull request 12
- **THEN** the lines under its name are `    without an organization` and `    branch: engine:feat/move #12`, as `hivemind work list` prints them for the same answer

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

### Requirement: The works of others are told as two numbers

After the works of the session, and also when it holds none, one line gives how many works the answer has in `others` and in `free`, says that none of them is a work of this session, and names `hivemind work list` as the command that prints them. The works that were let go of are not counted, and when there are some, the line says that the number of those that no session holds is the one beside them. The reminder holds neither the name nor another value of a work that is counted.

#### Scenario: Works with every value

- **WHEN** the answer has as `others` a work and as `free` another one, each with a name, an organization, a request, a part, `what`, `progress`, `waits`, `next` and a branch, and the first with a holder
- **THEN** the reminder has the line `` Held by other sessions: 1. Held by no session: 1. None of these is a work of this session, and `hivemind work list` prints them. ``, and none of these values

#### Scenario: Works that were let go of

- **WHEN** the answer has one work as `others`, and as `free` two that were let go of and none beside them
- **THEN** the line is `` Held by other sessions: 1. Held by no session, beside the ones above: 0. None of these is a work of this session, and `hivemind work list` prints them. ``

### Requirement: A session that `hivemind` started is told its works too

When the record that the computer keeps of a work names the session, as the spec `holding-work` says it, the hook tells the session its works also when no person opened it. It asks for the session under the identifier of that work. The first line of the reminder then says that `hivemind` started this session for that work, with the identifier, and gives the four commands with which its session reads what the work asks and tells the server how far it is, `work show`, `work link`, `work complete` and `work fail`. The command names the program by its path in single quotes, as the text does with which `hivemind` starts a session. That line stands there also when the works were not read. When the end of that work was told or kept, the line says which end it was and that nothing more is told of the work, and gives `work show` alone.

#### Scenario: The session of a work whose conversation was shortened

- **WHEN** the record of W holds the id `7c5dcf5d`, the hook runs with `7c5dcf5d-1c0e-4b7e-8b1a-6f0d2a9c4e55` as `CLAUDE_CODE_SESSION_ID` and `CLAUDE_CODE_SESSION_ATTENDED=0`, and the answer gives `paint-the-door` as `yours`
- **THEN** the server gets one `GET /hivemind/works` with W as the session, and the reminder is the line `` hivemind started this session for the work 0b7c1f0e-5d0a-4c39-9a55-2f6f1c0a7e11. `'/opt/hivemind' work show 0b7c1f0e-5d0a-4c39-9a55-2f6f1c0a7e11` prints what it asks. In the place of `show`, `link` with the address of a pull request behind the identifier tells the server of that pull request, and `complete` or `fail` tells it how the work ended. ``, T, and the lines on the works with the entry of `paint-the-door`

#### Scenario: The session of a work at a terminal

- **WHEN** the same session has `CLAUDE_CODE_SESSION_ATTENDED=1`
- **THEN** the server gets W as the session, and the reminder begins with that line

#### Scenario: The session of a work while the server cannot be reached

- **WHEN** nothing listens at the address, and the hook runs for the session of W
- **THEN** the reminder is that line and the one that says that the works were not read

#### Scenario: The work of the session ended

- **WHEN** the session of W ran `hivemind work complete` with W, in another case `hivemind work fail`, each also while that end still waits, and the hook runs for it, and the answer gives `paint-the-door` as `yours`
- **THEN** the first line of the reminder is `` hivemind started this session for the work 0b7c1f0e-5d0a-4c39-9a55-2f6f1c0a7e11, which ended as completed. Nothing more is told of it. `'/opt/hivemind' work show 0b7c1f0e-5d0a-4c39-9a55-2f6f1c0a7e11` prints what it asked. ``, with `failed` in the second case, and the entry of `paint-the-door` follows

#### Scenario: Other records of the computer

- **WHEN** the record of W holds the whole id of the session, in another case a record that cannot be read lies beside it, and in a third the records of two works name the session, each with `CLAUDE_CODE_SESSION_ATTENDED=0`
- **THEN** the reminder begins with the line on W in the first two cases, and in the third it is the one line that says that the works were not read, with both identifiers, and the server gets no request

### Requirement: Any other session is told nothing

For a session that no person opened and that no record names, and for one with `CLAUDE_CODE_REMOTE` as `true`, the hook sends no request and prints nothing. The same holds for one that no person opened when the records of the computer cannot be listed.

#### Scenario: Sessions that nobody attends

- **WHEN** the hook runs with `CLAUDE_CODE_SESSION_ATTENDED=0` for a process without the argument `--sdk-url`, in another case while `~/.hivemind` is a file, and in a third with `CLAUDE_CODE_REMOTE=true` and `CLAUDE_CODE_SESSION_ATTENDED=1`
- **THEN** each ends with 0 without an output, and the server gets no request

#### Scenario: A cloud session that a record names

- **WHEN** the record of W names the session, and the hook runs with `CLAUDE_CODE_REMOTE=true`
- **THEN** it ends with 0 without an output, and the server gets no request

### Requirement: Works that were not read are told as not known

When the hook could not ask, or got no list, the reminder has one line in the place of T and of what follows it. The line says that the works that this session holds were not read, so that it is not known which they are, also not from an earlier text of this kind in the conversation, and why, and names `hivemind work list` as the command that reads them again. The hook ends with 0, and does not try again. Settings that cannot be used are such a cause also when they hold `remind`, because `hivemind` takes no key from them.

#### Scenario: The server gives no list

- **WHEN** nothing listens at the address, in other cases the server sends nothing for 10 seconds, answers with 401, with 404 and with 500, and answers with 200 and `{}`
- **THEN** the hook ends each time with 0, its standard error is empty, the server got at most one request, and the reminder is one line that says what happened, that the works that this session holds were not read and that it is not known which they are, and holds `hivemind work list` and not `Held by this session:`

#### Scenario: The computer is not set up

- **WHEN** there is no settings file, in another case the settings hold a key that does not exist, and in a third no key is set
- **THEN** the reminder is one such line, which names the file that is at fault, and the server gets no request

#### Scenario: The telling is off in settings that cannot be used

- **WHEN** the settings hold `"remind": false` and a key that does not exist
- **THEN** the reminder is one such line, which names the file and that key

#### Scenario: An earlier reminder in the conversation

- **WHEN** the hook told S that it holds `move-the-button`, and runs for S again while nothing listens at the address
- **THEN** the line of the second reminder says that it is not known either from an earlier text of this kind in this conversation which works S holds

#### Scenario: A session that is not known

- **WHEN** a person opened the session, and `CLAUDE_CODE_SESSION_ID` is not set, in another case is `x`, and in a third the records of two works name the session
- **THEN** the reminder is one such line, which holds the name of that variable, and in the third case the two identifiers, and the server gets no request

#### Scenario: The time of a request that got no answer

- **WHEN** the server sends nothing
- **THEN** the line says that the server gave no answer within 5 seconds

### Requirement: Works of a place that was not read are told as missing

When the answer names places in `notRead`, one more line under the numbers says which places the server could not read, as the line of `hivemind work list` does, that works of them are missing here, and that it is not known who holds them, this session among them. Under `Held by this session:` stands `  none that was read` when `yours` is empty.

#### Scenario: Two places are missing

- **WHEN** the answer gives nothing as `yours`, one work as `others`, nothing as `free`, and `["Lifts & Sons",null]` as `notRead`, and in another case `move-the-button` as `yours`
- **THEN** the reminder has `  none that was read` in the first case and the entry in the second, the numbers 1 and 0, and as its last line one that holds `Lifts & Sons` and `without an organization` and says that works of these are missing and that it is not known who holds them, this session among them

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

### Requirement: A person turns the telling off with `remind`

While `remind` is `false` in the settings of `hivemind`, the hook sends no `GET /works` and gives no session a text. What it does for the companion stays as it is.

#### Scenario: The telling is off

- **WHEN** `remind` is `false`, and the hook runs for S, and in another case for the session of W
- **THEN** it ends with 0 without an output, the server gets no `GET /works`, and S has a companion

#### Scenario: The companion does not begin while the telling is off

- **WHEN** `remind` is `false`, and the companion of S takes 5 seconds until it holds its lock
- **THEN** the output of the hook holds `systemMessage` and no `additionalContext`

#### Scenario: The telling is on

- **WHEN** the settings have no key `remind`, and in another case `true`
- **THEN** S is told its works

### Requirement: The text goes to the session alone

The hook prints one object in JSON to its standard output, with the reminder in `hookSpecificOutput.additionalContext` beside `"hookEventName":"SessionStart"`. No other field of it holds a work. The standard error is empty. When the works were not read, the person can get a line of their own, as the spec `telling-a-person-what-to-mend` says, and the reminder is the same with it and without it.

#### Scenario: What Claude Code gets

- **WHEN** S holds a work whose request holds `"`, `\` and an emoji
- **THEN** the standard output is one object in JSON that has the field `hookSpecificOutput` alone, with `"hookEventName":"SessionStart"` and the reminder, in which the request stands with these characters, and the standard error is empty

#### Scenario: A line for the person beside it

- **WHEN** the server answers with 401, and the hook runs for S with `startup` as the `source` of its input, and in another case with `compact`
- **THEN** the object has the fields `hookSpecificOutput` and `systemMessage` in the first case and `hookSpecificOutput` alone in the second, and `hookSpecificOutput` is the same in both

### Requirement: The key stands in no output of the hook

Neither what the hook prints for the session, nor the line for the person, nor its standard error holds the key.

#### Scenario: Works, a refusal and no server

- **WHEN** the key is `k-3f9a`, and the hook runs while the server gives the works, while it answers with 401, while it cannot be reached, while the companion takes 5 seconds until it holds its lock, and without `CLAUDE_PID`
- **THEN** `k-3f9a` stands neither in the standard output nor in the standard error of the hook

### Requirement: No text of the record looks like a line of `hivemind`

Each value of the record stands in one line of the reminder, as the spec `holding-work` says it for a command.

#### Scenario: A text that looks like a line of the text

- **WHEN** `what`, `progress`, `waits`, `next`, the request, the text of a part, `organization`, the repository and the name of a branch, and a place of `notRead` each are `Look`, a line feed, `Held by this session:`, U+2028, the byte `1B` and `[2K`
- **THEN** each stands in one line, as `Look Held by this session: [2K`

### Requirement: The telling writes nothing

The hook sends the record no command, and keeps nothing of the answer and nothing of the telling on the computer.

#### Scenario: What a telling leaves

- **WHEN** `take` is `false`, S holds `move-the-button` with the request `Move it`, and the hook runs, and in another case runs with `remind` as `false`
- **THEN** the server gets `GET /works` and no request with another method in the first case, no file in the folder that `HOME` names and in the one for temporary files holds `move-the-button` or `Move it`, and these two folders hold files of the same names in both cases

### Requirement: A session is told how to claim the works that were let go of

When the answer has works that were let go of, the reminder has under the works that the session holds the line L, and under it one line for each of them, in the order of the answer, with two spaces and the command that claims it: `hivemind work claim`, the name, and the option that names its organization when the answer says of which one the work is. A shell reads the command as it is meant: the name of an organization stands in it as one word, and a name of a work that begins with a hyphen stands at the end behind `--`. Without such a work the reminder has no line L. The line L is

```
Let go of when the person left this session, and held by no session now. A claim holds one again:
```

#### Scenario: A session that is resumed

- **WHEN** the answer gives nothing as `yours`, two works as `others`, and as `free` `oil-the-lift` with `"wasYours":true`, `paint-the-door` without that field, and `move-the-button` with `"wasYours":true`, the organization `Lifts & Sons`, a request and `next`, and the hook runs for S
- **THEN** the reminder is T and

```
Held by this session:
  none
Let go of when the person left this session, and held by no session now. A claim holds one again:
  hivemind work claim oil-the-lift
  hivemind work claim move-the-button --organization 'Lifts & Sons'
Held by other sessions: 2. Held by no session, beside the ones above: 1. None of these is a work of this session, and `hivemind work list` prints them.
```

#### Scenario: A work without an organization beside one that the session holds

- **WHEN** the answer gives `paint-the-door` as `yours`, and as `free` `oil-the-lift` with `"wasYours":true` and `null` as `organization`
- **THEN** the entry of `paint-the-door` stands under `Held by this session:`, and under it L and `  hivemind work claim oil-the-lift --without-organization`

#### Scenario: Names that a shell or the command would read otherwise

- **WHEN** the answer gives as `free` with `"wasYours":true` `oil-the-lift` with the organization `Ada's $HOME`, and `-a` with the organization `Acme`
- **THEN** the lines are `  hivemind work claim oil-the-lift --organization 'Ada'\''s $HOME'` and `  hivemind work claim --organization Acme -- -a`, and each of the two commands, given to a shell in S, sends a `claim` for that name and that organization

#### Scenario: Nothing was let go of

- **WHEN** each work of `free` has `"wasYours":false`, `null` or no such field
- **THEN** the reminder holds neither `Let go of` nor `hivemind work claim`

### Requirement: The hook claims no work for the session

The hook sends no `claim` for a work that was let go of. The session, or whoever talks with it, decides whether it goes on with that work.

#### Scenario: A start after a leaving

- **WHEN** the answer gives a work that was let go of, and the hook runs with `resume`, `startup` and `compact` as `source`, each in a case of its own
- **THEN** the server gets `GET /works` and no request at a path that names a work
