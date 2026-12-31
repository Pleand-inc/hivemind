## Purpose

States how a session of Claude Code begins a work, writes down what a person asked for with it, notes how it stands, gives it back, ends it, takes over the work of another session when a person asked for that, and sees the works of others, with the commands `hivemind work start`, `add`, `claim`, `request`, `tick`, `untick`, `note`, `release`, `complete` and `list`.

The record, a work, its name, its identifier, its state, its holder, its request with the parts, and the requests of the computer are those of the spec `requests-to-the-server`, and the server decides everything about them. The first nine commands write the record, and `list` reads it. `hivemind work complete` is one of them when it gets the name of a work. With an identifier it tells a step, as the spec `steps-of-a-session` says, and this spec does not speak of it. The settings and the key are those of `settings-of-a-computer`, a run is that of `taking-work`, and the session that was started for a work and the id that the agent printed for it are those of `sessions-of-a-work`.

Claude Code gives each program that a session starts the variable `CLAUDE_CODE_SESSION_ID` with the id of the session, a UUID in lower case with its four hyphens.

Claude Code keeps the conversation of a session in a file while the session goes on. Each line of it is one object in JSON, such as a message, an answer of the session or the result of a tool. The form of these lines belongs to Claude Code, which can change it with each version. A session can run in the background, where nobody sits in front of it until a person opens it at a terminal.

In the scenarios the settings are complete, a key is set, `CLAUDE_CONFIG_DIR` is not set, `CLAUDE_CODE_SESSION_ID` is `f06b9564-ce5c-4a33-83f4-94fa9bf3be6f`, which is the session S that a person opened, W is the work `0b7c1f0e-5d0a-4c39-9a55-2f6f1c0a7e11` that was handed over, and the server is one that the test starts. It answers a request of a command with 200 and the work as that request leaves it, with S as its holder where it has one, and the `DELETE` of a `release` with 204, unless a scenario says otherwise. That it got a command means that it got the request, or the two, which the spec `requests-to-the-server` has for the command, and a refusal with a word has the form and the status that the same spec gives it. The conversation of S is the file `~/.claude/projects/-srv-projects/f06b9564-ce5c-4a33-83f4-94fa9bf3be6f.jsonl`, and its one line is `{"type":"user","origin":{"kind":"human"},"message":{"content":"Please take over move-the-button from the other one"}}`, unless a scenario says otherwise. A scenario that gives another message gives the whole conversation.

## ADDED Requirements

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

## MODIFIED Requirements

### Requirement: Nine commands write the record and one reads it

| Command | What it does |
| --- | --- |
| `hivemind work start <name> --what <text>`, with `--request <text>` or without, and with one or more `--part <text>` beside `--request` or without | Begins a work that this session holds |
| `hivemind work add <name> --what <text>`, with the same two options | Writes a work down that nobody holds |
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

A command that gets another number of words than its row of the table, an option that it does not take, an option other than `--part` twice, an option without its value, `--organization` beside `--without-organization` or with an empty text, `start` or `add` without `--what` or with an empty one, `start` or `add` with `--part` and without `--request`, `--request`, `--part` or `--said` with an empty text, `request` or `note` without one of the options of its row, a number of a part or a `--pr` that is no whole number from 1 to 4294967295, `--pr` without `--branch`, a `--branch` without a colon or with nothing before or after its first colon, or a text that is not UTF-8, sends nothing and ends with 2. Its standard output is empty, and its standard error says which words the command takes and does not repeat a text that it was given.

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

### Requirement: A command that did what it asks prints the work

When the answers say that the command did what it asks, the command ends with 0, its standard error is empty, and its standard output is one line that says how the work is now, and under it the entry of the work as `hivemind work list` prints it, with the values of the last answer. The line is `Held by this session:` after `start`, `claim`, `request`, `tick`, `untick` and `note`, `Held by no session:` after `add`, and `Completed:` after `complete`. A `release` gets no work as its answer, and prints a line of its own.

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
| `bad-request` | That the record does not take this request, because the request or a part is white space alone, one part stands twice, or the work would have parts without a request |
| `no-part` | That the work has no part with this number, with the number, and that `hivemind work list` shows the parts with their numbers |
| `branch-taken` | That another work has the branch, with its name when the answer gives one |
| `handed-over` | That the work was handed over to this session, and that `hivemind work complete` or `hivemind work fail` ends it, each with the identifier that names this session |
| `unknown-organization` | That the server knows no such organization of this person, with the text of `--organization`. Without that option, that this holds for the organization that the server uses when none is named, and that `--organization` or `--without-organization` names another place |
| `ambiguous-organization` | That more than one organization of this person has this name, and that `--organization` takes one of the identifiers, with those that the answer gives |
| `held-twice` | That this session holds a work of this name in more than one place, and that an option has to name one, with the option for each place that the answer gives |
| `session-of-another-computer` | That the record ties this session to another computer |
| Another word | That the server refused it, with the word |

A holder is given as the list gives it. A line that gives `--organization` with a text from the answer gives the text so that a POSIX shell reads it as one word: as it is when it holds only ASCII letters, digits, `-`, `_` and `.`, and else between single quotes, with `'\''` for each single quote in it.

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

#### Scenario: Words without the name of the work

- **WHEN** the server refuses `hivemind work claim move-the-button --said "take over"` with `name-not-said`, and in another case with `no-words`
- **THEN** each ends with 1, its standard output is empty, and its standard error is one line that holds `move-the-button`, says that this command wrote nothing, that another session holds the work, that the words of `--said` do not hold its name, and that a person asks for it in this session by that name

### Requirement: Without a clear answer a command says that nothing is known

When the first request of a command, or its only one, was sent or tried and its answer says neither that it did what it asks nor that it was refused, the command ends with 1, and its standard output is empty. Its standard error is one line that holds the name of the work, says what happened, that it is not known whether the record was written, that the session is not to count on it, that `hivemind` keeps nothing of it for later, that the command can be run again with the same words, and that `hivemind work list` shows who holds the work.

#### Scenario: Each kind of failure

- **WHEN** `hivemind work claim move-the-button` runs while nothing listens at the address, while the server closes the connection, while it sends nothing for 10 seconds, while it answers with 401, with 404 and with 500, each with a body that is no refusal, with 200 and a body that is no JSON, and with 200 and a work that another session holds, each in a case of its own
- **THEN** each ends with 1 within 12 seconds, its standard output is empty, and its standard error is one line that holds `move-the-button`, `hivemind work claim`, `hivemind work list` and what happened, and says that it is not known whether the record was written, that the session is not to count on it, and that the command can be run again with the same words

#### Scenario: Each command without an answer

- **WHEN** each command that writes the record runs for `move-the-button` while the server closes the connection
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

