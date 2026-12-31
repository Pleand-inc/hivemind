# holding-work

## Purpose

States how a session of Claude Code begins a work, writes down what a person asked for with it, notes how it stands, gives it back, ends it, takes over the work of another session when a person asked for that, and sees the works of others, with the commands `hivemind work start`, `open`, `claim`, `request`, `tick`, `untick`, `note`, `release`, `complete` and `list`.

The record, a work, its name, its identifier, its state, its holder, its request with the parts, and the requests of the computer are those of the spec `requests-to-the-server`, and the server decides everything about them. The first nine commands write the record, and `list` reads it. `hivemind work complete` is one of them when it gets the name of a work. With an identifier it tells a step, as the spec `steps-of-a-session` says, and this spec does not speak of it. The settings and the key are those of `settings-of-a-computer`, a run is that of `taking-work`, and the session that was started for a work and the id that the agent printed for it are those of `sessions-of-a-work`.

Claude Code gives each program that a session starts the variable `CLAUDE_CODE_SESSION_ID` with the id of the session, a UUID in lower case with its four hyphens.

Claude Code keeps the conversation of a session in a file while the session goes on. Each line of it is one object in JSON, such as a message, an answer of the session or the result of a tool. The form of these lines belongs to Claude Code, which can change it with each version. A session can run in the background, where nobody sits in front of it until a person opens it at a terminal.

In the scenarios the settings are complete, a key is set, `CLAUDE_CONFIG_DIR` is not set, `CLAUDE_CODE_SESSION_ID` is `f06b9564-ce5c-4a33-83f4-94fa9bf3be6f`, which is the session S that a person opened, W is the work `0b7c1f0e-5d0a-4c39-9a55-2f6f1c0a7e11` that was handed over, and the server is one that the test starts. It answers a request of a command with 200 and the work as that request leaves it, with S as its holder where it has one, and the `DELETE` of a `release` with 204, unless a scenario says otherwise. That it got a command means that it got the request, or the two, which the spec `requests-to-the-server` has for the command, and a refusal with a word has the form and the status that the same spec gives it. The conversation of S is the file `~/.claude/projects/-srv-projects/f06b9564-ce5c-4a33-83f4-94fa9bf3be6f.jsonl`, and its one line is `{"type":"user","origin":{"kind":"human"},"message":{"content":"Please take over move-the-button from the other one"}}`, unless a scenario says otherwise. A scenario that gives another message gives the whole conversation.

## ADDED Requirements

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

Each but `list` takes also `--organization <organization>` or `--without-organization`. Each sends the request, or the two, that the spec `requests-to-the-server` has for it, and asks nothing at the keyboard. The parts are sent in the order in which their options stand. The first colon of `--branch` ends the repository. The word after an option is its value, also when it begins with a hyphen, and an empty text is a value of `--progress`, `--waits` and `--next`.

#### Scenario: A work from its begin to its end

- **WHEN** a session without a terminal and with a closed standard input runs `hivemind work start move-the-button --what "Move the button to the left"`, `hivemind work note move-the-button --progress "The button moved" --waits "a review" --next "Look at the phone" --branch engine:feat/move:it --pr 12`, `hivemind work list` and `hivemind work complete move-the-button`
- **THEN** each ends with 0, and the server got `start` with that text, `note` with the branch as `feat/move:it` of `engine` and the number 12, `note` with the three texts, then `GET /works`, and then `complete`, each once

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
- **THEN** each ends with 0, and the server got `- the button` and `-Acme`, the branch `-feat` of `-engine`, an empty text and `--next`, `--what`, `--part` as the request with the parts `- the button` and `--request`, and `--waits` as the progress, each as the value of the option before it

#### Scenario: A work that is taken over

- **WHEN** another session holds `move-the-button`, a session without a terminal and with a closed standard input runs `hivemind work claim move-the-button --said "take over move-the-button"`, and in another case with `--organization Acme` beside it, and the server answers with the work and S as its holder
- **THEN** each ends with 0, its standard error is empty, the first line of its standard output is `Held by this session:` with the entry of the work under it, and the server got one `claim` with these words, in the other case with the organization too

#### Scenario: Words of a person that look like an option

- **WHEN** the message of the person is `--next move-the-button is yours, take it over`, and `hivemind work claim move-the-button --said "--next move-the-button is yours"` runs
- **THEN** it ends with 0, and the server got `claim` with `--next move-the-button is yours` as the words

### Requirement: Two options say of which organization a work is

`--organization` takes the name of an organization, or the identifier that the server has for it, and the command names it in each of its requests as it was given. With `--without-organization` a request says that the work is of no organization, and without one of the two options it says nothing of it. Which organizations there are, and which one is meant when nothing is said, is known to the server alone. `hivemind` keeps none of it and looks at no folder, file or variable for it.

#### Scenario: Each command with each option

- **WHEN** each command that writes the record runs with `--organization "Lifts & Sons"`, with `--without-organization` and with neither
- **THEN** the server got `Lifts & Sons` as the organization in each request of the first kind, no organization in each of the second, and nothing said of it in each of the third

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

### Requirement: A command that did what it asks prints the work

When the answers say that the command did what it asks, the command ends with 0, its standard error is empty, and its standard output is one line that says how the work is now, and under it the entry of the work as `hivemind work list` prints it, with the values of the last answer. The line is `Held by this session:` after `start`, `claim`, `request`, `tick`, `untick` and `note`, `Held by no session:` after `open`, and `Completed:` after `complete`. A `release` gets no work as its answer, and prints a line of its own.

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
- **THEN** the first line is `Held by this session:` after `start`, `claim`, `request`, `tick`, `untick` and `note`, `Held by no session:` after `open`, and `Completed:` after `complete`, and under it stand `  move-the-button`, `    what: Move the button to the left` and `    branch: engine:feat/move` each time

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

- **WHEN** the server does what `hivemind work open oil-the-lift --what "Oil the lift"` asks and closes the connection without an answer, and refuses the same command with `exists` when it runs again, and in another case does the same with `hivemind work release move-the-button`, which it answers with 204 when it runs again
- **THEN** the first command of each case says that it is not known whether the record was written, and the second ends with 1 and says that a work of this name is there, in the other case ends with 0 and says that this session does not hold the work

#### Scenario: A release with what comes next that finds what it wrote before

- **WHEN** the server does what both requests of `hivemind work release move-the-button --next "Look at the phone"` ask and closes the connection at the second without an answer, and refuses the first request with `not-held` when the command runs again
- **THEN** the first command says that it wrote what comes next and that it is not known whether this session still holds the work, and the second ends with 1 and says that no session holds the work

#### Scenario: A server that knows no request of a work

- **WHEN** the server answers `request`, `tick` and `untick` with 404 and a body that is no refusal
- **THEN** each ends with 1, its standard output is empty, and its standard error says that it is not known whether the record was written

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

- **WHEN** `claim`, `note` and `tick` are answered with a work of which two parts are not done
- **THEN** the output of each is its line and the entry, and no further line
