# holding-work

## RENAMED Requirements

- FROM: `### Requirement: Two options say of which organisation a work is`
- TO: `### Requirement: Two options say of which organization a work is`

## MODIFIED Requirements

### Requirement: Nine commands write the record and one reads it

| Command | What it does |
| --- | --- |
| `hivemind work start <name> --what <text>`, with `--request <text>` or without, and with one or more `--part <text>` beside `--request` or without | Begins a work that this session holds |
| `hivemind work open <name> --what <text>`, with the same two options | Writes a work down that nobody holds |
| `hivemind work claim <name>`, with `--said <text>` or without | Has this session hold a work that nobody holds, and with `--said` also one that another session holds, for the words in which a person asked for that |
| `hivemind work request <name>` with `--request <text>`, with one or more `--part <text>`, or with both | Writes the request of a work that this session holds, the list of its parts, or both, in place of what the work has |
| `hivemind work tick <name> <number>` | Marks the part with this number as done, of a work that this session holds |
| `hivemind work untick <name> <number>` | Marks the part with this number as not done, of a work that this session holds |
| `hivemind work note <name>` with one or more of `--progress <text>`, `--waits <text>`, `--next <text>` and `--branch <repository>:<branch>`, and with `--pr <number>` beside `--branch` | Writes how a work stands that this session holds |
| `hivemind work release <name>`, with `--next <text>` or without | Gives back a work that this session holds |
| `hivemind work complete <name>` | Ends a work that this session holds as done |
| `hivemind work list` | Prints the works |

Each but `list` takes also `--organization <organization>` or `--without-organization`. Each sends the one request that the spec `requests-to-the-server` has for it, and asks nothing at the keyboard. The parts are sent in the order in which their options stand. The first colon of `--branch` ends the repository. The word after an option is its value, also when it begins with a hyphen, and an empty text is a value of `--progress`, `--waits` and `--next`.

#### Scenario: A work from its begin to its end

- **WHEN** a session without a terminal and with a closed standard input runs `hivemind work start move-the-button --what "Move the button to the left"`, `hivemind work note move-the-button --progress "The button moved" --waits "a review" --next "Look at the phone" --branch engine:feat/move:it --pr 12`, `hivemind work list` and `hivemind work complete move-the-button`
- **THEN** each ends with 0, and the server got `start` with that text, `note` with these five values, the branch as `feat/move:it` of `engine`, then `GET /works`, and then `complete`, each once

#### Scenario: A work that another session is to do

- **WHEN** `hivemind work open oil-the-lift --what "Oil the lift"` runs, then `hivemind work claim oil-the-lift`, then `hivemind work release oil-the-lift --next "Buy oil"`, then `claim` and `release` once more without an option
- **THEN** each ends with 0, and the server got `open`, `claim`, `release` with `Buy oil` as what comes next, `claim`, and `release` without what comes next

#### Scenario: A work with its request

- **WHEN** a session without a terminal and with a closed standard input runs `hivemind work start move-the-button --what "Move the button" --request "Move it, and look at the phone" --part "Move it" --part "Look at the phone"`, `hivemind work tick move-the-button 2`, `hivemind work untick move-the-button 2`, `hivemind work request move-the-button --request "Move it, look at the phone, tell Ada" --part "Tell Ada" --part "Move it"`, and `request` once more with `--request "Move it"` alone and once with `--part "Move it"` alone
- **THEN** each ends with 0, and the server got `start` with the three values and the parts in this order, `tick` and `untick` with the number 2, `request` with both values and the parts in this order, `request` with the request alone, and `request` with the one part alone, each once

#### Scenario: A request for another session

- **WHEN** `hivemind work open oil-the-lift --what "Oil the lift" --request "It squeaks, oil it"` runs, and `hivemind work open air-the-attic --what "Air it" --part "Open the window" --request "Air the attic"`
- **THEN** each ends with 0, and the server got the first `open` with the request and without parts, and the second with the request and the one part

#### Scenario: Nobody at the terminal

- **WHEN** each of the ten commands runs at a terminal at which nobody types
- **THEN** each ends with 0

#### Scenario: One value, an empty one and one that begins with a hyphen

- **WHEN** `hivemind work note move-the-button` runs with `--waits ""`, with `--next "- look at the phone"` and with `--branch engine:feat/move`, and `hivemind work release move-the-button` with `--next ""`, each in a call of its own
- **THEN** each ends with 0, and the server got that one value in each of the four, the empty ones as empty texts

#### Scenario: Values that look like options

- **WHEN** `hivemind work start move-the-button --what "- the button" --organization "-Acme"`, `hivemind work note move-the-button --progress "" --waits "--next" --branch "-engine:-feat"`, `hivemind work release move-the-button --next "--what"`, `hivemind work request move-the-button --request "--part" --part "- the button" --part "--request"` and `hivemind work note move-the-button --progress "--waits"` run
- **THEN** each ends with 0, and the server got `- the button` and `-Acme`, an empty text, `--next` and the branch `-feat` of `-engine`, `--what`, `--part` as the request with the parts `- the button` and `--request`, and `--waits` as the progress, each as the value of the option before it

#### Scenario: A work that is taken over

- **WHEN** another session holds `move-the-button`, a session without a terminal and with a closed standard input runs `hivemind work claim move-the-button --said "take over move-the-button"`, and in another case with `--organization Acme` beside it, and the server answers with the work and S as its holder
- **THEN** each ends with 0, its standard error is empty, the first line of its standard output is `Held by this session:` with the entry of the work under it, and the server got one `claim` with these words, in the other case with the organization too

#### Scenario: Words of a person that look like an option

- **WHEN** the message of the person is `--next move-the-button is yours, take it over`, and `hivemind work claim move-the-button --said "--next move-the-button is yours"` runs
- **THEN** it ends with 0, and the server got `claim` with `--next move-the-button is yours` as the words

### Requirement: Two options say of which organization a work is

`--organization` takes the name of an organization, or the identifier that the server has for it, and the command names it in its request as it was given. With `--without-organization` the request says that the work is of no organization, and without one of the two options it says nothing of it. Which organizations there are, and which one is meant when nothing is said, is known to the server alone. `hivemind` keeps none of it and looks at no folder, file or variable for it.

#### Scenario: Each command with each option

- **WHEN** each command that writes the record runs with `--organization "Lifts & Sons"`, with `--without-organization` and with neither
- **THEN** the server got `Lifts & Sons` as the organization in each request of the first kind, `null` in each of the second, and no field `organization` in each of the third

#### Scenario: An identifier

- **WHEN** `hivemind work claim move-the-button --organization org-1` runs
- **THEN** the server got `org-1` as the organization

#### Scenario: A folder, a file and a variable that name an organization

- **WHEN** `hivemind work start move-the-button --what "Move the button"` runs in the folder `/srv/projects/Acme`, which holds a file `.organization` with `Acme`, while `ORGANIZATION` and `HIVEMIND_ORGANIZATION` are `Acme`
- **THEN** the request has no field `organization`

#### Scenario: A command after one that named an organization

- **WHEN** `hivemind work start move-the-button --what "Move the button" --organization Acme` ended with 0, and `hivemind work note move-the-button --progress "Half of it"` runs
- **THEN** the request of the note has no field `organization`

#### Scenario: A work that was handed over

- **WHEN** `hivemind work complete` runs with W and `--organization Acme`, and in another case with W and `--without-organization`
- **THEN** it ends with 2, its standard error says that a work that was handed over takes no organization, the server gets no request, and no step of W is kept

### Requirement: Words that cannot be read send nothing

A command that gets another number of words than its row of the table, an option that it does not take, an option other than `--part` twice, an option without its value, `--organization` beside `--without-organization` or with an empty text, `start` or `open` without `--what` or with an empty one, `start` or `open` with `--part` and without `--request`, `--request`, `--part` or `--said` with an empty text, `request` or `note` without one of the options of its row, a number of a part or a `--pr` that is no whole number from 1 to 4294967295, `--pr` without `--branch`, a `--branch` without a colon or with nothing before or after its first colon, or a text that is not UTF-8, sends nothing and ends with 2. Its standard output is empty, and its standard error says which words the command takes and does not repeat a text that it was given.

#### Scenario: Each kind of word

- **WHEN** `start`, `open`, `claim`, `note --next x`, `release` and `complete` run without a name and with two names, `list` with a name, `claim`, `complete` and `list` with `--next s3cret`, `start` with `--next s3cret`, `note` with `--next s3cret --next s3cret` and with `--next` at its end, `start` and `open` without `--what` and with `--what ""`, `note` without an option, with `--pr 12`, with `--branch engine:feat/move` and `--pr 0`, `--pr -1`, `--pr s3cret` and `--pr 4294967296`, with `--branch s3cret`, `--branch :s3cret` and `--branch s3cret:`, and with a `--progress` that holds the byte `FF`, each in a call of its own
- **THEN** each ends with 2, its standard output is empty, its standard error names the words of the command and does not hold `s3cret`, and the server gets no request

#### Scenario: The same faults at the other commands

- **WHEN** `open` runs with `--next s3cret`, `note` and `release` with `--what s3cret`, `start` and `open` with `--what s3cret --what s3cret`, `release` with `--next s3cret --next s3cret`, `start`, `open` and `release` with their option at the end and no value, and `start move-the-button --what Move s3cret button`, each in a call of its own
- **THEN** each ends with 2, its standard output is empty, its standard error names the words of the command and does not hold `s3cret`, and the server gets no request

#### Scenario: Each option at each fault

- **WHEN** each of the ten commands runs with `--color s3cret`, each but `note` with `--progress s3cret`, `--waits s3cret`, `--branch s3cret:a` and `--pr 12`, and `claim`, `complete` and `list` with `--what s3cret`, `note` runs with each of `--progress s3cret`, `--waits s3cret`, `--branch s3cret:a` and `--branch s3cret:a --pr 12` in which one option stands twice, and with each of `--progress`, `--waits`, `--branch` and `--pr` at its end, and the byte `FF` stands in the name, and in the value of `--what`, `--waits`, `--next`, `--branch` and `--organization`, each in a call of its own
- **THEN** each ends with 2, its standard output is empty, its standard error names the words of the command and does not hold `s3cret`, and the server gets no request

#### Scenario: Faults of the two options on the organization

- **WHEN** each command that writes the record runs with `--organization` at its end, with `--organization ""`, with `--organization s3cret --organization s3cret`, with `--without-organization` twice, and with `--organization s3cret --without-organization`, `note` and `request` run with `--organization s3cret` and with `--without-organization` as their one option, and `list` with each of the two, each in a call of its own
- **THEN** each ends with 2, its standard output is empty, its standard error names the words of the command and does not hold `s3cret`, and the server gets no request

#### Scenario: Faults of a request and its parts

- **WHEN** `start` and `open` with `--what s3cret`, and `request`, run with `--request ""`, with `--request s3cret --part ""`, with `--request s3cret --request s3cret`, with `--request` and with `--request s3cret --part` at their end, and with the byte `FF` in the value of `--request` and in that of `--part` beside `--request s3cret`, `start` and `open` with `--what s3cret --part s3cret`, `request` without an option, without a name, with two names, with `--what s3cret` and with `--request s3cret --next s3cret`, and `claim`, `tick` and `untick` with their number, `note --next s3cret`, `release`, `complete` and `list` with `--request s3cret` and with `--part s3cret`, each in a call of its own
- **THEN** each ends with 2, its standard output is empty, its standard error names the words of the command and does not hold `s3cret`, and the server gets no request

#### Scenario: Faults of the number of a part

- **WHEN** `tick` and `untick` run without a word, with a name alone, with a name and two numbers, with `--what s3cret` and with `--next s3cret` beside a name and a number, and with a name and `0`, `-1`, `1.5`, `s3cret`, an empty word, `4294967296` and the byte `FF` as the number, each in a call of its own
- **THEN** each ends with 2, its standard output is empty, its standard error names the words of the command and does not hold `s3cret`, and the server gets no request

#### Scenario: Faults of the words of a person

- **WHEN** `claim` runs with `--said ""`, with `--said` at its end, with `--said s3cret --said s3cret` and with the byte `FF` in the value of `--said`, and each of the nine other commands, with the words that it needs, runs with `--said s3cret`, each in a call of its own
- **THEN** each ends with 2, its standard output is empty, its standard error names the words of the command and does not hold `s3cret`, and the server gets no request

### Requirement: A command that the server refused says why and what the session can do

When the server refused the command, the command ends with 1, its standard output is empty, and its standard error is one line that holds the name of the work, says that this command wrote nothing, and gives the reason:

| `refused` | The line says |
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

#### Scenario: A refusal without its holder

- **WHEN** the server refuses `start` with `exists` and `claim` with `held`, each without `holder`, and `note` with `branch-taken` without `work`
- **THEN** each ends with 1, and its standard error is one line that says what the row of the word says and names no holder and no other work

#### Scenario: A request and a number that the record does not take

- **WHEN** the server refuses `start`, `open` and `request` with `bad-request`, and `tick` and `untick` with the number 7 with `no-part`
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

An entry is the name of the work after two spaces, and under it a line for each value that the answer gives, after four spaces: `organization:` with the text that `--organization` takes, or `without an organization` when the answer has `null` there, `holder:`, `request:`, one line for each part, `what:`, `progress:`, `waits:`, `next:`, and one `branch:` for each branch, in this order. The line of a holder gives the session, `on` with the computer, the state after a comma, and `last worked` with the time after a comma, as far as they are given. The line of a part is `part`, its number, `done:` or `not done:` after a comma, and its text. The parts stand in the order of the answer, and the first has the number 1. The line of a branch gives the repository, a colon and the branch, and `#` with the number of the pull request when there is one. A value that is not given has no line.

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

### Requirement: Each value of the record stands in one line

In each text that a command prints from an answer, a line end becomes one space, and every other control character but the tab is left out. The line ends and the control characters are those that the spec `sessions-of-a-work` names for what a work asks. So no text of the record looks like a line of `hivemind`.

#### Scenario: A text that looks like the output

- **WHEN** `next` is `Look`, a line feed, `Held by this session:`, a carriage return and a line feed, `  paint-the-door`, U+2028, the byte `1B`, `[2K` and U+009B, and the same text stands in `what`, in `progress`, in `waits`, in `request`, in the text of a part, in a repository, in a branch, in each field of a holder, in `organization`, in `organizations` beside `held-twice`, and in `work` beside `branch-taken`
- **THEN** in the output of `list`, of `claim` and of each refusal that gives the text it stands in one line, as `Look Held by this session:   paint-the-door [2K`

#### Scenario: The other line ends, a tab and other control characters

- **WHEN** `next` is `a`, a carriage return, `b`, U+0085, `c`, U+2029, `d`, a tab, U+0000, U+0007, U+0008, U+000B, U+000C, U+007F, U+0080 and `e`
- **THEN** it stands in one line, as `a b c d`, a tab and `e`

### Requirement: A start or an opening says when the record does not hold its request

When the server did what `start` or `open` asks, and the work in the answer does not have the request that the command was given, or does not have as its parts the texts that the command was given, in their order, one more line stands under the entry. It says that the record does not hold the request as this command gave it, and names `hivemind work request` as the command that writes it, after `open` with `hivemind work claim` before it. Behind `hivemind work claim` stands the option for the place that the answer gives the work: `--organization` with its organization as a line of a refusal gives it, `--without-organization` for `null`, and none when the answer says nothing of it. The command ends with 0 and its standard error is empty, because the work is there. A value that the command was not given is not compared, and neither is whether a part is done.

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

- **WHEN** the server answers `open` with `--request "Oil it" --part "Buy oil"` with the work without the fields `request` and `parts`, and in another case `start` with the same two
- **THEN** each ends with 0, and the last line of its output says that the record does not hold the request as this command gave it, and holds `hivemind work request`, and for `open` `hivemind work claim` before it and no option on an organization

#### Scenario: The place of a work that was opened

- **WHEN** the server answers `open` with `--request "Oil it"` with the work without a request, with `"organization":"Lifts & Sons"`, and in another case with `null` there
- **THEN** the last line of the output holds `hivemind work claim --organization 'Lifts & Sons'`, in the other case `hivemind work claim --without-organization`, and after it `hivemind work request`

### Requirement: `hivemind work complete` says how many parts are not done

When the server did what `complete` asks, and a part of the work in the answer is not done, one more line stands under the entry. It gives how many parts are not done and how many there are, says that what is left of them goes on as a work of another name, names `hivemind work open` as the command that writes one down, and says that the words that asked for it go into its `--request`. Behind `hivemind work open` stands the option for the place that the answer gives the work, as behind `hivemind work claim` in the requirement "A start or an opening says when the record does not hold its request". The command ends with 0 and its standard error is empty.

#### Scenario: Two of five parts are not done

- **WHEN** `hivemind work complete move-the-button` is answered with the work, whose fourth and fifth part of five are not done
- **THEN** the command ends with 0, its standard error is empty, and its standard output is `Completed:`, the entry with the five parts, and one line that holds 2 and 5, says that these are not done and that what is left goes on as a work of another name, and holds `hivemind work open` and `--request`, and neither `move-the-button` nor an option on an organization

#### Scenario: The place of what is left

- **WHEN** `complete` is answered with a work of which one part is not done, with `"organization":"Lifts & Sons"`, and in another case with `null` there
- **THEN** the last line of the output holds `hivemind work open --organization 'Lifts & Sons'`, and in the other case `hivemind work open --without-organization`

#### Scenario: Nothing is left

- **WHEN** the answer to `complete` has two parts that are done, in another case a request without parts, and in a third no request
- **THEN** the output is `Completed:` and the entry, and no further line

#### Scenario: Another command while parts are not done

- **WHEN** `claim`, `note`, `tick` and `release` are answered with a work of which two parts are not done
- **THEN** the output of each is its line and the entry, and no further line
