# Design

## Context

`hivemind work request` puts a list of parts in the place of the one that a work has, and only the holder can run it. The server keeps the mark of a part whose text is given again to the character. The design of that is `units/filed/2026-12-30-keep-the-request-of-a-work/design.md`, called "the filed design" below. It rejected an option that adds one part, because the holder gives the words of the request again anyway. That reason does not hold for a work that nobody holds and in which several sessions put things of one kind: there the words of the request stay, and the session that adds a part knows none of the others.

After this unit a session meets such a thing and goes on in this way:

1. It runs `hivemind work append loose-screws --part "The left door squeaks"`.
2. The command reads the works, claims the work, writes its parts with the new one behind them, and gives it back.
3. The session reads `Held by no session:` and the work, and goes on with its own work, which it held all the time.

What holds from before and is not opened here: the server and its database decide, and the program asks, tells and prints. No server is changed. A session believes only the answer to its own command, and the computer keeps nothing.

The levels are the architecture level, for a command of several requests that can fail in between, and the content level, for the lines that a session reads.

## Decisions

### The command is requests that the server has already

`GET /works`, then the requests of `claim`, `request` and `release`.

Reason: a server that people run answers them today, so that the command works on the day on which the program is there.

Rejected: one new request that adds a part in one transaction of the record. It would be one request in place of four and leave no hold behind, and it needs a change of each server first. Nothing here stands against it later: the words of the command and its output stay the same.

Cost: up to four requests, and ends in which only some of them were answered. The requirements name each.

### The word is `append`

`hivemind work add` writes a work down. A second meaning of that word, or `add-part` beside it, would have a session write a work where it wants a part. `append` says also where the part goes.

### Whether the session held the work is read from the list, before the claim

A claim of a work that the session holds is answered as any other claim, and nothing in the answer tells the two apart. A work that was held before is never given back, so the command has to know it before it claims. The list says it in `yours`.

Rejected:

- A look at the list only when a claim is done. The list then gives the work as held in both cases.
- `request` first, and a claim only when it is refused with `not-held`. The command would have to write the parts before it knows them.
- An option with which the session says it. A session that says it wrongly loses its work or leaves one held.

### The parts are read from the answer to the claim

The list can shorten the text of a part, with `…` at its end, when it gets large. A part that is written back from it would be cut and would lose its mark. The answer to a command gives each text whole. So the claim is sent also for a work that the session holds, where it changes nothing.

Cost: one request that a list with whole texts would spare. The list does not say whether it shortened something.

### A place that the list leaves open stops the command

Three lists do not tell whether the session holds the work: one with the name twice in `yours`, one that names a place that could not be read, and one that has a held work of this name in an organization whose text is not that of `--organization`, which can be the identifier of the same one. In each the command stops before it claims and says what it needs.

Reason: a wrong guess in one direction gives back a work that the session is at, and in the other leaves a work held by a session that does not know it.

Cost: while one place cannot be read, a session cannot append without an option, also when the work is in another place. The option for the place in which the list gives the work gets it through.

### A held work is named by the place that the list gives

`claim` without a word on the organization goes to the default place, and `request` without one to the place where the session holds the work. For a held work both get the place of its entry, so that they mean one work.

For a work that the session does not hold, the claim and what follows it get what the command was given. After the claim, `request` and `release` without a word go to the place where the session holds the work, and that is the one of the claim, because the session held none of this name before.

### Each end says what became of the parts and what became of the hold

The line of a failure is made of a sentence on the parts and one on the hold. Both are needed: a session that reads only "not known" would either write the part a second time or go on without knowing that it holds a work.

After parts that were refused or have no clear answer, the command still gives a work back that it took. Without a clear answer to the claim it gives nothing back, because a claim that arrives late would take effect after the release, and the line says which command settles it.

`hivemind work release` ends well also for a work that the session does not hold, so that a session can run it without knowing.

### A part that is there is no failure

A session that got no clear answer runs the command again. The server refuses a list with one text twice, so without this rule the second run would fail exactly when the first one had written the part. The line under the entry says that the part was there, because a session that meant another thing with the same words has to see it.

A text that is given twice in one command is sent twice, and the server refuses it, as it does for `start`, `add` and `request`. Two equal options in one line are a slip, and most likely one of them was to be another text. Rejected: writing it once in silence.

### White space alone is refused on the computer

The other commands refuse only an empty `--part` and leave white space alone to the server. Here a refusal by the server comes after the claim, so the command would take hold of a work for words that no server takes. Rejected: the same new check for the other commands, which are one request each and lose nothing by the refusal.

### The terminal is told nothing

`append` is no word on what the session is at. For a held work, the terminal has its entry from the command that took it, and the next command on the work tells it again.

### The mark of a work that was let go of is lost

`requests-to-the-server` says of `wasYours` that it is `true` while the letting go of the work is the last thing that happened to it. A claim and a release happen to it, so the session whose person left is not told to claim the work again after another session appended to it.

The computer cannot spare it: the list tells the mark of the asking session alone. Only a server that adds a part without a claim could. The work stands in the list with what it had, for that session as for every other.

### Two of these commands at one moment

| Who runs them | What happens |
| --- | --- |
| Two sessions | One claim is refused with `held`, and that command writes nothing |
| One session, for one work | Both claims are done. Each writes the list that it read with its own part, so the later one takes out the part of the earlier one. The first to end can give the work back before the other wrote |

The second row is accepted. Only the server could prevent it, and one command takes several parts. `README.md` says to give them in one command.

### No model and no proof

The computer keeps no state for this command, and the server decides each request in one transaction. What can go wrong is in which order four requests follow one another and which of them has no answer, and the tables of the requirements name each. No function that is proved changes.

## Details

### The modules

`appended_parts` is new: it holds the words of the command, the order of its requests, and the lines of its failures. The requests are the commands of `record_of_works`, which gets no new act. `words_on_the_record` reads the words, `command_line` names the command, and `printed_work` gives the entry.

## How it is to be checked

- The scenarios, against a server of the test.
- Once against a server of the record, with a work made for it, before a release holds the command.

## Risks

- Between the claim and the release another session sees the work as held. When the program is stopped there, the work stays held until the session gives it back or ends.
- A session can append to a work whose parts are the request of a person, and nothing tells that work from one that gathers things.

## Not verified

- No command was run against a server of the record. What stands here of its answers was read in its code, its functions and the specs.

## Scenario review

20 requirements and 99 scenarios were searched. The run returned 114 clauses, 21 of them not shown or shown in part, and 5 behaviors. It named one more conflict between two requirements.

Ended: 2026-12-31T21:55:43Z

Cut:

- `hivemind work append` goes to the work in the place that the command names, or in which the session holds it (`holding-work`): split. When the command stops because the list does not tell whether the session holds the work is another behavior, and has a requirement of its own with its scenarios.

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| The work is given back also when its parts were refused or had no clear answer | | "A work that is not given its parts" |
| A held work is never given back, after a refused claim and without a part to write | | "The parts of a held work are not written", "Each part is there" |
| A work that nobody holds goes to the place that the server uses | | "A work that nobody holds in an organization" |
| A held work without a place in the list, and `--without-organization`: the command gives it back | "A work for which the list gives no place is one without an organization for `--without-organization`", new | "A work for which the list gives no place" |
| What the line says for a name that is held twice | | "Works of this name in two places" |
| An option for a place that was read, while another place was not | | "A place that was not read" |
| The session holds a work of this name, and more than one such place | | "An organization that is named by its identifier" |
| Nothing is sent after a claim that did not do what it asks, and `ambiguous-organization` and an unknown word there | | "A work that another session holds", "A work that is not there or done", "A claim without a clear answer" |
| The release that the line names after a claim without a clear answer goes to another place than the claim | "and with the option on the organization that the command was given", new | "A claim for an organization without a clear answer" |
| The order of the line | | "The parts are refused" |
| Other reasons for which the parts are refused | | "The parts are refused for another reason" |
| No part is written twice, a refused release after parts without a clear answer, and `--without-organization` | | "The parts have no clear answer", "Neither the parts nor the release has a clear answer" |
| The line names `hivemind work release` after a refusal that a second release meets again | "unless the reason is `handed-over` or `session-of-another-computer`", new | "A work that no release gives back" |
| The rules on a request, and 10 seconds for each | | "The key and another address", "Silence at each request" |
| The claim is sent after a list that does not tell whether the session holds the work, which another requirement forbids | "After a list that tells whether the session holds the work", reworded | "A list that does not tell whether the session holds the work" |

Asked:

- none. That an `append` takes the mark of a work that was let go of follows from what `requests-to-the-server` says of `wasYours`, and no computer can prevent it. The proposal names it among the costs now, and it goes into the report as a limit.

Dropped:

- The refusal `held` without a holder while the list gives one: allowed by "with the holder when the answer gives one".
- The row of `append` in the table of the commands: shown by the scenarios of the requirements on `append`.
- What `hivemind work list` prints: shown by "Works in each group" of `holding-work`.
- That each command but `list` takes the two options, and that an `append` to a held work names its place: shown by "Each command with each option" and "A work that this session holds in an organization".
- The first line after `append`: shown by "A work that this session holds" and "A work that nobody holds". The line of a `release`: shown by the scenarios of the requirement on `release`.
- The proxy and the certificate at each request: shown for these requests by the scenarios of `requests-to-the-server` on a `claim`, a `request`, a `release` and the list.

Not searched: the 9 scenarios and the sentences that this review added, and the scenarios that it reworded.
