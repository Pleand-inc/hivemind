# telling-a-session-its-works

## MODIFIED Requirements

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

### Requirement: Works of a place that was not read are told as missing

When the answer names places in `notRead`, one more line under the numbers says which places the server could not read, as the line of `hivemind work list` does, that works of them are missing here, and that it is not known who holds them, this session among them. Under `Held by this session:` stands `  none that was read` when `yours` is empty.

#### Scenario: Two places are missing

- **WHEN** the answer gives nothing as `yours`, one work as `others`, nothing as `free`, and `["Lifts & Sons",null]` as `notRead`, and in another case `move-the-button` as `yours`
- **THEN** the reminder has `  none that was read` in the first case and the entry in the second, the numbers 1 and 0, and as its last line one that holds `Lifts & Sons` and `without an organization` and says that works of these are missing and that it is not known who holds them, this session among them

### Requirement: No text of the record looks like a line of `hivemind`

Each value of the record stands in one line of the reminder, as the spec `holding-work` says it for a command.

#### Scenario: A text that looks like a line of the text

- **WHEN** `what`, `progress`, `waits`, `next`, the request, the text of a part, `organization`, the repository and the name of a branch, and a place of `notRead` each are `Look`, a line feed, `Held by this session:`, U+2028, the byte `1B` and `[2K`
- **THEN** each stands in one line, as `Look Held by this session: [2K`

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
