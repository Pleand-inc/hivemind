# Spec Delta

## Purpose

States how a session of Claude Code begins a work, notes how it stands, gives it back, ends it and sees the works of others, with the commands `hivemind work start`, `open`, `claim`, `note`, `release`, `complete` and `list`.

The record, a work, its name, its identifier, its state, its holder and the requests are those of the spec `requests-to-the-server`, and the server decides everything about them. The first six commands write the record, and `list` reads it. `hivemind work complete` is one of them when it gets the name of a work. With an identifier it tells a step, as the spec `steps-of-a-session` says, and this spec does not speak of it. The settings and the key are those of `settings-of-a-computer`, a run is that of `taking-work`, and the session that was started for a work and the id that the agent printed for it are those of `sessions-of-a-work`.

Claude Code gives each program that a session starts the variable `CLAUDE_CODE_SESSION_ID` with the id of the session, a UUID in lower case with its four hyphens.

In the scenarios the settings are complete, a key is set, `CLAUDE_CODE_SESSION_ID` is `f06b9564-ce5c-4a33-83f4-94fa9bf3be6f`, which is the session S that a person opened, W is the work `0b7c1f0e-5d0a-4c39-9a55-2f6f1c0a7e11` that was handed over, and the server is one that the test starts. It answers a command with 200 and the work as the command leaves it, with S as its holder where it has one, unless a scenario says otherwise.

## ADDED Requirements

### Requirement: Six commands write the record and one reads it

| Command | What it does |
| --- | --- |
| `hivemind work start <name> --what <text>` | Begins a work that this session holds |
| `hivemind work open <name> --what <text>` | Writes a work down that nobody holds |
| `hivemind work claim <name>` | Has this session hold a work that nobody holds |
| `hivemind work note <name>` with one or more of `--progress <text>`, `--waits <text>`, `--next <text>` and `--branch <repository>:<branch>`, and with `--pr <number>` beside `--branch` | Writes how a work stands that this session holds |
| `hivemind work release <name>`, with `--next <text>` or without | Gives back a work that this session holds |
| `hivemind work complete <name>` | Ends a work that this session holds as done |
| `hivemind work list` | Prints the works |

The first six take also `--organisation <organisation>` or `--without-organisation`. Each of the seven sends the one request that the spec `requests-to-the-server` has for it, and asks nothing at the keyboard. The first colon of `--branch` ends the repository. The word after an option is its value, also when it begins with a hyphen, and an empty text is a value of `--progress`, `--waits` and `--next`.

#### Scenario: A work from its begin to its end

- **WHEN** a session without a terminal and with a closed standard input runs `hivemind work start move-the-button --what "Move the button to the left"`, `hivemind work note move-the-button --progress "The button moved" --waits "a review" --next "Look at the phone" --branch engine:feat/move:it --pr 12`, `hivemind work list` and `hivemind work complete move-the-button`
- **THEN** each ends with 0, and the server got `start` with that text, `note` with these five values, the branch as `feat/move:it` of `engine`, then `GET /works`, and then `complete`, each once

#### Scenario: A work that another session is to do

- **WHEN** `hivemind work open oil-the-lift --what "Oil the lift"` runs, then `hivemind work claim oil-the-lift`, then `hivemind work release oil-the-lift --next "Buy oil"`, then `claim` and `release` once more without an option
- **THEN** each ends with 0, and the server got `open`, `claim`, `release` with `Buy oil` as what comes next, `claim`, and `release` without what comes next

#### Scenario: Nobody at the terminal

- **WHEN** each of the seven commands runs at a terminal at which nobody types
- **THEN** each ends with 0

#### Scenario: One value, an empty one and one that begins with a hyphen

- **WHEN** `hivemind work note move-the-button` runs with `--waits ""`, with `--next "- look at the phone"` and with `--branch engine:feat/move`, and `hivemind work release move-the-button` with `--next ""`, each in a call of its own
- **THEN** each ends with 0, and the server got that one value in each of the four, the empty ones as empty texts

#### Scenario: Values that look like options

- **WHEN** `hivemind work start move-the-button --what "- the button" --organisation "-Acme"`, `hivemind work note move-the-button --progress "" --waits "--next" --branch "-engine:-feat"` and `hivemind work release move-the-button --next "--what"` run
- **THEN** each ends with 0, and the server got `- the button` and `-Acme`, an empty text, `--next` and the branch `-feat` of `-engine`, and `--what`, each as the value of the option before it

### Requirement: Two options say of which organisation a work is

`--organisation` takes the name of an organisation, or the identifier that the server has for it, and the command names it in its request as it was given. With `--without-organisation` the request says that the work is of no organisation, and without one of the two options it says nothing of it. Which organisations there are, and which one is meant when nothing is said, is known to the server alone. `hivemind` keeps none of it and looks at no folder, file or variable for it.

#### Scenario: Each command with each option

- **WHEN** each of the six commands runs with `--organisation "Lifts & Sons"`, with `--without-organisation` and with neither
- **THEN** the server got `Lifts & Sons` as the organisation in each request of the first kind, `null` in each of the second, and no field `organisation` in each of the third

#### Scenario: An identifier

- **WHEN** `hivemind work claim move-the-button --organisation org-1` runs
- **THEN** the server got `org-1` as the organisation

#### Scenario: A folder, a file and a variable that name an organisation

- **WHEN** `hivemind work start move-the-button --what "Move the button"` runs in the folder `/srv/projects/Acme`, which holds a file `.organisation` with `Acme`, while `ORGANISATION` and `HIVEMIND_ORGANISATION` are `Acme`
- **THEN** the request has no field `organisation`

#### Scenario: A command after one that named an organisation

- **WHEN** `hivemind work start move-the-button --what "Move the button" --organisation Acme` ended with 0, and `hivemind work note move-the-button --progress "Half of it"` runs
- **THEN** the request of the note has no field `organisation`

#### Scenario: A work that was handed over

- **WHEN** `hivemind work complete` runs with W and `--organisation Acme`, and in another case with W and `--without-organisation`
- **THEN** it ends with 2, its standard error says that a work that was handed over takes no organisation, the server gets no request, and no step of W is kept

### Requirement: Words that cannot be read send nothing

A command that gets another number of words than its row of the table, an option that it does not take, an option twice or without its value, `--organisation` beside `--without-organisation` or with an empty text, `start` or `open` without `--what` or with an empty one, `note` without one of the options of its row, `--pr` without `--branch`, a `--pr` that is no whole number from 1 to 4294967295, a `--branch` without a colon or with nothing before or after its first colon, or a text that is not UTF-8, sends nothing and ends with 2. Its standard output is empty, and its standard error says which words the command takes and does not repeat a text that it was given.

#### Scenario: Each kind of word

- **WHEN** `start`, `open`, `claim`, `note --next x`, `release` and `complete` run without a name and with two names, `list` with a name, `claim`, `complete` and `list` with `--next s3cret`, `start` with `--next s3cret`, `note` with `--next s3cret --next s3cret` and with `--next` at its end, `start` and `open` without `--what` and with `--what ""`, `note` without an option, with `--pr 12`, with `--branch engine:feat/move` and `--pr 0`, `--pr -1`, `--pr s3cret` and `--pr 4294967296`, with `--branch s3cret`, `--branch :s3cret` and `--branch s3cret:`, and with a `--progress` that holds the byte `FF`, each in a call of its own
- **THEN** each ends with 2, its standard output is empty, its standard error names the words of the command and does not hold `s3cret`, and the server gets no request

#### Scenario: The same faults at the other commands

- **WHEN** `open` runs with `--next s3cret`, `note` and `release` with `--what s3cret`, `start` and `open` with `--what s3cret --what s3cret`, `release` with `--next s3cret --next s3cret`, `start`, `open` and `release` with their option at the end and no value, and `start move-the-button --what Move s3cret button`, each in a call of its own
- **THEN** each ends with 2, its standard output is empty, its standard error names the words of the command and does not hold `s3cret`, and the server gets no request

#### Scenario: Each option at each fault

- **WHEN** each of the seven commands runs with `--color s3cret`, each but `note` with `--progress s3cret`, `--waits s3cret`, `--branch s3cret:a` and `--pr 12`, and `claim`, `complete` and `list` with `--what s3cret`, `note` runs with each of `--progress s3cret`, `--waits s3cret`, `--branch s3cret:a` and `--branch s3cret:a --pr 12` in which one option stands twice, and with each of `--progress`, `--waits`, `--branch` and `--pr` at its end, and the byte `FF` stands in the name, and in the value of `--what`, `--waits`, `--next`, `--branch` and `--organisation`, each in a call of its own
- **THEN** each ends with 2, its standard output is empty, its standard error names the words of the command and does not hold `s3cret`, and the server gets no request

#### Scenario: Faults of the two options on the organisation

- **WHEN** each of the six commands runs with `--organisation` at its end, with `--organisation ""`, with `--organisation s3cret --organisation s3cret`, with `--without-organisation` twice, and with `--organisation s3cret --without-organisation`, `note` runs with `--organisation s3cret` and with `--without-organisation` as its one option, and `list` with each of the two, each in a call of its own
- **THEN** each ends with 2, its standard output is empty, its standard error names the words of the command and does not hold `s3cret`, and the server gets no request

### Requirement: The name of a work has one form

A name is one or more lower-case letters from `a` to `z`, digits and hyphens. For a word of another form, `start`, `open`, `claim`, `note` and `release` send nothing, and `complete` does what the spec `steps-of-a-session` says of a word that is no identifier. Each of the five ends with 1, and says in its standard error which form a name has.

#### Scenario: Names

- **WHEN** `hivemind work claim` runs with `a`, with `7-lifts` and with `-` after `--`, each in a call of its own
- **THEN** the server gets the request of each

#### Scenario: Words that are no name

- **WHEN** each command that writes the record but `complete` runs with an empty word, `Move`, `move_it`, `../settings`, `a/b`, `a?b`, `é` and `a b`, each in a call of its own
- **THEN** each ends with 1, its standard error says which form a name has, and the server gets no request

### Requirement: An identifier is no name

For a word of the form of an identifier, each command that writes the record but `complete` sends nothing, ends with 1, and says in its standard error that this is the identifier of a work that was handed over, that `hivemind work link`, `complete` and `fail` take it, and that `hivemind work list` shows the names.

#### Scenario: The identifier of a work

- **WHEN** `start`, `open`, `claim`, `note` and `release` run with W, each with the options that it needs
- **THEN** each ends with 1, its standard error holds W, says that it is the identifier of a work that was handed over, holds `hivemind work link`, `hivemind work complete`, `hivemind work fail` and `hivemind work list`, and the server gets no request

### Requirement: A command acts for the session in which it runs

A command that writes the record names the session that `CLAUDE_CODE_SESSION_ID` gives. Without that variable, and when its value is no UUID in lower case with its four hyphens, such a command sends nothing, ends with 1, and says in its standard error that it runs in no session of Claude Code. `hivemind work list` then asks without a session.

#### Scenario: The session of a person

- **WHEN** each of the seven commands runs in S
- **THEN** the server gets S as the session in each request

#### Scenario: No session

- **WHEN** each of the six commands runs without `CLAUDE_CODE_SESSION_ID`, with an empty one, with `../f06b9564`, with S in upper case and with S without its hyphens, each in a call of its own, and `hivemind work list` runs in the same five ways
- **THEN** each of the six ends with 1, says that it runs in no session of Claude Code, and sends nothing, and the list ends with 0 after the server got `GET /works` without a query

### Requirement: A session that `hivemind` started is named by the identifier of its work

When the record that the computer keeps of a work names a session whose id is `CLAUDE_CODE_SESSION_ID` or the part of it before its first hyphen, each command names the identifier of that work as its session. This holds also after the session told the end of that work. A record that cannot be read is passed over. When the records of two works name that session, a command sends nothing, ends with 1, and names the two identifiers in its standard error.

#### Scenario: The session of a work

- **WHEN** a run started a session for W, whose record holds the id `7c5dcf5d`, and each of the seven commands runs, the six with the name `paint-the-door`, with `7c5dcf5d-1c0e-4b7e-8b1a-6f0d2a9c4e55` as `CLAUDE_CODE_SESSION_ID`
- **THEN** the server gets W as the session in each of the seven requests, and `7c5dcf5d` in none

#### Scenario: The whole id in the record

- **WHEN** the record of W holds the id `7c5dcf5d-1c0e-4b7e-8b1a-6f0d2a9c4e55`, and `hivemind work claim move-the-button` runs in that session
- **THEN** the server gets W as the session

#### Scenario: The work of the session ended

- **WHEN** the session of W ran `hivemind work complete` with W, and then runs `hivemind work claim move-the-button`
- **THEN** the server gets W as the session of the claim

#### Scenario: Another session

- **WHEN** the record of W holds the id `7c5dcf5d`, and `hivemind work claim move-the-button` runs with S, with `7c5dcf5d1-1c0e-4b7e-8b1a-6f0d2a9c4e5`, and with `7c5dcf5e-1c0e-4b7e-8b1a-6f0d2a9c4e55` as `CLAUDE_CODE_SESSION_ID`, each in a call of its own
- **THEN** the server gets S and the last of the three as the session, and nothing for the second, which is no id of a session

#### Scenario: A record that is broken

- **WHEN** the record of another work holds `{`, the record of W holds the id `7c5dcf5d`, and `hivemind work claim move-the-button` runs in the session of W, and in another case in S
- **THEN** the server gets W as the session, and in the other case S

#### Scenario: Two records of one session

- **WHEN** the records of two works hold the id `7c5dcf5d`, and `hivemind work claim move-the-button` runs in that session, and in another case `hivemind work list`
- **THEN** it ends with 1, its standard error holds both identifiers, and the server gets no request

### Requirement: A command that did what it asks prints the work

When the answer says that the command did what it asks, the command ends with 0, its standard error is empty, and its standard output is one line that says how the work is now, and under it the entry of the work as `hivemind work list` prints it, with the values of the answer. The line is `Held by this session:` after `start`, `claim` and `note`, `Held by no session:` after `open` and `release`, and `Completed:` after `complete`.

#### Scenario: What a command prints

- **WHEN** the server answers `hivemind work claim move-the-button` with the work, whose `what` is `Move the button to the left` and whose `next` is `Look at the phone`
- **THEN** the command ends with 0, its standard error is empty, and its standard output is

```
Held by this session:
  move-the-button
    what: Move the button to the left
    next: Look at the phone
```

#### Scenario: The line of each command

- **WHEN** each of the six commands runs, and the server does what it asks and answers with `Move the button to the left` as `what` and the branch `feat/move` of `engine`
- **THEN** the first line is `Held by this session:` after `start`, `claim` and `note`, `Held by no session:` after `open` and `release`, and `Completed:` after `complete`, and under it stand `  move-the-button`, `    what: Move the button to the left` and `    branch: engine:feat/move` each time

#### Scenario: A work that this session began before

- **WHEN** this session holds `move-the-button`, `hivemind work start move-the-button --what "Move it to the right"` runs, and the server answers with the work as it was, whose `what` is `Move the button to the left`
- **THEN** the command ends with 0, and its output holds `what: Move the button to the left` and not `Move it to the right`

### Requirement: A command that the server refused says why and what the session can do

When the server refused the command, the command ends with 1, its standard output is empty, and its standard error is one line that holds the name of the work, says that this command wrote nothing, and gives the reason:

| `refused` | The line says |
| --- | --- |
| `exists` | That a work of this name is there, with its holder when the answer gives one, and that `hivemind work claim` takes one that nobody holds |
| `held`, `not-holder` | That another session holds the work, with the holder when the answer gives one, and that this session does not hold it |
| `not-held` | That no session holds the work, and that `hivemind work claim` takes it |
| `done` | That the work is done |
| `missing` | That no work of this name was found, that `hivemind work start` begins one, and that `hivemind work list` shows of which organisation a work is, which `--organisation` or `--without-organisation` names |
| `branch-taken` | That another work has the branch, with its name when the answer gives one |
| `handed-over` | That the work was handed over to this session, and that `hivemind work complete` or `hivemind work fail` ends it, each with the identifier that names this session |
| `unknown-organisation` | That the server knows no such organisation of this person, with the text of `--organisation`. Without that option, that this holds for the organisation that the server uses when none is named, and that `--organisation` or `--without-organisation` names another place |
| `ambiguous-organisation` | That more than one organisation of this person has this name, and that `--organisation` takes one of the identifiers, with those that the answer gives |
| `held-twice` | That this session holds a work of this name in more than one place, and that an option has to name one, with the option for each place that the answer gives |
| `session-of-another-computer` | That the record ties this session to another computer |
| Another word | That the server refused it, with the word |

A holder is given as the list gives it. A line that gives `--organisation` with a text from the answer gives the text so that a POSIX shell reads it as one word: as it is when it holds only ASCII letters, digits, `-`, `_` and `.`, and else between single quotes, with `'\''` for each single quote in it.

#### Scenario: Each refusal

- **WHEN** the server refuses `start` with `exists`, `claim` with `held`, `done` and `missing`, `note` with `not-holder`, `not-held` and `branch-taken` with `"work":"paint-the-door"`, and `release` with `no-place-for-works`, the first two and `not-holder` with the holder `{"session":"0a1b2c3d","computer":"ada-laptop","state":"silent","workedAt":"2026-12-29T10:15:00Z"}`
- **THEN** each ends with 1, its standard output is empty, and its standard error is one line that holds `move-the-button`, says what the row of the word says and that this command wrote nothing, and holds `0a1b2c3d on ada-laptop, silent, last worked 2026-12-29T10:15:00Z` where the holder was given

#### Scenario: A refusal without its holder

- **WHEN** the server refuses `start` with `exists` and `claim` with `held`, each without `holder`, and `note` with `branch-taken` without `work`
- **THEN** each ends with 1, and its standard error is one line that says what the row of the word says and names no holder and no other work

#### Scenario: A work that was handed over

- **WHEN** the session of W runs `hivemind work complete` with the name that the list gives for that work, and the server refuses it with `handed-over`
- **THEN** the command ends with 1, its standard output is empty, and its standard error is one line that holds the name, says that this command wrote nothing and that the work was handed over to this session, and holds `hivemind work complete 0b7c1f0e-5d0a-4c39-9a55-2f6f1c0a7e11` and `hivemind work fail 0b7c1f0e-5d0a-4c39-9a55-2f6f1c0a7e11`

#### Scenario: A session that the record ties to another computer

- **WHEN** each of the six commands runs for `move-the-button`, and the server refuses it with `session-of-another-computer`
- **THEN** each ends with 1, its standard output is empty, and its standard error is one line that holds `move-the-button`, and says that the record ties this session to another computer and that this command wrote nothing

#### Scenario: Refusals that speak of an organisation

- **WHEN** the server refuses `hivemind work start move-the-button --what x --organisation Acme` with `unknown-organisation`, and with `ambiguous-organisation` and `"organisations":["org-1","org-2"]`, `hivemind work claim move-the-button` with `unknown-organisation` and with `missing`, and `hivemind work complete move-the-button` with `held-twice` and `"organisations":["Acme",null]`, each in a case of its own
- **THEN** each ends with 1, its standard output is empty, and its standard error is one line that holds `move-the-button`, says what the row of the word says and that this command wrote nothing, and holds `Acme` in the first case, `org-1` and `org-2` in the second, `--organisation` and `--without-organisation` in the third, those and `hivemind work list` in the fourth, and `--organisation Acme` and `--without-organisation` in the fifth

#### Scenario: An organisation whose name is no word of a shell

- **WHEN** the server refuses `hivemind work complete move-the-button` with `held-twice` and `"organisations":["Lifts & Sons","Ada's; $(date)"]`
- **THEN** the standard error holds `--organisation 'Lifts & Sons'` and `--organisation 'Ada'\''s; $(date)'`

#### Scenario: Refusals that name no organisation

- **WHEN** the server refuses `hivemind work start move-the-button --what x --organisation Acme` with `ambiguous-organisation` and `hivemind work release move-the-button` with `held-twice`, each without `organisations`
- **THEN** each ends with 1, and its standard error is one line that says what the row of the word says, with `--organisation` in it

### Requirement: Without a clear answer a command says that nothing is known

When the request was sent or tried and its answer says neither that the command did what it asks nor that it was refused, the command ends with 1, and its standard output is empty. Its standard error is one line that holds the name of the work, says what happened, that it is not known whether the record was written, that the session is not to count on it, that `hivemind` keeps nothing of it for later, that the command can be run again with the same words, and that `hivemind work list` shows who holds the work.

#### Scenario: Each kind of failure

- **WHEN** `hivemind work claim move-the-button` runs while nothing listens at the address, while the server closes the connection, while it sends nothing for 10 seconds, while it answers with 401, with 404 and with 500, with 200 and a body that is no JSON, and with 200 and a work that another session holds, each in a case of its own
- **THEN** each ends with 1 within 12 seconds, its standard output is empty, and its standard error is one line that holds `move-the-button`, `hivemind work claim`, `hivemind work list` and what happened, and says that it is not known whether the record was written, that the session is not to count on it, and that the command can be run again with the same words

#### Scenario: Each command without an answer

- **WHEN** each of the six commands runs for `move-the-button` while the server closes the connection
- **THEN** each ends with 1, its standard output is empty, and its standard error is one line that holds `move-the-button`, what happened and `hivemind work list`, and says that it is not known whether the record was written, that the session is not to count on it, that `hivemind` keeps nothing of it for later, and that the command can be run again with the same words

#### Scenario: The command is run again

- **WHEN** the server writes the claim and closes the connection without an answer, and `hivemind work claim move-the-button` runs again and gets the answer
- **THEN** the first ends with 1 and the second with 0, and the second prints `Held by this session:`

#### Scenario: A command that finds what it wrote before

- **WHEN** the server does what `hivemind work open oil-the-lift --what "Oil the lift"` asks and closes the connection without an answer, and refuses the same command with `exists` when it runs again, and in another case does the same with `hivemind work release move-the-button` and `not-held`
- **THEN** the first command of each case says that it is not known whether the record was written, and the second ends with 1 and says that a work of this name is there, in the other case that no session holds the work

### Requirement: Without settings or a key a command says that nothing was sent

When the settings cannot be used or no key is set, each of the seven commands sends nothing, ends with 1, its standard output is empty, and its standard error names the file that is at fault and says that nothing was sent.

#### Scenario: Something is missing

- **WHEN** there is no settings file, the settings hold a key that does not exist, or no key is set, each in a case of its own, and each of the seven commands runs
- **THEN** each ends with 1, its standard output is empty, its standard error names that file and says that nothing was sent, and the server gets no request

### Requirement: The commands need no more of the settings than the server

The commands work also while `take` is not `true`, and while the folder for sessions does not exist.

#### Scenario: The taking is off

- **WHEN** `take` is `false`, in another case is taken out, and in a third the folder of the settings is removed, and each of the seven commands runs
- **THEN** each ends with 0 after the server got its request

### Requirement: The commands and a run wait for each other in nothing

A command of this spec waits for no run and for no other command of `hivemind`, and none of them waits for it.

#### Scenario: A run or a command is at work

- **WHEN** `hivemind work start` begins while a run waits for the end of its agent, while `hivemind work link` with W waits for the answer to its step, and while another `hivemind work start` waits for its answer, each in a case of its own
- **THEN** it sends its request within 2 seconds

#### Scenario: A command of this spec is at work

- **WHEN** `hivemind work start` waits for its answer, and a run begins, and in another case `hivemind work link` with W
- **THEN** the one that begins sends its request within 2 seconds

### Requirement: The commands keep nothing on the computer

None of the seven commands writes, changes or removes a file, and none starts a process that goes on after it.

#### Scenario: What a command leaves behind

- **WHEN** each of the seven commands runs, once while the server does what it asks, once while it refuses it and once while it cannot be reached
- **THEN** the folder that `HOME` names, `~/.hivemind` in it, the folder in which the command ran and the one for temporary files hold the same files with the same bytes as before, and no process that the command started is left

### Requirement: `hivemind work list` prints the works in three groups

When the server could read every place, the command ends with 0 and prints to its standard output the line `Held by this session:` with the works of `yours`, `Held by other sessions:` with those of `others`, and `Held by no session:` with those of `free`, in this order, and the works of a group in the order of the answer. Under a group without a work stands `  none`.

#### Scenario: Works in each group

- **WHEN** the answer gives `oil-the-lift` and `move-the-button` as `yours`, in this order, `paint-the-door` with the holder `{"session":"0a1b2c3d"}` as `others`, and nothing as `free`, each work with no other value
- **THEN** the command ends with 0, its standard error is empty, and its standard output is

```
Held by this session:
  oil-the-lift
  move-the-button
Held by other sessions:
  paint-the-door
    holder: 0a1b2c3d
Held by no session:
  none
```

#### Scenario: Works that nobody holds alone

- **WHEN** the answer gives nothing as `yours` and as `others`, and `sweep-the-hall` and `air-the-attic` as `free`, in this order, each with no other value
- **THEN** the standard output of the command is

```
Held by this session:
  none
Held by other sessions:
  none
Held by no session:
  sweep-the-hall
  air-the-attic
```

### Requirement: A list that lacks a place says which

When the answer names places that the server could not read, `hivemind work list` prints the three groups with the works that it got, and `  none that was read` under a group without a work. It ends with 1, and its standard error is one line that names each of these places, with the text that `--organisation` takes or as the works without an organisation, and says that works of them are missing from the list, so that it is not known who holds them, this session among them.

#### Scenario: Two places are missing

- **WHEN** the answer gives `move-the-button` as `yours`, nothing as `others` and as `free`, and `["Lifts & Sons",null]` as `notRead`
- **THEN** the command ends with 1, its standard error is one line that holds `Lifts & Sons` and `without an organisation`, and says that works of these are missing from the list and that it is not known who holds them, this session among them, and its standard output is

```
Held by this session:
  move-the-button
Held by other sessions:
  none that was read
Held by no session:
  none that was read
```

#### Scenario: The name of a place that looks like the output

- **WHEN** `notRead` holds `Acme`, a line feed and `Held by this session:` as one text
- **THEN** the standard error is one line that holds `Acme Held by this session:`

### Requirement: The entry of a work gives each value that the server gave

An entry is the name of the work after two spaces, and under it a line for each value that the answer gives, after four spaces: `organisation:` with the text that `--organisation` takes, or `without an organisation` when the answer has `null` there, `holder:`, `what:`, `progress:`, `waits:`, `next:`, and one `branch:` for each branch, in this order. The line of a holder gives the session, `on` with the computer, the state after a comma, and `last worked` with the time after a comma, as far as they are given. The line of a branch gives the repository, a colon and the branch, and `#` with the number of the pull request when there is one. A value that is not given has no line.

#### Scenario: Every value

- **WHEN** a work of `others` has the organisation `Lifts & Sons`, the holder `{"session":"0a1b2c3d","computer":"ada-laptop","state":"alive","workedAt":"2026-12-29T10:15:00Z"}`, `what`, `progress`, `waits` and `next` with the texts `a`, `b`, `c` and `d`, and the branches `feat/move` of `engine` with the pull request 12 and `docs/move` of `notes` without one
- **THEN** its entry is

```
  paint-the-door
    organisation: Lifts & Sons
    holder: 0a1b2c3d on ada-laptop, alive, last worked 2026-12-29T10:15:00Z
    what: a
    progress: b
    waits: c
    next: d
    branch: engine:feat/move #12
    branch: notes:docs/move
```

#### Scenario: One name in three places

- **WHEN** `free` holds `oil-the-lift` with `"organisation":"Acme"`, with `"organisation":null` and without that field, each with no other value
- **THEN** the lines under `Held by no session:` are

```
  oil-the-lift
    organisation: Acme
  oil-the-lift
    without an organisation
  oil-the-lift
```

#### Scenario: Values that are missing

- **WHEN** `organisation` is not there, `what` and `progress` are `null`, `waits` is an empty text, `next` is not there, `branches` is empty, and the holder has a computer alone beside its session, in another case the state `silent` alone, and in a third the time `2026-12-29T10:15:00Z` alone
- **THEN** the entry has no line but its name and its holder, which is `0a1b2c3d on ada-laptop`, `0a1b2c3d, silent` and `0a1b2c3d, last worked 2026-12-29T10:15:00Z`

### Requirement: Each value of the record stands in one line

In each text that a command prints from an answer, a line end becomes one space, and every other control character but the tab is left out. The line ends and the control characters are those that the spec `sessions-of-a-work` names for what a work asks. So no text of the record looks like a line of `hivemind`.

#### Scenario: A text that looks like the output

- **WHEN** `next` is `Look`, a line feed, `Held by this session:`, a carriage return and a line feed, `  paint-the-door`, U+2028, the byte `1B`, `[2K` and U+009B, and the same text stands in `what`, in `progress`, in `waits`, in a repository, in a branch, in each field of a holder, in `organisation`, in `organisations` beside `held-twice`, and in `work` beside `branch-taken`
- **THEN** in the output of `list`, of `claim` and of each refusal that gives the text it stands in one line, as `Look Held by this session:   paint-the-door [2K`

#### Scenario: The other line ends, a tab and other control characters

- **WHEN** `next` is `a`, a carriage return, `b`, U+0085, `c`, U+2029, `d`, a tab, U+0000, U+0007, U+0008, U+000B, U+000C, U+007F, U+0080 and `e`
- **THEN** it stands in one line, as `a b c d`, a tab and `e`

### Requirement: A list that was not read is no empty list

When the server gives no list, `hivemind work list` ends with 1, prints none of its three lines, and its standard error is one line that says what happened and that the works were not read, so that it is not known which this session holds.

#### Scenario: No list

- **WHEN** nothing listens at the address, the server sends nothing for 10 seconds, answers with 401 and with 500, and answers with 200 and `{}`, each in a case of its own, and `hivemind work list` runs
- **THEN** it ends with 1 within 12 seconds, its standard output is empty, and its standard error is one line that says what happened, that the works were not read, and that it is not known which this session holds

### Requirement: The key stands in no output of the commands

No command of this spec prints the key.

#### Scenario: Each way in which a command ends

- **WHEN** each of the seven commands runs while the server does what it asks, while it refuses it, while it answers with 401, and while it cannot be reached
- **THEN** `k-3f9a`, which is the key, stands in no output of them
