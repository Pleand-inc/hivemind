# Design

## Context

`hivemind work add` writes a work that nobody holds. A start of a session tells the works that it holds and those that were let go of when its person left it, and counts all others. The spec has a server decide whose works it gives with their request, and says that without the request and the parts in an entry of `others` a session does not take what was asked of another one for its own. A work that is done is in no list.

After this unit a work goes between two persons in this way:

1. A session of Ada runs `hivemind work add push-the-branch --what … --request … --part … --for 'Ben Lee'`. The server finds the person, writes the work and names the person in its answer.
2. A session of Ben starts. The answer to `GET /works` has the work in `free` with `forYou`, and the reminder gives it with its opener and the command that claims it.
3. That session claims the work, ticks its parts and notes its progress. None of these commands changes with this unit.
4. The session of Ada starts anew, or runs `hivemind work list`. The answer has the work in `others` with `youOpened`, with the parts and the progress, and later in `done`.

What holds from before and is not opened here: the server decides who holds a work and which persons there are; the computer keeps no copy of the record; the hook writes nothing into the record; a session believes only the answer to its own command.

The words "opener" and "a work for a person" are defined in the Purpose of `requests-to-the-server`. "Handed over" stays the word for a work that a person handed over on a web, and is not used for a work for a person.

The command line has the word `add` and takes the earlier word `open` for it too. The proposal, this design and `holding-work` name the command `add`. Its request, its state and the act are `open`, as the main specs have them, in `requests-to-the-server`, in `telling-a-session-its-works` and where this design speaks of the server.

The levels are the API level, for the field of a request and those of an answer, the architecture level, for who owns what and for programs and servers of different ages, the code level, and the content level, for the lines that a session reads.

## Decisions

### `--for` is an option of `add` alone, and its text goes to the server as it was given

The body of the `PUT` has the text as `for`. The computer does not trim it, does not look it up and keeps no list of persons. An empty text ends with 2, and a text of white space alone is refused by the server, as with `--request`.

Reason: the person belongs to the making of the work, in one act with it, as the request does. Which persons there are is known to the server alone, as with the organizations.

Rejected: a request of its own that sets the person of a work that is there. A failure between the two requests would leave a work for nobody, and the session that opened it is not its holder, so it could write nothing into it.

Cost: a wrong person is mended by claiming the work, completing it and opening another one.

### The server refuses a person that it does not know, and never writes the work without the person

`unknown-person` and `ambiguous-person` have the status 409 and stand beside `unknown-organization` and `ambiguous-organization`. The line for `unknown-person` always names the two options on the organization, because the person is looked for in one place alone, and the default of the computer can be the wrong one. The texts of `persons` are given as `--for <text>`, each as one word of a shell.

Reason for "never": no session would be told of a work that was written without its person, and the name of that work would be taken. So the contract has a server that knows no persons refuse the text, as one that keeps no works by organization refuses an organization.

The one server that is built refuses a body with a field that it does not know with 400 and `no-form`, read in its specs. So until it knows `for`, the command says that the server refused it with the word `no-form`, and nothing is written.

### An `add` with `--for` is done only when the answer names a person

The work in the answer has `for`, the text by which the server names the person. Without it, with `null`, with an empty text and with a value of another form, the command counts neither as done nor as refused, as with another state. It ends with 1 and says that it is not known whether the record was written.

Reason: a session believes only the answer to its own command. An answer that names no person does not say that anybody will be told.

The text is not compared with that of the command, because the server decides by which text it names a person. The command prints the entry with the text of the answer, so the session reads whom the server took. An empty text counts as none, as it does for the other texts of a work.

In the answer to every other command the computer does not look at `for`, so a claim is done also when the field is missing or has another form.

Cost: a server that passes over `for` in spite of the contract has written the work, and the command cannot say so. `hivemind work list` shows the work under `Held by no session:` without a line `for:`, and the same command is refused with `exists` when it runs again.

### Each work stands in one group, and what the session is to the work decides which

A work for the person of a computer can be opened by a session of the same person, and can have been held and let go of by the session that is told. The first row that fits decides:

| The work | In the list | At a start |
| --- | --- | --- |
| The session holds it | `Held by this session:` | The same |
| It is in `free` with `wasYours` | By the rows below | Under the line on the works that were let go of, as before |
| It is in `others` or `free` with `youOpened`, or in `done` | `Opened by this session for a person:` | The same |
| It is in `free` with `forYou` | `For the person of this computer, and held by no session:` | Under the line M |
| Any other | `Held by other sessions:` or `Held by no session:` | Counted |

Reason for the third row before the fourth: the line M says that another session wrote the text. Of a work that this session opened for its own person that would be false.

Reason for the second row at a start: that line gives the command that claims the work already, and says what happened to it. The list has no such group.

A work with `forYou` that another session holds is a work of that session, and is counted like each other one.
### The two groups stand between what the session holds and what others hold, and only when they have works

Reason: an empty group with `  none` would change the output for each person whose server gives no such work. A reader of three groups goes on.

Rejected: a mark on the entry in the group where the work stands today. At a start the works of these groups are counted and not named, so a mark there would tell nobody.

### The line M says that another session wrote the text and that no person said it in this session

The reminder gives the text of a stranger to a session that also gets the words of its own person. The line keeps the two apart, and the line `opener:` names the session that wrote it, with its person and its computer.

The line does not say that the opener is a session of another person. The server gives `forYou` also when a session of the same person opened the work. It can leave out the person of an opener, and nothing binds it to name one person by one text everywhere. So the program cannot tell the two cases apart for certain, and the line has to be true in both. A reader sees the person of the opener in `opener:` and the person of the computer in `for:` right under it.

The line gives no order. The earlier texts of the reminder state what holds, and the command under each entry is what a session needs.

Cost: a text that asks for harm reaches each session of the person at each start, and the line is all that stands against it. Whoever can open a work for a person can do that. After a claim the entry stands under `Held by this session:`, and there the line `opener:` alone says that the text came from elsewhere.

### The hook claims nothing

Reason: several sessions of the person can start at one time, and which of them has the branch or the folder that the work needs is known to the session or its person. A claim by the first start would give the work to a session at random.

### The entry says who the opener is and for whom the work is, and in the group of the opener how the work stands

`opener:` stands under `holder:` in each entry whose work has one, with the words of a holder: the session, `of` with the person, `on` with the computer. In the group `Opened by this session for a person:` the opener is the session that reads, so its line is left out and the line on how the work stands takes its place.

`for:` stands right under that line in each entry whose work has a person, in every group of the list and in each entry at a start. In the group of the opener it says for whom the session opened the work. Under `Held by other sessions:` and `Held by no session:` it tells a session of a third person that the work is for somebody else.

Rejected: the line `opener:` in the group of the opener too. It would name the reader's own session and person, which the first line of the group says already.

Cost: whoever the server shows a work reads for whom it is.

### The works of the session and those that were let go of get their room first

The reminder has at most 10,000 characters. The two groups count at first with their first line and the line on their shortening alone, and the works that the session holds and those that were let go of are fitted as before. Then the two groups get what is left: their entries whole, with texts of 300, 60 and 20 characters, as one line each, or as many of these lines as fit.

Reason: a session that lost its conversation needs what it holds first. Without this order, many works that others open for a person would shorten the works of each of the person's sessions. The two steps follow each other and share the lengths, the line on the shortening and the search for the count that exist.

Rejected: one form for all works together. It is one step less, and lets a stranger's text cut the works of the session.

Cost: a work of the session that nearly fills the reminder leaves the two groups with a count alone. The line says how many are left out and names the command that prints them.

### The opener reads the parts and the progress in the list, and nothing else brings them

`others` gives the opener what an entry of `yours` has, and `done` gives the works that ended. The server decides for how long it gives a work that is done, and the reminder gives it at each start until then. The computer keeps no note of what a session was told already.

Reason: a note of what was told would be state on the computer, which the telling does not have, and a session whose conversation was shortened needs it told again.

### The answer to every other command says what it said before

The object `work` in the answer to a command has no `opener`, and `for` counts only after an `add` with `--for`. So the entry under a claim has neither line, and a session that claims a work reads both in the list or at its next start. A field `opener` in such an answer is passed over.

### A server and a program of different ages

| Program | Server | What happens |
| --- | --- | --- |
| Before this unit | Gives the new fields | It passes over them. A work for the person counts among those that nobody holds, and one that the session opened among those of others |
| With this unit | Gives none of them | The list and the reminder are as before, to the byte. `--for` is refused |
| With this unit | Gives them | As above |

A new field with a value of another form gives no list, as each other field of an entry does. Two places have rules of their own: `persons` of another form beside a refusal counts as not there, and `for` in the answer to a command counts as the decision on that answer says.

### No model and no proof

No model in Quint and no proven function changes. `open` is one request without a state on the computer, as in the design of the unit that brought it. The groups are chosen from one answer by the table above, and nothing acts in turn. The models of the repository describe the taking, the telling, the watching, the companions, the questions, the passing on and the following, and none of them has the list of works for a person. That the fitting of the reminder ends below the limit is shown by the scenarios on its boundary.

Whether two claims of one work can both hold is decided in one act at the server, as for each open work.

## Details

### The modules

| Module | What it gets |
| --- | --- |
| `words_on_the_record` | The option `--for` of `add`, and the usage line of `add`, which no longer is that of `start`. The word `open` gets both with it, because the two are one command there |
| `record_of_works` | `for` in what a command was given; `person` of a holder; the opener; an entry of the list as a type around the work, with `opener`, `for`, `forYou` and `youOpened`, so that the answer to a command does not read them; `for` in the answer to a command, which an `open` that named a person looks at and hands on beside the work; `done`; `persons` beside a refusal, and the two refusals; the person in the line on an answer that is not the one of the command |
| `command_on_the_record` | The lines of `unknown-person` and `ambiguous-person`, the further words of `bad-request` after an `add` with `--for`, and the person in the entry after such an `add` |
| `printed_work` | The person of a holder, the opener and the person that a work is for in an entry, the line on how a work stands, the two groups, and the option `--for` as a word of a shell |
| `reminder` | The two groups with the line M and the line `claim:`, the numbers beside them, and the second fitting |
| `terminal_of_a_session`, `following` | Nothing but the new type of an entry of `yours` |

The choice of the group is one function that the list and the reminder both call, and the works that were let go of are taken out before it at a start.

### The lines

| Where | Text |
| --- | --- |
| `unknown-person` | ``The server knows no such person in the place that this command goes to: Ada Park. `--organization` or `--without-organization` names another place.`` |
| `ambiguous-person` | ``Ada names more than one person there. `--for` takes a text that names one: --for 'Ada Park' or --for ada-2.`` |
| `bad-request` after `--for` | The line from before, and ``The text of `--for` can be white space alone too.`` |

Each stands behind `This command wrote nothing for the work <name>.`

The line on an answer with a work that is not the one of the command names the person too: `The server answered with a work, but its name, its state, its session, its organization, its person, its request or a part of the request is not the one that this command leads to.`

### What stays as it is

- `claim`, `request`, `tick`, `untick`, `note`, `release`, `complete` and `start`, with their requests and their output but for the word on the person in the line above.
- `hivemind work open`, which does what `hivemind work add` does with the same words, `--for` among them.
- The spec `telling-a-terminal-the-work`. An `add` tells the terminal nothing, a claim tells the work that was claimed, and at a start `yours` alone decides.
- The spec `following-a-cleared-session`. The answer to a following has the form of the list, so the two groups come with it, and the server passes on who the opener is.
- The spec `settings-of-a-computer`. `"remind": false` turns the two groups off with the rest of the text.
- What `hivemind hook add` prints of the telling. It names the works that a session holds, which stays true.

### The `README.md`

- The table of the commands: `--for <person>` at `add`, and the works for a person at `list`.
- "The record of works": a part on a work for another person, with the way of the work from `add` to `complete`, by which text a person is named, who is told and when, that whoever reads the list reads for whom a work is, and that whoever may open a work for a person can put a text into each of the person's sessions.
- "What a session is told at its start": the two groups, and that the works of the session get their room first.

## What the server has to have

The contract is in the Purpose of `requests-to-the-server`. Beside it:

1. The opener is a session. It can be gone when the work is done, and the server still keeps which one it was.
2. The list below 1,000,000 bytes has `done` and the longer entries of `others` too.

## How it is to be checked

Each scenario gets a test with its name, against a server of the test:

| Requirement | File in `crates/hivemind/tests/specs` |
| --- | --- |
| The six new ones of `requests-to-the-server` | `requests_to_the_server/works_for_a_person.rs`, new |
| "The computer writes the record at `/works/<name>`" | `requests_to_the_server/record_commands.rs` |
| "The answer to a command gives the work as the record then holds it" | `requests_to_the_server/record_answers.rs`, where its scenarios have their tests |
| "The server refuses a command with 400, 404 or 409 and a word" | `requests_to_the_server/record_refusals.rs`. That the texts were read is seen in the line of the command |
| "The answer to `GET /works` gives the works in three groups" | `requests_to_the_server/record_lists.rs` |
| The two new ones of `holding-work` | `holding_work/works_for_a_person.rs`, new |
| "Nine commands write the record and one reads it" | `holding_work/commands.rs` |
| "Words that cannot be read send nothing" | `holding_work/faults.rs` |
| "A command that did what it asks prints the work" | `holding_work/printed.rs` |
| "A command that the server refused says why and what the session can do" | `holding_work/refusals.rs` |
| "`hivemind work list` prints the works in three groups" | `holding_work/list.rs` |
| "The entry of a work gives each value that the server gave" | `holding_work/entries.rs` |
| "Each value of the record stands in one line" | `holding_work/one_line.rs` |
| The first two new ones of `telling-a-session-its-works` | `telling_a_session_its_works/works_for_a_person.rs`, new |
| "The works for a person get the room that the works of the session leave", "The reminder has at most 10,000 characters" | `telling_a_session_its_works/shortened.rs` |
| "The works of others are told as two numbers" | `telling_a_session_its_works/others.rs` |
| "No text of the record looks like a line of `hivemind`" | `telling_a_session_its_works/output.rs` |
| "The hook claims no work for the session" | `telling_a_session_its_works/let_go_of.rs` |

The scenarios that the modified requirements had before keep their tests as they are. "A holder of which little is known" gets the field `person` in its second case.

By hand, with a server that knows works for a person: two computers of two persons, a work opened on one for the other, a session of Claude Code started on the second and asked what it was told, then the claim, a tick, a note and `complete`, and the session of the first resumed after each. What the second session does with a text that nobody said to it is looked at in at least three runs.

## Risks

- A session can take the text of the opener for a request of its own person, in spite of the line M. The trial by hand looks for it.
- Several sessions of a person can each propose to take the same work. The record lets one of them hold it.

## Not verified

- No command was run and no code was written for this design. What it says of the code was read there.
- What the server that is built does with an unknown field was read in its specs, and no request was sent.
- Whether a session heeds the line M was not tried.

## Scenario review

One run searched the 26 requirements of the three deltas, with 135 scenarios, and returned 192 clauses, 49 clauses that no scenario showed or that the scenarios showed in part, and 1 behavior.

Ended: 2026-12-31T09:51:25Z

Cut:

- none

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| An `opener` has the fields as `holder` has them, for a `computer` of another form | | "An opener of another form" |
| In the answer to every other command `for` decides nothing, for the text of a `release` | | "A person in the answer to another command" |
| An entry of each list can have `forYou`, for `yours`, `others` and `done` | | "A work for the person of the computer in each other list" |
| An entry of each list can have `youOpened`, for `yours`, `free` and `done` | | "A work that the session opened in each other list" |
| An entry of `done` has the fields of an entry of `yours`, for `waits`, `next` and `organization` | | "Works that are done" |
| Each entry of `done` is taken for such a work, whatever its `youOpened` says | | "A work that is done without the mark of the session that opened it" |
| The fields of `holder`, for a holder without `session` and for `computer`, `state` or `workedAt` of another form | | "A holder of another form" |
| The works that the session opened stand in the order of the answer, for two works of one state | | "Two works of each state" of `holding-work` |
| The line of the holder stands in the place of the line `opener:`, for works of `free` and `done` | | "A work in each state" of `holding-work` |
| Only after an `add` with `--for` does the entry have the line `for:`, for the six other commands | | "A person and an opener in the answer to another command" |
| After no command does the entry have the line `opener:` | | "The person that the server names" and "A person and an opener in the answer to another command" |
| A holder in a refusal is given as the list gives it, for its person | | "The person of a holder in a refusal" |
| The works of a group stand in the order of the answer, for two works of `others` | | "Two works of other sessions" |
| The entries of the works that wait stand in the order of the answer | | "Two works that wait" |
| The command that claims a work that waits, for a work of no organization and one without the field | | "A work that waits and is of no organization" and "Two works that wait" |
| The works that the session opened are told in the same order, for two works of one state | | "Two works of each state" of `telling-a-session-its-works` |
| A work that the session opened for a person, held itself and let go of when its person left is told as its claim command alone | None: the Purpose of `telling-a-session-its-works` has such a work stand with the works that were let go of. The proposal now says so, and names among its costs that a start and the list differ there | "A work that the session opened and that was let go of" |
| The texts of these entries are shortened to 300 characters, for a part, `what`, `waits` and `next` | | "Each kind of text" |
| The texts are then shortened to 60 and to 20 characters | | "Texts that are shortened further" |
| Each work that the session opened is given as its name alone | | "More works that the session opened than fit" |
| Neither the name nor another value of a counted work is told, for its `opener` and its `for` | | "Works for somebody else" |
| The names of places in `notRead` are given whole | | "Long names of places" |

Asked:

- none

Dropped:

- Nine clauses bind the server alone, and no scenario of the program can fail on one: that `opener` and `for` stand with a work for a person and with no other, that a person is named with a text that `open` takes as `for` (in the list, in the answer to a command and as that of a holder), the text of `organization`, the columns "Status" and "Why" of the refusals, the identifiers of `ambiguous-organization`, and the name or the identifier of a person of a holder. The two requirements that the unit adds now state what the computer takes the field for, and the duty stands in the Purpose of `requests-to-the-server` under "What a server does with a work for a person" or in the row and the sentence that the main spec has. That a server refuses `for` as white space alone stands in the row `bad-request` alone.
- The form of a name: "Names" and "Words that are no name" of "The name of a work has one form", and "The identifier of a work" of "An identifier is no name", of `holding-work`.
- A note with a branch, with `waits`, with `next` and with more than one text: "A note with every field" and "A note with one field" of "A note holds the values that the session gave", and "A branch beside another text" of "A note with a branch and a text is two requests, the branch first".
- `said` and `for` are never empty: "Faults of the words of a person" and "Faults of the person that a work is for" of "Words that cannot be read send nothing".
- A command is done only with the status 200 and a body of the form, and a word counts only with 400, 404 or 409 and in its form: "Another status" and "A body of another form" of "Any other answer leaves open what the record holds".
- A command is done when each of its requests is: "The texts are not written" of "A note with a branch and a text is two requests, the branch first", and "The work is not given back" of "A release with what comes next is two requests, the text first".
- The fields `organizations`, `holder` and `work` beside a word: "Each refusal" and "Refusals that speak of an organization" of "A command that the server refused says why and what the session can do".
- A work of `free` with both marks, and a work of `others` or `yours` with `forYou`: "A work in each state" of "The list prints the works that the session opened for a person in a group of their own", and "A work for a person in each of the three groups" of "`hivemind work list` prints the works in three groups".
- Without a work for the person the list prints nothing of that group: "Works in each group" of "`hivemind work list` prints the works in three groups".
- Without a work that the session opened the list prints nothing of that group, also when a place was not read: "Two places are missing" of "A list that lacks a place says which".
- `--organization` and `--without-organization` at each command: "Each command with each option" and "The list takes neither option" of "Two options say of which organization a work is".
- A `release` prints a line of its own: "A work that is given back" of "`hivemind work release` says that this session does not hold the work".
- A work of one of the two groups stands in none of the three: "Two works for the person" and "A work in each state" of the requirements of the two groups.
- A place of `notRead` stands in one line: "The name of a place that looks like the output" of "A list that lacks a place says which".
- The two groups count with their first line and the line on their shortening alone: "A work of the session that takes the room" of "The works for a person get the room that the works of the session leave".

Not searched: the 16 scenarios that this sorting wrote and what it added to 6 others, the two sentences of `requests-to-the-server` on what the computer takes `opener` and `for` for, and the sentences that it added to the Purpose of that spec.
