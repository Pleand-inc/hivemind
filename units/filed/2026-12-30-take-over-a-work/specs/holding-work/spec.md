# Spec Delta

## Purpose

States how a session of Claude Code begins a work, writes down what a person asked for with it, notes how it stands, gives it back, ends it, takes over the work of another session when a person asked for that, and sees the works of others, with the commands `hivemind work start`, `open`, `claim`, `request`, `tick`, `untick`, `note`, `release`, `complete` and `list`.

The record, a work, its name, its identifier, its state, its holder, its request with the parts, and the requests of the computer are those of the spec `requests-to-the-server`, and the server decides everything about them. The first nine commands write the record, and `list` reads it. `hivemind work complete` is one of them when it gets the name of a work. With an identifier it tells a step, as the spec `steps-of-a-session` says, and this spec does not speak of it. The settings and the key are those of `settings-of-a-computer`, a run is that of `taking-work`, and the session that was started for a work and the id that the agent printed for it are those of `sessions-of-a-work`.

Claude Code gives each program that a session starts the variable `CLAUDE_CODE_SESSION_ID` with the id of the session, a UUID in lower case with its four hyphens.

Claude Code keeps the conversation of a session in a file while the session goes on. Each line of it is one object in JSON, such as a message, an answer of the session or the result of a tool. The form of these lines belongs to Claude Code, which can change it with each version. A session can run in the background, where nobody sits in front of it until a person opens it at a terminal.

In the scenarios the settings are complete, a key is set, `CLAUDE_CONFIG_DIR` is not set, `CLAUDE_CODE_SESSION_ID` is `f06b9564-ce5c-4a33-83f4-94fa9bf3be6f`, which is the session S that a person opened, W is the work `0b7c1f0e-5d0a-4c39-9a55-2f6f1c0a7e11` that was handed over, and the server is one that the test starts. It answers a command with 200 and the work as the command leaves it, with S as its holder where it has one, unless a scenario says otherwise. The conversation of S is the file `~/.claude/projects/-srv-projects/f06b9564-ce5c-4a33-83f4-94fa9bf3be6f.jsonl`, and its one line is `{"type":"user","origin":{"kind":"human"},"message":{"content":"Please take over move-the-button from the other one"}}`, unless a scenario says otherwise. A scenario that gives another message gives the whole conversation.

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

Each but `list` takes also `--organisation <organisation>` or `--without-organisation`. Each sends the one request that the spec `requests-to-the-server` has for it, and asks nothing at the keyboard. The parts are sent in the order in which their options stand. The first colon of `--branch` ends the repository. The word after an option is its value, also when it begins with a hyphen, and an empty text is a value of `--progress`, `--waits` and `--next`.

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

- **WHEN** `hivemind work start move-the-button --what "- the button" --organisation "-Acme"`, `hivemind work note move-the-button --progress "" --waits "--next" --branch "-engine:-feat"`, `hivemind work release move-the-button --next "--what"`, `hivemind work request move-the-button --request "--part" --part "- the button" --part "--request"` and `hivemind work note move-the-button --progress "--waits"` run
- **THEN** each ends with 0, and the server got `- the button` and `-Acme`, an empty text, `--next` and the branch `-feat` of `-engine`, `--what`, `--part` as the request with the parts `- the button` and `--request`, and `--waits` as the progress, each as the value of the option before it

#### Scenario: A work that is taken over

- **WHEN** another session holds `move-the-button`, a session without a terminal and with a closed standard input runs `hivemind work claim move-the-button --said "take over move-the-button"`, and in another case with `--organisation Acme` beside it, and the server answers with the work and S as its holder
- **THEN** each ends with 0, its standard error is empty, the first line of its standard output is `Held by this session:` with the entry of the work under it, and the server got one `claim` with these words, in the other case with the organisation too

#### Scenario: Words of a person that look like an option

- **WHEN** the message of the person is `--next move-the-button is yours, take it over`, and `hivemind work claim move-the-button --said "--next move-the-button is yours"` runs
- **THEN** it ends with 0, and the server got `claim` with `--next move-the-button is yours` as the words

### Requirement: Words that cannot be read send nothing

A command that gets another number of words than its row of the table, an option that it does not take, an option other than `--part` twice, an option without its value, `--organisation` beside `--without-organisation` or with an empty text, `start` or `open` without `--what` or with an empty one, `start` or `open` with `--part` and without `--request`, `--request`, `--part` or `--said` with an empty text, `request` or `note` without one of the options of its row, a number of a part or a `--pr` that is no whole number from 1 to 4294967295, `--pr` without `--branch`, a `--branch` without a colon or with nothing before or after its first colon, or a text that is not UTF-8, sends nothing and ends with 2. Its standard output is empty, and its standard error says which words the command takes and does not repeat a text that it was given.

#### Scenario: Each kind of word

- **WHEN** `start`, `open`, `claim`, `note --next x`, `release` and `complete` run without a name and with two names, `list` with a name, `claim`, `complete` and `list` with `--next s3cret`, `start` with `--next s3cret`, `note` with `--next s3cret --next s3cret` and with `--next` at its end, `start` and `open` without `--what` and with `--what ""`, `note` without an option, with `--pr 12`, with `--branch engine:feat/move` and `--pr 0`, `--pr -1`, `--pr s3cret` and `--pr 4294967296`, with `--branch s3cret`, `--branch :s3cret` and `--branch s3cret:`, and with a `--progress` that holds the byte `FF`, each in a call of its own
- **THEN** each ends with 2, its standard output is empty, its standard error names the words of the command and does not hold `s3cret`, and the server gets no request

#### Scenario: The same faults at the other commands

- **WHEN** `open` runs with `--next s3cret`, `note` and `release` with `--what s3cret`, `start` and `open` with `--what s3cret --what s3cret`, `release` with `--next s3cret --next s3cret`, `start`, `open` and `release` with their option at the end and no value, and `start move-the-button --what Move s3cret button`, each in a call of its own
- **THEN** each ends with 2, its standard output is empty, its standard error names the words of the command and does not hold `s3cret`, and the server gets no request

#### Scenario: Each option at each fault

- **WHEN** each of the ten commands runs with `--color s3cret`, each but `note` with `--progress s3cret`, `--waits s3cret`, `--branch s3cret:a` and `--pr 12`, and `claim`, `complete` and `list` with `--what s3cret`, `note` runs with each of `--progress s3cret`, `--waits s3cret`, `--branch s3cret:a` and `--branch s3cret:a --pr 12` in which one option stands twice, and with each of `--progress`, `--waits`, `--branch` and `--pr` at its end, and the byte `FF` stands in the name, and in the value of `--what`, `--waits`, `--next`, `--branch` and `--organisation`, each in a call of its own
- **THEN** each ends with 2, its standard output is empty, its standard error names the words of the command and does not hold `s3cret`, and the server gets no request

#### Scenario: Faults of the two options on the organisation

- **WHEN** each command that writes the record runs with `--organisation` at its end, with `--organisation ""`, with `--organisation s3cret --organisation s3cret`, with `--without-organisation` twice, and with `--organisation s3cret --without-organisation`, `note` and `request` run with `--organisation s3cret` and with `--without-organisation` as their one option, and `list` with each of the two, each in a call of its own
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
| `missing` | That no work of this name was found, that `hivemind work start` begins one, and that `hivemind work list` shows of which organisation a work is, which `--organisation` or `--without-organisation` names |
| `bad-request` | That the record does not take this request, because the request or a part is white space alone, one part stands twice, or the work would have parts without a request |
| `no-part` | That the work has no part with this number, with the number, and that `hivemind work list` shows the parts with their numbers |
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

#### Scenario: Refusals that speak of an organisation

- **WHEN** the server refuses `hivemind work start move-the-button --what x --organisation Acme` with `unknown-organisation`, and with `ambiguous-organisation` and `"organisations":["org-1","org-2"]`, `hivemind work claim move-the-button` with `unknown-organisation` and with `missing`, and `hivemind work complete move-the-button` with `held-twice` and `"organisations":["Acme",null]`, each in a case of its own
- **THEN** each ends with 1, its standard output is empty, and its standard error is one line that holds `move-the-button`, says what the row of the word says and that this command wrote nothing, and holds `Acme` in the first case, `org-1` and `org-2` in the second, `--organisation` and `--without-organisation` in the third, those and `hivemind work list` in the fourth, and `--organisation Acme` and `--without-organisation` in the fifth

#### Scenario: An organisation whose name is no word of a shell

- **WHEN** the server refuses `hivemind work complete move-the-button` with `held-twice` and `"organisations":["Lifts & Sons","Ada's; $(date)"]`
- **THEN** the standard error holds `--organisation 'Lifts & Sons'` and `--organisation 'Ada'\''s; $(date)'`

#### Scenario: An organisation whose name is one word of a shell

- **WHEN** the server refuses `hivemind work complete move-the-button` with `held-twice` and `"organisations":["Org-1_b.2"]`
- **THEN** the standard error holds `--organisation Org-1_b.2`

#### Scenario: Refusals that name no organisation

- **WHEN** the server refuses `hivemind work start move-the-button --what x --organisation Acme` with `ambiguous-organisation` and `hivemind work release move-the-button` with `held-twice`, each without `organisations`
- **THEN** each ends with 1, and its standard error is one line that says what the row of the word says, with `--organisation` in it

#### Scenario: A work that another session holds

- **WHEN** the server refuses `hivemind work claim move-the-button` with `held`, in another case with `--said "take over move-the-button"`, and `hivemind work note move-the-button --next x` with `not-holder`, each with the holder `{"session":"0a1b2c3d"}`
- **THEN** each ends with 1, its standard output is empty, and its standard error is one line that holds `move-the-button` and `0a1b2c3d` and says that this command wrote nothing, that of the first says that `--said` takes the work over with the words in which a person asked for that in this session by the name of the work, that of the second says that the server did not take the work over for these words, and that of the third does not hold `--said`

#### Scenario: Words without the name of the work

- **WHEN** the server refuses `hivemind work claim move-the-button --said "take over"` with `name-not-said`, and in another case with `no-words`
- **THEN** each ends with 1, its standard output is empty, and its standard error is one line that holds `move-the-button`, says that this command wrote nothing, that another session holds the work, that the words of `--said` do not hold its name, and that a person asks for it in this session by that name

## ADDED Requirements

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
