# holding-work

## Purpose

States how a session of Claude Code begins a work, writes down what a person asked for with it, appends a part to a work, notes how it stands, gives it back, ends it, takes over the work of another session when a person asked for that, writes down a work for another person and sees what became of it, and sees the works of others, with the commands `hivemind work start`, `add`, `claim`, `request`, `append`, `tick`, `untick`, `note`, `release`, `complete` and `list`.

The record, a work, its name, its identifier, its state, its holder, its opener, a work for a person, its request with the parts, and the requests of the computer are those of the spec `requests-to-the-server`, and the server decides everything about them. The first ten commands write the record, and `list` reads it. `hivemind work complete` is one of them when it gets the name of a work. With an identifier it tells a step, as the spec `steps-of-a-session` says, and this spec does not speak of it. The settings and the key are those of `settings-of-a-computer`, a run is that of `taking-work`, and the session that was started for a work and the id that the agent printed for it are those of `sessions-of-a-work`.

Claude Code gives each program that a session starts the variable `CLAUDE_CODE_SESSION_ID` with the id of the session, a UUID in lower case with its four hyphens.

Claude Code keeps the conversation of a session in a file while the session goes on. Each line of it is one object in JSON, such as a message, an answer of the session or the result of a tool. The form of these lines belongs to Claude Code, which can change it with each version. A session can run in the background, where nobody sits in front of it until a person opens it at a terminal.

In the scenarios the settings are complete, a key is set, `CLAUDE_CONFIG_DIR` is not set, `CLAUDE_CODE_SESSION_ID` is `f06b9564-ce5c-4a33-83f4-94fa9bf3be6f`, which is the session S that a person opened, W is the work `0b7c1f0e-5d0a-4c39-9a55-2f6f1c0a7e11` that was handed over, and the server is one that the test starts. It answers a request of a command with 200 and the work as that request leaves it, with S as its holder where it has one, and the `DELETE` of a `release` with 204, unless a scenario says otherwise. That it got a command means that it got the request, or the two, which the spec `requests-to-the-server` has for the command, and a refusal with a word has the form and the status that the same spec gives it. The conversation of S is the file `~/.claude/projects/-srv-projects/f06b9564-ce5c-4a33-83f4-94fa9bf3be6f.jsonl`, and its one line is `{"type":"user","origin":{"kind":"human"},"message":{"content":"Please take over move-the-button from the other one"}}`, unless a scenario says otherwise. A scenario that gives another message gives the whole conversation.

In the scenarios on `append` nobody holds `move-the-button`, its request is `Move it`, its parts are `Left`, which is not done, and `Right`, which is done, and the server gives the work so in the list and in the answer to a claim, unless a scenario says otherwise. That S holds it means that the list gives it as one of `yours`.

## Requirements

### Requirement: Ten commands write the record and one reads it

| Command | What it does |
| --- | --- |
| `hivemind work start <name> --what <text>`, with `--request <text>` or without, and with one or more `--part <text>` beside `--request` or without | Begins a work that this session holds |
| `hivemind work add <name> --what <text>`, with the same two options, and with `--for <person>` or without | Writes a work down that nobody holds, and with `--for` one for the person that this text names |
| `hivemind work claim <name>`, with `--said <text>` or without | Has this session hold a work that nobody holds, and with `--said` also one that another session holds, for the words in which a person asked for that |
| `hivemind work request <name>` with `--request <text>`, with one or more `--part <text>`, or with both | Writes the request of a work that this session holds, the list of its parts, or both, in place of what the work has |
| `hivemind work append <name>` with one or more `--part <text>` | Writes each part behind those that the work has, of a work that nobody holds or that this session holds, and leaves the work with the holder that it had |
| `hivemind work tick <name> <number>` | Marks the part with this number as done, of a work that this session holds |
| `hivemind work untick <name> <number>` | Marks the part with this number as not done, of a work that this session holds |
| `hivemind work note <name>` with one or more of `--progress <text>`, `--waits <text>`, `--next <text>` and `--branch <repository>:<branch>`, and with `--pr <number>` beside `--branch` | Writes how a work stands that this session holds |
| `hivemind work release <name>`, with `--next <text>` or without | Gives back a work that this session holds |
| `hivemind work complete <name>` | Ends a work that this session holds as done |
| `hivemind work list` | Prints the works |

Each but `list` takes also `--organization <organization>` or `--without-organization`. Each sends the requests that the spec `requests-to-the-server` has for it, and asks nothing at the keyboard. That spec calls the command `add` by the name `open`. The parts are sent in the order in which their options stand. The first colon of `--branch` ends the repository. The word after an option is its value, also when it begins with a hyphen, and an empty text is a value of `--progress`, `--waits` and `--next`.

#### Scenario: A work from its begin to its end

- **WHEN** a session without a terminal and with a closed standard input runs `hivemind work start move-the-button --what "Move the button to the left"`, `hivemind work note move-the-button --progress "The button moved" --waits "a review" --next "Look at the phone" --branch engine:feat/move:it --pr 12`, `hivemind work list` and `hivemind work complete move-the-button`
- **THEN** each ends with 0, and the server got `start` with that text, `note` with the branch as `feat/move:it` of `engine` and the number 12, `note` with the three texts, then `GET /works`, and then `complete`, each once

#### Scenario: A work that another session is to do

- **WHEN** `hivemind work add oil-the-lift --what "Oil the lift"` runs, then `hivemind work claim oil-the-lift`, then `hivemind work release oil-the-lift --next "Buy oil"`, then `claim` and `release` once more without an option
- **THEN** each ends with 0, and the server got `open`, `claim`, `release` with `Buy oil` as what comes next, `claim`, and `release` without what comes next

#### Scenario: A work with its request

- **WHEN** a session without a terminal and with a closed standard input runs `hivemind work start move-the-button --what "Move the button" --request "Move it, and look at the phone" --part "Move it" --part "Look at the phone"`, `hivemind work tick move-the-button 2`, `hivemind work untick move-the-button 2`, `hivemind work request move-the-button --request "Move it, look at the phone, tell Ada" --part "Tell Ada" --part "Move it"`, and `request` once more with `--request "Move it"` alone and once with `--part "Move it"` alone
- **THEN** each ends with 0, and the server got `start` with the three values and the parts in this order, `tick` and `untick` with the number 2, `request` with both values and the parts in this order, `request` with the request alone, and `request` with the one part alone, each once

#### Scenario: A request for another session

- **WHEN** `hivemind work add oil-the-lift --what "Oil the lift" --request "It squeaks, oil it"` runs, and `hivemind work add air-the-attic --what "Air it" --part "Open the window" --request "Air the attic"`
- **THEN** each ends with 0, and the server got the first `open` with the request and without parts, and the second with the request and the one part

#### Scenario: A work for a person

- **WHEN** `hivemind work add oil-the-lift --what "Oil the lift" --for "Ada Park"` runs, and in another case `hivemind work add oil-the-lift --for "-ada" --what "Oil the lift" --request "It squeaks" --part "Oil it" --organization Acme`, and the server answers each with the work, open, without a holder and with the text of the command as `for`
- **THEN** each ends with 0, its standard error is empty, and the server got one `open` for the person `Ada Park`, in the other case for `-ada` with the request, the part and the organization

#### Scenario: Nobody at the terminal

- **WHEN** each command of this spec runs at a terminal at which nobody types
- **THEN** each ends with 0

#### Scenario: One value, an empty one and one that begins with a hyphen

- **WHEN** `hivemind work note move-the-button` runs with `--waits ""`, with `--next "- look at the phone"` and with `--branch engine:feat/move`, and `hivemind work release move-the-button` with `--next ""`, each in a call of its own
- **THEN** each ends with 0, and the server got that one value in each of the four, the empty ones as empty texts

#### Scenario: Values that look like options

- **WHEN** `hivemind work start move-the-button --what "- the button" --organization "-Acme"`, `hivemind work note move-the-button --progress "" --waits "--next" --branch "-engine:-feat"`, `hivemind work release move-the-button --next "--what"`, `hivemind work request move-the-button --request "--part" --part "- the button" --part "--request"` and `hivemind work note move-the-button --progress "--waits"` run
- **THEN** each ends with 0, and the server got `- the button` and `-Acme`, the branch `-feat` of `-engine`, an empty text and `--next`, `--what`, `--part` as the request with the parts `- the button` and `--request`, and `--waits` as the progress, each as the value of the option before it

#### Scenario: A work that is taken over

- **WHEN** another session holds `move-the-button`, a session without a terminal and with a closed standard input runs `hivemind work claim move-the-button --said "take over move-the-button"`, and in another case with `--organization Acme` beside it, and the server answers with the work and S as its holder
- **THEN** each ends with 0, its standard error is empty, the first line of its standard output is `Held by this session:` with the entry of the work under it, and the server got one `claim` with these words, in the other case with the organization too

#### Scenario: Words of a person that look like an option

- **WHEN** the message of the person is `--next move-the-button is yours, take it over`, and `hivemind work claim move-the-button --said "--next move-the-button is yours"` runs
- **THEN** it ends with 0, and the server got `claim` with `--next move-the-button is yours` as the words

### Requirement: Two options say of which organization a work is

`--organization` takes the name of an organization, or the identifier that the server has for it, and the command names it in each of its requests as it was given, but for the one with which `append` reads the works. With `--without-organization` a request says that the work is of no organization, and without one of the two options it says nothing of it, but for the requests of an `append` to a work that the session holds, which name the place that the list gives for the work. Which organizations there are, and which one is meant when nothing is said, is known to the server alone. `hivemind` keeps none of it and looks at no folder, file or variable for it.

#### Scenario: Each command with each option

- **WHEN** each command that writes the record runs with `--organization "Lifts & Sons"`, with `--without-organization` and with neither
- **THEN** the server got `Lifts & Sons` as the organization in each request of the first kind, no organization in each of the second, and nothing said of it in each of the third, and in none that reads the works

#### Scenario: An identifier

- **WHEN** `hivemind work claim move-the-button --organization org-1` runs
- **THEN** the server got `org-1` as the organization

#### Scenario: The list takes neither option

- **WHEN** `hivemind work list` runs with `--organization Acme`, and in another case with `--without-organization`
- **THEN** it ends with 2, and the server gets no request

#### Scenario: A folder, a file and a variable that name an organization

- **WHEN** `hivemind work start move-the-button --what "Move the button"` runs in the folder `/srv/projects/Acme`, which holds a file `.organization` with `Acme`, while `ORGANIZATION` and `HIVEMIND_ORGANIZATION` are `Acme`
- **THEN** the request says nothing of an organization

#### Scenario: A command after one that named an organization

- **WHEN** `hivemind work start move-the-button --what "Move the button" --organization Acme` ended with 0, and `hivemind work note move-the-button --progress "Half of it"` runs
- **THEN** the request of the note says nothing of an organization

#### Scenario: A work that was handed over

- **WHEN** `hivemind work complete` runs with W and `--organization Acme`, and in another case with W and `--without-organization`
- **THEN** it ends with 2, its standard error says that a work that was handed over takes no organization, the server gets no request, and no step of W is kept

### Requirement: Words that cannot be read send nothing

A command that gets another number of words than its row of the table, an option that it does not take, an option other than `--part` twice, an option without its value, `--organization` beside `--without-organization` or with an empty text, `start` or `add` without `--what` or with an empty one, `start` or `add` with `--part` and without `--request`, `--request`, `--part`, `--said` or `--for` with an empty text, `append` without `--part` or with a `--part` of white space alone, `request` or `note` without one of the options of its row, a number of a part or a `--pr` that is no whole number from 1 to 4294967295, `--pr` without `--branch`, a `--branch` without a colon or with nothing before or after its first colon, or a text that is not UTF-8, sends nothing and ends with 2. Its standard output is empty, and its standard error says which words the command takes and does not repeat a text that it was given.

#### Scenario: Each kind of word

- **WHEN** `start`, `add`, `claim`, `note --next x`, `release` and `complete` run without a name and with two names, `list` with a name, `claim`, `complete` and `list` with `--next s3cret`, `start` with `--next s3cret`, `note` with `--next s3cret --next s3cret` and with `--next` at its end, `start` and `add` without `--what` and with `--what ""`, `note` without an option, with `--pr 12`, with `--branch engine:feat/move` and `--pr 0`, `--pr -1`, `--pr s3cret` and `--pr 4294967296`, with `--branch s3cret`, `--branch :s3cret` and `--branch s3cret:`, and with a `--progress` that holds the byte `FF`, each in a call of its own
- **THEN** each ends with 2, its standard output is empty, its standard error names the words of the command and does not hold `s3cret`, and the server gets no request

#### Scenario: The same faults at the other commands

- **WHEN** `add` runs with `--next s3cret`, `note` and `release` with `--what s3cret`, `start` and `add` with `--what s3cret --what s3cret`, `release` with `--next s3cret --next s3cret`, `start`, `add` and `release` with their option at the end and no value, and `start move-the-button --what Move s3cret button`, each in a call of its own
- **THEN** each ends with 2, its standard output is empty, its standard error names the words of the command and does not hold `s3cret`, and the server gets no request

#### Scenario: Each option at each fault

- **WHEN** each command of this spec runs with `--color s3cret`, each but `note` with `--progress s3cret`, `--waits s3cret`, `--branch s3cret:a` and `--pr 12`, and `claim`, `complete` and `list` with `--what s3cret`, `note` runs with each of `--progress s3cret`, `--waits s3cret`, `--branch s3cret:a` and `--branch s3cret:a --pr 12` in which one option stands twice, and with each of `--progress`, `--waits`, `--branch` and `--pr` at its end, and the byte `FF` stands in the name, and in the value of `--what`, `--waits`, `--next`, `--branch` and `--organization`, each in a call of its own
- **THEN** each ends with 2, its standard output is empty, its standard error names the words of the command and does not hold `s3cret`, and the server gets no request

#### Scenario: Faults of the two options on the organization

- **WHEN** each command that writes the record runs with `--organization` at its end, with `--organization ""`, with `--organization s3cret --organization s3cret`, with `--without-organization` twice, and with `--organization s3cret --without-organization`, `note` and `request` run with `--organization s3cret` and with `--without-organization` as their one option, and `list` with each of the two, each in a call of its own
- **THEN** each ends with 2, its standard output is empty, its standard error names the words of the command and does not hold `s3cret`, and the server gets no request

#### Scenario: Faults of a request and its parts

- **WHEN** `start` and `add` with `--what s3cret`, and `request`, run with `--request ""`, with `--request s3cret --part ""`, with `--request s3cret --request s3cret`, with `--request` and with `--request s3cret --part` at their end, and with the byte `FF` in the value of `--request` and in that of `--part` beside `--request s3cret`, `start` and `add` with `--what s3cret --part s3cret`, `request` without an option, without a name, with two names, with `--what s3cret` and with `--request s3cret --next s3cret`, and `claim`, `tick` and `untick` with their number, `note --next s3cret`, `release`, `complete` and `list` with `--request s3cret` and with `--part s3cret`, each in a call of its own
- **THEN** each ends with 2, its standard output is empty, its standard error names the words of the command and does not hold `s3cret`, and the server gets no request

#### Scenario: Faults of the parts that are appended

- **WHEN** `append` runs with `--part s3cret` without a name and with two names, with a name and no option, with a name and `--organization s3cret` alone, with `--part` at its end, with `--part ""`, with a `--part` that is a space, two line feeds, a tab, U+00A0 and U+3000, each once alone and once behind `--part s3cret`, with the byte `FF` in the value of `--part`, and with `--part s3cret` beside `--request s3cret`, `--what s3cret` and `--next s3cret`, each in a call of its own
- **THEN** each ends with 2, its standard output is empty, its standard error names the words of the command and does not hold `s3cret`, and the server gets no request

#### Scenario: Faults of the number of a part

- **WHEN** `tick` and `untick` run without a word, with a name alone, with a name and two numbers, with `--what s3cret` and with `--next s3cret` beside a name and a number, and with a name and `0`, `-1`, `1.5`, `s3cret`, an empty word, `4294967296` and the byte `FF` as the number, each in a call of its own
- **THEN** each ends with 2, its standard output is empty, its standard error names the words of the command and does not hold `s3cret`, and the server gets no request

#### Scenario: Faults of the words of a person

- **WHEN** `claim` runs with `--said ""`, with `--said` at its end, with `--said s3cret --said s3cret` and with the byte `FF` in the value of `--said`, and each other command of this spec, with the words that it needs, runs with `--said s3cret`, each in a call of its own
- **THEN** each ends with 2, its standard output is empty, its standard error names the words of the command and does not hold `s3cret`, and the server gets no request

#### Scenario: Faults of the person that a work is for

- **WHEN** `add` with `--what s3cret` runs with `--for ""`, with `--for` at its end, with `--for s3cret --for s3cret` and with the byte `FF` in the value of `--for`, and each other command of this spec, with the words that it needs, runs with `--for s3cret`, each in a call of its own
- **THEN** each ends with 2, its standard output is empty, its standard error names the words of the command and does not hold `s3cret`, and the server gets no request

### Requirement: The name of a work has one form

A name is one or more lower-case letters from `a` to `z`, digits and hyphens. For a word of another form, each command that writes the record but `complete` sends nothing, ends with 1, and says in its standard error which form a name has. `complete` does what the spec `steps-of-a-session` says of a word that is no identifier.

#### Scenario: Names

- **WHEN** `hivemind work claim` runs with `a`, with `7-lifts` and with `-` after `--`, each in a call of its own
- **THEN** the server gets the request of each

#### Scenario: Words that are no name

- **WHEN** each command that writes the record but `complete` runs with an empty word, `Move`, `move_it`, `../settings`, `a/b`, `a?b`, `é` and `a b`, each in a call of its own
- **THEN** each ends with 1, its standard error says which form a name has, and the server gets no request

### Requirement: An identifier is no name

For a word of the form of an identifier, each command that writes the record but `complete` sends nothing, ends with 1, and says in its standard error that this is the identifier of a work that was handed over, that `hivemind work link`, `complete` and `fail` take it, and that `hivemind work list` shows the names.

#### Scenario: The identifier of a work

- **WHEN** each command that writes the record but `complete` runs with W, each with the words that it needs beside it
- **THEN** each ends with 1, its standard error holds W, says that it is the identifier of a work that was handed over, holds `hivemind work link`, `hivemind work complete`, `hivemind work fail` and `hivemind work list`, and the server gets no request

### Requirement: A command acts for the session in which it runs

A command that writes the record names the session that `CLAUDE_CODE_SESSION_ID` gives. Without that variable, and when its value is no UUID in lower case with its four hyphens, such a command sends nothing, ends with 1, and says in its standard error that it runs in no session of Claude Code. `hivemind work list` then asks without a session.

#### Scenario: The session of a person

- **WHEN** each command of this spec runs in S
- **THEN** the server gets S as the session in each request

#### Scenario: No session

- **WHEN** each command that writes the record runs without `CLAUDE_CODE_SESSION_ID`, with an empty one, with `../f06b9564`, with S in upper case and with S without its hyphens, each in a call of its own, and `hivemind work list` runs in the same five ways
- **THEN** each that writes ends with 1, says that it runs in no session of Claude Code, and sends nothing, and the list ends with 0 after the server got `GET /works` without a query

### Requirement: A session that `hivemind` started is named by the identifier of its work

When the record that the computer keeps of a work names a session whose id is `CLAUDE_CODE_SESSION_ID` or the part of it before its first hyphen, each command names the identifier of that work as its session. This holds also after the session told the end of that work. A record that cannot be read is passed over. When the records of two works name that session, a command sends nothing, ends with 1, and names the two identifiers in its standard error.

#### Scenario: The session of a work

- **WHEN** a run started a session for W, whose record holds the id `7c5dcf5d`, and each command of this spec runs, those that write with the name `paint-the-door`, with `7c5dcf5d-1c0e-4b7e-8b1a-6f0d2a9c4e55` as `CLAUDE_CODE_SESSION_ID`
- **THEN** the server gets W as the session in each request, and `7c5dcf5d` in none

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

When the answers say that the command did what it asks, the command ends with 0, its standard error is empty, and its standard output is one line that says how the work is now, and under it the entry of the work as `hivemind work list` prints it, with the values of the last answer that gives the work. The line is `Held by this session:` after `start`, `claim`, `request`, `tick`, `untick` and `note`, `Held by no session:` after `add`, `Completed:` after `complete`, and after `append` one of the first two. Only after an `add` with `--for` does the entry have the line `for:`, with the text of the answer, and after no command does it have the line `opener:`. A `release` gets no work as its answer, and prints a line of its own.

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

- **WHEN** each command that writes the record but `release` and `append` runs, and the server does what it asks and answers with `Move the button to the left` as `what` and the branch `feat/move` of `engine`
- **THEN** the first line is `Held by this session:` after `start`, `claim`, `request`, `tick`, `untick` and `note`, `Held by no session:` after `add`, and `Completed:` after `complete`, and under it stand `  move-the-button`, `    what: Move the button to the left` and `    branch: engine:feat/move` each time

#### Scenario: A note that is two requests

- **WHEN** `hivemind work note move-the-button --branch engine:feat/move --progress "Half of it"` runs, and the server answers the first request with the work with that branch, and the second with the work with the branch and the progress
- **THEN** the standard output of the command is

```
Held by this session:
  move-the-button
    progress: Half of it
    branch: engine:feat/move
```

#### Scenario: A work that this session began before

- **WHEN** this session holds `move-the-button`, `hivemind work start move-the-button --what "Move it to the right"` runs, and the server answers with the work as it was, whose `what` is `Move the button to the left`
- **THEN** the command ends with 0, and its output holds `what: Move the button to the left` and not `Move it to the right`

#### Scenario: A part that is marked

- **WHEN** the server answers `hivemind work tick move-the-button 2` with the work, whose `what` is `Move the button`, whose request is `Move it, and look at the phone`, and whose parts are `Move it`, which is not done, and `Look at the phone`, which is done
- **THEN** the command ends with 0, its standard error is empty, and its standard output is

```
Held by this session:
  move-the-button
    request: Move it, and look at the phone
    part 1, not done: Move it
    part 2, done: Look at the phone
    what: Move the button
```

#### Scenario: The person that the server names

- **WHEN** the server answers `hivemind work add oil-the-lift --what "Oil the lift" --request "Oil it" --for ben` with the work, whose `for` is `Ben Lee`, and with the opener `{"session":"f06b9564"}` beside it
- **THEN** the command ends with 0, its standard error is empty, and its standard output is

```
Held by no session:
  oil-the-lift
    for: Ben Lee
    request: Oil it
    what: Oil the lift
```

#### Scenario: A person and an opener in the answer to another command

- **WHEN** the server answers `hivemind work claim oil-the-lift`, and in another case `hivemind work add oil-the-lift --what "Oil the lift"`, with the work, whose `what` is `Oil the lift`, with `"for":"Ben Lee"` and the opener `{"session":"0a1b2c3d"}` beside it, and in further cases each other command that writes the record but `release` with the work as that command leaves it and the same two fields
- **THEN** each ends with 0, and its standard output is its line, `  oil-the-lift` and `    what: Oil the lift`, and in the further cases holds neither a line `for:` nor a line `opener:`

### Requirement: A command that the server refused says why and what the session can do

When the server refused the first request of the command, or its only one, the command ends with 1, its standard output is empty, and its standard error is one line that holds the name of the work, says that this command wrote nothing, and gives the reason for the word that stands in the answer as `code`. The message beside it is not printed.

| `code` | The line says |
| --- | --- |
| `exists` | That a work of this name is there, with its holder when the answer gives one, and that `hivemind work claim` takes one that nobody holds |
| `held`, `not-holder` | That another session holds the work, with the holder when the answer gives one, and that this session does not hold it. For `held` after a `claim` without `--said` also that `--said` takes the work over with the words in which a person asked for that in this session, by the name of the work. For `held` after a `claim` with `--said` that the server did not take the work over for these words |
| `no-words`, `name-not-said` | That another session holds the work, that the words of `--said` do not hold its name, and that a person asks for it in this session by that name |
| `not-held` | That no session holds the work, and that `hivemind work claim` takes it |
| `done` | That the work is done |
| `missing` | That no work of this name was found, that `hivemind work start` begins one, and that `hivemind work list` shows of which organization a work is, which `--organization` or `--without-organization` names |
| `bad-request` | That the record does not take this request, because the request or a part is white space alone, one part stands twice, or the work would have parts without a request. After an `add` with `--for` also that the text of `--for` can be white space alone |
| `no-part` | That the work has no part with this number, with the number, and that `hivemind work list` shows the parts with their numbers |
| `branch-taken` | That another work has the branch, with its name when the answer gives one |
| `handed-over` | That the work was handed over to this session, and that `hivemind work complete` or `hivemind work fail` ends it, each with the identifier that names this session |
| `unknown-organization` | That the server knows no such organization of this person, with the text of `--organization`. Without that option, that this holds for the organization that the server uses when none is named, and that `--organization` or `--without-organization` names another place |
| `ambiguous-organization` | That more than one organization of this person has this name, and that `--organization` takes one of the identifiers, with those that the answer gives |
| `unknown-person` | That the server knows no such person in the place that the command goes to, with the text of `--for`, and that `--organization` or `--without-organization` names another place |
| `ambiguous-person` | That the text of `--for` names more than one person there, and that `--for` takes a text that names one, with those that the answer gives |
| `held-twice` | That this session holds a work of this name in more than one place, and that an option has to name one, with the option for each place that the answer gives |
| `session-of-another-computer` | That the record ties this session to another computer |
| Another word | That the server refused it, with the word |

A holder is given as the list gives it. A line that gives `--organization` or `--for` with a text from the answer gives the text so that a POSIX shell reads it as one word: as it is when it holds only ASCII letters, digits, `-`, `_` and `.`, and else between single quotes, with `'\''` for each single quote in it.

#### Scenario: Each refusal

- **WHEN** the server refuses `start` with `exists`, `claim` with `held`, `done` and `missing`, `note` with `not-holder`, `not-held` and `branch-taken` with `"work":"paint-the-door"`, and `release` with `no-place-for-works`, the first two and `not-holder` with the holder `{"session":"0a1b2c3d","computer":"ada-laptop","state":"silent","workedAt":"2026-12-29T10:15:00Z"}`
- **THEN** each ends with 1, its standard output is empty, and its standard error is one line that holds `move-the-button`, says what the row of the word says and that this command wrote nothing, and holds `0a1b2c3d on ada-laptop, silent, last worked 2026-12-29T10:15:00Z` where the holder was given

#### Scenario: The message of a refusal

- **WHEN** the server refuses `claim` with `held` and the message `Ask at the desk.`, in another case `start` with `no-place-for-works` and that message
- **THEN** each ends with 1, its standard error says what the row of the word says, and no output holds `Ask at the desk.`

#### Scenario: The first of two requests is refused

- **WHEN** the server refuses `hivemind work note move-the-button --branch engine:feat/move --progress "Half of it"` with `branch-taken`, and `hivemind work release move-the-button --next "Look at the phone"` with `not-holder`
- **THEN** each ends with 1, its standard error says what the row of the word says and that this command wrote nothing, and the server got one request of each

#### Scenario: A refusal without its holder

- **WHEN** the server refuses `start` with `exists` and `claim` with `held`, each without `holder`, and `note` with `branch-taken` without `work`
- **THEN** each ends with 1, and its standard error is one line that says what the row of the word says and names no holder and no other work

#### Scenario: A request and a number that the record does not take

- **WHEN** the server refuses `start`, `add` and `request` with `bad-request`, and `tick` and `untick` with the number 7 with `no-part`
- **THEN** each ends with 1, its standard output is empty, and its standard error is one line that holds `move-the-button`, says that this command wrote nothing and what the row of the word says, and holds for `no-part` the number 7 and `hivemind work list`

#### Scenario: The commands on a request at a work that the session does not hold

- **WHEN** the server refuses `request`, `tick` and `untick` with `not-holder` and the holder `{"session":"0a1b2c3d"}`, with `not-held`, with `done` and with `missing`, each in a case of its own
- **THEN** each ends with 1, its standard output is empty, and its standard error is one line that holds `move-the-button`, says what the row of the word says and that this command wrote nothing, and holds `0a1b2c3d` after `not-holder`

#### Scenario: A work that was handed over

- **WHEN** the session of W runs `hivemind work complete` with the name that the list gives for that work, and the server refuses it with `handed-over`
- **THEN** the command ends with 1, its standard output is empty, and its standard error is one line that holds the name, says that this command wrote nothing and that the work was handed over to this session, and holds `hivemind work complete 0b7c1f0e-5d0a-4c39-9a55-2f6f1c0a7e11` and `hivemind work fail 0b7c1f0e-5d0a-4c39-9a55-2f6f1c0a7e11`

#### Scenario: A session that the record ties to another computer

- **WHEN** each command that writes the record runs for `move-the-button`, and the server refuses it with `session-of-another-computer`
- **THEN** each ends with 1, its standard output is empty, and its standard error is one line that holds `move-the-button`, and says that the record ties this session to another computer and that this command wrote nothing

#### Scenario: Refusals that speak of an organization

- **WHEN** the server refuses `hivemind work start move-the-button --what x --organization Acme` with `unknown-organization`, and with `ambiguous-organization` and `"organizations":["org-1","org-2"]`, `hivemind work claim move-the-button` with `unknown-organization` and with `missing`, and `hivemind work complete move-the-button` with `held-twice` and `"organizations":["Acme",null]`, each in a case of its own
- **THEN** each ends with 1, its standard output is empty, and its standard error is one line that holds `move-the-button`, says what the row of the word says and that this command wrote nothing, and holds `Acme` in the first case, `org-1` and `org-2` in the second, `--organization` and `--without-organization` in the third, those and `hivemind work list` in the fourth, and `--organization Acme` and `--without-organization` in the fifth

#### Scenario: An organization whose name is no word of a shell

- **WHEN** the server refuses `hivemind work complete move-the-button` with `held-twice` and `"organizations":["Lifts & Sons","Ada's; $(date)"]`
- **THEN** the standard error holds `--organization 'Lifts & Sons'` and `--organization 'Ada'\''s; $(date)'`

#### Scenario: An organization whose name is one word of a shell

- **WHEN** the server refuses `hivemind work complete move-the-button` with `held-twice` and `"organizations":["Org-1_b.2"]`
- **THEN** the standard error holds `--organization Org-1_b.2`

#### Scenario: Refusals that name no organization

- **WHEN** the server refuses `hivemind work start move-the-button --what x --organization Acme` with `ambiguous-organization` and `hivemind work release move-the-button` with `held-twice`, each without `organizations`
- **THEN** each ends with 1, and its standard error is one line that says what the row of the word says, with `--organization` in it

#### Scenario: A work that another session holds

- **WHEN** the server refuses `hivemind work claim move-the-button` with `held`, in another case with `--said "take over move-the-button"`, and `hivemind work note move-the-button --next x` with `not-holder`, each with the holder `{"session":"0a1b2c3d"}`
- **THEN** each ends with 1, its standard output is empty, and its standard error is one line that holds `move-the-button` and `0a1b2c3d` and says that this command wrote nothing, that of the first says that `--said` takes the work over with the words in which a person asked for that in this session by the name of the work, that of the second says that the server did not take the work over for these words, and that of the third does not hold `--said`

#### Scenario: The person of a holder in a refusal

- **WHEN** the server refuses `start` with `exists`, `claim` with `held` and `note` with `not-holder`, each with the holder `{"session":"9f8e7d6c","computer":"ben-desk","person":"Ben Lee","state":"alive"}`
- **THEN** the standard error of each holds `9f8e7d6c of Ben Lee on ben-desk, alive`

#### Scenario: Words without the name of the work

- **WHEN** the server refuses `hivemind work claim move-the-button --said "take over"` with `name-not-said`, and in another case with `no-words`
- **THEN** each ends with 1, its standard output is empty, and its standard error is one line that holds `move-the-button`, says that this command wrote nothing, that another session holds the work, that the words of `--said` do not hold its name, and that a person asks for it in this session by that name

#### Scenario: A person that the server does not know

- **WHEN** the server refuses `hivemind work add move-the-button --what x --for "Ada Park"` with `unknown-person`, and in another case the same with `--organization Acme` beside it
- **THEN** each ends with 1, its standard output is empty, and its standard error is one line that holds `move-the-button`, `Ada Park`, `--organization` and `--without-organization`, and says that this command wrote nothing and that the server knows no such person in the place that the command goes to

#### Scenario: More than one person of a name

- **WHEN** the server refuses `hivemind work add move-the-button --what x --for Ada` with `ambiguous-person` and `"persons":["Ada Park","ada-2"]`, and in another case without `persons`
- **THEN** each ends with 1, its standard output is empty, and its standard error is one line that holds `move-the-button`, says that this command wrote nothing and that `Ada` names more than one person, and holds `--for 'Ada Park'` and `--for ada-2`, in the other case `--for` and neither of these two texts

#### Scenario: A person of white space alone

- **WHEN** the server refuses `hivemind work add move-the-button --what x --for " "` with `bad-request`, and in another case the same command without `--for`
- **THEN** each ends with 1, its standard error is one line that says what the row of the word says, and that line speaks of `--for` in the first case alone

### Requirement: Without a clear answer a command says that nothing is known

This holds for each command that writes the record but `append`, whose own requirements say how it ends then. When the first request of a command, or its only one, was sent or tried and its answer says neither that it did what it asks nor that it was refused, the command ends with 1, and its standard output is empty. Its standard error is one line that holds the name of the work, says what happened, that it is not known whether the record was written, that the session is not to count on it, that `hivemind` keeps nothing of it for later, that the command can be run again with the same words, and that `hivemind work list` shows who holds the work.

#### Scenario: Each kind of failure

- **WHEN** `hivemind work claim move-the-button` runs while nothing listens at the address, while the server closes the connection, while it sends nothing for 10 seconds, while it answers with 401, with 404 and with 500, each with a body that is no refusal, with 200 and a body that is no JSON, and with 200 and a work that another session holds, each in a case of its own
- **THEN** each ends with 1 within 12 seconds, its standard output is empty, and its standard error is one line that holds `move-the-button`, `hivemind work claim`, `hivemind work list` and what happened, and says that it is not known whether the record was written, that the session is not to count on it, and that the command can be run again with the same words

#### Scenario: Each command without an answer

- **WHEN** each command that writes the record but `append` runs for `move-the-button` while the server closes the connection
- **THEN** each ends with 1, its standard output is empty, and its standard error is one line that holds `move-the-button`, what happened and `hivemind work list`, and says that it is not known whether the record was written, that the session is not to count on it, that `hivemind` keeps nothing of it for later, and that the command can be run again with the same words

#### Scenario: The first of two requests without a clear answer

- **WHEN** `hivemind work note move-the-button --branch engine:feat/move --progress "Half of it"` runs, in another case `hivemind work release move-the-button --next "Look at the phone"`, and the server answers the first request with 500
- **THEN** each ends with 1, its standard error says that it is not known whether the record was written and not that this command wrote the branch or what comes next, and the server got one request

#### Scenario: The command is run again

- **WHEN** the server writes the claim and closes the connection without an answer, and `hivemind work claim move-the-button` runs again and gets the answer
- **THEN** the first ends with 1 and the second with 0, and the second prints `Held by this session:`

#### Scenario: A command that finds what it wrote before

- **WHEN** the server does what `hivemind work add oil-the-lift --what "Oil the lift"` asks and closes the connection without an answer, and refuses the same command with `exists` when it runs again, and in another case does the same with `hivemind work release move-the-button`, which it answers with 204 when it runs again
- **THEN** the first command of each case says that it is not known whether the record was written, and the second ends with 1 and says that a work of this name is there, in the other case ends with 0 and says that this session does not hold the work

#### Scenario: A release with what comes next that finds what it wrote before

- **WHEN** the server does what both requests of `hivemind work release move-the-button --next "Look at the phone"` ask and closes the connection at the second without an answer, and refuses the first request with `not-held` when the command runs again
- **THEN** the first command says that it wrote what comes next and that it is not known whether this session still holds the work, and the second ends with 1 and says that no session holds the work

#### Scenario: A server that knows no request of a work

- **WHEN** the server answers `request`, `tick` and `untick` with 404 and a body that is no refusal
- **THEN** each ends with 1, its standard output is empty, and its standard error says that it is not known whether the record was written

### Requirement: Without settings or a key a command says that nothing was sent

When the settings cannot be used or no key is set, each command of this spec sends nothing, ends with 1, its standard output is empty, and its standard error names the file that is at fault and says that nothing was sent.

#### Scenario: Something is missing

- **WHEN** there is no settings file, the settings hold a key that does not exist, or no key is set, each in a case of its own, and each command of this spec runs
- **THEN** each ends with 1, its standard output is empty, its standard error names that file and says that nothing was sent, and the server gets no request

### Requirement: The commands need no more of the settings than the server

The commands work also while `take` is not `true`, and while the folder for sessions does not exist.

#### Scenario: The taking is off

- **WHEN** `take` is `false`, in another case is taken out, and in a third the folder of the settings is removed, and each command of this spec runs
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

No command of this spec writes, changes or removes a file, and none starts a process that goes on after it.

#### Scenario: What a command leaves behind

- **WHEN** each command of this spec runs, once while the server does what it asks, once while it refuses it and once while it cannot be reached
- **THEN** the folder that `HOME` names, `~/.hivemind` in it, the folder in which the command ran and the one for temporary files hold the same files with the same bytes as before, and no process that the command started is left

### Requirement: `hivemind work list` prints the works in three groups

When the server could read every place, the command ends with 0 and prints to its standard output the line `Held by this session:` with the works of `yours`, `Held by other sessions:` with those of `others`, and `Held by no session:` with those of `free`, in this order, and the works of a group in the order of the answer. A work that stands in the group of the works for the person of this computer, or in that of the works that the session opened for a person, stands in none of these three. Under a group without a work stands `  none`.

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

#### Scenario: Two works of other sessions

- **WHEN** the answer gives as `others` `sweep-the-hall` and `air-the-attic`, in this order, each with the holder `{"session":"0a1b2c3d"}`
- **THEN** under `Held by other sessions:` the entry of `sweep-the-hall` stands above that of `air-the-attic`

#### Scenario: A work for a person in each of the three groups

- **WHEN** the answer gives `oil-the-lift` as `yours` with `"forYou":true` and `"youOpened":true`, `paint-the-door` with the holder `{"session":"0a1b2c3d"}` as `others` with `"forYou":true`, and `sweep-the-hall` as `free` with `"forYou":false` and `"youOpened":null`, each with no other value
- **THEN** the standard output of the command is

```
Held by this session:
  oil-the-lift
Held by other sessions:
  paint-the-door
    holder: 0a1b2c3d
Held by no session:
  sweep-the-hall
```

### Requirement: A list that lacks a place says which

When the answer names places that the server could not read, `hivemind work list` prints the three groups with the works that it got, and `  none that was read` under a group without a work. It ends with 1, and its standard error is one line that names each of these places, with the text that `--organization` takes or as the works without an organization, and says that works of them are missing from the list, so that it is not known who holds them, this session among them.

#### Scenario: Two places are missing

- **WHEN** the answer gives `move-the-button` as `yours`, nothing as `others` and as `free`, and `["Lifts & Sons",null]` as `notRead`
- **THEN** the command ends with 1, its standard error is one line that holds `Lifts & Sons` and `without an organization`, and says that works of these are missing from the list and that it is not known who holds them, this session among them, and its standard output is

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

An entry is the name of the work after two spaces, and under it a line for each value that the answer gives, after four spaces: `organization:` with the text that `--organization` takes, or `without an organization` when the answer has `null` there, `holder:`, `opener:`, `for:` with the person that the work is for, `request:`, one line for each part, `what:`, `progress:`, `waits:`, `next:`, and one `branch:` for each branch, in this order. The line of a holder gives the session, `of` with the person, `on` with the computer, the state after a comma, and `last worked` with the time after a comma, as far as they are given. The line of an opener gives its session, its person and its computer in the same words. The line of a part is `part`, its number, `done:` or `not done:` after a comma, and its text. The parts stand in the order of the answer, and the first has the number 1. The line of a branch gives the repository, a colon and the branch, and `#` with the number of the pull request when there is one. A value that is not given has no line.

#### Scenario: Every value

- **WHEN** a work of `others` has the organization `Lifts & Sons`, the holder `{"session":"0a1b2c3d","computer":"ada-laptop","state":"alive","workedAt":"2026-12-29T10:15:00Z"}`, `what`, `progress`, `waits` and `next` with the texts `a`, `b`, `c` and `d`, and the branches `feat/move` of `engine` with the pull request 12 and `docs/move` of `notes` without one
- **THEN** its entry is

```
  paint-the-door
    organization: Lifts & Sons
    holder: 0a1b2c3d on ada-laptop, alive, last worked 2026-12-29T10:15:00Z
    what: a
    progress: b
    waits: c
    next: d
    branch: engine:feat/move #12
    branch: notes:docs/move
```

#### Scenario: A work with a request in each group

- **WHEN** a work of `yours`, one of `others` with the holder `{"session":"0a1b2c3d"}` and one of `free` each have the organization `Acme`, the request `r`, the parts `x`, which is done, `y`, which is not, and `z`, which is done, and `a` as `what`
- **THEN** the lines of each entry under its name are, with `    holder: 0a1b2c3d` after the first for the second work,

```
    organization: Acme
    request: r
    part 1, done: x
    part 2, not done: y
    part 3, done: z
    what: a
```

#### Scenario: A request without parts, and none

- **WHEN** a work has the request `r` and no parts, and in further cases `request` is `null`, an empty text or not there and `parts` is empty or not there
- **THEN** the entry has the line `    request: r` and no line of a part, and in the further cases neither a line of a request nor one of a part

#### Scenario: One name in three places

- **WHEN** `free` holds `oil-the-lift` with `"organization":"Acme"`, with `"organization":null` and without that field, each with no other value
- **THEN** the lines under `Held by no session:` are

```
  oil-the-lift
    organization: Acme
  oil-the-lift
    without an organization
  oil-the-lift
```

#### Scenario: Values that are missing

- **WHEN** `organization` is not there, `what` and `progress` are `null`, `waits` is an empty text, `next` is not there, `branches` is empty, and the holder has a computer alone beside its session, in another case the state `silent` alone, and in a third the time `2026-12-29T10:15:00Z` alone
- **THEN** the entry has no line but its name and its holder, which is `0a1b2c3d on ada-laptop`, `0a1b2c3d, silent` and `0a1b2c3d, last worked 2026-12-29T10:15:00Z`

#### Scenario: The person of a holder and an opener

- **WHEN** a work of `others` has the holder `{"session":"0a1b2c3d","computer":"ada-laptop","person":"Ada Park","state":"alive"}`, the opener `{"session":"9f8e7d6c","computer":"ben-desk","person":"Ben Lee"}` and the request `r`, in another case the same opener without `computer`, and in a third `{"session":"9f8e7d6c"}`
- **THEN** the lines under its name are, with `    opener: 9f8e7d6c of Ben Lee` as the second in the other case and `    opener: 9f8e7d6c` in the third,

```
    holder: 0a1b2c3d of Ada Park on ada-laptop, alive
    opener: 9f8e7d6c of Ben Lee on ben-desk
    request: r
```

#### Scenario: The person that a work is for

- **WHEN** a work of `yours`, one of `others` with the holder `{"session":"0a1b2c3d"}` and one of `free`, none of them with `forYou` or `youOpened`, each have the opener `{"session":"9f8e7d6c"}`, `"for":"Ada Park"` and the request `r`, and in further cases `for` is `null`, an empty text or not there
- **THEN** in the further cases no entry has a line `for:`, and in the first the lines of each entry under its name are, with `    holder: 0a1b2c3d` above them for the second work,

```
    opener: 9f8e7d6c
    for: Ada Park
    request: r
```

### Requirement: Each value of the record stands in one line

In each text that a command prints from an answer, a line end becomes one space, and every other control character but the tab is left out. The line ends and the control characters are those that the spec `sessions-of-a-work` names for what a work asks. So no text of the record looks like a line of `hivemind`.

#### Scenario: A text that looks like the output

- **WHEN** `next` is `Look`, a line feed, `Held by this session:`, a carriage return and a line feed, `  paint-the-door`, U+2028, the byte `1B`, `[2K` and U+009B, and the same text stands in `what`, in `progress`, in `waits`, in `request`, in the text of a part, in a repository, in a branch, in each field of a holder, in `organization`, in `organizations` beside `held-twice`, and in `work` beside `branch-taken`
- **THEN** in the output of `list`, of `claim` and of each refusal that gives the text it stands in one line, as `Look Held by this session:   paint-the-door [2K`

#### Scenario: The other line ends, a tab and other control characters

- **WHEN** `next` is `a`, a carriage return, `b`, U+0085, `c`, U+2029, `d`, a tab, U+0000, U+0007, U+0008, U+000B, U+000C, U+007F, U+0080 and `e`
- **THEN** it stands in one line, as `a b c d`, a tab and `e`

#### Scenario: The texts of a work for a person

- **WHEN** `Look`, a line feed, `Held by this session:` and the byte `1B` stand in each field of an opener and in `for` in the answer to `hivemind work list`, and in `for` in the answer to `hivemind work add` with `--for`, and in another case in `persons` beside `ambiguous-person` there
- **THEN** in the output of each it stands in one line, as `Look Held by this session:`

### Requirement: A list that was not read is no empty list

When the server gives no list, `hivemind work list` ends with 1, prints none of its three lines, and its standard error is one line that says what happened and that the works were not read, so that it is not known which this session holds.

#### Scenario: No list

- **WHEN** nothing listens at the address, the server sends nothing for 10 seconds, answers with 401 and with 500, and answers with 200 and `{}`, each in a case of its own, and `hivemind work list` runs
- **THEN** it ends with 1 within 12 seconds, its standard output is empty, and its standard error is one line that says what happened, that the works were not read, and that it is not known which this session holds

### Requirement: The key stands in no output of the commands

No command of this spec prints the key.

#### Scenario: Each way in which a command ends

- **WHEN** each command of this spec runs while the server does what it asks, while it refuses it, while it answers with 401, and while it cannot be reached
- **THEN** `k-3f9a`, which is the key, stands in no output of them

### Requirement: A start or an opening says when the record does not hold its request

When the server did what `start` or `add` asks, and the work in the answer does not have the request that the command was given, or does not have as its parts the texts that the command was given, in their order, one more line stands under the entry. It says that the record does not hold the request as this command gave it, and names `hivemind work request` as the command that writes it, after `add` with `hivemind work claim` before it. Behind `hivemind work claim` stands the option for the place that the answer gives the work: `--organization` with its organization as a line of a refusal gives it, `--without-organization` for `null`, and none when the answer says nothing of it. The command ends with 0 and its standard error is empty, because the work is there. A value that the command was not given is not compared, and neither is whether a part is done.

#### Scenario: A work that this session held before

- **WHEN** this session holds `move-the-button` with the request `Move it` and the part `Left`, and `hivemind work start move-the-button --what x` runs with `--request "Move it down"`, with `--request "Move it" --part "Right"`, with `--request "Move it" --part "Left" --part "Right"`, and in another case for a work without a request with `--request "Move it"`, each answered with the work as it was
- **THEN** each ends with 0, its standard error is empty, and its standard output is `Held by this session:`, the entry with the request and the parts of the answer, and one line that says that the record does not hold the request as this command gave it, and holds `hivemind work request`

#### Scenario: Two parts in another order

- **WHEN** the work has the request `Move it` with the parts `Left` and `Down`, and `start` runs with `--request "Move it" --part "Down" --part "Left"` and is answered with the work as it was
- **THEN** the output has the line

#### Scenario: A record that holds what was given

- **WHEN** the answer to `start` has the request and the parts that the command gave, in another case with one of the parts done, in a third the command gave a request alone and the work has that request and two parts, and in a fourth the command gave no request and the work has one
- **THEN** each ends with 0, and its output is `Held by this session:` and the entry, and no further line

#### Scenario: A server that keeps no request

- **WHEN** the server answers `add` with `--request "Oil it" --part "Buy oil"` with the work without the fields `request` and `parts`, and in another case `start` with the same two
- **THEN** each ends with 0, and the last line of its output says that the record does not hold the request as this command gave it, and holds `hivemind work request`, and for `add` `hivemind work claim` before it and no option on an organization

#### Scenario: The place of a work that was opened

- **WHEN** the server answers `add` with `--request "Oil it"` with the work without a request, with `"organization":"Lifts & Sons"`, and in another case with `null` there
- **THEN** the last line of the output holds `hivemind work claim --organization 'Lifts & Sons'`, in the other case `hivemind work claim --without-organization`, and after it `hivemind work request`

### Requirement: `hivemind work complete` says how many parts are not done

When the server did what `complete` asks, and a part of the work in the answer is not done, one more line stands under the entry. It gives how many parts are not done and how many there are, says that what is left of them goes on as a work of another name, names `hivemind work add` as the command that writes one down, and says that the words that asked for it go into its `--request`. Behind `hivemind work add` stands the option for the place that the answer gives the work, as behind `hivemind work claim` in the requirement "A start or an opening says when the record does not hold its request". The command ends with 0 and its standard error is empty.

#### Scenario: Two of five parts are not done

- **WHEN** `hivemind work complete move-the-button` is answered with the work, whose fourth and fifth part of five are not done
- **THEN** the command ends with 0, its standard error is empty, and its standard output is `Completed:`, the entry with the five parts, and one line that holds 2 and 5, says that these are not done and that what is left goes on as a work of another name, and holds `hivemind work add` and `--request`, and neither `move-the-button` nor an option on an organization

#### Scenario: The place of what is left

- **WHEN** `complete` is answered with a work of which one part is not done, with `"organization":"Lifts & Sons"`, and in another case with `null` there
- **THEN** the last line of the output holds `hivemind work add --organization 'Lifts & Sons'`, and in the other case `hivemind work add --without-organization`

#### Scenario: Nothing is left

- **WHEN** the answer to `complete` has two parts that are done, in another case a request without parts, and in a third no request
- **THEN** the output is `Completed:` and the entry, and no further line

#### Scenario: Another command while parts are not done

- **WHEN** `claim`, `note` and `tick` are answered with a work of which two parts are not done
- **THEN** the output of each is its line and the entry, and no further line

### Requirement: `--said` is sent only when a person wrote the words in this session

`hivemind work claim` with `--said` looks for the words in the conversation of the session in which it runs, and sends its request only when a message that a person wrote there holds them. The request then holds the words as the option gave them, and nothing else of the conversation. Otherwise the command sends nothing and ends with 1, its standard output is empty, and its standard error is one line that says that nothing was sent, that no message that a person wrote in this session holds the words of `--said`, that they are to be given as the person wrote them, and that a person can ask for the work in this session by its name, which the line holds. The line does not repeat the words, and holds nothing of the conversation. The command looks into the conversation also when the session holds the work already or nobody does, because only the server knows that. Without `--said` it reads no conversation. It changes nothing in the conversation.

#### Scenario: Words that a person wrote

- **WHEN** the conversation holds `Please take over move-the-button from the other one, the password is s3cret`, and `hivemind work claim move-the-button --said "take over move-the-button"` runs
- **THEN** it ends with 0, the server got one request, whose body holds `take over move-the-button` as the words, no request and no output holds `s3cret` or `from the other one`, and the file of the conversation has the bytes that it had

#### Scenario: Words that nobody wrote

- **WHEN** `hivemind work claim move-the-button` runs with `--said "take over move-the-button now"`, in another case with a space alone, and in a third with `--said "take over oil-the-lift"`, each once while nobody holds `move-the-button` and once while S holds it
- **THEN** each ends with 1, its standard output is empty, its standard error is one line that holds `move-the-button`, says that nothing was sent, that no message that a person wrote in this session holds the words, that they are to be given as the person wrote them, and that a person can ask for the work in this session by its name, and holds neither `now`, `oil-the-lift` nor `from the other one`, and the server gets no request

#### Scenario: Words without the name of the work that a person wrote

- **WHEN** `hivemind work claim move-the-button --said "from the other one"` runs
- **THEN** the server gets `claim` with these words

#### Scenario: A claim without words

- **WHEN** the conversation cannot be read, in another case is not there, and in a third is a named pipe into which nobody writes, and `hivemind work claim move-the-button` runs
- **THEN** it ends with 0 after the server got `claim` without words

### Requirement: The words are compared with one text of a message, whatever white space they have

Each run of white space counts as one space, in the words and in the text, and white space at the begin and at the end of the words counts for nothing. Words of white space alone stand in no text. Every other character has to be the same, a capital letter too. The words have to stand in one text as a whole: words that begin in one text and end in another one do not count. They do not begin or end inside a run of ASCII letters, digits and hyphens of the text, so that the name of a work is not found in a longer one.

#### Scenario: Other white space

- **WHEN** the message is `Please take`, two spaces, `over`, a line feed, a tab and `move-the-button`, and the words are `take over move-the-button`, and in another case the message is `Please take over move-the-button` and the words are a space, `take`, a line feed, `over  move-the-button` and a line feed
- **THEN** the server gets `claim` each time, with the words as the option gave them

#### Scenario: Other characters

- **WHEN** the words are `Take over move-the-button`, `takeover move-the-button`, `take over move-the-button.` and `over take move-the-button`, each in a call of its own
- **THEN** each ends with 1, and the server gets no request

#### Scenario: Words of two texts

- **WHEN** one message is `take over` and the next one `move-the-button`, and in another case one message is a list of the two texts `take over` and `move-the-button`, and the words are `take over move-the-button`
- **THEN** each ends with 1, and the server gets no request

#### Scenario: Words that begin or end inside a longer word

- **WHEN** the words are `take over move-the-button` and the message is `Please take over move-the-button-again`, `Please take over move-the-button2` and `Please retake over move-the-button`, each in a case of its own
- **THEN** each ends with 1, and the server gets no request

#### Scenario: Words beside other characters

- **WHEN** the words are `take over move-the-button` and the message is `(take over move-the-button)`, `take over move-the-button를` and `take over move-the-button-again, no, take over move-the-button.`, each in a case of its own
- **THEN** the server gets `claim` with the words each time

### Requirement: A message counts when Claude Code marks it as one of a person

A line of the conversation counts as a message of a person in two forms:

| The line | Where its text stands |
| --- | --- |
| `"type":"user"`, with `"origin":{"kind":"human"}` | In `message.content` |
| `"type":"attachment"`, whose `attachment` has `"type":"queued_command"` and `"origin":{"kind":"human"}`, for a message that was sent while the session worked | In `prompt` of `attachment` |

What stands there is one text, or a list, of which each object with `"type":"text"` gives one text in its field `text`. Fields that are not named here change nothing. No other line and no other part of a list counts, whatever words it holds: neither what the session wrote, the result of a tool, a message of another session, a notice, a text that Claude Code put in or a summary of the conversation, nor a line that is no JSON.

#### Scenario: A message in each form

- **WHEN** the conversation has as its last line a message of a person with `Please take over move-the-button` as one text, as the second text of a list that holds a picture between two texts, as one text in the form of a message that was sent while the session worked, and as a text in a list in that form, each in a case of its own and each after lines of every other kind, and `hivemind work claim move-the-button --said "take over move-the-button"` runs
- **THEN** each ends with 0, and the server gets `claim` with the words

#### Scenario: What others wrote

- **WHEN** the words stand alone in an answer of the session, which has `"type":"assistant"`, in a line with `"type":"user"` that has no `origin`, alone, with `"isMeta":true` and with `"isCompactSummary":true`, that has `peer`, `task-notification` or `Human` as `origin.kind`, or that has `"origin":"human"`, in the `content` of a part `"type":"tool_result"` of a message of a person, in a line of the form for a message that was sent while the session worked with `peer` as `kind`, in one with another `type` in `attachment`, in a line `"type":"queue-operation"`, in a part of a message of a person with `"type":"image"`, or in a line that breaks off, each in a case of its own
- **THEN** each ends with 1, and the server gets no request

#### Scenario: Lines that cannot be read beside one that can

- **WHEN** the conversation has a line that is no JSON, an empty one, `7`, one with a byte `FF`, and a message of a person whose `content` is `7`, before the message of a person with the words and after it
- **THEN** the server gets `claim` with the words

#### Scenario: Fields that this spec does not name

- **WHEN** the message of a person with the words has also the fields `"promptSource":"sdk"`, `"version":"9.9.9"` and `"future":{"kind":"peer"}`, and `"future":7` in its `origin`
- **THEN** the server gets `claim` with the words

### Requirement: The text that started a session in the background does not count

The first message of a person in a file does not count when its line has `"sessionKind":"bg"`. It is the text with which a session in the background was started, by a person or by a program, and Claude Code marks both alike. Each later message of a person in that file counts.

#### Scenario: The text of the start

- **WHEN** the first message of a person in the file has `"sessionKind":"bg"` and holds the words, once as the first line, and once after a line `"type":"user"` without `origin`, and `hivemind work claim move-the-button --said "take over move-the-button"` runs
- **THEN** each ends with 1, with the line for words that no person wrote, and the server gets no request

#### Scenario: A person who opened the session

- **WHEN** the first message of a person in the file is `Go on`, the second holds the words, both have `"sessionKind":"bg"`, and the claim with `--said` runs
- **THEN** the server gets `claim` with the words

#### Scenario: The first message of a session at a terminal

- **WHEN** the first message of a person in the file holds the words and has no `sessionKind`
- **THEN** the server gets `claim` with the words

### Requirement: The conversation of a session is the file with its id

The conversation of a session is the file `<id>.jsonl` in a folder of `projects`, where `<id>` is the value of `CLAUDE_CODE_SESSION_ID`, and `projects` is in the folder that `CLAUDE_CONFIG_DIR` names, and without that variable, or with an empty one, in `~/.claude`. This holds also for a session that `hivemind` started, which the request names by the identifier of its work. When several folders of `projects` have a file of that name, a message in each of them counts. No other file is looked at, such as the conversation of another session or that of an agent below this one.

#### Scenario: Another folder and other places

- **WHEN** the conversation is in the folder `-srv-other` of `projects`, in another case in `projects` of the folder `/srv/claude`, which `CLAUDE_CONFIG_DIR` names, while `~/.claude` has none, in a third in `~/.claude` while `CLAUDE_CONFIG_DIR` is empty, and in a fourth in two folders of `projects`, of which the second alone holds the words, and `hivemind work claim move-the-button --said "take over move-the-button"` runs in the folder `/srv/projects`
- **THEN** the server gets `claim` with the words each time

#### Scenario: A session that `hivemind` started

- **WHEN** the record of W holds the id `7c5dcf5d`, `CLAUDE_CODE_SESSION_ID` is `7c5dcf5d-1c0e-4b7e-8b1a-6f0d2a9c4e55`, the second message of a person in the file with that id holds the words, and the claim with `--said` runs
- **THEN** the server gets `claim` with W as the session and with the words

#### Scenario: The words in another file

- **WHEN** the conversation of S holds `Go on`, and the words stand in a message of a person in the file of another session beside it, in `projects/-srv-projects/f06b9564-ce5c-4a33-83f4-94fa9bf3be6f/subagents/agent-1.jsonl`, and in `projects/f06b9564-ce5c-4a33-83f4-94fa9bf3be6f.jsonl`, each in a case of its own
- **THEN** each ends with 1, and the server gets no request

### Requirement: A conversation that was not read is told apart from one without the words

When there is no conversation of the session, `hivemind work claim` with `--said` sends nothing and ends with 1, its standard output is empty, and its standard error is one line that says that nothing was sent, that no conversation of this session was found, so that nobody can tell what a person wrote in it, and that holds the folder in which it looked. When a file or a folder cannot be read and what was read does not hold the words, the line says that nothing was sent, and holds the path that could not be read and the reason. A claim without `--said` goes on as before.

#### Scenario: No conversation

- **WHEN** `projects` has no file with the id of the session, and in another case there is no `~/.claude`, and `hivemind work claim move-the-button --said "take over move-the-button"` runs
- **THEN** it ends with 1, its standard output is empty, its standard error is one line that says that nothing was sent, that no conversation of this session was found and that nobody can tell what a person wrote in it, and holds the path of `projects`, and the server gets no request

#### Scenario: A conversation that may not be read

- **WHEN** the person of the session may not read the file of the conversation, and in another case not the folder `projects`
- **THEN** the claim with `--said` ends with 1, its standard output is empty, its standard error is one line that says that nothing was sent and holds that path and that the permission is missing, and the server gets no request

#### Scenario: One of two files may not be read

- **WHEN** two folders of `projects` have a file with the id of the session, the person may not read the one, and the other holds the words, and in another case does not hold them
- **THEN** the server gets `claim` with the words, and in the other case no request, and the standard error holds the path of the file that could not be read

### Requirement: `hivemind work release` says that this session does not hold the work

When the server did what `release` asks, the command ends with 0, its standard error is empty, and its standard output is one line, which says that this session does not hold the work and gives its name. When the command named an organization, the line names it too, as it was given, and when it said that the work is of none, the line says that. A session can hold a work of the same name in another place. No entry of the work stands under it. The line does not say that nobody holds the work: the server answers in the same way when another session holds it.

#### Scenario: A work that is given back

- **WHEN** S holds `move-the-button`, and `hivemind work release move-the-button` runs, in another case with `--next "Look at the phone"`
- **THEN** the command ends with 0, its standard error is empty, and its standard output is

```
This session does not hold the work move-the-button.
```

#### Scenario: A work that this session did not hold

- **WHEN** another session holds `move-the-button`, in further cases nobody holds it, and it is done, and `hivemind work release move-the-button` runs
- **THEN** the command ends each time with 0, and its output is the same line

#### Scenario: The place that the command named

- **WHEN** S holds `move-the-button` in `Acme`, and `hivemind work release move-the-button --organization "Lifts & Sons"` runs, and in another case `hivemind work release move-the-button --without-organization`
- **THEN** the command ends with 0, and its standard output is `This session does not hold the work move-the-button of the organization Lifts & Sons.`, and in the other case `This session does not hold the work move-the-button without an organization.`

### Requirement: A command that wrote a part of what it was given says which part

When the server did what the first of the two requests of a command asks, and not what the second asks, the command ends with 1, its standard output is empty, and its standard error is one line. The line holds the name of the work and says what this command wrote: the branch after a `note`, and what comes next after a `release`. It says of the rest:

| The second request | The line says |
| --- | --- |
| Was refused | That the rest of the note was not written, and after a `release` that the work was not given back, and why, as a refusal of the first request is told for the same word |
| Has no clear answer | What happened, that it is not known whether the rest of the note was written, and after a `release` whether this session still holds the work, that the session is not to count on it, that `hivemind` keeps nothing of it for later, and that `hivemind work list` shows who holds the work |

In both cases it says that the command can be run again with the same words. It does not say that this command wrote nothing.

#### Scenario: The rest of a note is refused

- **WHEN** `hivemind work note move-the-button --branch engine:feat/move --progress "Half of it"` runs, the server does what the request with the branch asks, and it refuses the one with the progress with `not-holder` and the holder `{"session":"0a1b2c3d"}`
- **THEN** the command ends with 1, its standard output is empty, and its standard error is one line that holds `move-the-button` and `0a1b2c3d`, says that this command wrote the branch and not the rest, that another session holds the work, and that the command can be run again with the same words, and does not say that this command wrote nothing

#### Scenario: A work is not given back

- **WHEN** the session of W runs `hivemind work release` with the name that the list gives for that work and with `--next "Look at the phone"`, and the server does what the request with the text asks and refuses the other one with `handed-over`
- **THEN** the command ends with 1, its standard output is empty, and its standard error is one line that holds that name, says that this command wrote what comes next and did not give the work back, that the work was handed over to this session, and that the command can be run again with the same words, holds `hivemind work complete 0b7c1f0e-5d0a-4c39-9a55-2f6f1c0a7e11` and `hivemind work fail 0b7c1f0e-5d0a-4c39-9a55-2f6f1c0a7e11`, and does not say that this command wrote nothing

#### Scenario: Other reasons for the rest

- **WHEN** the server does what the first request of `hivemind work note move-the-button --branch engine:feat/move --progress "Half of it"` asks and refuses the second with `not-held`, `done` and `missing`, and in further cases does the same with `hivemind work release move-the-button --next "Look at the phone"` and refuses its second with `missing` and `session-of-another-computer`, each in a case of its own
- **THEN** each ends with 1, and its standard error says what the command wrote and what the row of the word says in the requirement "A command that the server refused says why and what the session can do"

#### Scenario: The rest has no clear answer

- **WHEN** `hivemind work note move-the-button --branch engine:feat/move --progress "Half of it"` runs, in another case `hivemind work release move-the-button --next "Look at the phone"`, the server does what the first request asks, and at the second closes the connection, sends nothing for 10 seconds, or answers with 500 or with 404 and `<html>`, each in a case of its own
- **THEN** each ends with 1 within 12 seconds after the first answer, its standard output is empty, and its standard error is one line that holds `move-the-button`, what happened and `hivemind work list`, says that this command wrote the branch, in the other case what comes next, that it is not known whether the rest of the note was written, in the other case whether this session still holds the work, that the session is not to count on it, that `hivemind` keeps nothing of it for later, and that the command can be run again with the same words, and does not say that this command wrote nothing

#### Scenario: The command is run again

- **WHEN** the server answered the second request of `hivemind work note move-the-button --branch engine:feat/move --progress "Half of it"` with 500, in another case that of `hivemind work release move-the-button --next "Look at the phone"`, and changed nothing for it, and the same command runs again
- **THEN** the server gets both requests again, and the command ends with 0

### Requirement: `hivemind work open` is taken as `hivemind work add`

`hivemind work open` does what `hivemind work add` does with the same words: it sends the same request, prints the same and ends with the same status, also when its words cannot be read. `hivemind` takes the word `open` and does not give it: its help, its usage lines and its messages name `add` alone.

#### Scenario: The same words behind each of the two

- **WHEN** `hivemind work add oil-the-lift --what "Oil the lift" --request "It squeaks, oil it" --part "Buy oil" --part "Oil it" --organization Acme` runs, and in another case `hivemind work open` with the same words, while the server does what the command asks, answers with the work without its request, refuses the command with `exists`, and closes the connection without an answer, each in a case of its own
- **THEN** the two send the same request, with the two parts in this order, print the same and end with the same status in each case, the standard error after the closed connection holds `hivemind work add oil-the-lift`, and no output holds `hivemind work open`

#### Scenario: Words behind `open` that cannot be read

- **WHEN** `hivemind work open` runs without a word, with a name alone, and with a name, `--what s3cret` and `--color s3cret`, each in a call of its own
- **THEN** each ends with 2, its standard output is empty, its standard error is that of `hivemind work add` with the same words and holds `hivemind work add <name> --what <text>` and neither `hivemind work open` nor `s3cret`, and the server gets no request

#### Scenario: The help

- **WHEN** `hivemind work --help`, `hivemind work add --help` and `hivemind work open --help` run
- **THEN** each ends with 0, the first lists the command `add` and no command `open`, and the other two print the same, which holds `hivemind work add` and not `hivemind work open`

### Requirement: The list prints the works for the person of this computer in a group of their own

When `free` has works whose `forYou` is `true` and whose `youOpened` is not, `hivemind work list` prints them right under the works that the session holds, under the line `For the person of this computer, and held by no session:`, in the order of the answer. Without such a work it prints nothing of this group, also when a place was not read.

#### Scenario: Two works for the person

- **WHEN** the answer gives `move-the-button` as `yours`, nothing as `others`, and as `free` `sweep-the-hall`, `oil-the-lift` with `"forYou":true`, the opener `{"session":"0a1b2c3d","computer":"ada-laptop","person":"Ada Park"}`, `"for":"Ben Lee"` and the request `It squeaks, oil it`, and `air-the-attic` with `"forYou":true` and the opener `{"session":"0a1b2c3d"}`
- **THEN** the command ends with 0, its standard error is empty, and its standard output is

```
Held by this session:
  move-the-button
For the person of this computer, and held by no session:
  oil-the-lift
    opener: 0a1b2c3d of Ada Park on ada-laptop
    for: Ben Lee
    request: It squeaks, oil it
  air-the-attic
    opener: 0a1b2c3d
Held by other sessions:
  none
Held by no session:
  sweep-the-hall
```

#### Scenario: A person at a terminal that is in no session

- **WHEN** `hivemind work list` runs without `CLAUDE_CODE_SESSION_ID`, and the answer gives `oil-the-lift` with `"forYou":true` as `free` and nothing else
- **THEN** `oil-the-lift` stands under `For the person of this computer, and held by no session:`, and `  none` under each of the three other lines

#### Scenario: A place that was not read beside a work for the person

- **WHEN** the answer gives `oil-the-lift` with `"forYou":true` as `free`, nothing as `yours` and as `others`, and `["Acme"]` as `notRead`, and in another case nothing as `free` too
- **THEN** the command ends with 1, `oil-the-lift` stands under the line of this group and `  none that was read` under each of the three other lines, and in the other case the line of this group is not printed

### Requirement: The list prints the works that the session opened for a person in a group of their own

When `others` or `free` has works whose `youOpened` is `true`, or `done` has works, `hivemind work list` prints them under the line `Opened by this session for a person:`, right above `Held by other sessions:`: first those of `others`, then those of `free`, then those of `done`, each in the order of the answer. In the place of the line `opener:`, which would name this session, an entry says how the work stands: a work of `others` has its line `holder:`, one of `free` the line `    held by no session`, and one of `done` the line `    done`. Without such a work the command prints nothing of this group, also when a place was not read.

#### Scenario: A work in each state

- **WHEN** the answer gives nothing as `yours`, as `others` `oil-the-lift` with `"youOpened":true`, the holder `{"session":"9f8e7d6c","person":"Ben Lee"}`, the opener `{"session":"f06b9564"}`, `"for":"Ben Lee"`, the request `Oil it, and tell me`, the parts `Oil it`, which is done, and `Tell me`, which is not, and the progress `Oiled at noon`, as `free` `air-the-attic` with `"youOpened":true`, `"forYou":true`, the same opener, `"for":"Ada Park"` and the organization `Acme`, and as `done` `sweep-the-hall` with the same opener, `"for":"Ben Lee"`, the request `Sweep it` and the progress `Swept`
- **THEN** the command ends with 0, its standard error is empty, and its standard output is

```
Held by this session:
  none
Opened by this session for a person:
  oil-the-lift
    holder: 9f8e7d6c of Ben Lee
    for: Ben Lee
    request: Oil it, and tell me
    part 1, done: Oil it
    part 2, not done: Tell me
    progress: Oiled at noon
  air-the-attic
    organization: Acme
    held by no session
    for: Ada Park
  sweep-the-hall
    done
    for: Ben Lee
    request: Sweep it
    progress: Swept
Held by other sessions:
  none
Held by no session:
  none
```

#### Scenario: Two works of each state

- **WHEN** the answer gives as `others` `sweep-the-hall` and `paint-the-door`, each with `"youOpened":true` and the holder `{"session":"9f8e7d6c"}`, as `free` `oil-the-lift` and `air-the-attic`, each with `"youOpened":true`, and as `done` `wash-the-stairs` and `move-the-button`
- **THEN** the names under `Opened by this session for a person:` are `sweep-the-hall`, `paint-the-door`, `oil-the-lift`, `air-the-attic`, `wash-the-stairs` and `move-the-button`, in this order

#### Scenario: Works of both groups

- **WHEN** the answer gives as `free` `oil-the-lift` with `"youOpened":true` and `air-the-attic` with `"forYou":true`
- **THEN** `air-the-attic` stands under `For the person of this computer, and held by no session:`, and right under its entry come `Opened by this session for a person:` and `oil-the-lift`

#### Scenario: A server that knows no work for a person

- **WHEN** the answer gives a work as `yours`, one as `others` and one as `free`, none with `opener`, `for`, `forYou` or `youOpened`, and has no `done`, in another case with `null` for each of the five, and in a third with `false` for the two marks and `[]` as `done`
- **THEN** the standard output has the three lines `Held by this session:`, `Held by other sessions:` and `Held by no session:` with one work under each, no other line that begins without a space, and no line `opener:` or `for:`

### Requirement: `hivemind work append` writes the given parts behind those of a work

The command has the work hold the parts that it held, each in its place, with its text and with its mark, and behind them the parts that the command was given, in the order in which their options stand and each as not done. Every other value of the work stays as it was. It takes the parts that the work held from the answer to its claim, and never from the list of the works, in which a server can shorten a text.

#### Scenario: Two parts behind two others

- **WHEN** the work has also the texts `a`, `b`, `c` and `d` as `what`, `progress`, `waits` and `next`, and the branch `feat/move` of `engine`, and `hivemind work append move-the-button --part "Oil it" --part "Buy oil"` runs
- **THEN** the command ends with 0, its standard error is empty, the server got the works, a claim, one `request` with the parts `Left`, `Right`, `Oil it` and `Buy oil` in this order and nothing else, and a release, each once, and the standard output of the command is

```
Held by no session:
  move-the-button
    request: Move it
    part 1, not done: Left
    part 2, done: Right
    part 3, not done: Oil it
    part 4, not done: Buy oil
    what: a
    progress: b
    waits: c
    next: d
    branch: engine:feat/move
```

#### Scenario: A work with a request and no part

- **WHEN** the work has the request `Move it` and no parts, and `hivemind work append move-the-button --part "Oil it"` runs
- **THEN** it ends with 0, and the server got `request` with the part `Oil it` alone

#### Scenario: A list that shortens a text

- **WHEN** the list gives the first part as `Le…`, in one case for a work that nobody holds and in another for one that S holds, and `hivemind work append move-the-button --part "Oil it"` runs
- **THEN** it ends with 0, the server got `request` with the parts `Left`, `Right` and `Oil it`, and the output holds `part 1, not done: Left`

#### Scenario: Parts that look like options

- **WHEN** `hivemind work append move-the-button --part "--part" --part "- oil it"` runs
- **THEN** it ends with 0, and the server got `request` with `Left`, `Right`, `--part` and `- oil it`

### Requirement: `hivemind work append` leaves the work with the holder that it had

Whether the session holds the work before the command is what the list of the works says that the command reads first. When the session held it, the command gives it back in no case, whatever became of its other requests, and its output begins with `Held by this session:`. When the session did not hold it, the command gives it back after its claim was done, also when its parts were refused or had no clear answer, and the output of a command that did what it asks begins with `Held by no session:`.

#### Scenario: A work that this session holds

- **WHEN** S holds the work, and `hivemind work append move-the-button --part "Oil it"` runs
- **THEN** it ends with 0, its standard error is empty, the server got no release, and the output is `Held by this session:` and the entry with `part 3, not done: Oil it`

#### Scenario: A work that nobody holds

- **WHEN** `hivemind work append move-the-button --part "Oil it"` runs
- **THEN** it ends with 0, its standard error is empty, the last request that the server got is a release, and the first line of the output is `Held by no session:`

#### Scenario: The parts of a held work are not written

- **WHEN** S holds the work, `hivemind work append move-the-button --part "Oil it"` runs, and the server refuses the parts with `bad-request`, in further cases refuses the claim with `missing`, answers the claim or the parts with 500, or closes the connection at one of the two
- **THEN** each ends with 1, and the server got no release

#### Scenario: A work that is not given its parts

- **WHEN** `hivemind work append move-the-button --part "Oil it"` runs, and the server refuses the parts with `bad-request`, in another case answers them with 500
- **THEN** the last request that the server got is a release

#### Scenario: Another work that this session holds

- **WHEN** S holds `paint-the-door` alone, and `hivemind work append move-the-button --part "Oil it"` runs
- **THEN** the last request that the server got is a release of `move-the-button`

### Requirement: A part that the work has already is not written a second time

A given part whose text a part of the work has, to the character, is left out of the parts that the command writes, whether the part of the work is done or not. When the work has every given part, the command sends no parts. It ends as a command that did what it asks, and one more line stands under the entry, which says that the work had these parts already, that the command did not write them again, and which they are, with their numbers. A text that stands twice among the given parts, and that no part of the work has, is sent twice, and the server refuses such a list with `bad-request`.

#### Scenario: One of two parts is there

- **WHEN** `hivemind work append move-the-button --part "Right" --part "Oil it"` runs
- **THEN** it ends with 0, its standard error is empty, the server got `request` with the parts `Left`, `Right` and `Oil it`, and the output is `Held by no session:`, the entry with the three parts, of which the second is done, and one line that says that the work had `part 2` already and that this command did not write it again

#### Scenario: Each part is there

- **WHEN** `hivemind work append move-the-button --part "Right" --part "Left"` runs, and in another case while S holds the work
- **THEN** each ends with 0, its standard error is empty, the server got no `request` and in the other case no release, the output has the entry with the two parts as they were and one line with `part 1, part 2`, and the first line of the output is `Held by no session:`, in the other case `Held by this session:`

#### Scenario: No part is there

- **WHEN** `hivemind work append move-the-button --part "Oil it"` runs
- **THEN** the output is `Held by no session:` and the entry, and no further line

#### Scenario: Texts that are nearly the same

- **WHEN** `hivemind work append move-the-button --part "left" --part "Left " --part "Lef"` runs
- **THEN** the server got `request` with `Left`, `Right`, `left`, `Left ` and `Lef`

#### Scenario: One text twice

- **WHEN** `hivemind work append move-the-button --part "Oil it" --part "Oil it"` runs, and in another case `--part "Left" --part "Left"`
- **THEN** the server got `request` with `Oil it` twice at the end, and when it refuses that with `bad-request`, the command ends with 1 and its standard error says that a part stands twice, and in the other case the command ends with 0, the server got no `request`, and the last line of the output names `part 1` once

#### Scenario: The command is run again

- **WHEN** the server did what each request of `hivemind work append move-the-button --part "Oil it"` asks but closed the connection at the parts without an answer, and the same command runs again
- **THEN** the first ends with 1, and the second with 0 after the server got no second `request`

### Requirement: `hivemind work append` goes to the work in the place that the command names, or in which the session holds it

With one of the two options on the organization, the work is the one of this name in that place. Without one, it is the one of this name that the session holds, in whatever place it is, and when the session holds none, the one in the place that the server uses when a claim names none. The claim and the parts for a work that the session holds then name the place that the list gives for it. A work for which the list gives no place is one without an organization for `--without-organization`, and without an option its requests say nothing of a place.

#### Scenario: A work that this session holds in an organization

- **WHEN** the list gives the work as one of `yours` with `"organization":"Lifts & Sons"`, in another case with `null` there, and `hivemind work append move-the-button --part "Oil it"` runs
- **THEN** it ends with 0, the server got the claim and the parts for `Lifts & Sons`, in the other case for no organization, and got no release

#### Scenario: A work of this name in another place

- **WHEN** S holds a work of this name in `Acme`, the list gives one in `Lifts & Sons` as `free`, and in another case one without an organization, and `hivemind work append move-the-button --part "Oil it"` runs with `--organization "Lifts & Sons"`, in the other case with `--without-organization`
- **THEN** it ends with 0, and the server got the claim, the parts and a release for that place

#### Scenario: The place of the option

- **WHEN** S holds the work in `Acme`, and `hivemind work append move-the-button --part "Oil it" --organization Acme` runs, and in another case S holds it without an organization and the command has `--without-organization`
- **THEN** it ends with 0, and the server got no release

#### Scenario: A work of this name without an organization beside a named one

- **WHEN** S holds a work of this name without an organization, and the command runs with `--organization Acme`, which the list does not name
- **THEN** the server got the claim for `Acme`, and a release for it after the parts

#### Scenario: A work that nobody holds in an organization

- **WHEN** the list gives the work in `Acme` as `free`, and the command runs without one of the two options
- **THEN** each request that the server got says nothing of an organization

#### Scenario: A work for which the list gives no place

- **WHEN** the list gives the work as one of `yours` without the field `organization`, and the command runs without one of the two options, in another case with `--without-organization`
- **THEN** it ends with 0, and the server got no release, and the claim and the parts without a word on an organization, in the other case for no organization

### Requirement: `hivemind work append` stops when the list does not tell whether the session holds the work

The command then sends nothing after the list and ends with 1, its standard output is empty, and its standard error is one line that holds the name of the work and says that this command wrote nothing and why:

| The list | The line says |
| --- | --- |
| Gives works of this name in more than one place as `yours`, and the command has none of the two options | What it says for `held-twice`, with the option for each of these places |
| Names places that the server could not read, and the command has none of the two options, or the list gives no work of this name in the place of the option | Which places these are, that it is not known whether this session holds the work, and that the command can be run again with the same words |
| Gives no work of this name with the text of `--organization`, and gives one of another organization as `yours` | That the session holds a work of this name, with the option for each such place, and that it is not known whether the text of `--organization` names the same organization |

#### Scenario: Works of this name in two places

- **WHEN** the list gives the work as one of `yours` with `Lifts & Sons` and with `null` as its organization, and the command runs without one of the two options
- **THEN** it ends with 1, its standard output is empty, its standard error is one line that holds `move-the-button`, `--organization 'Lifts & Sons'` and `--without-organization`, and says that this command wrote nothing, that this session holds a work of this name in more than one place and that an option has to name one, and the server got the works alone

#### Scenario: A place that was not read

- **WHEN** the list has `["Acme"]` as `notRead` and gives no work, and the command runs without one of the two options, in further cases with `--organization Acme`, with `--organization "Lifts & Sons"`, with `--without-organization`, and without one while the list gives the work as `yours`
- **THEN** each ends with 1, its standard output is empty, its standard error is one line that holds `move-the-button` and `Acme`, and says that this command wrote nothing, that the server could not read each place, that it is not known whether this session holds the work, and that the command can be run again with the same words, and the server got the works alone

#### Scenario: A place that was not read beside the one of the option

- **WHEN** the list has `["Acme"]` as `notRead` and gives the work in `Lifts & Sons` as `free`, in another case as one of `yours`, in a third as one of `others`, and the command runs with `--organization "Lifts & Sons"`
- **THEN** the server got the claim for `Lifts & Sons` each time

#### Scenario: An organization that is named by its identifier

- **WHEN** S holds the work in `Acme` and in `Lifts & Sons`, and the command runs with `--organization org-1`, and in another case while S holds none and the list gives the work in `Acme` as `free`
- **THEN** it ends with 1, its standard output is empty, its standard error is one line that holds `move-the-button`, `--organization org-1`, `--organization Acme` and `--organization 'Lifts & Sons'`, and says that this command wrote nothing, that this session holds a work of this name and that it is not known whether they name the same organization, and the server got the works alone, and in the other case the server got the claim for `org-1`

### Requirement: `hivemind work append` that does not get hold of the work writes no part and says why

When the works were not read, when the server refuses the claim, and when the claim has no clear answer, the command sends nothing after that and ends with 1, its standard output is empty, and its standard error is one line that holds the name of the work and says that this command wrote nothing. The line says further:

| What happened | The line says |
| --- | --- |
| The works were not read | What happened, that it is not known whether this session holds the work, and that the command can be run again with the same words |
| The claim was refused with `held` | That another session holds the work, with the holder when the answer gives one, that this session does not hold it, and that the command can be run again when no session holds the work, which `hivemind work list` shows |
| The claim was refused with another word | What a refusal of another command says for this word |
| The claim has no clear answer, and the session did not hold the work | What happened, that it is not known whether this session holds the work now, that the session is not to count on it, that `hivemind work release` with the name, and with the option on the organization that the command was given, gives it back, and that the command can be run again after that |
| The claim has no clear answer, and the session held the work | What happened, that this session held the work before and that this command did not give it back, and that the command can be run again with the same words |

#### Scenario: The works are not read

- **WHEN** nothing listens at the address, and in further cases the server closes the connection at the first request, answers it with 500, with 200 and `{}`, and with 404 and the code `no-record`, and `hivemind work append move-the-button --part "Oil it"` runs
- **THEN** each ends with 1, its standard output is empty, its standard error is one line that holds `move-the-button` and what happened, and says that this command wrote nothing, that it is not known whether this session holds the work, and that the command can be run again with the same words, and a server that listens got one request

#### Scenario: A work that another session holds

- **WHEN** the server refuses the claim with `held` and the holder `{"session":"0a1b2c3d","computer":"ada-laptop","state":"alive"}`, and in another case without a holder
- **THEN** the command ends with 1, its standard output is empty, and its standard error is one line that holds `move-the-button` and `hivemind work list`, says that this command wrote nothing, that another session holds the work, that this session does not hold it and that the command can be run again when no session holds it, holds `0a1b2c3d on ada-laptop, alive` in the first case, and does not hold `--said`, and the server got the works and the claim alone

#### Scenario: A work that is not there or done

- **WHEN** the server refuses the claim with `missing`, with `done`, with `session-of-another-computer`, with the word `busy`, and after `--organization Acme` with `unknown-organization` and with `ambiguous-organization`, each in a case of its own
- **THEN** each ends with 1, its standard output is empty, and its standard error is that of `hivemind work claim` with the same words and the same refusal, and the server got the works and the claim alone

#### Scenario: A claim without a clear answer

- **WHEN** the server answers the claim with 500, in another case closes the connection there
- **THEN** the command ends with 1, its standard output is empty, and its standard error is one line that holds `move-the-button`, what happened, `hivemind work release move-the-button` and `hivemind work list`, and says that this command wrote nothing, that it is not known whether this session holds the work now, that the session is not to count on it, and that the command can be run again after the release, and the server got the works and the claim alone

#### Scenario: A claim for an organization without a clear answer

- **WHEN** the command has `--organization "Lifts & Sons"`, in another case `--without-organization`, and the server answers the claim with 500
- **THEN** its standard error holds `hivemind work release move-the-button --organization 'Lifts & Sons'`, in the other case `hivemind work release move-the-button --without-organization`

#### Scenario: A claim of a held work without a clear answer

- **WHEN** S holds the work, and the server answers the claim with 500
- **THEN** the command ends with 1, its standard output is empty, and its standard error is one line that holds `move-the-button` and `500`, says that this command wrote nothing, that this session held the work before and that this command did not give it back, and that the command can be run again with the same words, and does not hold `hivemind work release`

### Requirement: `hivemind work append` that did a part of what it asks says what is written and who holds the work

When the claim was done, and the parts or the release after it did not do what they ask, the command ends with 1, its standard output is empty, and its standard error is one line that holds the name of the work. The line first says what became of the parts, and then what became of the hold:

| The parts | The line says |
| --- | --- |
| Were written | That this command wrote the parts |
| Were all there before | That the work had the parts already |
| Were refused | That this command wrote no part, and why, as a refusal of `request` is told for the same word |
| Have no clear answer | What happened, that it is not known whether this command wrote the parts, that the session is not to count on it, and that the command can be run again with the same words, which writes no part twice |

| The hold | The line says |
| --- | --- |
| The session held the work before | That this session held it before and that this command did not give it back |
| The release was done | That this session does not hold the work, because this command gave it back |
| The release was refused | That this command took the work and did not give it back, and why, that `hivemind work list` shows who holds it, and, unless the reason is `handed-over` or `session-of-another-computer`, that `hivemind work release` with the name gives it back |
| The release has no clear answer | What happened, that it is not known whether this session still holds the work, that `hivemind work release` with the name gives it back, and that `hivemind work list` shows who holds it |

When the release was refused or has no clear answer, the line says that the command is to be run again only after the release, if it says that it can be run again. `hivemind work release` stands in the line with the option on the organization that the command was given, as a line of a refusal gives it.

#### Scenario: The parts are refused

- **WHEN** the server refuses the parts with `bad-request`, and does what the release asks
- **THEN** the command ends with 1, its standard output is empty, its standard error is one line that holds `move-the-button`, says first that this command wrote no part, then what `bad-request` says after `hivemind work request`, and last that this session does not hold the work, because this command gave it back, and does not hold `hivemind work release`, and the server got one release

#### Scenario: The parts are refused for another reason

- **WHEN** the server refuses the parts with `not-held`, `done` and `missing`, each in a case of its own, and does what the release asks
- **THEN** each ends with 1, and its standard error says that this command wrote no part, what the same word says after `hivemind work request`, and that this session does not hold the work

#### Scenario: The parts of a work that this session holds are refused

- **WHEN** S holds the work, and the server refuses the parts with `bad-request`, in another case with `not-holder` and the holder `{"session":"0a1b2c3d"}`
- **THEN** the command ends with 1, its standard error says that this command wrote no part and why, with `0a1b2c3d` in the other case, and that this session held the work before and that this command did not give it back

#### Scenario: The parts have no clear answer

- **WHEN** the server answers the parts with 500, in further cases closes the connection there, and answers with 200 and the work without the new part, and does what the release asks
- **THEN** each ends with 1, its standard output is empty, and its standard error is one line that holds `move-the-button` and what happened, says that it is not known whether this command wrote the parts, that the session is not to count on it, that the command can be run again with the same words, which writes no part twice, and that this session does not hold the work, because this command gave it back

#### Scenario: The work is not given back

- **WHEN** the server does what the parts ask, and answers the release with 500, in further cases closes the connection there, and refuses it with the word `busy`
- **THEN** each ends with 1, its standard output is empty, and its standard error is one line that holds `move-the-button`, `hivemind work release move-the-button` and `hivemind work list`, says that this command wrote the parts, and in the first two cases what happened and that it is not known whether this session still holds the work, in the third that this command took the work and did not give it back and why, and in none that the command can be run again

#### Scenario: A work that no release gives back

- **WHEN** the server does what the parts ask, and refuses the release with `handed-over`, in another case with `session-of-another-computer`
- **THEN** each ends with 1, and its standard error says that this command wrote the parts, that it took the work and did not give it back, what the word says after `hivemind work release`, and that `hivemind work list` shows who holds it, and does not hold `hivemind work release`

#### Scenario: Parts that were there, and a work that is not given back

- **WHEN** `hivemind work append move-the-button --part "Left"` runs, and the server answers the release with 500
- **THEN** the command ends with 1, and its standard error says that the work had the parts already, that it is not known whether this session still holds the work, and holds `hivemind work release move-the-button`

#### Scenario: Neither the parts nor the release has a clear answer

- **WHEN** the server closes the connection at the parts and at the release, in further cases answers the parts with 500 and refuses the release with `busy`, and refuses the parts with `bad-request` and answers the release with 500, and the command has `--organization "Lifts & Sons"`, and in a last case does the first with `--without-organization`
- **THEN** each ends with 1, its standard output is empty, and its standard error is one line that says what the rows of the two say, holds `hivemind work release move-the-button --organization 'Lifts & Sons'`, in the last case `hivemind work release move-the-button --without-organization`, and says in each but the one with `bad-request` that the command can be run again after the release

#### Scenario: A server that is silent

- **WHEN** the server sends nothing after the parts and nothing after the release
- **THEN** the command ends with 1 within 24 seconds after the answer to the claim
