# holding-work

## Purpose

States how a session of Claude Code begins a work, writes down what a person asked for with it, notes how it stands, gives it back, ends it, takes over the work of another session when a person asked for that, writes down a work for another person and sees what became of it, and sees the works of others, with the commands `hivemind work start`, `add`, `claim`, `request`, `tick`, `untick`, `note`, `release`, `complete` and `list`.

The record, a work, its name, its identifier, its state, its holder, its opener, a work for a person, its request with the parts, and the requests of the computer are those of the spec `requests-to-the-server`, and the server decides everything about them. The first nine commands write the record, and `list` reads it. `hivemind work complete` is one of them when it gets the name of a work. With an identifier it tells a step, as the spec `steps-of-a-session` says, and this spec does not speak of it. The settings and the key are those of `settings-of-a-computer`, a run is that of `taking-work`, and the session that was started for a work and the id that the agent printed for it are those of `sessions-of-a-work`.

Claude Code gives each program that a session starts the variable `CLAUDE_CODE_SESSION_ID` with the id of the session, a UUID in lower case with its four hyphens.

Claude Code keeps the conversation of a session in a file while the session goes on. Each line of it is one object in JSON, such as a message, an answer of the session or the result of a tool. The form of these lines belongs to Claude Code, which can change it with each version. A session can run in the background, where nobody sits in front of it until a person opens it at a terminal.

In the scenarios the settings are complete, a key is set, `CLAUDE_CONFIG_DIR` is not set, `CLAUDE_CODE_SESSION_ID` is `f06b9564-ce5c-4a33-83f4-94fa9bf3be6f`, which is the session S that a person opened, W is the work `0b7c1f0e-5d0a-4c39-9a55-2f6f1c0a7e11` that was handed over, and the server is one that the test starts. It answers a request of a command with 200 and the work as that request leaves it, with S as its holder where it has one, and the `DELETE` of a `release` with 204, unless a scenario says otherwise. That it got a command means that it got the request, or the two, which the spec `requests-to-the-server` has for the command, and a refusal with a word has the form and the status that the same spec gives it. The conversation of S is the file `~/.claude/projects/-srv-projects/f06b9564-ce5c-4a33-83f4-94fa9bf3be6f.jsonl`, and its one line is `{"type":"user","origin":{"kind":"human"},"message":{"content":"Please take over move-the-button from the other one"}}`, unless a scenario says otherwise. A scenario that gives another message gives the whole conversation.

## ADDED Requirements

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

## MODIFIED Requirements

### Requirement: Nine commands write the record and one reads it

| Command | What it does |
| --- | --- |
| `hivemind work start <name> --what <text>`, with `--request <text>` or without, and with one or more `--part <text>` beside `--request` or without | Begins a work that this session holds |
| `hivemind work add <name> --what <text>`, with the same two options, and with `--for <person>` or without | Writes a work down that nobody holds, and with `--for` one for the person that this text names |
| `hivemind work claim <name>`, with `--said <text>` or without | Has this session hold a work that nobody holds, and with `--said` also one that another session holds, for the words in which a person asked for that |
| `hivemind work request <name>` with `--request <text>`, with one or more `--part <text>`, or with both | Writes the request of a work that this session holds, the list of its parts, or both, in place of what the work has |
| `hivemind work tick <name> <number>` | Marks the part with this number as done, of a work that this session holds |
| `hivemind work untick <name> <number>` | Marks the part with this number as not done, of a work that this session holds |
| `hivemind work note <name>` with one or more of `--progress <text>`, `--waits <text>`, `--next <text>` and `--branch <repository>:<branch>`, and with `--pr <number>` beside `--branch` | Writes how a work stands that this session holds |
| `hivemind work release <name>`, with `--next <text>` or without | Gives back a work that this session holds |
| `hivemind work complete <name>` | Ends a work that this session holds as done |
| `hivemind work list` | Prints the works |

Each but `list` takes also `--organization <organization>` or `--without-organization`. Each sends the request, or the two, that the spec `requests-to-the-server` has for it, and asks nothing at the keyboard. That spec calls the command `add` by the name `open`. The parts are sent in the order in which their options stand. The first colon of `--branch` ends the repository. The word after an option is its value, also when it begins with a hyphen, and an empty text is a value of `--progress`, `--waits` and `--next`.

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

- **WHEN** each of the ten commands runs at a terminal at which nobody types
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

### Requirement: Words that cannot be read send nothing

A command that gets another number of words than its row of the table, an option that it does not take, an option other than `--part` twice, an option without its value, `--organization` beside `--without-organization` or with an empty text, `start` or `add` without `--what` or with an empty one, `start` or `add` with `--part` and without `--request`, `--request`, `--part`, `--said` or `--for` with an empty text, `request` or `note` without one of the options of its row, a number of a part or a `--pr` that is no whole number from 1 to 4294967295, `--pr` without `--branch`, a `--branch` without a colon or with nothing before or after its first colon, or a text that is not UTF-8, sends nothing and ends with 2. Its standard output is empty, and its standard error says which words the command takes and does not repeat a text that it was given.

#### Scenario: Each kind of word

- **WHEN** `start`, `add`, `claim`, `note --next x`, `release` and `complete` run without a name and with two names, `list` with a name, `claim`, `complete` and `list` with `--next s3cret`, `start` with `--next s3cret`, `note` with `--next s3cret --next s3cret` and with `--next` at its end, `start` and `add` without `--what` and with `--what ""`, `note` without an option, with `--pr 12`, with `--branch engine:feat/move` and `--pr 0`, `--pr -1`, `--pr s3cret` and `--pr 4294967296`, with `--branch s3cret`, `--branch :s3cret` and `--branch s3cret:`, and with a `--progress` that holds the byte `FF`, each in a call of its own
- **THEN** each ends with 2, its standard output is empty, its standard error names the words of the command and does not hold `s3cret`, and the server gets no request

#### Scenario: The same faults at the other commands

- **WHEN** `add` runs with `--next s3cret`, `note` and `release` with `--what s3cret`, `start` and `add` with `--what s3cret --what s3cret`, `release` with `--next s3cret --next s3cret`, `start`, `add` and `release` with their option at the end and no value, and `start move-the-button --what Move s3cret button`, each in a call of its own
- **THEN** each ends with 2, its standard output is empty, its standard error names the words of the command and does not hold `s3cret`, and the server gets no request

#### Scenario: Each option at each fault

- **WHEN** each of the ten commands runs with `--color s3cret`, each but `note` with `--progress s3cret`, `--waits s3cret`, `--branch s3cret:a` and `--pr 12`, and `claim`, `complete` and `list` with `--what s3cret`, `note` runs with each of `--progress s3cret`, `--waits s3cret`, `--branch s3cret:a` and `--branch s3cret:a --pr 12` in which one option stands twice, and with each of `--progress`, `--waits`, `--branch` and `--pr` at its end, and the byte `FF` stands in the name, and in the value of `--what`, `--waits`, `--next`, `--branch` and `--organization`, each in a call of its own
- **THEN** each ends with 2, its standard output is empty, its standard error names the words of the command and does not hold `s3cret`, and the server gets no request

#### Scenario: Faults of the two options on the organization

- **WHEN** each command that writes the record runs with `--organization` at its end, with `--organization ""`, with `--organization s3cret --organization s3cret`, with `--without-organization` twice, and with `--organization s3cret --without-organization`, `note` and `request` run with `--organization s3cret` and with `--without-organization` as their one option, and `list` with each of the two, each in a call of its own
- **THEN** each ends with 2, its standard output is empty, its standard error names the words of the command and does not hold `s3cret`, and the server gets no request

#### Scenario: Faults of a request and its parts

- **WHEN** `start` and `add` with `--what s3cret`, and `request`, run with `--request ""`, with `--request s3cret --part ""`, with `--request s3cret --request s3cret`, with `--request` and with `--request s3cret --part` at their end, and with the byte `FF` in the value of `--request` and in that of `--part` beside `--request s3cret`, `start` and `add` with `--what s3cret --part s3cret`, `request` without an option, without a name, with two names, with `--what s3cret` and with `--request s3cret --next s3cret`, and `claim`, `tick` and `untick` with their number, `note --next s3cret`, `release`, `complete` and `list` with `--request s3cret` and with `--part s3cret`, each in a call of its own
- **THEN** each ends with 2, its standard output is empty, its standard error names the words of the command and does not hold `s3cret`, and the server gets no request

#### Scenario: Faults of the number of a part

- **WHEN** `tick` and `untick` run without a word, with a name alone, with a name and two numbers, with `--what s3cret` and with `--next s3cret` beside a name and a number, and with a name and `0`, `-1`, `1.5`, `s3cret`, an empty word, `4294967296` and the byte `FF` as the number, each in a call of its own
- **THEN** each ends with 2, its standard output is empty, its standard error names the words of the command and does not hold `s3cret`, and the server gets no request

#### Scenario: Faults of the words of a person

- **WHEN** `claim` runs with `--said ""`, with `--said` at its end, with `--said s3cret --said s3cret` and with the byte `FF` in the value of `--said`, and each of the nine other commands, with the words that it needs, runs with `--said s3cret`, each in a call of its own
- **THEN** each ends with 2, its standard output is empty, its standard error names the words of the command and does not hold `s3cret`, and the server gets no request

#### Scenario: Faults of the person that a work is for

- **WHEN** `add` with `--what s3cret` runs with `--for ""`, with `--for` at its end, with `--for s3cret --for s3cret` and with the byte `FF` in the value of `--for`, and each of the nine other commands, with the words that it needs, runs with `--for s3cret`, each in a call of its own
- **THEN** each ends with 2, its standard output is empty, its standard error names the words of the command and does not hold `s3cret`, and the server gets no request

### Requirement: A command that did what it asks prints the work

When the answers say that the command did what it asks, the command ends with 0, its standard error is empty, and its standard output is one line that says how the work is now, and under it the entry of the work as `hivemind work list` prints it, with the values of the last answer. The line is `Held by this session:` after `start`, `claim`, `request`, `tick`, `untick` and `note`, `Held by no session:` after `add`, and `Completed:` after `complete`. Only after an `add` with `--for` does the entry have the line `for:`, with the text of the answer, and after no command does it have the line `opener:`. A `release` gets no work as its answer, and prints a line of its own.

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

- **WHEN** each command that writes the record but `release` runs, and the server does what it asks and answers with `Move the button to the left` as `what` and the branch `feat/move` of `engine`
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
