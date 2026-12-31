# holding-work

## Purpose

States how a session of Claude Code begins a work, writes down what a person asked for with it, appends a part to a work, notes how it stands, gives it back, ends it, takes over the work of another session when a person asked for that, writes down a work for another person and sees what became of it, and sees the works of others, with the commands `hivemind work start`, `add`, `claim`, `request`, `append`, `tick`, `untick`, `note`, `release`, `complete` and `list`.

The record, a work, its name, its identifier, its state, its holder, its opener, a work for a person, its request with the parts, and the requests of the computer are those of the spec `requests-to-the-server`, and the server decides everything about them. The first ten commands write the record, and `list` reads it. `hivemind work complete` is one of them when it gets the name of a work. With an identifier it tells a step, as the spec `steps-of-a-session` says, and this spec does not speak of it. The settings and the key are those of `settings-of-a-computer`, a run is that of `taking-work`, and the session that was started for a work and the id that the agent printed for it are those of `sessions-of-a-work`.

Claude Code gives each program that a session starts the variable `CLAUDE_CODE_SESSION_ID` with the id of the session, a UUID in lower case with its four hyphens.

Claude Code keeps the conversation of a session in a file while the session goes on. Each line of it is one object in JSON, such as a message, an answer of the session or the result of a tool. The form of these lines belongs to Claude Code, which can change it with each version. A session can run in the background, where nobody sits in front of it until a person opens it at a terminal.

In the scenarios the settings are complete, a key is set, `CLAUDE_CONFIG_DIR` is not set, `CLAUDE_CODE_SESSION_ID` is `f06b9564-ce5c-4a33-83f4-94fa9bf3be6f`, which is the session S that a person opened, W is the work `0b7c1f0e-5d0a-4c39-9a55-2f6f1c0a7e11` that was handed over, and the server is one that the test starts. It answers a request of a command with 200 and the work as that request leaves it, with S as its holder where it has one, and the `DELETE` of a `release` with 204, unless a scenario says otherwise. That it got a command means that it got the request, or the two, which the spec `requests-to-the-server` has for the command, and a refusal with a word has the form and the status that the same spec gives it. The conversation of S is the file `~/.claude/projects/-srv-projects/f06b9564-ce5c-4a33-83f4-94fa9bf3be6f.jsonl`, and its one line is `{"type":"user","origin":{"kind":"human"},"message":{"content":"Please take over move-the-button from the other one"}}`, unless a scenario says otherwise. A scenario that gives another message gives the whole conversation.

In the scenarios on `append` nobody holds `move-the-button`, its request is `Move it`, its parts are `Left`, which is not done, and `Right`, which is done, and the server gives the work so in the list and in the answer to a claim, unless a scenario says otherwise. That S holds it means that the list gives it as one of `yours`.

## RENAMED Requirements

- FROM: `### Requirement: Nine commands write the record and one reads it`
- TO: `### Requirement: Ten commands write the record and one reads it`

## ADDED Requirements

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

## MODIFIED Requirements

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

### Requirement: The commands keep nothing on the computer

No command of this spec writes, changes or removes a file, and none starts a process that goes on after it.

#### Scenario: What a command leaves behind

- **WHEN** each command of this spec runs, once while the server does what it asks, once while it refuses it and once while it cannot be reached
- **THEN** the folder that `HOME` names, `~/.hivemind` in it, the folder in which the command ran and the one for temporary files hold the same files with the same bytes as before, and no process that the command started is left

### Requirement: The key stands in no output of the commands

No command of this spec prints the key.

#### Scenario: Each way in which a command ends

- **WHEN** each command of this spec runs while the server does what it asks, while it refuses it, while it answers with 401, and while it cannot be reached
- **THEN** `k-3f9a`, which is the key, stands in no output of them
