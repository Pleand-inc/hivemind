# Design

## Context

A session writes the record of works with `start`, `open`, `claim`, `note`, `release` and `complete`, and reads it with `list`. Each is one request to the server, and the computer keeps nothing. The design of that is `units/filed/2026-12-29-hold-a-work-from-a-session/design.md`, called "the filed design" below. It left the request of a work, with its parts, and the taking over of a work to later.

After this unit a work goes on in this way:

1. A person asks a session for three things. The session runs `hivemind work start` with `--what`, with the words of the person as `--request`, and with a `--part` for each of the three.
2. The server writes the work with its request and three parts that are not done. The command prints them.
3. The session does the first thing and runs `hivemind work tick move-the-button 1`. Its notes change how far the work is, and leave the request.
4. The person asks for a fourth thing. The session runs `hivemind work request` with the words so far and the new ones, and with four parts. The first one keeps its mark.
5. The session, or the next one after a `release`, reads in `hivemind work list` what was asked and what of it is not done.

What holds from before and is not opened here: the computer asks outward only; the server and its database decide, and the program asks, tells and prints; no program of `hivemind` stays up when no session lives; a session believes only the answer to its own command.

There is a server whose record has a request and its parts already, written by an earlier set of commands: `request`, `tick`, `untick`, and `--request` and `--part` at `start` and `open`. Its functions `write_request` and `tick_part` hold the rules, and they stay as they are. "The earlier commands" are these.

The levels are the architecture level, for who owns the values and what older programs and servers meet, and the content level, for the lines that a session reads.

## Decisions

### This unit brings the request and its parts, and the next one the taking over

In this unit: `--request` and `--part` at `start` and `open`, `request`, `tick`, `untick`, what is printed of them, and the line of `complete`.

Reason: the two parts that the filed design put into one unit share nothing but the record. The request is two more values of a work that the session holds, and a list with numbers. The taking over gives a right over the work of another session. It needs a reader of what a person wrote in the session, which `hivemind` does not have, and its rule on who may take is of another kind. Each is of use without the other, and each can be reviewed alone.

The next unit, `take-over-a-work`, is `hivemind work claim <name> --said <words>`. It needs:

- the way from the id of a session to the file in which Claude Code keeps its conversation, tried on macOS and on Linux, after a resume and after `/clear`
- a reader of that file which knows what a person wrote: a message that is one text, one that is a list of parts of which only those of text count, and one that was sent while the session worked. What the session, a tool or a hook wrote does not count
- an answer for a session in which no person writes, such as one that `hivemind` started
- a field for the words in the request of `claim`, and two words of a refusal: that no words were given, and that the words do not hold the name of the work
- at the server, that the words and the earlier holder are kept, and a decision on a work that was handed over and whose computer still sends heartbeats

Rejected:

- Both in one unit, as the filed design had it. The list of what the reader of a conversation has to know is longer than this whole change, and the request would wait for it.
- `request`, `tick` and `untick` apart from the two options at `start` and `open`. A request that is written with the work alone could not grow, and parts that nobody can mark say nothing.

Cost: until the next unit a work that a dead session holds cannot be taken over with `hivemind`, as the filed design says.

### The request is a value of its own, in the words of the person

`--request` does not fill `--what`, and nothing but `request` changes it.

Reason: `--what` is what the session says of the work to others, in one sentence. The request is what the person said, and it stays when the session changes its mind on what comes next. The earlier commands have it because a session split a request into five steps, did a part of the first and reported the work as finished, while its record held nothing of the other four. A note replaces the text before it.

Rejected: options of `note` for both. A note is the text that replaces, and a request the one that does not.

Rejected: that the computer compares the words with what the person wrote in the session. A request gives no right over the work of another session, it can come from several messages, and it can be opened for a session that never saw them.

Cost: a session can write its own summary in place of the words, and nobody sees it. The section of the `README.md` asks for the words.

### `request` writes a list anew, and `tick` and `untick` mark one part by its number

| Earlier command or option | In `hivemind` | Why it is there |
| --- | --- | --- |
| `start`, `open` with `--request`, `--part` | the same | The work and its request are written in one act. A failure between two requests would leave a work that looks as if nobody had asked for it |
| `request` with `--request`, `--part` | the same | What a person adds or drops later |
| `tick <name> <number>` | the same | One part is done, which is not the end of the work |
| `untick <name> <number>` | the same | A wrong mark hides a part that is not done |

The words are those of the filed design. In `hivemind` "request" is also what the computer sends to a server. The spec `requests-to-the-server` says "the request of a work" for the words of a person and "request" alone for the other, and the lines that a session reads speak of the first alone.

Rejected:

- `asks`, which is the name of the text of a work that was handed over. That one is what the computer got and what the session was started with, and nothing changes it. This one can grow.
- An option that adds one part. The words of the request have to grow with it, so the session gives both again anyway, and two ways to write one list would need a rule on how they meet.
- The text of a part in place of its number. The number is short, stands beside each part that is printed, and the answer shows the part with its text, so that a wrong number is seen.
- `done` in place of `tick`. The word is the state of a work that ended.

Cost:

- A session that adds a part gives each text again exactly. A text that differs counts as a new part that is not done, and the answer shows it so. `list` can shorten a text and shows a line end as a space. `hivemind work claim` of a work that the session holds prints the texts whole and changes nothing.
- No command takes the last part away or empties the request. A list has one part or more, and an empty `--request` is refused as an empty `--what` is. The earlier commands have no word for it either.
- A number means the list that the server has when the command arrives. After a `request` in between it can be another part. Only the holder writes, so that is one session at odds with itself, and the answer shows what was marked.

### Each part is printed, also one that is done

An entry gives the request before `what`, and then a line for each part with its number and `done` or `not done`. Each entry has this form, in `list` and after a command.

Reason: the request comes first because it is what the rest of the entry is measured against. The parts that are done stand there because `request` needs the whole list in its exact texts, and `untick` needs the number of a part that is done. The list of the earlier commands leaves them out, and a session has to know them from elsewhere.

Rejected:

- Only the parts that are not done, with a count. That is one line less for each part that is done, and the session loses the marks of those parts at the next `request`.
- A line with the count beside the parts. It says what the lines say.
- `[x]` and `[ ]`. The state stands in words in each other line.

Cost: a work with ten parts has eleven lines more in the list.

### A yes needs the request in the answer, but for `start` and `open`

| Command | What the answer has to show beside the work, its state and its holder | When it does not |
| --- | --- | --- |
| `request` | The texts that were sent, in their order | Nothing is known, ends with 1 |
| `tick`, `untick` | The part with this number, marked as the command asks | Nothing is known, ends with 1 |
| `start`, `open` | Nothing more | One line more says that the record does not hold the request, ends with 0 |

Reason for the first two: they ask for nothing else. An answer without what they wrote is not an answer to them.

Reason for the last: the work is there, and the session holds it or has written it down. An end with 1 means in `hivemind` that nothing was written or that nobody knows. Both would be false. The filed design has the same for a second `start` with another `--what`. But the request is what this unit is there for, so its absence gets a line. It happens in two cases: the session held the work before, or the server keeps no requests and passed over the fields.

Rejected:

- That a second `start` writes its request into the work that is there. A `start` that is given again with other words would replace what the person asked for, which `request` alone does.
- An end with 1 for `start` and `open`. A session would begin the work once more under another name.
- Nothing but the entry. A session that sees `Held by this session:` believes that all it gave was kept.

What was not given is not compared, and neither are the marks. A `start` that is given again after a lost answer finds its own request, also when a part was marked since.

### The computer refuses what no server could take, and leaves the rest to the server

Ends with 2, and nothing is sent: an empty `--request` or `--part`, `--part` without `--request` at `start` and `open`, and a number that is no whole number from 1 on. Each is seen in the words alone, as an empty `--what` and a `--pr` without `--branch` are.

Refused by the server: white space alone, the same part twice, parts for a work that has no request, and a number that no part has. The rules of the record are in its functions, and a second copy on the computer could differ from them.

`bad-request` and `no-part` are the words that the record has. Rejected: another word for `bad-request`, because the status 400 of HTTP has that name too. The words `bad-name` and `bad-branch` of the same record are its neighbors, it always comes with 409, and nobody but a person who builds a server reads it: the line of the command says what is wrong.

### `complete` ends a work whose parts are not done, and says so

Reason: a request can end with a part left on purpose, such as one that the person dropped. A session writes its report right after `complete`, so this line is the last place at which it can see that a part is left. A list no longer has the work.

The line names no part, because the entry above it has them all. It leaves the name of the work out of the command, because `open` with that name is refused with `exists`.

It names `--request`, because a work that is done is in no list. Without the words that asked for it, the new work would lose what was asked, which is the fault that this unit is made against.

Rejected: a refusal. The session would mark the part or write the list without it to get through, and the record would then say something false.

### A line that names `open` or `claim` names the place of the work too

The line after `complete` and the one after `open` give the option on the organisation, from the answer.

Reason: `open` and `claim` go to the default of the computer when nothing is said. A session copies the command of the line. Without the option it would write what is left where other people read it, or claim another work of that name. The filed design has the same for `held-twice`.

`hivemind work request` gets no option in these lines: without one it means the work that the session holds, in whatever place.

Rejected: the option that the command itself had. `complete` mostly has none, and the answer knows the place.

### `show` stays as it is

The filed design says that `list` and `show` give the request. `list` does, and so does each command that prints the work. `hivemind work show <identifier>` prints what the computer keeps of a work that was handed over, without the server. The record has that work under a name, and `list` prints it there with its request when it has one.

Rejected: that `show` asks the server too. It works today without a network, and a session reads with it what it was started for.

### A server and a program of different ages

| Program | Server | What happens |
| --- | --- | --- |
| Before this unit | With requests of works | Passes over `request` and `parts` in each answer, as the spec has it pass over a field that it does not know |
| With this unit | Without them | `start` and `open` without the two options as before. With them, the work is written, and the line says that the request is not. `request`, `tick` and `untick` get 404, and nothing is known |

So neither has to come first.

### A command that is given again

`request`, `tick` and `untick` leave the same work when they are given twice, and the answer is the same. A mark that was set between the two stays, because the second `request` has the same texts. So a lost answer needs nothing but the same command.

One case is left, as with `release` in the filed design: a `request` that the computer gave up and that takes effect only after a newer one writes the older list back. The server gives a command up some seconds before the computer does, so that the time for it is the few seconds by which a request arrived late.

### No model and no proof

The filed design has none for these commands, for reasons that hold here: each is one request without a state on the computer, and the server decides in one transaction. The comparison of an answer with what was sent is one of texts and of one truth value, and the scenarios break each alone.

## Details

### The lines

| Where | Text |
| --- | --- |
| `start`, when the record does not hold the request | ``The record does not hold the request as this command gave it. `hivemind work request` writes it.`` |
| `open`, the same | ``The record does not hold the request as this command gave it. A session that holds the work writes it: `hivemind work claim --organisation Acme`, and then `hivemind work request`.`` |
| `complete` with parts left | ``2 of 5 parts are not done. What is left of them goes on as a work of another name, which `hivemind work open --organisation Acme` writes down, with the words that asked for it as its `--request`.`` |
| `bad-request` | `The record does not take this request: the request or a part is white space alone, one part stands twice, or the work would have parts without a request.` |
| `no-part` | ``The work has no part with the number 7. `hivemind work list` shows the parts with their numbers.`` |

`--organisation Acme` stands there for a work of `Acme`. The option follows what the answer says of the place of the work. Each line under an entry begins without a space, so that it is no value of the entry.

### The modules

No module is new. `record_of_works` gets the three commands, the fields and the comparison with the answer, `words_on_the_record` the options and the number, `command_line` the names of the three, `printed_work` the lines of an entry, and `command_on_the_record` the lines of the table above. `printed_work` has a function `part` for something else, which gets another name.

### The part of the checks

The tests of `holding_work::` run in the second part of the checks of a pull request, and no longer in the first.

Reason: with the tests of this unit in the first part, that part failed twice on macOS, each time at another test that measures time and that this unit does not touch: `retry_after::a_run_a_command_and_the_watcher` and `heartbeats::answers_of_every_kind`. Both run in the first part. The second part was the shortest of the three on macOS in the one run that was read. The cause of the two failures was not established, so the move takes away the one thing that this unit added to them, which is load.

Rejected: to leave the parts and run a failed job again. Each pull request would then meet it.

Cost: when one of the two tests fails again, the load of these tests was not the cause, and the test has to be measured by itself.

### The `README.md`

The section on the record of works gets the three commands and the two options, and says these things:

- The request is what the person asked for, in the words of the person, and a part is one thing of it.
- Whoever the server shows the work can read these words. So nothing goes into them that those people are not to read.
- The words go between single quotes in a shell. Between double quotes the shell runs what stands between backticks or in `$(…)`, and puts its output into the request.
- A part that is given again keeps its mark only with the same text, and `hivemind work claim` prints the texts whole.

## What the server has to have

For a person who builds a server. The spec `requests-to-the-server` has the forms, and its Purpose what a server does with the request of a work. This is what stands behind them. The section of this name in the filed design holds for the three new commands as for the others: the key, the tie of the session, the place, the sign of the session with each command, the time, and one function of the record for one command.

1. Three addresses more that let a computer in by its key alone: `POST` at `/works/<name>/request`, `/tick` and `/untick`. A guard before all addresses has to let them through.
2. `request` and `parts` in the bodies of `start` and `open`, written in one transaction with the work. The function of the record that begins a work and the one that opens one take both.
3. One function that writes the request, the parts or both, and one that marks a part as done or as not done. Neither rule is written a second time. The part of the server that answers needs the right to call them.
4. The words `bad-request` and `no-part`, and `not-held` for "nobody holds it", as for a `note`. Who may write is looked at before what is written.
5. `request` and `parts` in the work of each answer to a command, whole. `parts` with `text` and `done` alone. A computer without this unit passes over them.
6. `request` and `parts` in `yours` and in `free` of the list. In `others` without them when a session asks, as with `progress`, `waits` and `next`. Whether a call without a session gets them is the server's choice.
7. A list below 1,000,000 bytes with these texts. The request and the text of a part can be shortened with `…`, and no part can be left out. A server that shortens to 1,000, 300 and at last 60 characters can come above it: 600 open works, each with a request, five parts and four other texts of 60 Korean syllables, have about 1.2 million bytes. It then needs a shorter step.
8. A body as large as what a person writes. A server that refuses one above 131,072 bytes with 413 refuses the same command each time, and the line of `hivemind` says that nothing is known.
9. A decision on a work that was handed over: whether the text that the person handed over stands as its request from the begin. When it does not, the session that was started for it can write it with `request`, and `what` alone says what was asked until then.

A server can keep what a `request` replaced. A list that was written again with fewer parts makes a work look further than it is, and nothing in the record shows it otherwise. `hivemind` has no command that reads it.

## How it is to be checked

- The scenarios, against a server of the test.
- `start` with a request and two parts, `tick`, `request` with one part more, `list` and `complete` once from a session of Claude Code, against a server that keeps the request of a work. Before that no release holds the commands.

## Risks

- A request can hold a secret or a name that a person told a session and nobody else. `hivemind` sends it as it is. The `README.md` says who can read it.
- A session can tick a part because it worked on it, and not because it is done. Nothing checks a mark.
- A person asks in long messages, and the first line of the entry gets as long as they are. `list` prints what the server gives and shortens nothing.

## Not verified

- No command was run against a server. What stands here of the one whose record has requests was read in its functions, its code and its specs.
- The size of a list in point 7 is a calculation, with three bytes for a syllable and the names of the fields. It was not measured.
- How often a session gives a part again in another text was not counted.
- That a session of Claude Code writes the words of a person and not a summary was not tried.
- Why the first part of the checks failed twice on macOS was not established. In one failure two watchers met at the lock of the telling, and the one that skipped its turn came back after the 75 seconds of the test; in the other the test took 301 seconds where it takes 151. Both are readings of the logs.

## Scenario review

26 requirements and 104 scenarios were searched. The run returned 161 clauses, 14 of them not shown or shown in part, and 5 behaviors.

Ended: 2026-12-29T14:57:08Z

Cut:

- none

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| A value of `--progress` that begins with a hyphen | | "Values that look like options" of `holding-work` |
| The name of an organisation with a digit, `-`, `_` or `.` as it is in a line for a shell | | "An organisation whose name is one word of a shell" |
| `hivemind work claim` before `hivemind work request` in the line after `open` | | "A server that keeps no request", "The place of a work that was opened" |
| The line after `open` names `claim` without the place of the work, and `claim` goes to the default | "Behind `hivemind work claim` stands the option for the place that the answer gives the work", new | "The place of a work that was opened" |
| The line after `complete` names `open` without the place of the work | "Behind `hivemind work open` stands the option for the place that the answer gives the work", new | "The place of what is left" |
| The line after `complete` does not say that the words of the person go with what is left | "says that the words that asked for it go into its `--request`", new | "Two of five parts are not done" |
| The entry gives the organisation and the holder before the request, and the proposal said that the request is first | The proposal, reworded: before what the sessions wrote of the work | "A work with a request in each group" |

The two sentences on the place follow from the decision "A line that names `open` or `claim` names the place of the work too", and the one on the words from the first section of the proposal.

Asked:

- none

Dropped:

- `list` prints a text that the server shortened and says nothing of it: allowed by "each with `…` at its end, while the answer to a command gives them whole" in the Purpose of `requests-to-the-server`. The proposal names it now among the costs, with the command that prints the text whole.
- "Prints the works": shown by "Works in each group" of `holding-work`. That each but `list` takes the two options: shown by "Each command with each option".
- What `complete` does with a word that is no name: shown by "A work that is not here" of `steps-of-a-session`.
- A place of `notRead` in one line: shown by "The name of a place that looks like the output" of `holding-work`.
- The form of a name in the path: shown by "Names", "Words that are no name" and "The identifier of a work" of `holding-work`. The body of `note`: shown by "A note with every field".
- "holds the session and what the session gave with the command": shown by "Each command" and "The commands on a request".
- Another status than 200, a body of another form, and a word of a refusal with 51 letters or of another form: shown by "Another status" and "A body of another form" of `requests-to-the-server`.
- The key in `GET /works`: shown by "A session asks".

Not searched: the 3 scenarios and the sentences that this review added, and the 3 scenarios that it reworded.
